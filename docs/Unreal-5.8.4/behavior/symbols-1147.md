# Записи 1146001–1147000

[По модулям](README.md) · [Предыдущий том](symbols-1146.md) · [Следующий том](symbols-1148.md)

<a id="sym-1146001"></a>

## UPivotTranslationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 82 · prototype

```
void UPivotTranslationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145982)

Комментарий исходника

```
Updates the gizmo handles
```

<a id="sym-1146002"></a>

## UPivotTranslationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 86 · prototype

```
EGizmoHandleTypes UPivotTranslationGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145983)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146003"></a>

## UPivotScaleGizmoHandleGroup::UPivotScaleGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 100 · prototype

```
UPivotScaleGizmoHandleGroup::UPivotScaleGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145984)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146004"></a>

## UPivotScaleGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 103 · prototype

```
void UPivotScaleGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145985)

Комментарий исходника

```
Updates the gizmo handles
```

<a id="sym-1146005"></a>

## UPivotScaleGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 107 · prototype

```
EGizmoHandleTypes UPivotScaleGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145986)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146006"></a>

## UPivotScaleGizmoHandleGroup::SupportsWorldCoordinateSpace

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 110 · prototype

```
bool UPivotScaleGizmoHandleGroup::SupportsWorldCoordinateSpace() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145987)

Комментарий исходника

```
Returns true if this type of handle is allowed with world space gizmos
```

<a id="sym-1146007"></a>

## UPivotPlaneTranslationGizmoHandleGroup::UPivotPlaneTranslationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 124 · prototype

```
UPivotPlaneTranslationGizmoHandleGroup::UPivotPlaneTranslationGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145988)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146008"></a>

## UPivotPlaneTranslationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 127 · prototype

```
void UPivotPlaneTranslationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145989)

Комментарий исходника

```
Updates the gizmo handles
```

<a id="sym-1146009"></a>

## UPivotPlaneTranslationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 131 · prototype

```
EGizmoHandleTypes UPivotPlaneTranslationGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145990)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146010"></a>

## UPivotRotationGizmoHandleGroup::UPivotRotationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 146 · prototype

```
UPivotRotationGizmoHandleGroup::UPivotRotationGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145991)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146011"></a>

## UPivotRotationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 149 · prototype

```
void UPivotRotationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145992)

Комментарий исходника

```
Updates the gizmo handles
```

<a id="sym-1146012"></a>

## UPivotRotationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 153 · prototype

```
EGizmoHandleTypes UPivotRotationGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145993)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146013"></a>

## UPivotRotationGizmoHandleGroup::UpdateIndicator

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 158 · prototype

```
void UPivotRotationGizmoHandleGroup::UpdateIndicator(USceneComponent * IndicatorRoot,const FVector & Direction,const uint32 FacingAxisIndex)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145994)

Комментарий исходника

```
Updates the root of an indicator to rotate the indicator itself
```

<a id="sym-1146014"></a>

## UPivotRotationGizmoHandleGroup::ShowRotationVisuals

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 161 · prototype

```
void UPivotRotationGizmoHandleGroup::ShowRotationVisuals(const bool bInShow)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145995)

Комментарий исходника

```
Make the components visible when dragging rotation
```

<a id="sym-1146015"></a>

## UPivotRotationGizmoHandleGroup::SetupIndicator

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 163 · prototype

```
void UPivotRotationGizmoHandleGroup::SetupIndicator(USceneComponent * RootComponent,UGizmoHandleMeshComponent * IndicatorMeshComponent,UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145996)

<a id="sym-1146016"></a>

## UPivotRotationGizmoHandleGroup::SetIndicatorColor

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 165 · prototype

```
void UPivotRotationGizmoHandleGroup::SetIndicatorColor(UStaticMeshComponent * InMeshComponent,const FLinearColor & InHandleColor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145997)

<a id="sym-1146017"></a>

## UStretchGizmoHandleGroup::UStretchGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.cpp, строка 15 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UStretchGizmoHandleGroup::UStretchGizmoHandleGroup()
```

AST · строки 15–85

```
16 Инициализирует — : Super()
18 Объявляет — UStaticMesh* StretchingHandleMesh = nullptr;
20 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ObjectFinder( TEXT( "/Engine/VREditor/TransformGizmo/PlaneTranslationHandle" ) );
21 Записывает в StretchingHandleMesh значение ObjectFinder.Object
22 Вызывает check( StretchingHandleMesh != nullptr )
25 Объявляет — UStaticMesh* BoundingBoxCornerMesh = nullptr;
27 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ObjectFinder( TEXT( "/Engine/VREditor/TransformGizmo/BoundingBoxCorner" ) );
28 Записывает в BoundingBoxCornerMesh значение ObjectFinder.Object
29 Вызывает check( BoundingBoxCornerMesh != nullptr )
32 Объявляет — UStaticMesh* BoundingBoxEdgeMesh = nullptr;
34 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ObjectFinder( TEXT( "/Engine/VREditor/TransformGizmo/BoundingBoxEdge" ) );
35 Записывает в BoundingBoxEdgeMesh значение ObjectFinder.Object
36 Вызывает check( BoundingBoxEdgeMesh != nullptr )
39 Объявляет — const bool bAllowGizmoLighting = false;
41 Цикл — for (int32 X = 0; X < 3; ++X)
43   Цикл — for (int32 Y = 0; Y < 3; ++Y)
45     Цикл — for (int32 Z = 0; Z < 3; ++Z)
47       Объявляет — FTransformGizmoHandlePlacement HandlePlacement = GetHandlePlacement( X, Y, Z );
49       Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
50       Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex )
53       Если (CenterHandleCount < 3)
55         Объявляет — const FString HandleName = MakeHandleName( HandlePlacement );
58         Если (CenterHandleCount != 1)
60           Объявляет — FString ComponentName = HandleName + TEXT( "StretchingHandle" );
62           Объявляет — UStaticMesh* Mesh = nullptr;
64           Если (CenterHandleCount == 0)
66             Записывает в Mesh значение BoundingBoxCornerMesh
68           Иначе
68             Если (CenterHandleCount == 1)
70               Записывает в Mesh значение BoundingBoxEdgeMesh
72             Иначе
74               Записывает в Mesh значение StretchingHandleMesh
77           Вызывает CreateAndAddMeshHandle( Mesh, ComponentName, HandlePlacement )
84 Вызывает DragOperationComponent->SetDragOperationClass(UStretchGizmoHandleDragOperation::StaticClass())
```

<a id="sym-1146018"></a>

## UStretchGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.cpp, строка 87 · function

```
void UStretchGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 87–244

```
91 Вызывает Super::UpdateGizmoHandleGroup(LocalToWorld, LocalBounds, ViewLocation, bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup )
94 Цикл — for (int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex)
96   Объявляет — FGizmoHandle& Handle = Handles[ HandleIndex ];
98   Объявляет — UStaticMeshComponent* StretchingHandle = Handle.HandleMesh;
99   Если (StretchingHandle != nullptr)
101     Объявляет — const FTransformGizmoHandlePlacement HandlePlacement = MakeHandlePlacementForIndex( HandleIndex );
103     Объявляет — float GizmoHandleScale = GizmoScale;
105     Объявляет — const float OffsetFromSide = GizmoHandleScale * (0.0f + // @todo vreditor tweak: Hard coded handle offset from side of primitive (1.0f - AnimationAlpha) * 10.0f);
110     Обновляет GizmoHandleScale операцией *= с FMath::Lerp( 1.0f, GizmoHoverScale, Handle.HoverAlpha )
112     Объявляет — FVector HandleRelativeLocation = FVector::ZeroVector;
113     Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
115       Если (HandlePlacement.Axes[AxisIndex] == ETransformGizmoHandleDirection::Negative)
117         Записывает в HandleRelativeLocation[AxisIndex] значение LocalBounds.Min[AxisIndex] - OffsetFromSide
119       Иначе
119         Если (HandlePlacement.Axes[AxisIndex] == ETransformGizmoHandleDirection::Positive)
121           Записывает в HandleRelativeLocation[AxisIndex] значение LocalBounds.Max[AxisIndex] + OffsetFromSide
123         Иначе
125           Записывает в HandleRelativeLocation[AxisIndex] значение LocalBounds.GetCenter()[AxisIndex]
129     Вызывает StretchingHandle->SetRelativeLocation( HandleRelativeLocation )
131     Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
132     Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex )
134     Объявляет — FRotator Rotator = FRotator::ZeroRotator;
137     Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Negative)
139       Записывает в Rotator.Yaw значение 0.0f
140       Записывает в Rotator.Pitch значение 0.0f
144     Иначе
144       Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Negative)
146         Записывает в Rotator.Yaw значение -90.0f
147         Записывает в Rotator.Pitch значение 0.0f
151       Иначе
151         Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Positive)
153           Записывает в Rotator.Yaw значение 0.0f
154           Записывает в Rotator.Pitch значение -90.0f
158         Иначе
158           Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Positive)
160             Записывает в Rotator.Yaw значение -90.0f
161             Записывает в Rotator.Pitch значение -90.0f
165           Иначе
165             Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Negative)
167               Записывает в Rotator.Yaw значение 0.0f
168               Записывает в Rotator.Pitch значение 90.0f
172             Иначе
172               Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Negative)
174                 Записывает в Rotator.Yaw значение 90.0f
175                 Записывает в Rotator.Pitch значение 90.0f
179               Иначе
179                 Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Positive)
181                   Записывает в Rotator.Yaw значение 0.0f
182                   Записывает в Rotator.Pitch значение -180.0f
186                 Иначе
186                   Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[1] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[2] == ETransformGizmoHandleDirection::Positive)
188                     Записывает в Rotator.Yaw значение 180.0f
189                     Записывает в Rotator.Pitch значение -90.0f
193                   Иначе
193                     Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[1] != ETransformGizmoHandleDirection::Center)
195                       Записывает в Rotator.Yaw значение 0.0f
196                       Записывает в Rotator.Pitch значение 90.0f
200                     Иначе
200                       Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Negative && HandlePlacement.Axes[2] != ETransformGizmoHandleDirection::Center)
202                         Записывает в Rotator.Yaw значение 90.0f
203                         Записывает в Rotator.Pitch значение 0.0f
207                       Иначе
207                         Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[1] != ETransformGizmoHandleDirection::Center)
209                           Записывает в Rotator.Yaw значение 0.0f
210                           Записывает в Rotator.Pitch значение 90.0f
214                         Иначе
214                           Если (HandlePlacement.Axes[0] == ETransformGizmoHandleDirection::Positive && HandlePlacement.Axes[2] != ETransformGizmoHandleDirection::Center)
216                             Записывает в Rotator.Yaw значение 90.0f
217                             Записывает в Rotator.Pitch значение 0.0f
220                           Иначе
223                             Если (CenterHandleCount == 2)
225                               Объявляет — const FQuat GizmoSpaceOrientation = GetAxisVector( FacingAxisIndex, HandlePlacement.Axes[FacingAxisIndex] ).ToOrientationQuat();
226                               Записывает в Rotator значение GizmoSpaceOrientation.Rotator()
229                             Иначе
236     Вызывает StretchingHandle->SetRelativeRotation( Rotator )
238     Вызывает StretchingHandle->SetRelativeScale3D( FVector( GizmoHandleScale ) )
241     Вызывает UpdateHandleColor( FacingAxisIndex, Handle, DraggingHandle, HoveringOverHandles )
```

<a id="sym-1146019"></a>

## UStretchGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.cpp, строка 246 · function

```
EGizmoHandleTypes UStretchGizmoHandleGroup::GetHandleType() const
```

AST · строки 246–249

```
248 Возвращает EGizmoHandleTypes::Scale
```

<a id="sym-1146020"></a>

## UStretchGizmoHandleGroup::SupportsWorldCoordinateSpace

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.cpp, строка 251 · function

```
bool UStretchGizmoHandleGroup::SupportsWorldCoordinateSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–255

```
254 Возвращает false
```

<a id="sym-1146021"></a>

## UStretchGizmoHandleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.cpp, строка 257 · function

```
void UStretchGizmoHandleDragOperation::ExecuteDrag(FDraggingTransformableData & DraggingData)
```

AST · строки 257–322

```
260 Объявляет — const FTransformGizmoHandlePlacement& HandlePlacement = DraggingData.OptionalHandlePlacement.GetValue();
262 Объявляет — const FVector PassGizmoSpaceDraggedTo = DraggingData.GizmoStartTransform.InverseTransformPositionNoScale(DraggingData.PassDraggedTo);
264 Объявляет — FBox NewGizmoLocalBounds = DraggingData.GizmoStartLocalBounds;
265 Объявляет — FVector GizmoSpacePivotLocation = FVector::ZeroVector;
266 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
269   Если (HandlePlacement.Axes[AxisIndex] == ETransformGizmoHandleDirection::Negative)
271     Записывает в GizmoSpacePivotLocation[AxisIndex] значение DraggingData.GizmoStartLocalBounds.Max[AxisIndex]
272     Записывает в NewGizmoLocalBounds.Min[AxisIndex] значение DraggingData.GizmoStartLocalBounds.Min[AxisIndex] + PassGizmoSpaceDraggedTo[AxisIndex]
275   Иначе
275     Если (HandlePlacement.Axes[AxisIndex] == ETransformGizmoHandleDirection::Positive)
277       Записывает в GizmoSpacePivotLocation[AxisIndex] значение DraggingData.GizmoStartLocalBounds.Min[AxisIndex]
278       Записывает в NewGizmoLocalBounds.Max[AxisIndex] значение DraggingData.GizmoStartLocalBounds.Max[AxisIndex] + PassGizmoSpaceDraggedTo[AxisIndex]
280     Иначе
283       Записывает в GizmoSpacePivotLocation[AxisIndex] значение DraggingData.GizmoStartLocalBounds.GetCenter()[AxisIndex]
287 Объявляет — const FVector GizmoStartLocalSize = DraggingData.GizmoStartLocalBounds.GetSize();
288 Объявляет — const FVector NewGizmoLocalSize = NewGizmoLocalBounds.GetSize();
290 Объявляет — FVector NewGizmoLocalScaleFromStart = FVector(1.0f);
291 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
293   Если (!FMath::IsNearlyZero(GizmoStartLocalSize[AxisIndex]))
295     Записывает в NewGizmoLocalScaleFromStart[AxisIndex] значение NewGizmoLocalSize[AxisIndex] / GizmoStartLocalSize[AxisIndex]
297   Иначе
300     Записывает в NewGizmoLocalScaleFromStart[AxisIndex] значение 0.0f
306 Объявляет — FTransform& PassGizmoTargetTransform = DraggingData.OutGizmoUnsnappedTargetTransform;
309 Объявляет — const FVector GizmoSpaceTransformableStartLocation = DraggingData.GizmoStartTransform.InverseTransformPositionNoScale(DraggingData.GizmoStartTransform.GetLocation());
310 Объявляет — const FVector NewGizmoSpaceLocation = (GizmoSpaceTransformableStartLocation - GizmoSpacePivotLocation) * NewGizmoLocalScaleFromStart + GizmoSpacePivotLocation;
311 Вызывает PassGizmoTargetTransform.SetLocation(DraggingData.GizmoStartTransform.TransformPosition(NewGizmoSpaceLocation))
315 Вызывает PassGizmoTargetTransform.SetScale3D(DraggingData.GizmoStartTransform.GetScale3D() * NewGizmoLocalScaleFromStart)
317 Записывает в DraggingData.bOutMovedTransformGizmo значение true
318 Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение false
319 Записывает в DraggingData.bOutScaled значение true
320 Записывает в DraggingData.bAllowSnap значение false
```

<a id="sym-1146022"></a>

## UStretchGizmoHandleGroup::UStretchGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.h, строка 29 · prototype

```
UE_API UStretchGizmoHandleGroup::UStretchGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146017)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146023"></a>

## UStretchGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.h, строка 32 · prototype

```
UE_API void UStretchGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146018)

Комментарий исходника

```
Updates the Gizmo handles
```

<a id="sym-1146024"></a>

## UStretchGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.h, строка 36 · prototype

```
UE_API EGizmoHandleTypes UStretchGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146019)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146025"></a>

## UStretchGizmoHandleGroup::SupportsWorldCoordinateSpace

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.h, строка 39 · prototype

```
UE_API bool UStretchGizmoHandleGroup::SupportsWorldCoordinateSpace() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146020)

Комментарий исходника

```
Returns true if this type of handle is allowed with world space gizmos
```

<a id="sym-1146026"></a>

## UStretchGizmoHandleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/Gizmo/VIStretchGizmoHandle.h, строка 50 · prototype

```
void UStretchGizmoHandleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146021)

Комментарий исходника

```
IViewportDragOperation
```

<a id="sym-1146027"></a>

## UUniformScaleGizmoHandleGroup::UUniformScaleGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UUniformScaleGizmoHandleGroup::UUniformScaleGizmoHandleGroup()
```

AST · строки 19–40

```
20 Инициализирует — : Super(), bUsePivotAsLocation( true )
23 Если (HasAnyFlags(RF_ClassDefaultObject))
25   Завершает вызов без значения
29 Объявляет — TStrongObjectPtr<const UViewportInteractionAssetContainer> AssetContainer(UViewportWorldInteraction::LoadAssetContainer());
30 Объявляет — UStaticMesh* UniformScaleMesh = AssetContainer->UniformScaleHandleMesh;
31 Вызывает check( UniformScaleMesh != nullptr )
33 Объявляет — UGizmoHandleMeshComponent* UniformScaleHandle = CreateMeshHandle( UniformScaleMesh, FString( "UniformScaleHandle" ) );
34 Вызывает check( UniformScaleHandle != nullptr )
36 Объявляет — FGizmoHandle& NewHandle = *new( Handles ) FGizmoHandle();
37 Записывает в NewHandle.HandleMesh значение UniformScaleHandle
39 Вызывает DragOperationComponent->SetDragOperationClass(UUniformScaleDragOperation::StaticClass())
```

<a id="sym-1146028"></a>

## UUniformScaleGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.cpp, строка 42 · function

```
void UUniformScaleGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 42–103

```
46 Вызывает Super::UpdateGizmoHandleGroup( LocalToWorld, LocalBounds, ViewLocation, bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup )
49 Объявляет — FGizmoHandle& Handle = Handles[ 0 ];
50 Объявляет — UStaticMeshComponent* UniformScaleHandle = Handle.HandleMesh;
51 Если (UniformScaleHandle != nullptr)
53   Объявляет — FVector HandleRelativeLocation = FVector::ZeroVector;
54   Если ( !bUsePivotAsLocation )
56     Вызывает UniformScaleHandle->SetRelativeLocation( HandleRelativeLocation )
59   Объявляет — float GizmoHandleScale = GizmoScale;
62   Обновляет GizmoHandleScale операцией *= с FMath::Lerp( 1.0f, GizmoHoverScale, Handle.HoverAlpha )
64   Вызывает UniformScaleHandle->SetRelativeScale3D( FVector( GizmoHandleScale ) )
68   Если (!UniformScaleHandle->GetMaterial( 0 )->IsA( UMaterialInstanceDynamic::StaticClass() ))
70     Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create( GizmoMaterial, this );
71     Вызывает UniformScaleHandle->SetMaterial( 0, MID )
73   Если (!UniformScaleHandle->GetMaterial( 1 )->IsA( UMaterialInstanceDynamic::StaticClass() ))
75     Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create( TranslucentGizmoMaterial, this );
76     Вызывает UniformScaleHandle->SetMaterial( 1, MID )
78   Объявляет — UMaterialInstanceDynamic* MID0 = CastChecked<UMaterialInstanceDynamic>( UniformScaleHandle->GetMaterial( 0 ) );
79   Объявляет — UMaterialInstanceDynamic* MID1 = CastChecked<UMaterialInstanceDynamic>( UniformScaleHandle->GetMaterial( 1 ) );
81   Объявляет — ABaseTransformGizmo* GizmoActor = CastChecked<ABaseTransformGizmo>( GetOwner() );
82   Если ( GizmoActor )
84     Объявляет — UViewportWorldInteraction* WorldInteraction = GizmoActor->GetOwnerWorldInteraction();
85     Если ( WorldInteraction && WorldInteraction->IsActive() )
87       Объявляет — FLinearColor HandleColor = WorldInteraction->GetColor( UViewportWorldInteraction::EColors::DefaultColor );
88       Если (UniformScaleHandle == DraggingHandle)
90         Записывает в HandleColor значение WorldInteraction->GetColor( UViewportWorldInteraction::EColors::GizmoDragging )
92       Иначе
92         Если (HoveringOverHandles.Contains( UniformScaleHandle ))
94           Записывает в HandleColor значение FLinearColor::LerpUsingHSV( HandleColor, WorldInteraction->GetColor( UViewportWorldInteraction::EColors::GizmoHover ), Handle.HoverAlpha )
97       Вызывает MID0->SetVectorParameterValue( "Color", HandleColor )
98       Вызывает MID1->SetVectorParameterValue( "Color", HandleColor )
```

<a id="sym-1146029"></a>

## UUniformScaleGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.cpp, строка 105 · function

```
EGizmoHandleTypes UUniformScaleGizmoHandleGroup::GetHandleType() const
```

AST · строки 105–108

```
107 Возвращает EGizmoHandleTypes::Scale
```

<a id="sym-1146030"></a>

## UUniformScaleGizmoHandleGroup::SetUsePivotPointAsLocation

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.cpp, строка 110 · function

```
void UUniformScaleGizmoHandleGroup::SetUsePivotPointAsLocation(const bool bInUsePivotAsLocation)
```

Выполняет присваивание bUsePivotAsLocation из bInUsePivotAsLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в bUsePivotAsLocation значение bInUsePivotAsLocation
```

<a id="sym-1146031"></a>

## UUniformScaleGizmoHandleGroup::UUniformScaleGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.h, строка 28 · prototype

```
UE_API UUniformScaleGizmoHandleGroup::UUniformScaleGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146027)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146032"></a>

## UUniformScaleGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.h, строка 31 · prototype

```
UE_API void UUniformScaleGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146028)

Комментарий исходника

```
Updates the Gizmo handles
```

<a id="sym-1146033"></a>

## UUniformScaleGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.h, строка 35 · prototype

```
UE_API EGizmoHandleTypes UUniformScaleGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146029)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146034"></a>

## UUniformScaleGizmoHandleGroup::SetUsePivotPointAsLocation

Source/Editor/ViewportInteraction/Private/Gizmo/VIUniformScaleGizmoHandle.h, строка 38 · prototype

```
UE_API void UUniformScaleGizmoHandleGroup::SetUsePivotPointAsLocation(const bool bInUsePivotAsLocation)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146030)

Комментарий исходника

```
Sets if the pivot point is used as location for the handle
```

<a id="sym-1146035"></a>

## UMouseCursorInteractor::UMouseCursorInteractor

Source/Editor/ViewportInteraction/Private/MouseCursorInteractor.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMouseCursorInteractor::UMouseCursorInteractor()
```

AST · строки 14–20

```
15 Инициализирует — : UViewportInteractor()
19 Записывает в bAllowGrabberSphere значение false
```

<a id="sym-1146036"></a>

## UMouseCursorInteractor::Init

Source/Editor/ViewportInteraction/Private/MouseCursorInteractor.cpp, строка 23 · function

```
void UMouseCursorInteractor::Init()
```

AST · строки 23–31

```
25 Вызывает KeyToActionMap.Reset()
29 Вызывает AddKeyAction( EKeys::LeftMouseButton, FViewportActionKeyInput( ViewportWorldActionTypes::SelectAndMove ) )
```

<a id="sym-1146037"></a>

## UMouseCursorInteractor::PollInput

Source/Editor/ViewportInteraction/Private/MouseCursorInteractor.cpp, строка 34 · function

```
void UMouseCursorInteractor::PollInput()
```

AST · строки 34–82

```
36 Записывает в InteractorData.LastTransform значение InteractorData.Transform
37 Записывает в InteractorData.LastRoomSpaceTransform значение InteractorData.RoomSpaceTransform
40 Объявляет — FEditorViewportClient* ViewportClientPtr = WorldInteraction->GetDefaultOptionalViewportClient();
41 Если ( ViewportClientPtr != nullptr && ViewportClientPtr->GetWorld() == WorldInteraction->GetWorld() )
43   Объявляет — FEditorViewportClient& ViewportClient = *ViewportClientPtr;
45   Записывает в bIsControlKeyPressed значение ViewportClient.Viewport->KeyState( EKeys::LeftControl ) || ViewportClient.Viewport->KeyState( EKeys::RightControl )
48   Если ( !ViewportClient.IsTracking() )
50     Объявляет — FViewport* Viewport = ViewportClient.Viewport;
53     Если ( Viewport != nullptr && Viewport->GetSizeXY().GetMin() > 0 )
55       Объявляет — const int32 ViewportInteractX = Viewport->GetMouseX();
56       Объявляет — const int32 ViewportInteractY = Viewport->GetMouseY();
58       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( Viewport, ViewportClient.GetScene(), ViewportClient.EngineShowFlags ) .SetRealtimeUpdate( ViewportClient.IsRealtime() ) );
63       Объявляет — FSceneView* SceneView = ViewportClient.CalcSceneView( &ViewFamily );
65       Объявляет — const FViewportCursorLocation MouseViewportRay( SceneView, &ViewportClient, ViewportInteractX, ViewportInteractY );
67       Объявляет — FVector RayOrigin = MouseViewportRay.GetOrigin();
71       Если ( !ViewportClient.IsPerspective() )
73         Объявляет — const float HalfLaserPointerLength = this->GetLaserPointerMaxLength() * 0.5f;
74         Обновляет RayOrigin операцией -= с MouseViewportRay.GetDirection() * HalfLaserPointerLength
77       Записывает в InteractorData.Transform значение FTransform( MouseViewportRay.GetDirection().ToOrientationQuat(), RayOrigin, FVector( 1.0f ) )
81 Записывает в InteractorData.RoomSpaceTransform значение InteractorData.Transform * WorldInteraction->GetRoomTransform().Inverse()
```

<a id="sym-1146038"></a>

## UMouseCursorInteractor::IsModifierPressed

Source/Editor/ViewportInteraction/Private/MouseCursorInteractor.cpp, строка 85 · function

```
bool UMouseCursorInteractor::IsModifierPressed() const
```

AST · строки 85–88

```
87 Возвращает bIsControlKeyPressed
```

<a id="sym-1146039"></a>

## UMouseCursorInteractor::AllowLaserSmoothing

Source/Editor/ViewportInteraction/Private/MouseCursorInteractor.cpp, строка 90 · function

```
bool UMouseCursorInteractor::AllowLaserSmoothing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1146040"></a>

## UViewportDragOperationComponent::UViewportDragOperationComponent

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UViewportDragOperationComponent::UViewportDragOperationComponent()
```

AST · строки 12–17

```
12 Инициализирует — : Super(), DragOperation(nullptr)
15 Пустое тело функции.
```

<a id="sym-1146041"></a>

## UViewportDragOperationComponent::GetDragOperation

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 19 · function

```
UViewportDragOperation * UViewportDragOperationComponent::GetDragOperation()
```

AST · строки 19–22

```
21 Возвращает DragOperation
```

<a id="sym-1146042"></a>

## UViewportDragOperationComponent::SetDragOperationClass

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 24 · function

```
void UViewportDragOperationComponent::SetDragOperationClass(const TSubclassOf<UViewportDragOperation> InDragOperation)
```

Выполняет присваивание DragOperationSubclass из InDragOperation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в DragOperationSubclass значение InDragOperation
```

<a id="sym-1146043"></a>

## UViewportDragOperationComponent::StartDragOperation

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 29 · function

```
void UViewportDragOperationComponent::StartDragOperation()
```

AST · строки 29–38

```
31 Если ( DragOperationSubclass )
34   Вызывает ClearDragOperation()
36   Записывает в DragOperation значение NewObject<UViewportDragOperation>( ( UObject* ) GetTransientPackage(), DragOperationSubclass )
```

<a id="sym-1146044"></a>

## UViewportDragOperationComponent::ClearDragOperation

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 40 · function

```
void UViewportDragOperationComponent::ClearDragOperation()
```

AST · строки 40–48

```
42 Если (DragOperation)
44   Вызывает DragOperation->MarkAsGarbage()
47 Записывает в DragOperation значение nullptr
```

<a id="sym-1146045"></a>

## UViewportDragOperationComponent::IsDragging

Source/Editor/ViewportInteraction/Private/ViewportDragOperation.cpp, строка 50 · function

```
bool UViewportDragOperationComponent::IsDragging() const
```

Результат определяет оператор != для левого операнда DragOperation и правого операнда nullptr.

AST · строки 50–53

```
52 Возвращает DragOperation != nullptr
```

<a id="sym-1146046"></a>

## UViewportInteractableInterface::UViewportInteractableInterface

Source/Editor/ViewportInteraction/Private/ViewportInteractableInterface.cpp, строка 7 · function

```
UViewportInteractableInterface::UViewportInteractableInterface(const class FObjectInitializer & Initializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super( Initializer )
9 Пустое тело функции.
```

<a id="sym-1146047"></a>

## UTranslationDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 22 · function

```
void UTranslationDragOperation::ExecuteDrag(FDraggingTransformableData & DraggingData)
```

AST · строки 22–29

```
25 Вызывает DraggingData.OutGizmoUnsnappedTargetTransform.SetLocation(DraggingData.PassDraggedTo)
26 Записывает в DraggingData.bOutMovedTransformGizmo значение true
27 Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение true
28 Записывает в DraggingData.bOutTranslated значение true
```

<a id="sym-1146048"></a>

## UPlaneTranslationDragOperation::UPlaneTranslationDragOperation

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 31 · function

```
UPlaneTranslationDragOperation::UPlaneTranslationDragOperation()
```

Выполняет присваивание bPlaneConstraint из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в bPlaneConstraint значение true
```

<a id="sym-1146049"></a>

## UPlaneTranslationDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 36 · function

```
void UPlaneTranslationDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

AST · строки 36–43

```
39 Вызывает DraggingData.OutGizmoUnsnappedTargetTransform.SetLocation(DraggingData.PassDraggedTo)
40 Записывает в DraggingData.bOutMovedTransformGizmo значение true
41 Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение true
42 Записывает в DraggingData.bOutTranslated значение true
```

<a id="sym-1146050"></a>

## URotateOnAngleDragOperation::URotateOnAngleDragOperation

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 45 · function

```
URotateOnAngleDragOperation::URotateOnAngleDragOperation()
```

AST · строки 45–51

```
45 Инициализирует — : Super(), StartDragAngleOnRotation(), DraggingRotationHandleDirection()
49 Пустое тело функции.
```

<a id="sym-1146051"></a>

## URotateOnAngleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 53 · function

```
void URotateOnAngleDragOperation::ExecuteDrag(FDraggingTransformableData & DraggingData)
```

AST · строки 53–128

```
55 Объявляет — const FTransformGizmoHandlePlacement& HandlePlacement = DraggingData.OptionalHandlePlacement.GetValue();
56 Объявляет — const FTransform& GizmoStartTransform = DraggingData.GizmoStartTransform;
58 Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
59 Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex)
61 Объявляет — FVector GizmoSpaceFacingAxisVector = UGizmoHandleGroup::GetAxisVector(FacingAxisIndex, HandlePlacement.Axes[FacingAxisIndex]);
63 Объявляет — USceneComponent* DraggingTransformGizmoComponent = DraggingData.Interactor->GetInteractorData().DraggingTransformGizmoComponent.Get();
64 Если (DraggingTransformGizmoComponent)
66   Объявляет — const FTransform WorldToGizmo = GizmoStartTransform.Inverse();
68   Объявляет — FTransform NewGizmoToWorld;
70   Если (!DraggingRotationHandleDirection.IsSet())
72     Записывает в DraggingRotationHandleDirection значение DraggingTransformGizmoComponent->GetComponentTransform().GetRotation().Vector()
73     Вызывает DraggingRotationHandleDirection->Normalize()
78   Объявляет — const FPlane RotationPlane = FPlane(GizmoStartTransform.GetLocation(), DraggingRotationHandleDirection.GetValue());
79   Объявляет — const ECoordSystem CoordSystem = DraggingData.WorldInteraction->GetTransformGizmoCoordinateSpace();
80   Объявляет — const FVector LaserImpactOnRotationPlane = FMath::LinePlaneIntersection(DraggingData.LaserPointerStart, DraggingData.LaserPointerStart + DraggingData.LaserPointerDirection, RotationPlane);
83   Объявляет — FTransform GizmoTransformNoRotation = FTransform(FRotator::ZeroRotator, GizmoStartTransform.GetLocation());
84   Если (CoordSystem == COORD_Local)
86     Вызывает GizmoTransformNoRotation.SetRotation(GizmoStartTransform.GetRotation())
89   Записывает в LocalIntersectPointOnRotationGizmo значение GizmoTransformNoRotation.InverseTransformPositionNoScale(LaserImpactOnRotationPlane)
93   Записывает в DraggingData.OutUnsnappedDraggedTo значение LaserImpactOnRotationPlane
96   Объявляет — const FVector GizmoSpaceLaserImpactOnRotationPlane = WorldToGizmo.TransformPosition(LaserImpactOnRotationPlane);
97   Объявляет — FVector RotatedIntersectLocationOnPlane;
98   Если (CoordSystem == COORD_Local)
100     Записывает в RotatedIntersectLocationOnPlane значение GizmoSpaceFacingAxisVector.Rotation().UnrotateVector(GizmoSpaceLaserImpactOnRotationPlane)
102   Иначе
104     Записывает в RotatedIntersectLocationOnPlane значение GizmoStartTransform.TransformVector(GizmoSpaceFacingAxisVector).Rotation().UnrotateVector(GizmoSpaceLaserImpactOnRotationPlane)
108   Объявляет — float AngleToIntersectedLocation = (float)FMath::Atan2(RotatedIntersectLocationOnPlane.Y, RotatedIntersectLocationOnPlane.Z);
109   Если (!StartDragAngleOnRotation.IsSet())
111     Записывает в StartDragAngleOnRotation значение AngleToIntersectedLocation
115   Объявляет — const float AngleDeltaRotationFromStart = FMath::FindDeltaAngleRadians(AngleToIntersectedLocation, StartDragAngleOnRotation.GetValue());
116   Объявляет — const FQuat GizmoSpaceDeltaRotation = FQuat(GizmoSpaceFacingAxisVector, AngleDeltaRotationFromStart);
118   Объявляет — const FTransform GizmoSpaceRotatedTransform(GizmoSpaceDeltaRotation);
119   Записывает в NewGizmoToWorld значение GizmoSpaceRotatedTransform * GizmoStartTransform
123   Записывает в DraggingData.OutGizmoUnsnappedTargetTransform значение NewGizmoToWorld
124   Записывает в DraggingData.bOutMovedTransformGizmo значение true
125   Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение true
126   Записывает в DraggingData.bOutRotated значение true
```

<a id="sym-1146052"></a>

## URotateOnAngleDragOperation::GetLocalIntersectPointOnRotationGizmo

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 130 · function

```
FVector URotateOnAngleDragOperation::GetLocalIntersectPointOnRotationGizmo() const
```

AST · строки 130–133

```
132 Возвращает LocalIntersectPointOnRotationGizmo
```

<a id="sym-1146053"></a>

## UScaleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 135 · function

```
void UScaleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

AST · строки 135–158

```
137 Объявляет — const FTransformGizmoHandlePlacement& HandlePlacement = DraggingData.OptionalHandlePlacement.GetValue();
138 Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
139 Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex(/* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex)
141 Объявляет — const FVector PassGizmoSpaceDraggedTo = DraggingData.GizmoStartTransform.InverseTransformPositionNoScale(DraggingData.PassDraggedTo);
142 Объявляет — double AddedScaleOnAxis = PassGizmoSpaceDraggedTo[FacingAxisIndex] * VI::ScaleSensitivity->GetFloat();
145 Объявляет — USceneComponent* DraggingTransformGizmoComponent = DraggingData.Interactor->GetInteractorData().DraggingTransformGizmoComponent.Get();
146 Если (DraggingTransformGizmoComponent && DraggingTransformGizmoComponent->GetRelativeTransform().GetLocation()[FacingAxisIndex] < 0)
148   Обновляет AddedScaleOnAxis операцией *= с -1
151 Объявляет — FVector NewScale = DraggingData.GizmoStartTransform.GetScale3D();
152 Обновляет NewScale[FacingAxisIndex] операцией += с AddedScaleOnAxis
153 Вызывает DraggingData.OutGizmoUnsnappedTargetTransform.SetScale3D(NewScale)
155 Записывает в DraggingData.bOutMovedTransformGizmo значение true
156 Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение true
157 Записывает в DraggingData.bOutScaled значение true
```

<a id="sym-1146054"></a>

## UUniformScaleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Private/ViewportInteractionDragOperations.cpp, строка 160 · function

```
void UUniformScaleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

AST · строки 160–171

```
163 Объявляет — const FVector RelativeDraggedTo = DraggingData.PassDraggedTo - DraggingData.GizmoStartTransform.GetLocation();
164 Объявляет — const FVector AddedScaleOnAxis(RelativeDraggedTo.Z * VI::ScaleSensitivity->GetFloat());
165 Объявляет — const FVector NewScale = DraggingData.GizmoStartTransform.GetScale3D() + AddedScaleOnAxis;
166 Вызывает DraggingData.OutGizmoUnsnappedTargetTransform.SetScale3D(NewScale)
168 Записывает в DraggingData.bOutMovedTransformGizmo значение true
169 Записывает в DraggingData.bOutShouldApplyVelocitiesFromDrag значение true
170 Записывает в DraggingData.bOutScaled значение true
```

<a id="sym-1146055"></a>

## FViewportInteractionInputProcessor::FViewportInteractionInputProcessor

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportInteractionInputProcessor::FViewportInteractionInputProcessor(UViewportWorldInteraction * InWorldInteraction)
```

AST · строки 12–15

```
13 Инициализирует — : WorldInteraction(InWorldInteraction)
14 Пустое тело функции.
```

<a id="sym-1146056"></a>

## FViewportInteractionInputProcessor::~FViewportInteractionInputProcessor

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 17 · function

```
FViewportInteractionInputProcessor::~FViewportInteractionInputProcessor()
```

Выполняет присваивание WorldInteraction из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в WorldInteraction значение nullptr
```

<a id="sym-1146057"></a>

## FViewportInteractionInputProcessor::Tick

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 22 · function

```
void FViewportInteractionInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1146058"></a>

## FViewportInteractionInputProcessor::HandleKeyDownEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 26 · function

```
bool FViewportInteractionInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 26–29

```
28 Возвращает WorldInteraction != nullptr ? WorldInteraction->PreprocessedInputKey( InKeyEvent.GetKey(), InKeyEvent.IsRepeat() ? IE_Repeat : IE_Pressed ) : false
```

<a id="sym-1146059"></a>

## FViewportInteractionInputProcessor::HandleKeyUpEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 31 · function

```
bool FViewportInteractionInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 31–34

```
33 Возвращает WorldInteraction != nullptr ? WorldInteraction->PreprocessedInputKey( InKeyEvent.GetKey(), IE_Released ) : false
```

<a id="sym-1146060"></a>

## FViewportInteractionInputProcessor::HandleAnalogInputEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 36 · function

```
bool FViewportInteractionInputProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 36–39

```
38 Возвращает WorldInteraction != nullptr ? WorldInteraction->PreprocessedInputAxis( InAnalogInputEvent.GetUserIndex(), InAnalogInputEvent.GetKey(), InAnalogInputEvent.GetAnalogValue(), FApp::GetDeltaTime() ) : false
```

<a id="sym-1146061"></a>

## FViewportInteractionInputProcessor::HandleMouseMoveEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.cpp, строка 41 · function

```
bool FViewportInteractionInputProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1146062"></a>

## FViewportInteractionInputProcessor::FViewportInteractionInputProcessor

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 23 · prototype

```
FViewportInteractionInputProcessor::FViewportInteractionInputProcessor(class UViewportWorldInteraction * InWorldInteraction)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается FViewportInteractionInputProcessor(class UViewportWorldInteraction* InWorldInteraction). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1146063"></a>

## FViewportInteractionInputProcessor::~FViewportInteractionInputProcessor

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 24 · prototype

```
FViewportInteractionInputProcessor::~FViewportInteractionInputProcessor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146056)

<a id="sym-1146064"></a>

## FViewportInteractionInputProcessor::Tick

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 27 · prototype

```
void FViewportInteractionInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146057)

Комментарий исходника

```
~ IInputProcess overrides
```

<a id="sym-1146065"></a>

## FViewportInteractionInputProcessor::HandleKeyDownEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 28 · prototype

```
bool FViewportInteractionInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146058)

<a id="sym-1146066"></a>

## FViewportInteractionInputProcessor::HandleKeyUpEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 29 · prototype

```
bool FViewportInteractionInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146059)

<a id="sym-1146067"></a>

## FViewportInteractionInputProcessor::HandleAnalogInputEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 30 · prototype

```
bool FViewportInteractionInputProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146060)

<a id="sym-1146068"></a>

## FViewportInteractionInputProcessor::HandleMouseMoveEvent

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 31 · prototype

```
bool FViewportInteractionInputProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146061)

<a id="sym-1146069"></a>

## FViewportInteractionInputProcessor::GetDebugName

Source/Editor/ViewportInteraction/Private/ViewportInteractionInputProcessor.h, строка 32 · function

```
const TCHAR * FViewportInteractionInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "ViewportInteraction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("ViewportInteraction")
```

<a id="sym-1146070"></a>

## FViewportInteractionModule::FViewportInteractionModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 21 · function

```
FViewportInteractionModule::FViewportInteractionModule()
```

AST · строки 21–24

```
21 Инициализирует — : bEnabledViewportWorldInteractionFromCommand(false)
23 Пустое тело функции.
```

<a id="sym-1146071"></a>

## FViewportInteractionModule::~FViewportInteractionModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 26 · function

```
FViewportInteractionModule::~FViewportInteractionModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1146072"></a>

## IMPLEMENT_MODULE

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 30 · function

```
IMPLEMENT_MODULE(FViewportInteractionModule,ViewportInteraction)
```

Границы Ctags · строки 30–34

```
33 Пустое тело функции.
```

<a id="sym-1146073"></a>

## FViewportInteractionModule::ShutdownModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 36 · function

```
void FViewportInteractionModule::ShutdownModule()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1146074"></a>

## FViewportInteractionModule::PostLoadCallback

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 40 · function

```
void FViewportInteractionModule::PostLoadCallback()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1146075"></a>

## FViewportInteractionModule::EnabledViewportWorldInteractionFromCommand

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 45 · function

```
void FViewportInteractionModule::EnabledViewportWorldInteractionFromCommand(const bool bEnabled)
```

Выполняет присваивание bEnabledViewportWorldInteractionFromCommand из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в bEnabledViewportWorldInteractionFromCommand значение bEnabled
```

<a id="sym-1146076"></a>

## FViewportInteractionModule::EnabledViewportWorldInteractionFromCommand

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 50 · function

```
bool FViewportInteractionModule::EnabledViewportWorldInteractionFromCommand()
```

AST · строки 50–53

```
52 Возвращает bEnabledViewportWorldInteractionFromCommand
```

<a id="sym-1146077"></a>

## FViewportInteractionModule::ToggleMode

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.cpp, строка 55 · function

```
void FViewportInteractionModule::ToggleMode()
```

AST · строки 55–103

```
57 Если (GEditor != nullptr)
60   Объявляет — UWorld* World = GEditor->bIsSimulatingInEditor ? GEditor->PlayWorld : GWorld;
61   Вызывает check (World != nullptr)
63   Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(World);
64   Вызывает check (ExtensionCollection != nullptr)
66   Объявляет — UViewportWorldInteraction* ViewportWorldInteraction = Cast<UViewportWorldInteraction>(ExtensionCollection->FindExtension(UViewportWorldInteraction::StaticClass()));
68   Объявляет — FViewportInteractionModule& Self = FModuleManager::GetModuleChecked< FViewportInteractionModule >(TEXT("ViewportInteraction"));
70   Если (ViewportWorldInteraction == nullptr)
73     Объявляет — UViewportWorldInteraction* NewViewportWorldInteraction = NewObject<UViewportWorldInteraction>(ExtensionCollection);
74     Вызывает ExtensionCollection->AddExtension(NewViewportWorldInteraction)
75     Вызывает NewViewportWorldInteraction->SetUseInputPreprocessor(true)
79     Объявляет — const TSharedRef< ILevelEditor >& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor().ToSharedRef();
82     Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient;
84     Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface();
85     Если (ActiveLevelViewport.IsValid())
87       Записывает в ViewportClient значение StaticCastSharedRef<SLevelViewport>(ActiveLevelViewport->AsWidget())->GetViewportClient()
91     Вызывает NewViewportWorldInteraction->SetDefaultOptionalViewportClient(ViewportClient)
94     Вызывает Self.EnabledViewportWorldInteractionFromCommand(true)
96   Иначе
96     Если (Self.EnabledViewportWorldInteractionFromCommand())
99       Вызывает ExtensionCollection->RemoveExtension(ViewportWorldInteraction)
100       Вызывает Self.EnabledViewportWorldInteractionFromCommand(false)
```

<a id="sym-1146078"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::FViewportInteractionModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 15 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::FViewportInteractionModule()
```

Вхождение вызова · строки 15–15

```
15 В теле другой функции вызывается FViewportInteractionModule(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1146079"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::~FViewportInteractionModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 16 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::~FViewportInteractionModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146080"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::StartupModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 19 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::StartupModule()
```

Комментарий исходника

```
FModuleInterface overrides
```

<a id="sym-1146081"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::ShutdownModule

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 20 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146082"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::PostLoadCallback

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 21 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::PostLoadCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146083"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SupportsDynamicReloading

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 22 · function

```
bool PRAGMA_DISABLE_DEPRECATION_WARNINGS::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-1146084"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::ToggleMode

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 27 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::ToggleMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146085"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnabledViewportWorldInteractionFromCommand

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 29 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnabledViewportWorldInteractionFromCommand(const bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146086"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnabledViewportWorldInteractionFromCommand

Source/Editor/ViewportInteraction/Private/ViewportInteractionModule.h, строка 30 · prototype

```
bool PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnabledViewportWorldInteractionFromCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146087"></a>

## FViewportInteractionStyle::Initialize

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 21 · function

```
void FViewportInteractionStyle::Initialize()
```

AST · строки 21–28

```
23 Если ( !ViewportInteractionStyleInstance.IsValid() )
25   Записывает в ViewportInteractionStyleInstance значение Create()
26   Вызывает FSlateStyleRegistry::RegisterSlateStyle( *ViewportInteractionStyleInstance)
```

<a id="sym-1146088"></a>

## FViewportInteractionStyle::Shutdown

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 30 · function

```
void FViewportInteractionStyle::Shutdown()
```

AST · строки 30–35

```
32 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *ViewportInteractionStyleInstance)
33 Вызывает ensure(ViewportInteractionStyleInstance.IsUnique() )
34 Вызывает ViewportInteractionStyleInstance.Reset()
```

<a id="sym-1146089"></a>

## FViewportInteractionStyle::GetStyleSetName

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 37 · function

```
FName FViewportInteractionStyle::GetStyleSetName()
```

AST · строки 37–41

```
39 Объявляет — static FName StyleSetName(TEXT("ViewportInteractionStyle"));
40 Возвращает StyleSetName
```

<a id="sym-1146090"></a>

## FViewportInteractionStyle::Create

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 54 · function

```
TSharedRef<FSlateStyleSet> FViewportInteractionStyle::Create()
```

AST · строки 54–62

```
56 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet(FViewportInteractionStyle::GetStyleSetName()));
58 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
59 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
61 Возвращает Style
```

<a id="sym-1146091"></a>

## FViewportInteractionStyle::ReloadTextures

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 64 · function

```
void FViewportInteractionStyle::ReloadTextures()
```

AST · строки 64–67

```
66 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1146092"></a>

## FViewportInteractionStyle::Get

Source/Editor/ViewportInteraction/Private/ViewportInteractionStyle.cpp, строка 69 · function

```
const ISlateStyle & FViewportInteractionStyle::Get()
```

Границы Ctags · строки 69–72

```
71 Возвращает *ViewportInteractionStyleInstance
```

<a id="sym-1146093"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::FLowpassFilter

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 10 · function

```
ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::FLowpassFilter()
```

Границы Ctags · строки 10–15

```
13 Пустое тело функции.
```

<a id="sym-1146094"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::Filter

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 17 · function

```
FVector ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::Filter(const FVector & InValue,const FVector & InAlpha)
```

Границы Ctags · строки 17–31

```
19 Объявляет — FVector Result = InValue;
20 Если (!bFirstTime)
22   Цикл — for (int i = 0; i < 3; i++)
24     Записывает в Result[i] значение InAlpha[i] * InValue[i] + (1 - InAlpha[i]) * Previous[i]
28 Записывает в bFirstTime значение false
29 Записывает в Previous значение Result
30 Возвращает Result
```

<a id="sym-1146095"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::IsFirstTime

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 33 · function

```
bool ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::IsFirstTime() const
```

Границы Ctags · строки 33–36

```
35 Возвращает bFirstTime
```

<a id="sym-1146096"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::GetPrevious

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 38 · function

```
FVector ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::GetPrevious() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Previous
```

<a id="sym-1146097"></a>

## ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 43 · function

```
ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter()
```

AST · строки 43–49

```
43 Инициализирует — : MinCutoff(1.0f), CutoffSlope(0.007f), DeltaCutoff(1.0f)
47 Пустое тело функции.
```

<a id="sym-1146098"></a>

## ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 51 · function

```
ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter(const double InMinCutoff,const double InCutoffSlope,const double InDeltaCutoff)
```

AST · строки 51–57

```
51 Инициализирует — : MinCutoff(InMinCutoff), CutoffSlope(InCutoffSlope), DeltaCutoff(InDeltaCutoff)
55 Пустое тело функции.
```

<a id="sym-1146099"></a>

## ViewportInteractionUtils::FOneEuroFilter::Filter

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 59 · function

```
FVector ViewportInteractionUtils::FOneEuroFilter::Filter(const FVector & InRaw,const double InDeltaTime)
```

AST · строки 59–72

```
62 Объявляет — const FVector Delta = RawFilter.IsFirstTime() == true ? FVector::ZeroVector : (InRaw - RawFilter.GetPrevious()) * InDeltaTime;
65 Объявляет — const FVector Estimated = DeltaFilter.Filter(Delta, FVector(CalculateAlpha(DeltaCutoff, InDeltaTime)));
68 Объявляет — const FVector Cutoff = CalculateCutoff(Estimated);
71 Возвращает RawFilter.Filter(InRaw, CalculateAlpha(Cutoff, InDeltaTime))
```

<a id="sym-1146100"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetMinCutoff

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 74 · function

```
void ViewportInteractionUtils::FOneEuroFilter::SetMinCutoff(const double InMinCutoff)
```

Выполняет присваивание MinCutoff из InMinCutoff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в MinCutoff значение InMinCutoff
```

<a id="sym-1146101"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetCutoffSlope

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 79 · function

```
void ViewportInteractionUtils::FOneEuroFilter::SetCutoffSlope(const double InCutoffSlope)
```

Выполняет присваивание CutoffSlope из InCutoffSlope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в CutoffSlope значение InCutoffSlope
```

<a id="sym-1146102"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetDeltaCutoff

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 84 · function

```
void ViewportInteractionUtils::FOneEuroFilter::SetDeltaCutoff(const double InDeltaCutoff)
```

Выполняет присваивание DeltaCutoff из InDeltaCutoff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в DeltaCutoff значение InDeltaCutoff
```

<a id="sym-1146103"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateCutoff

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 89 · function

```
const FVector ViewportInteractionUtils::FOneEuroFilter::CalculateCutoff(const FVector & InValue)
```

AST · строки 89–97

```
91 Объявляет — FVector Result;
92 Цикл — for (int i = 0; i < 3; i++)
94   Записывает в Result[i] значение MinCutoff + CutoffSlope * FMath::Abs(InValue[i])
96 Возвращает Result
```

<a id="sym-1146104"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 99 · function

```
const FVector ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha(const FVector & InCutoff,const double InDeltaTime) const
```

AST · строки 99–107

```
101 Объявляет — FVector Result;
102 Цикл — for (int i = 0; i < 3; i++)
104   Записывает в Result[i] значение CalculateAlpha(InCutoff[i], InDeltaTime)
106 Возвращает Result
```

<a id="sym-1146105"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha

Source/Editor/ViewportInteraction/Private/ViewportInteractionUtils.cpp, строка 109 · function

```
const double ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha(const double InCutoff,const double InDeltaTime) const
```

AST · строки 109–113

```
111 Объявляет — const double tau = 1.0 / (2 * UE_DOUBLE_PI * InCutoff);
112 Возвращает 1.0 / (1.0 + tau / InDeltaTime)
```

<a id="sym-1146106"></a>

## UViewportInteractor::UViewportInteractor

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 36 · function

```
UViewportInteractor::UViewportInteractor()
```

AST · строки 36–48

```
36 Инициализирует — : Super(), InteractorData(), KeyToActionMap(), WorldInteraction( nullptr ), OtherInteractor( nullptr ), bAllowGrabberSphere( true ), bCanCarry( false ), SavedLaserPointerEnd()
46 Записывает в CurrentHitResultGizmoFilterMode значение EHitResultGizmoFilterMode::All
47 Записывает в SmoothingOneEuroFilter значение ViewportInteractionUtils::FOneEuroFilter(VI::LaserSmoothMinimumCutoff->GetFloat(), VI::LaserSmoothLag->GetFloat(), 1.0f)
```

<a id="sym-1146107"></a>

## UViewportInteractor::GetInteractorData

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 50 · function

```
FViewportInteractorData & UViewportInteractor::GetInteractorData()
```

Границы Ctags · строки 50–53

```
52 Возвращает InteractorData
```

<a id="sym-1146108"></a>

## UViewportInteractor::SetWorldInteraction

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 55 · function

```
void UViewportInteractor::SetWorldInteraction(UViewportWorldInteraction * InWorldInteraction)
```

Выполняет присваивание WorldInteraction из InWorldInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в WorldInteraction значение InWorldInteraction
```

<a id="sym-1146109"></a>

## UViewportInteractor::GetWorldInteraction

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 60 · function

```
UViewportWorldInteraction * UViewportInteractor::GetWorldInteraction() const
```

AST · строки 60–63

```
62 Возвращает WorldInteraction
```

<a id="sym-1146110"></a>

## UViewportInteractor::SetOtherInteractor

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 65 · function

```
void UViewportInteractor::SetOtherInteractor(UViewportInteractor * InOtherInteractor)
```

Выполняет присваивание OtherInteractor из InOtherInteractor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в OtherInteractor значение InOtherInteractor
```

<a id="sym-1146111"></a>

## UViewportInteractor::RemoveOtherInteractor

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 70 · function

```
void UViewportInteractor::RemoveOtherInteractor()
```

Выполняет присваивание OtherInteractor из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в OtherInteractor значение nullptr
```

<a id="sym-1146112"></a>

## UViewportInteractor::GetOtherInteractor

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 75 · function

```
UViewportInteractor * UViewportInteractor::GetOtherInteractor() const
```

AST · строки 75–78

```
77 Возвращает OtherInteractor
```

<a id="sym-1146113"></a>

## UViewportInteractor::Shutdown_Implementation

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 80 · function

```
void UViewportInteractor::Shutdown_Implementation()
```

AST · строки 80–86

```
82 Вызывает KeyToActionMap.Empty()
84 Записывает в WorldInteraction значение nullptr
85 Записывает в OtherInteractor значение nullptr
```

<a id="sym-1146114"></a>

## UViewportInteractor::Tick_Implementation

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 88 · function

```
void UViewportInteractor::Tick_Implementation(const float DeltaTime)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1146115"></a>

## UViewportInteractor::OnStartDragging

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 92 · function

```
void UViewportInteractor::OnStartDragging(const FVector & HitLocation,const bool bIsPlacingNewObjects)
```

AST · строки 92–104

```
96 Если ( IsModifierPressed() && !bIsPlacingNewObjects )
99   Если ( Cast<const UActorTransformer>( WorldInteraction->GetTransformer() ) != nullptr )
101     Вызывает WorldInteraction->Duplicate()
```

<a id="sym-1146116"></a>

## UViewportInteractor::GetLastHoverComponent

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 106 · function

```
class:UActorComponent * UViewportInteractor::GetLastHoverComponent()
```

Возвращает результат InteractorData.LastHoveredActorComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает InteractorData.LastHoveredActorComponent.Get()
```

<a id="sym-1146117"></a>

## UViewportInteractor::AddKeyAction

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 111 · function

```
void UViewportInteractor::AddKeyAction(const FKey & Key,const FViewportActionKeyInput & Action)
```

Передаёт управление KeyToActionMap.Add с аргументами  Key, Action . Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает KeyToActionMap.Add( Key, Action )
```

<a id="sym-1146118"></a>

## UViewportInteractor::RemoveKeyAction

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 116 · function

```
void UViewportInteractor::RemoveKeyAction(const FKey & Key)
```

Передаёт управление KeyToActionMap.Remove с аргументами  Key . Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает KeyToActionMap.Remove( Key )
```

<a id="sym-1146119"></a>

## UViewportInteractor::HandleInputKey

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 121 · function

```
bool UViewportInteractor::HandleInputKey(FEditorViewportClient & ViewportClient,const FKey Key,const EInputEvent Event)
```

AST · строки 121–535

```
123 Объявляет — bool bHandled = false;
124 Объявляет — FViewportActionKeyInput* Action = KeyToActionMap.Find( Key );
125 Если ( Action != nullptr )
127   Если ( Action->bIsAxis )
129     Вызывает UE_LOGF(LogInput, Warning, "UViewportInteractor: %ls registered as axis but handled as key", *Action->ActionType.ToString())
130     Записывает в Action->bIsAxis значение false
133   Записывает в Action->Event значение Event
135   Если ( !bHandled )
138     Вызывает PreviewInputKey( ViewportClient, *Action, Key, Event, bHandled )
141   Если (!bHandled)
144     Вызывает HandleInputKey_BP( *Action, Key, Event, bHandled )
147   Объявляет — FHitResult HitResult = GetHitResultFromLaserPointer(nullptr, CurrentHitResultGizmoFilterMode);
149   Если ( !bHandled )
152     Вызывает WorldInteraction->OnPreviewInputAction().Broadcast( ViewportClient, this, *Action, Action->bIsInputCaptured, bHandled )
155   Если ( !bHandled )
158     Объявляет — const bool bPressedTransformGizmo = Event == IE_Pressed && HitResult.HitObjectHandle.IsValid() && HitResult.HitObjectHandle == WorldInteraction->GetTransformGizmoActor() && Action->ActionType == ViewportWorldActionTypes::SelectAndMove;
163     Если ( !bPressedTransformGizmo )
166       Вызывает WorldInteraction->OnViewportInteractionInputAction().Broadcast( ViewportClient, this, *Action, Action->bIsInputCaptured, bHandled )
170   Если (!bHandled)
173     Вызывает HandleInputKey( ViewportClient, *Action, Key, Event, bHandled )
177   Если ( !bHandled )
180     Если ( Action->ActionType == ViewportWorldActionTypes::SelectAndMove )
182       Объявляет — const bool bIsDraggingWorld = InteractorData.DraggingMode == EViewportInteractionDraggingMode::World;
183       Объявляет — const bool bIsDraggingWorldWithTwoHands = OtherInteractor != nullptr && ( ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::World && GetOtherInteractor()->GetInteractorData().DraggingMode == EViewportInteractionDraggingMode::AssistingDrag ) || ( GetOtherInteractor()->GetInteractorData().DraggingMode == EViewportInteractionDraggingMode::World && InteractorData.DraggingMode == EViewportInteractionDraggingMode::AssistingDrag ) );
188       Если ( Event == IE_Pressed )
191         Если ( !bIsDraggingWorldWithTwoHands && HitResult.HitObjectHandle.IsValid() )
193           Если ( WorldInteraction->IsInteractableComponent( HitResult.GetComponent() ) )
195             Записывает в InteractorData.ClickingOnComponent значение HitResult.GetComponent()
197             Объявляет — AActor* Actor = HitResult.HitObjectHandle.FetchActor();
199             Объявляет — FVector LaserPointerStart, LaserPointerEnd;
200             Объявляет — const bool bHaveLaserPointer = GetLaserPointer( /* Out */ LaserPointerStart, /* Out */ LaserPointerEnd );
201             Если (!bHaveLaserPointer)
203               Возвращает false
206             Объявляет — bool bCanBeSelected = true;
209             Если (Actor->GetClass()->ImplementsInterface(UViewportInteractableInterface::StaticClass()))
211               Объявляет — IViewportInteractableInterface* ActorInteractable = (IViewportInteractableInterface*)Actor->GetInterfaceAddress(UViewportInteractableInterface::StaticClass());
214               Записывает в bCanBeSelected значение ActorInteractable->CanBeSelected()
215               Если (!bCanBeSelected)
217                 Записывает в bHandled значение true
218                 Объявляет — bool bResultedInInteractableDrag = false;
219                 Вызывает ActorInteractable->OnPressed(this, HitResult, bResultedInInteractableDrag)
221                 Если (bResultedInInteractableDrag)
223                   Вызывает WorldInteraction->SetDraggedInteractable(ActorInteractable, this)
228             Если (bCanBeSelected)
230               Записывает в bHandled значение true
232               Объявляет — FViewportInteractorData* OtherInteractorData = nullptr;
233               Если ( OtherInteractor != nullptr )
235                 Записывает в OtherInteractorData значение &OtherInteractor->GetInteractorData()
239               Если ( OtherInteractorData != nullptr && ( OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely ) )
244                 Если ( Actor->IsSelected() )
247                   Если ( OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo )
249                     Вызывает WorldInteraction->StopDragging( this )
251                     Объявляет — UPrimitiveComponent* ClickedTransformGizmoComponent = nullptr;
252                     Объявляет — const bool bIsPlacingNewObjects = false;
253                     Объявляет — const bool bAllowInterpolationWhenPlacing = false;
254                     Объявляет — const bool bShouldUseLaserImpactDrag = false;
255                     Объявляет — const bool bStartTransaction = !WorldInteraction->GetTrackingTransaction().IsActive();
256                     Объявляет — const bool bWithGrabberSphere = false;
257                     Вызывает WorldInteraction->StartDragging( OtherInteractor, ClickedTransformGizmoComponent, OtherInteractor->GetHoverLocation(), bIsPlacingNewObjects, bAllowInterpolationWhenPlacing, bShouldUseLaserImpactDrag, bStartTransaction, bWithGrabberSphere )
260                   Записывает в InteractorData.DraggingMode значение InteractorData.LastDraggingMode = EViewportInteractionDraggingMode::AssistingDrag
262                   Записывает в InteractorData.bDraggingWithGrabberSphere значение false
263                   Записывает в InteractorData.bIsFirstDragUpdate значение true
264                   Записывает в InteractorData.bWasAssistingDrag значение true
265                   Записывает в InteractorData.DragRayLength значение ( HitResult.ImpactPoint - LaserPointerStart ).Size()
266                   Записывает в InteractorData.LastDragToLocation значение HitResult.ImpactPoint
267                   Записывает в InteractorData.InteractorTransformAtDragStart значение InteractorData.Transform
268                   Записывает в InteractorData.GrabberSphereLocationAtDragStart значение FVector::ZeroVector
269                   Записывает в InteractorData.ImpactLocationAtDragStart значение HitResult.ImpactPoint
270                   Записывает в InteractorData.DragTranslationVelocity значение FVector::ZeroVector
271                   Записывает в InteractorData.DragRayLengthVelocity значение 0.0f
272                   Записывает в InteractorData.DraggingTransformGizmoComponent значение nullptr
273                   Вызывает InteractorData.DragOperationComponent.Reset()
274                   Записывает в InteractorData.bIsDrivingVelocityOfSimulatedTransformables значение false
276                   Записывает в InteractorData.GizmoStartTransform значение OtherInteractorData->GizmoStartTransform
277                   Записывает в InteractorData.GizmoLastTransform значение InteractorData.GizmoTargetTransform = InteractorData.GizmoUnsnappedTargetTransform = InteractorData.GizmoInterpolationSnapshotTransform = InteractorData.GizmoStartTransform
278                   Записывает в InteractorData.GizmoStartLocalBounds значение OtherInteractorData->GizmoStartLocalBounds
279                   Записывает в InteractorData.GizmoSpaceFirstDragUpdateOffsetAlongAxis значение FVector::ZeroVector
280                   Записывает в InteractorData.LockedWorldDragMode значение ELockedWorldDragMode::Unlocked
281                   Записывает в InteractorData.GizmoScaleSinceDragStarted значение 0.0f
282                   Записывает в InteractorData.GizmoRotationRadiansSinceDragStarted значение 0.0f
283                   Записывает в InteractorData.GizmoSpaceDragDeltaFromStartOffset значение FVector::ZeroVector
285                   Вызывает WorldInteraction->SetDraggedSinceLastSelection( true )
286                   Вызывает WorldInteraction->SetLastDragGizmoStartTransform( InteractorData.GizmoStartTransform )
288                   Записывает в Action->bIsInputCaptured значение true
291                   Вызывает PlayHapticEffect( VI::DragHapticFeedbackStrength->GetFloat() )
293                 Иначе
298               Иначе
298                 Если ( OtherInteractorData != nullptr && OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo )
302                 Иначе
302                   Если ( OtherInteractorData != nullptr && OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
306                   Иначе
310                     Объявляет — const bool bOtherHandTryingToDrag = Actor != WorldInteraction->GetTransformGizmoActor() && OtherInteractorData != nullptr && OtherInteractorData->ClickingOnComponent.IsValid() && OtherInteractorData->ClickingOnComponent.Get()->GetOwner()->IsSelected() && OtherInteractorData->ClickingOnComponent.Get()->GetOwner() == HitResult.GetComponent()->GetOwner();
317                     Объявляет — FTrackingTransaction& TrackingTransaction = WorldInteraction->GetTrackingTransaction();
319                     Объявляет — bool bShouldDragSelected = false;
320                     Объявляет — bool bSelectionChanged = false;
321                     Если ( Actor == WorldInteraction->GetTransformGizmoActor() )
323                       Записывает в bShouldDragSelected значение true
324                       Записывает в bSelectionChanged значение false
326                     Иначе
329                       Объявляет — const bool bWasSelected = Actor->IsSelected();
332                       Объявляет — const bool bIsMarqueeSelect = ViewportClient.IsAltPressed() && ViewportClient.IsCtrlPressed();
335                       Объявляет — enum ESelectionModification { Replace, Toggle } SelectionModification = ESelectionModification::Replace;
342                       Объявляет — const bool bIsMouseCursorInteractor = this->IsA( UMouseCursorInteractor::StaticClass() );
343                       Если ( this->IsModifierPressed() && !bWasSelected )
345                         Записывает в SelectionModification значение ESelectionModification::Toggle
348                       Если ( !bIsMarqueeSelect )
350                         Если ( !bWasSelected && SelectionModification == ESelectionModification::Replace )
353                           Записывает в bSelectionChanged значение true
354                           Операция — TrackingTransaction.TransCount++
355                           Вызывает TrackingTransaction.Begin( LOCTEXT( "SelectActor", "Select Actor" ) )
357                           Вызывает GEditor->SelectNone( true, true )
358                           Вызывает GEditor->SelectActor( Actor, true, true )
360                         Иначе
360                           Если ( SelectionModification == ESelectionModification::Toggle )
362                             Операция — TrackingTransaction.TransCount++
363                             Вызывает TrackingTransaction.Begin( LOCTEXT( "ToggleActorSelection", "Toggle Actor Selection" ) )
365                             Вызывает GEditor->SelectActor( Actor, !Actor->IsSelected(), true )
366                             Записывает в bSelectionChanged значение true
370                       Записывает в bShouldDragSelected значение bOtherHandTryingToDrag || !bSelectionChanged
373                       Объявляет — const TArray< TUniquePtr< FViewportTransformable > >&Transformables = WorldInteraction->GetTransformables();
374                       Если (!bShouldDragSelected && Transformables.Num() == 1 && Transformables[0].Get()->ShouldBeCarried())
376                         Записывает в bShouldDragSelected значение true
380                     Если ( bShouldDragSelected && InteractorData.DraggingMode != EViewportInteractionDraggingMode::Interactable )
382                       Объявляет — UPrimitiveComponent* ClickedTransformGizmoComponent = nullptr;
384                       Объявляет — const bool bUsingGizmo = HitResult.GetComponent() != nullptr && HitResult.GetComponent()->GetOwner() == WorldInteraction->GetTransformGizmoActor();
387                       Если ( bUsingGizmo )
389                         Записывает в ClickedTransformGizmoComponent значение HitResult.GetComponent()
393                       Объявляет — const bool bIsPlacingNewObjects = false;
394                       Объявляет — const bool bAllowInterpolationWhenPlacing = true;
395                       Объявляет — const bool bShouldUseLaserImpactDrag = false;
396                       Объявляет — const bool bStartTransaction = !bSelectionChanged;
397                       Объявляет — const bool bWithGrabberSphere = false;
398                       Вызывает WorldInteraction->StartDragging( this, ClickedTransformGizmoComponent, HitResult.ImpactPoint, bIsPlacingNewObjects, bAllowInterpolationWhenPlacing, bShouldUseLaserImpactDrag, bStartTransaction, bWithGrabberSphere )
400                       Записывает в Action->bIsInputCaptured значение true
402                     Иначе
402                       Если ( bSelectionChanged )
405                         Вызывает TrackingTransaction.End()
408                         Вызывает PlayHapticEffect( VI::SelectionHapticFeedbackStrength->GetFloat() )
415       Иначе
415         Если ( Event == IE_Released )
417           Если ( InteractorData.ClickingOnComponent.IsValid() )
419             Записывает в bHandled значение true
420             Записывает в InteractorData.ClickingOnComponent значение nullptr
424           Если ( InteractorData.DraggingMode != EViewportInteractionDraggingMode::Nothing && !bIsDraggingWorld && !bIsDraggingWorldWithTwoHands )
428             Вызывает WorldInteraction->StopDragging( this )
429             Записывает в Action->bIsInputCaptured значение false
430             Записывает в bHandled значение true
435     Иначе
435       Если ( Action->ActionType == ViewportWorldActionTypes::WorldMovement )
437         Если ( Event == IE_Pressed )
440           Если ( OtherInteractor && OtherInteractor->GetInteractorData().DraggingMode == EViewportInteractionDraggingMode::World )
442             Записывает в InteractorData.DraggingMode значение InteractorData.LastDraggingMode = EViewportInteractionDraggingMode::AssistingDrag
443             Записывает в InteractorData.bWasAssistingDrag значение true
445           Иначе
448             Записывает в InteractorData.DraggingMode значение InteractorData.LastDraggingMode = EViewportInteractionDraggingMode::World
449             Записывает в InteractorData.bWasAssistingDrag значение false
451             Если ( OtherInteractor != nullptr )
454               Записывает в OtherInteractor->GetInteractorData().bWasAssistingDrag значение false
457               Записывает в OtherInteractor->GetInteractorData().DragTranslationVelocity значение FVector::ZeroVector
461           Записывает в InteractorData.bIsFirstDragUpdate значение true
462           Записывает в InteractorData.bDraggingWithGrabberSphere значение false
463           Записывает в InteractorData.DragRayLength значение 0.0f
464           Записывает в InteractorData.LastDragToLocation значение InteractorData.Transform.GetLocation()
465           Записывает в InteractorData.InteractorTransformAtDragStart значение InteractorData.Transform
466           Записывает в InteractorData.GrabberSphereLocationAtDragStart значение FVector::ZeroVector
467           Записывает в InteractorData.DragTranslationVelocity значение FVector::ZeroVector
468           Записывает в InteractorData.DragRayLengthVelocity значение 0.0f
469           Записывает в InteractorData.bIsDrivingVelocityOfSimulatedTransformables значение false
472           Записывает в InteractorData.DraggingTransformGizmoComponent значение nullptr
473           Вызывает InteractorData.DragOperationComponent.Reset()
474           Вызывает InteractorData.OptionalHandlePlacement.Reset()
475           Записывает в InteractorData.GizmoStartTransform значение FTransform::Identity
476           Записывает в InteractorData.GizmoStartLocalBounds значение FBox(ForceInit)
477           Записывает в InteractorData.GizmoLastTransform значение InteractorData.GizmoTargetTransform = InteractorData.GizmoUnsnappedTargetTransform = InteractorData.GizmoInterpolationSnapshotTransform = InteractorData.GizmoStartTransform
478           Записывает в InteractorData.LockedWorldDragMode значение ELockedWorldDragMode::Unlocked
479           Записывает в InteractorData.GizmoScaleSinceDragStarted значение 0.0f
480           Записывает в InteractorData.GizmoRotationRadiansSinceDragStarted значение 0.0f
481           Записывает в InteractorData.GizmoSpaceFirstDragUpdateOffsetAlongAxis значение FVector::ZeroVector
482           Записывает в InteractorData.GizmoSpaceDragDeltaFromStartOffset значение FVector::ZeroVector
484           Записывает в Action->bIsInputCaptured значение true
486         Иначе
486           Если ( Event == IE_Released )
488             Вызывает WorldInteraction->StopDragging( this )
490             Записывает в Action->bIsInputCaptured значение false
493       Иначе
493         Если ( Action->ActionType == ViewportWorldActionTypes::Delete )
495           Если ( Event == IE_Pressed )
497             Вызывает WorldInteraction->DeleteSelectedObjects()
499           Записывает в bHandled значение true
501         Иначе
501           Если ( Action->ActionType == ViewportWorldActionTypes::Redo )
503             Если ( Event == IE_Pressed || Event == IE_Repeat )
505               Вызывает WorldInteraction->Redo()
507             Записывает в bHandled значение true
509           Иначе
509             Если ( Action->ActionType == ViewportWorldActionTypes::Undo )
511               Если ( Event == IE_Pressed || Event == IE_Repeat )
513                 Вызывает WorldInteraction->Undo()
515               Записывает в bHandled значение true
519   Если ( !bHandled )
522     Объявляет — const bool bIsMarqueeSelect = ViewportClient.IsAltPressed() && ViewportClient.IsCtrlPressed();
525     Если ( !bIsMarqueeSelect && Action->ActionType == ViewportWorldActionTypes::SelectAndMove && Event == IE_Pressed )
527       Вызывает WorldInteraction->Deselect()
530     Вызывает WorldInteraction->OnViewportInteractionInputUnhandled().Broadcast( ViewportClient, this, *Action )
534 Возвращает bHandled
```

<a id="sym-1146120"></a>

## UViewportInteractor::HandleInputAxis

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 537 · function

```
bool UViewportInteractor::HandleInputAxis(FEditorViewportClient & ViewportClient,const FKey Key,const float Delta,const float DeltaTime)
```

AST · строки 537–571

```
539 Объявляет — bool bHandled = false;
540 Объявляет — FViewportActionKeyInput* KnownAction = KeyToActionMap.Find( Key );
541 Если ( KnownAction != nullptr )
543   Если (!KnownAction->bIsAxis)
545     Вызывает UE_LOGF(LogInput, Warning, "UViewportInteractor: %ls registered as key but handled as axis", *KnownAction->ActionType.ToString())
546     Записывает в KnownAction->bIsAxis значение true
549   Объявляет — FViewportActionKeyInput Action( KnownAction->ActionType );
551   Если ( !bHandled )
554     Вызывает PreviewInputAxis( ViewportClient, Action, Key, Delta, DeltaTime, bHandled )
557   Если (!bHandled)
560     Вызывает HandleInputAxis_BP( Action, Key, Delta, DeltaTime, bHandled )
563   Если ( !bHandled )
566     Вызывает HandleInputAxis( ViewportClient, Action, Key, Delta, DeltaTime, bHandled )
570 Возвращает bHandled
```

<a id="sym-1146121"></a>

## UViewportInteractor::AllowLaserSmoothing

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 573 · function

```
bool UViewportInteractor::AllowLaserSmoothing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 573–576

```
575 Возвращает true
```

<a id="sym-1146122"></a>

## UViewportInteractor::GetTransform

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 578 · function

```
FTransform UViewportInteractor::GetTransform() const
```

AST · строки 578–581

```
580 Возвращает InteractorData.Transform
```

<a id="sym-1146123"></a>

## UViewportInteractor::GetRoomSpaceTransform

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 583 · function

```
FTransform UViewportInteractor::GetRoomSpaceTransform() const
```

AST · строки 583–586

```
585 Возвращает InteractorData.RoomSpaceTransform
```

<a id="sym-1146124"></a>

## UViewportInteractor::GetLastTransform

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 588 · function

```
FTransform UViewportInteractor::GetLastTransform() const
```

AST · строки 588–591

```
590 Возвращает InteractorData.LastTransform
```

<a id="sym-1146125"></a>

## UViewportInteractor::GetLastRoomSpaceTransform

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 593 · function

```
FTransform UViewportInteractor::GetLastRoomSpaceTransform() const
```

AST · строки 593–596

```
595 Возвращает InteractorData.LastRoomSpaceTransform
```

<a id="sym-1146126"></a>

## UViewportInteractor::GetDraggingMode

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 598 · function

```
EViewportInteractionDraggingMode UViewportInteractor::GetDraggingMode() const
```

AST · строки 598–601

```
600 Возвращает InteractorData.DraggingMode
```

<a id="sym-1146127"></a>

## UViewportInteractor::GetLastDraggingMode

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 603 · function

```
EViewportInteractionDraggingMode UViewportInteractor::GetLastDraggingMode() const
```

AST · строки 603–606

```
605 Возвращает InteractorData.LastDraggingMode
```

<a id="sym-1146128"></a>

## UViewportInteractor::GetDragTranslationVelocity

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 608 · function

```
FVector UViewportInteractor::GetDragTranslationVelocity() const
```

AST · строки 608–611

```
610 Возвращает InteractorData.DragTranslationVelocity
```

<a id="sym-1146129"></a>

## UViewportInteractor::SetHoverLocation

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 613 · function

```
void UViewportInteractor::SetHoverLocation(const FVector & InHoverLocation)
```

Выполняет присваивание InteractorData.HoverLocation из InHoverLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 613–616

```
615 Записывает в InteractorData.HoverLocation значение InHoverLocation
```

<a id="sym-1146130"></a>

## UViewportInteractor::GetLaserPointer

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 618 · function

```
bool UViewportInteractor::GetLaserPointer(FVector & LaserPointerStart,FVector & LaserPointerEnd,const bool bEvenIfBlocked,const float LaserLengthOverride)
```

AST · строки 618–655

```
621 Если ( bEvenIfBlocked || !GetIsLaserBlocked() )
623   Объявляет — FTransform HandTransform;
624   Объявляет — FVector HandForwardVector;
625   Если (GetTransformAndForwardVector(HandTransform, HandForwardVector))
627     Записывает в LaserPointerStart значение HandTransform.GetLocation()
630     Если (!SavedLaserPointerEnd.IsSet())
632       Объявляет — const float LaserLength = LaserLengthOverride == 0.0f ? GetLaserPointerMaxLength() : LaserLengthOverride;
633       Объявляет — FVector FinalLaserPointerEnd = LaserPointerStart + HandForwardVector * LaserLength;
636       Если (WorldInteraction != nullptr && AllowLaserSmoothing() && VI::AllowLaserSmooth->GetInt() == 1)
638         Вызывает SmoothingOneEuroFilter.SetCutoffSlope(VI::LaserSmoothLag->GetFloat())
639         Вызывает SmoothingOneEuroFilter.SetMinCutoff(VI::LaserSmoothMinimumCutoff->GetFloat())
640         Записывает в FinalLaserPointerEnd значение SmoothingOneEuroFilter.Filter(FinalLaserPointerEnd, WorldInteraction->GetCurrentDeltaTime())
643       Записывает в LaserPointerEnd значение FinalLaserPointerEnd
644       Записывает в SavedLaserPointerEnd значение FinalLaserPointerEnd
646     Иначе
648       Записывает в LaserPointerEnd значение SavedLaserPointerEnd.GetValue()
651     Возвращает true
654 Возвращает false
```

<a id="sym-1146131"></a>

## UViewportInteractor::GetGrabberSphere

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 658 · function

```
bool UViewportInteractor::GetGrabberSphere(FSphere & OutGrabberSphere,const bool bEvenIfBlocked)
```

AST · строки 658–680

```
660 Записывает в OutGrabberSphere значение FSphere( 0 )
662 Если ( bAllowGrabberSphere )
664   Объявляет — FVector LaserPointerStart, LaserPointerEnd;
665   Если ( GetLaserPointer( LaserPointerStart, LaserPointerEnd, bEvenIfBlocked ) )
667     Объявляет — FTransform HandTransform;
668     Объявляет — FVector HandForwardVector;
669     Если ( GetTransformAndForwardVector( HandTransform, HandForwardVector ) )
671       Объявляет — const FVector GrabberSphereCenter = HandTransform.GetLocation() + HandForwardVector * VI::GrabberSphereOffset->GetFloat() * WorldInteraction->GetWorldScaleFactor();
673       Записывает в OutGrabberSphere значение FSphere( GrabberSphereCenter, VI::GrabberSphereRadius->GetFloat() * WorldInteraction->GetWorldScaleFactor() )
674       Возвращает true
679 Возвращает false
```

<a id="sym-1146132"></a>

## UViewportInteractor::GetLaserPointerMaxLength

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 683 · function

```
float UViewportInteractor::GetLaserPointerMaxLength() const
```

Возвращает результат VI::LaserPointerMaxLength->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает VI::LaserPointerMaxLength->GetFloat()
```

<a id="sym-1146133"></a>

## UViewportInteractor::ResetHoverState

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 688 · function

```
void UViewportInteractor::ResetHoverState()
```

AST · строки 688–693

```
690 Вызывает InteractorData.HoverLocation.Reset()
691 Записывает в InteractorData.HoveringOverTransformGizmoComponent значение nullptr
692 Вызывает SavedHitResult.Reset()
```

<a id="sym-1146134"></a>

## UViewportInteractor::GetHitResultFromLaserPointer

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 695 · function

```
FHitResult UViewportInteractor::GetHitResultFromLaserPointer(TArray<AActor * > * OptionalListOfIgnoredActors,const EHitResultGizmoFilterMode GizmoFilterMode,TArray<UClass * > * ObjectsInFrontOfGizmo,const bool bEvenIfBlocked,const float LaserLengthOverride)
```

AST · строки 695–812

```
698 Объявляет — FHitResult BestHitResult;
700 Если (SavedHitResult.IsSet() && OptionalListOfIgnoredActors != nullptr && !OptionalListOfIgnoredActors->Contains(SavedHitResult->HitObjectHandle.FetchActor()) && (SavedHitResultFilterMode.IsSet() && (GizmoFilterMode == SavedHitResultFilterMode.GetValue())))
702   Записывает в BestHitResult значение SavedHitResult.GetValue()
704 Иначе
706   Объявляет — FVector LaserPointerStart, LaserPointerEnd;
707   Если ( GetLaserPointer( LaserPointerStart, LaserPointerEnd, bEvenIfBlocked, LaserLengthOverride ) )
709     Объявляет — bool bActuallyIgnoreGizmos = (GizmoFilterMode == EHitResultGizmoFilterMode::NoGizmos);
710     Если ( !WorldInteraction->IsTransformGizmoVisible() )
712       Записывает в bActuallyIgnoreGizmos значение true
717     Объявляет — static TArray<AActor*> VolumeActors;
718     Вызывает VolumeActors.Reset()
719     Если (WorldInteraction->GetWorld() != nullptr)
721       Цикл — for( TActorIterator<AVolume> It( WorldInteraction->GetWorld(), AVolume::StaticClass() ); It; ++It )
723         Объявляет — AActor* Actor = *It;
724         Если ( IsValid(Actor) )
726           Вызывает VolumeActors.Add( Actor )
733     Цикл — for ( int32 PassIndex = bActuallyIgnoreGizmos ? 1 : 0; PassIndex < ((GizmoFilterMode == EHitResultGizmoFilterMode::GizmosOnly) ? 1 : 2); ++PassIndex )
735       Объявляет — const bool bOnlyEditorGizmos = ( PassIndex == 0 );
737       Объявляет — const bool bTraceComplex = true;
738       Объявляет — FCollisionQueryParams TraceParams( NAME_None, FCollisionQueryParams::GetUnknownStatId(), bTraceComplex, nullptr );
740       Если ( OptionalListOfIgnoredActors != nullptr )
742         Вызывает TraceParams.AddIgnoredActors( *OptionalListOfIgnoredActors )
745       Перебор — for( const TWeakObjectPtr<AActor>& ActorToIgnoreWeakPtr : WorldInteraction->GetActorsToExcludeFromHitTest() )
747         Объявляет — AActor* ActorToIgnore = ActorToIgnoreWeakPtr.Get();
748         Если ( ActorToIgnore != nullptr )
750           Вызывает TraceParams.AddIgnoredActor( ActorToIgnore )
754       Вызывает TraceParams.AddIgnoredActors( VolumeActors )
756       Объявляет — bool bHit = false;
757       Объявляет — FHitResult HitResult;
758       Если ( bOnlyEditorGizmos )
760         Объявляет — const FCollisionResponseParams& ResponseParam = FCollisionResponseParams::DefaultResponseParam;
761         Объявляет — const ECollisionChannel CollisionChannel = bOnlyEditorGizmos ? COLLISION_GIZMO : ECC_Visibility;
763         Записывает в bHit значение WorldInteraction->GetWorld()->LineTraceSingleByChannel( HitResult, LaserPointerStart, LaserPointerEnd, CollisionChannel, TraceParams, ResponseParam )
764         Если ( bHit )
766           Записывает в BestHitResult значение HitResult
769       Иначе
771         Объявляет — FCollisionObjectQueryParams EverythingButGizmos( FCollisionObjectQueryParams::AllObjects );
772         Вызывает EverythingButGizmos.RemoveObjectTypesToQuery( COLLISION_GIZMO )
773         Записывает в bHit значение WorldInteraction->GetWorld()->LineTraceSingleByObjectType( HitResult, LaserPointerStart, LaserPointerEnd, EverythingButGizmos, TraceParams )
775         Если ( bHit )
777           Записывает в InteractorData.bHitResultIsPriorityType значение false
778           Если ( !bOnlyEditorGizmos && ObjectsInFrontOfGizmo )
780             Перебор — for ( UClass* CurrentClass : *ObjectsInFrontOfGizmo )
782               Объявляет — bool bClassHasPriority = false;
783               Записывает в bClassHasPriority значение ( HitResult.GetComponent() != nullptr && HitResult.GetComponent()->IsA( CurrentClass ) ) || ( HitResult.HitObjectHandle.IsValid() && HitResult.HitObjectHandle.DoesRepresentClass( CurrentClass ) )
787               Если ( bClassHasPriority )
789                 Записывает в InteractorData.bHitResultIsPriorityType значение bClassHasPriority
790                 Выходит из ближайшего цикла или switch — break;
795           Объявляет — const bool bHitResultIsGizmo = HitResult.HitObjectHandle.IsValid() && HitResult.HitObjectHandle == WorldInteraction->GetTransformGizmoActor();
796           Если ( !BestHitResult.HitObjectHandle.IsValid() || InteractorData.bHitResultIsPriorityType || bHitResultIsGizmo )
800             Записывает в BestHitResult значение HitResult
807   Записывает в SavedHitResult значение BestHitResult
808   Записывает в SavedHitResultFilterMode значение GizmoFilterMode
811 Возвращает BestHitResult
```

<a id="sym-1146135"></a>

## UViewportInteractor::GetTransformAndForwardVector

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 814 · function

```
bool UViewportInteractor::GetTransformAndForwardVector(FTransform & OutHandTransform,FVector & OutForwardVector) const
```

AST · строки 814–820

```
816 Записывает в OutHandTransform значение InteractorData.Transform
817 Записывает в OutForwardVector значение OutHandTransform.GetRotation().Vector()
819 Возвращает true
```

<a id="sym-1146136"></a>

## UViewportInteractor::GetHoverLocation

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 822 · function

```
FVector UViewportInteractor::GetHoverLocation()
```

AST · строки 822–837

```
824 Объявляет — FVector Result = FVector::ZeroVector;
825 Если (InteractorData.HoverLocation.IsSet())
827   Записывает в Result значение InteractorData.HoverLocation.GetValue()
829 Иначе
831   Объявляет — FVector LaserStart, LaserEnd;
832   Вызывает GetLaserPointer(LaserStart, LaserEnd, true)
833   Записывает в Result значение LaserEnd
836 Возвращает Result
```

<a id="sym-1146137"></a>

## UViewportInteractor::IsHovering

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 839 · function

```
bool UViewportInteractor::IsHovering() const
```

Возвращает результат InteractorData.HoverLocation.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает InteractorData.HoverLocation.IsSet()
```

<a id="sym-1146138"></a>

## UViewportInteractor::IsHoveringOverGizmo

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 844 · function

```
bool UViewportInteractor::IsHoveringOverGizmo() const
```

Возвращает результат InteractorData.HoveringOverTransformGizmoComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает InteractorData.HoveringOverTransformGizmoComponent.IsValid()
```

<a id="sym-1146139"></a>

## UViewportInteractor::SetDraggingMode

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 849 · function

```
void UViewportInteractor::SetDraggingMode(const EViewportInteractionDraggingMode NewDraggingMode)
```

Выполняет присваивание InteractorData.DraggingMode из NewDraggingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 849–852

```
851 Записывает в InteractorData.DraggingMode значение NewDraggingMode
```

<a id="sym-1146140"></a>

## UViewportInteractor::GetActionWithName

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 854 · function

```
FViewportActionKeyInput * UViewportInteractor::GetActionWithName(const FName InActionName)
```

AST · строки 854–866

```
856 Объявляет — FViewportActionKeyInput* ResultedAction = nullptr;
857 Цикл — for ( auto It = KeyToActionMap.CreateIterator(); It; ++It )
859   Если ( It.Value().ActionType == InActionName )
861     Записывает в ResultedAction значение &(It->Value)
862     Выходит из ближайшего цикла или switch — break;
865 Возвращает ResultedAction
```

<a id="sym-1146141"></a>

## UViewportInteractor::GetDragHapticFeedbackStrength

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 868 · function

```
float UViewportInteractor::GetDragHapticFeedbackStrength() const
```

Возвращает результат VI::DragHapticFeedbackStrength->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–871

```
870 Возвращает VI::DragHapticFeedbackStrength->GetFloat()
```

<a id="sym-1146142"></a>

## UViewportInteractor::IsHoveringOverPriorityType

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 873 · function

```
bool UViewportInteractor::IsHoveringOverPriorityType() const
```

AST · строки 873–876

```
875 Возвращает InteractorData.bHitResultIsPriorityType
```

<a id="sym-1146143"></a>

## UViewportInteractor::IsHoveringOverSelectedActor

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 878 · function

```
bool UViewportInteractor::IsHoveringOverSelectedActor() const
```

AST · строки 878–897

```
880 Объявляет — bool bResult = false;
882 Если (InteractorData.LastHoveredActorComponent != nullptr && InteractorData.HoverLocation.IsSet())
884   Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
885   Цикл — for (FSelectionIterator SelectionIt(*SelectedActors); SelectionIt; ++SelectionIt)
887     Объявляет — AActor* Actor = CastChecked<AActor>(*SelectionIt);
888     Если (InteractorData.LastHoveredActorComponent->GetOwner() == Actor)
890       Записывает в bResult значение true
891       Выходит из ближайшего цикла или switch — break;
896 Возвращает bResult
```

<a id="sym-1146144"></a>

## UViewportInteractor::ResetLaserEnd

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 900 · function

```
void UViewportInteractor::ResetLaserEnd()
```

Передаёт управление SavedLaserPointerEnd.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 900–903

```
902 Вызывает SavedLaserPointerEnd.Reset()
```

<a id="sym-1146145"></a>

## UViewportInteractor::SetHitResultGizmoFilterMode

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 906 · function

```
void UViewportInteractor::SetHitResultGizmoFilterMode(EHitResultGizmoFilterMode newFilter)
```

Выполняет присваивание CurrentHitResultGizmoFilterMode из newFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–909

```
908 Записывает в CurrentHitResultGizmoFilterMode значение newFilter
```

<a id="sym-1146146"></a>

## UViewportInteractor::GetHitResultGizmoFilterMode

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 912 · function

```
EHitResultGizmoFilterMode UViewportInteractor::GetHitResultGizmoFilterMode() const
```

AST · строки 912–915

```
914 Возвращает CurrentHitResultGizmoFilterMode
```

<a id="sym-1146147"></a>

## UViewportInteractor::SetCanCarry

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 917 · function

```
void UViewportInteractor::SetCanCarry(const bool bInCanCarry)
```

Выполняет присваивание bCanCarry из bInCanCarry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 917–920

```
919 Записывает в bCanCarry значение bInCanCarry
```

<a id="sym-1146148"></a>

## UViewportInteractor::CanCarry

Source/Editor/ViewportInteraction/Private/ViewportInteractor.cpp, строка 922 · function

```
bool UViewportInteractor::CanCarry() const
```

AST · строки 922–925

```
924 Возвращает bCanCarry
```

<a id="sym-1146149"></a>

## UViewportTransformer::Init

Source/Editor/ViewportInteraction/Private/ViewportTransformer.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UViewportTransformer::Init(UViewportWorldInteraction * InitViewportWorldInteraction)
```

Выполняет присваивание this->ViewportWorldInteraction из InitViewportWorldInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в this->ViewportWorldInteraction значение InitViewportWorldInteraction
```

<a id="sym-1146150"></a>

## UViewportTransformer::Shutdown

Source/Editor/ViewportInteraction/Private/ViewportTransformer.cpp, строка 17 · function

```
void UViewportTransformer::Shutdown()
```

Выполняет присваивание this->ViewportWorldInteraction из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в this->ViewportWorldInteraction значение nullptr
```

<a id="sym-1146151"></a>

## DVector::DVector

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 125 · function

```
DVector::DVector()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1146152"></a>

## DVector::DVector

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 129 · function

```
DVector::DVector(const FVector & V)
```

AST · строки 129–132

```
130 Инициализирует — : X( V.X ), Y( V.Y ), Z( V.Z )
131 Пустое тело функции.
```

<a id="sym-1146153"></a>

## DVector::DVector

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 134 · function

```
DVector::DVector(double InX,double InY,double InZ)
```

AST · строки 134–137

```
135 Инициализирует — : X( InX ), Y( InY ), Z( InZ )
136 Пустое тело функции.
```

<a id="sym-1146154"></a>

## DVector::operator +

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 139 · function

```
DVector DVector::operator +(const DVector & V) const
```

Возвращает результат DVector с аргументами  X + V.X, Y + V.Y, Z + V.Z . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает DVector( X + V.X, Y + V.Y, Z + V.Z )
```

<a id="sym-1146155"></a>

## DVector::operator -

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 144 · function

```
DVector DVector::operator -(const DVector & V) const
```

Возвращает результат DVector с аргументами  X - V.X, Y - V.Y, Z - V.Z . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает DVector( X - V.X, Y - V.Y, Z - V.Z )
```

<a id="sym-1146156"></a>

## DVector::operator *

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 149 · function

```
DVector DVector::operator *(double Scale) const
```

Возвращает результат DVector с аргументами  X * Scale, Y * Scale, Z * Scale . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает DVector( X * Scale, Y * Scale, Z * Scale )
```

<a id="sym-1146157"></a>

## DVector::operator |

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 154 · function

```
double DVector::operator |(const DVector & V) const
```

AST · строки 154–157

```
156 Возвращает X*V.X + Y*V.Y + Z*V.Z
```

<a id="sym-1146158"></a>

## DVector::ToFVector

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 159 · function

```
FVector DVector::ToFVector() const
```

AST · строки 159–162

```
161 Возвращает FVector( ( float ) X, ( float ) Y, ( float ) Z )
```

<a id="sym-1146159"></a>

## SegmentDistToSegmentDouble

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 166 · function

```
void SegmentDistToSegmentDouble(DVector A1,DVector B1,DVector A2,DVector B2,DVector & OutP1,DVector & OutP2)
```

AST · строки 166–268

```
168 Объявляет — const double Epsilon = 1.e-10;
171 Объявляет — const DVector S1 = B1 - A1;
172 Объявляет — const DVector S2 = B2 - A2;
173 Объявляет — const DVector S3 = A1 - A2;
175 Объявляет — const double Dot11 = S1 | S1;
176 Объявляет — const double Dot22 = S2 | S2;
177 Объявляет — const double Dot12 = S1 | S2;
178 Объявляет — const double Dot13 = S1 | S3;
179 Объявляет — const double Dot23 = S2 | S3;
182 Объявляет — double N1, N2;
185 Объявляет — const double D = Dot11*Dot22 - Dot12*Dot12;
186 Объявляет — double D1 = D;
187 Объявляет — double D2 = D;
190 Если ( D < Epsilon )
193   Записывает в N1 значение 0.0
194   Записывает в D1 значение 1.0
195   Записывает в N2 значение Dot23
196   Записывает в D2 значение Dot22
198 Иначе
201   Записывает в N1 значение ( Dot12*Dot23 - Dot22*Dot13 )
202   Записывает в N2 значение ( Dot11*Dot23 - Dot12*Dot13 )
204   Если ( N1 < 0.0 )
207     Записывает в N1 значение 0.0
208     Записывает в N2 значение Dot23
209     Записывает в D2 значение Dot22
211   Иначе
211     Если ( N1 > D1 )
214       Записывает в N1 значение D1
215       Записывает в N2 значение Dot23 + Dot12
216       Записывает в D2 значение Dot22
220 Если ( N2 < 0.0 )
223   Записывает в N2 значение 0.0
226   Если ( -Dot13 < 0.0 )
228     Записывает в N1 значение 0.0
230   Иначе
230     Если ( -Dot13 > Dot11 )
232       Записывает в N1 значение D1
234     Иначе
236       Записывает в N1 значение -Dot13
237       Записывает в D1 значение Dot11
240 Иначе
240   Если ( N2 > D2 )
243     Записывает в N2 значение D2
246     Если ( ( -Dot13 + Dot12 ) < 0.0 )
248       Записывает в N1 значение 0.0
250     Иначе
250       Если ( ( -Dot13 + Dot12 ) > Dot11 )
252         Записывает в N1 значение D1
254       Иначе
256         Записывает в N1 значение ( -Dot13 + Dot12 )
257         Записывает в D1 значение Dot11
262 Объявляет — const double T1 = ( FMath::Abs( N1 ) < Epsilon ? 0.0 : N1 / D1 );
263 Объявляет — const double T2 = ( FMath::Abs( N2 ) < Epsilon ? 0.0 : N2 / D2 );
266 Записывает в OutP1 значение A1 + S1 * T1
267 Записывает в OutP2 значение A2 + S2 * T2
```

<a id="sym-1146160"></a>

## UViewportWorldInteraction::UViewportWorldInteraction

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 270 · function

```
UViewportWorldInteraction::UViewportWorldInteraction()
```

AST · строки 270–311

```
270 Инициализирует — : Super(), bDraggedSinceLastSelection( false ), LastDragGizmoStartTransform( FTransform::Identity ), TrackingTransaction( FTrackingTransaction() ), AppTimeEntered( FTimespan::Zero() ), DefaultOptionalViewportClient( nullptr ), LastFrameNumberInputWasPolled( 0 ), MotionControllerID( 0 ), // @todo ViewportInteraction: We only support a single controller, and we assume the first controller are the motion controls LastWorldToMetersScale( 100.0f ), bSkipInteractiveWorldMovementThisFrame( false ), RoomTransformToSetOnFrame(), LowSpeedInertiaDamping( VI::LowSpeedInertiaDamping->GetFloat() ), HighSpeedInertiaDamping( VI::HighSpeedInertiaDamping->GetFloat() ), bAreTransformablesMoving( false ), bIsInterpolatingTransformablesFromSnapshotTransform( false ), bFreezePlacementWhileInterpolatingTransformables( false ), TransformablesInterpolationStartTime( FTimespan::Zero() ), TransformablesInterpolationDuration( 1.0f ), TransformGizmoActor( nullptr ), TransformGizmoClass( APivotTransformGizmo::StaticClass() ), GizmoLocalBounds( FBox(ForceInit) ), bShouldTransformGizmoBeVisible( true ), TransformGizmoScale( VI::GizmoScaleInDesktop->GetFloat() ), GizmoType(), SnapGridActor( nullptr ), SnapGridMeshComponent( nullptr ), SnapGridMID( nullptr ), DraggedInteractable( nullptr ), DefaultMouseCursorInteractor( nullptr ), DefaultMouseCursorInteractorRefCount( 0 ), bIsInVR( false ), bUseInputPreprocessor( false ), bAllowWorldMovement( true ), CurrentDeltaTime(0.0f), bShouldSuppressCursor(false), CurrentTickNumber(0), AssetContainer(nullptr), bPlayNextRefreshTransformGizmoSound(true), InputProcessor()
310 Пустое тело функции.
```

<a id="sym-1146161"></a>

## UViewportWorldInteraction::Init

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 314 · function

```
void UViewportWorldInteraction::Init()
```

AST · строки 314–352

```
316 Вызывает InitColors()
318 Записывает в AppTimeEntered значение FTimespan::FromSeconds( FApp::GetCurrentTime() )
321 Записывает в AssetContainer значение LoadAssetContainer()
324 Вызывает SetTransformer( nullptr )
327 Вызывает SpawnTransformGizmoIfNeeded()
329 Объявляет — const bool bShouldBeVisible = false;
330 Объявляет — const bool bPropagateToChildren = true;
331 Вызывает TransformGizmoActor->GetRootComponent()->SetVisibility( bShouldBeVisible, bPropagateToChildren )
334 Вызывает GEditor->OnEditorClose().AddUObject( this, &UViewportWorldInteraction::Shutdown )
337 Вызывает this->AddMouseCursorInteractor()
339 Вызывает SetActive(true)
341 Вызывает CandidateActors.Reset()
344 Записывает в InputProcessor значение MakeShareable(new FViewportInteractionInputProcessor(this))
345 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
348 Вызывает GEditor->NoteSelectionChange()
349 Вызывает GEditor->SelectNone(true, true, false)
351 Записывает в CurrentTickNumber значение 0
```

<a id="sym-1146162"></a>

## UViewportWorldInteraction::InitColors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 354 · function

```
void UViewportWorldInteraction::InitColors()
```

AST · строки 354–365

```
356 Вызывает Colors.SetNumZeroed((int32)EColors::TotalCount)
358 Записывает в Colors[(int32)EColors::DefaultColor] значение FLinearColor(0.7f, 0.7f, 0.7f, 1.0f)
359 Записывает в Colors[(int32)EColors::Forward] значение AxisDisplayInfo::GetAxisColor(EAxisList::X)
360 Записывает в Colors[(int32)EColors::Right] значение AxisDisplayInfo::GetAxisColor(EAxisList::Y)
361 Записывает в Colors[(int32)EColors::Up] значение AxisDisplayInfo::GetAxisColor(EAxisList::Z)
362 Записывает в Colors[(int32)EColors::GizmoHover] значение FLinearColor::Yellow
363 Записывает в Colors[(int32)EColors::GizmoDragging] значение FLinearColor::Yellow
```

<a id="sym-1146163"></a>

## UViewportWorldInteraction::Shutdown

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 367 · function

```
void UViewportWorldInteraction::Shutdown()
```

AST · строки 367–425

```
369 Вызывает SetActive(false)
371 Если ( DefaultMouseCursorInteractorRefCount == 1 )
373   Вызывает this->ReleaseMouseCursorInteractor()
376 Вызывает DestroyActors()
377 Если (DefaultOptionalViewportClient != nullptr)
379   Вызывает DefaultOptionalViewportClient->ShowWidget(true)
380   Записывает в DefaultOptionalViewportClient значение nullptr
383 Записывает в AppTimeEntered значение FTimespan::Zero()
385 Перебор — for ( UViewportInteractor* Interactor : Interactors )
387   Вызывает Interactor->Shutdown()
388   Вызывает Interactor->MarkAsGarbage()
391 Вызывает Interactors.Empty()
392 Вызывает Transformables.Empty()
393 Вызывает Colors.Empty()
395 Вызывает OnHoverUpdateEvent.Clear()
396 Вызывает OnPreviewInputActionEvent.Clear()
397 Вызывает OnInputActionEvent.Clear()
398 Вызывает OnKeyInputEvent.Clear()
399 Вызывает OnAxisInputEvent.Clear()
400 Вызывает OnStopDraggingEvent.Clear()
402 Записывает в TransformGizmoActor значение nullptr
403 Записывает в SnapGridActor значение nullptr
404 Записывает в SnapGridMeshComponent значение nullptr
405 Записывает в SnapGridMID значение nullptr
406 Записывает в DraggedInteractable значение nullptr
407 Если ( ViewportTransformer != nullptr )
409   Вызывает ViewportTransformer->Shutdown()
410   Записывает в ViewportTransformer значение nullptr
413 Записывает в AssetContainer значение nullptr
415 Вызывает GizmoType.Reset()
418 Если (InputProcessor.IsValid() && FSlateApplication::IsInitialized())
420   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
421   Вызывает InputProcessor.Reset()
423 Вызывает USelection::SelectionChangedEvent.RemoveAll( this )
424 Вызывает GEditor->OnEditorClose().RemoveAll( this )
```

<a id="sym-1146164"></a>

## UViewportWorldInteraction::TransitionWorld

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 427 · function

```
void UViewportWorldInteraction::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 427–441

```
429 Вызывает check(NewWorld != nullptr)
431 Вызывает Super::TransitionWorld(NewWorld, TransitionState)
433 Если (TransitionState == EEditorWorldExtensionTransitionState::TransitionAll || TransitionState == EEditorWorldExtensionTransitionState::TransitionNonPIEOnly)
436   Перебор — for (UViewportInteractor* Interactor : Interactors)
438     Вызывает Interactor->Rename(nullptr, NewWorld->PersistentLevel)
```

<a id="sym-1146165"></a>

## UViewportWorldInteraction::EnteredSimulateInEditor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 443 · function

```
void UViewportWorldInteraction::EnteredSimulateInEditor()
```

Передаёт управление GEditor->NoteSelectionChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 443–447

```
446 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1146166"></a>

## UViewportWorldInteraction::LeftSimulateInEditor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 449 · function

```
void UViewportWorldInteraction::LeftSimulateInEditor(UWorld * SimulateWorld)
```

Передаёт управление GEditor->NoteSelectionChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 449–453

```
452 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1146167"></a>

## UViewportWorldInteraction::OnEditorClosed

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 455 · function

```
void UViewportWorldInteraction::OnEditorClosed()
```

AST · строки 455–461

```
457 Если ( IsActive() )
459   Вызывает Shutdown()
```

<a id="sym-1146168"></a>

## UViewportWorldInteraction::Tick

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 463 · function

```
void UViewportWorldInteraction::Tick(float DeltaSeconds)
```

AST · строки 463–502

```
465 Записывает в CurrentDeltaTime значение DeltaSeconds
467 Если ( RoomTransformToSetOnFrame.IsSet() )
469   Объявляет — const uint32 SetOnFrameNumber = RoomTransformToSetOnFrame.GetValue().Get<1>();
470   Если ( SetOnFrameNumber == CurrentTickNumber )
472     Объявляет — const FTransform& NewRoomTransform = RoomTransformToSetOnFrame.GetValue().Get<0>();
473     Вызывает SetRoomTransform( NewRoomTransform )
474     Вызывает RoomTransformToSetOnFrame.Reset()
478 Вызывает OnPreWorldInteractionTickEvent.Broadcast( DeltaSeconds )
481 Вызывает PollInputIfNeeded()
484 Вызывает HoverTick( DeltaSeconds )
486 Вызывает InteractionTick( DeltaSeconds )
489 Перебор — for ( UViewportInteractor* Interactor : Interactors )
491   Вызывает Interactor->Tick( DeltaSeconds )
494 Вызывает OnPostWorldInteractionTickEvent.Broadcast( DeltaSeconds )
496 Перебор — for (UViewportInteractor* Interactor : Interactors)
498   Вызывает Interactor->ResetLaserEnd()
501 Операция — CurrentTickNumber++
```

<a id="sym-1146169"></a>

## UViewportWorldInteraction::AddInteractor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 504 · function

```
void UViewportWorldInteraction::AddInteractor(UViewportInteractor * Interactor)
```

AST · строки 504–508

```
506 Вызывает Interactor->SetWorldInteraction( this )
507 Вызывает Interactors.AddUnique( Interactor )
```

<a id="sym-1146170"></a>

## UViewportWorldInteraction::RemoveInteractor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 510 · function

```
void UViewportWorldInteraction::RemoveInteractor(UViewportInteractor * Interactor)
```

AST · строки 510–515

```
512 Вызывает Interactor->Shutdown()
513 Вызывает Interactor->RemoveOtherInteractor()
514 Вызывает Interactors.Remove( Interactor )
```

<a id="sym-1146171"></a>

## UViewportWorldInteraction::SetTransformer

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 518 · function

```
void UViewportWorldInteraction::SetTransformer(UViewportTransformer * NewTransformer)
```

AST · строки 518–539

```
521 Объявляет — const bool bNewObjectsSelected = false;
522 Вызывает SetTransformables( TArray< TUniquePtr< class FViewportTransformable > >(), bNewObjectsSelected )
524 Если ( ViewportTransformer != nullptr )
526   Вызывает ViewportTransformer->Shutdown()
527   Записывает в ViewportTransformer значение nullptr
530 Записывает в ViewportTransformer значение NewTransformer
532 Если ( ViewportTransformer == nullptr )
534   Записывает в ViewportTransformer значение NewObject<UActorTransformer>()
536 Вызывает check( ViewportTransformer != nullptr )
538 Вызывает ViewportTransformer->Init( this )
```

<a id="sym-1146172"></a>

## UViewportWorldInteraction::SetTransformables

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 542 · function

```
void UViewportWorldInteraction::SetTransformables(TArray<TUniquePtr<class FViewportTransformable>> && NewTransformables,const bool bNewObjectsSelected)
```

AST · строки 542–563

```
545 Записывает в bDraggedSinceLastSelection значение false
546 Записывает в LastDragGizmoStartTransform значение FTransform::Identity
547 Записывает в bIsInterpolatingTransformablesFromSnapshotTransform значение false
548 Записывает в bFreezePlacementWhileInterpolatingTransformables значение false
549 Записывает в TransformablesInterpolationStartTime значение FTimespan::Zero()
550 Записывает в TransformablesInterpolationDuration значение 1.0f
554 Перебор — for( UViewportInteractor* Interactor : Interactors )
556   Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
557   Записывает в InteractorData.LastDraggingMode значение EViewportInteractionDraggingMode::Nothing
560 Записывает в Transformables значение MoveTemp( NewTransformables )
562 Вызывает RefreshTransformGizmo( bNewObjectsSelected )
```

<a id="sym-1146173"></a>

## UViewportWorldInteraction::SetDefaultOptionalViewportClient

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 565 · function

```
void UViewportWorldInteraction::SetDefaultOptionalViewportClient(const TSharedPtr<class FEditorViewportClient> & InEditorViewportClient)
```

AST · строки 565–572

```
567 Если (InEditorViewportClient.IsValid())
569   Записывает в DefaultOptionalViewportClient значение InEditorViewportClient.Get()
570   Вызывает DefaultOptionalViewportClient->ShowWidget(false)
```

<a id="sym-1146174"></a>

## UViewportWorldInteraction::PairInteractors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 574 · function

```
void UViewportWorldInteraction::PairInteractors(UViewportInteractor * FirstInteractor,UViewportInteractor * SecondInteractor)
```

AST · строки 574–578

```
576 Вызывает FirstInteractor->SetOtherInteractor( SecondInteractor )
577 Вызывает SecondInteractor->SetOtherInteractor( FirstInteractor )
```

<a id="sym-1146175"></a>

## UViewportWorldInteraction::InputKey

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 580 · function

```
bool UViewportWorldInteraction::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 580–623

```
582 Объявляет — bool bWasHandled = false;
584 Если ( IsActive() && !bWasHandled )
586   Вызывает check( InViewportClient != nullptr )
589   Объявляет — FInputEventState InputState( InViewportClient->Viewport, Key, Event );
590   Объявляет — const bool bAltOrbitDragging = InputState.IsAltButtonPressed() && !InputState.IsCtrlButtonPressed() && !InputState.IsShiftButtonPressed() && Key == EKeys::LeftMouseButton;
591   Если ( !bAltOrbitDragging )
593     Вызывает OnKeyInputEvent.Broadcast(InViewportClient, Key, Event, bWasHandled)
595     Если ( !bWasHandled || !IsActive() )
597       Перебор — for( UViewportInteractor* Interactor : Interactors )
599         Записывает в bWasHandled значение Interactor->HandleInputKey( *InViewportClient, Key, Event )
602         Если ( bWasHandled || !IsActive() )
604           Выходит из ближайшего цикла или switch — break;
611 Если ( bWasHandled )
614   Объявляет — FInputEventState InputState( InViewportClient->Viewport, Key, Event );
615   Объявляет — const bool bMarqueeSelecting = InputState.IsAltButtonPressed() && InputState.IsCtrlButtonPressed() && Key == EKeys::LeftMouseButton;
616   Если ( bMarqueeSelecting )
618     Записывает в bWasHandled значение false
622 Возвращает bWasHandled
```

<a id="sym-1146176"></a>

## UViewportWorldInteraction::PreprocessedInputKey

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 625 · function

```
bool UViewportWorldInteraction::PreprocessedInputKey(const FKey Key,const EInputEvent Event)
```

AST · строки 625–633

```
627 Если ( DefaultOptionalViewportClient != nullptr && bUseInputPreprocessor == true )
629   Возвращает InputKey( DefaultOptionalViewportClient, DefaultOptionalViewportClient->Viewport, Key, Event )
632 Возвращает false
```

<a id="sym-1146177"></a>

## UViewportWorldInteraction::InputAxis

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 635 · function

```
bool UViewportWorldInteraction::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 635–660

```
637 Объявляет — bool bWasHandled = false;
639 Если ( IsActive() )
641   Вызывает check( InViewportClient != nullptr )
642   Вызывает OnAxisInputEvent.Broadcast( InViewportClient, ControllerId, Key, Delta, DeltaTime, bWasHandled )
644   Если ( !bWasHandled || !IsActive() )
646     Перебор — for( UViewportInteractor* Interactor : Interactors )
648       Записывает в bWasHandled значение Interactor->HandleInputAxis( *InViewportClient, Key, Delta, DeltaTime )
651       Если ( bWasHandled || !IsActive() )
653         Выходит из ближайшего цикла или switch — break;
659 Возвращает bWasHandled
```

<a id="sym-1146178"></a>

## UViewportWorldInteraction::PreprocessedInputAxis

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 662 · function

```
bool UViewportWorldInteraction::PreprocessedInputAxis(const int32 ControllerId,const FKey Key,const float Delta,const double DeltaTime)
```

AST · строки 662–670

```
664 Если ( DefaultOptionalViewportClient != nullptr && bUseInputPreprocessor == true )
666   Возвращает InputAxis( DefaultOptionalViewportClient, DefaultOptionalViewportClient->Viewport, ControllerId, Key, Delta, (float)DeltaTime )
669 Возвращает false
```

<a id="sym-1146179"></a>

## UViewportWorldInteraction::GetRoomTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 672 · function

```
FTransform UViewportWorldInteraction::GetRoomTransform() const
```

AST · строки 672–683

```
674 Объявляет — FTransform RoomTransform;
675 Если ( DefaultOptionalViewportClient != nullptr )
677   Записывает в RoomTransform значение FTransform( DefaultOptionalViewportClient->GetViewRotation().Quaternion(), DefaultOptionalViewportClient->GetViewLocation(), FVector( 1.0f ) )
682 Возвращает RoomTransform
```

<a id="sym-1146180"></a>

## UViewportWorldInteraction::GetRoomSpaceHeadTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 685 · function

```
FTransform UViewportWorldInteraction::GetRoomSpaceHeadTransform() const
```

AST · строки 685–701

```
687 Объявляет — FTransform HeadTransform = FTransform::Identity;
688 Если ( HaveHeadTransform() )
690   Объявляет — FQuat RoomSpaceHeadOrientation;
691   Объявляет — FVector RoomSpaceHeadLocation;
692   Вызывает GEngine->XRSystem->GetCurrentPose( IXRTrackingSystem::HMDDeviceId, /* Out */ RoomSpaceHeadOrientation, /* Out */ RoomSpaceHeadLocation )
694   Записывает в HeadTransform значение FTransform( RoomSpaceHeadOrientation, RoomSpaceHeadLocation, FVector( 1.0f ) )
700 Возвращает HeadTransform
```

<a id="sym-1146181"></a>

## UViewportWorldInteraction::GetHeadTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 703 · function

```
FTransform UViewportWorldInteraction::GetHeadTransform() const
```

AST · строки 703–706

```
705 Возвращает GetRoomSpaceHeadTransform() * GetRoomTransform()
```

<a id="sym-1146182"></a>

## UViewportWorldInteraction::SetHeadTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 708 · function

```
void UViewportWorldInteraction::SetHeadTransform(const FTransform & NewHeadTransform)
```

AST · строки 708–734

```
710 Если (DefaultOptionalViewportClient != nullptr)
712   Объявляет — FRotator UseRotation( NewHeadTransform.GetRotation().Rotator() );
715   Объявляет — double YawDifference = GetHeadTransform().GetRotation().Rotator().Yaw - UseRotation.Yaw;
716   Записывает в UseRotation.Yaw значение GetRoomTransform().GetRotation().Rotator().Yaw - YawDifference
717   Записывает в UseRotation.Pitch значение 0.0f
718   Записывает в UseRotation.Roll значение 0.0f
720   Объявляет — FVector Location( NewHeadTransform.GetLocation() );
722   Объявляет — FVector HMDLocationOffset( GetRoomSpaceHeadTransform().GetLocation() * FVector( 1.0f, 1.0f, 1.0f ) );
725   Записывает в HMDLocationOffset значение UseRotation.RotateVector( HMDLocationOffset )
727   Обновляет Location операцией -= с HMDLocationOffset
729   Объявляет — FTransform NewRoomTransform;
730   Вызывает NewRoomTransform.SetLocation( Location )
731   Вызывает NewRoomTransform.SetRotation( UseRotation.Quaternion() )
732   Записывает в RoomTransformToSetOnFrame значение MakeTuple( NewRoomTransform, CurrentTickNumber + 1 )
```

<a id="sym-1146183"></a>

## UViewportWorldInteraction::HaveHeadTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 736 · function

```
bool UViewportWorldInteraction::HaveHeadTransform() const
```

AST · строки 736–739

```
738 Возвращает DefaultOptionalViewportClient != nullptr && GEngine->XRSystem.IsValid() && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabled()
```

<a id="sym-1146184"></a>

## UViewportWorldInteraction::SetRoomTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 742 · function

```
void UViewportWorldInteraction::SetRoomTransform(const FTransform & NewRoomTransform)
```

AST · строки 742–753

```
744 Если ( DefaultOptionalViewportClient != nullptr )
746   Вызывает DefaultOptionalViewportClient->SetViewLocation( NewRoomTransform.GetLocation() )
747   Вызывает DefaultOptionalViewportClient->SetViewRotation( NewRoomTransform.GetRotation().Rotator() )
750   Объявляет — const bool bDollyCamera = false;
751   Вызывает DefaultOptionalViewportClient->MoveViewportCamera( FVector::ZeroVector, FRotator::ZeroRotator, bDollyCamera )
```

<a id="sym-1146185"></a>

## UViewportWorldInteraction::SetRoomTransformForNextFrame

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 755 · function

```
void UViewportWorldInteraction::SetRoomTransformForNextFrame(const FTransform & NewRoomTransform)
```

AST · строки 755–759

```
757 Записывает в RoomTransformToSetOnFrame значение MakeTuple(NewRoomTransform, CurrentTickNumber + 1)
```

<a id="sym-1146186"></a>

## UViewportWorldInteraction::GetWorldScaleFactor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 761 · function

```
float UViewportWorldInteraction::GetWorldScaleFactor() const
```

AST · строки 761–771

```
763 Если (GetWorld() && GetWorld()->GetWorldSettings())
765   Возвращает GetWorld()->GetWorldSettings()->WorldToMeters / 100.0f
767 Иначе
769   Возвращает 1.0f
```

<a id="sym-1146187"></a>

## UViewportWorldInteraction::GetDefaultOptionalViewportClient

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 773 · function

```
FEditorViewportClient * UViewportWorldInteraction::GetDefaultOptionalViewportClient() const
```

AST · строки 773–776

```
775 Возвращает DefaultOptionalViewportClient
```

<a id="sym-1146188"></a>

## UViewportWorldInteraction::Undo

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 778 · function

```
void UViewportWorldInteraction::Undo()
```

AST · строки 778–783

```
780 Вызывает PlaySound(AssetContainer->UndoSound, TransformGizmoActor->GetActorLocation())
781 Записывает в bPlayNextRefreshTransformGizmoSound значение false
782 Вызывает ExecCommand(FString("TRANSACTION UNDO"))
```

<a id="sym-1146189"></a>

## UViewportWorldInteraction::Redo

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 785 · function

```
void UViewportWorldInteraction::Redo()
```

AST · строки 785–790

```
787 Вызывает PlaySound(AssetContainer->RedoSound, TransformGizmoActor->GetActorLocation())
788 Записывает в bPlayNextRefreshTransformGizmoSound значение false
789 Вызывает ExecCommand(FString("TRANSACTION REDO"))
```

<a id="sym-1146190"></a>

## UViewportWorldInteraction::DeleteSelectedObjects

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 792 · function

```
void UViewportWorldInteraction::DeleteSelectedObjects()
```

AST · строки 792–798

```
794 Если (FLevelEditorActionCallbacks::Delete_CanExecute())
796   Вызывает ExecCommand(FString("DELETE"))
```

<a id="sym-1146191"></a>

## UViewportWorldInteraction::Copy

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 800 · function

```
void UViewportWorldInteraction::Copy()
```

AST · строки 800–806

```
802 Если (FLevelEditorActionCallbacks::Copy_CanExecute())
804   Вызывает ExecCommand(FString("EDIT COPY"))
```

<a id="sym-1146192"></a>

## UViewportWorldInteraction::Paste

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 808 · function

```
void UViewportWorldInteraction::Paste()
```

AST · строки 808–815

```
810 Если (FLevelEditorActionCallbacks::Paste_CanExecute())
813   Вызывает ExecCommand(FString("EDIT PASTE"))
```

<a id="sym-1146193"></a>

## UViewportWorldInteraction::Duplicate

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 817 · function

```
void UViewportWorldInteraction::Duplicate()
```

AST · строки 817–823

```
819 Если (FLevelEditorActionCallbacks::Duplicate_CanExecute())
821   Вызывает ExecCommand(FString("DUPLICATE"))
```

<a id="sym-1146194"></a>

## UViewportWorldInteraction::Deselect

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 825 · function

```
void UViewportWorldInteraction::Deselect()
```

Передаёт управление GEditor->SelectNone с аргументами  true, true . Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает GEditor->SelectNone( true, true )
```

<a id="sym-1146195"></a>

## UViewportWorldInteraction::HoverTick

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 830 · function

```
void UViewportWorldInteraction::HoverTick(const float DeltaTime)
```

AST · строки 830–931

```
832 Перебор — for ( UViewportInteractor* Interactor : Interactors )
834   Объявляет — bool bWasHandled = false;
835   Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
837   Вызывает Interactor->ResetHoverState()
839   Объявляет — FHitResult HitHoverResult = Interactor->GetHitResultFromLaserPointer();
841   Объявляет — const bool bIsHoveringOverTransformGizmo = HitHoverResult.HitObjectHandle.IsValid() && HitHoverResult.HitObjectHandle == TransformGizmoActor;
846   Если ( !bIsHoveringOverTransformGizmo )
848     Объявляет — FVector HoverImpactPoint = FVector::ZeroVector;
849     Вызывает OnHoverUpdateEvent.Broadcast( Interactor, /* In/Out */ HoverImpactPoint, /* In/Out */ bWasHandled )
850     Если ( bWasHandled )
852       Вызывает Interactor->SetHoverLocation(HoverImpactPoint)
856   Если ( !bWasHandled )
858     Объявляет — UActorComponent* NewHoveredActorComponent = nullptr;
860     Если ( HitHoverResult.HitObjectHandle.IsValid() )
862       Объявляет — USceneComponent* HoveredActorComponent = HitHoverResult.GetComponent();
864       Если ( HoveredActorComponent && IsInteractableComponent( HoveredActorComponent ) )
866         Объявляет — AActor* Actor = HitHoverResult.HitObjectHandle.FetchActor();
867         Вызывает HoveredObjects.Add( FViewportHoverTarget( Actor ) )
869         Вызывает Interactor->SetHoverLocation(HitHoverResult.ImpactPoint)
871         Записывает в bWasHandled значение true
873         Если ( Actor == TransformGizmoActor )
875           Записывает в NewHoveredActorComponent значение HoveredActorComponent
876           Записывает в InteractorData.HoveringOverTransformGizmoComponent значение HoveredActorComponent
877           Записывает в InteractorData.HoverHapticCheckLastHoveredGizmoComponent значение HitHoverResult.GetComponent()
879         Иначе
883           Если (Actor->GetClass()->ImplementsInterface(UViewportInteractableInterface::StaticClass()))
885             Объявляет — IViewportInteractableInterface* Interactable = (IViewportInteractableInterface*)Actor->GetInterfaceAddress(UViewportInteractableInterface::StaticClass());
888             Записывает в NewHoveredActorComponent значение HoveredActorComponent
891             Если ( NewHoveredActorComponent != InteractorData.LastHoveredActorComponent && !IsOtherInteractorHoveringOverComponent( Interactor, NewHoveredActorComponent ) )
893               Вызывает Interactable->OnHoverEnter( Interactor, HitHoverResult )
896             Вызывает Interactable->OnHover( Interactor )
904     Если ( InteractorData.LastHoveredActorComponent != nullptr && ( InteractorData.LastHoveredActorComponent != NewHoveredActorComponent || NewHoveredActorComponent == nullptr ) && !IsOtherInteractorHoveringOverComponent( Interactor, NewHoveredActorComponent ) )
907       Объявляет — AActor* HoveredActor = InteractorData.LastHoveredActorComponent->GetOwner();
908       Если ( HoveredActor )
912         Если (HoveredActor->GetClass()->ImplementsInterface(UViewportInteractableInterface::StaticClass()))
914           Объявляет — IViewportInteractableInterface* Interactable = (IViewportInteractableInterface*)HoveredActor->GetInterfaceAddress(UViewportInteractableInterface::StaticClass());
917           Вызывает Interactable->OnHoverLeave( Interactor, NewHoveredActorComponent )
923     Записывает в InteractorData.LastHoveredActorComponent значение NewHoveredActorComponent
926   Если (InteractorData.LastHoveredActorComponent == nullptr && HitHoverResult.GetComponent() != nullptr)
928     Записывает в InteractorData.LastHoveredActorComponent значение HitHoverResult.GetComponent()
```

<a id="sym-1146196"></a>

## UViewportWorldInteraction::InteractionTick

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 933 · function

```
void UViewportWorldInteraction::InteractionTick(const float DeltaTime)
```

AST · строки 933–1544

```
935 Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FPlatformTime::Seconds() );
936 Объявляет — const float WorldToMetersScale = GetWorld()->GetWorldSettings()->WorldToMeters;
940 Если ( DefaultOptionalViewportClient != nullptr )
942   Объявляет — const bool bUseEditorSelectionHoverFeedback = GEditor != NULL && GetDefault<ULevelEditorViewportSettings>()->bEnableViewportHoverFeedback;
943   Если ( bUseEditorSelectionHoverFeedback && DefaultOptionalViewportClient->IsLevelEditorClient())
945     Объявляет — FLevelEditorViewportClient* LevelEditorViewportClient = static_cast<FLevelEditorViewportClient*>( DefaultOptionalViewportClient );
946     Вызывает LevelEditorViewportClient->UpdateHoveredObjects( HoveredObjects )
950 Вызывает HoveredObjects.Reset()
953 Объявляет — const float WorldScaleFactor = GetWorldScaleFactor();
956 Объявляет — UViewportInteractor* DraggingWithInteractor = nullptr;
957 Объявляет — UViewportInteractor* AssistingDragWithInteractor = nullptr;
959 Перебор — for ( UViewportInteractor* Interactor : Interactors )
961   Объявляет — bool bCanSlideRayLength = false;
962   Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
964   Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
968     Вызывает check( DraggingWithInteractor == nullptr )
969     Записывает в DraggingWithInteractor значение Interactor
971     Если (!InteractorData.bDraggingWithGrabberSphere)
973       Записывает в bCanSlideRayLength значение true
977   Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::AssistingDrag )
979     Вызывает check( AssistingDragWithInteractor == nullptr )
980     Записывает в AssistingDragWithInteractor значение Interactor
982     Если ( !InteractorData.bDraggingWithGrabberSphere )
984       Записывает в bCanSlideRayLength значение true
988   Если ( bCanSlideRayLength )
990     Вызывает Interactor->CalculateDragRay( InteractorData.DragRayLength, InteractorData.DragRayLengthVelocity )
994 Объявляет — UViewportInteractor* InertiaFromInteractor = nullptr;
995 Перебор — for ( UViewportInteractor* Interactor : Interactors )
997   Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
999   Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact || ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::World && bAllowWorldMovement ) )
1005     Объявляет — UViewportInteractor* OtherInteractor = nullptr;
1006     Если ( AssistingDragWithInteractor != nullptr )
1008       Записывает в OtherInteractor значение AssistingDragWithInteractor
1011     Объявляет — UViewportInteractor* OtherInteractorThatWasAssistingDrag = GetOtherInteractorIntertiaContribute( Interactor );
1013     Объявляет — FVector DraggedTo = InteractorData.Transform.GetLocation();
1014     Объявляет — FVector DragDelta = DraggedTo - InteractorData.LastTransform.GetLocation();
1015     Объявляет — FVector DragDeltaFromStart = DraggedTo - InteractorData.ImpactLocationAtDragStart;
1017     Объявляет — FVector OtherHandDraggedTo = FVector::ZeroVector;
1018     Объявляет — FVector OtherHandDragDelta = FVector::ZeroVector;
1019     Объявляет — FVector OtherHandDragDeltaFromStart = FVector::ZeroVector;
1020     Если ( OtherInteractor != nullptr )
1022       Записывает в OtherHandDraggedTo значение OtherInteractor->GetInteractorData().Transform.GetLocation()
1023       Записывает в OtherHandDragDelta значение OtherHandDraggedTo - OtherInteractor->GetInteractorData().LastTransform.GetLocation()
1024       Записывает в OtherHandDragDeltaFromStart значение DraggedTo - OtherInteractor->GetInteractorData().ImpactLocationAtDragStart
1026     Иначе
1026       Если ( OtherInteractorThatWasAssistingDrag != nullptr )
1028         Записывает в OtherHandDragDelta значение OtherInteractorThatWasAssistingDrag->GetInteractorData().DragTranslationVelocity
1029         Записывает в OtherHandDraggedTo значение OtherInteractorThatWasAssistingDrag->GetInteractorData().LastDragToLocation + OtherHandDragDelta
1030         Записывает в OtherHandDragDeltaFromStart значение OtherHandDraggedTo - OtherInteractorThatWasAssistingDrag->GetInteractorData().ImpactLocationAtDragStart
1034     Объявляет — FVector LaserPointerStart = InteractorData.Transform.GetLocation();
1035     Объявляет — FVector LaserPointerDirection = InteractorData.Transform.GetUnitAxis( EAxis::X );
1036     Объявляет — FVector LaserPointerEnd = InteractorData.Transform.GetLocation();
1038     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
1043       Если ( InteractorData.bDraggingWithGrabberSphere )
1045         Объявляет — FSphere GrabberSphere;
1046         Если ( Interactor->GetGrabberSphere( /* Out */ GrabberSphere ) )
1050           Объявляет — const FVector RotatedOffsetFromSphereCenterAtDragStart = InteractorData.ImpactLocationAtDragStart - InteractorData.GrabberSphereLocationAtDragStart;
1051           Объявляет — const FVector UnrotatedOffsetFromSphereCenterAtDragStart = InteractorData.InteractorTransformAtDragStart.GetRotation().UnrotateVector( RotatedOffsetFromSphereCenterAtDragStart );
1052           Записывает в DraggedTo значение GrabberSphere.Center + InteractorData.Transform.GetRotation().RotateVector( UnrotatedOffsetFromSphereCenterAtDragStart )
1054           Объявляет — const FVector WorldSpaceDragDelta = DraggedTo - InteractorData.LastDragToLocation;
1055           Записывает в DragDelta значение WorldSpaceDragDelta
1056           Записывает в InteractorData.DragTranslationVelocity значение WorldSpaceDragDelta
1058           Объявляет — const FVector WorldSpaceDeltaFromStart = DraggedTo - InteractorData.ImpactLocationAtDragStart;
1059           Записывает в DragDeltaFromStart значение WorldSpaceDeltaFromStart
1061           Записывает в InteractorData.LastDragToLocation значение DraggedTo
1064           Вызывает Interactor->SetHoverLocation(DraggedTo)
1066         Иначе
1069           Вызывает StopDragging( Interactor )
1072       Иначе
1072         Если ( Interactor->GetLaserPointer( /* Out */ LaserPointerStart, /* Out */ LaserPointerEnd ) )
1074           Записывает в LaserPointerDirection значение ( LaserPointerEnd - LaserPointerStart ).GetSafeNormal()
1076           Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
1079             Объявляет — FVector HitLocation = FVector::ZeroVector;
1080             Объявляет — bool bHitSomething = FindPlacementPointUnderLaser( Interactor, /* Out */ HitLocation );
1081             Если ( !bHitSomething )
1083               Записывает в HitLocation значение LaserPointerStart + LaserPointerDirection * InteractorData.DragRayLength
1086             Если ( InteractorData.bIsFirstDragUpdate || !bFreezePlacementWhileInterpolatingTransformables || !bIsInterpolatingTransformablesFromSnapshotTransform )
1088               Записывает в InteractorData.DragRayLength значение ( LaserPointerStart - HitLocation ).Size()
1089               Записывает в DraggedTo значение HitLocation
1094               Если ( !bIsInterpolatingTransformablesFromSnapshotTransform )
1096                 Объявляет — const FVector WorldSpaceDragDelta = InteractorData.bIsFirstDragUpdate ? FVector::ZeroVector : ( DraggedTo - InteractorData.LastDragToLocation );
1097                 Объявляет — const double ScaledDragDistance = WorldSpaceDragDelta.Size() * WorldScaleFactor;
1098                 Если ( ScaledDragDistance >= VI::DragAtLaserImpactInterpolationThreshold->GetFloat() )
1100                   Записывает в bIsInterpolatingTransformablesFromSnapshotTransform значение true
1101                   Записывает в bFreezePlacementWhileInterpolatingTransformables значение true
1102                   Записывает в TransformablesInterpolationStartTime значение CurrentTime
1103                   Записывает в TransformablesInterpolationDuration значение VI::DragAtLaserImpactInterpolationDuration->GetFloat()
1106                   Записывает в InteractorData.GizmoInterpolationSnapshotTransform значение InteractorData.GizmoLastTransform
1110             Иначе
1113               Вызывает check( bFreezePlacementWhileInterpolatingTransformables )
1114               Записывает в DraggedTo значение InteractorData.LastDragToLocation
1117           Иначе
1119             Записывает в DraggedTo значение LaserPointerStart + LaserPointerDirection * InteractorData.DragRayLength
1122           Объявляет — const FVector WorldSpaceDragDelta = DraggedTo - InteractorData.LastDragToLocation;
1123           Записывает в DragDelta значение WorldSpaceDragDelta
1124           Записывает в InteractorData.DragTranslationVelocity значение WorldSpaceDragDelta
1126           Объявляет — const FVector WorldSpaceDeltaFromStart = DraggedTo - InteractorData.ImpactLocationAtDragStart;
1127           Записывает в DragDeltaFromStart значение WorldSpaceDeltaFromStart
1129           Записывает в InteractorData.LastDragToLocation значение DraggedTo
1132           Вызывает Interactor->SetHoverLocation(FMath::ClosestPointOnLine(LaserPointerStart, LaserPointerEnd, DraggedTo))
1134         Иначе
1137           Вызывает StopDragging( Interactor )
1140       Если ( OtherInteractor != nullptr )
1142         Объявляет — FVector OtherHandLaserPointerStart, OtherHandLaserPointerEnd;
1143         Если ( OtherInteractor->GetLaserPointer( /* Out */ OtherHandLaserPointerStart, /* Out */ OtherHandLaserPointerEnd ) )
1145           Объявляет — FViewportInteractorData& OtherInteractorData = OtherInteractor->GetInteractorData();
1147           Объявляет — const FVector OtherHandLaserPointerDirection = ( OtherHandLaserPointerEnd - OtherHandLaserPointerStart ).GetSafeNormal();
1148           Записывает в OtherHandDraggedTo значение OtherHandLaserPointerStart + OtherHandLaserPointerDirection * OtherInteractorData.DragRayLength
1150           Объявляет — const FVector OtherHandWorldSpaceDragDelta = OtherHandDraggedTo - OtherInteractorData.LastDragToLocation;
1151           Записывает в OtherHandDragDelta значение OtherHandWorldSpaceDragDelta
1152           Записывает в OtherInteractorData.DragTranslationVelocity значение OtherHandWorldSpaceDragDelta
1154           Объявляет — const FVector OtherHandWorldSpaceDeltaFromStart = OtherHandDraggedTo - OtherInteractorData.ImpactLocationAtDragStart;
1155           Записывает в OtherHandDragDeltaFromStart значение OtherHandWorldSpaceDeltaFromStart
1157           Записывает в OtherInteractorData.LastDragToLocation значение OtherHandDraggedTo
1160           Вызывает OtherInteractor->SetHoverLocation(OtherHandDraggedTo)
1162         Иначе
1165           Вызывает StopDragging( OtherInteractor )
1169     Иначе
1169       Если ( ensure( InteractorData.DraggingMode == EViewportInteractionDraggingMode::World ) )
1174         Объявляет — const FVector RoomSpaceUnscaledHandLocation = ( InteractorData.RoomSpaceTransform.GetLocation() / WorldToMetersScale ) * LastWorldToMetersScale;
1175         Объявляет — const FVector RoomSpaceUnscaledHandDelta = ( RoomSpaceUnscaledHandLocation - InteractorData.LastRoomSpaceTransform.GetLocation() );
1178         Записывает в DraggedTo значение InteractorData.LastRoomSpaceTransform.GetLocation() + RoomSpaceUnscaledHandDelta
1180         Записывает в InteractorData.DragTranslationVelocity значение RoomSpaceUnscaledHandDelta
1181         Записывает в DragDelta значение RoomSpaceUnscaledHandDelta
1183         Записывает в InteractorData.LastDragToLocation значение DraggedTo
1186         Если ( OtherInteractor != nullptr )
1188           Объявляет — FViewportInteractorData& OtherInteractorData = OtherInteractor->GetInteractorData();
1190           Объявляет — const FVector OtherHandRoomSpaceUnscaledLocation = ( OtherInteractorData.RoomSpaceTransform.GetLocation() / WorldToMetersScale ) * LastWorldToMetersScale;
1191           Объявляет — const FVector OtherHandRoomSpaceUnscaledHandDelta = ( OtherHandRoomSpaceUnscaledLocation - OtherInteractorData.LastRoomSpaceTransform.GetLocation() );
1193           Записывает в OtherHandDraggedTo значение OtherInteractorData.LastRoomSpaceTransform.GetLocation() + OtherHandRoomSpaceUnscaledHandDelta
1195           Записывает в OtherInteractorData.DragTranslationVelocity значение OtherHandRoomSpaceUnscaledHandDelta
1196           Записывает в OtherHandDragDelta значение OtherHandRoomSpaceUnscaledHandDelta
1198           Записывает в OtherInteractorData.LastDragToLocation значение OtherHandDraggedTo
1203     Объявляет — const bool bIsMouseCursorInteractor = Cast<UMouseCursorInteractor>( Interactor ) != nullptr;
1206     Объявляет — const FVector RoomSpaceHandDelta = bIsMouseCursorInteractor ? ( DragDelta ) : // For the mouse cursor the interactor origin won't change unless the camera moves, so just test the distance we dragged instead. ( InteractorData.RoomSpaceTransform.GetLocation() - InteractorData.LastRoomSpaceTransform.GetLocation() );
1209     Если ( RoomSpaceHandDelta.Size() < VI::MinVelocityForInertia->GetFloat() * WorldScaleFactor )
1211       Записывает в InteractorData.DragTranslationVelocity значение FVector::ZeroVector
1213     Если ( AssistingDragWithInteractor != nullptr )
1215       Объявляет — FViewportInteractorData& AssistingOtherInteractorData = AssistingDragWithInteractor->GetInteractorData();
1216       Объявляет — const FVector OtherHandRoomSpaceHandDelta = ( AssistingOtherInteractorData.RoomSpaceTransform.GetLocation() - AssistingOtherInteractorData.LastRoomSpaceTransform.GetLocation() );
1217       Если ( OtherHandRoomSpaceHandDelta.Size() < VI::MinVelocityForInertia->GetFloat() * WorldScaleFactor )
1219         Записывает в AssistingOtherInteractorData.DragTranslationVelocity значение FVector::ZeroVector
1225     Объявляет — UViewportDragOperation* DragOperation = nullptr;
1226     Если (InteractorData.DragOperationComponent.IsValid())
1228       Объявляет — UViewportDragOperationComponent* DragOperationComponent = InteractorData.DragOperationComponent.Get();
1229       Если (DragOperationComponent->GetDragOperation() == nullptr)
1231         Вызывает DragOperationComponent->StartDragOperation()
1233       Записывает в DragOperation значение DragOperationComponent->GetDragOperation()
1236     Объявляет — const FVector OldViewLocation = DefaultOptionalViewportClient != nullptr ? DefaultOptionalViewportClient->GetViewLocation() : FVector::ZeroVector;
1239     Объявляет — const bool bWithTwoHands = ( OtherInteractor != nullptr || OtherInteractorThatWasAssistingDrag != nullptr );
1240     Объявляет — const bool bIsLaserPointerValid = true;
1241     Объявляет — FVector UnsnappedDraggedTo = FVector::ZeroVector;
1242     Вызывает UpdateDragging( DeltaTime, InteractorData.bIsFirstDragUpdate, Interactor, InteractorData.DraggingMode, DragOperation, bWithTwoHands, InteractorData.OptionalHandlePlacement, DragDelta, OtherHandDragDelta, DraggedTo, OtherHandDraggedTo, DragDeltaFromStart, OtherHandDragDeltaFromStart, LaserPointerStart, LaserPointerDirection, Interactor->GetLaserPointerMaxLength(), bIsLaserPointerValid, InteractorData.GizmoStartTransform, InteractorData.GizmoLastTransform, InteractorData.GizmoTargetTransform, InteractorData.GizmoUnsnappedTargetTransform, InteractorData.GizmoInterpolationSnapshotTransform, InteractorData.GizmoStartLocalBounds, InteractorData.DraggingTransformGizmoComponent.Get(), /* In/Out */ InteractorData.GizmoSpaceFirstDragUpdateOffsetAlongAxis, /* In/Out */ InteractorData.GizmoSpaceDragDeltaFromStartOffset, /* In/Out */ InteractorData.LockedWorldDragMode, /* In/Out */ InteractorData.GizmoScaleSinceDragStarted, /* In/Out */ InteractorData.GizmoRotationRadiansSinceDragStarted, InteractorData.bIsDrivingVelocityOfSimulatedTransformables, /* Out */ UnsnappedDraggedTo )
1278     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo )
1280       Записывает в InteractorData.HoverLocation значение FMath::ClosestPointOnSegment( UnsnappedDraggedTo, LaserPointerStart, LaserPointerEnd )
1283     Если ( OtherInteractorThatWasAssistingDrag != nullptr )
1285       Записывает в OtherInteractorThatWasAssistingDrag->GetInteractorData().LastDragToLocation значение OtherHandDraggedTo
1288       Объявляет — const bool bVelocitySensitive = InteractorData.DraggingMode == EViewportInteractionDraggingMode::World;
1289       Вызывает ApplyVelocityDamping( OtherInteractorThatWasAssistingDrag->GetInteractorData().DragTranslationVelocity, bVelocitySensitive )
1293     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::World )
1295       Объявляет — const FVector NewViewLocation = DefaultOptionalViewportClient != nullptr ? DefaultOptionalViewportClient->GetViewLocation() : FVector::ZeroVector;
1299       Объявляет — const float RoomSpaceHapticTranslationInterval = 25.0f;
1300       Объявляет — const float WorldSpaceHapticTranslationInterval = RoomSpaceHapticTranslationInterval * WorldScaleFactor;
1302       Объявляет — bool bCrossedGridLine = false;
1303       Цикл — for( int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex )
1305         Объявляет — const int32 OldGridCellIndex = FMath::TruncToInt32( OldViewLocation[ AxisIndex ] / WorldSpaceHapticTranslationInterval );
1306         Объявляет — const int32 NewGridCellIndex = FMath::TruncToInt32( NewViewLocation[ AxisIndex ] / WorldSpaceHapticTranslationInterval );
1307         Если ( OldGridCellIndex != NewGridCellIndex )
1309           Записывает в bCrossedGridLine значение true
1313       Если ( bCrossedGridLine )
1316         Объявляет — const float ForceFeedbackStrength = VI::GridHapticFeedbackStrength->GetFloat();
1317         Вызывает Interactor->PlayHapticEffect( ForceFeedbackStrength )
1318         Если ( bWithTwoHands )
1320           Вызывает Interactor->GetOtherInteractor()->PlayHapticEffect( ForceFeedbackStrength )
1325   Иначе
1325     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::Interactable )
1327       Если ( DraggedInteractable )
1329         Объявляет — UViewportDragOperationComponent* DragOperationComponent = DraggedInteractable->GetDragOperationComponent();
1330         Если ( DragOperationComponent )
1332           Объявляет — UViewportDragOperation* DragOperation = DragOperationComponent->GetDragOperation();
1333           Если ( DragOperation )
1335             Вызывает DragOperation->ExecuteDrag( Interactor, DraggedInteractable )
1339       Иначе
1341         Записывает в InteractorData.DraggingMode значение EViewportInteractionDraggingMode::Nothing
1345     Иначе
1347       Если ( (!InteractorData.DragTranslationVelocity.IsNearlyZero( VI::DragTranslationVelocityStopEpsilon->GetFloat() ) || bIsInterpolatingTransformablesFromSnapshotTransform) && !InteractorData.bWasAssistingDrag && // If we were only assisting, let the other hand take care of doing the update !InteractorData.bIsDrivingVelocityOfSimulatedTransformables )
1351         Если ( InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
1355           Записывает в InertiaFromInteractor значение Interactor
1358         Объявляет — const FVector DragDelta = InteractorData.DragTranslationVelocity;
1359         Объявляет — const FVector DraggedTo = InteractorData.LastDragToLocation + DragDelta;
1360         Объявляет — const FVector DragDeltaFromStart = DraggedTo - InteractorData.ImpactLocationAtDragStart;
1362         Объявляет — UViewportInteractor* OtherInteractorThatWasAssistingDrag = GetOtherInteractorIntertiaContribute( Interactor );
1364         Объявляет — const bool bWithTwoHands = ( OtherInteractorThatWasAssistingDrag != nullptr );
1366         Объявляет — FVector OtherHandDragDelta = FVector::ZeroVector;
1367         Объявляет — FVector OtherHandDragDeltaFromStart = FVector::ZeroVector;
1368         Объявляет — FVector OtherHandDraggedTo = FVector::ZeroVector;
1369         Если ( bWithTwoHands )
1371           Объявляет — FViewportInteractorData& OtherInteractorThatWasAssistingDragData = OtherInteractorThatWasAssistingDrag->GetInteractorData();
1372           Записывает в OtherHandDragDelta значение OtherInteractorThatWasAssistingDragData.DragTranslationVelocity
1373           Записывает в OtherHandDraggedTo значение OtherInteractorThatWasAssistingDragData.LastDragToLocation + OtherHandDragDelta
1374           Записывает в OtherHandDragDeltaFromStart значение OtherHandDraggedTo - OtherInteractorThatWasAssistingDragData.ImpactLocationAtDragStart
1377         Объявляет — const bool bIsLaserPointerValid = false;
1378         Объявляет — FVector UnsnappedDraggedTo = FVector::ZeroVector;
1379         Вызывает UpdateDragging( DeltaTime, InteractorData.bIsFirstDragUpdate, Interactor, InteractorData.LastDraggingMode, InteractorData.LastDragOperation, bWithTwoHands, InteractorData.OptionalHandlePlacement, DragDelta, OtherHandDragDelta, DraggedTo, OtherHandDraggedTo, DragDeltaFromStart, OtherHandDragDeltaFromStart, FVector::ZeroVector, // No valid laser pointer during inertia FVector::ZeroVector, // No valid laser pointer during inertia 0.0f, // No valid laser pointer during inertia bIsLaserPointerValid, InteractorData.GizmoStartTransform, InteractorData.GizmoLastTransform, InteractorData.GizmoTargetTransform, InteractorData.GizmoUnsnappedTargetTransform, InteractorData.GizmoInterpolationSnapshotTransform, InteractorData.GizmoStartLocalBounds, InteractorData.DraggingTransformGizmoComponent.Get(), /* In/Out */ InteractorData.GizmoSpaceFirstDragUpdateOffsetAlongAxis, /* In/Out */ InteractorData.GizmoSpaceDragDeltaFromStartOffset, /* In/Out */ InteractorData.LockedWorldDragMode, /* In/Out */ InteractorData.GizmoScaleSinceDragStarted, /* In/Out */ InteractorData.GizmoRotationRadiansSinceDragStarted, InteractorData.bIsDrivingVelocityOfSimulatedTransformables, /* Out */ UnsnappedDraggedTo )
1412         Записывает в InteractorData.LastDragToLocation значение DraggedTo
1413         Объявляет — const bool bVelocitySensitive = InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::World;
1414         Вызывает ApplyVelocityDamping( InteractorData.DragTranslationVelocity, bVelocitySensitive )
1416         Если ( OtherInteractorThatWasAssistingDrag != nullptr )
1418           Объявляет — FViewportInteractorData& OtherInteractorThatWasAssistingDragData = OtherInteractorThatWasAssistingDrag->GetInteractorData();
1419           Записывает в OtherInteractorThatWasAssistingDragData.LastDragToLocation значение OtherHandDraggedTo
1420           Вызывает ApplyVelocityDamping( OtherInteractorThatWasAssistingDragData.DragTranslationVelocity, bVelocitySensitive )
1423       Иначе
1425         Записывает в InteractorData.DragTranslationVelocity значение FVector::ZeroVector
1432 Объявляет — const bool bSmoothSnappingEnabled = IsSmoothSnappingEnabled();
1433 Если ( bAreTransformablesMoving && ( bSmoothSnappingEnabled || bIsInterpolatingTransformablesFromSnapshotTransform ) )
1435   Объявляет — const float SmoothSnapSpeed = VI::SmoothSnapSpeed->GetFloat();
1436   Объявляет — const bool bUseElasticSnapping = bSmoothSnappingEnabled && VI::ElasticSnap->GetInt() > 0 && DraggingWithInteractor != nullptr && // Only while we're still dragging stuff! VI::ActorSnap->GetInt() == 0;
1440   Объявляет — const float ElasticSnapStrength = VI::ElasticSnapStrength->GetFloat();
1442   Объявляет — float InterpProgress = 1.0f;
1443   Объявляет — const bool bWasInterpolationNeeded = bIsInterpolatingTransformablesFromSnapshotTransform;
1444   Объявляет — bool bDidInterpolationFinishThisUpdate = false;
1445   Если ( bIsInterpolatingTransformablesFromSnapshotTransform )
1447     Записывает в InterpProgress значение FMath::Clamp( (float)( CurrentTime - TransformablesInterpolationStartTime ).GetTotalSeconds() / TransformablesInterpolationDuration, 0.0f, 1.0f )
1448     Если ( InterpProgress >= 1.0f - KINDA_SMALL_NUMBER )
1451       Записывает в bIsInterpolatingTransformablesFromSnapshotTransform значение false
1452       Записывает в bFreezePlacementWhileInterpolatingTransformables значение false
1453       Записывает в bDidInterpolationFinishThisUpdate значение true
1457   Объявляет — bool bIsStillSmoothSnapping = false;
1459   Объявляет — UViewportInteractor* TransformingInteractor = DraggingWithInteractor != nullptr ? DraggingWithInteractor : InertiaFromInteractor;
1460   Если ( TransformingInteractor != nullptr )
1462     Объявляет — FViewportInteractorData& InteractorData = TransformingInteractor->GetInteractorData();
1464     Объявляет — FTransform ActualGizmoTargetTransform = InteractorData.GizmoTargetTransform;
1469     Если ( bUseElasticSnapping )
1471       Вызывает ActualGizmoTargetTransform.BlendWith( InteractorData.GizmoUnsnappedTargetTransform, ElasticSnapStrength )
1474     Объявляет — FTransform InterpolatedGizmoTransform = ActualGizmoTargetTransform;
1475     Если ( !ActualGizmoTargetTransform.Equals( InteractorData.GizmoLastTransform, 0.0f ) )
1478       Если ( ActualGizmoTargetTransform.Equals( InteractorData.GizmoLastTransform, KINDA_SMALL_NUMBER ) )
1480         Записывает в InterpolatedGizmoTransform значение InteractorData.GizmoLastTransform = ActualGizmoTargetTransform
1482       Иначе
1484         Записывает в bIsStillSmoothSnapping значение true
1486         Вызывает InterpolatedGizmoTransform.Blend( InteractorData.GizmoLastTransform, ActualGizmoTargetTransform, FMath::Min( 1.0f, SmoothSnapSpeed * FMath::Min( DeltaTime, 1.0f / 30.0f ) ) )
1491       Записывает в InteractorData.GizmoLastTransform значение InterpolatedGizmoTransform
1494     Если ( bIsInterpolatingTransformablesFromSnapshotTransform )
1496       Вызывает InterpolatedGizmoTransform.BlendWith( InteractorData.GizmoInterpolationSnapshotTransform, 1.0f - InterpProgress )
1499     Перебор — for ( TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables )
1501       Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
1506       Объявляет — const bool bSweep = false;
1507       Вызывает Transformable.ApplyTransform( Transformable.StartTransform * InteractorData.GizmoStartTransform.Inverse() * InterpolatedGizmoTransform, bSweep )
1512   Если ( bAreTransformablesMoving && DraggingWithInteractor == nullptr && InertiaFromInteractor == nullptr && ( !bWasInterpolationNeeded || bDidInterpolationFinishThisUpdate ) && !bIsStillSmoothSnapping )
1518     Вызывает FinishedMovingTransformables()
1521 Иначе
1525   Если ( bAreTransformablesMoving && DraggingWithInteractor == nullptr && InertiaFromInteractor == nullptr )
1529     Вызывает FinishedMovingTransformables()
1538 Объявляет — const bool bNewObjectsSelected = false;
1539 Вызывает RefreshTransformGizmo( bNewObjectsSelected )
1543 Записывает в LastWorldToMetersScale значение WorldToMetersScale
```

<a id="sym-1146197"></a>

## UViewportWorldInteraction::IsInteractableComponent

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1546 · function

```
bool UViewportWorldInteraction::IsInteractableComponent(const UActorComponent * Component) const
```

AST · строки 1546–1561

```
1548 Объявляет — bool bResult = false;
1551 Если (Component != nullptr)
1553   Объявляет — const UPrimitiveComponent* ComponentAsPrimitive = Cast<UPrimitiveComponent>(Component);
1554   Если (ComponentAsPrimitive != nullptr)
1556     Записывает в bResult значение (ComponentAsPrimitive->bSelectable == true)
1560 Возвращает bResult
```

<a id="sym-1146198"></a>

## UViewportWorldInteraction::GetTransformGizmoActor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1563 · function

```
ABaseTransformGizmo * UViewportWorldInteraction::GetTransformGizmoActor()
```

AST · строки 1563–1567

```
1565 Вызывает SpawnTransformGizmoIfNeeded()
1566 Возвращает TransformGizmoActor
```

<a id="sym-1146199"></a>

## UViewportWorldInteraction::SetDraggedSinceLastSelection

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1569 · function

```
void UViewportWorldInteraction::SetDraggedSinceLastSelection(const bool bNewDraggedSinceLastSelection)
```

Выполняет присваивание bDraggedSinceLastSelection из bNewDraggedSinceLastSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1569–1572

```
1571 Записывает в bDraggedSinceLastSelection значение bNewDraggedSinceLastSelection
```

<a id="sym-1146200"></a>

## UViewportWorldInteraction::SetLastDragGizmoStartTransform

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1574 · function

```
void UViewportWorldInteraction::SetLastDragGizmoStartTransform(const FTransform NewLastDragGizmoStartTransform)
```

Выполняет присваивание LastDragGizmoStartTransform из NewLastDragGizmoStartTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1574–1577

```
1576 Записывает в LastDragGizmoStartTransform значение NewLastDragGizmoStartTransform
```

<a id="sym-1146201"></a>

## UViewportWorldInteraction::GetInteractors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1579 · function

```
const TArray<UViewportInteractor * > & UViewportWorldInteraction::GetInteractors() const
```

Границы Ctags · строки 1579–1582

```
1581 Возвращает Interactors
```

<a id="sym-1146202"></a>

## UViewportWorldInteraction::UpdateDragging

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 1585 · function

```
BEGIN_FUNCTION_BUILD_OPTIMIZATION void UViewportWorldInteraction::UpdateDragging(const float DeltaTime,bool & bIsFirstDragUpdate,UViewportInteractor * Interactor,const EViewportInteractionDraggingMode DraggingMode,UViewportDragOperation * DragOperation,const bool bWithTwoHands,const TOptional<FTransformGizmoHandlePlacement> OptionalHandlePlacement,const FVector & DragDelta,const FVector & OtherHandDragDelta,const FVector & DraggedTo,const FVector & OtherHandDraggedTo,const FVector & DragDeltaFromStart,const FVector & OtherHandDragDeltaFromStart,const FVector & LaserPointerStart,const FVector & LaserPointerDirection,const float LaserPointerMaxLength,const bool bIsLaserPointerValid,const FTransform & GizmoStartTransform,FTransform & GizmoLastTransform,FTransform & GizmoTargetTransform,FTransform & GizmoUnsnappedTargetTransform,const FTransform & GizmoInterpolationSnapshotTransform,const FBox & GizmoStartLocalBounds,const USceneComponent * const DraggingTransformGizmoComponent,FVector & GizmoSpaceFirstDragUpdateOffsetAlongAxis,FVector & DragDeltaFromStartOffset,ELockedWorldDragMode & LockedWorldDragMode,float & GizmoScaleSinceDragStarted,float & GizmoRotationRadiansSinceDragStarted,bool & bIsDrivingVelocityOfSimulatedTransformables,FVector & OutUnsnappedDraggedTo)
```

AST · строки 1585–2111

```
1622 Объявляет — bool bMovedTransformGizmo = false;
1628 Объявляет — bool bShouldApplyVelocitiesFromDrag = false;
1630 Объявляет — const ECoordSystem CoordSystem = GetTransformGizmoCoordinateSpace();
1635 Объявляет — const bool bLocalSpaceSnapping = CoordSystem == COORD_Local && DraggingMode != EViewportInteractionDraggingMode::TransformablesAtLaserImpact;
1638 Объявляет — const FVector SnapGridBase = ( DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact || bLocalSpaceSnapping ) ? FVector::ZeroVector : GizmoStartTransform.GetLocation();
1642 Если (DragOperation != nullptr && DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo)
1645   Объявляет — FVector OutClosestPointOnLaser;
1646   Объявляет — FVector ConstrainedDragDeltaFromStart = ComputeConstrainedDragDeltaFromStart( bIsFirstDragUpdate, DragOperation->bPlaneConstraint, OptionalHandlePlacement, DragDeltaFromStart, LaserPointerStart, LaserPointerDirection, bIsLaserPointerValid, GizmoStartTransform, LaserPointerMaxLength, /* In/Out */ GizmoSpaceFirstDragUpdateOffsetAlongAxis, /* In/Out */ DragDeltaFromStartOffset, /* Out */ OutClosestPointOnLaser);
1661   Записывает в OutUnsnappedDraggedTo значение GizmoStartTransform.GetLocation() + OutClosestPointOnLaser
1664   Объявляет — const FVector DesiredGizmoLocation = GizmoStartTransform.GetLocation() + ConstrainedDragDeltaFromStart;
1666   Объявляет — FDraggingTransformableData DragData;
1667   Записывает в DragData.Interactor значение Interactor
1668   Записывает в DragData.WorldInteraction значение this
1669   Записывает в DragData.OptionalHandlePlacement значение OptionalHandlePlacement
1670   Записывает в DragData.DragDelta значение DragDelta
1671   Записывает в DragData.ConstrainedDragDelta значение ConstrainedDragDeltaFromStart
1672   Записывает в DragData.OtherHandDragDelta значение OtherHandDragDelta
1673   Записывает в DragData.DraggedTo значение DraggedTo
1674   Записывает в DragData.OtherHandDraggedTo значение OtherHandDraggedTo
1675   Записывает в DragData.DragDeltaFromStart значение DragDeltaFromStart
1676   Записывает в DragData.OtherHandDragDeltaFromStart значение OtherHandDragDeltaFromStart
1677   Записывает в DragData.LaserPointerStart значение LaserPointerStart
1678   Записывает в DragData.LaserPointerDirection значение LaserPointerDirection
1679   Записывает в DragData.GizmoStartTransform значение GizmoStartTransform
1680   Записывает в DragData.GizmoLastTransform значение GizmoLastTransform
1681   Записывает в DragData.OutGizmoUnsnappedTargetTransform значение GizmoUnsnappedTargetTransform
1682   Записывает в DragData.OutUnsnappedDraggedTo значение OutUnsnappedDraggedTo
1683   Записывает в DragData.GizmoStartLocalBounds значение GizmoStartLocalBounds
1684   Записывает в DragData.GizmoCoordinateSpace значение GetTransformGizmoCoordinateSpace()
1685   Записывает в DragData.PassDraggedTo значение DesiredGizmoLocation
1687   Вызывает DragOperation->ExecuteDrag(DragData)
1689   Записывает в GizmoTargetTransform значение GizmoUnsnappedTargetTransform
1690   Если (DragData.bAllowSnap)
1693     Если (DragData.bOutTranslated && (AreAligningToActors() || FSnappingUtils::IsSnapToGridEnabled()))
1695       Объявляет — const FVector ResultLocation = SnapLocation(bLocalSpaceSnapping, DragData.OutGizmoUnsnappedTargetTransform.GetLocation(), GizmoStartTransform, SnapGridBase, true /*bShouldConstrainMovement*/, ConstrainedDragDeltaFromStart);
1701       Вызывает GizmoTargetTransform.SetLocation(ResultLocation)
1705     Если (DragData.bOutRotated && FSnappingUtils::IsRotationSnapEnabled())
1707       Объявляет — FRotator RotationToSnap = DragData.OutGizmoUnsnappedTargetTransform.GetRotation().Rotator();
1708       Вызывает FSnappingUtils::SnapRotatorToGrid(RotationToSnap)
1709       Вызывает GizmoTargetTransform.SetRotation(RotationToSnap.Quaternion())
1713     Если (DragData.bOutScaled && FSnappingUtils::IsScaleSnapEnabled())
1715       Объявляет — FVector ScaleToSnap = DragData.OutGizmoUnsnappedTargetTransform.GetScale3D();
1716       Вызывает FSnappingUtils::SnapScale(ScaleToSnap, SnapGridBase)
1717       Вызывает GizmoTargetTransform.SetScale3D(ScaleToSnap)
1721   Записывает в GizmoUnsnappedTargetTransform значение DragData.OutGizmoUnsnappedTargetTransform
1722   Записывает в bMovedTransformGizmo значение DragData.bOutMovedTransformGizmo
1723   Записывает в bShouldApplyVelocitiesFromDrag значение DragData.bOutShouldApplyVelocitiesFromDrag
1725 Иначе
1725   Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact)
1727     Объявляет — FVector OutClosestPointOnLaser;
1728     Объявляет — FVector ConstrainedDragDeltaFromStart = ComputeConstrainedDragDeltaFromStart( bIsFirstDragUpdate, false, OptionalHandlePlacement, DragDeltaFromStart, LaserPointerStart, LaserPointerDirection, bIsLaserPointerValid, GizmoStartTransform, LaserPointerMaxLength, /* In/Out */ GizmoSpaceFirstDragUpdateOffsetAlongAxis, /* In/Out */ DragDeltaFromStartOffset, /* Out */ OutClosestPointOnLaser);
1742     Объявляет — const FVector DesiredGizmoLocation = GizmoStartTransform.GetLocation() + ConstrainedDragDeltaFromStart;
1745     Записывает в OutUnsnappedDraggedTo значение GizmoStartTransform.GetLocation() + OutClosestPointOnLaser
1748     Объявляет — const bool bShouldConstrainMovement = true;
1749     Объявляет — FVector SnappedDraggedTo = SnapLocation(bLocalSpaceSnapping, DesiredGizmoLocation, GizmoStartTransform, SnapGridBase, bShouldConstrainMovement, ConstrainedDragDeltaFromStart);
1752     Цикл — for (int32 PassIndex = 0; PassIndex < 2; ++PassIndex)
1754       Объявляет — const bool bIsUpdatingUnsnappedTarget = (PassIndex == 1);
1755       Объявляет — const FVector& PassDraggedTo = bIsUpdatingUnsnappedTarget ? DesiredGizmoLocation : SnappedDraggedTo;
1758       Объявляет — FTransform& PassGizmoTargetTransform = bIsUpdatingUnsnappedTarget ? GizmoUnsnappedTargetTransform : GizmoTargetTransform;
1759       Вызывает PassGizmoTargetTransform.SetLocation(PassDraggedTo)
1761       Записывает в bMovedTransformGizmo значение true
1762       Записывает в bShouldApplyVelocitiesFromDrag значение true
1765   Иначе
1765     Если ( DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || DraggingMode == EViewportInteractionDraggingMode::World )
1771       Объявляет — const bool bCanBeCarried = Transformables.Num() == 1 && Transformables[0].Get()->ShouldBeCarried();
1772       Объявляет — const bool bIsCarrying = bCanBeCarried && VI::AllowCarryingCertainObjects->GetInt() != 0 && DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely && !bWithTwoHands;
1774       Объявляет — FTransform NewGizmoToWorld = FTransform::Identity;
1775       Если (bIsCarrying)
1777         Объявляет — const FTransform InteractorToWorld = Interactor->GetInteractorData().Transform;
1778         Объявляет — const FTransform WorldToInteractor = InteractorToWorld.Inverse();
1779         Объявляет — const FTransform LaserImpactToInteractor(FRotator::ZeroRotator, WorldToInteractor.TransformPosition(DraggedTo));
1780         Объявляет — const FTransform LaserImpactToWorld = LaserImpactToInteractor * InteractorToWorld;
1782         Объявляет — const FTransform LaserImpactStartToInteractorStart = LaserImpactToInteractor;
1784         Объявляет — const FTransform InteractorStartToWorld = Interactor->GetInteractorData().InteractorTransformAtDragStart;
1785         Объявляет — const FTransform LaserImpactStartToWorld = LaserImpactStartToInteractorStart * InteractorStartToWorld;
1787         Объявляет — const FTransform GizmoStartToWorld = GizmoStartTransform;
1788         Объявляет — const FTransform WorldToGizmoStart = GizmoStartToWorld.Inverse();
1789         Объявляет — const FTransform LaserImpactStartToGizmoStart = LaserImpactStartToWorld * WorldToGizmoStart;
1790         Объявляет — const FTransform FixedOffsetFromLaser = LaserImpactStartToGizmoStart.Inverse();
1792         Объявляет — const FTransform NewTargetTransform = FixedOffsetFromLaser * LaserImpactToWorld;
1794         Если (!LastCarryingTransform.IsSet())
1796           Записывает в LastCarryingTransform значение NewTargetTransform
1800         Вызывает NewGizmoToWorld.Blend(LastCarryingTransform.GetValue(), NewTargetTransform, VI::CarrySmoothingLerpAlpha->GetFloat())
1802         Записывает в LastCarryingTransform значение NewGizmoToWorld
1804       Иначе
1806         Объявляет — FVector TranslationOffset = FVector::ZeroVector;
1807         Объявляет — FQuat RotationOffset = FQuat::Identity;
1808         Объявляет — FVector ScaleOffset = FVector(1.0f);
1810         Объявляет — bool bHasPivotLocation = false;
1811         Объявляет — FVector PivotLocation = FVector::ZeroVector;
1813         Если ( bWithTwoHands )
1822           Объявляет — const FVector LineStart = DraggedTo;
1823           Объявляет — const FVector LineStartDelta = DragDelta;
1824           Объявляет — const double LineStartDistance = LineStartDelta.Size();
1825           Объявляет — const FVector LastLineStart = LineStart - LineStartDelta;
1827           Объявляет — const FVector LineEnd = OtherHandDraggedTo;
1828           Объявляет — const FVector LineEndDelta = OtherHandDragDelta;
1829           Объявляет — const double LineEndDistance = LineEndDelta.Size();
1830           Объявляет — const FVector LastLineEnd = LineEnd - LineEndDelta;
1834           Объявляет — const double TotalDistance = LineStartDistance + LineEndDistance;
1835           Объявляет — double LineStartToEndActivityWeight = 0.5f;
1836           Если (GetDefault<UVISettings>()->bScaleWorldWithDynamicPivot && !FMath::IsNearlyZero( TotalDistance ) )
1838             Записывает в LineStartToEndActivityWeight значение LineStartDistance / TotalDistance
1841           Записывает в PivotLocation значение FMath::Lerp( LastLineStart, LastLineEnd, LineStartToEndActivityWeight )
1842           Записывает в bHasPivotLocation значение true
1844           Если ( DraggingMode == EViewportInteractionDraggingMode::World && GetDefault<UVISettings>()->bScaleWorldFromFloor)
1846             Записывает в PivotLocation.Z значение 0.0f
1850           Ветка препроцессора — #if 0
1852             Объявляет — const FTransform LinesRelativeTo = DraggingMode == EViewportInteractionDraggingMode::World ? GetRoomTransform() : FTransform::Identity;
1853             Вызывает DrawDebugLine( GetWorld(), LinesRelativeTo.TransformPosition( LineStart ), LinesRelativeTo.TransformPosition( LineEnd ), FColor::Green, false, 0.0f )
1854             Вызывает DrawDebugLine( GetWorld(), LinesRelativeTo.TransformPosition( LastLineStart ), LinesRelativeTo.TransformPosition( LastLineEnd ), FColor::Red, false, 0.0f )
1856             Вызывает DrawDebugSphere( GetWorld(), LinesRelativeTo.TransformPosition( PivotLocation ), 2.5f * GetWorldScaleFactor(), 32, FColor::White, false, 0.0f )
1860           Объявляет — const double LastLineLength = ( LastLineEnd - LastLineStart ).Size();
1861           Объявляет — const double LineLength = ( LineEnd - LineStart ).Size();
1862           Записывает в ScaleOffset значение FVector( LineLength / LastLineLength )
1864           Обновляет GizmoScaleSinceDragStarted операцией += с FloatCastChecked<float>((LineLength - LastLineLength) / GetWorldScaleFactor(), 1.0 / 16.0)
1867           Записывает в RotationOffset значение FQuat::FindBetweenVectors( LastLineEnd - LastLineStart, LineEnd - LineStart )
1868           Обновляет GizmoRotationRadiansSinceDragStarted операцией += с (float)RotationOffset.AngularDistance( FQuat::Identity )
1872           Объявляет — const FVector AverageDelta = ( DragDelta + OtherHandDragDelta ) * 0.5f;
1873           Объявляет — const double TranslationWeight = FMath::Max( 0.0f, FVector::DotProduct( DragDelta.GetSafeNormal(), OtherHandDragDelta.GetSafeNormal() ) );
1874           Записывает в TranslationOffset значение FMath::Lerp( FVector::ZeroVector, AverageDelta, TranslationWeight )
1876         Иначе
1879           Записывает в TranslationOffset значение DragDelta
1881           Если (DraggingMode == EViewportInteractionDraggingMode::World)
1883             Обновляет TranslationOffset операцией *= с VI::DragScale->GetFloat()
1885           Записывает в GizmoScaleSinceDragStarted значение 0.0f
1886           Записывает в GizmoRotationRadiansSinceDragStarted значение 0.0f
1889         Если ( VI::AllowVerticalWorldMovement->GetInt() == 0 )
1891           Записывает в TranslationOffset.Z значение 0.0f
1894         Если ( DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely )
1896           Если ( !bHasPivotLocation )
1898             Записывает в PivotLocation значение GizmoUnsnappedTargetTransform.GetLocation()
1899             Записывает в bHasPivotLocation значение true
1903           Объявляет — const FTransform ScaleOffsetTransform( FQuat::Identity, FVector::ZeroVector, ScaleOffset );
1904           Объявляет — const FTransform TranslationOffsetTransform( FQuat::Identity, TranslationOffset );
1905           Объявляет — const FTransform RotationOffsetTransform( RotationOffset, FVector::ZeroVector );
1907           Объявляет — const FTransform PivotToWorld = FTransform( FQuat::Identity, PivotLocation );
1908           Объявляет — const FTransform WorldToPivot = FTransform( FQuat::Identity, -PivotLocation );
1909           Записывает в NewGizmoToWorld значение GizmoUnsnappedTargetTransform * WorldToPivot * ScaleOffsetTransform * RotationOffsetTransform * PivotToWorld * TranslationOffsetTransform
1912         Иначе
1912           Если ( DraggingMode == EViewportInteractionDraggingMode::World && !bSkipInteractiveWorldMovementThisFrame )
1914             Объявляет — FTransform RoomTransform = GetRoomTransform();
1916             Если ( bWithTwoHands )
1918               Если (!GetDefault<UVISettings>()->bAllowSimultaneousWorldScalingAndRotation && LockedWorldDragMode == ELockedWorldDragMode::Unlocked )
1921                 Объявляет — const bool bHasDraggedEnoughToScale = FMath::Abs(GizmoScaleSinceDragStarted) >= VI::WorldScalingDragThreshold->GetFloat();
1922                 Если (bHasDraggedEnoughToScale)
1924                   Записывает в LockedWorldDragMode значение ELockedWorldDragMode::OnlyScaling
1927                 Объявляет — const bool bHasDraggedEnoughToRotate = FMath::Abs(GizmoRotationRadiansSinceDragStarted) >= FMath::DegreesToRadians(VI::WorldRotationDragThreshold->GetFloat());
1928                 Если (bHasDraggedEnoughToRotate)
1930                   Записывает в LockedWorldDragMode значение ELockedWorldDragMode::OnlyRotating
1934             Иначе
1937               Записывает в LockedWorldDragMode значение ELockedWorldDragMode::Unlocked
1938               Записывает в GizmoScaleSinceDragStarted значение 0.0f
1939               Записывает в GizmoRotationRadiansSinceDragStarted значение 0.0f
1942             Объявляет — const bool bAllowWorldTranslation = (LockedWorldDragMode == ELockedWorldDragMode::Unlocked);
1945             Объявляет — const bool bAllowWorldScaling = bWithTwoHands && ( ( (GetDefault<UVISettings>()->bAllowSimultaneousWorldScalingAndRotation) && (LockedWorldDragMode == ELockedWorldDragMode::Unlocked) ) || (LockedWorldDragMode == ELockedWorldDragMode::OnlyScaling) );
1958             Объявляет — const bool bAllowWorldRotation = bWithTwoHands && ( ( (GetDefault<UVISettings>()->bAllowSimultaneousWorldScalingAndRotation) && (LockedWorldDragMode == ELockedWorldDragMode::Unlocked) ) || (LockedWorldDragMode == ELockedWorldDragMode::OnlyRotating) );
1971             Если (bAllowWorldScaling)
1974               Объявляет — const float WorldScaleOffset = (float)ScaleOffset.GetAbsMax();
1975               Если (WorldScaleOffset != 0.0f)
1977                 Объявляет — const float OldWorldToMetersScale = GetWorld()->GetWorldSettings()->WorldToMeters;
1978                 Объявляет — const float NewWorldToMetersScale = OldWorldToMetersScale / WorldScaleOffset;
1981                 Если (!FMath::IsNearlyEqual(NewWorldToMetersScale, OldWorldToMetersScale) && NewWorldToMetersScale >= GetMinScale() && NewWorldToMetersScale <= GetMaxScale())
1984                   Вызывает SetWorldToMetersScale(NewWorldToMetersScale)
1985                   Вызывает CompensateRoomTransformForWorldScale(RoomTransform, NewWorldToMetersScale, PivotLocation)
1992             Объявляет — FTransform RotationOffsetTransform = FTransform::Identity;
1993             Если (bAllowWorldRotation)
1995               Вызывает RotationOffsetTransform.SetRotation(RotationOffset)
1996               Если (VI::AllowWorldRotationPitchAndRoll->GetInt() == 0)
1999                 Объявляет — FRotator YawRotationOffset = RotationOffset.Rotator();
2000                 Записывает в YawRotationOffset.Pitch значение YawRotationOffset.Roll = 0.0f
2001                 Вызывает RotationOffsetTransform.SetRotation(YawRotationOffset.Quaternion())
2006             Объявляет — FTransform TranslationOffsetTransform(FTransform::Identity);
2007             Если (bAllowWorldTranslation)
2009               Вызывает TranslationOffsetTransform.SetLocation(TranslationOffset)
2011             Объявляет — const FTransform PivotToWorld = FTransform(FQuat::Identity, PivotLocation) * RoomTransform;
2012             Объявляет — const FTransform WorldToPivot = PivotToWorld.Inverse();
2013             Записывает в RoomTransform значение TranslationOffsetTransform.Inverse() * RoomTransform * WorldToPivot * RotationOffsetTransform.Inverse() * PivotToWorld
2016             Записывает в RoomTransformToSetOnFrame значение MakeTuple(RoomTransform, CurrentTickNumber + 1)
2020       Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely)
2023         Объявляет — FTransform SnappedNewGizmoToWorld = NewGizmoToWorld;
2025         Если (FSnappingUtils::IsSnapToGridEnabled() || AreAligningToActors())
2027           Объявляет — const FVector GizmoDragDelta = NewGizmoToWorld.GetLocation() - GizmoUnsnappedTargetTransform.GetLocation();
2028           Объявляет — const bool bShouldConstrainMovement = false;
2029           Вызывает SnappedNewGizmoToWorld.SetLocation(SnapLocation(bLocalSpaceSnapping, NewGizmoToWorld.GetLocation(), GizmoUnsnappedTargetTransform, SnapGridBase, bShouldConstrainMovement, GizmoDragDelta))
2033         Если (FSnappingUtils::IsRotationSnapEnabled())
2035           Объявляет — FRotator RotationToSnap = SnappedNewGizmoToWorld.GetRotation().Rotator();
2036           Вызывает FSnappingUtils::SnapRotatorToGrid(RotationToSnap)
2037           Вызывает SnappedNewGizmoToWorld.SetRotation(RotationToSnap.Quaternion())
2041         Если (FSnappingUtils::IsScaleSnapEnabled())
2043           Объявляет — FVector ScaleToSnap = SnappedNewGizmoToWorld.GetScale3D();
2044           Вызывает FSnappingUtils::SnapScale(ScaleToSnap, SnapGridBase)
2045           Вызывает SnappedNewGizmoToWorld.SetScale3D(ScaleToSnap)
2050         Цикл — for (int32 PassIndex = 0; PassIndex < 2; ++PassIndex)
2052           Объявляет — const bool bIsUpdatingUnsnappedTarget = (PassIndex == 1);
2054           Объявляет — const FTransform NewTransform = (bIsUpdatingUnsnappedTarget ? NewGizmoToWorld : SnappedNewGizmoToWorld);
2056           Объявляет — FTransform& PassGizmoTargetTransform = bIsUpdatingUnsnappedTarget ? GizmoUnsnappedTargetTransform : GizmoTargetTransform;
2057           Записывает в PassGizmoTargetTransform значение NewTransform
2058           Записывает в bMovedTransformGizmo значение true
2059           Записывает в bShouldApplyVelocitiesFromDrag значение true
2067 Если (bMovedTransformGizmo)
2070   Если (GEditor->bIsSimulatingInEditor)
2072     Объявляет — FVector MoveDelta = GizmoUnsnappedTargetTransform.GetLocation() - GizmoLastTransform.GetLocation();
2073     Если ( bShouldApplyVelocitiesFromDrag )
2075       Записывает в bIsDrivingVelocityOfSimulatedTransformables значение true
2077     Иначе
2079       Записывает в MoveDelta значение FVector::ZeroVector
2082     Перебор — for (TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables)
2084       Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
2087       Если (Transformable.IsPhysicallySimulated())
2089         Вызывает Transformable.SetLinearVelocity( ( MoveDelta * VI::InertiaVelocityBoost->GetFloat() ) / DeltaTime )
2094   Объявляет — const bool bSmoothSnappingEnabled = IsSmoothSnappingEnabled();
2095   Если (!bSmoothSnappingEnabled && !bIsInterpolatingTransformablesFromSnapshotTransform)
2097     Записывает в GizmoLastTransform значение GizmoTargetTransform
2098     Объявляет — const bool bSweep = bShouldApplyVelocitiesFromDrag && VI::SweepPhysicsWhileSimulating->GetInt() != 0 && bIsDrivingVelocityOfSimulatedTransformables;
2099     Перебор — for (TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables)
2101       Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
2104       Вызывает Transformable.ApplyTransform(Transformable.StartTransform * GizmoStartTransform.Inverse() * GizmoTargetTransform , bSweep)
2109 Записывает в bIsFirstDragUpdate значение false
2110 Записывает в bSkipInteractiveWorldMovementThisFrame значение false
```

<a id="sym-1146203"></a>

## UViewportWorldInteraction::ComputeConstrainedDragDeltaFromStart

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2114 · function

```
END_FUNCTION_BUILD_OPTIMIZATION FVector UViewportWorldInteraction::ComputeConstrainedDragDeltaFromStart(const bool bIsFirstDragUpdate,const bool bOnPlane,const TOptional<FTransformGizmoHandlePlacement> OptionalHandlePlacement,const FVector & DragDeltaFromStart,const FVector & LaserPointerStart,const FVector & LaserPointerDirection,const bool bIsLaserPointerValid,const FTransform & GizmoStartTransform,const float LaserPointerMaxLength,FVector & GizmoSpaceFirstDragUpdateOffsetAlongAxis,FVector & GizmoSpaceDragDeltaFromStartOffset,FVector & OutClosestPointOnLaser) const
```

AST · строки 2114–2257

```
2128 Объявляет — FVector ConstrainedGizmoSpaceDeltaFromStart;
2130 Объявляет — bool bConstrainDirectlyToLineOrPlane = false;
2131 Если ( OptionalHandlePlacement.IsSet() )
2134   Объявляет — const FTransformGizmoHandlePlacement& HandlePlacement = OptionalHandlePlacement.GetValue();
2136   Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
2137   Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex )
2140   Записывает в bConstrainDirectlyToLineOrPlane значение ( CenterHandleCount == 2 ) && bIsLaserPointerValid
2141   Если ( bConstrainDirectlyToLineOrPlane )
2143     Объявляет — const FVector GizmoSpaceLaserPointerStart = GizmoStartTransform.InverseTransformPosition( LaserPointerStart );
2144     Объявляет — const FVector GizmoSpaceLaserPointerDirection = GizmoStartTransform.InverseTransformVectorNoScale( LaserPointerDirection );
2146     Объявляет — FVector GizmoSpaceConstraintAxis = FacingAxisIndex == 0 ? FVector::ForwardVector : ( FacingAxisIndex == 1 ? FVector::RightVector : FVector::UpVector );
2148     Если ( HandlePlacement.Axes[ FacingAxisIndex ] == ETransformGizmoHandleDirection::Negative )
2150       Обновляет GizmoSpaceConstraintAxis операцией *= с -1.0f
2153     Если ( bOnPlane )
2155       Объявляет — const FPlane GizmoSpaceConstrainToPlane( FVector::ZeroVector, GizmoSpaceConstraintAxis );
2158       Объявляет — FVector GizmoSpacePointOnPlane = FVector::ZeroVector;
2159       Если ( !FMath::SegmentPlaneIntersection( GizmoSpaceLaserPointerStart, GizmoSpaceLaserPointerStart + LaserPointerMaxLength * GizmoSpaceLaserPointerDirection, GizmoSpaceConstrainToPlane, /* Out */ GizmoSpacePointOnPlane ) )
2166         Записывает в GizmoSpacePointOnPlane значение FVector::ZeroVector
2171       Записывает в ConstrainedGizmoSpaceDeltaFromStart значение GizmoSpacePointOnPlane
2174       Записывает в OutClosestPointOnLaser значение GizmoStartTransform.TransformVector(GizmoSpacePointOnPlane)
2176     Иначе
2179       Объявляет — const float AxisSegmentLength = LaserPointerMaxLength * 2.0f;
2181       Объявляет — DVector GizmoSpaceClosestPointOnLaserDouble, GizmoSpaceClosestPointOnAxisDouble;
2182       Вызывает SegmentDistToSegmentDouble( GizmoSpaceLaserPointerStart, DVector( GizmoSpaceLaserPointerStart ) + DVector( GizmoSpaceLaserPointerDirection ) * LaserPointerMaxLength, DVector( GizmoSpaceConstraintAxis ) * -AxisSegmentLength, DVector( GizmoSpaceConstraintAxis ) * AxisSegmentLength, /* Out */ GizmoSpaceClosestPointOnLaserDouble, /* Out */ GizmoSpaceClosestPointOnAxisDouble )
2190       Записывает в ConstrainedGizmoSpaceDeltaFromStart значение GizmoSpaceClosestPointOnAxisDouble.ToFVector()
2193       Записывает в OutClosestPointOnLaser значение GizmoStartTransform.TransformVector(GizmoSpaceClosestPointOnLaserDouble.ToFVector())
2201     Если ( bIsFirstDragUpdate )
2203       Записывает в GizmoSpaceFirstDragUpdateOffsetAlongAxis значение ConstrainedGizmoSpaceDeltaFromStart
2205     Обновляет ConstrainedGizmoSpaceDeltaFromStart операцией -= с GizmoSpaceFirstDragUpdateOffsetAlongAxis
2212     Объявляет — const FVector GizmoSpaceDragDeltaFromStart = GizmoStartTransform.InverseTransformVectorNoScale( DragDeltaFromStart );
2213     Записывает в GizmoSpaceDragDeltaFromStartOffset значение ConstrainedGizmoSpaceDeltaFromStart - GizmoSpaceDragDeltaFromStart
2218 Если ( !bConstrainDirectlyToLineOrPlane )
2220   Записывает в ConstrainedGizmoSpaceDeltaFromStart значение GizmoStartTransform.InverseTransformVectorNoScale( DragDeltaFromStart )
2223   Если ( OptionalHandlePlacement.IsSet() )
2230     Обновляет ConstrainedGizmoSpaceDeltaFromStart операцией += с GizmoSpaceDragDeltaFromStartOffset
2232     Объявляет — const FTransformGizmoHandlePlacement& HandlePlacement = OptionalHandlePlacement.GetValue();
2233     Цикл — for ( int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex )
2235       Если ( bOnPlane )
2237         Если ( HandlePlacement.Axes[ AxisIndex ] == ETransformGizmoHandleDirection::Positive )
2240           Записывает в ConstrainedGizmoSpaceDeltaFromStart[ AxisIndex ] значение 0.0f
2243       Иначе
2245         Если ( HandlePlacement.Axes[ AxisIndex ] == ETransformGizmoHandleDirection::Center )
2248           Записывает в ConstrainedGizmoSpaceDeltaFromStart[ AxisIndex ] значение 0.0f
2255 Объявляет — FVector ConstrainedWorldSpaceDeltaFromStart = GizmoStartTransform.TransformVectorNoScale( ConstrainedGizmoSpaceDeltaFromStart );
2256 Возвращает ConstrainedWorldSpaceDeltaFromStart
```

<a id="sym-1146204"></a>

## UViewportWorldInteraction::StartDragging

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2259 · function

```
void UViewportWorldInteraction::StartDragging(UViewportInteractor * Interactor,UActorComponent * ClickedTransformGizmoComponent,const FVector & HitLocation,const bool bIsPlacingNewObjects,const bool bAllowInterpolationWhenPlacing,const bool bShouldUseLaserImpactDrag,const bool bStartTransaction,const bool bWithGrabberSphere)
```

AST · строки 2259–2396

```
2261 Объявляет — bool bHaveGrabberSphere = false;
2262 Объявляет — bool bHaveLaserPointer = false;
2263 Объявляет — FSphere GrabberSphere = FSphere( 0 );
2264 Объявляет — FVector LaserPointerStart = FVector::ZeroVector;
2265 Объявляет — FVector LaserPointerEnd = FVector::ZeroVector;
2267 Если ( bWithGrabberSphere )
2269   Записывает в bHaveGrabberSphere значение Interactor->GetGrabberSphere( /* Out */ GrabberSphere )
2270   Вызывает check( bHaveGrabberSphere )
2272 Иначе
2274   Записывает в bHaveLaserPointer значение Interactor->GetLaserPointer( /* Out */ LaserPointerStart, /* Out */ LaserPointerEnd )
2275   Вызывает check( bHaveLaserPointer )
2278 Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
2280 Если ( bStartTransaction )
2283   Операция — TrackingTransaction.TransCount++
2284   Вызывает TrackingTransaction.Begin( LOCTEXT( "MovingObjects", "Move Object" ) )
2286 Иначе
2290   Вызывает check( GUndo != nullptr || GEditor == nullptr || GEditor->bIsSimulatingInEditor )
2294 Вызывает GEditor->DisableDeltaModification( true )
2297 Вызывает Interactor->OnStartDragging( HitLocation, bIsPlacingNewObjects )
2299 Объявляет — const bool bUsingGizmo = ClickedTransformGizmoComponent != nullptr;
2300 Вызывает check( !bUsingGizmo || ( ClickedTransformGizmoComponent->GetOwner() == TransformGizmoActor ) )
2303 Записывает в InteractorData.DraggingMode значение InteractorData.LastDraggingMode = bShouldUseLaserImpactDrag ? EViewportInteractionDraggingMode::TransformablesAtLaserImpact : ( bUsingGizmo ? EViewportInteractionDraggingMode::TransformablesWithGizmo : EViewportInteractionDraggingMode::TransformablesFreely )
2306 Записывает в bAreTransformablesMoving значение true
2309 Если ( Interactor->GetOtherInteractor() != nullptr )
2311   Объявляет — FViewportInteractorData& OtherInteractorData = Interactor->GetOtherInteractor()->GetInteractorData();
2312   Записывает в OtherInteractorData.bWasAssistingDrag значение false
2315 Записывает в InteractorData.bDraggingWithGrabberSphere значение bWithGrabberSphere
2316 Записывает в InteractorData.bIsFirstDragUpdate значение true
2317 Записывает в InteractorData.bWasAssistingDrag значение false
2318 Если ( bWithGrabberSphere )
2321   Записывает в InteractorData.DragRayLength значение 0.0f
2323 Иначе
2325   Записывает в InteractorData.DragRayLength значение ( HitLocation - LaserPointerStart ).Size()
2327 Записывает в InteractorData.LastDragToLocation значение HitLocation
2328 Записывает в InteractorData.InteractorTransformAtDragStart значение InteractorData.Transform
2329 Записывает в InteractorData.GrabberSphereLocationAtDragStart значение bWithGrabberSphere ? GrabberSphere.Center : FVector::ZeroVector
2330 Записывает в InteractorData.ImpactLocationAtDragStart значение HitLocation
2331 Записывает в InteractorData.DragTranslationVelocity значение FVector::ZeroVector
2332 Записывает в InteractorData.DragRayLengthVelocity значение 0.0f
2333 Записывает в InteractorData.bIsDrivingVelocityOfSimulatedTransformables значение false
2337 Если ( bUsingGizmo )
2339   Записывает в InteractorData.DraggingTransformGizmoComponent значение Cast<USceneComponent>( ClickedTransformGizmoComponent )
2341 Иначе
2343   Записывает в InteractorData.DraggingTransformGizmoComponent значение nullptr
2346 Если ( TransformGizmoActor != nullptr )
2348   Записывает в InteractorData.DragOperationComponent значение TransformGizmoActor->GetInteractionType(InteractorData.DraggingTransformGizmoComponent.Get(), InteractorData.OptionalHandlePlacement)
2349   Записывает в InteractorData.GizmoStartTransform значение TransformGizmoActor->GetTransform()
2350   Записывает в InteractorData.GizmoStartLocalBounds значение GizmoLocalBounds
2352 Иначе
2354   Вызывает InteractorData.DragOperationComponent.Reset()
2355   Записывает в InteractorData.GizmoStartTransform значение FTransform::Identity
2356   Записывает в InteractorData.GizmoStartLocalBounds значение FBox(ForceInit)
2358 Записывает в InteractorData.GizmoLastTransform значение InteractorData.GizmoTargetTransform = InteractorData.GizmoUnsnappedTargetTransform = InteractorData.GizmoInterpolationSnapshotTransform = InteractorData.GizmoStartTransform
2359 Записывает в InteractorData.GizmoSpaceFirstDragUpdateOffsetAlongAxis значение FVector::ZeroVector
2360 Записывает в InteractorData.GizmoSpaceDragDeltaFromStartOffset значение FVector::ZeroVector
2361 Записывает в InteractorData.GizmoScaleSinceDragStarted значение 0.0f
2362 Записывает в InteractorData.GizmoRotationRadiansSinceDragStarted значение 0.0f
2364 Записывает в bDraggedSinceLastSelection значение true
2365 Записывает в LastDragGizmoStartTransform значение InteractorData.GizmoStartTransform
2368 Перебор — for( TUniquePtr<FViewportTransformable>& Transformable : Transformables )
2370   Записывает в Transformable->StartTransform значение Transformable->GetTransform()
2374 Записывает в InteractorData.StartHitLocationToTransformableCenter значение CalculateAverageLocationOfTransformables() - HitLocation
2378 Если ( bIsPlacingNewObjects && bAllowInterpolationWhenPlacing )
2380   Записывает в bIsInterpolatingTransformablesFromSnapshotTransform значение true
2381   Записывает в bFreezePlacementWhileInterpolatingTransformables значение false
2382   Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FPlatformTime::Seconds() );
2383   Записывает в TransformablesInterpolationStartTime значение CurrentTime
2384   Записывает в TransformablesInterpolationDuration значение VI::PlacementInterpolationDuration->GetFloat()
2388 Вызывает Interactor->PlayHapticEffect( Interactor->GetDragHapticFeedbackStrength() )
2390 Если (ViewportTransformer)
2392   Вызывает ViewportTransformer->OnStartDragging(Interactor)
2395 Вызывает OnStartDraggingEvent.Broadcast( Interactor )
```

<a id="sym-1146205"></a>

## UViewportWorldInteraction::StopDragging

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2399 · function

```
void UViewportWorldInteraction::StopDragging(UViewportInteractor * Interactor)
```

AST · строки 2399–2498

```
2401 Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
2402 Если ( InteractorData.DraggingMode != EViewportInteractionDraggingMode::Nothing )
2404   Записывает в LowSpeedInertiaDamping значение VI::LowSpeedInertiaDamping->GetFloat()
2405   Записывает в HighSpeedInertiaDamping значение VI::HighSpeedInertiaDamping->GetFloat()
2407   Вызывает OnStopDraggingEvent.Broadcast( Interactor )
2412   Объявляет — FViewportInteractorData* OtherInteractorData = nullptr;
2413   Если ( Interactor->GetOtherInteractor() != nullptr )
2415     Записывает в OtherInteractorData значение &Interactor->GetOtherInteractor()->GetInteractorData()
2418   Если ( OtherInteractorData != nullptr && OtherInteractorData->DraggingMode == EViewportInteractionDraggingMode::AssistingDrag )
2421     Записывает в OtherInteractorData->DraggingMode значение OtherInteractorData->LastDraggingMode = InteractorData.DraggingMode
2422     Записывает в OtherInteractorData->bIsDrivingVelocityOfSimulatedTransformables значение InteractorData.bIsDrivingVelocityOfSimulatedTransformables
2424     Записывает в OtherInteractorData->GizmoStartTransform значение InteractorData.GizmoStartTransform
2425     Записывает в OtherInteractorData->GizmoLastTransform значение InteractorData.GizmoLastTransform
2426     Записывает в OtherInteractorData->GizmoTargetTransform значение InteractorData.GizmoTargetTransform
2427     Записывает в OtherInteractorData->GizmoUnsnappedTargetTransform значение InteractorData.GizmoUnsnappedTargetTransform
2428     Записывает в OtherInteractorData->GizmoInterpolationSnapshotTransform значение InteractorData.GizmoInterpolationSnapshotTransform
2429     Записывает в OtherInteractorData->GizmoStartLocalBounds значение InteractorData.GizmoStartLocalBounds
2431     Записывает в OtherInteractorData->LockedWorldDragMode значение ELockedWorldDragMode::Unlocked
2432     Записывает в OtherInteractorData->GizmoScaleSinceDragStarted значение 0.0f
2433     Записывает в OtherInteractorData->GizmoRotationRadiansSinceDragStarted значение 0.0f
2436     Записывает в OtherInteractorData->bWasAssistingDrag значение false
2440     Записывает в InteractorData.bWasAssistingDrag значение true
2442   Иначе
2444     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::Interactable )
2446       Если ( DraggedInteractable )
2448         Вызывает DraggedInteractable->OnDragRelease( Interactor )
2449         Объявляет — UViewportDragOperationComponent* DragOperationComponent = DraggedInteractable->GetDragOperationComponent();
2450         Если ( DragOperationComponent )
2452           Вызывает DragOperationComponent->ClearDragOperation()
2456     Иначе
2456       Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
2461         Если (InteractorData.DragOperationComponent != nullptr)
2463           Записывает в InteractorData.LastDragOperation значение InteractorData.DragOperationComponent->GetDragOperation()
2464           Вызывает InteractorData.DragOperationComponent->ClearDragOperation()
2466         Вызывает InteractorData.DragOperationComponent.Reset()
2467         Записывает в InteractorData.DraggingMode значение EViewportInteractionDraggingMode::Nothing
2470         Объявляет — const bool bTransformablesStillMoving = bAreTransformablesMoving && ( IsSmoothSnappingEnabled() || !InteractorData.DragTranslationVelocity.IsNearlyZero( VI::DragTranslationVelocityStopEpsilon->GetFloat() ) || bIsInterpolatingTransformablesFromSnapshotTransform );
2475         Если ( !bTransformablesStillMoving )
2478           Вызывает FinishedMovingTransformables()
2481         Если (ViewportTransformer)
2483           Вызывает ViewportTransformer->OnStopDragging(Interactor)
2489   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
2490   Если (SlateApplication.IsDragDropping())
2492     Объявляет — TSharedPtr<FGenericWindow> Window = SlateApplication.GetActiveTopLevelWindow()->GetNativeWindow();
2493     Вызывает SlateApplication.OnDragLeave(Window)
2496   Записывает в InteractorData.DraggingMode значение EViewportInteractionDraggingMode::Nothing
```

<a id="sym-1146206"></a>

## UViewportWorldInteraction::FinishedMovingTransformables

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2500 · function

```
void UViewportWorldInteraction::FinishedMovingTransformables()
```

AST · строки 2500–2519

```
2502 Записывает в bAreTransformablesMoving значение false
2503 Записывает в bIsInterpolatingTransformablesFromSnapshotTransform значение false
2504 Записывает в bFreezePlacementWhileInterpolatingTransformables значение false
2505 Записывает в TransformablesInterpolationStartTime значение FTimespan::Zero()
2506 Записывает в TransformablesInterpolationDuration значение 1.0f
2507 Вызывает LastCarryingTransform.Reset()
2509 Вызывает OnFinishedMovingTransformablesEvent.Broadcast()
2515 Операция — --TrackingTransaction.TransCount
2516 Вызывает TrackingTransaction.End()
2517 Вызывает GEditor->DisableDeltaModification( false )
```

<a id="sym-1146207"></a>

## UViewportWorldInteraction::SetUseInputPreprocessor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2522 · function

```
void UViewportWorldInteraction::SetUseInputPreprocessor(bool bInUseInputPreprocessor)
```

Выполняет присваивание bUseInputPreprocessor из bInUseInputPreprocessor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2522–2525

```
2524 Записывает в bUseInputPreprocessor значение bInUseInputPreprocessor
```

<a id="sym-1146208"></a>

## UViewportWorldInteraction::AllowWorldMovement

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2527 · function

```
void UViewportWorldInteraction::AllowWorldMovement(bool bAllow)
```

Выполняет присваивание bAllowWorldMovement из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2527–2530

```
2529 Записывает в bAllowWorldMovement значение bAllow
```

<a id="sym-1146209"></a>

## UViewportWorldInteraction::FindPlacementPointUnderLaser

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2532 · function

```
bool UViewportWorldInteraction::FindPlacementPointUnderLaser(UViewportInteractor * Interactor,FVector & OutHitLocation)
```

AST · строки 2532–2601

```
2535 Объявляет — bool bHitSomething = false;
2536 Объявляет — FVector HitLocation = FVector::ZeroVector;
2538 Объявляет — bool bAnyPhysicallySimulatedTransformables = false;
2539 Объявляет — static TArray<AActor*> IgnoredActors;
2541 Вызывает IgnoredActors.Reset()
2544 Перебор — for( TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables )
2546   Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
2548   Вызывает Transformable.UpdateIgnoredActorList( IgnoredActors )
2550   Если ( Transformable.IsPhysicallySimulated() )
2552     Записывает в bAnyPhysicallySimulatedTransformables значение true
2558 Объявляет — const EHitResultGizmoFilterMode GizmoFilterMode = EHitResultGizmoFilterMode::NoGizmos;
2559 Объявляет — const bool bEvenIfUIIsInFront = true;
2560 Объявляет — FHitResult HitResult = Interactor->GetHitResultFromLaserPointer( &IgnoredActors, GizmoFilterMode, nullptr, bEvenIfUIIsInFront );
2561 Если ( HitResult.HitObjectHandle.IsValid() )
2563   Записывает в bHitSomething значение true
2564   Записывает в HitLocation значение HitResult.ImpactPoint
2567 Если ( bHitSomething )
2569   Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
2573   Объявляет — const FVector GizmoSpaceImpactNormal = InteractorData.GizmoStartTransform.InverseTransformVectorNoScale( HitResult.ImpactNormal );
2575   Объявляет — FVector ExtremePointOnBox;
2576   Объявляет — const FVector ExtremeDirection = -GizmoSpaceImpactNormal;
2577   Объявляет — const FBox& Box = GizmoLocalBounds;
2579   Объявляет — const FVector ExtremePoint( ExtremeDirection.X >= 0.0f ? Box.Max.X : Box.Min.X, ExtremeDirection.Y >= 0.0f ? Box.Max.Y : Box.Min.Y, ExtremeDirection.Z >= 0.0f ? Box.Max.Z : Box.Min.Z );
2583   Объявляет — const double ProjectionDistance = FVector::DotProduct( ExtremePoint, ExtremeDirection );
2585   Объявляет — const double ExtraOffset = ( bAnyPhysicallySimulatedTransformables && GEditor->bIsSimulatingInEditor ) ? ( GizmoLocalBounds.GetSize().GetAbsMax() * VI::PlacementOffsetScaleWhileSimulating->GetFloat() ) : 0.0f;
2588   Записывает в ExtremePointOnBox значение ExtremeDirection * ( ProjectionDistance + ExtraOffset )
2591   Объявляет — const FVector WorldSpaceExtremePointOnBox = InteractorData.GizmoStartTransform.TransformVectorNoScale( ExtremePointOnBox );
2593   Обновляет HitLocation операцией -= с WorldSpaceExtremePointOnBox
2594   Обновляет HitLocation операцией -= с InteractorData.StartHitLocationToTransformableCenter
2597   Записывает в OutHitLocation значение HitLocation
2600 Возвращает bHitSomething
```

<a id="sym-1146210"></a>

## UViewportWorldInteraction::GetTrackingTransaction

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2603 · function

```
FTrackingTransaction & UViewportWorldInteraction::GetTrackingTransaction()
```

Границы Ctags · строки 2603–2606

```
2605 Возвращает TrackingTransaction
```

<a id="sym-1146211"></a>

## UViewportWorldInteraction::IsSmoothSnappingEnabled

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2608 · function

```
bool UViewportWorldInteraction::IsSmoothSnappingEnabled() const
```

AST · строки 2608–2629

```
2611 Объявляет — bool bAnyPhysicallySimulatedTransformables = false;
2612 Перебор — for( const TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables )
2614   Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
2615   Если ( Transformable.IsPhysicallySimulated() )
2617     Записывает в bAnyPhysicallySimulatedTransformables значение true
2621 Объявляет — const float SmoothSnapSpeed = VI::SmoothSnapSpeed->GetFloat();
2622 Объявляет — const bool bSmoothSnappingEnabled = ( !GEditor->bIsSimulatingInEditor || !bAnyPhysicallySimulatedTransformables ) && ( FSnappingUtils::IsSnapToGridEnabled() || FSnappingUtils::IsRotationSnapEnabled() || FSnappingUtils::IsScaleSnapEnabled() || VI::ActorSnap->GetInt() == 1) && VI::SmoothSnap->GetInt() != 0 && !FMath::IsNearlyZero( SmoothSnapSpeed );
2628 Возвращает bSmoothSnappingEnabled
```

<a id="sym-1146212"></a>

## UViewportWorldInteraction::PollInputIfNeeded

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2631 · function

```
void UViewportWorldInteraction::PollInputIfNeeded()
```

AST · строки 2631–2642

```
2633 Если ( LastFrameNumberInputWasPolled != GFrameNumber )
2635   Перебор — for ( UViewportInteractor* Interactor : Interactors )
2637     Вызывает Interactor->PollInput()
2640   Записывает в LastFrameNumberInputWasPolled значение GFrameNumber
```

<a id="sym-1146213"></a>

## UViewportWorldInteraction::RefreshTransformGizmo

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2645 · function

```
void UViewportWorldInteraction::RefreshTransformGizmo(const bool bNewObjectsSelected)
```

AST · строки 2645–2903

```
2647 Если ( IsTransformGizmoVisible() )
2649   Вызывает SpawnTransformGizmoIfNeeded()
2652   Объявляет — const bool bShouldBeVisible = true;
2653   Объявляет — const bool bPropagateToChildren = true;
2654   Вызывает TransformGizmoActor->GetRootComponent()->SetVisibility( bShouldBeVisible, bPropagateToChildren )
2656   Объявляет — UViewportInteractor* DraggingWithInteractor = nullptr;
2657   Объявляет — static TArray< UActorComponent* > HoveringOverHandles;
2658   Вызывает HoveringOverHandles.Reset()
2659   Перебор — for( UViewportInteractor* Interactor : Interactors )
2661     Объявляет — FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
2662     Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
2666       Записывает в DraggingWithInteractor значение Interactor
2669     Объявляет — UActorComponent* HoveringOverHandle = InteractorData.HoveringOverTransformGizmoComponent.Get();
2670     Если ( HoveringOverHandle != nullptr )
2672       Вызывает HoveringOverHandles.Add( HoveringOverHandle )
2675   Объявляет — const bool bAllHandlesVisible = ( DraggingWithInteractor == nullptr );
2676   Объявляет — UActorComponent* SingleVisibleHandle = ( DraggingWithInteractor != nullptr ) ? DraggingWithInteractor->GetInteractorData().DraggingTransformGizmoComponent.Get() : nullptr;
2679   Объявляет — const ECoordSystem CurrentCoordSystem = GetTransformGizmoCoordinateSpace();
2680   Объявляет — const bool bIsWorldSpaceGizmo = ( CurrentCoordSystem == COORD_World );
2682   Объявляет — FViewportTransformable& LastTransformable = *Transformables.Last();
2685   Объявляет — FTransform GizmoToWorld = LastTransformable.GetTransform();
2686   Вызывает GizmoToWorld.RemoveScaling()
2688   Если ( bIsWorldSpaceGizmo )
2690     Вызывает GizmoToWorld.SetRotation( FQuat::Identity )
2694   Объявляет — FBox GizmoSpaceSelectedObjectsBounds;
2695   Вызывает GizmoSpaceSelectedObjectsBounds.Init()
2698   Перебор — for ( TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables )
2700     Объявляет — FViewportTransformable& Transformable = *TransformablePtr;
2703     Объявляет — const FBox GizmoSpaceBounds = Transformable.BuildBoundingBox( GizmoToWorld );
2704     Обновляет GizmoSpaceSelectedObjectsBounds операцией += с GizmoSpaceBounds
2710   Объявляет — const bool bHaveSingleUnorientedPoint = Transformables.Num() == 1 && Transformables[ 0 ]->IsUnorientedPoint();
2713   Объявляет — const bool bAllowRotationAndScaleHandles = !bHaveSingleUnorientedPoint;
2715   Если ( ( Transformables.Num() > 1 && this->ViewportTransformer->ShouldCenterTransformGizmoPivot() ) || VI::ForceGizmoPivotToCenterOfObjectsBounds->GetInt() > 0 )
2718     Объявляет — const FVector GizmoSpaceBoundsCenterLocation = GizmoSpaceSelectedObjectsBounds.GetCenter();
2719     Вызывает GizmoToWorld.SetLocation( GizmoToWorld.TransformPosition( GizmoSpaceBoundsCenterLocation ) )
2720     Записывает в GizmoSpaceSelectedObjectsBounds значение GizmoSpaceSelectedObjectsBounds.ShiftBy( -GizmoSpaceBoundsCenterLocation )
2723   Если ( bNewObjectsSelected )
2725     Вызывает TransformGizmoActor->OnNewObjectsSelected()
2728   Объявляет — const EGizmoHandleTypes CurrentGizmoType = GetCurrentGizmoType();
2729   Объявляет — const ECoordSystem GizmoCoordinateSpace = GetTransformGizmoCoordinateSpace();
2731   Записывает в GizmoLocalBounds значение GizmoSpaceSelectedObjectsBounds
2736   Объявляет — FVector ViewerLocation = GizmoToWorld.GetLocation();
2737   Если ( HaveHeadTransform() )
2739     Записывает в ViewerLocation значение GetHeadTransform().GetLocation()
2741   Иначе
2741     Если (DefaultOptionalViewportClient != nullptr)
2743       Записывает в ViewerLocation значение DefaultOptionalViewportClient->GetViewLocation()
2745     Иначе
2745       Если ( GCurrentLevelEditingViewportClient != nullptr )
2747         Записывает в ViewerLocation значение GCurrentLevelEditingViewportClient->GetViewLocation()
2750   Вызывает TransformGizmoActor->UpdateGizmo( CurrentGizmoType, GizmoCoordinateSpace, GizmoToWorld, GizmoSpaceSelectedObjectsBounds, ViewerLocation, TransformGizmoScale, bAllHandlesVisible, bAllowRotationAndScaleHandles, SingleVisibleHandle, HoveringOverHandles, VI::GizmoHandleHoverScale->GetFloat(), VI::GizmoHandleHoverAnimationDuration->GetFloat() )
2765   Вызывает SpawnGridMeshActor()
2766   Если ( FSnappingUtils::IsSnapToGridEnabled() )
2768     Объявляет — const bool bShouldGridBeVisible = true;
2769     Объявляет — const bool bPropagateToGridChildren = true;
2770     Вызывает SnapGridActor->GetRootComponent()->SetVisibility( bShouldGridBeVisible, bPropagateToGridChildren )
2772     Объявляет — const float GizmoAnimationAlpha = TransformGizmoActor->GetAnimationAlpha();
2775     Объявляет — const FVector GizmoLocalBoundsBottom( 0.0f, 0.0f, GizmoLocalBounds.Min.Z );
2776     Объявляет — const float SnapGridZOffset = 0.1f;
2777     Объявляет — const FVector SnapGridLocation = GizmoToWorld.TransformPosition( GizmoLocalBoundsBottom ) + FVector( 0.0f, 0.0f, SnapGridZOffset );
2778     Вызывает SnapGridActor->SetActorLocationAndRotation( SnapGridLocation, GizmoToWorld.GetRotation() )
2782     Объявляет — FBox GizmoLocalBoundsFlattened = GizmoLocalBounds;
2783     Записывает в GizmoLocalBoundsFlattened.Min.Z значение GizmoLocalBoundsFlattened.Max.Z = 0.0f
2784     Объявляет — const FBox GizmoWorldBoundsFlattened = GizmoLocalBoundsFlattened.TransformBy( GizmoToWorld );
2787     Объявляет — const double SnapGridSize = FMath::Max( GizmoWorldBoundsFlattened.GetSize().GetAbsMax(), GEditor->GetGridSize() * 2.5f ) * VI::SnapGridSize->GetFloat();
2791     Объявляет — const double SnapGridScale = SnapGridSize / 100.0f;
2792     Вызывает SnapGridActor->SetActorScale3D( FVector( SnapGridScale ) )
2794     Объявляет — EViewportInteractionDraggingMode DraggingMode = EViewportInteractionDraggingMode::Nothing;
2795     Объявляет — FVector GizmoStartLocationWhileDragging = FVector::ZeroVector;
2796     Перебор — for ( UViewportInteractor* Interactor : Interactors )
2798       Объявляет — const FViewportInteractorData& InteractorData = Interactor->GetInteractorData();
2799       Если ( InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact )
2803         Записывает в DraggingMode значение InteractorData.DraggingMode
2804         Записывает в GizmoStartLocationWhileDragging значение InteractorData.GizmoStartTransform.GetLocation()
2805         Выходит из ближайшего цикла или switch — break;
2807       Иначе
2807         Если ( bDraggedSinceLastSelection && ( InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo || InteractorData.LastDraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact ) )
2812           Записывает в DraggingMode значение InteractorData.LastDraggingMode
2813           Записывает в GizmoStartLocationWhileDragging значение LastDragGizmoStartTransform.GetLocation()
2817     Объявляет — FVector SnapGridCenter = SnapGridLocation;
2818     Если ( DraggingMode != EViewportInteractionDraggingMode::Nothing )
2820       Записывает в SnapGridCenter значение GizmoStartLocationWhileDragging
2824     Объявляет — const float GridAlpha = GizmoAnimationAlpha;
2827     Объявляет — const FLinearColor GridColor = FLinearColor::LerpUsingHSV( FLinearColor::White, FLinearColor::Yellow, FMath::MakePulsatingValue( GetTimeSinceEntered().GetTotalSeconds(), 0.5f ) ).CopyWithNewOpacity( GridAlpha );
2832     Объявляет — const float GridInterval = GEditor->GetGridSize();
2835     Объявляет — float LineWidth = VI::SnapGridLineWidth->GetFloat();
2836     Цикл с условием — while ( GridInterval < LineWidth * 3.0f ) // @todo vreditor tweak
2838       Обновляет LineWidth операцией *= с 0.5f
2843     Объявляет — UMaterialInstanceDynamic* LocalSnapGridMID = GetSnapGridMID();
2845     Объявляет — static FName GridColorParameterName( "GridColor" );
2846     Вызывает LocalSnapGridMID->SetVectorParameterValue( GridColorParameterName, GridColor )
2848     Объявляет — static FName GridCenterParameterName( "GridCenter" );
2849     Вызывает LocalSnapGridMID->SetVectorParameterValue( GridCenterParameterName, SnapGridCenter )
2851     Объявляет — static FName GridIntervalParameterName( "GridInterval" );
2852     Вызывает LocalSnapGridMID->SetScalarParameterValue( GridIntervalParameterName, GridInterval )
2854     Объявляет — static FName GridRadiusParameterName( "GridRadius" );
2855     Вызывает LocalSnapGridMID->SetScalarParameterValue( GridRadiusParameterName, FloatCastChecked<float>(SnapGridSize * 0.5f, 1./16.) )
2857     Объявляет — static FName LineWidthParameterName( "LineWidth" );
2858     Вызывает LocalSnapGridMID->SetScalarParameterValue( LineWidthParameterName, LineWidth )
2860     Объявляет — FMatrix GridRotationMatrix = GizmoToWorld.ToMatrixNoScale().Inverse();
2861     Вызывает GridRotationMatrix.SetOrigin( FVector::ZeroVector )
2863     Объявляет — static FName GridRotationMatrixXParameterName( "GridRotationMatrixX" );
2864     Объявляет — static FName GridRotationMatrixYParameterName( "GridRotationMatrixY" );
2865     Объявляет — static FName GridRotationMatrixZParameterName( "GridRotationMatrixZ" );
2866     Вызывает LocalSnapGridMID->SetVectorParameterValue( GridRotationMatrixXParameterName, GridRotationMatrix.GetScaledAxis( EAxis::X ) )
2867     Вызывает LocalSnapGridMID->SetVectorParameterValue( GridRotationMatrixYParameterName, GridRotationMatrix.GetScaledAxis( EAxis::Y ) )
2868     Вызывает LocalSnapGridMID->SetVectorParameterValue( GridRotationMatrixZParameterName, GridRotationMatrix.GetScaledAxis( EAxis::Z ) )
2871   Иначе
2874     Объявляет — const bool bShouldGridBeVisible = false;
2875     Объявляет — const bool bPropagateToGridChildren = true;
2876     Вызывает SnapGridActor->GetRootComponent()->SetVisibility( bShouldGridBeVisible, bPropagateToGridChildren )
2879   Если (bNewObjectsSelected && bPlayNextRefreshTransformGizmoSound)
2881     Вызывает PlaySound(AssetContainer->SelectionChangeSound, TransformGizmoActor->GetActorLocation())
2884   Записывает в bPlayNextRefreshTransformGizmoSound значение true
2886 Иначе
2889   Если ( TransformGizmoActor != nullptr )
2891     Объявляет — const bool bShouldBeVisible = false;
2892     Объявляет — const bool bPropagateToChildren = true;
2893     Вызывает TransformGizmoActor->GetRootComponent()->SetVisibility( bShouldBeVisible, bPropagateToChildren )
2895   Записывает в GizmoLocalBounds значение FBox(ForceInit)
2898   Если ( SnapGridActor != nullptr )
2900     Вызывает SnapGridActor->GetRootComponent()->SetVisibility( false )
```

<a id="sym-1146214"></a>

## UViewportWorldInteraction::SpawnTransformGizmoIfNeeded

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2905 · function

```
void UViewportWorldInteraction::SpawnTransformGizmoIfNeeded()
```

AST · строки 2905–2936

```
2908 Объявляет — bool bSpawnNewGizmo = false;
2909 Если ( TransformGizmoActor == nullptr || TransformGizmoActor->GetClass() != TransformGizmoClass )
2911   Записывает в bSpawnNewGizmo значение true
2914 Если ( bSpawnNewGizmo )
2917   Если ( TransformGizmoActor != nullptr )
2919     Вызывает DestroyTransientActor(TransformGizmoActor)
2923   Объявляет — const bool bWithSceneComponent = false;
2924   Записывает в TransformGizmoActor значение CastChecked<ABaseTransformGizmo>(SpawnTransientSceneActor(TransformGizmoClass, TEXT( "PivotTransformGizmo" ), bWithSceneComponent))
2926   Вызывает check( TransformGizmoActor != nullptr )
2927   Вызывает TransformGizmoActor->SetOwnerWorldInteraction( this )
2929   Если ( !IsTransformGizmoVisible() )
2931     Объявляет — const bool bShouldBeVisible = false;
2932     Объявляет — const bool bPropagateToChildren = true;
2933     Вызывает TransformGizmoActor->GetRootComponent()->SetVisibility( bShouldBeVisible, bPropagateToChildren )
```

<a id="sym-1146215"></a>

## UViewportWorldInteraction::SetTransformGizmoVisible

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2938 · function

```
void UViewportWorldInteraction::SetTransformGizmoVisible(const bool bShouldBeVisible)
```

Выполняет присваивание bShouldTransformGizmoBeVisible из bShouldBeVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2938–2943

```
2940 Записывает в bShouldTransformGizmoBeVisible значение bShouldBeVisible
```

<a id="sym-1146216"></a>

## UViewportWorldInteraction::ShouldTransformGizmoBeVisible

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2945 · function

```
bool UViewportWorldInteraction::ShouldTransformGizmoBeVisible() const
```

AST · строки 2945–2948

```
2947 Возвращает bShouldTransformGizmoBeVisible
```

<a id="sym-1146217"></a>

## UViewportWorldInteraction::IsTransformGizmoVisible

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2950 · function

```
bool UViewportWorldInteraction::IsTransformGizmoVisible() const
```

AST · строки 2950–2953

```
2952 Возвращает ( Transformables.Num() > 0 && VI::ShowTransformGizmo->GetInt() != 0 && bShouldTransformGizmoBeVisible && !HasTransformableWithVelocityInSimulate() )
```

<a id="sym-1146218"></a>

## UViewportWorldInteraction::SetTransformGizmoScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2955 · function

```
void UViewportWorldInteraction::SetTransformGizmoScale(const float NewScale)
```

Выполняет присваивание TransformGizmoScale из NewScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2955–2960

```
2957 Записывает в TransformGizmoScale значение NewScale
```

<a id="sym-1146219"></a>

## UViewportWorldInteraction::GetTransformGizmoScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2962 · function

```
float UViewportWorldInteraction::GetTransformGizmoScale() const
```

AST · строки 2962–2965

```
2964 Возвращает TransformGizmoScale
```

<a id="sym-1146220"></a>

## UViewportWorldInteraction::ApplyVelocityDamping

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2967 · function

```
void UViewportWorldInteraction::ApplyVelocityDamping(FVector & Velocity,const bool bVelocitySensitive)
```

AST · строки 2967–2991

```
2969 Объявляет — const double InertialMovementZeroEpsilon = 0.01f;
2970 Если ( !Velocity.IsNearlyZero( InertialMovementZeroEpsilon ) )
2973   Если ( bVelocitySensitive )
2975     Объявляет — const double DampenMultiplierAtLowSpeeds = LowSpeedInertiaDamping;
2976     Объявляет — const double DampenMultiplierAtHighSpeeds = HighSpeedInertiaDamping;
2977     Объявляет — const double SpeedForMinimalDamping = 2.5f * GetWorldScaleFactor();
2978     Объявляет — const double SpeedBasedDampeningScalar = FMath::Clamp( Velocity.Size(), 0.0f, SpeedForMinimalDamping ) / SpeedForMinimalDamping;
2979     Записывает в Velocity значение Velocity * FMath::Lerp( DampenMultiplierAtLowSpeeds, DampenMultiplierAtHighSpeeds, SpeedBasedDampeningScalar )
2981   Иначе
2983     Записывает в Velocity значение Velocity * 0.95f
2987 Если ( Velocity.IsNearlyZero( InertialMovementZeroEpsilon ) )
2989   Записывает в Velocity значение FVector::ZeroVector
```

<a id="sym-1146221"></a>

## UViewportWorldInteraction::CycleTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 2993 · function

```
void UViewportWorldInteraction::CycleTransformGizmoCoordinateSpace()
```

AST · строки 2993–2998

```
2995 Объявляет — const bool bGetRawValue = true;
2996 Объявляет — const ECoordSystem CurrentCoordSystem = GetModeTools().GetCoordSystem( bGetRawValue );
2997 Вызывает SetTransformGizmoCoordinateSpace( CurrentCoordSystem == COORD_World ? COORD_Local : COORD_World )
```

<a id="sym-1146222"></a>

## UViewportWorldInteraction::SetTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3000 · function

```
void UViewportWorldInteraction::SetTransformGizmoCoordinateSpace(const ECoordSystem NewCoordSystem)
```

AST · строки 3000–3013

```
3003 Если (NewCoordSystem == COORD_World && AreAligningToActors())
3005   Если (HasCandidatesSelected())
3007     Вызывает SetSelectionAsCandidates()
3009   Вызывает GUnrealEd->Exec(GetWorld(), TEXT("VI.EnableGuides 0"))
3012 Вызывает GetModeTools().SetCoordSystem( NewCoordSystem )
```

<a id="sym-1146223"></a>

## UViewportWorldInteraction::GetTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3015 · function

```
ECoordSystem UViewportWorldInteraction::GetTransformGizmoCoordinateSpace() const
```

AST · строки 3015–3024

```
3017 Если (AreAligningToActors())
3019   Возвращает COORD_Local
3022 Объявляет — const bool bGetRawValue = false;
3023 Возвращает GetModeTools().GetCoordSystem(bGetRawValue)
```

<a id="sym-1146224"></a>

## UViewportWorldInteraction::GetMaxScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3026 · function

```
float UViewportWorldInteraction::GetMaxScale()
```

Возвращает результат VI::ScaleMax->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3026–3029

```
3028 Возвращает VI::ScaleMax->GetFloat()
```

<a id="sym-1146225"></a>

## UViewportWorldInteraction::GetMinScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3031 · function

```
float UViewportWorldInteraction::GetMinScale()
```

Возвращает результат VI::ScaleMin->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3031–3034

```
3033 Возвращает VI::ScaleMin->GetFloat()
```

<a id="sym-1146226"></a>

## UViewportWorldInteraction::SetWorldToMetersScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3036 · function

```
void UViewportWorldInteraction::SetWorldToMetersScale(const float NewWorldToMetersScale,const bool bCompensateRoomWorldScale)
```

AST с фрагментами · строки 3036–3053

```
3038 Вызывает check (NewWorldToMetersScale > 0)
3042 Объявляет — ENGINE_API extern float GNewWorldToMetersScale;
3043 Записывает в GNewWorldToMetersScale значение NewWorldToMetersScale
3044 Вызывает OnWorldScaleChangedEvent.Broadcast(NewWorldToMetersScale)
3046 Если (bCompensateRoomWorldScale)
3048   Объявляет — const FVector RoomspacePivotLocation = GetRoomSpaceHeadTransform().GetLocation();
3049   Объявляет — FTransform NewRoomTransform = GetRoomTransform();
3050   Вызывает CompensateRoomTransformForWorldScale(NewRoomTransform, NewWorldToMetersScale, RoomspacePivotLocation)
3051   Записывает в RoomTransformToSetOnFrame значение MakeTuple( NewRoomTransform, CurrentTickNumber + 1 )
```

<a id="sym-1146227"></a>

## UViewportWorldInteraction::GetOtherInteractorIntertiaContribute

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3055 · function

```
UViewportInteractor * UViewportWorldInteraction::GetOtherInteractorIntertiaContribute(UViewportInteractor * Interactor)
```

AST · строки 3055–3078

```
3058 Объявляет — UViewportInteractor* OtherInteractorThatWasAssistingDrag = nullptr;
3060 Объявляет — UViewportInteractor* OtherInteractor = Interactor->GetOtherInteractor();
3061 Если ( OtherInteractor != nullptr )
3063   Объявляет — FViewportInteractorData& OtherHandInteractorData = OtherInteractor->GetInteractorData();
3067   Если ( OtherHandInteractorData.DraggingMode == EViewportInteractionDraggingMode::Nothing && OtherHandInteractorData.bWasAssistingDrag )
3069     Если ( !OtherHandInteractorData.DragTranslationVelocity.IsNearlyZero( VI::DragTranslationVelocityStopEpsilon->GetFloat() ) )
3071       Записывает в OtherInteractorThatWasAssistingDrag значение OtherInteractor
3077 Возвращает OtherInteractorThatWasAssistingDrag
```

<a id="sym-1146228"></a>

## UViewportWorldInteraction::DestroyActors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3080 · function

```
void UViewportWorldInteraction::DestroyActors()
```

AST · строки 3080–3100

```
3082 Если (TransformGizmoActor != nullptr)
3084   Вызывает DestroyTransientActor(TransformGizmoActor)
3085   Записывает в TransformGizmoActor значение nullptr
3088 Если (SnapGridActor != nullptr)
3090   Вызывает DestroyTransientActor(SnapGridActor)
3091   Записывает в SnapGridActor значение nullptr
3092   Записывает в SnapGridMeshComponent значение nullptr
3095 Если (SnapGridMID != nullptr)
3097   Вызывает SnapGridMID->MarkAsGarbage()
3098   Записывает в SnapGridMID значение nullptr
```

<a id="sym-1146229"></a>

## UViewportWorldInteraction::AreAligningToActors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3102 · function

```
bool UViewportWorldInteraction::AreAligningToActors() const
```

AST · строки 3102–3105

```
3104 Возвращает (VI::ActorSnap->GetInt() == 1) ? true : false
```

<a id="sym-1146230"></a>

## UViewportWorldInteraction::HasCandidatesSelected

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3107 · function

```
bool UViewportWorldInteraction::HasCandidatesSelected()
```

AST · строки 3107–3110

```
3109 Возвращает CandidateActors.Num() > 0 ? true : false
```

<a id="sym-1146231"></a>

## UViewportWorldInteraction::SetSelectionAsCandidates

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3112 · function

```
void UViewportWorldInteraction::SetSelectionAsCandidates()
```

AST · строки 3112–3136

```
3114 Если (HasCandidatesSelected())
3116   Вызывает CandidateActors.Reset()
3118 Иначе
3118   Если (VI::ActorSnap->GetInt() == 1)
3120     Объявляет — TArray<TUniquePtr<FViewportTransformable>> NewTransformables;
3122     Объявляет — USelection* ActorSelectionSet = GEditor->GetSelectedActors();
3124     Объявляет — static TArray<UObject*> SelectedActorObjects;
3125     Вызывает SelectedActorObjects.Reset()
3126     Вызывает ActorSelectionSet->GetSelectedObjects(AActor::StaticClass(), /* Out */ SelectedActorObjects)
3128     Перебор — for (UObject* SelectedActorObject : SelectedActorObjects)
3130       Объявляет — AActor* SelectedActor = CastChecked<AActor>(SelectedActorObject);
3131       Вызывает CandidateActors.Add(SelectedActor)
3134     Вызывает Deselect()
```

<a id="sym-1146232"></a>

## UViewportWorldInteraction::GetCurrentDeltaTime

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3138 · function

```
float UViewportWorldInteraction::GetCurrentDeltaTime() const
```

AST · строки 3138–3141

```
3140 Возвращает CurrentDeltaTime
```

<a id="sym-1146233"></a>

## UViewportWorldInteraction::ShouldSuppressExistingCursor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3143 · function

```
bool UViewportWorldInteraction::ShouldSuppressExistingCursor() const
```

AST · строки 3143–3154

```
3145 Если (VI::ForceShowCursor->GetInt() == 1)
3147   Возвращает false
3149 Иначе
3151   Возвращает bShouldSuppressCursor
```

<a id="sym-1146234"></a>

## UViewportWorldInteraction::SetForceCursor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3156 · function

```
void UViewportWorldInteraction::SetForceCursor(const bool bInShouldForceCursor)
```

Выполняет присваивание bShouldForceCursor из bInShouldForceCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3156–3159

```
3158 Записывает в bShouldForceCursor значение bInShouldForceCursor
```

<a id="sym-1146235"></a>

## UViewportWorldInteraction::ShouldForceCursor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3161 · function

```
bool UViewportWorldInteraction::ShouldForceCursor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3161–3164

```
3163 Возвращает true
```

<a id="sym-1146236"></a>

## UViewportWorldInteraction::GetAssetContainer

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3166 · function

```
const UViewportInteractionAssetContainer & UViewportWorldInteraction::GetAssetContainer() const
```

Границы Ctags · строки 3166–3169

```
3168 Возвращает *AssetContainer
```

<a id="sym-1146237"></a>

## UViewportWorldInteraction::LoadAssetContainer

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3171 · function

```
const UViewportInteractionAssetContainer * UViewportWorldInteraction::LoadAssetContainer()
```

AST · строки 3171–3176

```
3173 Объявляет — UViewportInteractionAssetContainer* AssetContainer = LoadObject<UViewportInteractionAssetContainer>(nullptr, UViewportWorldInteraction::AssetContainerPath);
3174 Вызывает checkf(AssetContainer, TEXT("Failed to load ViewportInteractionAssetContainer (%s). See log for reason."), UViewportWorldInteraction::AssetContainerPath)
3175 Возвращает AssetContainer
```

<a id="sym-1146238"></a>

## UViewportWorldInteraction::PlaySound

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3178 · function

```
void UViewportWorldInteraction::PlaySound(USoundBase * SoundBase,const FVector & InWorldLocation,const float InVolume)
```

AST · строки 3178–3185

```
3180 Если (IsActive() && GEditor != nullptr && GEditor->CanPlayEditorSound())
3182   Объявляет — const float Volume = InVolume*VI::SFXMultiplier->GetFloat();
3183   Вызывает UGameplayStatics::PlaySoundAtLocation(GetWorld(), SoundBase, InWorldLocation, FRotator::ZeroRotator, Volume)
```

<a id="sym-1146239"></a>

## UViewportWorldInteraction::SetInVR

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3187 · function

```
void UViewportWorldInteraction::SetInVR(const bool bInVR)
```

AST · строки 3187–3194

```
3189 Записывает в bIsInVR значение bInVR
3190 Если (bIsInVR)
3192   Вызывает VI::NavigationMode->Set(0)
```

<a id="sym-1146240"></a>

## UViewportWorldInteraction::IsInVR

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3196 · function

```
bool UViewportWorldInteraction::IsInVR() const
```

AST · строки 3196–3199

```
3198 Возвращает bIsInVR
```

<a id="sym-1146241"></a>

## UViewportWorldInteraction::GetCurrentGizmoType

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3201 · function

```
EGizmoHandleTypes UViewportWorldInteraction::GetCurrentGizmoType() const
```

AST · строки 3201–3226

```
3203 Если (GizmoType.IsSet())
3205   Возвращает GizmoType.GetValue()
3207 Иначе
3209   Выбор ветви — switch( GetModeTools().GetWidgetMode() )
3211     Ветка UE::Widget::WM_TranslateRotateZ
3212       Возвращает EGizmoHandleTypes::All
3214     Ветка UE::Widget::WM_Translate
3215       Возвращает EGizmoHandleTypes::Translate
3217     Ветка UE::Widget::WM_Rotate
3218       Возвращает EGizmoHandleTypes::Rotate
3220     Ветка UE::Widget::WM_Scale
3221       Возвращает EGizmoHandleTypes::Scale
3225 Возвращает EGizmoHandleTypes::Translate
```

<a id="sym-1146242"></a>

## UViewportWorldInteraction::SetGizmoHandleType

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3228 · function

```
void UViewportWorldInteraction::SetGizmoHandleType(const EGizmoHandleTypes InGizmoHandleType)
```

AST · строки 3228–3254

```
3230 Вызывает GizmoType.Reset()
3232 Выбор ветви — switch( InGizmoHandleType )
3234   Ветка EGizmoHandleTypes::All
3235     Записывает в GizmoType значение InGizmoHandleType
3236     Вызывает GetModeTools().SetWidgetMode( UE::Widget::WM_Translate )
3237     Выходит из ближайшего цикла или switch — break;
3239   Ветка EGizmoHandleTypes::Translate
3240     Вызывает GetModeTools().SetWidgetMode( UE::Widget::WM_Translate )
3241     Выходит из ближайшего цикла или switch — break;
3243   Ветка EGizmoHandleTypes::Rotate
3244     Вызывает GetModeTools().SetWidgetMode( UE::Widget::WM_Rotate )
3245     Выходит из ближайшего цикла или switch — break;
3247   Ветка EGizmoHandleTypes::Scale
3248     Вызывает GetModeTools().SetWidgetMode( UE::Widget::WM_Scale )
3249     Выходит из ближайшего цикла или switch — break;
3251   Ветка default
3252     Вызывает check(0)
```

<a id="sym-1146243"></a>

## UViewportWorldInteraction::SetTransformGizmoClass

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3256 · function

```
void UViewportWorldInteraction::SetTransformGizmoClass(const TSubclassOf<ABaseTransformGizmo> & NewTransformGizmoClass)
```

Выполняет присваивание TransformGizmoClass из NewTransformGizmoClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3256–3259

```
3258 Записывает в TransformGizmoClass значение NewTransformGizmoClass
```

<a id="sym-1146244"></a>

## UViewportWorldInteraction::SetDraggedInteractable

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3261 · function

```
void UViewportWorldInteraction::SetDraggedInteractable(IViewportInteractableInterface * InDraggedInteractable,UViewportInteractor * Interactor)
```

AST · строки 3261–3269

```
3263 Вызывает Interactor->SetDraggingMode(EViewportInteractionDraggingMode::Interactable)
3264 Записывает в DraggedInteractable значение InDraggedInteractable
3265 Если ( DraggedInteractable && DraggedInteractable->GetDragOperationComponent() )
3267   Вызывает DraggedInteractable->GetDragOperationComponent()->StartDragOperation()
```

<a id="sym-1146245"></a>

## UViewportWorldInteraction::IsOtherInteractorHoveringOverComponent

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3271 · function

```
bool UViewportWorldInteraction::IsOtherInteractorHoveringOverComponent(UViewportInteractor * Interactor,UActorComponent * Component) const
```

AST · строки 3271–3288

```
3273 Объявляет — bool bResult = false;
3275 Если ( Interactor && Component )
3277   Перебор — for ( UViewportInteractor* CurrentInteractor : Interactors )
3279     Если ( CurrentInteractor != Interactor && CurrentInteractor->GetLastHoverComponent() == Component )
3281       Записывает в bResult значение true
3282       Выходит из ближайшего цикла или switch — break;
3287 Возвращает bResult
```

<a id="sym-1146246"></a>

## UViewportWorldInteraction::SpawnGridMeshActor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3290 · function

```
void UViewportWorldInteraction::SpawnGridMeshActor()
```

AST · строки 3290–3320

```
3293 Если ( SnapGridActor == nullptr )
3295   Объявляет — const bool bWithSceneComponent = false;
3296   Записывает в SnapGridActor значение SpawnTransientSceneActor<AActor>(TEXT("SnapGrid"), bWithSceneComponent)
3297   Записывает в SnapGridActor->bIsEditorOnlyActor значение true
3298   Записывает в SnapGridMeshComponent значение NewObject<UStaticMeshComponent>( SnapGridActor )
3299   Вызывает SnapGridMeshComponent->MarkAsEditorOnlySubobject()
3300   Вызывает SnapGridActor->AddOwnedComponent( SnapGridMeshComponent )
3301   Вызывает SnapGridActor->SetRootComponent( SnapGridMeshComponent )
3302   Вызывает SnapGridMeshComponent->RegisterComponent()
3304   Объявляет — UStaticMesh* GridMesh = AssetContainer->GridMesh;
3305   Вызывает check( GridMesh != nullptr )
3306   Вызывает SnapGridMeshComponent->SetStaticMesh( GridMesh )
3307   Вызывает SnapGridMeshComponent->SetMobility( EComponentMobility::Movable )
3308   Вызывает SnapGridMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
3310   Объявляет — UMaterialInterface* GridMaterial = AssetContainer->GridMaterial;
3311   Вызывает check( GridMaterial != nullptr )
3313   Записывает в SnapGridMID значение UMaterialInstanceDynamic::Create( GridMaterial, GetTransientPackage() )
3314   Вызывает check( SnapGridMID != nullptr )
3315   Вызывает SnapGridMeshComponent->SetMaterial( 0, SnapGridMID )
3318   Вызывает SnapGridMeshComponent->SetVisibility( false )
```

<a id="sym-1146247"></a>

## UViewportWorldInteraction::CalculateAverageLocationOfTransformables

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3322 · function

```
FVector UViewportWorldInteraction::CalculateAverageLocationOfTransformables()
```

AST · строки 3322–3334

```
3324 Объявляет — FVector Result = FVector::ZeroVector;
3326 Перебор — for( TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables )
3328   Обновляет Result операцией += с TransformablePtr.Get()->GetTransform().GetLocation()
3331 Обновляет Result операцией /= с Transformables.Num()
3333 Возвращает Result
```

<a id="sym-1146248"></a>

## UViewportWorldInteraction::GetColor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3336 · function

```
FLinearColor UViewportWorldInteraction::GetColor(const EColors Color,const float Multiplier) const
```

AST · строки 3336–3339

```
3338 Возвращает Colors[ (int32)Color ] * Multiplier
```

<a id="sym-1146249"></a>

## UViewportWorldInteraction::AddMouseCursorInteractor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3342 · function

```
void UViewportWorldInteraction::AddMouseCursorInteractor()
```

AST · строки 3342–3351

```
3344 Если ( ++DefaultMouseCursorInteractorRefCount == 1 )
3347   Записывает в DefaultMouseCursorInteractor значение NewObject<UMouseCursorInteractor>()
3348   Вызывает DefaultMouseCursorInteractor->Init()
3349   Вызывает this->AddInteractor( DefaultMouseCursorInteractor )
```

<a id="sym-1146250"></a>

## UViewportWorldInteraction::ReleaseMouseCursorInteractor

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3353 · function

```
void UViewportWorldInteraction::ReleaseMouseCursorInteractor()
```

AST · строки 3353–3367

```
3355 Если ( --DefaultMouseCursorInteractorRefCount == 0 )
3357   Записывает в DefaultMouseCursorInteractorRefCount значение 0
3360   Вызывает this->RemoveInteractor( DefaultMouseCursorInteractor )
3361   Записывает в DefaultMouseCursorInteractor значение nullptr
3363 Иначе
3365   Вызывает check( DefaultMouseCursorInteractorRefCount >= 0 )
```

<a id="sym-1146251"></a>

## UViewportWorldInteraction::FindTransformGizmoAlignPoint

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3369 · function

```
FVector UViewportWorldInteraction::FindTransformGizmoAlignPoint(const FTransform & GizmoStartTransform,const FTransform & DesiredGizmoTransform,const bool bShouldConstrainMovement,FVector ConstraintAxes)
```

AST · строки 3369–3579

```
3371 Операция — struct Local { static TArray<FVector> FindLocalSnapPoints(const FBox InBox) { TArray<FVector> PotentialSnapPoints; FVector BoxCenter; FVector BoxExtents; InBox.GetCenterAndExtents(BoxCenter, BoxExtents); FVector PotentialSnapPoint = FVector::ZeroVector; // Potential snap points are: // The center of each face for (int32 X = -1; X < 2; ++X) { PotentialSnapPoint[0] = X*BoxExtents[0]; PotentialSnapPoints.AddUnique(PotentialSnapPoint); // The center of each edge for (int32 Y = -1; Y < 2; ++Y) { PotentialSnapPoint[1] = Y*BoxExtents[1]; PotentialSnapPoints.AddUnique(PotentialSnapPoint); // Each corner for (int32 Z = -1; Z < 2; ++Z) { PotentialSnapPoint[2] = Z*BoxExtents[2]; PotentialSnapPoints.AddUnique(PotentialSnapPoint); } } } return PotentialSnapPoints; } }
3406 Объявляет — TArray<FGuideData> PotentialGizmoGuides;
3408 Объявляет — const TArray<FVector> DesiredGizmoLocalGizmoSnapPoints = Local::FindLocalSnapPoints(GizmoLocalBounds);
3409 Вызывает DrawBoxBrackets(GizmoLocalBounds, DesiredGizmoTransform, FLinearColor::Yellow)
3413 Объявляет — FVector GizmoLocalBoundsExtents;
3414 Объявляет — FVector GizmoLocalBoundsCenter;
3415 Вызывает GizmoLocalBounds.GetCenterAndExtents(GizmoLocalBoundsCenter, GizmoLocalBoundsExtents)
3416 Объявляет — const FVector MinGuideLength = GizmoLocalBoundsExtents - GizmoLocalBoundsCenter;
3418 Если (bShouldConstrainMovement)
3420   Записывает в ConstraintAxes значение GizmoStartTransform.InverseTransformVector(ConstraintAxes)
3424 Объявляет — const double AdjustedSnapDistance = (VI::ForceSnapDistance->GetFloat() / 100.0f) * 2.0f * (MinGuideLength.GetAbsMax());
3425 Объявляет — int32 NumberOfMatchesNeeded = 0;
3426 Если (bShouldConstrainMovement)
3428   Цикл — for (int32 PointAxis = 0; PointAxis < 3; ++PointAxis)
3430     Если (!FMath::IsNearlyZero(ConstraintAxes[PointAxis], FVector::FReal(0.0001)))
3432       Операция — NumberOfMatchesNeeded++
3436 Иначе
3438   Записывает в NumberOfMatchesNeeded значение 3
3441 Объявляет — TArray<const AActor*> UsingCandidateActors;
3442 Если (HasCandidatesSelected())
3444   Перебор — for (const AActor* SelectedCandidateActor : CandidateActors)
3447     Если (SelectedCandidateActor != nullptr && !SelectedCandidateActor->IsSelected() && SelectedCandidateActor != GetWorld()->GetDefaultBrush() && SelectedCandidateActor->IsHiddenEd() == false && !SelectedCandidateActor->IsEditorOnly() && SelectedCandidateActor->GetRootComponent() != nullptr && !SelectedCandidateActor->GetRootComponent()->IsEditorOnly())
3455       Вызывает UsingCandidateActors.Add(SelectedCandidateActor)
3456       Объявляет — const FBox LocalActorBoundingBox = SelectedCandidateActor->CalculateComponentsBoundingBoxInLocalSpace();
3457       Вызывает DrawBoxBrackets(LocalActorBoundingBox, SelectedCandidateActor->GetTransform(), FLinearColor::Blue)
3461 Иначе
3466   Объявляет — const float CompareDistance = FloatCastChecked<float>(VI::AlignCandidateDistance->GetFloat() * MinGuideLength.GetAbsMax(), 1./16.);
3467   Объявляет — const FVector Start = DesiredGizmoTransform.GetLocation();
3468   Объявляет — const FVector End = DesiredGizmoTransform.GetLocation();
3469   Объявляет — TArray<FOverlapResult> OutOverlaps;
3470   Объявляет — bool const bHit = GetWorld()->OverlapMultiByChannel(OutOverlaps, Start, FQuat::Identity, ECC_Visibility, FCollisionShape::MakeSphere(CompareDistance));
3472   Если (bHit)
3474     Перебор — for (FOverlapResult OverlapResult : OutOverlaps)
3476       Объявляет — const AActor* PossibleCandidateActor = OverlapResult.OverlapObjectHandle.FetchActor();
3479       Если (PossibleCandidateActor != nullptr && !PossibleCandidateActor->IsSelected() && PossibleCandidateActor != GetWorld()->GetDefaultBrush() && PossibleCandidateActor->IsHiddenEd() == false && !PossibleCandidateActor->IsEditorOnly() && PossibleCandidateActor->GetRootComponent() != nullptr && !PossibleCandidateActor->GetRootComponent()->IsEditorOnly())
3489         Если ( (DesiredGizmoTransform.GetLocation() - PossibleCandidateActor->GetActorLocation()).GetAbsMin() <= CompareDistance)
3492           Вызывает UsingCandidateActors.Add(PossibleCandidateActor)
3500 Перебор — for (const AActor* CandidateActor : UsingCandidateActors)
3503   Объявляет — const FBox LocalActorBox = CandidateActor->CalculateComponentsBoundingBoxInLocalSpace();
3504   Объявляет — const TArray<FVector> LocalCandidateSnapPoints = Local::FindLocalSnapPoints(LocalActorBox);
3507   Объявляет — FGuideData InitialGuideHelper;
3508   Записывает в InitialGuideHelper.AlignedActor значение CandidateActor
3509   Записывает в InitialGuideHelper.LocalOffset значение InitialGuideHelper.SnapPoint = InitialGuideHelper.GuideStart = InitialGuideHelper.GuideEnd = FVector::ZeroVector
3510   Записывает в InitialGuideHelper.GuideColor значение FLinearColor::Black.ToFColor(/*bSRGB=*/ true)
3511   Записывает в InitialGuideHelper.DrawAlpha значение 1.0f
3512   Записывает в InitialGuideHelper.GuideLength значение 10000000.0f
3514   Перебор — for (const FVector& LocalCandidateSnapPoint : LocalCandidateSnapPoints)
3516     Объявляет — FVector WorldCandidateSnapPoint = CandidateActor->ActorToWorld().TransformPosition(LocalCandidateSnapPoint);
3517     Объявляет — FVector DesiredGizmoLocalCandidateSnapPoint = DesiredGizmoTransform.InverseTransformPosition(WorldCandidateSnapPoint);
3519     Перебор — for (const FVector& DesiredGizmoLocalGizmoSnapPoint : DesiredGizmoLocalGizmoSnapPoints)
3521       Объявляет — FVector WorldGizmoSnapPoint = DesiredGizmoTransform.TransformPosition(DesiredGizmoLocalGizmoSnapPoint);
3522       Объявляет — int32 NumberOfMatchingAxes = 0;
3523       Объявляет — FVector DesiredGizmoLocalOffset = FVector::ZeroVector;
3524       Цикл — for (int32 PointAxis = 0; PointAxis < 3; ++PointAxis)
3527         Если (FMath::Abs(DesiredGizmoLocalCandidateSnapPoint[PointAxis] - DesiredGizmoLocalGizmoSnapPoint[PointAxis]) <= AdjustedSnapDistance && (!FMath::IsNearlyZero(ConstraintAxes[PointAxis], (FVector::FReal)0.0001) || !bShouldConstrainMovement ))
3531           Операция — NumberOfMatchingAxes++
3532           Записывает в DesiredGizmoLocalOffset[PointAxis] значение DesiredGizmoLocalCandidateSnapPoint[PointAxis] - DesiredGizmoLocalGizmoSnapPoint[PointAxis]
3536       Если (NumberOfMatchingAxes >= NumberOfMatchesNeeded)
3538         Объявляет — FVector DesiredGizmoLocalGuideStart = DesiredGizmoLocalGizmoSnapPoint + DesiredGizmoLocalOffset;
3541         Объявляет — const FVector WorldGuideStart = DesiredGizmoTransform.TransformPosition( DesiredGizmoLocalGuideStart );
3543         Записывает в InitialGuideHelper.LocalOffset значение DesiredGizmoLocalOffset
3544         Записывает в InitialGuideHelper.GuideLength значение (WorldCandidateSnapPoint - WorldGuideStart).Size()
3545         Записывает в InitialGuideHelper.GuideStart значение WorldGuideStart
3546         Записывает в InitialGuideHelper.GuideEnd значение WorldCandidateSnapPoint
3547         Записывает в InitialGuideHelper.SnapPoint значение WorldGizmoSnapPoint
3548         Записывает в InitialGuideHelper.GuideColor значение FLinearColor::Yellow.ToFColor(/*bSRGB=*/ true)
3549         Вызывает PotentialGizmoGuides.Add(InitialGuideHelper)
3556 Объявляет — FGuideData AlignedGuide;
3557 Объявляет — bool bFoundAlignedTransform = false;
3558 Объявляет — double AlignedDeltaSize = 10000000.0f;
3559 Перебор — for (FGuideData PotentialGizmoGuide : PotentialGizmoGuides)
3561   Объявляет — const double OffsetSize = PotentialGizmoGuide.LocalOffset.Size();
3564   Если (OffsetSize < AlignedDeltaSize && !FMath::IsNearlyZero(OffsetSize))
3566     Записывает в bFoundAlignedTransform значение true
3567     Записывает в AlignedGuide значение PotentialGizmoGuide
3568     Записывает в AlignedDeltaSize значение OffsetSize
3572 Объявляет — FVector LastBestAlignedLocationOffset = FVector::ZeroVector;
3573 Если (bFoundAlignedTransform)
3575   Записывает в LastBestAlignedLocationOffset значение GizmoStartTransform.InverseTransformPosition(AlignedGuide.GuideStart) - GizmoStartTransform.InverseTransformPosition(AlignedGuide.SnapPoint)
3578 Возвращает LastBestAlignedLocationOffset
```

<a id="sym-1146252"></a>

## UViewportWorldInteraction::FindTransformGizmoAlignPoint::Local::FindLocalSnapPoints

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3373 · function

```
TArray<FVector> UViewportWorldInteraction::FindTransformGizmoAlignPoint::Local::FindLocalSnapPoints(const FBox InBox)
```

AST · строки 3373–3403

```
3375 Объявляет — TArray<FVector> PotentialSnapPoints;
3376 Объявляет — FVector BoxCenter;
3377 Объявляет — FVector BoxExtents;
3379 Вызывает InBox.GetCenterAndExtents(BoxCenter, BoxExtents)
3381 Объявляет — FVector PotentialSnapPoint = FVector::ZeroVector;
3385 Цикл — for (int32 X = -1; X < 2; ++X)
3387   Записывает в PotentialSnapPoint[0] значение X*BoxExtents[0]
3388   Вызывает PotentialSnapPoints.AddUnique(PotentialSnapPoint)
3390   Цикл — for (int32 Y = -1; Y < 2; ++Y)
3392     Записывает в PotentialSnapPoint[1] значение Y*BoxExtents[1]
3393     Вызывает PotentialSnapPoints.AddUnique(PotentialSnapPoint)
3395     Цикл — for (int32 Z = -1; Z < 2; ++Z)
3397       Записывает в PotentialSnapPoint[2] значение Z*BoxExtents[2]
3398       Вызывает PotentialSnapPoints.AddUnique(PotentialSnapPoint)
3402 Возвращает PotentialSnapPoints
```

<a id="sym-1146253"></a>

## UViewportWorldInteraction::AddActorToExcludeFromHitTests

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3581 · function

```
void UViewportWorldInteraction::AddActorToExcludeFromHitTests(AActor * ActorToExcludeFromHitTests)
```

AST · строки 3581–3593

```
3583 Вызывает ActorsToExcludeFromHitTest.Add( ActorToExcludeFromHitTests )
3586 Цикл — for( int32 ActorIndex = 0; ActorIndex < ActorsToExcludeFromHitTest.Num(); ++ActorIndex )
3588   Если ( !ActorsToExcludeFromHitTest[ ActorIndex ].IsValid() )
3590     Вызывает ActorsToExcludeFromHitTest.RemoveAtSwap( ActorIndex-- )
```

<a id="sym-1146254"></a>

## UViewportWorldInteraction::DrawBoxBrackets

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3598 · function

```
void UViewportWorldInteraction::DrawBoxBrackets(const FBox InActor,const FTransform LocalToWorld,const FLinearColor BracketColor)
```

AST · строки 3598–3665

```
3600 Операция — struct Local { static void GetBoundingVectors(const FBox LocalBox, FVector& OutVectorMin, FVector& OutVectorMax) { OutVectorMin = FVector(BIG_NUMBER); OutVectorMax = FVector(-BIG_NUMBER); // MinVector OutVectorMin.X = FMath::Min<double>(LocalBox.Min.X, OutVectorMin.X); OutVectorMin.Y = FMath::Min<double>(LocalBox.Min.Y, OutVectorMin.Y); OutVectorMin.Z = FMath::Min<double>(LocalBox.Min.Z, OutVectorMin.Z); // MaxVector OutVectorMax.X = FMath::Max<double>(LocalBox.Max.X, OutVectorMax.X); OutVectorMax.Y = FMath::Max<double>(LocalBox.Max.Y, OutVectorMax.Y); OutVectorMax.Z = FMath::Max<double>(LocalBox.Max.Z, OutVectorMax.Z); } }
3619 Объявляет — const FColor GROUP_COLOR = BracketColor.ToFColor(/*bSRGB=*/ true);
3621 Объявляет — FVector MinVector;
3622 Объявляет — FVector MaxVector;
3623 Вызывает Local::GetBoundingVectors(InActor, MinVector, MaxVector)
3626 Объявляет — const double BracketOffset = FVector::Dist(MinVector, MaxVector) * 0.1f;
3629 Объявляет — TArray<FVector> BracketCorners;
3632 Вызывает BracketCorners.Add(FVector(MinVector.X, MinVector.Y, MinVector.Z))
3633 Вызывает BracketCorners.Add(FVector(MinVector.X, MaxVector.Y, MinVector.Z))
3634 Вызывает BracketCorners.Add(FVector(MaxVector.X, MaxVector.Y, MinVector.Z))
3635 Вызывает BracketCorners.Add(FVector(MaxVector.X, MinVector.Y, MinVector.Z))
3638 Вызывает BracketCorners.Add(FVector(MinVector.X, MinVector.Y, MaxVector.Z))
3639 Вызывает BracketCorners.Add(FVector(MinVector.X, MaxVector.Y, MaxVector.Z))
3640 Вызывает BracketCorners.Add(FVector(MaxVector.X, MaxVector.Y, MaxVector.Z))
3641 Вызывает BracketCorners.Add(FVector(MaxVector.X, MinVector.Y, MaxVector.Z))
3643 Цикл — for (int32 BracketCornerIndex = 0; BracketCornerIndex < BracketCorners.Num(); ++BracketCornerIndex)
3646   Объявляет — const FVector CORNER = BracketCorners[BracketCornerIndex];
3647   Объявляет — const int32 DIR_X = CORNER.X == MaxVector.X ? -1 : 1;
3648   Объявляет — const int32 DIR_Y = CORNER.Y == MaxVector.Y ? -1 : 1;
3649   Объявляет — const int32 DIR_Z = CORNER.Z == MaxVector.Z ? -1 : 1;
3651   Объявляет — const FVector LocalBracketX = FVector(CORNER.X + (BracketOffset * DIR_X), CORNER.Y, CORNER.Z);
3652   Объявляет — const FVector LocalBracketY = FVector(CORNER.X, CORNER.Y + (BracketOffset * DIR_Y), CORNER.Z);
3653   Объявляет — const FVector LocalBracketZ = FVector(CORNER.X, CORNER.Y, CORNER.Z + (BracketOffset * DIR_Z));
3655   Объявляет — const FVector WorldCorner = LocalToWorld.TransformPosition(CORNER);
3656   Объявляет — const FVector WorldBracketX = LocalToWorld.TransformPosition(LocalBracketX);
3657   Объявляет — const FVector WorldBracketY = LocalToWorld.TransformPosition(LocalBracketY);
3658   Объявляет — const FVector WorldBracketZ = LocalToWorld.TransformPosition(LocalBracketZ);
3660   Вызывает DrawDebugLine(GetWorld(), WorldCorner, WorldBracketX, GROUP_COLOR, false, -1.0f, 1, 2.0f)
3661   Вызывает DrawDebugLine(GetWorld(), WorldCorner, WorldBracketY, GROUP_COLOR, false, -1.0f, 1, 2.0f)
3662   Вызывает DrawDebugLine(GetWorld(), WorldCorner, WorldBracketZ, GROUP_COLOR, false, -1.0f, 1, 2.0f)
```

<a id="sym-1146255"></a>

## UViewportWorldInteraction::DrawBoxBrackets::Local::GetBoundingVectors

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3602 · function

```
void UViewportWorldInteraction::DrawBoxBrackets::Local::GetBoundingVectors(const FBox LocalBox,FVector & OutVectorMin,FVector & OutVectorMax)
```

AST · строки 3602–3616

```
3604 Записывает в OutVectorMin значение FVector(BIG_NUMBER)
3605 Записывает в OutVectorMax значение FVector(-BIG_NUMBER)
3609 Записывает в OutVectorMin.X значение FMath::Min<double>(LocalBox.Min.X, OutVectorMin.X)
3610 Записывает в OutVectorMin.Y значение FMath::Min<double>(LocalBox.Min.Y, OutVectorMin.Y)
3611 Записывает в OutVectorMin.Z значение FMath::Min<double>(LocalBox.Min.Z, OutVectorMin.Z)
3613 Записывает в OutVectorMax.X значение FMath::Max<double>(LocalBox.Max.X, OutVectorMax.X)
3614 Записывает в OutVectorMax.Y значение FMath::Max<double>(LocalBox.Max.Y, OutVectorMax.Y)
3615 Записывает в OutVectorMax.Z значение FMath::Max<double>(LocalBox.Max.Z, OutVectorMax.Z)
```

<a id="sym-1146256"></a>

## UViewportWorldInteraction::CompensateRoomTransformForWorldScale

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3667 · function

```
void UViewportWorldInteraction::CompensateRoomTransformForWorldScale(FTransform & InOutRoomTransform,const float InNewWorldToMetersScale,const FVector & InRoomPivotLocation)
```

AST · строки 3667–3681

```
3669 Объявляет — const float OldWorldToMetersScale = GetWorld()->GetWorldSettings()->WorldToMeters;
3674 Объявляет — const FVector WorldSpacePivotLocation = InOutRoomTransform.TransformPosition(InRoomPivotLocation);
3675 Объявляет — const FVector NewRoomSpacePivotLocation = (InRoomPivotLocation / OldWorldToMetersScale) * InNewWorldToMetersScale;
3676 Объявляет — const FVector NewWorldSpacePivotLocation = InOutRoomTransform.TransformPosition(NewRoomSpacePivotLocation);
3677 Объявляет — const FVector WorldSpacePivotDelta = (NewWorldSpacePivotLocation - WorldSpacePivotLocation);
3678 Объявляет — const FVector NewWorldSpaceRoomLocation = InOutRoomTransform.GetLocation() - WorldSpacePivotDelta;
3680 Вызывает InOutRoomTransform.SetLocation(NewWorldSpaceRoomLocation)
```

<a id="sym-1146257"></a>

## UViewportWorldInteraction::HasTransformableWithVelocityInSimulate

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3683 · function

```
bool UViewportWorldInteraction::HasTransformableWithVelocityInSimulate() const
```

AST · строки 3683–3703

```
3685 Объявляет — bool bResult = false;
3688 Если (GEditor->bIsSimulatingInEditor && GetWorld() == GEditor->PlayWorld)
3690   Перебор — for (const TUniquePtr<FViewportTransformable>& TransformablePtr : Transformables)
3692     Объявляет — const FViewportTransformable& Transformable = *TransformablePtr;
3694     Если (!Transformable.GetLinearVelocity().IsNearlyZero(1.0f))
3696       Записывает в bResult значение true
3697       Выходит из ближайшего цикла или switch — break;
3702 Возвращает bResult
```

<a id="sym-1146258"></a>

## UViewportWorldInteraction::GetModeTools

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3705 · function

```
FEditorModeTools & UViewportWorldInteraction::GetModeTools() const
```

Границы Ctags · строки 3705–3708

```
3707 Возвращает DefaultOptionalViewportClient == nullptr ? GLevelEditorModeTools() : *DefaultOptionalViewportClient->GetModeTools()
```

<a id="sym-1146259"></a>

## UViewportWorldInteraction::SnapLocation

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3710 · function

```
FVector UViewportWorldInteraction::SnapLocation(const bool bLocalSpaceSnapping,const FVector & DesiredGizmoLocation,const FTransform & GizmoStartTransform,const FVector SnapGridBase,const bool bShouldConstrainMovement,const FVector AlignAxes)
```

AST · строки 3710–3748

```
3712 Объявляет — bool bTransformableAlignmentUsed = false;
3713 Объявляет — FVector SnappedGizmoLocation = DesiredGizmoLocation;
3715 Объявляет — const FVector GizmoSpaceDesiredGizmoLocation = GizmoStartTransform.InverseTransformPosition( DesiredGizmoLocation );
3717 Если ((VI::ActorSnap->GetInt() == 1) && bLocalSpaceSnapping && ViewportTransformer->CanAlignToActors() == true)
3719   Объявляет — FTransform DesiredGizmoTransform = GizmoStartTransform;
3720   Вызывает DesiredGizmoTransform.SetLocation( DesiredGizmoLocation )
3722   Объявляет — FVector LocationOffset = FindTransformGizmoAlignPoint(GizmoStartTransform, DesiredGizmoTransform, bShouldConstrainMovement, AlignAxes);
3724   Если (!LocationOffset.IsZero())
3726     Записывает в bTransformableAlignmentUsed значение true
3727     Объявляет — const FVector GizmoSpaceSnappedGizmoLocation = GizmoSpaceDesiredGizmoLocation + LocationOffset;
3728     Записывает в SnappedGizmoLocation значение GizmoStartTransform.TransformPosition( GizmoSpaceSnappedGizmoLocation )
3732 Если (FSnappingUtils::IsSnapToGridEnabled() && !bTransformableAlignmentUsed)
3735   Если (bLocalSpaceSnapping)
3737     Объявляет — FVector GizmoSpaceSnappedGizmoLocation = GizmoSpaceDesiredGizmoLocation;
3738     Вызывает FSnappingUtils::SnapPointToGrid(GizmoSpaceSnappedGizmoLocation, SnapGridBase)
3739     Записывает в SnappedGizmoLocation значение GizmoStartTransform.TransformPosition(GizmoSpaceSnappedGizmoLocation)
3741   Иначе
3743     Вызывает FSnappingUtils::SnapPointToGrid(SnappedGizmoLocation, SnapGridBase)
3747 Возвращает SnappedGizmoLocation
```

<a id="sym-1146260"></a>

## UViewportWorldInteraction::UseLegacyInteractions

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3750 · function

```
void UViewportWorldInteraction::UseLegacyInteractions()
```

AST · строки 3750–3799

```
3752 Если (DefaultMouseCursorInteractorRefCount == 1)
3754   Вызывает this->ReleaseMouseCursorInteractor()
3756 Если (DefaultOptionalViewportClient != nullptr)
3758   Вызывает DefaultOptionalViewportClient->ShowWidget(true)
3760 Перебор — for (UViewportInteractor* Interactor : Interactors)
3762   Вызывает Interactor->Shutdown()
3763   Вызывает Interactor->MarkAsGarbage()
3766 Вызывает Interactors.Empty()
3767 Вызывает Transformables.Empty()
3768 Вызывает Colors.Empty()
3770 Вызывает OnHoverUpdateEvent.Clear()
3771 Вызывает OnPreviewInputActionEvent.Clear()
3772 Вызывает OnInputActionEvent.Clear()
3773 Вызывает OnKeyInputEvent.Clear()
3774 Вызывает OnAxisInputEvent.Clear()
3775 Вызывает OnStopDraggingEvent.Clear()
3777 Записывает в TransformGizmoActor значение nullptr
3778 Записывает в SnapGridActor значение nullptr
3779 Записывает в SnapGridMeshComponent значение nullptr
3780 Записывает в SnapGridMID значение nullptr
3781 Записывает в DraggedInteractable значение nullptr
3782 Если (ViewportTransformer != nullptr)
3784   Вызывает ViewportTransformer->Shutdown()
3785   Записывает в ViewportTransformer значение nullptr
3788 Записывает в AssetContainer значение nullptr
3790 Вызывает GizmoType.Reset()
3793 Если (InputProcessor.IsValid())
3795   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
3796   Вызывает InputProcessor.Reset()
3798 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-1146261"></a>

## UViewportWorldInteraction::UseVWInteractions

Source/Editor/ViewportInteraction/Private/ViewportWorldInteraction.cpp, строка 3801 · function

```
void UViewportWorldInteraction::UseVWInteractions()
```

AST · строки 3801–3840

```
3804 Вызывает InitColors()
3807 Записывает в AssetContainer значение LoadAssetContainer()
3809 Если (DefaultMouseCursorInteractorRefCount == 0)
3811   Вызывает this->AddMouseCursorInteractor()
3813 Если (DefaultOptionalViewportClient != nullptr)
3815   Вызывает DefaultOptionalViewportClient->ShowWidget(false)
3819 Вызывает SetTransformer(nullptr)
3822 Вызывает SpawnTransformGizmoIfNeeded()
3824 Объявляет — const bool bShouldBeVisible = false;
3825 Объявляет — const bool bPropagateToChildren = true;
3826 Вызывает TransformGizmoActor->GetRootComponent()->SetVisibility(bShouldBeVisible, bPropagateToChildren)
3829 Если (!InputProcessor.IsValid())
3831   Записывает в InputProcessor значение MakeShareable(new FViewportInteractionInputProcessor(this))
3832   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
3836 Вызывает GEditor->NoteSelectionChange()
3837 Вызывает GEditor->SelectNone(true, true, false)
3839 Записывает в CurrentTickNumber значение 0
```

<a id="sym-1146262"></a>

## UActorTransformer::Init

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 21 · prototype

```
UE_API void UActorTransformer::Init(class UViewportWorldInteraction * InitViewportWorldInteraction)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145920)

Комментарий исходника

```
UViewportTransformer overrides
```

<a id="sym-1146263"></a>

## UActorTransformer::Shutdown

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 22 · prototype

```
UE_API void UActorTransformer::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145921)

<a id="sym-1146264"></a>

## UActorTransformer::CanAlignToActors

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 23 · function

```
bool UActorTransformer::CanAlignToActors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1146265"></a>

## UActorTransformer::OnStartDragging

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 27 · prototype

```
UE_API void UActorTransformer::OnStartDragging(class UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145922)

<a id="sym-1146266"></a>

## UActorTransformer::OnStopDragging

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 28 · prototype

```
UE_API void UActorTransformer::OnStopDragging(class UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145923)

<a id="sym-1146267"></a>

## UActorTransformer::OnActorSelectionChanged

Source/Editor/ViewportInteraction/Public/ActorTransformer.h, строка 33 · prototype

```
UE_API void UActorTransformer::OnActorSelectionChanged(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145925)

Комментарий исходника

```
Called when selection changes in the level
```

<a id="sym-1146268"></a>

## FActorViewportTransformable::FActorViewportTransformable

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 23 · function

```
FActorViewportTransformable::FActorViewportTransformable()
```

AST · строки 23–27

```
24 Инициализирует — : ActorWeakPtr(), bShouldBeCarried( false )
26 Пустое тело функции.
```

<a id="sym-1146269"></a>

## FActorViewportTransformable::GetTransform

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 30 · prototype

```
UE_API const FTransform FActorViewportTransformable::GetTransform() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145929)

Комментарий исходника

```
FViewportTransformable overrides
```

<a id="sym-1146270"></a>

## FActorViewportTransformable::ApplyTransform

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 31 · prototype

```
UE_API void FActorViewportTransformable::ApplyTransform(const FTransform & NewTransform,const bool bSweep)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145928)

<a id="sym-1146271"></a>

## FActorViewportTransformable::BuildBoundingBox

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 32 · prototype

```
UE_API FBox FActorViewportTransformable::BuildBoundingBox(const FTransform & BoundingBoxToWorld) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145930)

<a id="sym-1146272"></a>

## FActorViewportTransformable::IsPhysicallySimulated

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 33 · prototype

```
UE_API bool FActorViewportTransformable::IsPhysicallySimulated() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145931)

<a id="sym-1146273"></a>

## FActorViewportTransformable::ShouldBeCarried

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 34 · prototype

```
UE_API bool FActorViewportTransformable::ShouldBeCarried() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145932)

<a id="sym-1146274"></a>

## FActorViewportTransformable::SetLinearVelocity

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 35 · prototype

```
UE_API void FActorViewportTransformable::SetLinearVelocity(const FVector & NewVelocity)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145933)

<a id="sym-1146275"></a>

## FActorViewportTransformable::GetLinearVelocity

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 36 · prototype

```
UE_API FVector FActorViewportTransformable::GetLinearVelocity() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145934)

<a id="sym-1146276"></a>

## FActorViewportTransformable::UpdateIgnoredActorList

Source/Editor/ViewportInteraction/Public/ActorViewportTransformable.h, строка 37 · prototype

```
UE_API void FActorViewportTransformable::UpdateIgnoredActorList(TArray<class AActor * > & IgnoredActors)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145935)

<a id="sym-1146277"></a>

## IViewportInteractionModule::Get

Source/Editor/ViewportInteraction/Public/IViewportInteractionModule.h, строка 23 · function

```
IViewportInteractionModule & IViewportInteractionModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IViewportInteractionModule >( "ViewportInteraction" )
```

<a id="sym-1146278"></a>

## IViewportInteractionModule::IsAvailable

Source/Editor/ViewportInteraction/Public/IViewportInteractionModule.h, строка 33 · function

```
bool IViewportInteractionModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "ViewportInteraction" )
```

<a id="sym-1146279"></a>

## UMouseCursorInteractor::UMouseCursorInteractor

Source/Editor/ViewportInteraction/Public/MouseCursorInteractor.h, строка 26 · prototype

```
UE_API UMouseCursorInteractor::UMouseCursorInteractor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146035)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1146280"></a>

## UMouseCursorInteractor::Init

Source/Editor/ViewportInteraction/Public/MouseCursorInteractor.h, строка 29 · prototype

```
UE_API void UMouseCursorInteractor::Init()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146036)

Комментарий исходника

```
Initialize default values
```

<a id="sym-1146281"></a>

## UMouseCursorInteractor::PollInput

Source/Editor/ViewportInteraction/Public/MouseCursorInteractor.h, строка 32 · prototype

```
UE_API void UMouseCursorInteractor::PollInput()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146037)

Комментарий исходника

```
ViewportInteractor overrides
```

<a id="sym-1146282"></a>

## UMouseCursorInteractor::IsModifierPressed

Source/Editor/ViewportInteraction/Public/MouseCursorInteractor.h, строка 33 · prototype

```
UE_API bool UMouseCursorInteractor::IsModifierPressed() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146038)

<a id="sym-1146283"></a>

## UMouseCursorInteractor::AllowLaserSmoothing

Source/Editor/ViewportInteraction/Public/MouseCursorInteractor.h, строка 37 · prototype

```
UE_API bool UMouseCursorInteractor::AllowLaserSmoothing() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146039)

<a id="sym-1146284"></a>

## ABaseTransformGizmo::ABaseTransformGizmo

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 54 · prototype

```
UE_API ABaseTransformGizmo::ABaseTransformGizmo()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145936)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146285"></a>

## ABaseTransformGizmo::IsEditorOnly

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 57 · function

```
bool ABaseTransformGizmo::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-1146286"></a>

## ABaseTransformGizmo::OnNewObjectsSelected

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 64 · prototype

```
UE_API void ABaseTransformGizmo::OnNewObjectsSelected()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145937)

Комментарий исходника

```
Call this when new objects become selected.  This triggers an animation transition.
```

<a id="sym-1146287"></a>

## ABaseTransformGizmo::GetInteractionType

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 69 · prototype

```
UE_API class UViewportDragOperationComponent * ABaseTransformGizmo::GetInteractionType(UActorComponent * DraggedComponent,TOptional<FTransformGizmoHandlePlacement> & OutHandlePlacement)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145938)

Комментарий исходника

```
Called by the world interaction system when one of our components is dragged by the user to find out
what type of interaction to do.  If null is passed in then we'll treat it as dragging the whole object 
(rather than a specific axis/handle)
```

<a id="sym-1146288"></a>

## ABaseTransformGizmo::GetAnimationAlpha

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 72 · prototype

```
UE_API float ABaseTransformGizmo::GetAnimationAlpha()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145939)

Комментарий исходника

```
Updates the animation with the current time and selected time
```

<a id="sym-1146289"></a>

## ABaseTransformGizmo::SetOwnerWorldInteraction

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 75 · prototype

```
UE_API void ABaseTransformGizmo::SetOwnerWorldInteraction(class UViewportWorldInteraction * InWorldInteraction)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145940)

Комментарий исходника

```
Sets the owner
```

<a id="sym-1146290"></a>

## ABaseTransformGizmo::GetOwnerWorldInteraction

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 78 · prototype

```
UE_API class UViewportWorldInteraction * ABaseTransformGizmo::GetOwnerWorldInteraction() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145941)

Комментарий исходника

```
Gets the owner
```

<a id="sym-1146291"></a>

## ABaseTransformGizmo::UpdateGizmo

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 83 · function

```
void ABaseTransformGizmo::UpdateGizmo(const EGizmoHandleTypes InGizmoType,const ECoordSystem InGizmoCoordinateSpace,const FTransform & InLocalToWorld,const FBox & InLocalBounds,const FVector & InViewLocation,const float InScaleMultiplier,bool bInAllHandlesVisible,const bool bInAllowRotationAndScaleHandles,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & InHoveringOverHandles,const float InGizmoHoverScale,const float InGizmoHoverAnimationDuration)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1146292"></a>

## ABaseTransformGizmo::GetGizmoType

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 88 · prototype

```
UE_API EGizmoHandleTypes ABaseTransformGizmo::GetGizmoType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145942)

Комментарий исходника

```
Gets the current gizmo handle type
```

<a id="sym-1146293"></a>

## ABaseTransformGizmo::GetBoundingBoxEdge

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 93 · prototype

```
UE_API void ABaseTransformGizmo::GetBoundingBoxEdge(const FBox & Box,const int32 AxisIndex,const int32 EdgeIndex,FVector & OutVertex0,FVector & OutVertex1)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145943)

Комментарий исходника

```
Static: Given a bounding box and information about which edge to query, returns the vertex positions of that edge
```

<a id="sym-1146294"></a>

## ABaseTransformGizmo::UpdateHandleVisibility

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 96 · prototype

```
UE_API void ABaseTransformGizmo::UpdateHandleVisibility(const EGizmoHandleTypes InGizmoType,const ECoordSystem InGizmoCoordinateSpace,bool bInAllHandlesVisible,UActorComponent * DraggingHandle)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145944)

Комментарий исходника

```
Updates the visibility of all the handles
```

<a id="sym-1146295"></a>

## ABaseTransformGizmo::GetShowMeasurementText

Source/Editor/ViewportInteraction/Public/VIBaseTransformGizmo.h, строка 99 · prototype

```
UE_API bool ABaseTransformGizmo::GetShowMeasurementText() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145945)

Комментарий исходника

```
Gets if the gizmo shows measurement texts
```

<a id="sym-1146296"></a>

## UGizmoHandleGroup::UGizmoHandleGroup

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 46 · prototype

```
UE_API UGizmoHandleGroup::UGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145947)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1146297"></a>

## UGizmoHandleGroup::MakeHandlePlacementForIndex

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 49 · prototype

```
UE_API FTransformGizmoHandlePlacement UGizmoHandleGroup::MakeHandlePlacementForIndex(const int32 HandleIndex) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145948)

Комментарий исходника

```
Given the unique index, makes a handle
```

<a id="sym-1146298"></a>

## UGizmoHandleGroup::MakeHandleIndex

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 52 · prototype

```
UE_API int32 UGizmoHandleGroup::MakeHandleIndex(const FTransformGizmoHandlePlacement HandlePlacement) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145949)

Комментарий исходника

```
Makes a unique index for a handle
```

<a id="sym-1146299"></a>

## UGizmoHandleGroup::MakeHandleName

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 55 · prototype

```
UE_API FString UGizmoHandleGroup::MakeHandleName(const FTransformGizmoHandlePlacement HandlePlacement) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145950)

Комментарий исходника

```
Makes up a name string for a handle
```

<a id="sym-1146300"></a>

## UGizmoHandleGroup::GetAxisVector

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 58 · prototype

```
UE_API FVector UGizmoHandleGroup::GetAxisVector(const int32 AxisIndex,const ETransformGizmoHandleDirection HandleDirection)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145951)

Комментарий исходника

```
Static: Given an axis (0-2) and a facing direction, returns the vector normal for that axis
```

<a id="sym-1146301"></a>

## UGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 61 · prototype

```
UE_API void UGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145952)

Комментарий исходника

```
Updates the Gizmo handles, needs to be implemented by derived classes
```

<a id="sym-1146302"></a>

## UGizmoHandleGroup::UpdateVisibilityAndCollision

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 65 · prototype

```
UE_API void UGizmoHandleGroup::UpdateVisibilityAndCollision(const EGizmoHandleTypes GizmoType,const ECoordSystem GizmoCoordinateSpace,const bool bAllHandlesVisible,const bool bAllowRotationAndScaleHandles,UActorComponent * DraggingHandle)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145962)

Комментарий исходника

```
Default setting the visibility and collision for all the handles in this group
```

<a id="sym-1146303"></a>

## UGizmoHandleGroup::GetDragOperationComponent

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 67 · prototype

```
UE_API class UViewportDragOperationComponent * UGizmoHandleGroup::GetDragOperationComponent()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145963)

<a id="sym-1146304"></a>

## UGizmoHandleGroup::GetDraggedHandleIndex

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 70 · prototype

```
UE_API int32 UGizmoHandleGroup::GetDraggedHandleIndex(class UStaticMeshComponent * DraggedMesh)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145953)

Комментарий исходника

```
Finds the index of DraggedMesh in HandleMeshes
```

<a id="sym-1146305"></a>

## UGizmoHandleGroup::SetGizmoMaterial

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 73 · prototype

```
UE_API void UGizmoHandleGroup::SetGizmoMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145954)

Комментарий исходника

```
Sets the Gizmo material
```

<a id="sym-1146306"></a>

## UGizmoHandleGroup::SetTranslucentGizmoMaterial

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 76 · prototype

```
UE_API void UGizmoHandleGroup::SetTranslucentGizmoMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145955)

Комментарий исходника

```
Sets the translucent Gizmo material
```

<a id="sym-1146307"></a>

## UGizmoHandleGroup::GetHandles

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 79 · prototype

```
UE_API TArray<FGizmoHandle> & UGizmoHandleGroup::GetHandles()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145956)

Комментарий исходника

```
Gets all the handles
```

<a id="sym-1146308"></a>

## UGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 82 · prototype

```
UE_API EGizmoHandleTypes UGizmoHandleGroup::GetHandleType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145957)

Комментарий исходника

```
Gets the GizmoType for this Gizmo handle
```

<a id="sym-1146309"></a>

## UGizmoHandleGroup::SupportsWorldCoordinateSpace

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 85 · function

```
bool UGizmoHandleGroup::SupportsWorldCoordinateSpace() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-1146310"></a>

## UGizmoHandleGroup::SetShowOnUniversalGizmo

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 91 · prototype

```
UE_API void UGizmoHandleGroup::SetShowOnUniversalGizmo(const bool bShowHandleUniversal)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145958)

Комментарий исходника

```
Sets if this handlegroup will be visible with the universal gizmo
```

<a id="sym-1146311"></a>

## UGizmoHandleGroup::GetShowOnUniversalGizmo

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 94 · prototype

```
UE_API bool UGizmoHandleGroup::GetShowOnUniversalGizmo() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145959)

Комментарий исходника

```
Gets if this handlegroup will be visible with the universal gizmo
```

<a id="sym-1146312"></a>

## UGizmoHandleGroup::SetOwningTransformGizmo

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 97 · prototype

```
UE_API void UGizmoHandleGroup::SetOwningTransformGizmo(class ABaseTransformGizmo * TransformGizmo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145960)

Комментарий исходника

```
Sets the owning transform gizmo for this handle group
```

<a id="sym-1146313"></a>

## UGizmoHandleGroup::UpdateHandleColor

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 101 · prototype

```
UE_API void UGizmoHandleGroup::UpdateHandleColor(const int32 AxisIndex,FGizmoHandle & Handle,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145961)

Комментарий исходника

```
Updates the colors of the dynamic material instances for the handle passed using its axis index
```

<a id="sym-1146314"></a>

## UGizmoHandleGroup::CreateMeshHandle

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 104 · prototype

```
UE_API class UGizmoHandleMeshComponent * UGizmoHandleGroup::CreateMeshHandle(class UStaticMesh * HandleMesh,const FString & ComponentName)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145964)

Комментарий исходника

```
Helper function to create gizmo handle meshes
```

<a id="sym-1146315"></a>

## UGizmoHandleGroup::CreateAndAddMeshHandle

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 107 · prototype

```
UE_API class UGizmoHandleMeshComponent * UGizmoHandleGroup::CreateAndAddMeshHandle(class UStaticMesh * HandleMesh,const FString & ComponentName,const FTransformGizmoHandlePlacement & HandlePlacement)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145965)

Комментарий исходника

```
Creates handle meshcomponent and adds it to the Handles list
```

<a id="sym-1146316"></a>

## UGizmoHandleGroup::AddMeshToHandles

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 110 · prototype

```
UE_API void UGizmoHandleGroup::AddMeshToHandles(class UGizmoHandleMeshComponent * HandleMeshComponent,const FTransformGizmoHandlePlacement & HandlePlacement)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145966)

Комментарий исходника

```
Adds the HandleMeshComponent to the Handles list
```

<a id="sym-1146317"></a>

## UGizmoHandleGroup::GetHandlePlacement

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 113 · prototype

```
UE_API FTransformGizmoHandlePlacement UGizmoHandleGroup::GetHandlePlacement(const int32 X,const int32 Y,const int32 Z) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145967)

Комментарий исходника

```
Gets the handleplacement axes
```

<a id="sym-1146318"></a>

## UGizmoHandleGroup::UpdateHoverAnimation

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 137 · prototype

```
UE_API void UGizmoHandleGroup::UpdateHoverAnimation(class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145968)

Комментарий исходника

```
Updates the hover animation for the HoveringOverHandles
```

<a id="sym-1146319"></a>

## UAxisGizmoHandleGroup::CreateHandles

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 155 · prototype

```
UE_API void UAxisGizmoHandleGroup::CreateHandles(UStaticMesh * HandleMesh,const FString & HandleComponentName)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145969)

Комментарий исходника

```
Creates mesh for every axis
```

<a id="sym-1146320"></a>

## UAxisGizmoHandleGroup::UpdateHandlesRelativeTransformOnAxis

Source/Editor/ViewportInteraction/Public/VIGizmoHandle.h, строка 161 · prototype

```
UE_API void UAxisGizmoHandleGroup::UpdateHandlesRelativeTransformOnAxis(const FTransform & HandleToCenter,const float AnimationAlpha,const float GizmoScale,const float GizmoHoverScale,const FVector & ViewLocation,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145970)

Комментарий исходника

```
Calculates the transforms of meshes of this handlegroup 
@param HandleToCenter - The offset from the center of the gizmo in roomspace
```

<a id="sym-1146321"></a>

## UGizmoHandleMeshComponent::UGizmoHandleMeshComponent

Source/Editor/ViewportInteraction/Public/VIGizmoHandleMeshComponent.h, строка 17 · prototype

```
UGizmoHandleMeshComponent::UGizmoHandleMeshComponent()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145977)

Комментарий исходника

```
Default constructor
```

<a id="sym-1146322"></a>

## UGizmoHandleMeshComponent::CreateSceneProxy

Source/Editor/ViewportInteraction/Public/VIGizmoHandleMeshComponent.h, строка 20 · prototype

```
class:FPrimitiveSceneProxy * UGizmoHandleMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145978)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1146323"></a>

## UVISettings::UVISettings

Source/Editor/ViewportInteraction/Public/VISettings.h, строка 21 · function

```
UVISettings::UVISettings()
```

AST · строки 21–24

```
22 Инициализирует — : Super()
23 Пустое тело функции.
```

<a id="sym-1146324"></a>

## UViewportDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 44 · function

```
void UViewportDragOperation::ExecuteDrag(class UViewportInteractor * Interactor,class IViewportInteractableInterface * Interactable)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1146325"></a>

## UViewportDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 52 · function

```
void UViewportDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1146326"></a>

## UViewportDragOperationComponent::UViewportDragOperationComponent

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 70 · prototype

```
UE_API UViewportDragOperationComponent::UViewportDragOperationComponent()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146040)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1146327"></a>

## UViewportDragOperationComponent::GetDragOperation

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 73 · prototype

```
UE_API UViewportDragOperation * UViewportDragOperationComponent::GetDragOperation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146041)

Комментарий исходника

```
Get the actual dragging operation
```

<a id="sym-1146328"></a>

## UViewportDragOperationComponent::SetDragOperationClass

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 76 · prototype

```
UE_API void UViewportDragOperationComponent::SetDragOperationClass(const TSubclassOf<UViewportDragOperation> InDragOperation)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146042)

Комментарий исходника

```
Sets the drag operation class that will be used next time starting dragging
```

<a id="sym-1146329"></a>

## UViewportDragOperationComponent::StartDragOperation

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 79 · prototype

```
UE_API void UViewportDragOperationComponent::StartDragOperation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146043)

Комментарий исходника

```
Starts new dragging operation
```

<a id="sym-1146330"></a>

## UViewportDragOperationComponent::ClearDragOperation

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 82 · prototype

```
UE_API void UViewportDragOperationComponent::ClearDragOperation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146044)

Комментарий исходника

```
Destroys the dragoperation
```

<a id="sym-1146331"></a>

## UViewportDragOperationComponent::IsDragging

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 85 · prototype

```
UE_API bool UViewportDragOperationComponent::IsDragging() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146045)

Комментарий исходника

```
If this operation is currently active.
```

<a id="sym-1146332"></a>

## FDraggingTransformableData::FDraggingTransformableData

Source/Editor/ViewportInteraction/Public/ViewportDragOperation.h, строка 106 · function

```
FDraggingTransformableData::FDraggingTransformableData()
```

AST · строки 106–132

```
106 Инициализирует — : Interactor(nullptr), WorldInteraction(nullptr), PassDraggedTo(FVector::ZeroVector), OptionalHandlePlacement(), DragDelta(FVector::ZeroVector), ConstrainedDragDelta(FVector::ZeroVector), OtherHandDragDelta(FVector::ZeroVector), DraggedTo(FVector::ZeroVector), OtherHandDraggedTo(FVector::ZeroVector), DragDeltaFromStart(FVector::ZeroVector), OtherHandDragDeltaFromStart(FVector::ZeroVector), LaserPointerStart(FVector::ZeroVector), LaserPointerDirection(FVector::ZeroVector), GizmoStartTransform(FTransform::Identity), GizmoLastTransform(FTransform::Identity), OutGizmoUnsnappedTargetTransform(FTransform::Identity), GizmoStartLocalBounds(ForceInitToZero), GizmoCoordinateSpace(ECoordSystem::COORD_World), bOutMovedTransformGizmo(false), bOutShouldApplyVelocitiesFromDrag(false), OutUnsnappedDraggedTo(FVector::ZeroVector), bOutTranslated(false), bOutRotated(false), bOutScaled(false), bAllowSnap(true)
132 Пустое тело функции.
```

<a id="sym-1146333"></a>

## IViewportInteractableInterface::OnPressed

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 47 · prototype

```
void IViewportInteractableInterface::OnPressed(UViewportInteractor * Interactor,const FHitResult & InHitResult,bool & bOutResultedInDrag)
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146334"></a>

## IViewportInteractableInterface::OnHover

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 50 · prototype

```
void IViewportInteractableInterface::OnHover(UViewportInteractor * Interactor)
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146335"></a>

## IViewportInteractableInterface::OnHoverEnter

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 53 · prototype

```
void IViewportInteractableInterface::OnHoverEnter(UViewportInteractor * Interactor,const FHitResult & InHitResult)
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146336"></a>

## IViewportInteractableInterface::OnHoverLeave

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 56 · prototype

```
void IViewportInteractableInterface::OnHoverLeave(UViewportInteractor * Interactor,const UActorComponent * NewComponent)
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146337"></a>

## IViewportInteractableInterface::OnDragRelease

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 59 · prototype

```
void IViewportInteractableInterface::OnDragRelease(UViewportInteractor * Interactor)
```

Явное объявление · строки 59–59

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146338"></a>

## IViewportInteractableInterface::GetDragOperationComponent

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 62 · prototype

```
class:UViewportDragOperationComponent * IViewportInteractableInterface::GetDragOperationComponent()
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146339"></a>

## IViewportInteractableInterface::CanBeSelected

Source/Editor/ViewportInteraction/Public/ViewportInteractableInterface.h, строка 65 · prototype

```
bool IViewportInteractableInterface::CanBeSelected()
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146340"></a>

## UTranslationDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 25 · prototype

```
UE_API void UTranslationDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146047)

<a id="sym-1146341"></a>

## UPlaneTranslationDragOperation::UPlaneTranslationDragOperation

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 37 · prototype

```
UE_API UPlaneTranslationDragOperation::UPlaneTranslationDragOperation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146048)

<a id="sym-1146342"></a>

## UPlaneTranslationDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 38 · prototype

```
UE_API void UPlaneTranslationDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146049)

<a id="sym-1146343"></a>

## URotateOnAngleDragOperation::URotateOnAngleDragOperation

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 50 · prototype

```
UE_API URotateOnAngleDragOperation::URotateOnAngleDragOperation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146050)

<a id="sym-1146344"></a>

## URotateOnAngleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 52 · prototype

```
UE_API void URotateOnAngleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146051)

<a id="sym-1146345"></a>

## URotateOnAngleDragOperation::GetLocalIntersectPointOnRotationGizmo

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 55 · prototype

```
UE_API FVector URotateOnAngleDragOperation::GetLocalIntersectPointOnRotationGizmo() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146052)

Комментарий исходника

```
When RotateOnAngle we intersect on a plane to rotate the transform gizmo. This is the local point from the transform gizmo location of that intersect
```

<a id="sym-1146346"></a>

## UScaleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 78 · prototype

```
UE_API void UScaleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146053)

<a id="sym-1146347"></a>

## UUniformScaleDragOperation::ExecuteDrag

Source/Editor/ViewportInteraction/Public/ViewportInteractionDragOperations.h, строка 90 · prototype

```
UE_API void UUniformScaleDragOperation::ExecuteDrag(struct FDraggingTransformableData & DraggingData)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146054)

<a id="sym-1146348"></a>

## FViewportInteractionStyle::Initialize

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 19 · prototype

```
void FViewportInteractionStyle::Initialize()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146087)

<a id="sym-1146349"></a>

## FViewportInteractionStyle::Shutdown

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 21 · prototype

```
void FViewportInteractionStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146088)

<a id="sym-1146350"></a>

## FViewportInteractionStyle::ReloadTextures

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 24 · prototype

```
void FViewportInteractionStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146091)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1146351"></a>

## FViewportInteractionStyle::Get

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 27 · prototype

```
const ISlateStyle & FViewportInteractionStyle::Get()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146092)

Комментарий исходника

```
@return The Slate style set for the UMG Style
```

<a id="sym-1146352"></a>

## FViewportInteractionStyle::GetStyleSetName

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 29 · prototype

```
FName FViewportInteractionStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146089)

<a id="sym-1146353"></a>

## FViewportInteractionStyle::GetBrush

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 31 · function

```
const FSlateBrush * FViewportInteractionStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат ViewportInteractionStyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ViewportInteractionStyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-1146354"></a>

## FViewportInteractionStyle::Create

Source/Editor/ViewportInteraction/Public/ViewportInteractionStyle.h, строка 38 · prototype

```
TSharedRef<class FSlateStyleSet> FViewportInteractionStyle::Create()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146090)

<a id="sym-1146355"></a>

## FViewportActionKeyInput::FViewportActionKeyInput

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 23 · function

```
FViewportActionKeyInput::FViewportActionKeyInput()
```

AST · строки 23–28

```
24 Инициализирует — : ActionType( NAME_None ) , Event( IE_Pressed ) , bIsInputCaptured( false ) , bIsAxis( false )
28 Пустое тело функции.
```

<a id="sym-1146356"></a>

## FViewportActionKeyInput::FViewportActionKeyInput

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 30 · function

```
FViewportActionKeyInput::FViewportActionKeyInput(const FName & InActionType)
```

AST · строки 30–35

```
31 Инициализирует — : ActionType( InActionType ) , Event( IE_Pressed ) , bIsInputCaptured( false ) , bIsAxis( false )
35 Пустое тело функции.
```

<a id="sym-1146357"></a>

## FViewportActionKeyInput::Axis

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 37 · function

```
FViewportActionKeyInput FViewportActionKeyInput::Axis(const FName & InActionType)
```

AST · строки 37–42

```
39 Объявляет — FViewportActionKeyInput Input(InActionType);
40 Записывает в Input.bIsAxis значение true
41 Возвращает Input
```

<a id="sym-1146358"></a>

## FViewportActionKeyInput::operator ==

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 60 · function

```
bool FViewportActionKeyInput::operator ==(const FViewportActionKeyInput & Other) const
```

AST · строки 60–66

```
62 Возвращает ActionType == Other.ActionType && Event == Other.Event && bIsInputCaptured == Other.bIsInputCaptured && bIsAxis == Other.bIsAxis
```

<a id="sym-1146359"></a>

## GetTypeHash

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 68 · function

```
uint32 GetTypeHash(const FViewportActionKeyInput & Input)
```

AST · строки 68–75

```
70 Объявляет — uint32 Hash = GetTypeHash(Input.ActionType);
71 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Input.Event))
72 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Input.bIsInputCaptured))
73 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Input.bIsAxis))
74 Возвращает Hash
```

<a id="sym-1146360"></a>

## FTransformGizmoHandlePlacement::GetCenterHandleCountAndFacingAxisIndex

Source/Editor/ViewportInteraction/Public/ViewportInteractionTypes.h, строка 132 · prototype

```
UE_API void FTransformGizmoHandlePlacement::GetCenterHandleCountAndFacingAxisIndex(int32 & OutCenterHandleCount,int32 & OutFacingAxisIndex,int32 & OutCenterAxisIndex) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145946)

Комментарий исходника

```
Finds the center handle count and facing axis index.  The center handle count is simply the number
of axes where the handle would be centered on the bounds along that axis.  The facing axis index is
the index (0-2) of the axis where the handle would be facing, or INDEX_NONE for corners or edges.
The center axis index is valid for edges, and defines the axis perpendicular to that edge direction,
or INDEX_NONE if it's not an edge
```

<a id="sym-1146361"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::FLowpassFilter

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 26 · prototype

```
ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::FLowpassFilter()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146093)

Комментарий исходника

```
Default constructor
```

<a id="sym-1146362"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::Filter

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 29 · prototype

```
FVector ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::Filter(const FVector & InValue,const FVector & InAlpha)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146094)

Комментарий исходника

```
Calculate
```

<a id="sym-1146363"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::IsFirstTime

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 32 · prototype

```
bool ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::IsFirstTime() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146095)

Комментарий исходника

```
If the filter was not executed yet
```

<a id="sym-1146364"></a>

## ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::GetPrevious

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 35 · prototype

```
FVector ViewportInteractionUtils::FOneEuroFilter::FLowpassFilter::GetPrevious() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146096)

Комментарий исходника

```
Get the previous filtered value
```

<a id="sym-1146365"></a>

## ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 49 · prototype

```
UE_API ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146097)

Комментарий исходника

```
Default constructor
```

<a id="sym-1146366"></a>

## ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 51 · prototype

```
UE_API ViewportInteractionUtils::FOneEuroFilter::FOneEuroFilter(const double InMinCutoff,const double InCutoffSlope,const double InDeltaCutoff)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146098)

<a id="sym-1146367"></a>

## ViewportInteractionUtils::FOneEuroFilter::Filter

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 54 · prototype

```
UE_API FVector ViewportInteractionUtils::FOneEuroFilter::Filter(const FVector & InRaw,const double InDeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146099)

Комментарий исходника

```
Smooth vector
```

<a id="sym-1146368"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetMinCutoff

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 57 · prototype

```
UE_API void ViewportInteractionUtils::FOneEuroFilter::SetMinCutoff(const double InMinCutoff)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146100)

Комментарий исходника

```
Set the minimum cutoff
```

<a id="sym-1146369"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetCutoffSlope

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 60 · prototype

```
UE_API void ViewportInteractionUtils::FOneEuroFilter::SetCutoffSlope(const double InCutoffSlope)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146101)

Комментарий исходника

```
Set the cutoff slope
```

<a id="sym-1146370"></a>

## ViewportInteractionUtils::FOneEuroFilter::SetDeltaCutoff

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 63 · prototype

```
UE_API void ViewportInteractionUtils::FOneEuroFilter::SetDeltaCutoff(const double InDeltaCutoff)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146102)

Комментарий исходника

```
Set the delta slope
```

<a id="sym-1146371"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateCutoff

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 67 · prototype

```
UE_API const FVector ViewportInteractionUtils::FOneEuroFilter::CalculateCutoff(const FVector & InValue)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146103)

<a id="sym-1146372"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 68 · prototype

```
UE_API const FVector ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha(const FVector & InCutoff,const double InDeltaTime) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146104)

<a id="sym-1146373"></a>

## ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha

Source/Editor/ViewportInteraction/Public/ViewportInteractionUtils.h, строка 69 · prototype

```
UE_API const double ViewportInteractionUtils::FOneEuroFilter::CalculateAlpha(const double InCutoff,const double InDeltaTime) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146105)

<a id="sym-1146374"></a>

## UViewportInteractor::UViewportInteractor

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 42 · prototype

```
UE_API UViewportInteractor::UViewportInteractor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146106)

Комментарий исходника

```
Default constructor
```

<a id="sym-1146375"></a>

## UViewportInteractor::GetInteractorData

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 45 · prototype

```
UE_API struct FViewportInteractorData & UViewportInteractor::GetInteractorData()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146107)

Комментарий исходника

```
Gets the private data for this interactor
```

<a id="sym-1146376"></a>

## UViewportInteractor::GetInteractorData

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 48 · prototype

```
UE_API const struct FViewportInteractorData & UViewportInteractor::GetInteractorData() const
```

Комментарий исходника

```
Gets the private data for this interactor (const)
```

<a id="sym-1146377"></a>

## UViewportInteractor::SetWorldInteraction

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 51 · prototype

```
UE_API void UViewportInteractor::SetWorldInteraction(class UViewportWorldInteraction * InWorldInteraction)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146108)

Комментарий исходника

```
Sets the world interaction
```

<a id="sym-1146378"></a>

## UViewportInteractor::GetWorldInteraction

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 55 · prototype

```
UE_API UViewportWorldInteraction * UViewportInteractor::GetWorldInteraction() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146109)

Комментарий исходника

```
Gets the world interaction
```

<a id="sym-1146379"></a>

## UViewportInteractor::SetOtherInteractor

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 58 · prototype

```
UE_API void UViewportInteractor::SetOtherInteractor(UViewportInteractor * InOtherInteractor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146110)

Комментарий исходника

```
Sets the other interactor
```

<a id="sym-1146380"></a>

## UViewportInteractor::RemoveOtherInteractor

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 61 · prototype

```
UE_API void UViewportInteractor::RemoveOtherInteractor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146111)

Комментарий исходника

```
Removes the other interactor reference for this interactor
```

<a id="sym-1146381"></a>

## UViewportInteractor::GetOtherInteractor

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 65 · prototype

```
UE_API UViewportInteractor * UViewportInteractor::GetOtherInteractor() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146112)

Комментарий исходника

```
Gets the paired interactor assigned by the world interaction, can return null when there is no other interactor
```

<a id="sym-1146382"></a>

## UViewportInteractor::Shutdown

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 69 · prototype

```
UE_API void UViewportInteractor::Shutdown()
```

Явное объявление · строки 69–69

```
69 Событие UViewportInteractor::Shutdown допускает переопределение в Blueprint. Нативная точка реализации — Shutdown_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1147.md#sym-1146113)

<a id="sym-1146383"></a>

## UViewportInteractor::Tick

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 73 · prototype

```
UE_API void UViewportInteractor::Tick(const float DeltaTime)
```

Явное объявление · строки 73–73

```
73 Событие UViewportInteractor::Tick допускает переопределение в Blueprint. Нативная точка реализации — Tick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1147.md#sym-1146114)

<a id="sym-1146384"></a>

## UViewportInteractor::GetLastHoverComponent

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 76 · prototype

```
UE_API class UActorComponent * UViewportInteractor::GetLastHoverComponent()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146116)

Комментарий исходника

```
Gets the last component hovered on by the interactor laser.
```

<a id="sym-1146385"></a>

## UViewportInteractor::AddKeyAction

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 79 · prototype

```
UE_API void UViewportInteractor::AddKeyAction(const FKey & Key,const FViewportActionKeyInput & Action)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146117)

Комментарий исходника

```
Adds a new action to the KeyToActionMap
```

<a id="sym-1146386"></a>

## UViewportInteractor::RemoveKeyAction

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 82 · prototype

```
UE_API void UViewportInteractor::RemoveKeyAction(const FKey & Key)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146118)

Комментарий исходника

```
Removes an action from the KeyToActionMap
```

<a id="sym-1146387"></a>

## UViewportInteractor::PollInput

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 85 · function

```
void UViewportInteractor::PollInput()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1146388"></a>

## UViewportInteractor::HandleInputKey

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 93 · prototype

```
UE_API bool UViewportInteractor::HandleInputKey(class FEditorViewportClient & ViewportClient,const FKey Key,const EInputEvent Event)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146119)

Комментарий исходника

```
Handles key input and translates it actions 
 C++ Child classes are expected to to call there super versions of this.
 BP will have there "Receive" versions called from within these function and do not have to call
 there parents.  They simply need to return if they handled the input or not.
```

<a id="sym-1146389"></a>

## UViewportInteractor::HandleInputAxis

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 101 · prototype

```
UE_API bool UViewportInteractor::HandleInputAxis(class FEditorViewportClient & ViewportClient,const FKey Key,const float Delta,const float DeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146120)

Комментарий исходника

```
Handles axis input and translates it to actions
C++ Child classes are expected to to call there super versions of this.
 BP will have there "Receive" versions called from within these function and do not have to call
 there parents.They simply need to return if they handled the input or not.
```

<a id="sym-1146390"></a>

## UViewportInteractor::IsModifierPressed

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 104 · function

```
bool UViewportInteractor::IsModifierPressed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–107

```
106 Возвращает false
```

<a id="sym-1146391"></a>

## UViewportInteractor::GetTransform

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 111 · prototype

```
UE_API FTransform UViewportInteractor::GetTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146122)

Комментарий исходника

```
Gets the world transform of this interactor
```

<a id="sym-1146392"></a>

## UViewportInteractor::GetRoomSpaceTransform

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 115 · prototype

```
UE_API FTransform UViewportInteractor::GetRoomSpaceTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146123)

Комментарий исходника

```
Gets the hand transform of the interactor, in the local tracking space
```

<a id="sym-1146393"></a>

## UViewportInteractor::GetLastTransform

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 119 · prototype

```
UE_API FTransform UViewportInteractor::GetLastTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146124)

Комментарий исходника

```
Gets the last world transform of this interactor
```

<a id="sym-1146394"></a>

## UViewportInteractor::GetLastRoomSpaceTransform

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 123 · prototype

```
UE_API FTransform UViewportInteractor::GetLastRoomSpaceTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146125)

Комментарий исходника

```
Gets the last hand transform of the interactor, in the local tracking space
```

<a id="sym-1146395"></a>

## UViewportInteractor::GetDraggingMode

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 127 · prototype

```
UE_API EViewportInteractionDraggingMode UViewportInteractor::GetDraggingMode() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146126)

Комментарий исходника

```
Gets the current interactor data dragging mode
```

<a id="sym-1146396"></a>

## UViewportInteractor::GetLastDraggingMode

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 130 · prototype

```
UE_API EViewportInteractionDraggingMode UViewportInteractor::GetLastDraggingMode() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146127)

Комментарий исходника

```
Gets the interactor data previous dragging mode
```

<a id="sym-1146397"></a>

## UViewportInteractor::GetDragTranslationVelocity

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 133 · prototype

```
UE_API FVector UViewportInteractor::GetDragTranslationVelocity() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146128)

Комментарий исходника

```
Gets the interactor data drag velocity
```

<a id="sym-1146398"></a>

## UViewportInteractor::SetHoverLocation

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 136 · prototype

```
UE_API void UViewportInteractor::SetHoverLocation(const FVector & InHoverLocation)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146129)

Комментарий исходника

```
Sets the hover location
```

<a id="sym-1146399"></a>

## UViewportInteractor::GetLaserPointer

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 149 · prototype

```
UE_API bool UViewportInteractor::GetLaserPointer(FVector & LaserPointerStart,FVector & LaserPointerEnd,const bool bEvenIfBlocked=false,const float LaserLengthOverride=0.0f)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146130)

Комментарий исходника

```
Gets the start and end point of the laser pointer for the specified hand

@param LasertPointerStart	(Out) The start location of the laser pointer in world space
@param LasertPointerEnd		(Out) The end location of the laser pointer in world space
@param bEvenIfBlocked		If true, returns a laser pointer even if the hand has UI in front of it (defaults to false)
@param LaserLengthOverride	If zero the default laser length (VREdMode::GetLaserLength) is used

@return	True if we have motion controller data for this hand and could return a valid result
```

<a id="sym-1146400"></a>

## UViewportInteractor::GetGrabberSphere

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 159 · prototype

```
UE_API bool UViewportInteractor::GetGrabberSphere(FSphere & OutGrabberSphere,const bool bEvenIfBlocked=false)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146131)

Комментарий исходника

```
Gets a sphere on this interactor that can be used to interact with objects in close proximity

@param	OutGrabberSphere	The sphere in world space
@param	bEvenIfBlocked	When set to true, a valid sphere may be returned even if there is UI attached in front of this interactor

@return	True if the sphere is available and valid, or false is the interactor was busy or we could not determine a valid position for the interactor
```

<a id="sym-1146401"></a>

## UViewportInteractor::GetLaserPointerMaxLength

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 162 · prototype

```
UE_API float UViewportInteractor::GetLaserPointerMaxLength() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146132)

Комментарий исходника

```
Gets the maximum length of a laser pointer
```

<a id="sym-1146402"></a>

## UViewportInteractor::PlayHapticEffect

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 165 · function

```
void UViewportInteractor::PlayHapticEffect(const float Strength)
```

Границы Ctags · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1146403"></a>

## UViewportInteractor::GetHitResultFromLaserPointer

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 179 · function

```
FHitResult UViewportInteractor::GetHitResultFromLaserPointer(TArray<AActor * > * OptionalListOfIgnoredActors,const bool bIgnoreGizmos=false,TArray<UClass * > * ObjectsInFrontOfGizmo=nullptr,const bool bEvenIfBlocked=false,const float LaserLengthOverride=0.0f)
```

Возвращает результат GetHitResultFromLaserPointer с аргументами OptionalListOfIgnoredActors, bIgnoreGizmos ? EHitResultGizmoFilterMode::All : EHitResultGizmoFilterMode::NoGizmos, ObjectsInFrontOfGizmo, bEvenIfBlocked, LaserLengthOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает GetHitResultFromLaserPointer(OptionalListOfIgnoredActors, bIgnoreGizmos ? EHitResultGizmoFilterMode::All : EHitResultGizmoFilterMode::NoGizmos, ObjectsInFrontOfGizmo, bEvenIfBlocked, LaserLengthOverride)
```

<a id="sym-1146404"></a>

## UViewportInteractor::GetHitResultFromLaserPointer

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 194 · prototype

```
UE_API FHitResult UViewportInteractor::GetHitResultFromLaserPointer(TArray<AActor * > * OptionalListOfIgnoredActors=nullptr,const EHitResultGizmoFilterMode GizmoFilterMode=EHitResultGizmoFilterMode::All,TArray<UClass * > * ObjectsInFrontOfGizmo=nullptr,const bool bEvenIfBlocked=false,const float LaserLengthOverride=0.0f)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146134)

Комментарий исходника

```
Traces along the laser pointer vector and returns what it first hits in the world

@param OptionalListOfIgnoredActors Actors to exclude from hit testing
@param GizmoFilterMode filters the types of gizmos for the hit test
@param bEvenIfUIIsInFront If true, ignores any UI that might be blocking the ray
@param LaserLengthOverride If zero the default laser length (VREdMode::GetLaserLength) is used

@return What the laster pointer hit
```

<a id="sym-1146405"></a>

## UViewportInteractor::ResetHoverState

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 197 · prototype

```
UE_API void UViewportInteractor::ResetHoverState()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146133)

Комментарий исходника

```
Reset the values before checking the hover actions
```

<a id="sym-1146406"></a>

## UViewportInteractor::CalculateDragRay

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 200 · function

```
void UViewportInteractor::CalculateDragRay(double & InOutDragRayLength,double & InOutDragRayVelocity)
```

Границы Ctags · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1146407"></a>

## UViewportInteractor::CalculateDragRay

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 203 · function

```
void UViewportInteractor::CalculateDragRay(float & InOutDragRayLength,float & InOutDragRayVelocity)
```

Границы Ctags · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1146408"></a>

## UViewportInteractor::GetTransformAndForwardVector

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 214 · prototype

```
UE_API bool UViewportInteractor::GetTransformAndForwardVector(FTransform & OutHandTransform,FVector & OutForwardVector) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146135)

Комментарий исходника

```
Creates a hand transform and forward vector for a laser pointer for a given hand

@param OutHandTransform	The created hand transform
@param OutForwardVector	The forward vector of the hand

@return	True if we have motion controller data for this hand and could return a valid result
```

<a id="sym-1146409"></a>

## UViewportInteractor::OnStartDragging

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 217 · prototype

```
UE_API void UViewportInteractor::OnStartDragging(const FVector & HitLocation,const bool bIsPlacingNewObjects)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146115)

Комментарий исходника

```
Called by StartDragging in world interaction to give the interactor a chance of acting upon starting a drag operation
```

<a id="sym-1146410"></a>

## UViewportInteractor::GetHoverLocation

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 221 · prototype

```
UE_API FVector UViewportInteractor::GetHoverLocation()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146136)

Комментарий исходника

```
Gets the interactor laser hover location
```

<a id="sym-1146411"></a>

## UViewportInteractor::IsHovering

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 224 · prototype

```
UE_API bool UViewportInteractor::IsHovering() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146137)

Комментарий исходника

```
If the interactor laser is currently hovering
```

<a id="sym-1146412"></a>

## UViewportInteractor::IsHoveringOverGizmo

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 228 · prototype

```
UE_API bool UViewportInteractor::IsHoveringOverGizmo() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146138)

Комментарий исходника

```
If the interactor laser is currently hovering over a gizmo handle
```

<a id="sym-1146413"></a>

## UViewportInteractor::SetDraggingMode

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 232 · prototype

```
UE_API void UViewportInteractor::SetDraggingMode(const EViewportInteractionDraggingMode NewDraggingMode)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146139)

Комментарий исходника

```
Sets the current dragging mode for this interactor
```

<a id="sym-1146414"></a>

## UViewportInteractor::GetIsLaserBlocked

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 235 · function

```
bool UViewportInteractor::GetIsLaserBlocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–235

```
235 Возвращает false
```

<a id="sym-1146415"></a>

## UViewportInteractor::GetActionWithName

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 239 · prototype

```
UE_API FViewportActionKeyInput * UViewportInteractor::GetActionWithName(const FName InActionName)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146140)

Комментарий исходника

```
@todo ViewportInteractor: This should be changed to return a const pointer, but we need to fix up some dragging code in WorldInteraction first
```

<a id="sym-1146416"></a>

## UViewportInteractor::GetDragHapticFeedbackStrength

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 242 · prototype

```
UE_API float UViewportInteractor::GetDragHapticFeedbackStrength() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146141)

Комментарий исходника

```
Gets the drag haptic feedback strength console variable
```

<a id="sym-1146417"></a>

## UViewportInteractor::IsHoveringOverPriorityType

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 245 · prototype

```
UE_API bool UViewportInteractor::IsHoveringOverPriorityType() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146142)

Комментарий исходника

```
If this interactor is hovering over a type that has priority from GetHitResultFromLaserPointer
```

<a id="sym-1146418"></a>

## UViewportInteractor::IsHoveringOverSelectedActor

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 248 · prototype

```
UE_API bool UViewportInteractor::IsHoveringOverSelectedActor() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146143)

Комментарий исходника

```
Returns true if currently hovering over selected actor
```

<a id="sym-1146419"></a>

## UViewportInteractor::ResetLaserEnd

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 251 · prototype

```
UE_API void UViewportInteractor::ResetLaserEnd()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146144)

Комментарий исходника

```
Reset the stored laser end location at the end of tick
```

<a id="sym-1146420"></a>

## UViewportInteractor::SetHitResultGizmoFilterMode

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 255 · prototype

```
UE_API void UViewportInteractor::SetHitResultGizmoFilterMode(EHitResultGizmoFilterMode newFilter)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146145)

Комментарий исходника

```
Sets the current gizmo filter mode used for Interaction
```

<a id="sym-1146421"></a>

## UViewportInteractor::GetHitResultGizmoFilterMode

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 259 · prototype

```
UE_API EHitResultGizmoFilterMode UViewportInteractor::GetHitResultGizmoFilterMode() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146146)

Комментарий исходника

```
Gets current gizmo filter mode used for Interaction
```

<a id="sym-1146422"></a>

## UViewportInteractor::SetCanCarry

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 263 · prototype

```
UE_API void UViewportInteractor::SetCanCarry(const bool bInCanCarry)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146147)

Комментарий исходника

```
Sets if the interactor can carry an object
```

<a id="sym-1146423"></a>

## UViewportInteractor::CanCarry

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 267 · prototype

```
UE_API bool UViewportInteractor::CanCarry() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146148)

Комментарий исходника

```
Gets if the interactor can carry an object
```

<a id="sym-1146424"></a>

## UViewportInteractor::PreviewInputKey

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 272 · function

```
void UViewportInteractor::PreviewInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

Границы Ctags · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1146425"></a>

## UViewportInteractor::PreviewInputAxis

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 275 · function

```
void UViewportInteractor::PreviewInputAxis(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const float Delta,const float DeltaTime,bool & bOutWasHandled)
```

Границы Ctags · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1146426"></a>

## UViewportInteractor::HandleInputKey

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 278 · function

```
void UViewportInteractor::HandleInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

Границы Ctags · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1146427"></a>

## UViewportInteractor::HandleInputKey_BP

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 282 · prototype

```
UE_API void UViewportInteractor::HandleInputKey_BP(const FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

Явное объявление · строки 282–282

```
282 Объявляет событие UViewportInteractor::HandleInputKey_BP для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1146428"></a>

## UViewportInteractor::HandleInputAxis

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 285 · function

```
void UViewportInteractor::HandleInputAxis(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const float Delta,const float DeltaTime,bool & bOutWasHandled)
```

Границы Ctags · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1146429"></a>

## UViewportInteractor::HandleInputAxis_BP

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 289 · prototype

```
UE_API void UViewportInteractor::HandleInputAxis_BP(const FViewportActionKeyInput & Action,const FKey Key,const float Delta,const float DeltaTime,bool & bOutWasHandled)
```

Явное объявление · строки 289–289

```
289 Объявляет событие UViewportInteractor::HandleInputAxis_BP для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1146430"></a>

## UViewportInteractor::AllowLaserSmoothing

Source/Editor/ViewportInteraction/Public/ViewportInteractor.h, строка 292 · prototype

```
UE_API bool UViewportInteractor::AllowLaserSmoothing() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146121)

Комментарий исходника

```
If this interactors allows to smooth the laser. Default is true.
```

<a id="sym-1146431"></a>

## FViewportInteractorData::FViewportInteractorData

Source/Editor/ViewportInteraction/Public/ViewportInteractorData.h, строка 163 · function

```
FViewportInteractorData::FViewportInteractorData()
```

AST · строки 163–204

```
165 Записывает в LastHoveredWidgetComponent значение nullptr
166 Записывает в HoverLocation значение TOptional<FVector>()
167 Записывает в LastHoveredActorComponent значение nullptr
168 Записывает в LastHoverLocationOverUI значение FVector::ZeroVector
170 Записывает в ClickingOnComponent значение nullptr
172 Записывает в DraggingMode значение EViewportInteractionDraggingMode::Nothing
173 Записывает в bDraggingWithGrabberSphere значение false
174 Записывает в LastDraggingMode значение EViewportInteractionDraggingMode::Nothing
175 Записывает в bWasAssistingDrag значение false
176 Записывает в bIsFirstDragUpdate значение false
177 Записывает в DragRayLength значение 0.0f
178 Записывает в LastDragToLocation значение FVector::ZeroVector
179 Записывает в InteractorTransformAtDragStart значение FTransform::Identity
180 Записывает в GrabberSphereLocationAtDragStart значение FVector::ZeroVector
181 Записывает в ImpactLocationAtDragStart значение FVector::ZeroVector
182 Записывает в DragTranslationVelocity значение FVector::ZeroVector
183 Записывает в DragRayLengthVelocity значение 0.0f
184 Записывает в bIsDrivingVelocityOfSimulatedTransformables значение false
186 Записывает в GizmoStartTransform значение FTransform::Identity
187 Записывает в GizmoStartLocalBounds значение FBox(ForceInit)
188 Записывает в GizmoLastTransform значение GizmoTargetTransform = GizmoUnsnappedTargetTransform = GizmoInterpolationSnapshotTransform = GizmoStartTransform
189 Записывает в GizmoSpaceFirstDragUpdateOffsetAlongAxis значение FVector::ZeroVector
190 Записывает в GizmoSpaceDragDeltaFromStartOffset значение FVector::ZeroVector
191 Вызывает DragOperationComponent.Reset()
192 Записывает в LastDragOperation значение nullptr
193 Записывает в LockedWorldDragMode значение ELockedWorldDragMode::Unlocked
194 Записывает в GizmoScaleSinceDragStarted значение 0.0f
195 Записывает в GizmoRotationRadiansSinceDragStarted значение 0.0f
196 Вызывает OptionalHandlePlacement.Reset()
197 Записывает в DraggingTransformGizmoComponent значение nullptr
198 Записывает в HoveringOverTransformGizmoComponent значение nullptr
199 Записывает в HoverHapticCheckLastHoveredGizmoComponent значение nullptr
201 Записывает в bHitResultIsPriorityType значение false
203 Записывает в StartHitLocationToTransformableCenter значение FVector::ZeroVector
```

<a id="sym-1146432"></a>

## FViewportTransformable::FViewportTransformable

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 21 · function

```
FViewportTransformable::FViewportTransformable()
```

AST · строки 21–24

```
22 Инициализирует — : StartTransform( FTransform::Identity )
23 Пустое тело функции.
```

<a id="sym-1146433"></a>

## FViewportTransformable::~FViewportTransformable

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 26 · function

```
FViewportTransformable::~FViewportTransformable()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1146434"></a>

## FViewportTransformable::GetTransform

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 31 · prototype

```
const FTransform FViewportTransformable::GetTransform() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146435"></a>

## FViewportTransformable::ApplyTransform

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 34 · prototype

```
void FViewportTransformable::ApplyTransform(const FTransform & NewTransform,const bool bSweep)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146436"></a>

## FViewportTransformable::BuildBoundingBox

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 37 · prototype

```
FBox FViewportTransformable::BuildBoundingBox(const FTransform & BoundingBoxToWorld) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146437"></a>

## FViewportTransformable::IsUnorientedPoint

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 41 · function

```
bool FViewportTransformable::IsUnorientedPoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1146438"></a>

## FViewportTransformable::IsPhysicallySimulated

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 47 · function

```
bool FViewportTransformable::IsPhysicallySimulated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1146439"></a>

## FViewportTransformable::ShouldBeCarried

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 53 · function

```
bool FViewportTransformable::ShouldBeCarried() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-1146440"></a>

## FViewportTransformable::SetLinearVelocity

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 59 · function

```
void FViewportTransformable::SetLinearVelocity(const FVector & NewVelocity)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1146441"></a>

## FViewportTransformable::GetLinearVelocity

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 64 · function

```
FVector FViewportTransformable::GetLinearVelocity() const
```

AST · строки 64–67

```
66 Возвращает FVector::ZeroVector
```

<a id="sym-1146442"></a>

## FViewportTransformable::UpdateIgnoredActorList

Source/Editor/ViewportInteraction/Public/ViewportTransformable.h, строка 70 · function

```
void FViewportTransformable::UpdateIgnoredActorList(TArray<class AActor * > & IgnoredActors)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1146443"></a>

## UViewportTransformer::Init

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 25 · prototype

```
UE_API void UViewportTransformer::Init(UViewportWorldInteraction * InitViewportWorldInteraction)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146149)

<a id="sym-1146444"></a>

## UViewportTransformer::Shutdown

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 28 · prototype

```
UE_API void UViewportTransformer::Shutdown()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146150)

<a id="sym-1146445"></a>

## UViewportTransformer::CanAlignToActors

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 32 · function

```
bool UViewportTransformer::CanAlignToActors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1146446"></a>

## UViewportTransformer::ShouldCenterTransformGizmoPivot

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 39 · function

```
bool UViewportTransformer::ShouldCenterTransformGizmoPivot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-1146447"></a>

## UViewportTransformer::OnStartDragging

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 46 · function

```
void UViewportTransformer::OnStartDragging(UViewportInteractor * Interactor)
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1146448"></a>

## UViewportTransformer::OnStopDragging

Source/Editor/ViewportInteraction/Public/ViewportTransformer.h, строка 50 · function

```
void UViewportTransformer::OnStopDragging(UViewportInteractor * Interactor)
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1146449"></a>

## UViewportWorldInteraction::UViewportWorldInteraction

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 58 · prototype

```
UE_API UViewportWorldInteraction::UViewportWorldInteraction()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146160)

<a id="sym-1146450"></a>

## UViewportWorldInteraction::Init

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 60 · prototype

```
UE_API void UViewportWorldInteraction::Init()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146161)

Комментарий исходника

```
UEditorExtension overrides
```

<a id="sym-1146451"></a>

## UViewportWorldInteraction::Shutdown

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 61 · prototype

```
UE_API void UViewportWorldInteraction::Shutdown()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146163)

<a id="sym-1146452"></a>

## UViewportWorldInteraction::Tick

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 62 · prototype

```
UE_API void UViewportWorldInteraction::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146168)

<a id="sym-1146453"></a>

## UViewportWorldInteraction::InitColors

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 65 · prototype

```
UE_API void UViewportWorldInteraction::InitColors()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146162)

Комментарий исходника

```
Initialize colors
```

<a id="sym-1146454"></a>

## UViewportWorldInteraction::AddInteractor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 69 · prototype

```
UE_API void UViewportWorldInteraction::AddInteractor(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146169)

Комментарий исходника

```
Adds interactor to the worldinteraction
```

<a id="sym-1146455"></a>

## UViewportWorldInteraction::RemoveInteractor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 73 · prototype

```
UE_API void UViewportWorldInteraction::RemoveInteractor(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146170)

Комментарий исходника

```
Removes interactor from the worldinteraction and removes the interactor from its paired interactor if any
```

<a id="sym-1146456"></a>

## UViewportWorldInteraction::AddMouseCursorInteractor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 77 · prototype

```
UE_API void UViewportWorldInteraction::AddMouseCursorInteractor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146249)

Комментарий исходника

```
Creates an interactor for the mouse cursor.  If one already exists, this will add a reference to it.  Remember to
call ReleaseMouseCursorInteractor() when you're done.
```

<a id="sym-1146457"></a>

## UViewportWorldInteraction::ReleaseMouseCursorInteractor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 81 · prototype

```
UE_API void UViewportWorldInteraction::ReleaseMouseCursorInteractor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146250)

Комментарий исходника

```
When you're finished with the mouse cursor interactor, call this to release it.  It will be destroyed unless
another system is still using it
```

<a id="sym-1146458"></a>

## UViewportWorldInteraction::DECLARE_EVENT_ThreeParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 84 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_ThreeParams(UViewportWorldInteraction,FOnVIHoverUpdate,class UViewportInteractor *,FVector &,bool &)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnVIHoverUpdate,class UViewportInteractor *,FVector &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1146459"></a>

## UViewportWorldInteraction::OnViewportInteractionHoverUpdate

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 85 · function

```
FOnVIHoverUpdate & UViewportWorldInteraction::OnViewportInteractionHoverUpdate()
```

Границы Ctags · строки 85–85

```
85 Возвращает OnHoverUpdateEvent
```

<a id="sym-1146460"></a>

## UViewportWorldInteraction::DECLARE_EVENT_FiveParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 88 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_FiveParams(UViewportWorldInteraction,FOnPreviewInputAction,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &,bool &,bool &)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnPreviewInputAction,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &,bool &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:87  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1146461"></a>

## UViewportWorldInteraction::OnPreviewInputAction

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 89 · function

```
FOnPreviewInputAction & UViewportWorldInteraction::OnPreviewInputAction()
```

Границы Ctags · строки 89–89

```
89 Возвращает OnPreviewInputActionEvent
```

<a id="sym-1146462"></a>

## UViewportWorldInteraction::DECLARE_EVENT_FiveParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 92 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_FiveParams(UViewportWorldInteraction,FOnVIActionHandle,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &,bool &,bool &)
```

Явное объявление · строки 92–92

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnVIActionHandle,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &,bool &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:87  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1146463"></a>

## UViewportWorldInteraction::OnViewportInteractionInputAction

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 93 · function

```
FOnVIActionHandle & UViewportWorldInteraction::OnViewportInteractionInputAction()
```

Границы Ctags · строки 93–93

```
93 Возвращает OnInputActionEvent
```

<a id="sym-1146464"></a>

## UViewportWorldInteraction::DECLARE_EVENT_ThreeParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 96 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_ThreeParams(UViewportWorldInteraction,FOnViewportInteractionInputUnhandled,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &)
```

Явное объявление · строки 96–96

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnViewportInteractionInputUnhandled,class FEditorViewportClient &,class UViewportInteractor *,const struct FViewportActionKeyInput &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1146465"></a>

## UViewportWorldInteraction::OnViewportInteractionInputUnhandled

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 97 · function

```
FOnViewportInteractionInputUnhandled & UViewportWorldInteraction::OnViewportInteractionInputUnhandled()
```

Границы Ctags · строки 97–97

```
97 Возвращает OnViewportInteractionInputUnhandledEvent
```

<a id="sym-1146466"></a>

## UViewportWorldInteraction::DECLARE_EVENT_FourParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 100 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_FourParams(UViewportWorldInteraction,FOnHandleInputKey,class FEditorViewportClient *,const FKey,const EInputEvent,bool &)
```

Явное объявление · строки 100–100

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnHandleInputKey,class FEditorViewportClient *,const FKey,const EInputEvent,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1146467"></a>

## UViewportWorldInteraction::OnHandleKeyInput

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 101 · function

```
FOnHandleInputKey & UViewportWorldInteraction::OnHandleKeyInput()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnKeyInputEvent
```

<a id="sym-1146468"></a>

## UViewportWorldInteraction::DECLARE_EVENT_SixParams

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 104 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_SixParams(UViewportWorldInteraction,FOnHandleInputAxis,class FEditorViewportClient *,const int32,const FKey,const float,const float,bool &)
```

Явное объявление · строки 104–104

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnHandleInputAxis,class FEditorViewportClient *,const int32,const FKey,const float,const float,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:96  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1146469"></a>

## UViewportWorldInteraction::OnHandleAxisInput

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 105 · function

```
FOnHandleInputAxis & UViewportWorldInteraction::OnHandleAxisInput()
```

Границы Ctags · строки 105–105

```
105 Возвращает OnAxisInputEvent
```

<a id="sym-1146470"></a>

## UViewportWorldInteraction::DECLARE_EVENT_OneParam

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 108 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_OneParam(UViewportWorldInteraction,FOnStartDragging,class UViewportInteractor *)
```

Явное объявление · строки 108–108

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnStartDragging,class UViewportInteractor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1146471"></a>

## UViewportWorldInteraction::OnStartDragging

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 109 · function

```
FOnStartDragging & UViewportWorldInteraction::OnStartDragging()
```

Границы Ctags · строки 109–109

```
109 Возвращает OnStartDraggingEvent
```

<a id="sym-1146472"></a>

## UViewportWorldInteraction::DECLARE_EVENT_OneParam

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 112 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_OneParam(UViewportWorldInteraction,FOnStopDragging,class UViewportInteractor *)
```

Явное объявление · строки 112–112

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnStopDragging,class UViewportInteractor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1146473"></a>

## UViewportWorldInteraction::OnStopDragging

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 113 · function

```
FOnStopDragging & UViewportWorldInteraction::OnStopDragging()
```

Границы Ctags · строки 113–113

```
113 Возвращает OnStopDraggingEvent
```

<a id="sym-1146474"></a>

## UViewportWorldInteraction::DECLARE_EVENT

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 116 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT(UViewportWorldInteraction,FOnFinishedMovingTransformables)
```

Явное объявление · строки 116–116

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnFinishedMovingTransformables). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1146475"></a>

## UViewportWorldInteraction::OnFinishedMovingTransformables

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 117 · function

```
FOnFinishedMovingTransformables & UViewportWorldInteraction::OnFinishedMovingTransformables()
```

Границы Ctags · строки 117–117

```
117 Возвращает OnFinishedMovingTransformablesEvent
```

<a id="sym-1146476"></a>

## UViewportWorldInteraction::DECLARE_EVENT_OneParam

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 119 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_OneParam(UViewportWorldInteraction,FOnViewportWorldInteractionTick,const float)
```

Явное объявление · строки 119–119

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnViewportWorldInteractionTick,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1146477"></a>

## UViewportWorldInteraction::OnPreWorldInteractionTick

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 120 · function

```
FOnViewportWorldInteractionTick & UViewportWorldInteraction::OnPreWorldInteractionTick()
```

Границы Ctags · строки 120–120

```
120 Возвращает OnPreWorldInteractionTickEvent
```

<a id="sym-1146478"></a>

## UViewportWorldInteraction::OnPostWorldInteractionTick

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 121 · function

```
FOnViewportWorldInteractionTick & UViewportWorldInteraction::OnPostWorldInteractionTick()
```

Границы Ctags · строки 121–121

```
121 Возвращает OnPostWorldInteractionTickEvent
```

<a id="sym-1146479"></a>

## UViewportWorldInteraction::SetTransformer

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 125 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformer(class UViewportTransformer * NewTransformer)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146171)

Комментарий исходника

```
Sets the system that should be used to transform objects in the scene.  Only one can be active at a time.  If you pass
nullptr, a default transformer for actors/components will be enabled
```

<a id="sym-1146480"></a>

## UViewportWorldInteraction::GetTransformer

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 128 · function

```
const UViewportTransformer * UViewportWorldInteraction::GetTransformer() const
```

AST · строки 128–131

```
130 Возвращает ViewportTransformer
```

<a id="sym-1146481"></a>

## UViewportWorldInteraction::SetTransformables

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 135 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformables(TArray<TUniquePtr<FViewportTransformable>> && NewTransformables,const bool bNewObjectsSelected)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146172)

Комментарий исходника

```
Sets the list of objects that this system will be responsible for transforming when interacting using the
gizmo or directly on the objects
```

<a id="sym-1146482"></a>

## UViewportWorldInteraction::SetDefaultOptionalViewportClient

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 138 · prototype

```
UE_API void UViewportWorldInteraction::SetDefaultOptionalViewportClient(const TSharedPtr<class FEditorViewportClient> & InEditorViewportClient)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146173)

Комментарий исходника

```
When using VR, this sets the viewport client that's been "possessed" by the head mounted display.  Only valid when VR is enabled.
```

<a id="sym-1146483"></a>

## UViewportWorldInteraction::PairInteractors

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 141 · prototype

```
UE_API void UViewportWorldInteraction::PairInteractors(UViewportInteractor * FirstInteractor,UViewportInteractor * SecondInteractor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146174)

Комментарий исходника

```
Pairs to interactors by setting	the other interactor for each interactor
```

<a id="sym-1146484"></a>

## UViewportWorldInteraction::AddActorToExcludeFromHitTests

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 150 · prototype

```
UE_API void UViewportWorldInteraction::AddActorToExcludeFromHitTests(AActor * ActorToExcludeFromHitTests)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146253)

Комментарий исходника

```
Adds an actor to the list of actors to never allow an interactor to hit in the scene.  No selection.  No hover.
There's no need to remove actors from this list.  They'll expire from it automatically when destroyed.

@param	ActorToExcludeFromHitTests	The actor that should be forever excluded from hit tests
```

<a id="sym-1146485"></a>

## UViewportWorldInteraction::GetActorsToExcludeFromHitTest

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 153 · function

```
const TArray<TWeakObjectPtr<AActor>> & UViewportWorldInteraction::GetActorsToExcludeFromHitTest() const
```

Границы Ctags · строки 153–156

```
155 Возвращает ActorsToExcludeFromHitTest
```

<a id="sym-1146486"></a>

## UViewportWorldInteraction::InputKey

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 162 · prototype

```
UE_API bool UViewportWorldInteraction::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146175)

<a id="sym-1146487"></a>

## UViewportWorldInteraction::InputAxis

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 163 · prototype

```
UE_API bool UViewportWorldInteraction::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146177)

<a id="sym-1146488"></a>

## UViewportWorldInteraction::PreprocessedInputKey

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 166 · prototype

```
UE_API bool UViewportWorldInteraction::PreprocessedInputKey(const FKey Key,const EInputEvent Event)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146176)

Комментарий исходника

```
Handles the key input from the Input Preprocessor
```

<a id="sym-1146489"></a>

## UViewportWorldInteraction::PreprocessedInputAxis

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 169 · prototype

```
UE_API bool UViewportWorldInteraction::PreprocessedInputAxis(const int32 ControllerId,const FKey Key,const float Delta,const double DeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146178)

Комментарий исходника

```
Handles the axis input from the Input Preprocessor
```

<a id="sym-1146490"></a>

## UViewportWorldInteraction::GetRoomTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 174 · prototype

```
UE_API FTransform UViewportWorldInteraction::GetRoomTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146179)

Комментарий исходника

```
Gets the world space transform of the calibrated VR room origin.  When using a seated VR device, this will feel like the
camera's world transform (before any HMD positional or rotation adjustments are applied.)
```

<a id="sym-1146491"></a>

## UViewportWorldInteraction::GetRoomSpaceHeadTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 178 · prototype

```
UE_API FTransform UViewportWorldInteraction::GetRoomSpaceHeadTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146180)

Комментарий исходника

```
Gets the transform of the viewport / user's HMD in room space
```

<a id="sym-1146492"></a>

## UViewportWorldInteraction::GetHeadTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 182 · prototype

```
UE_API FTransform UViewportWorldInteraction::GetHeadTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146181)

Комментарий исходника

```
Gets the transform of the viewport / user's HMD in world space
```

<a id="sym-1146493"></a>

## UViewportWorldInteraction::SetHeadTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 187 · prototype

```
UE_API void UViewportWorldInteraction::SetHeadTransform(const FTransform & NewHeadTransform)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146182)

Комментарий исходника

```
Sets a new transform for the room so that the HMD is aligned to the new transform.
The Head is kept level to the ground and only rotated on the yaw
```

<a id="sym-1146494"></a>

## UViewportWorldInteraction::HaveHeadTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 190 · prototype

```
UE_API bool UViewportWorldInteraction::HaveHeadTransform() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146183)

Комментарий исходника

```
Returns true if we actually are using VR and have a valid head location, meaning a call to GetHeadTransform() is valid
```

<a id="sym-1146495"></a>

## UViewportWorldInteraction::SetRoomTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 193 · prototype

```
UE_API void UViewportWorldInteraction::SetRoomTransform(const FTransform & NewRoomTransform)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146184)

Комментарий исходника

```
Sets a new transform for the room, in world space.  This is basically setting the editor's camera transform for the viewport
```

<a id="sym-1146496"></a>

## UViewportWorldInteraction::SetRoomTransformForNextFrame

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 196 · prototype

```
UE_API void UViewportWorldInteraction::SetRoomTransformForNextFrame(const FTransform & NewRoomTransform)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146185)

<a id="sym-1146497"></a>

## UViewportWorldInteraction::GetWorldScaleFactor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 200 · prototype

```
UE_API float UViewportWorldInteraction::GetWorldScaleFactor() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146186)

Комментарий исходника

```
Gets the world scale factor, which can be multiplied by a scale vector to convert to room space
```

<a id="sym-1146498"></a>

## UViewportWorldInteraction::GetDefaultOptionalViewportClient

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 203 · prototype

```
UE_API FEditorViewportClient * UViewportWorldInteraction::GetDefaultOptionalViewportClient() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146187)

Комментарий исходника

```
Gets the currently used viewport
```

<a id="sym-1146499"></a>

## UViewportWorldInteraction::GetMotionControllerID

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 206 · function

```
int32 UViewportWorldInteraction::GetMotionControllerID() const
```

AST · строки 206–209

```
208 Возвращает MotionControllerID
```

<a id="sym-1146500"></a>

## UViewportWorldInteraction::Undo

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 212 · prototype

```
UE_API void UViewportWorldInteraction::Undo()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146188)

Комментарий исходника

```
Invokes the editor's undo system to undo the last change
```

<a id="sym-1146501"></a>

## UViewportWorldInteraction::Redo

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 215 · prototype

```
UE_API void UViewportWorldInteraction::Redo()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146189)

Комментарий исходника

```
Redoes the last change
```

<a id="sym-1146502"></a>

## UViewportWorldInteraction::DeleteSelectedObjects

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 218 · prototype

```
UE_API void UViewportWorldInteraction::DeleteSelectedObjects()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146190)

Комментарий исходника

```
Deletes all the selected objects
```

<a id="sym-1146503"></a>

## UViewportWorldInteraction::Copy

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 221 · prototype

```
UE_API void UViewportWorldInteraction::Copy()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146191)

Комментарий исходника

```
Copies selected objects to the clipboard
```

<a id="sym-1146504"></a>

## UViewportWorldInteraction::Paste

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 224 · prototype

```
UE_API void UViewportWorldInteraction::Paste()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146192)

Комментарий исходника

```
Pastes the clipboard contents into the scene
```

<a id="sym-1146505"></a>

## UViewportWorldInteraction::Duplicate

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 227 · prototype

```
UE_API void UViewportWorldInteraction::Duplicate()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146193)

Комментарий исходника

```
Duplicates the selected objects
```

<a id="sym-1146506"></a>

## UViewportWorldInteraction::Deselect

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 230 · prototype

```
UE_API void UViewportWorldInteraction::Deselect()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146194)

Комментарий исходника

```
Deselects all the current selected objects
```

<a id="sym-1146507"></a>

## UViewportWorldInteraction::StopDragging

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 233 · prototype

```
UE_API void UViewportWorldInteraction::StopDragging(class UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146205)

Комментарий исходника

```
Called to finish a drag action with the specified interactor
```

<a id="sym-1146508"></a>

## UViewportWorldInteraction::StartDragging

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 236 · prototype

```
UE_API void UViewportWorldInteraction::StartDragging(UViewportInteractor * Interactor,UActorComponent * ClickedTransformGizmoComponent,const FVector & HitLocation,const bool bIsPlacingNewObjects,const bool bAllowInterpolationWhenPlacing,const bool bShouldUseLaserImpactDrag,const bool bStartTransaction,const bool bWithGrabberSphere)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146204)

Комментарий исходника

```
Starts dragging selected objects around.  Called when clicking and dragging on actors/gizmos in the world, or when placing new objects.
```

<a id="sym-1146509"></a>

## UViewportWorldInteraction::DECLARE_EVENT_OneParam

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 238 · prototype

```
UViewportWorldInteraction::DECLARE_EVENT_OneParam(UViewportWorldInteraction,FOnWorldScaleChanged,const float)
```

Явное объявление · строки 238–238

```
Объявляет событие. Аргументы объявления — (UViewportWorldInteraction,FOnWorldScaleChanged,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1146510"></a>

## UViewportWorldInteraction::OnWorldScaleChanged

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 239 · function

```
FOnWorldScaleChanged & UViewportWorldInteraction::OnWorldScaleChanged()
```

Границы Ctags · строки 239–239

```
239 Возвращает OnWorldScaleChangedEvent
```

<a id="sym-1146511"></a>

## UViewportWorldInteraction::SetTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 242 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformGizmoCoordinateSpace(const ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146222)

Комментарий исходника

```
Sets which transform gizmo coordinate space is used
```

<a id="sym-1146512"></a>

## UViewportWorldInteraction::GetTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 245 · prototype

```
UE_API ECoordSystem UViewportWorldInteraction::GetTransformGizmoCoordinateSpace() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146223)

Комментарий исходника

```
Returns which transform gizmo coordinate space we're using, world or local
```

<a id="sym-1146513"></a>

## UViewportWorldInteraction::GetMaxScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 248 · prototype

```
UE_API float UViewportWorldInteraction::GetMaxScale()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146224)

Комментарий исходника

```
Returns the maximum user scale
```

<a id="sym-1146514"></a>

## UViewportWorldInteraction::GetMinScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 251 · prototype

```
UE_API float UViewportWorldInteraction::GetMinScale()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146225)

Комментарий исходника

```
Returns the minimum user scale
```

<a id="sym-1146515"></a>

## UViewportWorldInteraction::SetWorldToMetersScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 255 · prototype

```
UE_API void UViewportWorldInteraction::SetWorldToMetersScale(const float NewWorldToMetersScale,const bool bCompensateRoomWorldScale=false)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146226)

Комментарий исходника

```
Sets GNewWorldToMetersScale
```

<a id="sym-1146516"></a>

## UViewportWorldInteraction::SkipInteractiveWorldMovementThisFrame

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 260 · function

```
void UViewportWorldInteraction::SkipInteractiveWorldMovementThisFrame()
```

Выполняет присваивание bSkipInteractiveWorldMovementThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–263

```
262 Записывает в bSkipInteractiveWorldMovementThisFrame значение true
```

<a id="sym-1146517"></a>

## UViewportWorldInteraction::IsInteractableComponent

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 266 · prototype

```
UE_API bool UViewportWorldInteraction::IsInteractableComponent(const UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146197)

Комментарий исходника

```
Checks to see if we're allowed to interact with the specified component
```

<a id="sym-1146518"></a>

## UViewportWorldInteraction::GetTransformGizmoActor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 270 · prototype

```
UE_API class ABaseTransformGizmo * UViewportWorldInteraction::GetTransformGizmoActor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146198)

Комментарий исходника

```
Gets the transform gizmo actor, or returns null if we currently don't have one
```

<a id="sym-1146519"></a>

## UViewportWorldInteraction::SetTransformGizmoVisible

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 273 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformGizmoVisible(const bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146215)

Комментарий исходника

```
Sets whether the transform gizmo should be visible at all
```

<a id="sym-1146520"></a>

## UViewportWorldInteraction::ShouldTransformGizmoBeVisible

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 276 · prototype

```
UE_API bool UViewportWorldInteraction::ShouldTransformGizmoBeVisible() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146216)

Комментарий исходника

```
Returns whether the transform gizmo should be visible
```

<a id="sym-1146521"></a>

## UViewportWorldInteraction::IsTransformGizmoVisible

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 280 · prototype

```
UE_API bool UViewportWorldInteraction::IsTransformGizmoVisible() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146217)

Комментарий исходника

```
Returns whether the transform gizmo is actually visible right now.  This is different than whether it 'should' be
visible, as the gizmo can be implicitly hidden if there are no selected objects, for example.
```

<a id="sym-1146522"></a>

## UViewportWorldInteraction::SetTransformGizmoScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 283 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformGizmoScale(const float NewScale)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146218)

Комментарий исходника

```
Sets how large the transform gizmo is
```

<a id="sym-1146523"></a>

## UViewportWorldInteraction::GetTransformGizmoScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 286 · prototype

```
UE_API float UViewportWorldInteraction::GetTransformGizmoScale() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146219)

Комментарий исходника

```
Returns the current transform gizmo scale
```

<a id="sym-1146524"></a>

## UViewportWorldInteraction::SetDraggedSinceLastSelection

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 289 · prototype

```
UE_API void UViewportWorldInteraction::SetDraggedSinceLastSelection(const bool bNewDraggedSinceLastSelection)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146199)

Комментарий исходника

```
Sets if objects are dragged with either hand since last time selecting something
```

<a id="sym-1146525"></a>

## UViewportWorldInteraction::SetLastDragGizmoStartTransform

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 292 · prototype

```
UE_API void UViewportWorldInteraction::SetLastDragGizmoStartTransform(const FTransform NewLastDragGizmoStartTransform)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146200)

Комментарий исходника

```
Sets the transform of the gizmo when starting drag
```

<a id="sym-1146526"></a>

## UViewportWorldInteraction::GetInteractors

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 296 · prototype

```
UE_API const TArray<UViewportInteractor * > & UViewportWorldInteraction::GetInteractors() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146201)

Комментарий исходника

```
Gets all the interactors
```

<a id="sym-1146527"></a>

## UViewportWorldInteraction::ApplyVelocityDamping

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 299 · prototype

```
UE_API void UViewportWorldInteraction::ApplyVelocityDamping(FVector & Velocity,const bool bVelocitySensitive)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146220)

Комментарий исходника

```
Given a world space velocity vector, applies inertial damping to it to slow it down
```

<a id="sym-1146528"></a>

## UViewportWorldInteraction::GetCurrentGizmoType

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 302 · prototype

```
UE_API EGizmoHandleTypes UViewportWorldInteraction::GetCurrentGizmoType() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146241)

Комментарий исходника

```
Gets the current Gizmo handle type
```

<a id="sym-1146529"></a>

## UViewportWorldInteraction::SetGizmoHandleType

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 305 · prototype

```
UE_API void UViewportWorldInteraction::SetGizmoHandleType(const EGizmoHandleTypes InGizmoHandleType)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146242)

Комментарий исходника

```
Sets the current gizmo handle type
```

<a id="sym-1146530"></a>

## UViewportWorldInteraction::SetTransformGizmoClass

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 308 · prototype

```
UE_API void UViewportWorldInteraction::SetTransformGizmoClass(const TSubclassOf<ABaseTransformGizmo> & NewTransformGizmoClass)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146243)

Комментарий исходника

```
Changes the transform gizmo class that it will change to next refresh
```

<a id="sym-1146531"></a>

## UViewportWorldInteraction::SetDraggedInteractable

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 311 · prototype

```
UE_API void UViewportWorldInteraction::SetDraggedInteractable(IViewportInteractableInterface * InDraggedInteractable,UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146244)

Комментарий исходника

```
Sets the currently dragged interactavle
```

<a id="sym-1146532"></a>

## UViewportWorldInteraction::IsOtherInteractorHoveringOverComponent

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 314 · prototype

```
UE_API bool UViewportWorldInteraction::IsOtherInteractorHoveringOverComponent(UViewportInteractor * Interactor,UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146245)

Комментарий исходника

```
Check if there is another interactor hovering over the component
```

<a id="sym-1146533"></a>

## UViewportWorldInteraction::CycleTransformGizmoCoordinateSpace

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 317 · prototype

```
UE_API void UViewportWorldInteraction::CycleTransformGizmoCoordinateSpace()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146221)

Комментарий исходника

```
Switch which transform gizmo coordinate space we're using.
```

<a id="sym-1146534"></a>

## UViewportWorldInteraction::FindPlacementPointUnderLaser

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 320 · prototype

```
UE_API bool UViewportWorldInteraction::FindPlacementPointUnderLaser(UViewportInteractor * Interactor,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146209)

Комментарий исходника

```
Figures out where to place an object when tracing it against the scene using a laser pointer
```

<a id="sym-1146535"></a>

## UViewportWorldInteraction::GetTrackingTransaction

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 323 · prototype

```
UE_API FTrackingTransaction & UViewportWorldInteraction::GetTrackingTransaction()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146210)

Комментарий исходника

```
Gets the tracking transactions
```

<a id="sym-1146536"></a>

## UViewportWorldInteraction::SetUseInputPreprocessor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 326 · prototype

```
UE_API void UViewportWorldInteraction::SetUseInputPreprocessor(bool bInUseInputPreprocessor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146207)

Комментарий исходника

```
Sets whether we should allow input events from the input preprocessor or not
```

<a id="sym-1146537"></a>

## UViewportWorldInteraction::GetTransformables

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 329 · function

```
TArray<TUniquePtr<FViewportTransformable>> & UViewportWorldInteraction::GetTransformables()
```

Границы Ctags · строки 329–332

```
331 Возвращает Transformables
```

<a id="sym-1146538"></a>

## UViewportWorldInteraction::AllowWorldMovement

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 335 · prototype

```
UE_API void UViewportWorldInteraction::AllowWorldMovement(bool bAllow)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146208)

Комментарий исходника

```
The ability to move and scale the world
```

<a id="sym-1146539"></a>

## UViewportWorldInteraction::AreAligningToActors

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 338 · prototype

```
UE_API bool UViewportWorldInteraction::AreAligningToActors() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146229)

Комментарий исходника

```
For other systems to check if the Viewport World Interaction system is currently aligning transformables to actors
```

<a id="sym-1146540"></a>

## UViewportWorldInteraction::HasCandidatesSelected

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 340 · prototype

```
UE_API bool UViewportWorldInteraction::HasCandidatesSelected()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146230)

Комментарий исходника

```
For other systems to check if the Viewport World Interaction system currently has candidate actors selected
```

<a id="sym-1146541"></a>

## UViewportWorldInteraction::SetSelectionAsCandidates

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 342 · prototype

```
UE_API void UViewportWorldInteraction::SetSelectionAsCandidates()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146231)

Комментарий исходника

```
If there are no currently selected candidates, use the currently selected actors as candidates. Otherwise, reset the candidates
```

<a id="sym-1146542"></a>

## UViewportWorldInteraction::GetCurrentDeltaTime

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 345 · prototype

```
UE_API float UViewportWorldInteraction::GetCurrentDeltaTime() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146232)

Комментарий исходника

```
Gets the current delta time, so functions that don't get the delta time passed can still get it
```

<a id="sym-1146543"></a>

## UViewportWorldInteraction::ShouldSuppressExistingCursor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 348 · prototype

```
UE_API bool UViewportWorldInteraction::ShouldSuppressExistingCursor() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146233)

Комментарий исходника

```
Getters and setters for whether or not to show the cursor on the viewport
```

<a id="sym-1146544"></a>

## UViewportWorldInteraction::SetShouldSuppressExistingCursor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 349 · function

```
void UViewportWorldInteraction::SetShouldSuppressExistingCursor(const bool bInShouldSuppressCursor)
```

Выполняет присваивание bShouldSuppressCursor из bInShouldSuppressCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–352

```
351 Записывает в bShouldSuppressCursor значение bInShouldSuppressCursor
```

<a id="sym-1146545"></a>

## UViewportWorldInteraction::ShouldForceCursor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 355 · prototype

```
UE_API bool UViewportWorldInteraction::ShouldForceCursor() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146235)

Комментарий исходника

```
Getters and setters for whether or not to show the cursor on the viewport
```

<a id="sym-1146546"></a>

## UViewportWorldInteraction::SetForceCursor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 356 · prototype

```
UE_API void UViewportWorldInteraction::SetForceCursor(const bool bInShouldForceCursor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146234)

<a id="sym-1146547"></a>

## UViewportWorldInteraction::GetAssetContainer

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 359 · prototype

```
UE_API const UViewportInteractionAssetContainer & UViewportWorldInteraction::GetAssetContainer() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146236)

Комментарий исходника

```
Gets the container for all the assets of ViewportInteraction.
```

<a id="sym-1146548"></a>

## UViewportWorldInteraction::LoadAssetContainer

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 362 · prototype

```
UE_API const UViewportInteractionAssetContainer * UViewportWorldInteraction::LoadAssetContainer()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146237)

Комментарий исходника

```
Static function to load the asset container
```

<a id="sym-1146549"></a>

## UViewportWorldInteraction::PlaySound

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 365 · prototype

```
UE_API void UViewportWorldInteraction::PlaySound(USoundBase * SoundBase,const FVector & InWorldLocation,const float InVolume=1.0f)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146238)

Комментарий исходника

```
Plays sound at location.
```

<a id="sym-1146550"></a>

## UViewportWorldInteraction::SetInVR

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 368 · prototype

```
UE_API void UViewportWorldInteraction::SetInVR(const bool bInVR)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146239)

Комментарий исходника

```
Set if this world interaction is in VR.
```

<a id="sym-1146551"></a>

## UViewportWorldInteraction::IsInVR

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 371 · prototype

```
UE_API bool UViewportWorldInteraction::IsInVR() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146240)

Комментарий исходника

```
Get if this world interaction is in VR.
```

<a id="sym-1146552"></a>

## UViewportWorldInteraction::SnapLocation

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 373 · prototype

```
UE_API FVector UViewportWorldInteraction::SnapLocation(const bool bLocalSpaceSnapping,const FVector & DesiredGizmoLocation,const FTransform & GizmoStartTransform,const FVector SnapGridBase,const bool bShouldConstrainMovement,const FVector AlignAxes)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146259)

<a id="sym-1146553"></a>

## UViewportWorldInteraction::UseLegacyInteractions

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 376 · prototype

```
UE_API void UViewportWorldInteraction::UseLegacyInteractions()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146260)

Комментарий исходника

```
Forces the VWI to fall back to standard desktop interactions
```

<a id="sym-1146554"></a>

## UViewportWorldInteraction::UseVWInteractions

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 379 · prototype

```
UE_API void UViewportWorldInteraction::UseVWInteractions()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146261)

Комментарий исходника

```
Sets the VWI to use its own interactions
```

<a id="sym-1146555"></a>

## UViewportWorldInteraction::TransitionWorld

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 383 · prototype

```
UE_API void UViewportWorldInteraction::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146164)

<a id="sym-1146556"></a>

## UViewportWorldInteraction::EnteredSimulateInEditor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 384 · prototype

```
UE_API void UViewportWorldInteraction::EnteredSimulateInEditor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146165)

<a id="sym-1146557"></a>

## UViewportWorldInteraction::LeftSimulateInEditor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 385 · prototype

```
UE_API void UViewportWorldInteraction::LeftSimulateInEditor(UWorld * SimulateWorld)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146166)

<a id="sym-1146558"></a>

## UViewportWorldInteraction::OnEditorClosed

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 390 · prototype

```
UE_API void UViewportWorldInteraction::OnEditorClosed()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146167)

Комментарий исходника

```
Called when the editor is closed
```

<a id="sym-1146559"></a>

## UViewportWorldInteraction::HoverTick

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 393 · prototype

```
UE_API void UViewportWorldInteraction::HoverTick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146195)

Комментарий исходника

```
Called every frame to update hover state
```

<a id="sym-1146560"></a>

## UViewportWorldInteraction::InteractionTick

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 396 · prototype

```
UE_API void UViewportWorldInteraction::InteractionTick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146196)

Комментарий исходника

```
Updates the interaction
```

<a id="sym-1146561"></a>

## UViewportWorldInteraction::UpdateDragging

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 400 · prototype

```
UE_API void UViewportWorldInteraction::UpdateDragging(const float DeltaTime,bool & bIsFirstDragUpdate,UViewportInteractor * Interactor,const EViewportInteractionDraggingMode DraggingMode,class UViewportDragOperation * DragOperation,const bool bWithTwoHands,const TOptional<FTransformGizmoHandlePlacement> OptionalHandlePlacement,const FVector & DragDelta,const FVector & OtherHandDragDelta,const FVector & DraggedTo,const FVector & OtherHandDraggedTo,const FVector & DragDeltaFromStart,const FVector & OtherHandDragDeltaFromStart,const FVector & LaserPointerStart,const FVector & LaserPointerDirection,const float LaserPointerMaxLength,const bool bIsLaserPointerValid,const FTransform & GizmoStartTransform,FTransform & GizmoLastTransform,FTransform & GizmoTargetTransform,FTransform & GizmoUnsnappedTargetTransform,const FTransform & GizmoInterpolationSnapshotTransform,const FBox & GizmoStartLocalBounds,const USceneComponent * const DraggingTransformGizmoComponent,FVector & GizmoSpaceFirstDragUpdateOffsetAlongAxis,FVector & DragDeltaFromStartOffset,ELockedWorldDragMode & LockedWorldDragMode,float & GizmoScaleSinceDragStarted,float & GizmoRotationRadiansSinceDragStarted,bool & bIsDrivingVelocityOfSimulatedTransformables,FVector & OutUnsnappedDraggedTo)
```

Комментарий исходника

```
Called by the world interaction system when one of our components is dragged by the user.  If null is
passed in then we'll treat it as dragging the whole object (rather than a specific axis/handle)
```

<a id="sym-1146562"></a>

## UViewportWorldInteraction::ComputeConstrainedDragDeltaFromStart

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 434 · prototype

```
UE_API FVector UViewportWorldInteraction::ComputeConstrainedDragDeltaFromStart(const bool bIsFirstDragUpdate,const bool bOnPlane,const TOptional<FTransformGizmoHandlePlacement> OptionalHandlePlacement,const FVector & DragDeltaFromStart,const FVector & LaserPointerStart,const FVector & LaserPointerDirection,const bool bIsLaserPointerValid,const FTransform & GizmoStartTransform,const float LaserPointerMaxLength,FVector & GizmoSpaceFirstDragUpdateOffsetAlongAxis,FVector & DragDeltaFromStartOffset,FVector & OutClosestPointOnLaser) const
```

Комментарий исходника

```
Given a drag delta from a starting point, contrains that delta based on a gizmo handle axis
```

<a id="sym-1146563"></a>

## UViewportWorldInteraction::FinishedMovingTransformables

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 450 · prototype

```
UE_API void UViewportWorldInteraction::FinishedMovingTransformables()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146206)

Комментарий исходника

```
Called after dragging has finished with one or both hands and all inertial movement and interpolation has finished with
the set of transformables we were working with.  Will also be called if the drag was interrupted.
```

<a id="sym-1146564"></a>

## UViewportWorldInteraction::IsSmoothSnappingEnabled

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 453 · prototype

```
UE_API bool UViewportWorldInteraction::IsSmoothSnappingEnabled() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146211)

Комментарий исходника

```
Checks to see if smooth snapping is currently enabled
```

<a id="sym-1146565"></a>

## UViewportWorldInteraction::GetTimeSinceEntered

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 456 · function

```
FTimespan UViewportWorldInteraction::GetTimeSinceEntered() const
```

AST · строки 456–459

```
458 Возвращает FTimespan::FromSeconds( FApp::GetCurrentTime() ) - AppTimeEntered
```

<a id="sym-1146566"></a>

## UViewportWorldInteraction::PollInputIfNeeded

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 462 · prototype

```
UE_API void UViewportWorldInteraction::PollInputIfNeeded()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146212)

Комментарий исходника

```
Conditionally polls input from interactors, if we haven't done that already this frame
```

<a id="sym-1146567"></a>

## UViewportWorldInteraction::RefreshTransformGizmo

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 465 · prototype

```
UE_API void UViewportWorldInteraction::RefreshTransformGizmo(const bool bNewObjectsSelected)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146213)

Комментарий исходника

```
Refreshes the transform gizmo to match the currently selected actor set
```

<a id="sym-1146568"></a>

## UViewportWorldInteraction::SpawnTransformGizmoIfNeeded

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 468 · prototype

```
UE_API void UViewportWorldInteraction::SpawnTransformGizmoIfNeeded()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146214)

Комментарий исходника

```
Spawn new transform gizmo when refreshing and at start if there is none yet or the current one is different from the TransformGizmoClass
```

<a id="sym-1146569"></a>

## UViewportWorldInteraction::GetOtherInteractorIntertiaContribute

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 471 · prototype

```
UE_API UViewportInteractor * UViewportWorldInteraction::GetOtherInteractorIntertiaContribute(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146227)

Комментарий исходника

```
Gets the inertie contribution of another interactor
```

<a id="sym-1146570"></a>

## UViewportWorldInteraction::DestroyActors

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 474 · prototype

```
UE_API void UViewportWorldInteraction::DestroyActors()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146228)

Комментарий исходника

```
Destroys the actors
```

<a id="sym-1146571"></a>

## UViewportWorldInteraction::GetSnapGridMID

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 477 · function

```
class:UMaterialInstanceDynamic * UViewportWorldInteraction::GetSnapGridMID()
```

AST · строки 477–481

```
479 Вызывает SpawnGridMeshActor()
480 Возвращает SnapGridMID
```

<a id="sym-1146572"></a>

## UViewportWorldInteraction::SpawnGridMeshActor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 484 · prototype

```
UE_API void UViewportWorldInteraction::SpawnGridMeshActor()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146246)

Комментарий исходника

```
Spawns the grid actor
```

<a id="sym-1146573"></a>

## UViewportWorldInteraction::CalculateAverageLocationOfTransformables

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 487 · prototype

```
UE_API FVector UViewportWorldInteraction::CalculateAverageLocationOfTransformables()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146247)

Комментарий исходника

```
Average location of all the current transformables
```

<a id="sym-1146574"></a>

## UViewportWorldInteraction::FindTransformGizmoAlignPoint

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 490 · prototype

```
UE_API FVector UViewportWorldInteraction::FindTransformGizmoAlignPoint(const FTransform & GizmoStartTransform,const FTransform & DesiredGizmoTransform,const bool bShouldConstrainMovement,FVector ConstraintAxes)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146251)

Комментарий исходника

```
Location the transformable should snap to if aligning to other transformables
```

<a id="sym-1146575"></a>

## UViewportWorldInteraction::DrawBoxBrackets

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 491 · prototype

```
UE_API void UViewportWorldInteraction::DrawBoxBrackets(const FBox InActor,const FTransform LocalToWorld,const FLinearColor BracketColor)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146254)

<a id="sym-1146576"></a>

## UViewportWorldInteraction::CompensateRoomTransformForWorldScale

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 494 · prototype

```
UE_API void UViewportWorldInteraction::CompensateRoomTransformForWorldScale(FTransform & InOutRoomTransform,const float InNewWorldToMetersScale,const FVector & InRoomPivotLocation)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146256)

Комментарий исходника

```
Calculate a new room transform location according to the world to meters scale
```

<a id="sym-1146577"></a>

## UViewportWorldInteraction::HasTransformableWithVelocityInSimulate

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 497 · prototype

```
UE_API bool UViewportWorldInteraction::HasTransformableWithVelocityInSimulate() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146257)

Комментарий исходника

```
If there is a transformable with velocity in simulate
```

<a id="sym-1146578"></a>

## UViewportWorldInteraction::GetModeTools

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 500 · prototype

```
UE_API class FEditorModeTools & UViewportWorldInteraction::GetModeTools() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146258)

Комментарий исходника

```
Get mode tools from the viewport client.
```

<a id="sym-1146579"></a>

## UViewportWorldInteraction::GetColor

Source/Editor/ViewportInteraction/Public/ViewportWorldInteraction.h, строка 518 · prototype

```
UE_API FLinearColor UViewportWorldInteraction::GetColor(const EColors Color,const float Multiplier=1.f) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146248)

Комментарий исходника

```
Gets the color from color type
```

<a id="sym-1146580"></a>

## FMergedSnappingPolicy::SnapScale

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 22 · function

```
void FMergedSnappingPolicy::SnapScale(FVector & Point,const FVector & GridBase)
```

AST · строки 22–28

```
24 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
26   Вызывает (*PolicyIt)->SnapScale(Point, GridBase)
```

<a id="sym-1146581"></a>

## FMergedSnappingPolicy::SnapPointToGrid

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 30 · function

```
void FMergedSnappingPolicy::SnapPointToGrid(FVector & Point,const FVector & GridBase)
```

AST · строки 30–36

```
32 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
34   Вызывает (*PolicyIt)->SnapPointToGrid(Point, GridBase)
```

<a id="sym-1146582"></a>

## FMergedSnappingPolicy::SnapRotatorToGrid

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 38 · function

```
void FMergedSnappingPolicy::SnapRotatorToGrid(FRotator & Rotation)
```

AST · строки 38–44

```
40 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
42   Вызывает (*PolicyIt)->SnapRotatorToGrid(Rotation)
```

<a id="sym-1146583"></a>

## FMergedSnappingPolicy::ClearSnappingHelpers

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 46 · function

```
void FMergedSnappingPolicy::ClearSnappingHelpers(bool bClearImmediately)
```

AST · строки 46–52

```
48 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
50   Вызывает (*PolicyIt)->ClearSnappingHelpers(bClearImmediately)
```

<a id="sym-1146584"></a>

## FMergedSnappingPolicy::DrawSnappingHelpers

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 54 · function

```
void FMergedSnappingPolicy::DrawSnappingHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 54–60

```
56 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
58   Вызывает (*PolicyIt)->DrawSnappingHelpers(View, PDI)
```

<a id="sym-1146585"></a>

## FMergedSnappingPolicy::IsRotationSnappingEnabled

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 62 · function

```
bool FMergedSnappingPolicy::IsRotationSnappingEnabled() const
```

AST · строки 62–72

```
64 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
66   Если ((*PolicyIt)->IsRotationSnappingEnabled())
68     Возвращает true
71 Возвращает false
```

<a id="sym-1146586"></a>

## FMergedSnappingPolicy::IsTranslationSnappingEnabled

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 74 · function

```
bool FMergedSnappingPolicy::IsTranslationSnappingEnabled() const
```

AST · строки 74–84

```
76 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
78   Если ((*PolicyIt)->IsTranslationSnappingEnabled())
80     Возвращает true
83 Возвращает false
```

<a id="sym-1146587"></a>

## FMergedSnappingPolicy::IsScaleSnappingEnabled

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 86 · function

```
bool FMergedSnappingPolicy::IsScaleSnappingEnabled() const
```

AST · строки 86–96

```
88 Цикл — for (auto PolicyIt = PolicyList.CreateConstIterator(); PolicyIt; ++PolicyIt)
90   Если ((*PolicyIt)->IsScaleSnappingEnabled())
92     Возвращает true
95 Возвращает false
```

<a id="sym-1146588"></a>

## FViewportSnappingModule::FViewportSnappingModule

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 107 · function

```
FViewportSnappingModule::FViewportSnappingModule()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1146589"></a>

## FViewportSnappingModule::RegisterSnappingPolicy

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 112 · function

```
void FViewportSnappingModule::RegisterSnappingPolicy(TSharedPtr<ISnappingPolicy> NewPolicy)
```

Передаёт управление MergedPolicy->PolicyList.Add с аргументами NewPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает MergedPolicy->PolicyList.Add(NewPolicy)
```

<a id="sym-1146590"></a>

## FViewportSnappingModule::UnregisterSnappingPolicy

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 117 · function

```
void FViewportSnappingModule::UnregisterSnappingPolicy(TSharedPtr<ISnappingPolicy> PolicyToRemove)
```

Передаёт управление MergedPolicy->PolicyList.Remove с аргументами PolicyToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает MergedPolicy->PolicyList.Remove(PolicyToRemove)
```

<a id="sym-1146591"></a>

## FViewportSnappingModule::GetMergedPolicy

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 122 · function

```
TSharedPtr<ISnappingPolicy> FViewportSnappingModule::GetMergedPolicy()
```

AST · строки 122–125

```
124 Возвращает MergedPolicy
```

<a id="sym-1146592"></a>

## FViewportSnappingModule::StartupModule

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 130 · function

```
void FViewportSnappingModule::StartupModule()
```

AST · строки 130–133

```
132 Записывает в MergedPolicy значение MakeShareable(new FMergedSnappingPolicy)
```

<a id="sym-1146593"></a>

## FViewportSnappingModule::ShutdownModule

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 135 · function

```
void FViewportSnappingModule::ShutdownModule()
```

Передаёт управление MergedPolicy.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает MergedPolicy.Reset()
```

<a id="sym-1146594"></a>

## IMPLEMENT_MODULE

Source/Editor/ViewportSnapping/Private/ViewportSnappingModule.cpp, строка 142 · prototype

```
IMPLEMENT_MODULE(FViewportSnappingModule,ViewportSnapping)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1146595"></a>

## ISnappingPolicy::~ISnappingPolicy

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 13 · prototype

```
ISnappingPolicy::~ISnappingPolicy()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1146596"></a>

## ISnappingPolicy::SnapScale

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 21 · prototype

```
void ISnappingPolicy::SnapScale(FVector & Point,const FVector & GridBase)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146597"></a>

## ISnappingPolicy::SnapPointToGrid

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 29 · prototype

```
void ISnappingPolicy::SnapPointToGrid(FVector & Point,const FVector & GridBase)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146598"></a>

## ISnappingPolicy::SnapRotatorToGrid

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 36 · prototype

```
void ISnappingPolicy::SnapRotatorToGrid(FRotator & Rotation)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146599"></a>

## ISnappingPolicy::ClearSnappingHelpers

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 43 · prototype

```
void ISnappingPolicy::ClearSnappingHelpers(bool bClearImmediately=false)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146600"></a>

## ISnappingPolicy::DrawSnappingHelpers

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 51 · prototype

```
void ISnappingPolicy::DrawSnappingHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146601"></a>

## ISnappingPolicy::IsRotationSnappingEnabled

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 56 · prototype

```
bool ISnappingPolicy::IsRotationSnappingEnabled() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146602"></a>

## ISnappingPolicy::IsTranslationSnappingEnabled

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 61 · prototype

```
bool ISnappingPolicy::IsTranslationSnappingEnabled() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146603"></a>

## ISnappingPolicy::IsScaleSnappingEnabled

Source/Editor/ViewportSnapping/Public/ISnappingPolicy.h, строка 66 · prototype

```
bool ISnappingPolicy::IsScaleSnappingEnabled() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146604"></a>

## IViewportSnappingModule::RegisterSnappingPolicy

Source/Editor/ViewportSnapping/Public/ViewportSnappingModule.h, строка 18 · prototype

```
void IViewportSnappingModule::RegisterSnappingPolicy(TSharedPtr<ISnappingPolicy> NewPolicy)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146605"></a>

## IViewportSnappingModule::UnregisterSnappingPolicy

Source/Editor/ViewportSnapping/Public/ViewportSnappingModule.h, строка 19 · prototype

```
void IViewportSnappingModule::UnregisterSnappingPolicy(TSharedPtr<ISnappingPolicy> PolicyToRemove)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146606"></a>

## IViewportSnappingModule::GetMergedPolicy

Source/Editor/ViewportSnapping/Public/ViewportSnappingModule.h, строка 21 · prototype

```
TSharedPtr<ISnappingPolicy> IViewportSnappingModule::GetMergedPolicy()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1146607"></a>

## IViewportSnappingModule::GetSnapManager

Source/Editor/ViewportSnapping/Public/ViewportSnappingModule.h, строка 23 · function

```
TSharedPtr<ISnappingPolicy> IViewportSnappingModule::GetSnapManager()
```

AST · строки 23–27

```
25 Объявляет — IViewportSnappingModule& Module = FModuleManager::LoadModuleChecked<IViewportSnappingModule>("ViewportSnapping");
26 Возвращает Module.GetMergedPolicy()
```

<a id="sym-1146608"></a>

## UMaterialCacheVirtualTextureTagFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Classes/MaterialCacheVirtualTextureTagFactory.h, строка 17 · prototype

```
UObject * UMaterialCacheVirtualTextureTagFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146653)

<a id="sym-1146609"></a>

## FRuntimeVirtualTextureDetailsCustomization::MakeInstance

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FRuntimeVirtualTextureDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146679)

<a id="sym-1146610"></a>

## FRuntimeVirtualTextureDetailsCustomization::FRuntimeVirtualTextureDetailsCustomization

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 22 · prototype

```
FRuntimeVirtualTextureDetailsCustomization::FRuntimeVirtualTextureDetailsCustomization()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146678)

<a id="sym-1146611"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshMaterialTypes

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 25 · prototype

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshMaterialTypes()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146686)

Комментарий исходника

```
Refresh array of supported material types.
```

<a id="sym-1146612"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 28 · prototype

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146687)

Комментарий исходника

```
Callback for updating text values after an edit.
```

<a id="sym-1146613"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshDetailsView

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 30 · prototype

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146688)

Комментарий исходника

```
Callback for full update of details view after an edit.
```

<a id="sym-1146614"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 33 · prototype

```
void FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146681)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-1146615"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::MakeInstance

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 56 · prototype

```
TSharedRef<IDetailCustomization> FRuntimeVirtualTextureComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146690)

<a id="sym-1146616"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::FRuntimeVirtualTextureComponentDetailsCustomization

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 59 · prototype

```
FRuntimeVirtualTextureComponentDetailsCustomization::FRuntimeVirtualTextureComponentDetailsCustomization()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146689)

<a id="sym-1146617"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsSetBoundsEnabled

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 62 · prototype

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsSetBoundsEnabled() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146695)

Комментарий исходника

```
Returns true if SetBounds button is enabled
```

<a id="sym-1146618"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::SetBounds

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 64 · prototype

```
FReply FRuntimeVirtualTextureComponentDetailsCustomization::SetBounds()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146696)

Комментарий исходника

```
Callback for Set Bounds button
```

<a id="sym-1146619"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 67 · prototype

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146697)

Комментарий исходника

```
Returns true if BuildStreamedMips button is enabled
```

<a id="sym-1146620"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::GetBuildAllStreamedMipsVisible

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 69 · prototype

```
EVisibility FRuntimeVirtualTextureComponentDetailsCustomization::GetBuildAllStreamedMipsVisible() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146698)

Комментарий исходника

```
Returns the visibility of the BuildAllStreamedMips button
```

<a id="sym-1146621"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureSet

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 71 · prototype

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureSet() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146699)

Комментарий исходника

```
Returns true if the streaming texture is setup
```

<a id="sym-1146622"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 73 · prototype

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146700)

Комментарий исходника

```
Returns true if the streaming texture is up to date
```

<a id="sym-1146623"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 75 · prototype

```
FReply FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips(bool bBuildAll)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146702)

Комментарий исходника

```
Callback for Build button
```

<a id="sym-1146624"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureDetailsCustomization.h, строка 78 · prototype

```
void FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146691)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-1146625"></a>

## URuntimeVirtualTextureFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Classes/RuntimeVirtualTextureFactory.h, строка 22 · prototype

```
UObject * URuntimeVirtualTextureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146704)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1146626"></a>

## UVirtualTextureBuilderFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Classes/VirtualTextureBuilderFactory.h, строка 17 · prototype

```
UObject * UVirtualTextureBuilderFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146764)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1146627"></a>

## UVirtualTextureBuilderFactory::GetDisplayName

Source/Editor/VirtualTexturingEditor/Classes/VirtualTextureBuilderFactory.h, строка 18 · prototype

```
FText UVirtualTextureBuilderFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146765)

<a id="sym-1146628"></a>

## UVirtualTextureBuilderFactory::GetToolTip

Source/Editor/VirtualTexturingEditor/Classes/VirtualTextureBuilderFactory.h, строка 19 · prototype

```
FText UVirtualTextureBuilderFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146766)

<a id="sym-1146629"></a>

## UVirtualTextureBuilderFactory::GetDefaultNewAssetName

Source/Editor/VirtualTexturingEditor/Classes/VirtualTextureBuilderFactory.h, строка 20 · prototype

```
FString UVirtualTextureBuilderFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146767)

<a id="sym-1146630"></a>

## UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetDisplayName

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_MaterialCacheVirtualTextureTag.h, строка 14 · function

```
FText UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_MaterialCacheVirtualTextureTag", "Material Cache Virtual Texture Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_MaterialCacheVirtualTextureTag", "Material Cache Virtual Texture Tag")
```

<a id="sym-1146631"></a>

## UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetClass

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_MaterialCacheVirtualTextureTag.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetClass() const
```

Возвращает результат UMaterialCacheVirtualTextureTag::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UMaterialCacheVirtualTextureTag::StaticClass()
```

<a id="sym-1146632"></a>

## UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetColor

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_MaterialCacheVirtualTextureTag.h, строка 16 · function

```
FLinearColor UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(255, 100, 100)
```

<a id="sym-1146633"></a>

## UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetCategories

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_MaterialCacheVirtualTextureTag.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialCacheVirtualTextureTag::GetAssetCategories() const
```

AST · строки 17–24

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "AssetDefinition_MaterialCacheVirtualTextureTagSubMenu", "Virtual Texture"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-1146634"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRuntimeVirtualTextureFixMaterial,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1146635"></a>

## MenuExtension::RuntimeVirtualTexture::GetReferencersOfType

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 28 · function

```
void MenuExtension::RuntimeVirtualTexture::GetReferencersOfType(UObject * Object,TArray<T * > & OutObjects)
```

AST · строки 28–41

```
30 Объявляет — TArray<FAssetData> AssetDatas;
31 Вызывает UAssetRegistryHelpers::FindReferencersOfAssetOfClass(Object, { T::StaticClass() }, AssetDatas)
33 Перебор — for (auto Data : AssetDatas)
35   Объявляет — T* TypedAsset = Cast<T>(Data.GetAsset());
36   Если (TypedAsset != nullptr)
38     Вызывает OutObjects.Add(TypedAsset)
```

<a id="sym-1146636"></a>

## MenuExtension::RuntimeVirtualTexture::FindAllMaterials

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 43 · function

```
void MenuExtension::RuntimeVirtualTexture::FindAllMaterials(URuntimeVirtualTexture * RuntimeVirtualTexture,TArray<UMaterial * > & OutMaterials,TArray<UMaterialFunctionInterface * > & OutFunctions)
```

AST · строки 43–62

```
45 Объявляет — TArray<UMaterialInterface*> MaterialInterfaces;
46 Вызывает GetReferencersOfType(RuntimeVirtualTexture, MaterialInterfaces)
48 Перебор — for (UMaterialInterface *MaterialInterface : MaterialInterfaces)
50   Объявляет — UMaterial* Material = Cast<UMaterial>(MaterialInterface);
52   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface);
53   Если (MaterialInstance != nullptr)
55     Записывает в Material значение MaterialInstance->GetMaterial()
58   Вызывает OutMaterials.AddUnique(Material)
61 Вызывает GetReferencersOfType(RuntimeVirtualTexture, OutFunctions)
```

<a id="sym-1146637"></a>

## MenuExtension::RuntimeVirtualTexture::FixMaterialUsage

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 64 · function

```
void MenuExtension::RuntimeVirtualTexture::FixMaterialUsage(URuntimeVirtualTexture * RuntimeVirtualTexture)
```

AST · строки 64–163

```
66 Объявляет — TArray<UPackage*> PackagesToSave;
68 Вызывает UE_LOG(LogRuntimeVirtualTextureFixMaterial, Log, TEXT("Begin fix material usage for '%s' ..."), *RuntimeVirtualTexture->GetName())
70 Объявляет — TArray<UMaterial*> Materials;
71 Объявляет — TArray<UMaterialFunctionInterface*> Functions;
72 Вызывает FindAllMaterials(RuntimeVirtualTexture, Materials, Functions)
74 Объявляет — int32 TaskCount = Materials.Num() + Functions.Num();
75 Объявляет — FScopedSlowTask Task(static_cast<float>(TaskCount), LOCTEXT("RuntimeVirtualTexture_FixMaterialUsageProgress", "Fixing materials for Runtime Virtual Texture usage..."));
76 Вызывает Task.MakeDialog()
78 Перебор — for (UMaterial* Material : Materials)
80   Вызывает Task.EnterProgressFrame()
82   Объявляет — bool bMaterialModified = false;
83   Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
85     Объявляет — UMaterialExpressionRuntimeVirtualTextureSample* RVTSampleExpression = Cast<UMaterialExpressionRuntimeVirtualTextureSample>(Expression);
86     Если (RVTSampleExpression)
88       Если (RuntimeVirtualTexture == RVTSampleExpression->VirtualTexture)
90         Если (RVTSampleExpression->InitVirtualTextureDependentSettings())
92           Вызывает Expression->Modify()
94           Объявляет — FPropertyChangedEvent Event(UMaterialExpressionTextureBase::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMaterialExpressionRuntimeVirtualTextureSample, MaterialType)));
95           Вызывает Expression->PostEditChangeProperty(Event)
97           Записывает в bMaterialModified значение true
103   Если (bMaterialModified)
105     Вызывает UE_LOG(LogRuntimeVirtualTextureFixMaterial, Log, TEXT("  Recompile material '%s' ..."), *Material->GetName())
107     Объявляет — FScopedSlowTask CompileTask(1, FText::AsCultureInvariant(Material->GetName()));
108     Вызывает CompileTask.MakeDialog()
109     Вызывает CompileTask.EnterProgressFrame()
111     Вызывает UMaterialEditingLibrary::RecompileMaterial(Material)
113     Вызывает PackagesToSave.Add(Material->GetOutermost())
117 Перебор — for (UMaterialFunctionInterface *Function : Functions)
119   Вызывает Task.EnterProgressFrame()
121   Объявляет — bool bFunctionModified = false;
122   Перебор — for (const TObjectPtr<UMaterialExpression>& Expression : Function->GetExpressions())
124     Объявляет — UMaterialExpressionRuntimeVirtualTextureSample* RVTSampleExpression = Cast<UMaterialExpressionRuntimeVirtualTextureSample>(Expression);
125     Если (RVTSampleExpression)
127       Если (RuntimeVirtualTexture == RVTSampleExpression->VirtualTexture)
129         Если (RVTSampleExpression->InitVirtualTextureDependentSettings())
131           Вызывает Expression->Modify()
133           Объявляет — FPropertyChangedEvent Event(UMaterialExpressionTextureBase::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMaterialExpressionRuntimeVirtualTextureSample, MaterialType)));
134           Вызывает Expression->PostEditChangeProperty(Event)
136           Записывает в bFunctionModified значение true
142   Если (bFunctionModified)
144     Вызывает UE_LOG(LogRuntimeVirtualTextureFixMaterial, Log, TEXT("  Update function '%s' ..."), *Function->GetName())
146     Объявляет — FScopedSlowTask CompileTask(1, FText::AsCultureInvariant(Function->GetName()));
147     Вызывает CompileTask.MakeDialog()
148     Вызывает CompileTask.EnterProgressFrame()
150     Вызывает UMaterialEditingLibrary::UpdateMaterialFunction(Function, nullptr)
152     Вызывает PackagesToSave.Add(Function->GetOutermost())
156 Вызывает UE_LOG(LogRuntimeVirtualTextureFixMaterial, Log, TEXT("End fix material usage for '%s' ..."), *RuntimeVirtualTexture->GetName())
159 Если (PackagesToSave.Num())
161   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, true)
```

<a id="sym-1146638"></a>

## MenuExtension::RuntimeVirtualTexture::ExecuteFindMaterials

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 165 · function

```
void MenuExtension::RuntimeVirtualTexture::ExecuteFindMaterials(const FToolMenuContext & InContext)
```

AST · строки 165–192

```
167 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
168 Если (CBContext == nullptr)
170   Завершает вызов без значения
173 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
174 Если (AssetData.Num() != 1)
176   Завершает вызов без значения
179 Объявляет — TArray<FAssetData> Materials;
180 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = CBContext->LoadFirstSelectedObject<URuntimeVirtualTexture>();
182 Если (RuntimeVirtualTexture != nullptr)
184   Вызывает UAssetRegistryHelpers::FindReferencersOfAssetOfClass(RuntimeVirtualTexture, { UMaterialInterface::StaticClass(), UMaterialFunction::StaticClass() }, Materials)
187 Если (Materials.Num() > 0)
189   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
190   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Materials)
```

<a id="sym-1146639"></a>

## MenuExtension::RuntimeVirtualTexture::ExecuteFixMaterialUsage

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 194 · function

```
void MenuExtension::RuntimeVirtualTexture::ExecuteFixMaterialUsage(const FToolMenuContext & InContext)
```

AST · строки 194–216

```
196 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
197 Если (CBContext == nullptr)
199   Завершает вызов без значения
202 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
203 Если (AssetData.Num() != 1)
205   Завершает вызов без значения
208 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = CBContext->LoadFirstSelectedObject<URuntimeVirtualTexture>();
209 Если (RuntimeVirtualTexture != nullptr)
211   Вызывает FixMaterialUsage(RuntimeVirtualTexture)
213   Вызывает FEditorDelegates::RefreshEditor.Broadcast()
214   Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1146640"></a>

## MenuExtension::RuntimeVirtualTexture::IsOneAssetSelected

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 218 · function

```
bool MenuExtension::RuntimeVirtualTexture::IsOneAssetSelected(const FToolMenuContext & InContext)
```

AST · строки 218–228

```
220 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
221 Если (CBContext == nullptr)
223   Возвращает false
226 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
227 Возвращает AssetData.Num() == 1
```

<a id="sym-1146641"></a>

## MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 231 · function

```
MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102
```

Лямбда AST · строки 231–279

```
230 Захват лямбды — []
232 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Runtime Virtual Texture Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(URuntimeVirtualTexture::StaticClass()); FToolMenuSection& RuntimeVirtualTextureSection = Menu->FindOrAddSection("GetAssetActions"); RuntimeVirtualTextureSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == URuntimeVirtualTexture::StaticClass()->GetClassPathName()) { const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(URuntimeVirtualTexture::StaticClass()); // Find Material { const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FindMaterialsTooltip", "Finds all materials that use this texture in the content browser."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction); } // Fix Material { const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsage", "Fix Material Usage"); const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsageTooltip", "Find materials using this Runtime Virtual Texture and fix any mismatching content types."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFixMaterialUsage); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction); } } } } })); } }))
```

<a id="sym-1146642"></a>

## MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102::__anon53dcd7810202

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 233 · function

```
MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102::__anon53dcd7810202()
```

Лямбда AST · строки 233–278

```
232 Захват лямбды — []
234 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
238 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(URuntimeVirtualTexture::StaticClass());
240 Объявляет — FToolMenuSection& RuntimeVirtualTextureSection = Menu->FindOrAddSection("GetAssetActions");
241 Вызывает RuntimeVirtualTextureSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == URuntimeVirtualTexture::StaticClass()->GetClassPathName()) { const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(URuntimeVirtualTexture::StaticClass()); // Find Material { const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FindMaterialsTooltip", "Finds all materials that use this texture in the content browser."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction); } // Fix Material { const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsage", "Fix Material Usage"); const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsageTooltip", "Find materials using this Runtime Virtual Texture and fix any mismatching content types."); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFixMaterialUsage); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-1146643"></a>

## MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102::__anon53dcd7810202::__anon53dcd7810302

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.cpp, строка 242 · function

```
MenuExtension::RuntimeVirtualTexture::__anon53dcd7810102::__anon53dcd7810202::__anon53dcd7810302(FToolMenuSection& InSection)
```

Лямбда AST · строки 242–276

```
241 Захват лямбды — []
243 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
245   Если (Context->SelectedAssets.Num() > 0)
247     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
248     Если (AssetData.AssetClassPath == URuntimeVirtualTexture::StaticClass()->GetClassPathName())
250       Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(URuntimeVirtualTexture::StaticClass());
254       Объявляет — const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FindMaterials", "Find Materials Using This");
255       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FindMaterialsTooltip", "Finds all materials that use this texture in the content browser.");
257       Объявляет — FToolUIAction UIAction;
258       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials)
259       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected)
260       Вызывает InSection.AddMenuEntry("DialogWave_PlaySound", Label, ToolTip, Icon, UIAction)
265       Объявляет — const TAttribute<FText> Label = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsage", "Fix Material Usage");
266       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("RuntimeVirtualTexture_FixMaterialUsageTooltip", "Find materials using this Runtime Virtual Texture and fix any mismatching content types.");
268       Объявляет — FToolUIAction UIAction;
269       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFixMaterialUsage)
270       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected)
271       Вызывает InSection.AddMenuEntry("DialogWave_StopSound", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1146644"></a>

## UAssetDefinition_RuntimeVirtualTexture::GetAssetDisplayName

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.h, строка 14 · function

```
FText UAssetDefinition_RuntimeVirtualTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_RuntimeVirtualTexture", "Runtime Virtual Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_RuntimeVirtualTexture", "Runtime Virtual Texture")
```

<a id="sym-1146645"></a>

## UAssetDefinition_RuntimeVirtualTexture::GetAssetColor

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.h, строка 15 · function

```
FLinearColor UAssetDefinition_RuntimeVirtualTexture::GetAssetColor() const
```

Возвращает результат FColor с аргументами 128, 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(128, 128, 128)
```

<a id="sym-1146646"></a>

## UAssetDefinition_RuntimeVirtualTexture::GetAssetClass

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_RuntimeVirtualTexture::GetAssetClass() const
```

Возвращает результат URuntimeVirtualTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает URuntimeVirtualTexture::StaticClass()
```

<a id="sym-1146647"></a>

## UAssetDefinition_RuntimeVirtualTexture::GetAssetCategories

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_RuntimeVirtualTexture.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RuntimeVirtualTexture::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "AssetDefinition_RuntimeVirtualTextureSubMenu", "Virtual Texture"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-1146648"></a>

## UAssetDefinition_VirtualTextureBuilder::GetAssetDisplayName

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_VirtualTextureBuilder.h, строка 14 · function

```
FText UAssetDefinition_VirtualTextureBuilder::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_VirtualTextureBuilder", "Streaming Runtime Virtual Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_VirtualTextureBuilder", "Streaming Runtime Virtual Texture")
```

<a id="sym-1146649"></a>

## UAssetDefinition_VirtualTextureBuilder::GetAssetClass

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_VirtualTextureBuilder.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VirtualTextureBuilder::GetAssetClass() const
```

Возвращает результат UVirtualTextureBuilder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UVirtualTextureBuilder::StaticClass()
```

<a id="sym-1146650"></a>

## UAssetDefinition_VirtualTextureBuilder::GetAssetColor

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_VirtualTextureBuilder.h, строка 16 · function

```
FLinearColor UAssetDefinition_VirtualTextureBuilder::GetAssetColor() const
```

Возвращает результат FColor с аргументами 128, 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(128, 128, 128)
```

<a id="sym-1146651"></a>

## UAssetDefinition_VirtualTextureBuilder::GetAssetCategories

Source/Editor/VirtualTexturingEditor/Private/AssetDefinition_VirtualTextureBuilder.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VirtualTextureBuilder::GetAssetCategories() const
```

AST · строки 17–24

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "AssetDefinition_VirtualTextureBuilderSubMenu", "Virtual Texture"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-1146652"></a>

## UMaterialCacheVirtualTextureTagFactory::UMaterialCacheVirtualTextureTagFactory

Source/Editor/VirtualTexturingEditor/Private/MaterialCacheVirtualTextureTagFactory.cpp, строка 8 · function

```
UMaterialCacheVirtualTextureTagFactory::UMaterialCacheVirtualTextureTagFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–16

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в SupportedClass значение UMaterialCacheVirtualTextureTag::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в bEditorImport значение false
```

<a id="sym-1146653"></a>

## UMaterialCacheVirtualTextureTagFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Private/MaterialCacheVirtualTextureTagFactory.cpp, строка 18 · function

```
UObject * UMaterialCacheVirtualTextureTagFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–23

```
20 Объявляет — UMaterialCacheVirtualTextureTag* Tag = NewObject<UMaterialCacheVirtualTextureTag>(InParent, Class, Name, Flags);
21 Вызывает check(Tag)
22 Возвращает Tag
```

<a id="sym-1146654"></a>

## UMeshPaintVirtualTextureThumbnailRenderer::UMeshPaintVirtualTextureThumbnailRenderer

Source/Editor/VirtualTexturingEditor/Private/MeshPaintVirtualTextureThumbnailRenderer.cpp, строка 8 · function

```
UMeshPaintVirtualTextureThumbnailRenderer::UMeshPaintVirtualTextureThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1146655"></a>

## UMeshPaintVirtualTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/MeshPaintVirtualTextureThumbnailRenderer.cpp, строка 13 · function

```
bool UMeshPaintVirtualTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

Возвращает результат UTextureThumbnailRenderer::CanVisualizeAsset с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UTextureThumbnailRenderer::CanVisualizeAsset(Object)
```

<a id="sym-1146656"></a>

## UMeshPaintVirtualTextureThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/MeshPaintVirtualTextureThumbnailRenderer.cpp, строка 18 · function

```
void UMeshPaintVirtualTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

Передаёт управление UTextureThumbnailRenderer::Draw с аргументами Object, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UTextureThumbnailRenderer::Draw(Object, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-1146657"></a>

## UMeshPaintVirtualTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/MeshPaintVirtualTextureThumbnailRenderer.h, строка 14 · prototype

```
bool UMeshPaintVirtualTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146655)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-1146658"></a>

## UMeshPaintVirtualTextureThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/MeshPaintVirtualTextureThumbnailRenderer.h, строка 15 · prototype

```
void UMeshPaintVirtualTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146656)

<a id="sym-1146659"></a>

## __anon5d26f58c0111::FTileRenderResources::FTileRenderResources

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 36 · function

```
__anon5d26f58c0111::FTileRenderResources::FTileRenderResources(int32 InTileSize,int32 InNumTilesX,int32 InNumTilesY,int32 InNumLayers,TArrayView<EPixelFormat> const & InLayerFormats)
```

AST · строки 36–52

```
37 Инициализирует — : TileSize(InTileSize) , NumLayers(InNumLayers) , TotalSizeBytes(0)
41 Вызывает LayerFormats.SetNumZeroed(InNumLayers)
42 Вызывает LayerOffsets.SetNumZeroed(InNumLayers)
44 Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
46   Вызывает check(InLayerFormats[Layer] == PF_G16 || InLayerFormats[Layer] == PF_B8G8R8A8 || InLayerFormats[Layer] == PF_DXT1 || InLayerFormats[Layer] == PF_DXT5 || InLayerFormats[Layer] == PF_BC4 || InLayerFormats[Layer] == PF_BC5 || InLayerFormats[Layer] == PF_R5G6B5_UNORM || InLayerFormats[Layer] == PF_B5G5R5A1_UNORM)
48   Записывает в LayerFormats[Layer] значение InLayerFormats[Layer] == PF_G16 || InLayerFormats[Layer] == PF_BC4 ? PF_G16 : PF_B8G8R8A8
49   Записывает в LayerOffsets[Layer] значение TotalSizeBytes
50   Обновляет TotalSizeBytes операцией += с CalculateImageBytes(InTileSize, InTileSize, 0, LayerFormats[Layer]) * InNumTilesX * InNumTilesY
```

<a id="sym-1146660"></a>

## __anon5d26f58c0111::FTileRenderResources::InitRHI

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 55 · function

```
void __anon5d26f58c0111::FTileRenderResources::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 55–72

```
57 Вызывает RenderTargets.Init(nullptr, NumLayers)
58 Вызывает StagingTextures.Init(nullptr, NumLayers)
60 Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
62   Объявляет — FPooledRenderTargetDesc RenderTargetDesc = FPooledRenderTargetDesc::Create2DDesc( FIntPoint(TileSize, TileSize), LayerFormats[Layer], FClearValueBinding::None, TexCreate_None, TexCreate_ShaderResource, false);
64   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, RenderTargetDesc, RenderTargets[Layer], TEXT("FTileRenderResources"))
66   Объявляет — FRHITextureCreateDesc StagingTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("FTileRenderResources"), TileSize, TileSize, LayerFormats[Layer]);
67   Вызывает StagingTextureDesc.SetFlags(ETextureCreateFlags::CPUReadback)
68   Записывает в StagingTextures[Layer] значение RHICmdList.CreateTexture(StagingTextureDesc)
71 Записывает в Fence значение RHICreateGPUFence(TEXT("Runtime Virtual Texture Build"))
```

<a id="sym-1146661"></a>

## __anon5d26f58c0111::FTileRenderResources::ReleaseRHI

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 74 · function

```
void __anon5d26f58c0111::FTileRenderResources::ReleaseRHI()
```

AST · строки 74–79

```
76 Вызывает RenderTargets.Empty()
77 Вызывает StagingTextures.Empty()
78 Вызывает Fence.SafeRelease()
```

<a id="sym-1146662"></a>

## __anon5d26f58c0111::FTileRenderResources::GetNumLayers

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 82 · function

```
int32 __anon5d26f58c0111::FTileRenderResources::GetNumLayers() const
```

AST · строки 82–82

```
82 Возвращает NumLayers
```

<a id="sym-1146663"></a>

## __anon5d26f58c0111::FTileRenderResources::GetTotalSizeBytes

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 83 · function

```
int64 __anon5d26f58c0111::FTileRenderResources::GetTotalSizeBytes() const
```

AST · строки 83–83

```
83 Возвращает TotalSizeBytes
```

<a id="sym-1146664"></a>

## __anon5d26f58c0111::FTileRenderResources::GetLayerFormat

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 85 · function

```
EPixelFormat __anon5d26f58c0111::FTileRenderResources::GetLayerFormat(int32 Index) const
```

Возвращает результат индексирования LayerFormats значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа LayerFormats.

AST · строки 85–85

```
85 Возвращает LayerFormats[Index]
```

<a id="sym-1146665"></a>

## __anon5d26f58c0111::FTileRenderResources::GetLayerOffset

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 86 · function

```
int64 __anon5d26f58c0111::FTileRenderResources::GetLayerOffset(int32 Index) const
```

Возвращает результат индексирования LayerOffsets значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа LayerOffsets.

AST · строки 86–86

```
86 Возвращает LayerOffsets[Index]
```

<a id="sym-1146666"></a>

## __anon5d26f58c0111::FTileRenderResources::GetRenderTarget

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 88 · function

```
TRefCountPtr<IPooledRenderTarget> __anon5d26f58c0111::FTileRenderResources::GetRenderTarget(int32 Index) const
```

Возвращает результат индексирования RenderTargets значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RenderTargets.

AST · строки 88–88

```
88 Возвращает RenderTargets[Index]
```

<a id="sym-1146667"></a>

## __anon5d26f58c0111::FTileRenderResources::GetStagingTexture

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 89 · function

```
FRHITexture * __anon5d26f58c0111::FTileRenderResources::GetStagingTexture(int32 Index) const
```

Возвращает результат индексирования StagingTextures значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StagingTextures.

AST · строки 89–89

```
89 Возвращает StagingTextures[Index]
```

<a id="sym-1146668"></a>

## __anon5d26f58c0111::FTileRenderResources::GetFence

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 90 · function

```
FRHIGPUFence * __anon5d26f58c0111::FTileRenderResources::GetFence() const
```

AST · строки 90–90

```
90 Возвращает Fence
```

<a id="sym-1146669"></a>

## __anon5d26f58c0111::TCopyTile

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 107 · function

```
void __anon5d26f58c0111::TCopyTile(T * SrcPixels,int32 TileSize,int32 SrcStride,T * DestPixels,int32 DestStride,int32 DestLayerStride,FIntPoint const & DestPos)
```

AST · строки 107–116

```
109 Цикл — for (int32 y = 0; y < TileSize; y++)
111   Вызывает memcpy( DestPixels + (SIZE_T)DestStride * ((SIZE_T)DestPos[1] + (SIZE_T)y) + DestPos[0], SrcPixels + SrcStride * y, TileSize * sizeof(T))
```

<a id="sym-1146670"></a>

## __anon5d26f58c0111::CopyTile

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 119 · function

```
void __anon5d26f58c0111::CopyTile(void * SrcPixels,int32 TileSize,int32 SrcStride,void * DestPixels,int32 DestStride,int32 DestLayerStride,FIntPoint const & DestPos,EPixelFormat Format)
```

AST · строки 119–130

```
121 Вызывает check(Format == PF_G16 || Format == PF_B8G8R8A8)
122 Если (Format == PF_G16)
124   Вызывает TCopyTile((uint16*)SrcPixels, TileSize, SrcStride, (uint16*)DestPixels, DestStride, DestLayerStride, DestPos)
126 Иначе
126   Если (Format == PF_B8G8R8A8)
128     Вызывает TCopyTile((FColor*)SrcPixels, TileSize, SrcStride, (FColor*)DestPixels, DestStride, DestLayerStride, DestPos)
```

<a id="sym-1146671"></a>

## RuntimeVirtualTexture::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 136 · function

```
bool RuntimeVirtualTexture::HasStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent)
```

AST · строки 136–159

```
138 Если (InComponent == nullptr)
140   Возвращает false
143 Если (InComponent->GetVirtualTexture() == nullptr || InComponent->GetStreamingTexture() == nullptr)
145   Возвращает false
148 Если (InComponent->NumStreamingMips() <= 0)
150   Возвращает false
153 Если (ShadingPath == EShadingPath::Mobile && !InComponent->GetStreamingTexture()->bSeparateTextureForMobile)
155   Возвращает false
158 Возвращает true
```

<a id="sym-1146672"></a>

## RuntimeVirtualTexture::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 161 · function

```
bool RuntimeVirtualTexture::BuildStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent)
```

AST · строки 161–336

```
163 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildStreamedMips)
165 Если (!HasStreamedMips(ShadingPath, InComponent))
167   Возвращает true
170 Если (!InComponent->IsRegistered())
172   Вызывает UE_LOGF(LogVirtualTexturing, Error, "Trying to build streaming mips for a component (from actor %ls) that is not registered. It will be ignored", *InComponent->GetOwner()->GetActorNameOrLabel())
173   Возвращает false
176 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = InComponent->GetVirtualTexture();
177 Объявляет — const int32 RuntimeVirtualTextureId = RuntimeVirtualTexture->GetUniqueID();
178 Объявляет — FSceneInterface* Scene = InComponent->GetScene();
179 Вызывает checkf(Scene != nullptr, TEXT("Trying to build streaming mips for a component (from actor %s) that doesn't have a valid scene"), *InComponent->GetOwner()->GetActorNameOrLabel())
181 Объявляет — const FTransform Transform = InComponent->GetComponentTransform();
182 Объявляет — const FBox Bounds = InComponent->Bounds.GetBox();
183 Объявляет — const FVector4f CustomMaterialData = InComponent->GetCustomMaterialData();
184 Объявляет — const FLinearColor FixedColor = InComponent->GetStreamingMipsFixedColor();
186 Объявляет — FVTProducerDescription VTDesc;
187 Вызывает RuntimeVirtualTexture->GetProducerDescription(VTDesc, URuntimeVirtualTexture::FInitSettings(), Transform)
189 Объявляет — const int32 TileSize = VTDesc.TileSize;
190 Объявляет — const int32 TileBorderSize = VTDesc.TileBorderSize;
191 Объявляет — const int32 TextureSizeX = VTDesc.WidthInBlocks * VTDesc.BlockWidthInTiles * TileSize;
192 Объявляет — const int32 TextureSizeY = VTDesc.HeightInBlocks * VTDesc.BlockHeightInTiles * TileSize;
193 Объявляет — const int32 MaxLevel = (int32)FMath::CeilLogTwo(FMath::Max(VTDesc.BlockWidthInTiles, VTDesc.BlockHeightInTiles));
194 Объявляет — const int32 RenderLevel = FMath::Max(MaxLevel - InComponent->NumStreamingMips() + 1, 0);
195 Объявляет — const int32 ImageSizeX = FMath::Max(TileSize, TextureSizeX >> RenderLevel);
196 Объявляет — const int32 ImageSizeY = FMath::Max(TileSize, TextureSizeY >> RenderLevel);
197 Объявляет — const int32 NumTilesX = ImageSizeX / TileSize;
198 Объявляет — const int32 NumTilesY = ImageSizeY / TileSize;
199 Объявляет — const int32 NumLayers = RuntimeVirtualTexture->GetLayerCount();
201 Объявляет — const ERuntimeVirtualTextureMaterialType MaterialType = RuntimeVirtualTexture->GetMaterialType();
202 Объявляет — TArray<EPixelFormat, TInlineAllocator<4>> LayerFormats;
203 Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
205   Вызывает LayerFormats.Add(RuntimeVirtualTexture->GetLayerFormat(Layer))
209 Объявляет — const float TaskWorkRender = static_cast<float>(NumTilesX * NumTilesY);
210 Объявляет — const float TextureBuildTaskMultiplier = 0.25f;
211 Объявляет — const float TaskWorkBuildBulkData = TaskWorkRender * TextureBuildTaskMultiplier;
212 Объявляет — FScopedSlowTask Task(TaskWorkRender + TaskWorkBuildBulkData, FText::AsCultureInvariant(InComponent->GetStreamingTexture()->GetName()));
213 Вызывает Task.MakeDialog(true)
216 Объявляет — FTileRenderResources RenderTileResources(TileSize, NumTilesX, NumTilesY, NumLayers, LayerFormats);
217 Вызывает BeginInitResource(&RenderTileResources)
219 Объявляет — int64 RenderTileResourcesBytes = RenderTileResources.GetTotalSizeBytes();
221 Вызывает UE_LOGF(LogVirtualTexturing, Display, "Allocating %uMiB for RenderTileResourcesBytes",(uint32)(RenderTileResourcesBytes/(1024*1024)))
224 Объявляет — TArray64<uint8> FinalPixels;
225 Вызывает FinalPixels.SetNumUninitialized(RenderTileResourcesBytes)
227 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
230 Цикл — for (int32 TileY = 0; TileY < NumTilesY && !Task.ShouldCancel(); TileY++)
232   Цикл — for (int32 TileX = 0; TileX < NumTilesX; TileX++)
235     Вызывает Task.EnterProgressFrame()
237     Объявляет — const FBox2D UVRange = FBox2D( FVector2D((float)TileX / (float)NumTilesX, (float)TileY / (float)NumTilesY), FVector2D((float)(TileX + 1) / (float)NumTilesX, (float)(TileY + 1) / (float)NumTilesY));
243     Объявляет — const FVector StreamingWorldPos = Transform.TransformPosition(FVector(UVRange.GetCenter(), 0.5f));
244     Вызывает IStreamingManager::Get().Tick(0.f)
245     Вызывает IStreamingManager::Get().AddViewLocation(StreamingWorldPos)
246     Вызывает IStreamingManager::Get().StreamAllResources(0)
248     Вызывает ENQUEUE_RENDER_COMMAND(BakeStreamingTextureTileCommand)([ Scene, RuntimeVirtualTextureId, &RenderTileResources, MaterialType, NumLayers, Transform, Bounds, UVRange, RenderLevel, MaxLevel, TileX, TileY, TileSize, ImageSizeX, ImageSizeY, &FinalPixels, CustomMaterialData, FixedColor] (FRHICommandListImmediate& RHICmdList) { const FIntRect TileRect(0, 0, TileSize, TileSize); { FRDGBuilder GraphBuilder(RHICmdList); FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene)); RuntimeVirtualTexture::FRenderPageBatchDesc Desc; Desc.SceneRenderer = RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer(); Desc.RuntimeVirtualTextureId = RuntimeVirtualTextureId; Desc.UVToWorld = Transform; Desc.WorldBounds = Bounds; Desc.MaterialType = MaterialType; Desc.MaxLevel = IntCastChecked<uint8>(MaxLevel); Desc.bClearTextures = true; Desc.bIsThumbnails = false; Desc.FixedColor = FixedColor; Desc.CustomMaterialData = CustomMaterialData; Desc.NumPageDescs = 1; for (int32 Layer = 0; Layer < NumLayers; Layer++) { Desc.Targets[Layer].PooledRenderTarget = RenderTileResources.GetRenderTarget(Layer); Desc.PageDescs[0].DestRect[Layer] = TileRect; } Desc.PageDescs[0].UVRange = UVRange; Desc.PageDescs[0].vLevel = IntCastChecked<uint8>(RenderLevel); RuntimeVirtualTexture::RenderPages(GraphBuilder, Desc); // Copy to staging for (int32 Layer = 0; Layer < NumLayers; Layer++) { FRDGTextureRef RenderTarget = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetRenderTarget(Layer), ERDGTextureFlags::None); FRDGTextureRef StagingTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTileResources.GetStagingTexture(Layer), TEXT("StagingTexture"))); AddCopyTexturePass(GraphBuilder, RenderTarget, StagingTexture, FRHICopyTextureInfo()); } GraphBuilder.Execute(); } RenderTileResources.GetFence()->Clear(); RHICmdList.WriteGPUFence(RenderTileResources.GetFence()); // Read back tile data and copy into final destination for (int32 Layer = 0; Layer < NumLayers; Layer++) { void* TilePixels = nullptr; int32 OutWidth, OutHeight; RHICmdList.MapStagingSurface(RenderTileResources.GetStagingTexture(Layer), RenderTileResources.GetFence(), TilePixels, OutWidth, OutHeight); check(TilePixels != nullptr); check(OutHeight == TileSize); const int64 LayerOffset = RenderTileResources.GetLayerOffset(Layer); const EPixelFormat LayerFormat = RenderTileResources.GetLayerFormat(Layer); const FIntPoint DestPos(TileX * TileSize, TileY * TileSize); CopyTile(TilePixels, TileSize, OutWidth, FinalPixels.GetData() + LayerOffset, ImageSizeX, ImageSizeX * ImageSizeY, DestPos, LayerFormat); RHICmdList.UnmapStagingSurface(RenderTileResources.GetStagingTexture(Layer)); } })
322 Вызывает BeginReleaseResource(&RenderTileResources)
323 Вызывает FlushRenderingCommands()
325 Если (Task.ShouldCancel())
327   Возвращает false
331 Вызывает Task.EnterProgressFrame(TaskWorkBuildBulkData)
333 Вызывает InComponent->InitializeStreamingTexture(ShadingPath, ImageSizeX, ImageSizeY, (uint8*)FinalPixels.GetData())
335 Возвращает true
```

<a id="sym-1146673"></a>

## RuntimeVirtualTexture::BuildStreamedMips::__anon5d26f58c0202

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 258 · function

```
RuntimeVirtualTexture::BuildStreamedMips::__anon5d26f58c0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 258–318

```
248 Захват лямбды — [ Scene, RuntimeVirtualTextureId, &RenderTileResources, MaterialType, NumLayers, Transform, Bounds, UVRange, RenderLevel, MaxLevel, TileX, TileY, TileSize, ImageSizeX, ImageSizeY, &FinalPixels, CustomMaterialData, FixedColor]
259 Объявляет — const FIntRect TileRect(0, 0, TileSize, TileSize);
262 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
263 Объявляет — FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene));
265 Объявляет — RuntimeVirtualTexture::FRenderPageBatchDesc Desc;
266 Записывает в Desc.SceneRenderer значение RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer()
267 Записывает в Desc.RuntimeVirtualTextureId значение RuntimeVirtualTextureId
268 Записывает в Desc.UVToWorld значение Transform
269 Записывает в Desc.WorldBounds значение Bounds
270 Записывает в Desc.MaterialType значение MaterialType
271 Записывает в Desc.MaxLevel значение IntCastChecked<uint8>(MaxLevel)
272 Записывает в Desc.bClearTextures значение true
273 Записывает в Desc.bIsThumbnails значение false
274 Записывает в Desc.FixedColor значение FixedColor
275 Записывает в Desc.CustomMaterialData значение CustomMaterialData
276 Записывает в Desc.NumPageDescs значение 1
277 Цикл — for (int32 Layer = 0; Layer < NumLayers; Layer++)
279   Записывает в Desc.Targets[Layer].PooledRenderTarget значение RenderTileResources.GetRenderTarget(Layer)
280   Записывает в Desc.PageDescs[0].DestRect[Layer] значение TileRect
282 Записывает в Desc.PageDescs[0].UVRange значение UVRange
283 Записывает в Desc.PageDescs[0].vLevel значение IntCastChecked<uint8>(RenderLevel)
285 Вызывает RuntimeVirtualTexture::RenderPages(GraphBuilder, Desc)
288 Цикл — for (int32 Layer = 0; Layer < NumLayers; Layer++)
290   Объявляет — FRDGTextureRef RenderTarget = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetRenderTarget(Layer), ERDGTextureFlags::None);
291   Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTileResources.GetStagingTexture(Layer), TEXT("StagingTexture")));
292   Вызывает AddCopyTexturePass(GraphBuilder, RenderTarget, StagingTexture, FRHICopyTextureInfo())
295 Вызывает GraphBuilder.Execute()
298 Вызывает RenderTileResources.GetFence()->Clear()
299 Вызывает RHICmdList.WriteGPUFence(RenderTileResources.GetFence())
302 Цикл — for (int32 Layer = 0; Layer < NumLayers; Layer++)
304   Объявляет — void* TilePixels = nullptr;
305   Объявляет — int32 OutWidth, OutHeight;
306   Вызывает RHICmdList.MapStagingSurface(RenderTileResources.GetStagingTexture(Layer), RenderTileResources.GetFence(), TilePixels, OutWidth, OutHeight)
307   Вызывает check(TilePixels != nullptr)
308   Вызывает check(OutHeight == TileSize)
310   Объявляет — const int64 LayerOffset = RenderTileResources.GetLayerOffset(Layer);
311   Объявляет — const EPixelFormat LayerFormat = RenderTileResources.GetLayerFormat(Layer);
312   Объявляет — const FIntPoint DestPos(TileX * TileSize, TileY * TileSize);
314   Вызывает CopyTile(TilePixels, TileSize, OutWidth, FinalPixels.GetData() + LayerOffset, ImageSizeX, ImageSizeX * ImageSizeY, DestPos, LayerFormat)
316   Вызывает RHICmdList.UnmapStagingSurface(RenderTileResources.GetStagingTexture(Layer))
```

<a id="sym-1146674"></a>

## RuntimeVirtualTexture::BuildAllStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.cpp, строка 338 · function

```
FBuildAllStreamedMipsResult RuntimeVirtualTexture::BuildAllStreamedMips(const FBuildAllStreamedMipsParams & InParams)
```

AST · строки 338–489

```
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAllStreamedMips)
342 Объявляет — FBuildAllStreamedMipsResult Result;
345 Объявляет — const ERHIFeatureLevel::Type CurFeatureLevel = InParams.World->GetFeatureLevel();
346 Объявляет — const ERHIFeatureLevel::Type AltFeatureLevel = (CurFeatureLevel == ERHIFeatureLevel::ES3_1 ? GMaxRHIFeatureLevel : ERHIFeatureLevel::ES3_1);
347 Объявляет — const EShadingPath CurShadingPath = FSceneInterface::GetShadingPath(CurFeatureLevel);
348 Объявляет — const EShadingPath AltShadingPath = FSceneInterface::GetShadingPath(AltFeatureLevel);
350 Объявляет — TArray<URuntimeVirtualTextureComponent*> Components[2];
351 Перебор — for (URuntimeVirtualTextureComponent* Component : InParams.Components)
353   Вызывает check(Component->GetWorld() == InParams.World)
354   Если (Component->IsRegistered())
356     Если (HasStreamedMips(CurShadingPath, Component))
358       Вызывает Components[0].Add(Component)
361     Если (HasStreamedMips(AltShadingPath, Component))
363       Вызывает Components[1].Add(Component)
366   Иначе
368     Вызывает UE_LOGF(LogVirtualTexturing, Error, "Trying to build streaming mips for a component (from actor %ls) that is not registered. It will be ignored", *Component->GetOwner()->GetActorNameOrLabel())
372 Объявляет — const int32 NumStreamedMips = Components[0].Num() + Components[1].Num();
373 Объявляет — const int32 NumSteps = /* Initial flush = */1 + NumStreamedMips /* Switch to alternate feature level and back = */ + (Components[1].IsEmpty() ? 0 : 2);
379 Объявляет — FScopedSlowTask Task(static_cast<float>(NumSteps), LOCTEXT("BuildingStreamingMips", "Building Streamed Mips"));
380 Вызывает Task.MakeDialog(true)
384 Вызывает Task.EnterProgressFrame()
387 Вызывает InParams.World->FlushLevelStreaming()
388 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
392 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
397 Если (Components[0].Num() != 0)
399   Перебор — for (URuntimeVirtualTextureComponent* Component : Components[0])
401     Если (Task.ShouldCancel())
403       Записывает в Result.bSuccess значение false
404       Выходит из ближайшего цикла или switch — break;
407     Вызывает Task.EnterProgressFrame()
408     Объявляет — bool bSuccess = BuildStreamedMips(CurShadingPath, Component);
409     Если (bSuccess)
411       Если (UVirtualTextureBuilder* VTBuilder = Component->GetStreamingTexture(); VTBuilder->GetPackage()->IsDirty())
413         Вызывает Result.ModifiedPackages.Add(VTBuilder->GetPackage())
417     Обновляет Result.bSuccess операцией &= с bSuccess
422 Если ((Components[1].Num() != 0) && !Task.ShouldCancel())
426   Вызывает Task.EnterProgressFrame()
430   Объявляет — bool bUpdateProgressDialog = false;
431   Объявляет — bool bCacheAllRemainingShaders = true;
432   Вызывает UMaterialInterface::SetGlobalRequiredFeatureLevel(AltFeatureLevel, true)
433   Вызывает UMaterial::AllMaterialsCacheResourceShadersForRendering(bUpdateProgressDialog, bCacheAllRemainingShaders)
434   Вызывает UMaterialInstance::AllMaterialsCacheResourceShadersForRendering(bUpdateProgressDialog, bCacheAllRemainingShaders)
435   Вызывает CompileGlobalShaderMap(AltFeatureLevel)
438   Вызывает InParams.World->ShaderPlatformChanged(GShaderPlatformForFeatureLevel[AltFeatureLevel])
442   Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(InParams.World)
443   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
444   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
445   Объявляет — FGlobalComponentRecreateRenderStateContext Context;
450   Вызывает FlushRenderingCommands()
453   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
454   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
457   Перебор — for (URuntimeVirtualTextureComponent* Component : Components[1])
459     Если (Task.ShouldCancel())
461       Записывает в Result.bSuccess значение false
462       Выходит из ближайшего цикла или switch — break;
465     Вызывает Task.EnterProgressFrame()
466     Объявляет — bool bSuccess = BuildStreamedMips(AltShadingPath, Component);
467     Если (bSuccess)
469       Если (UVirtualTextureBuilder* VTBuilder = Component->GetStreamingTexture(); VTBuilder->GetPackage()->IsDirty())
471         Вызывает Result.ModifiedPackages.Add(VTBuilder->GetPackage())
475     Обновляет Result.bSuccess операцией &= с bSuccess
479   Если (InParams.bRestoreFeatureLevelAfterBuilding)
481     Вызывает Task.EnterProgressFrame()
482     Вызывает UMaterialInterface::SetGlobalRequiredFeatureLevel(CurFeatureLevel, /*bShouldCompile = */ false)
483     Вызывает InParams.World->ShaderPlatformChanged(GShaderPlatformForFeatureLevel[CurFeatureLevel])
488 Возвращает MoveTemp(Result)
```

<a id="sym-1146675"></a>

## RuntimeVirtualTexture::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.h, строка 16 · prototype

```
bool RuntimeVirtualTexture::HasStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146671)

Комментарий исходника

```
Returns true if the component describes a runtime virtual texture that has streaming mips.
```

<a id="sym-1146676"></a>

## RuntimeVirtualTexture::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.h, строка 19 · prototype

```
bool RuntimeVirtualTexture::BuildStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146672)

Комментарий исходника

```
Build the streaming mips texture.
```

<a id="sym-1146677"></a>

## RuntimeVirtualTexture::BuildAllStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureBuildStreamingMips.h, строка 21 · prototype

```
FBuildAllStreamedMipsResult RuntimeVirtualTexture::BuildAllStreamedMips(const FBuildAllStreamedMipsParams & InParams)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146674)

<a id="sym-1146678"></a>

## FRuntimeVirtualTextureDetailsCustomization::FRuntimeVirtualTextureDetailsCustomization

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 31 · function

```
FRuntimeVirtualTextureDetailsCustomization::FRuntimeVirtualTextureDetailsCustomization()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1146679"></a>

## FRuntimeVirtualTextureDetailsCustomization::MakeInstance

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FRuntimeVirtualTextureDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRuntimeVirtualTextureDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable(new FRuntimeVirtualTextureDetailsCustomization)
```

<a id="sym-1146680"></a>

## __anon19a222780111::AddTextToProperty

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 43 · function

```
void __anon19a222780111::AddTextToProperty(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder,FName const & PropertyName,TSharedPtr<STextBlock> & TextBlock)
```

AST · строки 43–88

```
45 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName);
46 Вызывает DetailBuilder.HideProperty(PropertyHandle)
48 Объявляет — TSharedPtr<SResetToDefaultMenu> ResetToDefaultMenu;
50 Операция — CategoryBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(FMargin(0.0f, 2.0f, 2.0f, 0.0f)) [ SAssignNew(TextBlock, STextBlock) ] ] + SHorizontalBox::Slot() [ PropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ // Would be better to use SResetToDefaultPropertyEditor here but that is private in the PropertyEditor lib SAssignNew(ResetToDefaultMenu, SResetToDefaultMenu) ] ]
87 Вызывает ResetToDefaultMenu->AddProperty(PropertyHandle.ToSharedRef())
```

<a id="sym-1146681"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 91 · function

```
void FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 91–233

```
94 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
95 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
96 Если (ObjectsBeingCustomized.Num() > 1)
98   Завершает вызов без значения
100 Записывает в VirtualTexture значение Cast<URuntimeVirtualTexture>(ObjectsBeingCustomized[0].Get())
101 Если (VirtualTexture == nullptr)
103   Завершает вызов без значения
106 Вызывает RefreshMaterialTypes()
108 Объявляет — TSharedRef<IPropertyHandle> MaterialTypePropertyHandle = DetailBuilder.GetProperty(TEXT("MaterialType"));
109 Операция — DetailBuilder.EditDefaultProperty(MaterialTypePropertyHandle)->CustomWidget() .NameContent() [ MaterialTypePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<ERuntimeVirtualTextureMaterialType>()) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .EnumValueSubset(SupportedMaterialTypes) .CurrentValue_Lambda([this]() { if (URuntimeVirtualTexture* Texture = VirtualTexture.Get()) { return (int32)Texture->GetMaterialType(); } return 0; }) .OnEnumSelectionChanged_Lambda([this](uint32 NewValue, ESelectInfo::Type) { if (URuntimeVirtualTexture* Texture = VirtualTexture.Get()) { Texture->MaterialType = (ERuntimeVirtualTextureMaterialType)NewValue; RefreshDetailsView(); } }) ]
138 Объявляет — FString MaxTileCountString = FString::Printf(TEXT("%d"), URuntimeVirtualTexture::GetMaxTileCountLog2(VirtualTexture->GetAdaptivePageTable()));
139 Вызывает DetailBuilder.GetProperty(FName(TEXT("TileCount")))->SetInstanceMetaData("UIMax", MaxTileCountString)
142 Объявляет — IDetailCategoryBuilder& SizeCategory = DetailBuilder.EditCategory("Size", FText::GetEmpty());
143 Вызывает AddTextToProperty(DetailBuilder, SizeCategory, "TileCount", TileCountText)
144 Вызывает AddTextToProperty(DetailBuilder, SizeCategory, "TileSize", TileSizeText)
145 Вызывает AddTextToProperty(DetailBuilder, SizeCategory, "TileBorderSize", TileBorderSizeText)
149 Объявляет — IDetailCategoryBuilder& DetailsCategory = DetailBuilder.EditCategory("Details", FText::GetEmpty(), ECategoryPriority::Important);
150 Объявляет — static const FText CustomRowSizeText = LOCTEXT("Details_RowFilter_Size", "Virtual Size");
151 Операция — DetailsCategory.AddCustomRow(CustomRowSizeText) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Details_Size", "Virtual Texture Size")) .ToolTipText(LOCTEXT("Details_Size_Tooltip", "Virtual resolution derived from Size properties.")) ] .ValueContent() [ SAssignNew(SizeText, STextBlock) ]
163 Объявляет — static const FText CustomRowPageTableSizeText = LOCTEXT("Details_RowFilter_PageTableSize", "Page Table Size");
164 Операция — DetailsCategory.AddCustomRow(CustomRowPageTableSizeText) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Details_PageTableSize", "Page Table Size")) .ToolTipText(LOCTEXT("Details_PageTableSize_Tooltip", "Final page table size. This can vary according to the adaptive page table setting.")) ] .ValueContent() [ SAssignNew(PageTableSizeText, STextBlock) ]
180 Объявляет — IDetailCategoryBuilder& PerformanceCategory = DetailBuilder.EditCategory("Performance", FText::GetEmpty());
181 Объявляет — static const FText CurrentPriorityText = LOCTEXT("CurrentPriority", "Current Priority");
183 Объявляет — TSharedRef<IPropertyHandle> CustomPriorityHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(URuntimeVirtualTexture, CustomPriority));
184 Вызывает CustomPriorityHandle->MarkHiddenByCustomization()
185 Операция — PerformanceCategory.AddCustomRow(/*FilterString = */CurrentPriorityText, /*bForAdvanced = */true) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(CurrentPriorityText) .IsEnabled(false) .ToolTipText(LOCTEXT("CurrentPriority_Tooltip", "Defines the relative priority that this Runtime Virtual Texture has relative to other virtual texture producers.\n" "This allows to get the pages from this virtual texture to update faster than others in case of high contention.\n" "By default, it is derived from the material type but can be overridden with the Custom Priority property.")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { if (URuntimeVirtualTexture* Texture = VirtualTexture.Get()) { return UEnum::GetDisplayValueAsText(Texture->GetPriority()); } return FText(); }) .ToolTipText_Lambda([this]() { if (URuntimeVirtualTexture* Texture = VirtualTexture.Get()) { return Texture->GetUseCustomPriority() ? LOCTEXT("CurrentPriorityCustom_Tooltip", "Custom Priority") : LOCTEXT("CurrentPriorityDefault_Tooltip", "Default Priority (inferred from the virtual texture content property)"); } return FText(); }) ]
219 Вызывает PerformanceCategory.AddProperty(CustomPriorityHandle, EPropertyLocation::Advanced)
223 Записывает в CachedDetailBuilder значение &DetailBuilder
226 Вызывает DetailBuilder.GetProperty(FName(TEXT("TileCount")))->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails))
227 Вызывает DetailBuilder.GetProperty(FName(TEXT("TileSize")))->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails))
228 Вызывает DetailBuilder.GetProperty(FName(TEXT("TileBorderSize")))->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails))
229 Вызывает DetailBuilder.GetProperty(FName(TEXT("bAdaptive")))->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRuntimeVirtualTextureDetailsCustomization::RefreshDetailsView))
232 Вызывает RefreshTextDetails()
```

<a id="sym-1146682"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780202

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 120 · function

```
FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780202()
```

Лямбда AST · строки 120–126

```
119 Захват лямбды — [this]
121 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
123   Возвращает (int32)Texture->GetMaterialType()
125 Возвращает 0
```

<a id="sym-1146683"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780302

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 128 · function

```
FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780302(uint32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 128–134

```
127 Захват лямбды — [this]
129 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
131   Записывает в Texture->MaterialType значение (ERuntimeVirtualTextureMaterialType)NewValue
132   Вызывает RefreshDetailsView()
```

<a id="sym-1146684"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780402

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 201 · function

```
FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780402()
```

Лямбда AST · строки 201–207

```
200 Захват лямбды — [this]
202 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
204   Возвращает UEnum::GetDisplayValueAsText(Texture->GetPriority())
206 Возвращает FText()
```

<a id="sym-1146685"></a>

## FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780502

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 209 · function

```
FRuntimeVirtualTextureDetailsCustomization::CustomizeDetails::__anon19a222780502()
```

Лямбда AST · строки 209–217

```
208 Захват лямбды — [this]
210 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
212   Возвращает Texture->GetUseCustomPriority() ? LOCTEXT("CurrentPriorityCustom_Tooltip", "Custom Priority") : LOCTEXT("CurrentPriorityDefault_Tooltip", "Default Priority (inferred from the virtual texture content property)")
216 Возвращает FText()
```

<a id="sym-1146686"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshMaterialTypes

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 235 · function

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshMaterialTypes()
```

AST · строки 235–255

```
238 Вызывает SupportedMaterialTypes.Reset()
239 Вызывает SupportedMaterialTypes.Reserve((int32)ERuntimeVirtualTextureMaterialType::Count)
242 Объявляет — ERuntimeVirtualTextureMaterialType CurrentType = ERuntimeVirtualTextureMaterialType::Count;
243 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
245   Записывает в CurrentType значение Texture->GetMaterialType()
248 Перебор — for (ERuntimeVirtualTextureMaterialType Type : TEnumRange<ERuntimeVirtualTextureMaterialType>())
250   Если (RuntimeVirtualTexture::IsMaterialTypeSupported(Type) || Type == CurrentType)
252     Вызывает SupportedMaterialTypes.Add((int32)Type)
```

<a id="sym-1146687"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 257 · function

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshTextDetails()
```

AST · строки 257–291

```
259 Если (URuntimeVirtualTexture* Texture = VirtualTexture.Get())
261   Объявляет — FNumberFormattingOptions SizeOptions;
262   Записывает в SizeOptions.UseGrouping значение false
263   Записывает в SizeOptions.MaximumFractionalDigits значение 0
265   Вызывает TileCountText->SetText(FText::Format(LOCTEXT("Details_Number", "{0}"), FText::AsNumber(Texture->GetTileCount(), &SizeOptions)))
266   Вызывает TileSizeText->SetText(FText::Format(LOCTEXT("Details_Number", "{0}"), FText::AsNumber(Texture->GetTileSize(), &SizeOptions)))
267   Вызывает TileBorderSizeText->SetText(FText::Format(LOCTEXT("Details_Number", "{0}"), FText::AsNumber(Texture->GetTileBorderSize(), &SizeOptions)))
269   Объявляет — FString SizeUnits = TEXT("Texels");
270   Объявляет — int32 Size = Texture->GetSize();
271   Объявляет — int32 SizeLog2 = FMath::CeilLogTwo(Size);
272   Если (SizeLog2 >= 30)
274     Записывает в Size значение Size >> 30
275     Записывает в SizeUnits значение TEXT("GiTexels")
277   Иначе
277     Если (SizeLog2 >= 20)
279       Записывает в Size значение Size >> 20
280       Записывает в SizeUnits значение TEXT("MiTexels")
282     Иначе
282       Если (SizeLog2 >= 10)
284         Записывает в Size значение Size >> 10
285         Записывает в SizeUnits значение TEXT("KiTexels")
287   Вызывает SizeText->SetText(FText::Format(LOCTEXT("Details_Number_Units", "{0} {1}"), FText::AsNumber(Size, &SizeOptions), FText::FromString(SizeUnits)))
289   Вызывает PageTableSizeText->SetText(FText::Format(LOCTEXT("Details_Number", "{0}"), FText::AsNumber(Texture->GetPageTableSize(), &SizeOptions)))
```

<a id="sym-1146688"></a>

## FRuntimeVirtualTextureDetailsCustomization::RefreshDetailsView

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 293 · function

```
void FRuntimeVirtualTextureDetailsCustomization::RefreshDetailsView()
```

AST · строки 293–299

```
295 Если (CachedDetailBuilder != nullptr)
297   Вызывает CachedDetailBuilder->ForceRefreshDetails()
```

<a id="sym-1146689"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::FRuntimeVirtualTextureComponentDetailsCustomization

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 302 · function

```
FRuntimeVirtualTextureComponentDetailsCustomization::FRuntimeVirtualTextureComponentDetailsCustomization()
```

AST · строки 302–304

```
303 Пустое тело функции.
```

<a id="sym-1146690"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::MakeInstance

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 306 · function

```
TSharedRef<IDetailCustomization> FRuntimeVirtualTextureComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRuntimeVirtualTextureComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает MakeShareable(new FRuntimeVirtualTextureComponentDetailsCustomization)
```

<a id="sym-1146691"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 311 · function

```
void FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 311–423

```
314 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
315 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
316 Если (ObjectsBeingCustomized.Num() > 1)
318   Завершает вызов без значения
320 Записывает в RuntimeVirtualTextureComponent значение Cast<URuntimeVirtualTextureComponent>(ObjectsBeingCustomized[0].Get())
321 Если (RuntimeVirtualTextureComponent == nullptr)
323   Завершает вызов без значения
327 Объявляет — TSharedRef<IPropertyHandle> SetBoundsPropertyHandle = DetailBuilder.GetProperty(TEXT("bSetBoundsButton"));
328 Операция — DetailBuilder.EditDefaultProperty(SetBoundsPropertyHandle)->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_SetBounds", "Set Bounds")) .ToolTipText(LOCTEXT("Button_SetBounds_Tooltip", "Set the rotation to match the Bounds Align Actor and expand bounds to include all primitives that write to this virtual texture.")) ] .ValueContent() .MinDesiredWidth(125.f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2.f) .Text(LOCTEXT("Button_SetBounds", "Set Bounds")) .OnClicked(this, &FRuntimeVirtualTextureComponentDetailsCustomization::SetBounds) .IsEnabled(this, &FRuntimeVirtualTextureComponentDetailsCustomization::IsSetBoundsEnabled) ]
348 Объявляет — static const FText BuildButtonSuffixText = LOCTEXT("Button_Build_Suffix_Tooltip", "Use the Build / Build Streaming Runtime Virtual Textures menu to build all versions of all Runtime Virtual Texture Volumes, after ensuring all actors rendering to RVT are loaded.");
351 Объявляет — TSharedRef<IPropertyHandle> BuildStreamingMipsPropertyHandle = DetailBuilder.GetProperty(TEXT("bBuildStreamingMipsButton"));
352 Операция — DetailBuilder.EditDefaultProperty(BuildStreamingMipsPropertyHandle)->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_BuildStreamingTexture", "Build Streaming Texture")) .ToolTipText(FText::Format(LOCTEXT("Button_Build_Prefix_Tooltip", "Build runtime virtual texture low mips streaming data.\n{0}"), BuildButtonSuffixText)) ] .ValueContent() .MinDesiredWidth(150.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(4.0f) .MinWidth(100.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(2.f) .Text_Lambda([this]() { return IsStreamingTextureSet() ? LOCTEXT("Button_Build", "Build") : LOCTEXT("Button_CreateAndBuild", "Create & Build"); }) .ToolTipText(FText::Format(LOCTEXT("Button_Build_Tooltip", "Build the low mips as streaming virtual texture data for the current shading path, using the currently loaded actors. \n" "If \"Separate Texture For Mobile\" is enabled in the Streaming Texture, only the mobile version of the texture will be updated when using this button " "while the mobile preview mode is active (and only the desktop version otherwise).\n{0}"), BuildButtonSuffixText)) .OnClicked(this, &FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips, /*bBuildAll = */false) .IsEnabled(this, &FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled) ] + SHorizontalBox::Slot() .FillWidth(4.0f) .MinWidth(100.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(2.f) .Text(LOCTEXT("Button_BuildAll", "Build All")) .ToolTipText(FText::Format(LOCTEXT("Button_BuildAll_Tooltip", "Build the low mips as streaming virtual texture data for all shading paths, if necessary, using the currently loaded actors. \n{0}"), BuildButtonSuffixText)) .OnClicked(this, &FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips, /*bBuildAll = */true) .IsEnabled(this, &FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled) .Visibility(this, &FRuntimeVirtualTextureComponentDetailsCustomization::GetBuildAllStreamedMipsVisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .Visibility_Lambda([this]() { FText Dummy; return IsStreamingTextureValid(Dummy) ? EVisibility::Hidden : EVisibility::Visible; }) .ToolTipText_Lambda([this]() { FText Reason; if (!IsStreamingTextureValid(Reason)) { const FText BuildAllShadingPathsText = LOCTEXT("BuildAllShadingPaths", " or Build All to rebuild it for all shading paths"); return FText::Format(LOCTEXT("Warning_Build_Tooltip", "The settings have changed since the Streaming Texture was last rebuilt.\n{0}\n" "Use the Build button to rebuild the streaming virtual texture for the current shading path{1}.\n" "Build Streaming Runtime Virtual Textures in the Build menu can also be used to rebuild all loaded streaming runtime virtual textures for all shading paths, after ensuring all actors rendering to RVT are loaded.\n" "Meanwhile, streaming mips will be disabled."), Reason, (GetBuildAllStreamedMipsVisible() == EVisibility::Visible) ? BuildAllShadingPathsText : FText()); } return FText(); }) ] ]
```

<a id="sym-1146692"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780602

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 373 · function

```
FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780602()
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [this]
374 Возвращает IsStreamingTextureSet() ? LOCTEXT("Button_Build", "Build") : LOCTEXT("Button_CreateAndBuild", "Create & Build")
```

<a id="sym-1146693"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780702

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 403 · function

```
FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780702()
```

Лямбда AST · строки 403–406

```
402 Захват лямбды — [this]
404 Объявляет — FText Dummy;
405 Возвращает IsStreamingTextureValid(Dummy) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1146694"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780802

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 408 · function

```
FRuntimeVirtualTextureComponentDetailsCustomization::CustomizeDetails::__anon19a222780802()
```

Лямбда AST · строки 408–420

```
407 Захват лямбды — [this]
409 Объявляет — FText Reason;
410 Если (!IsStreamingTextureValid(Reason))
412   Объявляет — const FText BuildAllShadingPathsText = LOCTEXT("BuildAllShadingPaths", " or Build All to rebuild it for all shading paths");
413   Возвращает FText::Format(LOCTEXT("Warning_Build_Tooltip", "The settings have changed since the Streaming Texture was last rebuilt.\n{0}\n" "Use the Build button to rebuild the streaming virtual texture for the current shading path{1}.\n" "Build Streaming Runtime Virtual Textures in the Build menu can also be used to rebuild all loaded streaming runtime virtual textures for all shading paths, after ensuring all actors rendering to RVT are loaded.\n" "Meanwhile, streaming mips will be disabled."), Reason, (GetBuildAllStreamedMipsVisible() == EVisibility::Visible) ? BuildAllShadingPathsText : FText())
419 Возвращает FText()
```

<a id="sym-1146695"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsSetBoundsEnabled

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 425 · function

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsSetBoundsEnabled() const
```

AST · строки 425–432

```
427 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
429   Возвращает Component->GetVirtualTexture() != nullptr
431 Возвращает false
```

<a id="sym-1146696"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::SetBounds

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 434 · function

```
FReply FRuntimeVirtualTextureComponentDetailsCustomization::SetBounds()
```

AST · строки 434–448

```
436 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
438   Если (Component->GetVirtualTexture() != nullptr)
440     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_SetBounds", "Set RuntimeVirtualTextureComponent Bounds"));
441     Вызывает RuntimeVirtualTexture::SetBounds(Component)
443     Вызывает GEditor->NoteSelectionChange(false)
444     Возвращает FReply::Handled()
447 Возвращает FReply::Unhandled()
```

<a id="sym-1146697"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 450 · function

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsBuildStreamedMipsEnabled() const
```

AST · строки 450–457

```
452 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
454   Возвращает Component->GetVirtualTexture() != nullptr && Component->NumStreamingMips() > 0
456 Возвращает false
```

<a id="sym-1146698"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::GetBuildAllStreamedMipsVisible

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 459 · function

```
EVisibility FRuntimeVirtualTextureComponentDetailsCustomization::GetBuildAllStreamedMipsVisible() const
```

AST · строки 459–471

```
461 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
463   Объявляет — UVirtualTextureBuilder* StreamedMipsTexture = Component->GetStreamingTexture();
465   Если (IsBuildStreamedMipsEnabled() && (StreamedMipsTexture != nullptr) && StreamedMipsTexture->bSeparateTextureForMobile)
467     Возвращает EVisibility::Visible
470 Возвращает EVisibility::Collapsed
```

<a id="sym-1146699"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureSet

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 473 · function

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureSet() const
```

AST · строки 473–477

```
475 Объявляет — URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get();
476 Возвращает Component && (Component->GetStreamingTexture() != nullptr)
```

<a id="sym-1146700"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 479 · function

```
bool FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid(FText & OutReason) const
```

AST · строки 479–508

```
481 Операция — using EStreamingTextureStatusFlags = URuntimeVirtualTextureComponent::EStreamingTextureStatusFlags;
483 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
485   Если (RuntimeVirtualTextureComponent->IsStreamingTextureInvalid())
487     Объявляет — FTextBuilder TextBuilder;
488     Объявляет — auto AppendError = [&TextBuilder](EStreamingTextureStatusFlags InStatus, const FText& InStreamingTextureName) { if (EnumHasAllFlags(InStatus, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture) && EnumHasAnyFlags(InStatus, EStreamingTextureStatusFlags::InvalidStreamingTexture)) { TextBuilder.AppendLineFormat(LOCTEXT("UnbuiltStreamingTexture_Reason", "The {0} is setup but not built yet."), InStreamingTextureName); } if (EnumHasAllFlags(InStatus, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture) && EnumHasAnyFlags(InStatus, EStreamingTextureStatusFlags::NonMatchingStreamingTextureSettings)) { TextBuilder.AppendLineFormat(LOCTEXT("NotUpToDateStreamingTexture_Reason", "The {0} is not up to date."), InStreamingTextureName); } };
501     Вызывает AppendError(RuntimeVirtualTextureComponent->GetStreamingTextureStatus(EShadingPath::Deferred), LOCTEXT("StreamingTexture", "streaming texture"))
502     Вызывает AppendError(RuntimeVirtualTextureComponent->GetStreamingTextureStatus(EShadingPath::Mobile), LOCTEXT("MobileStreamingTexture", "mobile streaming texture"))
503     Записывает в OutReason значение TextBuilder.ToText()
504     Возвращает false
507 Возвращает true
```

<a id="sym-1146701"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid::__anon19a222780902

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 489 · function

```
FRuntimeVirtualTextureComponentDetailsCustomization::IsStreamingTextureValid::__anon19a222780902(EStreamingTextureStatusFlags InStatus, const FText& InStreamingTextureName)
```

Лямбда AST · строки 489–500

```
488 Захват лямбды — [&TextBuilder]
490 Если (EnumHasAllFlags(InStatus, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture) && EnumHasAnyFlags(InStatus, EStreamingTextureStatusFlags::InvalidStreamingTexture))
493   Вызывает TextBuilder.AppendLineFormat(LOCTEXT("UnbuiltStreamingTexture_Reason", "The {0} is setup but not built yet."), InStreamingTextureName)
495 Если (EnumHasAllFlags(InStatus, EStreamingTextureStatusFlags::HasVirtualTexture | EStreamingTextureStatusFlags::HasStreamingTexture) && EnumHasAnyFlags(InStatus, EStreamingTextureStatusFlags::NonMatchingStreamingTextureSettings))
498   Вызывает TextBuilder.AppendLineFormat(LOCTEXT("NotUpToDateStreamingTexture_Reason", "The {0} is not up to date."), InStreamingTextureName)
```

<a id="sym-1146702"></a>

## FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureDetailsCustomization.cpp, строка 510 · function

```
FReply FRuntimeVirtualTextureComponentDetailsCustomization::BuildStreamedMips(bool bBuildAll)
```

AST · строки 510–561

```
512 Если (URuntimeVirtualTextureComponent* Component = RuntimeVirtualTextureComponent.Get())
514   Объявляет — UWorld* World = Component->GetWorld();
515   Вызывает check(World != nullptr)
518   Объявляет — UVirtualTextureBuilder* CreatedTexture = nullptr;
519   Если (Component->GetVirtualTexture() != nullptr && Component->GetStreamingTexture() == nullptr)
521     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
523     Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(Component->GetVirtualTexture()->GetPathName());
524     Объявляет — const FString DefaultName = FPackageName::GetShortName(Component->GetVirtualTexture()->GetName() + TEXT("_SVT"));
526     Объявляет — UFactory* Factory = NewObject<UVirtualTextureBuilderFactory>();
527     Объявляет — UObject* Object = AssetToolsModule.Get().CreateAssetWithDialog(DefaultName, DefaultPath, UVirtualTextureBuilder::StaticClass(), Factory);
528     Записывает в CreatedTexture значение Cast<UVirtualTextureBuilder>(Object)
532   Объявляет — bool bOK = false;
533   Если (Component->GetStreamingTexture() != nullptr || CreatedTexture != nullptr)
535     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_BuildDebugStreamingTexture", "Build Streaming Texture"));
537     Если (CreatedTexture != nullptr)
539       Вызывает Component->Modify()
540       Вызывает Component->SetStreamingTexture(CreatedTexture)
543     Вызывает Component->GetStreamingTexture()->Modify()
545     Если (bBuildAll)
547       Объявляет — FBuildAllStreamedMipsResult Result = RuntimeVirtualTexture::BuildAllStreamedMips({ .World = World, .Components = { Component }, .bRestoreFeatureLevelAfterBuilding = true });
548       Записывает в bOK значение Result.bSuccess
550     Иначе
552       Объявляет — const ERHIFeatureLevel::Type CurFeatureLevel = World->GetFeatureLevel();
553       Объявляет — const EShadingPath CurShadingPath = FSceneInterface::GetShadingPath(CurFeatureLevel);
554       Записывает в bOK значение RuntimeVirtualTexture::BuildStreamedMips(CurShadingPath, Component)
558   Возвращает bOK ? FReply::Handled() : FReply::Unhandled()
560 Возвращает FReply::Unhandled()
```

<a id="sym-1146703"></a>

## URuntimeVirtualTextureFactory::URuntimeVirtualTextureFactory

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureFactory.cpp, строка 15 · function

```
URuntimeVirtualTextureFactory::URuntimeVirtualTextureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в SupportedClass значение URuntimeVirtualTexture::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditAfterNew значение true
22 Записывает в bEditorImport значение false
```

<a id="sym-1146704"></a>

## URuntimeVirtualTextureFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureFactory.cpp, строка 25 · function

```
UObject * URuntimeVirtualTextureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–30

```
27 Объявляет — URuntimeVirtualTexture* VirtualTexture = NewObject<URuntimeVirtualTexture>(InParent, Class, Name, Flags);
28 Вызывает check(VirtualTexture)
29 Возвращает VirtualTexture
```

<a id="sym-1146705"></a>

## RuntimeVirtualTexture::SetBounds

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureSetBounds.cpp, строка 15 · function

```
void RuntimeVirtualTexture::SetBounds(URuntimeVirtualTextureComponent * InComponent)
```

AST · строки 15–146

```
17 Объявляет — URuntimeVirtualTexture const* VirtualTexture = InComponent->GetVirtualTexture();
18 Вызывает check(VirtualTexture != nullptr)
21 Объявляет — AActor* Owner = InComponent->GetOwner();
22 Объявляет — const FVector TargetPosition = Owner->ActorToWorld().GetTranslation();
25 Объявляет — TSoftObjectPtr<AActor>& BoundsAlignActor = InComponent->GetBoundsAlignActor();
26 Объявляет — const FQuat TargetRotation = BoundsAlignActor.IsValid() ? BoundsAlignActor->GetTransform().GetRotation() : Owner->ActorToWorld().GetRotation();
28 Объявляет — FTransform LocalTransform;
29 Вызывает LocalTransform.SetComponents(TargetRotation, TargetPosition, FVector::OneVector)
30 Объявляет — FTransform WorldToLocal = LocalTransform.Inverse();
33 Объявляет — FBox Bounds(ForceInit);
37 Если (BoundsAlignActor.IsValid())
39   Если (ALandscape const* Landscape = Cast<ALandscape>(BoundsAlignActor.Get()))
41     Объявляет — FBox WorldBounds = Landscape->GetCompleteBounds();
42     Записывает в Bounds значение WorldBounds.TransformBy(WorldToLocal)
46 Цикл — for (TObjectIterator<UPrimitiveComponent> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
48   Объявляет — bool bUseBounds = BoundsAlignActor.IsValid() && It->GetOwner() == BoundsAlignActor.Get();
50   Объявляет — TArray<URuntimeVirtualTexture*> const& VirtualTextures = It->GetRuntimeVirtualTextures();
51   Цикл — for (int32 Index = 0; !bUseBounds && Index < VirtualTextures.Num(); ++Index)
53     Если (VirtualTextures[Index] == InComponent->GetVirtualTexture())
55       Записывает в bUseBounds значение true
59   Если (bUseBounds)
61     Объявляет — FBoxSphereBounds LocalSpaceBounds = It->CalcBounds(It->GetComponentTransform() * WorldToLocal);
62     Обновляет Bounds операцией += с LocalSpaceBounds.GetBox()
66 Если (Bounds.IsValid)
68   Объявляет — const FVector BoundsSize = Bounds.GetSize();
70   Если ((BoundsSize.X > UE_KINDA_SMALL_NUMBER) && (BoundsSize.Y > UE_KINDA_SMALL_NUMBER) && (BoundsSize.Z <= UE_KINDA_SMALL_NUMBER))
72     Записывает в Bounds значение Bounds.ExpandBy(FVector(0.0, 0.0, 0.5))
76   Объявляет — const float ExpandBounds = InComponent->GetExpandBounds();
77   Если (ExpandBounds > 0.0f)
79     Записывает в Bounds значение Bounds.ExpandBy(ExpandBounds)
84 Объявляет — FTransform Transform;
85 Объявляет — const FVector LocalPosition = Bounds.Min;
86 Объявляет — const FVector WorldPosition = LocalTransform.TransformPosition(LocalPosition);
87 Объявляет — const FVector WorldSize = Bounds.GetSize();
88 Вызывает Transform.SetComponents(TargetRotation, WorldPosition, WorldSize)
93 Если (InComponent->GetSnapBoundsToLandscape() && BoundsAlignActor.IsValid())
95   Объявляет — ALandscape const* Landscape = Cast<ALandscape>(BoundsAlignActor.Get());
96   Если (Landscape != nullptr)
98     Объявляет — const FTransform LandscapeTransform = Landscape->GetTransform();
99     Объявляет — const FVector LandscapePosition = LandscapeTransform.GetTranslation();
100     Объявляет — const FVector LandscapeScale = LandscapeTransform.GetScale3D();
103     Объявляет — ULandscapeInfo const* LandscapeInfo = Landscape->GetLandscapeInfo();
104     Объявляет — FIntRect LandscapeRect = LandscapeInfo->GetCompleteLandscapeExtent();
105     Объявляет — const FIntPoint LandscapeSize = LandscapeRect.Size();
106     Объявляет — const int32 LandscapeSizeLog2 = FMath::Max(FMath::CeilLogTwo(LandscapeSize.X), FMath::CeilLogTwo(LandscapeSize.Y));
108     Объявляет — const int32 VirtualTextureSize = VirtualTexture->GetSize();
109     Объявляет — const int32 VirtualTextureSizeLog2 = FMath::FloorLog2(VirtualTextureSize);
111     Объявляет — const int32 VirtualTexelsPerLandscapeVertexLog2 = FMath::Max(VirtualTextureSizeLog2 - LandscapeSizeLog2, 0);
112     Объявляет — const int32 VirtualTexelsPerLandscapeVertex = 1 << VirtualTexelsPerLandscapeVertexLog2;
114     Объявляет — FVector VirtualTexelWorldSize = LandscapeScale / (float)VirtualTexelsPerLandscapeVertex;
115     Объявляет — FVector VirtualTextureScale = VirtualTexelWorldSize * (float)VirtualTextureSize;
118     Объявляет — const int32 AdditionalScaleX = (int32)FMath::CeilToInt(WorldSize.X / VirtualTextureScale.X);
119     Объявляет — const int32 AdditionalScaleY = (int32)FMath::CeilToInt(WorldSize.Y / VirtualTextureScale.Y);
120     Объявляет — const int32 AdditionalScaleAligned = FMath::RoundUpToPowerOfTwo(FMath::Max(AdditionalScaleX, AdditionalScaleY));
123     Объявляет — const float AdditionalScale = (float)FMath::Min(VirtualTexelsPerLandscapeVertex, AdditionalScaleAligned);
125     Обновляет VirtualTexelWorldSize.X операцией *= с AdditionalScale
126     Обновляет VirtualTexelWorldSize.Y операцией *= с AdditionalScale
127     Обновляет VirtualTextureScale.X операцией *= с AdditionalScale
128     Обновляет VirtualTextureScale.Y операцией *= с AdditionalScale
130     Вызывает Transform.SetScale3D(FVector(VirtualTextureScale.X, VirtualTextureScale.Y, Transform.GetScale3D().Z))
133     Объявляет — const FVector BaseVirtualTexturePosition = Transform.GetTranslation();
134     Объявляет — const FVector LandscapeSnapPosition = LandscapePosition - 0.5f * VirtualTexelWorldSize;
135     Объявляет — const double SnapOffsetX = FMath::Frac((BaseVirtualTexturePosition.X - LandscapeSnapPosition.X) / VirtualTexelWorldSize.X) * VirtualTexelWorldSize.X;
136     Объявляет — const double SnapOffsetY = FMath::Frac((BaseVirtualTexturePosition.Y - LandscapeSnapPosition.Y) / VirtualTexelWorldSize.Y) * VirtualTexelWorldSize.Y;
137     Объявляет — const FVector VirtualTexturePosition = BaseVirtualTexturePosition - FVector(SnapOffsetX, SnapOffsetY, 0);
138     Вызывает Transform.SetTranslation(FVector(BaseVirtualTexturePosition.X - SnapOffsetX, BaseVirtualTexturePosition.Y - SnapOffsetY, BaseVirtualTexturePosition.Z))
143 Вызывает Owner->Modify()
144 Вызывает Owner->SetActorTransform(Transform)
145 Вызывает Owner->PostEditMove(true)
```

<a id="sym-1146706"></a>

## __anon590144b40111::FindComponent

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.cpp, строка 40 · function

```
URuntimeVirtualTextureComponent * __anon590144b40111::FindComponent(URuntimeVirtualTexture * RuntimeVirtualTexture)
```

AST · строки 40–52

```
42 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It; It; ++It)
44   Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = *It;
45   Если (RuntimeVirtualTextureComponent->GetVirtualTexture() == RuntimeVirtualTexture)
47     Возвращает RuntimeVirtualTextureComponent
51 Возвращает nullptr
```

<a id="sym-1146707"></a>

## URuntimeVirtualTextureThumbnailRenderer::URuntimeVirtualTextureThumbnailRenderer

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.cpp, строка 55 · function

```
URuntimeVirtualTextureThumbnailRenderer::URuntimeVirtualTextureThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–58

```
56 Инициализирует — : Super(ObjectInitializer)
57 Пустое тело функции.
```

<a id="sym-1146708"></a>

## URuntimeVirtualTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.cpp, строка 60 · function

```
bool URuntimeVirtualTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 60–72

```
62 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = Cast<URuntimeVirtualTexture>(Object);
65 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = FindComponent(RuntimeVirtualTexture);
66 Если (RuntimeVirtualTextureComponent != nullptr && RuntimeVirtualTextureComponent->GetScene() != nullptr)
68   Возвращает true
71 Возвращает false
```

<a id="sym-1146709"></a>

## URuntimeVirtualTextureThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.cpp, строка 74 · function

```
void URuntimeVirtualTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 74–138

```
77 Если (RenderTarget->GetRenderTargetTexture() == nullptr || RenderTarget->GetRenderTargetTexture()->GetFormat() != PF_B8G8R8A8)
79   Завершает вызов без значения
82 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = Cast<URuntimeVirtualTexture>(Object);
83 Объявляет — const int32 RuntimeVirtualTextureId = RuntimeVirtualTexture->GetUniqueID();
84 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = FindComponent(RuntimeVirtualTexture);
85 Объявляет — FSceneInterface* Scene = RuntimeVirtualTextureComponent != nullptr ? RuntimeVirtualTextureComponent->GetScene() : nullptr;
86 Вызывает check(Scene != nullptr)
88 Если (UWorld* World = Scene->GetWorld())
90   Вызывает World->SendAllEndOfFrameUpdates()
93 Объявляет — const FIntRect DestRect = FIntRect(X, Y, X + Width, Y + Height);
94 Объявляет — const FTransform Transform = RuntimeVirtualTextureComponent->GetComponentTransform();
95 Объявляет — const FBox Bounds = RuntimeVirtualTextureComponent->Bounds.GetBox();
96 Объявляет — const ERuntimeVirtualTextureMaterialType MaterialType = RuntimeVirtualTexture->GetMaterialType();
97 Объявляет — const FVector4f CustomMaterialData = RuntimeVirtualTextureComponent->GetCustomMaterialData();
99 Объявляет — FVTProducerDescription VTDesc;
100 Вызывает RuntimeVirtualTexture->GetProducerDescription(VTDesc, URuntimeVirtualTexture::FInitSettings(), Transform)
102 Записывает в VTDesc.Priority значение EVTProducerPriority::Lowest
103 Объявляет — const int32 MaxLevel = (int32)FMath::CeilLogTwo(FMath::Max(VTDesc.BlockWidthInTiles, VTDesc.BlockHeightInTiles));
105 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
107 Вызывает ENQUEUE_RENDER_COMMAND(BakeStreamingTextureTileCommand)( [Scene, RuntimeVirtualTextureId, MaterialType, RenderTarget, DestRect, Transform, Bounds, MaxLevel, CustomMaterialData](FRHICommandListImmediate& RHICmdList) { FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(); TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("RenderTarget")); FRDGBuilder GraphBuilder(RHICmdList); FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene)); RuntimeVirtualTexture::FRenderPageBatchDesc Desc; Desc.SceneRenderer = RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer(); Desc.RuntimeVirtualTextureId = RuntimeVirtualTextureId; Desc.UVToWorld = Transform; Desc.WorldBounds = Bounds; Desc.MaterialType = MaterialType; Desc.MaxLevel = IntCastChecked<uint8>(MaxLevel); Desc.bClearTextures = true; Desc.bIsThumbnails = true; Desc.FixedColor = FLinearColor::Transparent; Desc.CustomMaterialData = CustomMaterialData; Desc.NumPageDescs = 1; Desc.Targets[0].PooledRenderTarget = PooledRenderTarget; Desc.PageDescs[0].DestRect[0] = DestRect; Desc.PageDescs[0].UVRange = FBox2D(FVector2D(0, 0), FVector2D(1, 1)); Desc.PageDescs[0].vLevel = IntCastChecked<uint8>(MaxLevel); RuntimeVirtualTexture::RenderPages(GraphBuilder, Desc); GraphBuilder.Execute(); })
```

<a id="sym-1146710"></a>

## URuntimeVirtualTextureThumbnailRenderer::Draw::__anon590144b40202

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.cpp, строка 109 · function

```
URuntimeVirtualTextureThumbnailRenderer::Draw::__anon590144b40202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 109–137

```
108 Захват лямбды — [Scene, RuntimeVirtualTextureId, MaterialType, RenderTarget, DestRect, Transform, Bounds, MaxLevel, CustomMaterialData]
110 Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
112 Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("RenderTarget"));
114 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
115 Объявляет — FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene));
117 Объявляет — RuntimeVirtualTexture::FRenderPageBatchDesc Desc;
118 Записывает в Desc.SceneRenderer значение RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer()
119 Записывает в Desc.RuntimeVirtualTextureId значение RuntimeVirtualTextureId
120 Записывает в Desc.UVToWorld значение Transform
121 Записывает в Desc.WorldBounds значение Bounds
122 Записывает в Desc.MaterialType значение MaterialType
123 Записывает в Desc.MaxLevel значение IntCastChecked<uint8>(MaxLevel)
124 Записывает в Desc.bClearTextures значение true
125 Записывает в Desc.bIsThumbnails значение true
126 Записывает в Desc.FixedColor значение FLinearColor::Transparent
127 Записывает в Desc.CustomMaterialData значение CustomMaterialData
128 Записывает в Desc.NumPageDescs значение 1
129 Записывает в Desc.Targets[0].PooledRenderTarget значение PooledRenderTarget
130 Записывает в Desc.PageDescs[0].DestRect[0] значение DestRect
131 Записывает в Desc.PageDescs[0].UVRange значение FBox2D(FVector2D(0, 0), FVector2D(1, 1))
132 Записывает в Desc.PageDescs[0].vLevel значение IntCastChecked<uint8>(MaxLevel)
134 Вызывает RuntimeVirtualTexture::RenderPages(GraphBuilder, Desc)
136 Вызывает GraphBuilder.Execute()
```

<a id="sym-1146711"></a>

## URuntimeVirtualTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.h, строка 21 · prototype

```
bool URuntimeVirtualTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146708)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-1146712"></a>

## URuntimeVirtualTextureThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/RuntimeVirtualTextureThumbnailRenderer.h, строка 22 · prototype

```
void URuntimeVirtualTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146709)

<a id="sym-1146713"></a>

## SConvertToVirtualTexture::Construct

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 34 · function

```
void SConvertToVirtualTexture::Construct(const FArguments & InArgs,bool bInBackwards)
```

AST · строки 34–172

```
36 Записывает в UserResponse значение FConvertToVTDlg::Cancel
37 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
38 Объявляет — static FName ErrorIcon = "MessageLog.Error";
40 Цикл — for (int i = 0; i < 16; i++)
42   Вызывает TextureSizes.Add(MakeShareable(new int32(1 << i)))
44 Объявляет — const int32 InitiallySelectedIndex = bInBackwards ? 15 : 0;
45 Записывает в ThresholdValue значение *TextureSizes[InitiallySelectedIndex]
47 Операция — this->ChildSlot[ SNew(SVerticalBox) // Textbox at the top giving an introductory message + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(STextBlock) .AutoWrapText(true) .Visibility(this, &SConvertToVirtualTexture::GetIntroMessageVisibility) .Text(this, &SConvertToVirtualTexture::GetIntroMessage) ] // Error message at the top giving a common error message + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) .Visibility(this, &SConvertToVirtualTexture::GetErrorMessageVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ErrorIcon)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SConvertToVirtualTexture::GetErrorMessage) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] // The actual list of assets + SVerticalBox::Slot() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SBorder) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(AssetListContainer, SVerticalBox) ] ] ] // The bottom row of widgets: texture size selector + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ConvertToVT_Size", "Texture size threshold: ")) .AutoWrapText(true) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<int32>>) .OptionsSource(&TextureSizes) .OnSelectionChanged(this, &SConvertToVirtualTexture::OnThresholdChanged) .OnGenerateWidget(this, &SConvertToVirtualTexture::OnGenerateThresholdWidget) .InitiallySelectedItem(TextureSizes[InitiallySelectedIndex]) [ SNew(STextBlock) .Text(this, &SConvertToVirtualTexture::GetThresholdText) ] ] ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] // Dialog ok/cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SConvertToVirtualTexture::OnButtonClick, FConvertToVTDlg::Confirm) .IsEnabled(this, &SConvertToVirtualTexture::GetOkButtonEnabled) .Text(LOCTEXT("ConvertToVT_OK", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SConvertToVirtualTexture::OnButtonClick, FConvertToVTDlg::Cancel) .Text(LOCTEXT("ConvertToVT_Cancel", "Cancel")) ] ] ]
```

<a id="sym-1146714"></a>

## SConvertToVirtualTexture::SetBackwards

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 174 · function

```
void SConvertToVirtualTexture::SetBackwards(bool bSetBackwards)
```

AST · строки 174–178

```
176 Вызывает Worker.SetConversionDirection(bSetBackwards)
177 Записывает в bBackwards значение bSetBackwards
```

<a id="sym-1146715"></a>

## SConvertToVirtualTexture::SetUserTextures

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 180 · function

```
void SConvertToVirtualTexture::SetUserTextures(const TArray<UTexture2D * > & Textures)
```

AST · строки 180–184

```
182 Записывает в Worker.UserTextures значение ObjectPtrWrap(Textures)
183 Вызывает UpdateList()
```

<a id="sym-1146716"></a>

## SConvertToVirtualTexture::GetUserResponse

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 186 · function

```
FConvertToVTDlg::EResult SConvertToVirtualTexture::GetUserResponse() const
```

AST · строки 186–189

```
188 Возвращает UserResponse
```

<a id="sym-1146717"></a>

## SConvertToVirtualTexture::CreateAssetLine

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 191 · function

```
TSharedRef<SWidget> SConvertToVirtualTexture::CreateAssetLine(int index,const FAssetData & Asset,const FConversionStatus & Status)
```

AST · строки 191–348

```
193 Объявляет — const bool bEngineAsset = Asset.PackagePath.ToString().StartsWith(TEXT("/Engine/"));
194 Объявляет — FName SeverityIcon = NAME_None;
195 Объявляет — FText DetailedInfoText;
197 Если (Status.UserSelected)
199   Если (Status.InvalidMaterialUsage)
201     Записывает в SeverityIcon значение "MessageLog.Error"
202     Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_InvalidUsage", "The texture could not be converted to VT due to its usage in materials (may be connected to a property that doesn't support VT).")
204   Иначе
204     Если (Status.NonPowerOf2)
206       Записывает в SeverityIcon значение "MessageLog.Error"
207       Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_NonPowerOf2", "The texture could not be converted to VT because its size is not a power of 2.")
209     Иначе
209       Если (bEngineAsset)
211         Записывает в SeverityIcon значение "MessageLog.Note"
212         Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_Engine", "The texture is an engine asset, a converted copy will be created in the current project.")
214       Иначе
214         Если (Status.UnderSized)
216           Записывает в SeverityIcon значение "MessageLog.Note"
217           Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_Undersize", "The texture was under the threshold size but should still be converted to vt because it's using a shared parameter with other VT textures.")
220 Иначе
222   Если (Status.InvalidMaterialUsage)
224     Записывает в SeverityIcon значение "MessageLog.Warning"
225     Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_InvalidUsageNotSelected", "The texture could not be converted to VT due to its usage in materials (may be connected to a property that doesn't support VT).")
227   Иначе
227     Если (Status.NonPowerOf2)
229       Записывает в SeverityIcon значение "MessageLog.Warning"
230       Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_NonPowerOf2NotSelected", "The texture could not be converted to VT because its size is not a power of 2.")
232     Иначе
232       Если (bEngineAsset)
234         Записывает в SeverityIcon значение "MessageLog.Note"
235         Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_EngineNotSelected", "The engine asset texture was not selected but a converted copy will be created in the current project, because it's using a shared parameter with other VT textures.")
237       Иначе
237         Если (Status.UnderSized)
239           Записывает в SeverityIcon значение "MessageLog.Note"
240           Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_UndersizeNotSelected", "The texture was not selected and furthermore is under the threshold size but should still be converted to vt because it's using a shared parameter with other VT textures.")
242         Иначе
244           Записывает в SeverityIcon значение "MessageLog.Note"
245           Записывает в DetailedInfoText значение LOCTEXT("ConvertToVT_ToolTip_NotSelected", "The texture was not selected but should still be converted to vt because it's using a shared parameter with other VT textures.")
249 Объявляет — auto Result = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ // Class icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBox) .Padding(2.0f) [ SNew(SImage) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), (Asset.GetClass() == UTexture2D::StaticClass()) ? "ClassIcon.Texture2D" : ((Asset.GetClass() == UMaterialFunction::StaticClass()) ? "ClassIcon.MaterialFunction" : "ClassIcon.Material")).GetIcon()) ] ] // Error/warning icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .Padding(2.0f) [ (SeverityIcon == NAME_None) ? SNullWidget::NullWidget : static_cast<TSharedRef<SWidget>>(SNew(SImage).Image(FAppStyle::GetBrush(SeverityIcon))) ] ] // Fold out button with asset name + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ (DetailedInfoText.IsEmpty()) ? static_cast<TSharedRef<SWidget>>(SNew(STextBlock) .Text(FText::FromString(Asset.GetObjectPathString()))) : SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SConvertToVirtualTexture::OnExpanderClicked, index) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) //.Text(FText::FromName(Asset.ObjectPath)) [ // Fold out icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SConvertToVirtualTexture::GetExpanderImage, index) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Fold out text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Asset.GetObjectPathString())) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(DetailedInfoText) .Visibility(this, &SConvertToVirtualTexture::GetDetailVisibility, index) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ //SNew(STextBlock) //.Text(GetAuditTrailText(Asset)) //.Visibility(this, &SConvertToVirtualTexture::GetDetailVisibility, index) GetAuditTrailText(Asset, index) ];
347 Возвращает Result
```

<a id="sym-1146718"></a>

## SConvertToVirtualTexture::GetAuditTrailText

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 350 · function

```
TSharedRef<SWidget> SConvertToVirtualTexture::GetAuditTrailText(const FAssetData & Asset,int32 index)
```

AST · строки 350–418

```
353 Объявляет — UObject *MaybeOk = Asset.GetAsset();
354 Объявляет — auto Trail = Worker.AuditTrail.Find(MaybeOk);
356 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox) .Visibility(this, &SConvertToVirtualTexture::GetDetailVisibility, index);
359 Операция — Box->AddSlot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ]
366 Операция — Box->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ConvertToVT_AuditTrail","This texture was included because of the following dependencies:")) ]
377 Цикл с условием — while (Trail)
379   Операция — Box->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(Trail->PathDescription)) ]
388   Если (Trail->Destination)
390     Операция — Box->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(Trail->Destination->GetPathName())) ]
400     Объявляет — auto NewTrail = Worker.AuditTrail.Find(Trail->Destination);
401     Если (NewTrail == nullptr || NewTrail == Trail)
403       Выходит из ближайшего цикла или switch — break;
405     Записывает в Trail значение NewTrail
407   Иначе
409     Выходит из ближайшего цикла или switch — break;
414   Выходит из ближайшего цикла или switch — break;
417 Возвращает Box
```

<a id="sym-1146719"></a>

## SConvertToVirtualTexture::UpdateList

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 420 · function

```
void SConvertToVirtualTexture::UpdateList()
```

AST · строки 420–498

```
422 Вызывает Worker.FilterList(ThresholdValue)
424 Вызывает AssetList.Empty()
425 Вызывает AssetStatus.Empty()
427 Объявляет — auto CheckUnderSized = [] (const UTexture2D * Texture, int SizeThreshold, bool bConvertBackward) { // code dupe from FVirtualTextureConversionWorker::FilterList bool DoInclude; // don't use Texture->GetSizeX() as it can be Default texture FIntPoint Size = Texture->Source.GetLogicalSize(); uint64 TexturePixelCount = (uint64) Size.X * Size.Y; DoInclude = ( TexturePixelCount >= (uint64)SizeThreshold * SizeThreshold ); // for Backwards this should be the other way around // we want to filter textures *Smaller* than SizeThreshold if ( bConvertBackward ) DoInclude = ! DoInclude; return ! DoInclude; };
446 Перебор — for (UTexture2D *Texture : Worker.Textures)
448   Вызывает AssetList.Add(Texture)
449   Объявляет — FConversionStatus* Status = new(AssetStatus) FConversionStatus();
450   Записывает в Status->UserSelected значение Worker.UserTextures.Contains(Texture)
451   Записывает в Status->UnderSized значение CheckUnderSized(Texture,ThresholdValue,bBackwards)
452   Записывает в Status->NonPowerOf2 значение !Texture->Source.AreAllBlocksPowerOfTwo() && Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::None
455 Перебор — for (UTexture2D* Texture : Worker.MaterialRejectedTextures)
457   Вызывает AssetList.Add(Texture)
458   Объявляет — FConversionStatus* Status = new(AssetStatus) FConversionStatus();
459   Записывает в Status->UserSelected значение Worker.UserTextures.Contains(Texture)
460   Записывает в Status->UnderSized значение CheckUnderSized(Texture,ThresholdValue,bBackwards)
461   Записывает в Status->NonPowerOf2 значение !Texture->Source.AreAllBlocksPowerOfTwo() && Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::None
462   Записывает в Status->InvalidMaterialUsage значение true
465 Перебор — for (UMaterial *RootMat : Worker.Materials)
469   Если (RootMat->GetOutermost() != GetTransientPackage())
471     Вызывает AssetList.Add(RootMat)
472     Вызывает AssetStatus.Add(FConversionStatus())
476 Перебор — for (UMaterialFunctionInterface* Func : Worker.Functions)
478   Если (Func->GetOutermost() != GetTransientPackage())
480     Вызывает AssetList.Add(Func)
481     Вызывает AssetStatus.Add(FConversionStatus())
485 Вызывает check(AssetList.Num() == AssetStatus.Num())
486 Вызывает AssetListContainer->ClearChildren()
488 Цикл — for (int Id = 0; Id < AssetList.Num(); Id++)
490   Операция — AssetListContainer->AddSlot() .AutoHeight() [ CreateAssetLine(Id, AssetList[Id], AssetStatus[Id]) ]
497 Записывает в ErrorMessage значение FText()
```

<a id="sym-1146720"></a>

## SConvertToVirtualTexture::UpdateList::__anon97f6bd6c0102

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 428 · function

```
SConvertToVirtualTexture::UpdateList::__anon97f6bd6c0102(const UTexture2D * Texture, int SizeThreshold, bool bConvertBackward)
```

Лямбда AST · строки 428–444

```
427 Захват лямбды — []
431 Объявляет — bool DoInclude;
434 Объявляет — FIntPoint Size = Texture->Source.GetLogicalSize();
435 Объявляет — uint64 TexturePixelCount = (uint64) Size.X * Size.Y;
437 Записывает в DoInclude значение ( TexturePixelCount >= (uint64)SizeThreshold * SizeThreshold )
441 Если ( bConvertBackward )
441   Записывает в DoInclude значение ! DoInclude
443 Возвращает ! DoInclude
```

<a id="sym-1146721"></a>

## SConvertToVirtualTexture::OnButtonClick

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 501 · function

```
FReply SConvertToVirtualTexture::OnButtonClick(FConvertToVTDlg::EResult ButtonID)
```

AST · строки 501–512

```
503 Вызывает ParentWindow->RequestDestroyWindow()
504 Записывает в UserResponse значение ButtonID
506 Если (ButtonID == FConvertToVTDlg::EResult::Confirm)
508   Вызывает Worker.DoConvert()
511 Возвращает FReply::Handled()
```

<a id="sym-1146722"></a>

## SConvertToVirtualTexture::OnThresholdChanged

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 514 · function

```
void SConvertToVirtualTexture::OnThresholdChanged(TSharedPtr<int32> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 514–518

```
516 Записывает в ThresholdValue значение *InSelectedItem
517 Вызывает UpdateList()
```

<a id="sym-1146723"></a>

## SConvertToVirtualTexture::GetThresholdText

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 520 · function

```
FText SConvertToVirtualTexture::GetThresholdText() const
```

AST · строки 520–523

```
522 Возвращает FText::FromString(FString::Format(TEXT("{0}"), TArray<FStringFormatArg>({ ThresholdValue })))
```

<a id="sym-1146724"></a>

## SConvertToVirtualTexture::OnGenerateThresholdWidget

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 525 · function

```
TSharedRef<SWidget> SConvertToVirtualTexture::OnGenerateThresholdWidget(TSharedPtr<int32> InItem)
```

AST · строки 525–529

```
527 Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Format(TEXT("{0}"), TArray<FStringFormatArg>({ *InItem }))))
```

<a id="sym-1146725"></a>

## SConvertToVirtualTexture::OnExpanderClicked

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 531 · function

```
FReply SConvertToVirtualTexture::OnExpanderClicked(int index)
```

AST · строки 531–542

```
533 Если (ExpandedIndexes.Contains(index))
535   Вызывает ExpandedIndexes.Remove(index)
537 Иначе
539   Вызывает ExpandedIndexes.Add(index)
541 Возвращает FReply::Handled()
```

<a id="sym-1146726"></a>

## SConvertToVirtualTexture::GetOkButtonEnabled

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 544 · function

```
bool SConvertToVirtualTexture::GetOkButtonEnabled() const
```

Возвращает результат ErrorMessage.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ErrorMessage.IsEmpty()
```

<a id="sym-1146727"></a>

## SConvertToVirtualTexture::GetDetailVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 549 · function

```
EVisibility SConvertToVirtualTexture::GetDetailVisibility(int index) const
```

AST · строки 549–552

```
551 Возвращает (ExpandedIndexes.Contains(index)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1146728"></a>

## SConvertToVirtualTexture::GetExpanderImage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 554 · function

```
const FSlateBrush * SConvertToVirtualTexture::GetExpanderImage(int index) const
```

AST · строки 554–568

```
556 Объявляет — FName ResourceName;
557 Если (GetDetailVisibility(index) == EVisibility::Visible)
559   Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
560   Записывает в ResourceName значение ExpandedName
562 Иначе
564   Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
565   Записывает в ResourceName значение CollapsedName
567 Возвращает FCoreStyle::Get().GetBrush(ResourceName)
```

<a id="sym-1146729"></a>

## SConvertToVirtualTexture::GetIntroMessageVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 570 · function

```
EVisibility SConvertToVirtualTexture::GetIntroMessageVisibility() const
```

AST · строки 570–573

```
572 Возвращает (IntroMessage.IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1146730"></a>

## SConvertToVirtualTexture::GetErrorMessageVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 575 · function

```
EVisibility SConvertToVirtualTexture::GetErrorMessageVisibility() const
```

AST · строки 575–578

```
577 Возвращает (ErrorMessage.IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1146731"></a>

## SConvertToVirtualTexture::GetThresholdVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 580 · function

```
EVisibility SConvertToVirtualTexture::GetThresholdVisibility() const
```

AST · строки 580–583

```
582 Возвращает (bThresholdVisible) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1146732"></a>

## SConvertToVirtualTexture::GetIntroMessage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 585 · function

```
FText SConvertToVirtualTexture::GetIntroMessage() const
```

AST · строки 585–588

```
587 Возвращает IntroMessage
```

<a id="sym-1146733"></a>

## SConvertToVirtualTexture::GetErrorMessage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 590 · function

```
FText SConvertToVirtualTexture::GetErrorMessage() const
```

AST · строки 590–593

```
592 Возвращает ErrorMessage
```

<a id="sym-1146734"></a>

## FConvertToVTDlg::FConvertToVTDlg

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 595 · function

```
FConvertToVTDlg::FConvertToVTDlg(const TArray<UTexture2D * > & Textures,bool bBackwards)
```

AST · строки 595–620

```
597 Если (FSlateApplication::IsInitialized())
599   Записывает в DialogWindow значение SNew(SWindow) .Title((bBackwards) ? LOCTEXT("ConvertToVTDlgTitle_Backwards", "Convert VT to Regular if < Threshold") : LOCTEXT("ConvertToVTDlgTitle", "Convert To VT Textures >= Threshold")) .SupportsMinimize(false).SupportsMaximize(false) .ClientSize(FVector2D(500, 500))
606   Объявляет — TSharedPtr<SBorder> DialogWrapper = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SAssignNew(DialogWidget, SConvertToVirtualTexture, bBackwards) .ParentWindow(DialogWindow) ];
616   Вызывает DialogWidget->SetBackwards(bBackwards)
617   Вызывает DialogWidget->SetUserTextures(Textures)
618   Вызывает DialogWindow->SetContent(DialogWrapper.ToSharedRef())
```

<a id="sym-1146735"></a>

## FConvertToVTDlg::ShowModal

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 622 · function

```
FConvertToVTDlg::EResult FConvertToVTDlg::ShowModal()
```

AST · строки 622–629

```
625 Вызывает GEditor->EditorAddModalWindow(DialogWindow.ToSharedRef())
626 Объявляет — EResult UserResponse = (EResult)DialogWidget->GetUserResponse();
627 Вызывает DialogWindow->GetParentWindow()->RemoveDescendantWindow(DialogWindow.ToSharedRef())
628 Возвращает UserResponse
```

<a id="sym-1146736"></a>

## SConvertToVirtualTexture::ConvertVTTexture

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.cpp, строка 632 · function

```
void SConvertToVirtualTexture::ConvertVTTexture(TArray<UTexture2D * > InTextures,bool backwards)
```

AST · строки 632–646

```
634 Объявляет — TArray<UTexture2D*> UserTextures;
636 Перебор — for (UTexture2D* Texture : InTextures)
638   Если (Texture != nullptr && Texture->VirtualTextureStreaming == backwards)
640     Вызывает UserTextures.Add(Texture)
644 Объявляет — FConvertToVTDlg ConvertDlg(UserTextures, backwards);
645 Вызывает ConvertDlg.ShowModal()
```

<a id="sym-1146737"></a>

## FConvertToVTDlg::FConvertToVTDlg

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 46 · prototype

```
FConvertToVTDlg::FConvertToVTDlg(const TArray<UTexture2D * > & Textures,bool bBackwards)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146734)

<a id="sym-1146738"></a>

## FConvertToVTDlg::ShowModal

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 49 · prototype

```
EResult FConvertToVTDlg::ShowModal()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146735)

Комментарий исходника

```
Shows the dialog box and waits for the user to respond.
```

<a id="sym-1146739"></a>

## SConvertToVirtualTexture::ConvertVTTexture

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 64 · prototype

```
void SConvertToVirtualTexture::ConvertVTTexture(TArray<UTexture2D * > Objects,bool backwards)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146736)

<a id="sym-1146740"></a>

## SConvertToVirtualTexture::SLATE_BEGIN_ARGS

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 68 · function

```
SConvertToVirtualTexture::SLATE_BEGIN_ARGS(SConvertToVirtualTexture)
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1146741"></a>

## SConvertToVirtualTexture::SLATE_ATTRIBUTE

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 71 · prototype

```
SConvertToVirtualTexture::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Window in which this widget resides
```

<a id="sym-1146742"></a>

## SConvertToVirtualTexture::SetBackwards

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 76 · prototype

```
void SConvertToVirtualTexture::SetBackwards(bool bSetBackwards)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146714)

<a id="sym-1146743"></a>

## SConvertToVirtualTexture::SetUserTextures

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 78 · prototype

```
void SConvertToVirtualTexture::SetUserTextures(const TArray<UTexture2D * > & Textures)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146715)

<a id="sym-1146744"></a>

## SConvertToVirtualTexture::GetUserResponse

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 80 · prototype

```
FConvertToVTDlg::EResult SConvertToVirtualTexture::GetUserResponse() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146716)

<a id="sym-1146745"></a>

## SConvertToVirtualTexture::CreateAssetLine

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 87 · prototype

```
TSharedRef<SWidget> SConvertToVirtualTexture::CreateAssetLine(int index,const FAssetData & Asset,const FConversionStatus & Status)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146717)

Комментарий исходника

```
Creates a single line showing an asset and it's status related to VT conversion
```

<a id="sym-1146746"></a>

## SConvertToVirtualTexture::GetAuditTrailText

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 89 · prototype

```
TSharedRef<SWidget> SConvertToVirtualTexture::GetAuditTrailText(const FAssetData & Asset,int32 index)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146718)

<a id="sym-1146747"></a>

## SConvertToVirtualTexture::UpdateList

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 91 · prototype

```
void SConvertToVirtualTexture::UpdateList()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146719)

<a id="sym-1146748"></a>

## SConvertToVirtualTexture::OnButtonClick

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 93 · prototype

```
FReply SConvertToVirtualTexture::OnButtonClick(FConvertToVTDlg::EResult ButtonID)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146721)

<a id="sym-1146749"></a>

## SConvertToVirtualTexture::OnThresholdChanged

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 95 · prototype

```
void SConvertToVirtualTexture::OnThresholdChanged(TSharedPtr<int32> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146722)

<a id="sym-1146750"></a>

## SConvertToVirtualTexture::GetThresholdText

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 97 · prototype

```
FText SConvertToVirtualTexture::GetThresholdText() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146723)

<a id="sym-1146751"></a>

## SConvertToVirtualTexture::OnGenerateThresholdWidget

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 99 · prototype

```
TSharedRef<SWidget> SConvertToVirtualTexture::OnGenerateThresholdWidget(TSharedPtr<int32> InItem)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146724)

<a id="sym-1146752"></a>

## SConvertToVirtualTexture::GetFilterButtonEnabled

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 101 · prototype

```
bool SConvertToVirtualTexture::GetFilterButtonEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1146753"></a>

## SConvertToVirtualTexture::OnFilterButtonClicked

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 103 · prototype

```
FReply SConvertToVirtualTexture::OnFilterButtonClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1146754"></a>

## SConvertToVirtualTexture::OnExpanderClicked

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 105 · prototype

```
FReply SConvertToVirtualTexture::OnExpanderClicked(int index)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146725)

<a id="sym-1146755"></a>

## SConvertToVirtualTexture::GetOkButtonEnabled

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 107 · prototype

```
bool SConvertToVirtualTexture::GetOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146726)

<a id="sym-1146756"></a>

## SConvertToVirtualTexture::GetDetailVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 109 · prototype

```
EVisibility SConvertToVirtualTexture::GetDetailVisibility(int index) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146727)

<a id="sym-1146757"></a>

## SConvertToVirtualTexture::GetExpanderImage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 111 · prototype

```
const FSlateBrush * SConvertToVirtualTexture::GetExpanderImage(int index) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146728)

<a id="sym-1146758"></a>

## SConvertToVirtualTexture::GetIntroMessageVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 113 · prototype

```
EVisibility SConvertToVirtualTexture::GetIntroMessageVisibility() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146729)

<a id="sym-1146759"></a>

## SConvertToVirtualTexture::GetErrorMessageVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 115 · prototype

```
EVisibility SConvertToVirtualTexture::GetErrorMessageVisibility() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146730)

<a id="sym-1146760"></a>

## SConvertToVirtualTexture::GetThresholdVisibility

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 117 · prototype

```
EVisibility SConvertToVirtualTexture::GetThresholdVisibility() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146731)

<a id="sym-1146761"></a>

## SConvertToVirtualTexture::GetIntroMessage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 119 · prototype

```
FText SConvertToVirtualTexture::GetIntroMessage() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146732)

<a id="sym-1146762"></a>

## SConvertToVirtualTexture::GetErrorMessage

Source/Editor/VirtualTexturingEditor/Private/SConvertToVirtualTexture.h, строка 121 · prototype

```
FText SConvertToVirtualTexture::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146733)

<a id="sym-1146763"></a>

## UVirtualTextureBuilderFactory::UVirtualTextureBuilderFactory

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderFactory.cpp, строка 12 · function

```
UVirtualTextureBuilderFactory::UVirtualTextureBuilderFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–20

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UVirtualTextureBuilder::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение false
19 Записывает в bEditorImport значение false
```

<a id="sym-1146764"></a>

## UVirtualTextureBuilderFactory::FactoryCreateNew

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderFactory.cpp, строка 22 · function

```
UObject * UVirtualTextureBuilderFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–25

```
24 Возвращает NewObject<UVirtualTextureBuilder>(InParent, Class, Name, Flags)
```

<a id="sym-1146765"></a>

## UVirtualTextureBuilderFactory::GetDisplayName

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderFactory.cpp, строка 27 · function

```
FText UVirtualTextureBuilderFactory::GetDisplayName() const
```

AST · строки 27–30

```
29 Возвращает FText(LOCTEXT("DisplayName", "Streaming Runtime Virtual Texture"))
```

<a id="sym-1146766"></a>

## UVirtualTextureBuilderFactory::GetToolTip

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderFactory.cpp, строка 32 · function

```
FText UVirtualTextureBuilderFactory::GetToolTip() const
```

AST · строки 32–37

```
34 Возвращает LOCTEXT("ToolTip", "The baked version of a runtime virtual texture (RVT) : this allows to capture the low mips of the RVT in order to save on rendering time, " "so that the baked pages are streamed directly from disk instead of being rendered at runtime.\n" "In order to work, this asset has to be associated with a Runtime Virtual Texture component. It also gets built through it.")
```

<a id="sym-1146767"></a>

## UVirtualTextureBuilderFactory::GetDefaultNewAssetName

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderFactory.cpp, строка 39 · function

```
FString UVirtualTextureBuilderFactory::GetDefaultNewAssetName() const
```

AST · строки 39–42

```
41 Возвращает FString(TEXT("NewStreamingRuntimeVirtualTexture"))
```

<a id="sym-1146768"></a>

## UVirtualTextureBuilderThumbnailRenderer::UVirtualTextureBuilderThumbnailRenderer

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderThumbnailRenderer.cpp, строка 9 · function

```
UVirtualTextureBuilderThumbnailRenderer::UVirtualTextureBuilderThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1146769"></a>

## UVirtualTextureBuilderThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderThumbnailRenderer.cpp, строка 14 · function

```
bool UVirtualTextureBuilderThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 14–19

```
16 Объявляет — UVirtualTextureBuilder* VirtualTextureBuilder = Cast<UVirtualTextureBuilder>(Object);
17 Объявляет — UVirtualTexture2D* Texture = VirtualTextureBuilder != nullptr ? ToRawPtr(VirtualTextureBuilder->Texture) : nullptr;
18 Возвращает Texture != nullptr ? UTextureThumbnailRenderer::CanVisualizeAsset(Texture) : false
```

<a id="sym-1146770"></a>

## UVirtualTextureBuilderThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderThumbnailRenderer.cpp, строка 21 · function

```
void UVirtualTextureBuilderThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 21–29

```
23 Объявляет — UVirtualTextureBuilder* VirtualTextureBuilder = Cast<UVirtualTextureBuilder>(Object);
24 Объявляет — UVirtualTexture2D* Texture = VirtualTextureBuilder != nullptr ? ToRawPtr(VirtualTextureBuilder->Texture) : nullptr;
25 Если (Texture != nullptr)
27   Вызывает UTextureThumbnailRenderer::Draw(Texture, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-1146771"></a>

## UVirtualTextureBuilderThumbnailRenderer::CanVisualizeAsset

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderThumbnailRenderer.h, строка 15 · prototype

```
bool UVirtualTextureBuilderThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146769)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-1146772"></a>

## UVirtualTextureBuilderThumbnailRenderer::Draw

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureBuilderThumbnailRenderer.h, строка 16 · prototype

```
void UVirtualTextureBuilderThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146770)

<a id="sym-1146773"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVirtualTextureConversion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1146774"></a>

## VTConversionWorkerUtil::GetReferencersOfType

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 37 · function

```
void VTConversionWorkerUtil::GetReferencersOfType(UObject * Object,TArray<T * > & OutObjects)
```

AST · строки 37–56

```
39 Объявляет — TArray<FAssetData> OutAssetDatas;
40 Вызывает UAssetRegistryHelpers::FindReferencersOfAssetOfClass(Object, { T::StaticClass() }, OutAssetDatas)
42 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(OutAssetDatas.Num()), LOCTEXT("ConvertToVT_Progress_LoadingObjects", "Loading Objects..."));
44 Перебор — for (auto Data : OutAssetDatas)
46   Вызывает SlowTask.EnterProgressFrame()
47   Если (Data.IsInstanceOf(T::StaticClass()))
49     Объявляет — T *IsOk = Cast<T>(Data.GetAsset());
50     Если (IsOk != nullptr)
52       Вызывает OutObjects.Add(IsOk)
```

<a id="sym-1146775"></a>

## GetPreviewMaterials

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 59 · function

```
void GetPreviewMaterials(UTexture2D * InTexture,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 59–74

```
61 Цикл — for (TObjectIterator<UPreviewMaterial> It; It; ++It)
63   Объявляет — UMaterial* Material = *It;
64   Цикл — for (uint32 PropertyIndex = 0u; PropertyIndex < MP_MAX; ++PropertyIndex)
66     Объявляет — const EMaterialProperty PropertyToValidate = (EMaterialProperty)PropertyIndex;
67     Если (Material->IsTextureReferencedByProperty(PropertyToValidate, InTexture))
69       Вызывает OutMaterials.Add(Material)
70       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1146776"></a>

## IsVirtualTextureValidForMaterial

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 76 · function

```
bool IsVirtualTextureValidForMaterial(UMaterialInterface * InMaterial,UTexture2D * InTexture)
```

AST · строки 76–93

```
78 Цикл — for (uint32 PropertyIndex = 0u; PropertyIndex < MP_MAX; ++PropertyIndex)
80   Объявляет — const EMaterialProperty PropertyToValidate = (EMaterialProperty)PropertyIndex;
81   Объявляет — const EShaderFrequency ShaderFrequencyToValidate = FMaterialAttributeDefinitionMap::GetShaderFrequency(PropertyToValidate);
82   Если (PropertyToValidate == MP_OpacityMask || ShaderFrequencyToValidate != SF_Pixel)
85     Если (InMaterial->IsTextureReferencedByProperty(PropertyToValidate, InTexture))
87       Возвращает false
92 Возвращает true
```

<a id="sym-1146777"></a>

## FVirtualTextureConversionWorker::AddReferencedObjects

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 95 · function

```
void FVirtualTextureConversionWorker::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 95–108

```
97 Вызывает Collector.AddReferencedObjects( UserTextures )
98 Вызывает Collector.AddReferencedObjects( Textures )
99 Вызывает Collector.AddReferencedObjects( Materials )
100 Вызывает Collector.AddReferencedObjects( Functions )
101 Вызывает Collector.AddReferencedObjects( SizeRejectedTextures )
102 Вызывает Collector.AddReferencedObjects( MaterialRejectedTextures )
104 Перебор — for (auto& KV : AuditTrail)
106   Вызывает Collector.AddReferencedObject(KV.Key)
```

<a id="sym-1146778"></a>

## FVirtualTextureConversionWorker::FindAllTexturesAndMaterials_Iteration

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 110 · function

```
void FVirtualTextureConversionWorker::FindAllTexturesAndMaterials_Iteration(TSet<UMaterial * > & InAffectedMaterials,TSet<UMaterialFunctionInterface * > & InAffectedFunctions,TSet<UTexture2D * > & InAffectedTextures,TSet<TObjectPtr<UTexture2D>> & InInvalidTextures,FScopedSlowTask & Task)
```

AST · строки 110–444

```
116 Объявляет — TArray<UMaterialInterface *>MaterialInferfaces;
117 Объявляет — TArray<UMaterialInterface *>MaterialHeap;
118 Объявляет — TArray<UMaterialFunctionInterface *>FunctionInferfaces;
119 Объявляет — TArray<UMaterialFunctionInterface *>FunctionHeap;
120 Объявляет — TMap<UMaterial*, TSet<FMaterialParameterInfo>> ParametersToVtIze;
121 Объявляет — TMap<UMaterialFunctionInterface*, TSet<FMaterialParameterInfo>> FunctionParametersToVtIze;
125 Объявляет — TArray<UMaterialInterface *> MaterialsUsedByAffectedTextures;
126 Цикл — for (TSet<UTexture2D*>::TIterator TextureIter(InAffectedTextures); TextureIter; ++TextureIter)
128   Объявляет — UTexture2D* Tex2D = *TextureIter;
130   Вызывает Task.EnterProgressFrame()
131   Объявляет — TArray<UMaterialInterface *> MaterialsUsingTexture;
132   Вызывает VTConversionWorkerUtil::GetReferencersOfType(Tex2D, MaterialsUsingTexture)
143   Объявляет — bool bIsVirtualTextureValid = true;
158   Если (bIsVirtualTextureValid)
163     Если (!Tex2D->GetPathName().StartsWith("/Engine/") && (Tex2D->Source.AreAllBlocksPowerOfTwo() || Tex2D->PowerOfTwoMode != ETexturePowerOfTwoSetting::None))
168       Вызывает GetPreviewMaterials(Tex2D, MaterialsUsedByAffectedTextures)
170       Вызывает MaterialsUsedByAffectedTextures.Append(MaterialsUsingTexture)
173   Иначе
175     Вызывает TextureIter.RemoveCurrent()
176     Вызывает InInvalidTextures.Add(Tex2D)
182 Перебор — for (UMaterialFunctionInterface* Func : InAffectedFunctions)
184   Вызывает Task.EnterProgressFrame()
185   Объявляет — TArray<UMaterialInterface *> MaterialsUsingFunction;
186   Вызывает VTConversionWorkerUtil::GetReferencersOfType(Func, MaterialsUsingFunction)
196   Вызывает MaterialsUsedByAffectedTextures.Append(MaterialsUsingFunction)
201 Перебор — for (UMaterialInterface *If : MaterialsUsedByAffectedTextures)
204   Объявляет — UMaterial *Material = Cast<UMaterial>(If);
207   Объявляет — UMaterialInstance *MaterialInstance = Cast<UMaterialInstance>(If);
208   Если (MaterialInstance != nullptr)
210     Записывает в Material значение MaterialInstance->GetMaterial()
213   Вызывает check(Material)
214   Вызывает MaterialInferfaces.AddUnique(Material)
215   Вызывает MaterialHeap.AddUnique(Material)
216   Объявляет — bool bAlreadyExists;
217   Вызывает InAffectedMaterials.Add(Material, &bAlreadyExists)
218   Если (!bAlreadyExists)
220     Вызывает AuditTrail.Add(Material, FAuditTrail( If, FString::Printf(TEXT("is the child  of")) ))
230 Объявляет — TArray<UMaterialInterface *>VisitedMaterials;
232 Цикл с условием — while (MaterialHeap.Num() > 0)
234   Объявляет — UMaterialInterface *ParentMaterial = MaterialHeap[0];
235   Вызывает MaterialHeap.RemoveAt(0)
237   Если (VisitedMaterials.Contains(ParentMaterial))
239     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Circular inheritance chain!? %ls", *ParentMaterial->GetName())
240     Переходит к следующей итерации — continue;
243   Вызывает VisitedMaterials.Add(ParentMaterial)
247   Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
248   Объявляет — TArray<FGuid> ParameterGuids;
249   Вызывает ParentMaterial->GetAllTextureParameterInfo(ParameterInfos, ParameterGuids)
251   Перебор — for (FMaterialParameterInfo& ParamInfo : ParameterInfos)
253     Объявляет — UTexture *ParamValue = nullptr;
254     Если (ParentMaterial->GetTextureParameterValue(ParamInfo, ParamValue))
256       Объявляет — UTexture2D *ParamValue2D = Cast<UTexture2D>(ParamValue);
257       Если (ParamValue2D != nullptr)
259         Если (InAffectedTextures.Contains(ParamValue2D))
262           Вызывает ParametersToVtIze.FindOrAdd(ParentMaterial->GetMaterial()).Add(ParamInfo)
269   Объявляет — TArray<UMaterialInstance*> ParentMaterialInstances;
270   Вызывает Task.EnterProgressFrame()
271   Вызывает VTConversionWorkerUtil::GetReferencersOfType(ParentMaterial, ParentMaterialInstances)
273   Перебор — for (auto MaterialInstance : ParentMaterialInstances)
276     Вызывает MaterialInferfaces.AddUnique(MaterialInstance)
280     Вызывает MaterialHeap.AddUnique(MaterialInstance)
289 Перебор — for (UMaterialInterface *If : MaterialInferfaces)
291   Объявляет — UMaterial *Mat = If->GetMaterial();
292   Перебор — for (const FMaterialParameterInfo &Parameter : ParametersToVtIze.FindOrAdd(Mat))
294     Объявляет — UTexture *Tex = nullptr;
295     Если (If->GetTextureParameterValue(Parameter, Tex))
297       Объявляет — UTexture2D *Tex2D = Cast<UTexture2D>(Tex);
298       Если (Tex2D && !Tex2D->VirtualTextureStreaming)
300         Объявляет — bool bAlreadyExists;
301         Вызывает InAffectedTextures.Add(Tex2D, &bAlreadyExists)
302         Если (!bAlreadyExists)
304           Вызывает AuditTrail.Add(Tex2D, FAuditTrail( Mat, FString::Printf(TEXT("set on parameter %s in instance %s of material"), *Parameter.Name.ToString(), *If->GetName()) ))
319 Объявляет — TArray<UMaterialFunctionInterface *> FunctionsUsedByAffectedTextures;
320 Перебор — for (UTexture2D* Tex2D : InAffectedTextures)
322   Вызывает Task.EnterProgressFrame()
323   Если (!Tex2D->GetPathName().StartsWith("/Engine/"))
325     Вызывает VTConversionWorkerUtil::GetReferencersOfType(Tex2D, FunctionsUsedByAffectedTextures)
331 Перебор — for (UMaterialFunctionInterface *If : FunctionsUsedByAffectedTextures)
334   Объявляет — UMaterialFunction* Function = If->GetBaseFunction();
335   Если (Function)
337     Вызывает FunctionInferfaces.AddUnique(Function)
338     Вызывает FunctionHeap.AddUnique(Function)
339     Объявляет — bool bAlreadyExists;
340     Вызывает InAffectedFunctions.Add(Function, &bAlreadyExists)
341     Если (!bAlreadyExists)
343       Вызывает AuditTrail.Add(Function, FAuditTrail( If, FString::Printf(TEXT("this is the parent of")) ))
354 Перебор — for (TPair<UMaterial*, TSet<FMaterialParameterInfo>>& MaterialParametersPair : ParametersToVtIze)
356   Перебор — for (FMaterialParameterInfo& Parameter : MaterialParametersPair.Value)
358     Объявляет — TArray<UMaterialFunctionInterface*> DependentFunctions;
359     Вызывает MaterialParametersPair.Key->GetDependentFunctions(DependentFunctions)
360     Перебор — for (UMaterialFunctionInterface* Function : DependentFunctions)
362       Перебор — for (UMaterialExpression* FunctionExpression : Function->GetExpressions())
364         Если (const UMaterialExpressionTextureSampleParameter* TexParameter = Cast<const UMaterialExpressionTextureSampleParameter>(FunctionExpression))
366           Если (TexParameter->ParameterName == Parameter.Name)
368             Вызывает FunctionParametersToVtIze.FindOrAdd(Function->GetBaseFunction()).Add(Parameter)
369             Вызывает InAffectedFunctions.Add(Function->GetBaseFunction())
370             Вызывает FunctionHeap.AddUnique(Function->GetBaseFunction())
381 Цикл с условием — while (FunctionHeap.Num() > 0)
383   Объявляет — UMaterialFunctionInterface *ParentFunction = FunctionHeap[0];
384   Вызывает FunctionHeap.RemoveAt(0)
386   Объявляет — UMaterialFunctionInstance* FunctionInstance = Cast<UMaterialFunctionInstance>(ParentFunction);
387   Если (FunctionInstance)
391     Перебор — for (const FTextureParameterValue& TextureParameter : FunctionInstance->TextureParameterValues)
393       Объявляет — UTexture2D* ParamValue2D = Cast<UTexture2D>(TextureParameter.ParameterValue);
394       Если (InAffectedTextures.Contains(ParamValue2D))
396         Вызывает FunctionParametersToVtIze.FindOrAdd(ParentFunction->GetBaseFunction()).Add(TextureParameter.ParameterInfo)
403   Объявляет — TArray<UMaterialFunctionInstance*> ParentFunctionInstances;
404   Вызывает Task.EnterProgressFrame()
405   Вызывает VTConversionWorkerUtil::GetReferencersOfType(ParentFunction, ParentFunctionInstances)
407   Перебор — for (auto FunctionInstance : ParentFunctionInstances)
409     Вызывает FunctionInferfaces.AddUnique(FunctionInstance)
412     Вызывает FunctionHeap.AddUnique(FunctionInstance)
422 Перебор — for (UMaterialFunctionInterface *If : FunctionInferfaces)
424   Объявляет — UMaterialFunctionInterface *Func = If->GetBaseFunction();
425   Перебор — for (const FMaterialParameterInfo &Parameter : FunctionParametersToVtIze.FindOrAdd(Func))
427     Объявляет — UTexture *Tex = nullptr;
428     Вызывает If->OverrideNamedTextureParameter(Parameter, Tex)
429     Объявляет — UTexture2D *Tex2D = Cast<UTexture2D>(Tex);
430     Если (Tex2D && !Tex2D->VirtualTextureStreaming)
432       Объявляет — bool bAlreadyExists;
433       Вызывает InAffectedTextures.Add(Tex2D, &bAlreadyExists)
434       Если (!bAlreadyExists)
436         Вызывает AuditTrail.Add(Tex2D, FAuditTrail( Func, FString::Printf(TEXT("set on parameter %s in instance %s"), *Parameter.Name.ToString(), *If->GetPathName()) ))
```

<a id="sym-1146779"></a>

## FVirtualTextureConversionWorker::FindAllTexturesAndMaterials

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 446 · function

```
void FVirtualTextureConversionWorker::FindAllTexturesAndMaterials(TArray<TObjectPtr<UMaterial>> & OutAffectedMaterials,TArray<TObjectPtr<UMaterialFunctionInterface>> & OutAffectedFunctions,TArray<TObjectPtr<UTexture2D>> & OutAffectedTextures)
```

AST · строки 446–474

```
448 Объявляет — FScopedSlowTask SlowTask(1000.0f, LOCTEXT("ConvertToVT_Progress_FindAllTexturesAndMaterials", "Finding Textures and Materials..."));
449 Объявляет — TSet<UMaterial*> AffectedMaterials;
450 Объявляет — TSet<UMaterialFunctionInterface*> AffectedFunctions;
451 Объявляет — TSet<UTexture2D*> AffectedTextures;
452 Вызывает AffectedMaterials.Append(ObjectPtrDecay(OutAffectedMaterials))
453 Вызывает AffectedFunctions.Append(ObjectPtrDecay(OutAffectedFunctions))
454 Вызывает AffectedTextures.Append(ObjectPtrDecay(OutAffectedTextures))
455 Объявляет — int LastNumMaterials = AffectedMaterials.Num();
456 Объявляет — int LastNumTextures = AffectedTextures.Num();
457 Объявляет — int LastNumFunctions = AffectedFunctions.Num();
459 Цикл с условием — while (true)
461   Вызывает FindAllTexturesAndMaterials_Iteration(AffectedMaterials, AffectedFunctions, AffectedTextures, MaterialRejectedTextures, SlowTask)
462   Если (AffectedMaterials.Num() == LastNumMaterials && AffectedTextures.Num() == LastNumTextures && AffectedFunctions.Num() == LastNumFunctions)
464     Выходит из ближайшего цикла или switch — break;
467   Записывает в LastNumMaterials значение AffectedMaterials.Num()
468   Записывает в LastNumTextures значение AffectedTextures.Num()
469   Записывает в LastNumFunctions значение AffectedFunctions.Num()
471 Записывает в OutAffectedMaterials значение ObjectPtrWrap(AffectedMaterials.Array())
472 Записывает в OutAffectedFunctions значение ObjectPtrWrap(AffectedFunctions.Array())
473 Записывает в OutAffectedTextures значение ObjectPtrWrap(AffectedTextures.Array())
```

<a id="sym-1146780"></a>

## FVirtualTextureConversionWorker::FilterList

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 476 · function

```
void FVirtualTextureConversionWorker::FilterList(int32 SizeThreshold)
```

AST · строки 476–520

```
478 Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("ConvertToVT_Progress_FindingTextures", "Finding textures to convert..."));
479 Вызывает SlowTask.MakeDialog()
481 Вызывает Textures.Empty()
482 Вызывает Materials.Empty()
483 Вызывает Functions.Empty()
484 Вызывает SizeRejectedTextures.Empty()
486 Перебор — for (UTexture2D *Texture : UserTextures)
488   Объявляет — bool DoInclude;
490   Если ( !Texture->Source.AreAllBlocksPowerOfTwo() && Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::None )
493     Записывает в DoInclude значение false
495   Иначе
498     Объявляет — FIntPoint Size = Texture->Source.GetLogicalSize();
499     Объявляет — uint64 TexturePixelCount = (uint64) Size.X * Size.Y;
501     Записывает в DoInclude значение ( TexturePixelCount >= (uint64)SizeThreshold * SizeThreshold )
505     Если ( bConvertBackward )
505       Записывает в DoInclude значение ! DoInclude
508   Если ( DoInclude )
510     Вызывает Textures.Add(Texture)
512   Иначе
514     Вызывает SizeRejectedTextures.Add(Texture)
518 Вызывает SlowTask.EnterProgressFrame()
519 Вызывает FindAllTexturesAndMaterials(Materials, Functions, Textures)
```

<a id="sym-1146781"></a>

## FVirtualTextureConversionWorker::DoConvert

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 522 · function

```
void FVirtualTextureConversionWorker::DoConvert()
```

AST · строки 522–739

```
524 Объявляет — const bool bVirtualTextureEnable = !bConvertBackward;
526 Объявляет — FScopedSlowTask SlowTask(2.0f, LOCTEXT("ConvertToVT_Progress_ConvertingTexturesAndMaterials", "Converting textures and materials..."));
527 Вызывает SlowTask.MakeDialog()
529 Объявляет — TMap<UTexture2D*, UTexture2D*> EngineTextureToCopyMap;
531 Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Beginning conversion...")
532 Вызывает SlowTask.EnterProgressFrame()
534 Объявляет — FScopedSlowTask TextureTask(static_cast<float>(Textures.Num()), LOCTEXT("ConvertToVT_Progress_TextureTask", "Updating textures..."));
536 Перебор — for (UTexture2D *Tex : Textures)
538   Объявляет — UTexture2D* TextureToUpdate = Tex;
539   Если (TextureToUpdate->GetPathName().StartsWith(TEXT("/Engine/")) && TextureToUpdate->GetPackage() != GetTransientPackage())
543     Объявляет — ObjectTools::FPackageGroupName PGN;
544     Записывает в PGN.GroupName значение TEXT("")
545     Записывает в PGN.ObjectName значение Tex->GetName().Append(TEXT("_VT"))
546     Записывает в PGN.PackageName значение TEXT("/Game/Textures/")
547     Вызывает PGN.PackageName.Append(PGN.ObjectName)
549     Объявляет — UPackage* ExistingPackage = FindPackage(NULL, *PGN.PackageName);
550     Объявляет — UTexture2D* DuplicateTexture = nullptr;
551     Если (ExistingPackage)
553       Объявляет — UObject* DuplicateObject = StaticFindObject(UTexture2D::StaticClass(), ExistingPackage, *PGN.ObjectName);
554       Если (DuplicateObject)
556         Записывает в DuplicateTexture значение CastChecked<UTexture2D>(DuplicateObject)
560     Если (!DuplicateTexture || DuplicateTexture->VirtualTextureStreaming != bVirtualTextureEnable)
563       Объявляет — TSet<UPackage*> ObjectsUserRefusedToFullyLoad;
564       Объявляет — UObject* DuplicateObject = ObjectTools::DuplicateSingleObject(Tex, PGN, ObjectsUserRefusedToFullyLoad, false);
565       Если (DuplicateObject)
567         Записывает в DuplicateTexture значение CastChecked<UTexture2D>(DuplicateObject)
571     Записывает в TextureToUpdate значение DuplicateTexture
572     Вызывает EngineTextureToCopyMap.Add(Tex, TextureToUpdate)
573     Если (!TextureToUpdate)
575       Вызывает UE_LOGF(LogVirtualTextureConversion, Warning, "Failed to duplicate engine texture %ls", *Tex->GetPathName())
579   Если (TextureToUpdate)
581     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Texture %ls", *TextureToUpdate->GetName())
582     Вызывает TextureTask.EnterProgressFrame()
584     Если (TextureToUpdate->VirtualTextureStreaming != bVirtualTextureEnable)
586       Вызывает TextureToUpdate->PreEditChange(nullptr)
587       Записывает в TextureToUpdate->VirtualTextureStreaming значение bVirtualTextureEnable
588       Вызывает TextureToUpdate->PostEditChange()
594 Вызывает SlowTask.EnterProgressFrame()
596 Объявляет — FScopedSlowTask MaterialTask(static_cast<float>((Materials.Num() + Functions.Num()) * 2), LOCTEXT("ConvertToVT_Progress_MaterialTask", "Updating materials..."));
598 Объявляет — TArray<UMaterial*> ModifiedMaterials;
599 Вызывает ModifiedMaterials.Reserve(Materials.Num())
600 Объявляет — TArray<UMaterialFunctionInterface*> ModifiedMaterialFunctions;
601 Вызывает ModifiedMaterialFunctions.Reserve(Functions.Num())
603 Перебор — for (UMaterial *Mat : Materials)
605   Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Material %ls", *Mat->GetName())
607   Вызывает MaterialTask.EnterProgressFrame()
609   Объявляет — bool MatModified = false;
610   Перебор — for (UMaterialExpression *Expr : Mat->GetExpressions())
612     Объявляет — UMaterialExpressionTextureBase *TexExpr = Cast<UMaterialExpressionTextureBase>(Expr);
613     Если (TexExpr)
615       Если (Textures.Contains(TexExpr->Texture))
617         Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Adjusting sampler %ls.", *TexExpr->GetName())
618         Объявляет — UTexture2D** FoundTextureCopy = EngineTextureToCopyMap.Find(CastChecked<UTexture2D>(TexExpr->Texture));
619         Объявляет — UTexture2D* TextureCopy = nullptr;
620         Объявляет — bool bShouldUpdateMaterial = true;
621         Если (FoundTextureCopy)
623           Записывает в TextureCopy значение *FoundTextureCopy
624           Если (TextureCopy)
626             Записывает в TexExpr->Texture значение TextureCopy
628           Иначе
632             Записывает в bShouldUpdateMaterial значение false
636         Объявляет — auto OldType = TexExpr->SamplerType;
637         Если (bShouldUpdateMaterial)
639           Вызывает TexExpr->AutoSetSampleType()
641         Если (TextureCopy != nullptr || OldType != TexExpr->SamplerType)
643           Вызывает TexExpr->Modify()
644           Записывает в MatModified значение true
650   Если (MatModified)
652     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Material %ls added to update list.", *Mat->GetName())
653     Вызывает ModifiedMaterials.Add(Mat)
655   Иначе
657     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Material %ls was not modified, skipping.", *Mat->GetName())
661 Вызывает UMaterialEditingLibrary::RecompileMaterials(ModifiedMaterials, UMaterialEditingLibrary::FOnItemComplete::CreateLambda([&MaterialTask]() { MaterialTask.EnterProgressFrame(); }))
663 Перебор — for (UMaterialFunctionInterface *Func : Functions)
665   Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Function %ls", *Func->GetName())
667   Вызывает MaterialTask.EnterProgressFrame()
669   Объявляет — bool FuncModified = false;
670   Перебор — for (const TObjectPtr<UMaterialExpression>& Expr : Func->GetExpressions())
672     Объявляет — UMaterialExpressionTextureBase *TexExpr = Cast<UMaterialExpressionTextureBase>(Expr);
673     Если (TexExpr)
675       Если (Textures.Contains(TexExpr->Texture))
677         Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Adjusting sampler %ls.", *TexExpr->GetName())
678         Объявляет — UTexture2D** FoundTextureCopy = EngineTextureToCopyMap.Find(CastChecked<UTexture2D>(TexExpr->Texture));
679         Объявляет — UTexture2D* TextureCopy = nullptr;
680         Объявляет — bool bShouldUpdateMaterial = true;
681         Если (FoundTextureCopy)
683           Записывает в TextureCopy значение *FoundTextureCopy
684           Если (TextureCopy)
686             Записывает в TexExpr->Texture значение TextureCopy
688           Иначе
692             Записывает в bShouldUpdateMaterial значение false
696         Объявляет — auto OldType = TexExpr->SamplerType;
697         Если (bShouldUpdateMaterial)
699           Вызывает TexExpr->AutoSetSampleType()
701         Если (TextureCopy != nullptr || TexExpr->SamplerType != OldType)
703           Вызывает TexExpr->Modify()
704           Записывает в FuncModified значение true
710   Если (FuncModified)
712     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Function %ls added to update list.", *Func->GetName())
713     Вызывает ModifiedMaterialFunctions.Add(Func)
715   Иначе
717     Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Function %ls was not modified, skipping.", *Func->GetName())
721 Вызывает UMaterialEditingLibrary::UpdateMaterialFunctions(ModifiedMaterialFunctions, UMaterialEditingLibrary::FOnItemComplete::CreateLambda([&MaterialTask]() { MaterialTask.EnterProgressFrame(); }))
724 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
725 Перебор — for (UMaterial* Mat : ModifiedMaterials)
727   Если (IAssetEditorInstance* FoundAssetEditor = AssetEditorSubsystem->FindEditorForAsset(Mat, false))
729     Объявляет — IMaterialEditor* MaterialEditor = static_cast<IMaterialEditor*>(FoundAssetEditor);
730     Вызывает MaterialEditor->ForceRefreshExpressionPreviews()
735 Вызывает UE_LOGF(LogVirtualTextureConversion, Display, "Broadcasting to editor.")
736 Вызывает FEditorDelegates::RefreshEditor.Broadcast()
737 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1146782"></a>

## FVirtualTextureConversionWorker::DoConvert::__anon2a3c89d50102

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 661 · function

```
FVirtualTextureConversionWorker::DoConvert::__anon2a3c89d50102()
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [&MaterialTask]
661 Вызывает MaterialTask.EnterProgressFrame()
```

<a id="sym-1146783"></a>

## FVirtualTextureConversionWorker::DoConvert::__anon2a3c89d50202

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.cpp, строка 721 · function

```
FVirtualTextureConversionWorker::DoConvert::__anon2a3c89d50202()
```

Лямбда AST · строки 721–721

```
721 Захват лямбды — [&MaterialTask]
721 Вызывает MaterialTask.EnterProgressFrame()
```

<a id="sym-1146784"></a>

## FVirtualTextureConversionWorker::FVirtualTextureConversionWorker

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 20 · function

```
FVirtualTextureConversionWorker::FVirtualTextureConversionWorker(bool bInConvertBackward=false)
```

AST · строки 20–20

```
20 Инициализирует — : bConvertBackward(bInConvertBackward)
20 Пустое тело функции.
```

<a id="sym-1146785"></a>

## FVirtualTextureConversionWorker::FAuditTrail::FAuditTrail

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 36 · function

```
FVirtualTextureConversionWorker::FAuditTrail::FAuditTrail(UObject * SetObject,const FString & SetString)
```

AST · строки 36–36

```
36 Инициализирует — : Destination(SetObject), PathDescription(SetString)
36 Пустое тело функции.
```

<a id="sym-1146786"></a>

## FVirtualTextureConversionWorker::SetConversionDirection

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 43 · function

```
void FVirtualTextureConversionWorker::SetConversionDirection(bool bInConvertBackward)
```

Выполняет присваивание bConvertBackward из bInConvertBackward. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bConvertBackward значение bInConvertBackward
```

<a id="sym-1146787"></a>

## FVirtualTextureConversionWorker::FilterList

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 45 · prototype

```
void FVirtualTextureConversionWorker::FilterList(int32 SizeThreshold)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146780)

<a id="sym-1146788"></a>

## FVirtualTextureConversionWorker::DoConvert

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 48 · prototype

```
void FVirtualTextureConversionWorker::DoConvert()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146781)

Комментарий исходника

```
Based on the filtered lists do the actual VT conversion
```

<a id="sym-1146789"></a>

## FVirtualTextureConversionWorker::AddReferencedObjects

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 50 · prototype

```
void FVirtualTextureConversionWorker::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146777)

<a id="sym-1146790"></a>

## FVirtualTextureConversionWorker::GetReferencerName

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 51 · function

```
FString FVirtualTextureConversionWorker::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FVTConversionWorker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает TEXT("FVTConversionWorker")
```

<a id="sym-1146791"></a>

## FVirtualTextureConversionWorker::FindAllTexturesAndMaterials_Iteration

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 57 · prototype

```
void FVirtualTextureConversionWorker::FindAllTexturesAndMaterials_Iteration(TSet<UMaterial * > & InAffectedMaterials,TSet<UMaterialFunctionInterface * > & InAffectedFunctions,TSet<UTexture2D * > & InAffectedTextures,TSet<TObjectPtr<UTexture2D>> & InInvalidTextures,FScopedSlowTask & Task)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146778)

<a id="sym-1146792"></a>

## FVirtualTextureConversionWorker::FindAllTexturesAndMaterials

Source/Editor/VirtualTexturingEditor/Private/VirtualTextureConversionWorker.h, строка 63 · prototype

```
void FVirtualTextureConversionWorker::FindAllTexturesAndMaterials(TArray<TObjectPtr<UMaterial>> & OutAffectedMaterials,TArray<TObjectPtr<UMaterialFunctionInterface>> & OutAffectedFunctions,TArray<TObjectPtr<UTexture2D>> & OutAffectedTextures)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146779)

<a id="sym-1146793"></a>

## FVirtualTexturingEditorModule::StartupModule

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 29 · prototype

```
void FVirtualTexturingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146806)

Комментарий исходника

```
~ Begin IModuleInterface Interface.
```

<a id="sym-1146794"></a>

## FVirtualTexturingEditorModule::ShutdownModule

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 30 · prototype

```
void FVirtualTexturingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146807)

<a id="sym-1146795"></a>

## FVirtualTexturingEditorModule::SupportsDynamicReloading

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 31 · prototype

```
bool FVirtualTexturingEditorModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146808)

<a id="sym-1146796"></a>

## FVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 36 · prototype

```
bool FVirtualTexturingEditorModule::HasStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146810)

Комментарий исходника

```
~ Begin IVirtualTexturingEditorModule Interface.
```

<a id="sym-1146797"></a>

## FVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 37 · prototype

```
bool FVirtualTexturingEditorModule::HasStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146811)

<a id="sym-1146798"></a>

## FVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 39 · prototype

```
bool FVirtualTexturingEditorModule::BuildStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146812)

<a id="sym-1146799"></a>

## FVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 40 · prototype

```
bool FVirtualTexturingEditorModule::BuildStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146813)

<a id="sym-1146800"></a>

## FVirtualTexturingEditorModule::BuildAllStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 41 · prototype

```
FBuildAllStreamedMipsResult FVirtualTexturingEditorModule::BuildAllStreamedMips(const FBuildAllStreamedMipsParams & InParams) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146814)

<a id="sym-1146801"></a>

## FVirtualTexturingEditorModule::ConvertVirtualTextures

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 42 · prototype

```
void FVirtualTexturingEditorModule::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146815)

<a id="sym-1146802"></a>

## FVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 43 · prototype

```
void FVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146816)

<a id="sym-1146803"></a>

## FVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 44 · prototype

```
TArray<URuntimeVirtualTextureComponent * > FVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146817)

<a id="sym-1146804"></a>

## FVirtualTexturingEditorModule::OnPlacementModeRefresh

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 48 · prototype

```
void FVirtualTexturingEditorModule::OnPlacementModeRefresh(FName CategoryName)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146809)

<a id="sym-1146805"></a>

## IMPLEMENT_MODULE

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FVirtualTexturingEditorModule,VirtualTexturingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1146806"></a>

## FVirtualTexturingEditorModule::StartupModule

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 53 · function

```
void FVirtualTexturingEditorModule::StartupModule()
```

AST · строки 53–65

```
55 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
56 Вызывает PropertyModule.RegisterCustomClassLayout("RuntimeVirtualTexture", FOnGetDetailCustomizationInstance::CreateStatic(&FRuntimeVirtualTextureDetailsCustomization::MakeInstance))
57 Вызывает PropertyModule.RegisterCustomClassLayout("RuntimeVirtualTextureComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FRuntimeVirtualTextureComponentDetailsCustomization::MakeInstance))
59 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
60 Вызывает PlacementModeModule.OnPlacementModeCategoryRefreshed().AddRaw(this, &FVirtualTexturingEditorModule::OnPlacementModeRefresh)
62 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(URuntimeVirtualTexture::StaticClass(), URuntimeVirtualTextureThumbnailRenderer::StaticClass())
63 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UVirtualTextureBuilder::StaticClass(), UVirtualTextureBuilderThumbnailRenderer::StaticClass())
64 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UMeshPaintVirtualTexture::StaticClass(), UMeshPaintVirtualTextureThumbnailRenderer::StaticClass())
```

<a id="sym-1146807"></a>

## FVirtualTexturingEditorModule::ShutdownModule

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 67 · function

```
void FVirtualTexturingEditorModule::ShutdownModule()
```

AST · строки 67–73

```
69 Если (IPlacementModeModule::IsAvailable())
71   Вызывает IPlacementModeModule::Get().OnPlacementModeCategoryRefreshed().RemoveAll(this)
```

<a id="sym-1146808"></a>

## FVirtualTexturingEditorModule::SupportsDynamicReloading

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 75 · function

```
bool FVirtualTexturingEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-1146809"></a>

## FVirtualTexturingEditorModule::OnPlacementModeRefresh

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 80 · function

```
void FVirtualTexturingEditorModule::OnPlacementModeRefresh(FName CategoryName)
```

AST · строки 80–88

```
82 Объявляет — static FName VolumeName = FName(TEXT("Volumes"));
83 Если (CategoryName == VolumeName)
85   Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
86   Вызывает PlacementModeModule.RegisterPlaceableItem(CategoryName, MakeShareable(new FPlaceableItem(nullptr, FAssetData(ARuntimeVirtualTextureVolume::StaticClass()))))
```

<a id="sym-1146810"></a>

## FVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 91 · function

```
bool FVirtualTexturingEditorModule::HasStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

Возвращает результат RuntimeVirtualTexture::HasStreamedMips с аргументами EShadingPath::Deferred, InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает RuntimeVirtualTexture::HasStreamedMips(EShadingPath::Deferred, InComponent)
```

<a id="sym-1146811"></a>

## FVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 96 · function

```
bool FVirtualTexturingEditorModule::HasStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

Возвращает результат RuntimeVirtualTexture::HasStreamedMips с аргументами ShadingPath, InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает RuntimeVirtualTexture::HasStreamedMips(ShadingPath, InComponent)
```

<a id="sym-1146812"></a>

## FVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 102 · function

```
bool FVirtualTexturingEditorModule::BuildStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

Возвращает результат RuntimeVirtualTexture::BuildStreamedMips с аргументами EShadingPath::Deferred, InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает RuntimeVirtualTexture::BuildStreamedMips(EShadingPath::Deferred, InComponent)
```

<a id="sym-1146813"></a>

## FVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 107 · function

```
bool FVirtualTexturingEditorModule::BuildStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

Возвращает результат RuntimeVirtualTexture::BuildStreamedMips с аргументами ShadingPath, InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает RuntimeVirtualTexture::BuildStreamedMips(ShadingPath, InComponent)
```

<a id="sym-1146814"></a>

## FVirtualTexturingEditorModule::BuildAllStreamedMips

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 112 · function

```
FBuildAllStreamedMipsResult FVirtualTexturingEditorModule::BuildAllStreamedMips(const FBuildAllStreamedMipsParams & InParams) const
```

Возвращает результат RuntimeVirtualTexture::BuildAllStreamedMips с аргументами InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает RuntimeVirtualTexture::BuildAllStreamedMips(InParams)
```

<a id="sym-1146815"></a>

## FVirtualTexturingEditorModule::ConvertVirtualTextures

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 117 · function

```
void FVirtualTexturingEditorModule::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials) const
```

AST · строки 117–130

```
119 Объявляет — FVirtualTextureConversionWorker VirtualTextureConversionWorker(bConvertBackToNonVirtual);
120 Записывает в VirtualTextureConversionWorker.UserTextures значение ObjectPtrWrap(Textures)
122 Объявляет — const int32 FilterListSizeThreshold = bConvertBackToNonVirtual ? MAX_int32 : 0;
123 Вызывает VirtualTextureConversionWorker.FilterList(FilterListSizeThreshold)
124 Если (RelatedMaterials)
126   Вызывает VirtualTextureConversionWorker.Materials.Append(*RelatedMaterials)
129 Вызывает VirtualTextureConversionWorker.DoConvert()
```

<a id="sym-1146816"></a>

## FVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 132 · function

```
void FVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual) const
```

Передаёт управление SConvertToVirtualTexture::ConvertVTTexture с аргументами Textures, bConvertBackToNonVirtual. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает SConvertToVirtualTexture::ConvertVTTexture(Textures, bConvertBackToNonVirtual)
```

<a id="sym-1146817"></a>

## FVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents

Source/Editor/VirtualTexturingEditor/Private/VirtualTexturingEditorModule.cpp, строка 137 · function

```
TArray<URuntimeVirtualTextureComponent * > FVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents(UWorld * InWorld) const
```

AST · строки 137–148

```
139 Объявляет — TArray<URuntimeVirtualTextureComponent*> Components;
140 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, false, EInternalObjectFlags::Garbage); It; ++It)
142   Если (It->IsRegistered() && (It->GetWorld() == InWorld))
144     Вызывает Components.Add(*It)
147 Возвращает Components
```

<a id="sym-1146818"></a>

## RuntimeVirtualTexture::SetBounds

Source/Editor/VirtualTexturingEditor/Public/RuntimeVirtualTextureSetBounds.h, строка 12 · prototype

```
void RuntimeVirtualTexture::SetBounds(URuntimeVirtualTextureComponent * InComponent)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146705)

Комментарий исходника

```
Set the transform on a URuntimeVirtualTextureComponent so that it includes the bounds of all associated primitives in the current world.
```

<a id="sym-1146819"></a>

## IVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 34 · prototype

```
bool IVirtualTexturingEditorModule::HasStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146820"></a>

## IVirtualTexturingEditorModule::HasStreamedMips

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 39 · prototype

```
bool IVirtualTexturingEditorModule::HasStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146821"></a>

## IVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 42 · prototype

```
bool IVirtualTexturingEditorModule::BuildStreamedMips(URuntimeVirtualTextureComponent * InComponent) const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146822"></a>

## IVirtualTexturingEditorModule::BuildStreamedMips

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 51 · prototype

```
bool IVirtualTexturingEditorModule::BuildStreamedMips(EShadingPath ShadingPath,URuntimeVirtualTextureComponent * InComponent) const
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146823"></a>

## IVirtualTexturingEditorModule::BuildAllStreamedMips

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 61 · prototype

```
FBuildAllStreamedMipsResult IVirtualTexturingEditorModule::BuildAllStreamedMips(const FBuildAllStreamedMipsParams & InParams) const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146824"></a>

## IVirtualTexturingEditorModule::ConvertVirtualTextures

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 63 · prototype

```
void IVirtualTexturingEditorModule::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials) const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146825"></a>

## IVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 64 · prototype

```
void IVirtualTexturingEditorModule::ConvertVirtualTexturesWithDialog(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual) const
```

Явное объявление · строки 64–64

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146826"></a>

## IVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents

Source/Editor/VirtualTexturingEditor/Public/VirtualTexturingEditorModule.h, строка 69 · prototype

```
TArray<URuntimeVirtualTextureComponent * > IVirtualTexturingEditorModule::GatherRuntimeVirtualTextureComponents(UWorld * InWorld) const
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1146827"></a>

## UCheckForVirtualizedContentCommandlet::UCheckForVirtualizedContentCommandlet

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.cpp, строка 14 · function

```
UCheckForVirtualizedContentCommandlet::UCheckForVirtualizedContentCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1146828"></a>

## UCheckForVirtualizedContentCommandlet::Main

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.cpp, строка 19 · function

```
int32 UCheckForVirtualizedContentCommandlet::Main(const FString & Params)
```

AST · строки 19–119

```
21 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UCheckForVirtualizedContentCommandlet)
23 Объявляет — TArray<FString> Tokens;
24 Объявляет — TArray<FString> Switches;
26 Вызывает ParseCommandLine(*Params, Tokens, Switches)
28 Объявляет — bool bNoVAContentInEngine = false;
29 Объявляет — bool bNoVAContentInProject = false;
31 Объявляет — TArray<FString> DirectoriesToCheck;
33 Объявляет — bool bInputProvided = false;
35 Перебор — for (const FString& Switch : Switches)
37   Объявляет — FString InputPath;
39   Если (Switch == TEXT("CheckEngine"))
41     Записывает в bNoVAContentInEngine значение true
42     Записывает в bInputProvided значение true
44   Иначе
44     Если (Switch == TEXT("CheckProject"))
46       Записывает в bNoVAContentInProject значение true
47       Записывает в bInputProvided значение true
49     Иначе
49       Если (FParse::Value(*Switch, TEXT("CheckDir="), InputPath))
51         Вызывает InputPath.ParseIntoArray(DirectoriesToCheck, TEXT("+"), true)
52         Записывает в bInputProvided значение true
54       Иначе
54         Если (Switch == TEXT("OutputPaths"))
56           Записывает в bOutputPackageNames значение false
60 Если (bInputProvided == false)
62   Вызывает UE_LOGF(LogVirtualization, Error, "No input was provided for the commandlet. Use '-CheckEngine', '-CheckProject' or '-CheckDir=...'")
63   Возвращает 2
66 Объявляет — TArray<FString> EnginePackages;
67 Объявляет — TArray<FString> ProjectPackages;
69 Если (bNoVAContentInEngine)
71   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindEnginePackages)
77   Записывает в EnginePackages значение UE::Virtualization::FindPackagesInDirectory(FPaths::EngineDir())
80 Если (bNoVAContentInProject)
82   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindProjectPackages)
84   Записывает в ProjectPackages значение UE::Virtualization::FindPackages(UE::Virtualization::EFindPackageFlags::ExcludeEngineContent)
87 Объявляет — bool bAllContentValid = true;
89 Если (bNoVAContentInEngine)
91   Если (!TryValidateContent(TEXT("Engine"), EnginePackages))
93     Записывает в bAllContentValid значение false
97 Если (bNoVAContentInProject)
99   Если (!TryValidateContent(TEXT("Project"), ProjectPackages))
101     Записывает в bAllContentValid значение false
105 Если (!DirectoriesToCheck.IsEmpty())
107   Перебор — for (const FString& Directory : DirectoriesToCheck)
109     Если (!TryValidateDirectory(Directory))
111       Записывает в bAllContentValid значение false
116 Вызывает UE_LOGF(LogVirtualization, Display, "********************************************************************************")
118 Возвращает bAllContentValid ? 0 : 1
```

<a id="sym-1146829"></a>

## UCheckForVirtualizedContentCommandlet::FindVirtualizedPackages

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.cpp, строка 121 · function

```
TArray<FString> UCheckForVirtualizedContentCommandlet::FindVirtualizedPackages(const TArray<FString> & PackagePaths)
```

AST · строки 121–157

```
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParsePackageTrailers)
125 Объявляет — TArray<FString> VirtualizedPackages;
127 Перебор — for (const FString& Path : PackagePaths)
129   Объявляет — UE::FPackageTrailer Trailer;
130   Если (UE::FPackageTrailer::TryLoadFromFile(Path, Trailer))
132     Объявляет — const int32 NumVirtualizedPayloads = Trailer.GetNumPayloads(UE::EPayloadStorageType::Virtualized);
133     Если (NumVirtualizedPayloads > 0)
135       Объявляет — FString PackageName;
136       Если (bOutputPackageNames && FPackageName::TryConvertFilenameToLongPackageName(Path, PackageName))
138         Вызывает VirtualizedPackages.Emplace(MoveTemp(PackageName))
140       Иначе
142         Если (FPaths::IsRelative(Path))
144           Вызывает VirtualizedPackages.Add(FPaths::ConvertRelativePathToFull(Path))
146         Иначе
148           Вызывает VirtualizedPackages.Add(Path)
156 Возвращает VirtualizedPackages
```

<a id="sym-1146830"></a>

## UCheckForVirtualizedContentCommandlet::TryValidateContent

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.cpp, строка 159 · function

```
bool UCheckForVirtualizedContentCommandlet::TryValidateContent(const TCHAR * DebugName,const TArray<FString> & Packages)
```

AST · строки 159–186

```
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*WriteToString<128>("TryValidateContent - ", DebugName))
163 Вызывает check(DebugName != nullptr)
165 Вызывает UE_LOGF(LogVirtualization, Display, "********************************************************************************")
166 Вызывает UE_LOGF(LogVirtualization, Display, "Looking for virtualized payloads in %ls content...", DebugName)
167 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d %ls package(s)", Packages.Num(), DebugName)
169 Объявляет — TArray<FString> VirtualizedPackages = FindVirtualizedPackages(Packages);
171 Если (VirtualizedPackages.IsEmpty())
173   Вызывает UE_LOGF(LogVirtualization, Display, "No virtualized packages were found in %ls content", DebugName)
174   Возвращает true
176 Иначе
178   Перебор — for (FString& Path : VirtualizedPackages)
180     Вызывает UE_LOGFMT(LogVirtualization, Error, "Package {PackagePath} contains virtualized payloads", Path)
183   Вызывает UE_LOGF(LogVirtualization, Error, "Found %d virtualized package(s) in %ls content", VirtualizedPackages.Num(), DebugName)
184   Возвращает false
```

<a id="sym-1146831"></a>

## UCheckForVirtualizedContentCommandlet::TryValidateDirectory

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.cpp, строка 188 · function

```
bool UCheckForVirtualizedContentCommandlet::TryValidateDirectory(const FString & Directory)
```

AST · строки 188–230

```
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TryValidateDirectory)
192 Вызывает UE_LOGF(LogVirtualization, Display, "********************************************************************************")
193 Вызывает UE_LOGF(LogVirtualization, Display, "Searching directory '%ls' for virtualized packages...", *Directory)
195 Если (!IFileManager::Get().DirectoryExists(*Directory))
197   Вызывает UE_LOGF(LogVirtualization, Error, "Directory '%ls' could not be found!", *Directory)
198   Возвращает false
201 Объявляет — TArray<FString> DirectoryPackages;
202 Записывает в DirectoryPackages значение UE::Virtualization::FindPackagesInDirectory(Directory)
204 Если (DirectoryPackages.IsEmpty())
206   Вызывает UE_LOGF(LogVirtualization, Display, "Found no packages under '%ls'", *Directory)
207   Возвращает true
210 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d package(s) under '%ls'", DirectoryPackages.Num(), *Directory)
211 Вызывает UE_LOGF(LogVirtualization, Display, "Looking for virtualized payloads under directory...")
213 Объявляет — TArray<FString> VirtualizedPackages = FindVirtualizedPackages(DirectoryPackages);
215 Если (VirtualizedPackages.IsEmpty())
217   Вызывает UE_LOGF(LogVirtualization, Display, "No virtualized packages were found under '%ls'", *Directory)
219 Иначе
221   Перебор — for (FString& Path : VirtualizedPackages)
223     Вызывает UE_LOGFMT(LogVirtualization, Error, "Package {PackagePath} contains virtualized payloads", Path)
226   Вызывает UE_LOGF(LogVirtualization, Error, "Found %d virtualized package(s) under '%ls'", VirtualizedPackages.Num(), *Directory)
229 Возвращает true
```

<a id="sym-1146832"></a>

## UCheckForVirtualizedContentCommandlet::Main

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.h, строка 41 · prototype

```
int32 UCheckForVirtualizedContentCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146828)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146833"></a>

## UCheckForVirtualizedContentCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.h, строка 44 · prototype

```
int32 UCheckForVirtualizedContentCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146834"></a>

## UCheckForVirtualizedContentCommandlet::FindVirtualizedPackages

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.h, строка 48 · prototype

```
TArray<FString> UCheckForVirtualizedContentCommandlet::FindVirtualizedPackages(const TArray<FString> & PackagePaths)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146829)

<a id="sym-1146835"></a>

## UCheckForVirtualizedContentCommandlet::TryValidateContent

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.h, строка 50 · prototype

```
bool UCheckForVirtualizedContentCommandlet::TryValidateContent(const TCHAR * DebugName,const TArray<FString> & Packages)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146830)

<a id="sym-1146836"></a>

## UCheckForVirtualizedContentCommandlet::TryValidateDirectory

Source/Editor/VirtualizationEditor/Private/CheckForVirtualizedContentCommandlet.h, строка 51 · prototype

```
bool UCheckForVirtualizedContentCommandlet::TryValidateDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146831)

<a id="sym-1146837"></a>

## UE::Virtualization::PullPayloadsThreaded

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 20 · function

```
bool UE::Virtualization::PullPayloadsThreaded(TConstArrayView<FIoHash> PayloadIds,int32 BatchSize,const TCHAR * ProgressString,TUniqueFunction<void (const FPullRequest & Response)> && Callback)
```

AST · строки 20–96

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PullPayloadsThreaded)
24 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
26 Объявляет — std::atomic<int32> NumCompletedPayloads = 0;
28 Объявляет — const int32 NumPayloads = PayloadIds.Num();
31 Объявляет — const int32 MaxConcurrentTasks = 16;
36 Объявляет — const int32 ConcurrentTasks = FMath::Min(MaxConcurrentTasks, FTaskGraphInterface::Get().GetNumWorkerThreads() - 1);
38 Вызывает UE_LOGF(LogVirtualization, Display, "Will run up to %d pull batches concurrently", ConcurrentTasks)
40 Объявляет — FWorkQueue WorkQueue(PayloadIds, BatchSize);
42 Объявляет — UE::Tasks::FTaskEvent Event(UE_SOURCE_LOCATION);
44 Объявляет — std::atomic<int32> NumTasks = 0;
45 Объявляет — double LogTimer = FPlatformTime::Seconds();
47 Объявляет — bool bHasErrors = false;
49 Цикл с условием — while (NumTasks != 0 || !WorkQueue.IsEmpty())
51   Объявляет — int32 NumTaskAllowed = ConcurrentTasks - NumTasks;
52   Цикл с условием — while (NumTaskAllowed > 0 && !WorkQueue.IsEmpty())
54     Операция — NumTasks++
56     Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [Job = WorkQueue.GetJob(), &System, &NumCompletedPayloads, &NumTasks, &Event, &bHasErrors , &Callback]() { TArray<FPullRequest> Requests = ToRequestArray(Job); if (!System.PullData(Requests)) { bHasErrors = true; } for (const FPullRequest& Request : Requests) { Callback(Request); } NumCompletedPayloads += Requests.Num(); --NumTasks; Event.Trigger(); })
77     Операция — --NumTaskAllowed
80   Вызывает Event.Wait(FTimespan::FromSeconds(30.0))
82   Если (FPlatformTime::Seconds() - LogTimer >= 30.0)
84     Объявляет — const int32 CurrentCompletedPayloads = NumCompletedPayloads;
85     Объявляет — const float Progress = ((float)CurrentCompletedPayloads / (float)NumPayloads) * 100.0f;
87     Вызывает UE_LOGF(LogVirtualization, Display, "%ls Cached %d/%d (%.1f%%)", ProgressString != nullptr? ProgressString : TEXT("Processed"), CurrentCompletedPayloads, NumPayloads, Progress)
91     Записывает в LogTimer значение FPlatformTime::Seconds()
95 Возвращает !bHasErrors
```

<a id="sym-1146838"></a>

## UE::Virtualization::PullPayloadsThreaded::__anonf7c178660102

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 58 · function

```
UE::Virtualization::PullPayloadsThreaded::__anonf7c178660102()
```

Лямбда AST · строки 58–75

```
57 Захват лямбды — [Job = WorkQueue.GetJob(), &System, &NumCompletedPayloads, &NumTasks, &Event, &bHasErrors , &Callback]
59 Объявляет — TArray<FPullRequest> Requests = ToRequestArray(Job);
61 Если (!System.PullData(Requests))
63   Записывает в bHasErrors значение true
66 Перебор — for (const FPullRequest& Request : Requests)
68   Вызывает Callback(Request)
71 Обновляет NumCompletedPayloads операцией += с Requests.Num()
72 Операция — --NumTasks
74 Вызывает Event.Trigger()
```

<a id="sym-1146839"></a>

## UE::Virtualization::FindPackages

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 98 · function

```
TArray<FString> UE::Virtualization::FindPackages(EFindPackageFlags Flags)
```

AST · строки 98–144

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindPackages)
102 Вызывает UE_LOGF(LogVirtualization, Display, "Searching for packages under the current project...")
104 Объявляет — TArray<FString> PackagePaths;
106 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
111 Объявляет — const bool bSynchronousSearch = false;
112 Вызывает AssetRegistry.Get().SearchAllAssets(bSynchronousSearch)
113 Вызывает AssetRegistry.Get().WaitForCompletion()
115 Объявляет — const FString EnginePath = FPaths::EngineDir();
117 Объявляет — const bool bFilterEngineContent = Flags & EFindPackageFlags::ExcludeEngineContent;
119 Вызывает AssetRegistry.Get().EnumerateAllPackages([&PackagePaths, EnginePath, bFilterEngineContent](FName PackageName, const FAssetPackageData& PackageData) { if (PackageData.CookedHash.IsValid()) { return; // Skip cooked packages as they won't have a FPackageTrailer } FString RelFileName; if (PackageData.Extension != EPackageExtension::Unspecified && PackageData.Extension != EPackageExtension::Custom) { const FString Extension = LexToString(PackageData.Extension); if (FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), RelFileName, Extension)) { FString StdFileName = FPaths::CreateStandardFilename(RelFileName); // Now we have the absolute file path we can filter out engine packages if (!bFilterEngineContent || !StdFileName.StartsWith(EnginePath)) { PackagePaths.Emplace(MoveTemp(StdFileName)); } } } })
143 Возвращает PackagePaths
```

<a id="sym-1146840"></a>

## UE::Virtualization::FindPackages::__anonf7c178660202

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 120 · function

```
UE::Virtualization::FindPackages::__anonf7c178660202(FName PackageName, const FAssetPackageData& PackageData)
```

Лямбда AST · строки 120–141

```
119 Захват лямбды — [&PackagePaths, EnginePath, bFilterEngineContent]
121 Если (PackageData.CookedHash.IsValid())
123   Завершает вызов без значения
126 Объявляет — FString RelFileName;
127 Если (PackageData.Extension != EPackageExtension::Unspecified && PackageData.Extension != EPackageExtension::Custom)
129   Объявляет — const FString Extension = LexToString(PackageData.Extension);
130   Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName.ToString(), RelFileName, Extension))
132     Объявляет — FString StdFileName = FPaths::CreateStandardFilename(RelFileName);
135     Если (!bFilterEngineContent || !StdFileName.StartsWith(EnginePath))
137       Вызывает PackagePaths.Emplace(MoveTemp(StdFileName))
```

<a id="sym-1146841"></a>

## UE::Virtualization::FindPackagesInDirectory

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 146 · function

```
TArray<FString> UE::Virtualization::FindPackagesInDirectory(const FString & DirectoryToSearch)
```

AST · строки 146–162

```
148 Вызывает UE_LOGF(LogVirtualization, Display, "Searching for packages under '%ls'...", *DirectoryToSearch)
150 Объявляет — TArray<FString> FilesInPackageFolder;
151 Вызывает FPackageName::FindPackagesInDirectory(FilesInPackageFolder, DirectoryToSearch)
153 Объявляет — TArray<FString> PackageNames;
154 Вызывает PackageNames.Reserve(FilesInPackageFolder.Num())
156 Перебор — for (const FString& BasePath : FilesInPackageFolder)
158   Вызывает PackageNames.Add(FPaths::CreateStandardFilename(BasePath))
161 Возвращает PackageNames
```

<a id="sym-1146842"></a>

## UE::Virtualization::DiscoverPackages

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 164 · function

```
TArray<FString> UE::Virtualization::DiscoverPackages(const FString & CmdlineParams,EFindPackageFlags Flags)
```

AST · строки 164–186

```
166 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DiscoverPackages)
168 Объявляет — FString PackageDirectories;
169 Если (FParse::Value(*CmdlineParams, TEXT("PackageDir="), PackageDirectories) || FParse::Value(*CmdlineParams, TEXT("PackageFolder="), PackageDirectories))
171   Объявляет — TArray<FString> Packages;
173   Вызывает UE::String::ParseTokensMultiple(PackageDirectories, TConstArrayView<TCHAR>({ '+', ',' }), [&Packages](FStringView PackageDirectory) { TArray<FString> FoundPackages = FindPackagesInDirectory(FString(PackageDirectory)); Packages.Append(FoundPackages); }, UE::String::EParseTokensOptions::Trim | UE::String::EParseTokensOptions::SkipEmpty)
180   Возвращает Packages
182 Иначе
184   Возвращает FindPackages(Flags)
```

<a id="sym-1146843"></a>

## UE::Virtualization::DiscoverPackages::__anonf7c178660302

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 175 · function

```
UE::Virtualization::DiscoverPackages::__anonf7c178660302(FStringView PackageDirectory)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [&Packages]
176 Объявляет — TArray<FString> FoundPackages = FindPackagesInDirectory(FString(PackageDirectory));
177 Вызывает Packages.Append(FoundPackages)
```

<a id="sym-1146844"></a>

## UE::Virtualization::FindVirtualizedPayloads

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 188 · function

```
TArray<FIoHash> UE::Virtualization::FindVirtualizedPayloads(const TArray<FString> & PackagePaths)
```

AST · строки 188–217

```
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindVirtualizedPayloads)
194 Объявляет — TArray<TSet<FIoHash>> PayloadsPerTask;
196 Вызывает ParallelForWithTaskContext(PayloadsPerTask, PackagePaths.Num(), [&PackagePaths](TSet<FIoHash>& Context, int32 Index) { const FString& PackageName = PackagePaths[Index]; UE::FPackageTrailer Trailer; if (UE::FPackageTrailer::TryLoadFromFile(PackageName, Trailer)) { TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized); Context.Append(VirtualizedPayloads); } })
210 Объявляет — TSet<FIoHash> AllPayloads;
211 Перебор — for (const TSet<FIoHash>& Payloads : PayloadsPerTask)
213   Вызывает AllPayloads.Append(Payloads)
216 Возвращает AllPayloads.Array()
```

<a id="sym-1146845"></a>

## UE::Virtualization::FindVirtualizedPayloads::__anonf7c178660402

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 198 · function

```
UE::Virtualization::FindVirtualizedPayloads::__anonf7c178660402(TSet<FIoHash>& Context, int32 Index)
```

Лямбда AST · строки 198–207

```
197 Захват лямбды — [&PackagePaths]
199 Объявляет — const FString& PackageName = PackagePaths[Index];
201 Объявляет — UE::FPackageTrailer Trailer;
202 Если (UE::FPackageTrailer::TryLoadFromFile(PackageName, Trailer))
204   Объявляет — TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized);
205   Вызывает Context.Append(VirtualizedPayloads)
```

<a id="sym-1146846"></a>

## UE::Virtualization::FindVirtualizedPayloadsAndTrailers

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 219 · function

```
void UE::Virtualization::FindVirtualizedPayloadsAndTrailers(const TArray<FString> & PackagePaths,TMap<FString,UE::FPackageTrailer> & OutPackages,TSet<FIoHash> & OutPayloads)
```

AST · строки 219–253

```
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindVirtualizedPayloadsAndTrailers)
223 Операция — struct FTaskContext { TMap<FString, UE::FPackageTrailer> Packages; TSet<FIoHash> Payloads; }
229 Объявляет — TArray<FTaskContext> TaskContext;
231 Вызывает ParallelForWithTaskContext(TaskContext, PackagePaths.Num(), [&PackagePaths](FTaskContext& Context, int32 Index) { const FString& PackageName = PackagePaths[Index]; UE::FPackageTrailer Trailer; if (UE::FPackageTrailer::TryLoadFromFile(PackageName, Trailer)) { const TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized); if (!VirtualizedPayloads.IsEmpty()) { Context.Packages.Emplace(PackageName, MoveTemp(Trailer)); Context.Payloads.Append(VirtualizedPayloads); } } })
248 Перебор — for (const FTaskContext& Context : TaskContext)
250   Вызывает OutPackages.Append(Context.Packages)
251   Вызывает OutPayloads.Append(Context.Payloads)
```

<a id="sym-1146847"></a>

## UE::Virtualization::FindVirtualizedPayloadsAndTrailers::__anonf7c178660502

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 233 · function

```
UE::Virtualization::FindVirtualizedPayloadsAndTrailers::__anonf7c178660502(FTaskContext& Context, int32 Index)
```

Лямбда AST · строки 233–246

```
232 Захват лямбды — [&PackagePaths]
234 Объявляет — const FString& PackageName = PackagePaths[Index];
236 Объявляет — UE::FPackageTrailer Trailer;
237 Если (UE::FPackageTrailer::TryLoadFromFile(PackageName, Trailer))
239   Объявляет — const TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized);
240   Если (!VirtualizedPayloads.IsEmpty())
242     Вызывает Context.Packages.Emplace(PackageName, MoveTemp(Trailer))
243     Вызывает Context.Payloads.Append(VirtualizedPayloads)
```

<a id="sym-1146848"></a>

## UE::Virtualization::ToRequestArray

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 255 · function

```
TArray<FPullRequest> UE::Virtualization::ToRequestArray(TConstArrayView<FIoHash> IdentifierArray)
```

AST · строки 255–266

```
257 Объявляет — TArray<FPullRequest> Requests;
258 Вызывает Requests.Reserve(IdentifierArray.Num())
260 Перебор — for (const FIoHash& Id : IdentifierArray)
262   Вызывает Requests.Emplace(FPullRequest(Id))
265 Возвращает Requests
```

<a id="sym-1146849"></a>

## UE::Virtualization::FWorkQueue::FWorkQueue

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 268 · function

```
UE::Virtualization::FWorkQueue::FWorkQueue(const TConstArrayView<FIoHash> InWork,int32 JobSize)
```

AST · строки 268–272

```
269 Инициализирует — : Work(InWork)
271 Вызывает CreateJobs(JobSize)
```

<a id="sym-1146850"></a>

## UE::Virtualization::FWorkQueue::FWorkQueue

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 274 · function

```
UE::Virtualization::FWorkQueue::FWorkQueue(TArray<FIoHash> && InWork,int32 JobSize)
```

AST · строки 274–278

```
275 Инициализирует — : Work(InWork)
277 Вызывает CreateJobs(JobSize)
```

<a id="sym-1146851"></a>

## UE::Virtualization::FWorkQueue::CreateJobs

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 280 · function

```
void UE::Virtualization::FWorkQueue::CreateJobs(int32 JobSize)
```

AST · строки 280–293

```
282 Объявляет — const int32 NumJobs = FMath::DivideAndRoundUp<int32>(Work.Num(), JobSize);
283 Вызывает Jobs.Reserve(NumJobs)
285 Цикл — for (int32 JobIndex = 0; JobIndex < NumJobs; ++JobIndex)
287   Объявляет — const int32 JobStart = JobIndex * JobSize;
288   Объявляет — const int32 JobEnd = FMath::Min((JobIndex + 1) * JobSize, Work.Num());
290   Объявляет — FJob Job = MakeArrayView(&Work[JobStart], JobEnd - JobStart);
291   Вызывает Jobs.Add(Job)
```

<a id="sym-1146852"></a>

## UE::Virtualization::FWorkQueue::GetJob

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 295 · function

```
FWorkQueue::FJob UE::Virtualization::FWorkQueue::GetJob()
```

AST · строки 295–305

```
297 Если (!Jobs.IsEmpty())
299   Возвращает Jobs.Pop(EAllowShrinking::No)
301 Иначе
303   Возвращает FJob()
```

<a id="sym-1146853"></a>

## UE::Virtualization::FWorkQueue::IsEmpty

Source/Editor/VirtualizationEditor/Private/CommandletUtils.cpp, строка 307 · function

```
bool UE::Virtualization::FWorkQueue::IsEmpty() const
```

Возвращает результат Jobs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Jobs.IsEmpty()
```

<a id="sym-1146854"></a>

## UE::Virtualization::PullPayloadsThreaded

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 29 · prototype

```
bool UE::Virtualization::PullPayloadsThreaded(TConstArrayView<FIoHash> PayloadIds,int32 BatchSize,const TCHAR * ProgressString,TUniqueFunction<void (const UE::Virtualization::FPullRequest & Response)> && Callback)
```

Комментарий исходника

```
Utility to pull payloads in batches from many threads at once which can be much faster than pulling from a single thread
in a single batch. The provided callback will be invoked each time that a request is completed.
Every 30 seconds an update will be printed to the log showing how many payloads have been processed so that the user does
not think that the process has stalled.

@param PayloadIds		The payloads that should be pulled
@param BatchSize			The max number of payload ids that should be in each batch
@param ProgressString	An optional string to be printed as part of the status shown every 30 seconds, can be nullptr.
@param Callback			Called on every request once it has been processed.

@ return True if all requests succeeded, false if there were failures.
```

<a id="sym-1146855"></a>

## UE::Virtualization::FindPackages

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 43 · prototype

```
TArray<FString> UE::Virtualization::FindPackages(EFindPackageFlags Flags)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146839)

Комментарий исходника

```
Parse all of the active mount points for the current project and returns the
packages found.
```

<a id="sym-1146856"></a>

## UE::Virtualization::FindPackagesInDirectory

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 46 · prototype

```
TArray<FString> UE::Virtualization::FindPackagesInDirectory(const FString & DirectoryToSearch)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146841)

Комментарий исходника

```
Finds all of the packages under a given directory including its subdirectories
```

<a id="sym-1146857"></a>

## UE::Virtualization::DiscoverPackages

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 59 · prototype

```
TArray<FString> UE::Virtualization::DiscoverPackages(const FString & CmdlineParams,EFindPackageFlags Flags)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146842)

Комментарий исходника

```
Finds all of the packages under a the directory given by the provided command line.
If no commandline switch can be found then the function will return all available 
packages.
Valid commandline switches:
'-PackageDir=...'
'-PackageFolder=...'

@param CmdlineParams A string containing the command line
@return An array with the file path for each package found
```

<a id="sym-1146858"></a>

## UE::Virtualization::FindVirtualizedPayloads

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 62 · prototype

```
TArray<FIoHash> UE::Virtualization::FindVirtualizedPayloads(const TArray<FString> & PackageNames)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146844)

Комментарий исходника

```
Returns a combined list of unique virtualized payload ids from the given list of packages
```

<a id="sym-1146859"></a>

## UE::Virtualization::FindVirtualizedPayloadsAndTrailers

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 73 · prototype

```
void UE::Virtualization::FindVirtualizedPayloadsAndTrailers(const TArray<FString> & PackagePaths,TMap<FString,UE::FPackageTrailer> & OutPackages,TSet<FIoHash> & OutPayloads)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146846)

Комментарий исходника

```
Load and parse the package trailers for the given packages. We return a map of all of the packages that contain
virtualized payloads and a unique set of all the virtualized payloads referenced. Note that packages can reference
the same payload if they re-use assets.

@param PackagePaths	A list of packages to check
@param OutPackages	A map of package paths to package trailers
@param OutPayloads	A unique set of all the virtualized payloads referenced by the packages
```

<a id="sym-1146860"></a>

## UE::Virtualization::ToRequestArray

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 76 · prototype

```
TArray<FPullRequest> UE::Virtualization::ToRequestArray(TConstArrayView<FIoHash> IdentifierArray)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146848)

Комментарий исходника

```
Utility to turn an array of FIoHash into an array of FPullRequest
```

<a id="sym-1146861"></a>

## UE::Virtualization::FWorkQueue::FWorkQueue

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 96 · prototype

```
UE::Virtualization::FWorkQueue::FWorkQueue(TConstArrayView<FIoHash> InWork,int32 JobSize)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146849)

<a id="sym-1146862"></a>

## UE::Virtualization::FWorkQueue::FWorkQueue

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 97 · prototype

```
UE::Virtualization::FWorkQueue::FWorkQueue(TArray<FIoHash> && InWork,int32 JobSize)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146850)

<a id="sym-1146863"></a>

## UE::Virtualization::FWorkQueue::~FWorkQueue

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 98 · prototype

```
UE::Virtualization::FWorkQueue::~FWorkQueue()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1146864"></a>

## UE::Virtualization::FWorkQueue::GetJob

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 106 · prototype

```
FJob UE::Virtualization::FWorkQueue::GetJob()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146852)

Комментарий исходника

```
Returns a FJob containing FIoHashes to be processed. 
If there is no more work to be done then empty jobs will be returned 

NOTE: That FJob is only valid for the lifespan of the FWorkQueue
```

<a id="sym-1146865"></a>

## UE::Virtualization::FWorkQueue::IsEmpty

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 109 · prototype

```
bool UE::Virtualization::FWorkQueue::IsEmpty() const
```

[Разбор связанной реализации](symbols-1147.md#sym-1146853)

Комментарий исходника

```
Returns true if there is no more work to done
```

<a id="sym-1146866"></a>

## UE::Virtualization::FWorkQueue::CreateJobs

Source/Editor/VirtualizationEditor/Private/CommandletUtils.h, строка 113 · prototype

```
void UE::Virtualization::FWorkQueue::CreateJobs(int32 JobSize)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146851)

<a id="sym-1146867"></a>

## UE::Virtualization::LogPackageTrailerLoadingError

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.cpp, строка 14 · function

```
void UE::Virtualization::LogPackageTrailerLoadingError(FArchive * Ar,const TCHAR * DebugName)
```

AST · строки 14–45

```
16 Если (Ar == nullptr)
18   Вызывает UE_LOGF(LogVirtualization, Error, "Could not find the package file: '%ls'", DebugName)
19   Завершает вызов без значения
22 Объявляет — FPackageFileSummary Summary;
23 Операция — *Ar << Summary
25 Если (Ar->IsError())
27   Вызывает UE_LOGF(LogVirtualization, Error, "Could not find load the package summary from disk: '%ls'", DebugName)
28   Завершает вызов без значения
31 Если (Summary.Tag != PACKAGE_FILE_TAG)
33   Вызывает UE_LOGF(LogVirtualization, Error, "Package summary seems to be corrupted: '%ls'", DebugName)
34   Завершает вызов без значения
37 Объявляет — int32 PackageVersion = Summary.GetFileVersionUE().ToValue();
38 Если (PackageVersion >= (int32)EUnrealEngineObjectUE5Version::PAYLOAD_TOC)
40   Вызывает UE_LOGF(LogVirtualization, Error, "Package trailer is missing from the package file: '%ls'", DebugName)
41   Завершает вызов без значения
44 Вызывает UE_LOGF(LogVirtualization, Error, "Package is tool old (version %d) to have a package trailer (version %d): '%ls'", PackageVersion, int(EUnrealEngineObjectUE5Version::PAYLOAD_TOC), DebugName)
```

<a id="sym-1146868"></a>

## UE::Virtualization::LogPackageTrailerLoadingError

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.cpp, строка 47 · function

```
void UE::Virtualization::LogPackageTrailerLoadingError(const FPackagePath & Path)
```

AST · строки 47–53

```
49 Объявляет — const FString DebugName = Path.GetPackageName();
50 Объявляет — TUniquePtr<FArchive> PackageAr = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, DebugName);
52 Вызывает LogPackageTrailerLoadingError(PackageAr.Get(), *DebugName)
```

<a id="sym-1146869"></a>

## UE::Virtualization::LogPackageTrailerLoadingError

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.cpp, строка 55 · function

```
void UE::Virtualization::LogPackageTrailerLoadingError(const FString & Path)
```

AST · строки 55–60

```
57 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileReader(*Path));
59 Вызывает LogPackageTrailerLoadingError(PackageAr.Get(), *Path)
```

<a id="sym-1146870"></a>

## UE::Virtualization::LoadPackageTrailerFromArgs

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.cpp, строка 62 · function

```
TArray<TPair<FString,UE::FPackageTrailer>> UE::Virtualization::LoadPackageTrailerFromArgs(const TArray<FString> & Args)
```

AST · строки 62–112

```
64 Объявляет — TArray<TPair<FString, UE::FPackageTrailer>> Packages;
65 Вызывает Packages.Reserve(Args.Num())
67 Перебор — for (const FString& Arg : Args)
69   Объявляет — FString PathString;
71   Если (FPackageName::ParseExportTextPath(Arg, nullptr /*OutClassName*/, &PathString))
73     Записывает в PathString значение FPackageName::ObjectPathToPackageName(PathString)
75   Иначе
77     Записывает в PathString значение Arg
80   Объявляет — FPackageTrailer Trailer;
82   Объявляет — FPackagePath Path;
83   Если (FPackagePath::TryFromMountedName(PathString, Path))
85     Если (!FPackageTrailer::TryLoadFromPackage(Path, Trailer))
87       Вызывает LogPackageTrailerLoadingError(Path)
88       Переходит к следующей итерации — continue;
91   Иначе
91     Если (IFileManager::Get().FileExists(*PathString))
96       Если (!FPackageTrailer::TryLoadFromFile(PathString, Trailer))
98         Вызывает LogPackageTrailerLoadingError(PathString)
99         Переходит к следующей итерации — continue;
102     Иначе
104       Вызывает UE_LOGF(LogVirtualization, Error, "Arg '%ls' could not be converted to a valid package path", *Arg)
105       Переходит к следующей итерации — continue;
108   Вызывает Packages.Add({ MoveTemp(PathString) , MoveTemp(Trailer) })
111 Возвращает Packages
```

<a id="sym-1146871"></a>

## UE::Virtualization::LoadPackageTrailerFromArgs

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.h, строка 14 · prototype

```
TArray<TPair<FString,UE::FPackageTrailer>> UE::Virtualization::LoadPackageTrailerFromArgs(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146870)

<a id="sym-1146872"></a>

## UE::Virtualization::LogPackageTrailerLoadingError

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.h, строка 16 · prototype

```
void UE::Virtualization::LogPackageTrailerLoadingError(const FPackagePath & Path)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146868)

<a id="sym-1146873"></a>

## UE::Virtualization::LogPackageTrailerLoadingError

Source/Editor/VirtualizationEditor/Private/ConsoleCommandUtils.h, строка 17 · prototype

```
void UE::Virtualization::LogPackageTrailerLoadingError(const FString & Path)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146869)

<a id="sym-1146874"></a>

## UE::Virtualization::BytesToString

Source/Editor/VirtualizationEditor/Private/DumpPackagePayloadInfoCommand.cpp, строка 22 · function

```
FString UE::Virtualization::BytesToString(int64 SizeInBytes)
```

AST с фрагментами · строки 22–38

```
24 Если (SizeInBytes < (8 *1024))
26   Возвращает FString::Printf(TEXT("%4" INT64_FMT " bytes"), SizeInBytes)
28 Иначе
28   Если (SizeInBytes < (1024 * 1024))
30     Объявляет — double SizeInKb = static_cast<double>(SizeInBytes) / (1024.0);
31     Возвращает FString::Printf(TEXT("%.2f KB"), SizeInKb)
33   Иначе
35     Объявляет — double SizeInMB = static_cast<double>(SizeInBytes) / (1024.0 * 1024.0);
36     Возвращает FString::Printf(TEXT("%.2f MB"), SizeInMB)
```

<a id="sym-1146875"></a>

## UE::Virtualization::DumpPackagePayloadInfo

Source/Editor/VirtualizationEditor/Private/DumpPackagePayloadInfoCommand.cpp, строка 47 · function

```
void UE::Virtualization::DumpPackagePayloadInfo(const TArray<FString> & Args)
```

AST · строки 47–134

```
49 Если (Args.Num() == 0)
51   Вызывает UE_LOGF(LogVirtualization, Error, "Command 'DumpPackagePayloadInfo' called without any arguments")
52   Завершает вызов без значения
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DumpPackagePayloadInfo)
56 Объявляет — FScopedSlowTask Progress(0.0f, LOCTEXT("VAFindPayloadInfo", "Finding payload info..."));
58 Перебор — for (const FString& Arg : Args)
60   Объявляет — FString PathString;
62   Если (FPackageName::ParseExportTextPath(Arg, nullptr /*OutClassName*/, &PathString))
64     Записывает в PathString значение FPackageName::ObjectPathToPackageName(PathString)
66   Иначе
68     Записывает в PathString значение Arg
71   Объявляет — FPackageTrailer Trailer;
73   Объявляет — FPackagePath Path;
74   Если (FPackagePath::TryFromMountedName(PathString, Path))
76     Если (!FPackageTrailer::TryLoadFromPackage(Path, Trailer))
78       Вызывает LogPackageTrailerLoadingError(Path)
79       Переходит к следующей итерации — continue;
82   Иначе
82     Если (IFileManager::Get().FileExists(*PathString))
87       Если (!FPackageTrailer::TryLoadFromFile(PathString, Trailer))
89         Вызывает LogPackageTrailerLoadingError(PathString)
90         Переходит к следующей итерации — continue;
93     Иначе
95       Вызывает UE_LOGF(LogVirtualization, Error, "Arg '%ls' could not be converted to a valid package path", *Arg)
96       Переходит к следующей итерации — continue;
99   Объявляет — TArray<FIoHash> LocalPayloadIds = Trailer.GetPayloads(UE::EPayloadStorageType::Local);
100   Объявляет — TArray<FIoHash> VirtualizedPayloadIds = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized);
102   Вызывает UE_LOGF(LogVirtualization, Display, "")
103   Вызывает UE_LOGF(LogVirtualization, Display, "Package: '%ls' has %d local and %d virtualized payloads", *Path.GetDebugName(), LocalPayloadIds.Num(), VirtualizedPayloadIds.Num())
105   Если (LocalPayloadIds.Num() > 0)
107     Вызывает UE_LOGF(LogVirtualization, Display, "LocalPayloads:")
108     Вызывает UE_LOGF(LogVirtualization, Display, "Index | %-40ls | SizeOnDisk | FilterReason", TEXT("PayloadIdentifier"))
109     Цикл — for (int32 Index = 0; Index < LocalPayloadIds.Num(); ++Index)
111       Объявляет — FPayloadInfo Info = Trailer.GetPayloadInfo(LocalPayloadIds[Index]);
113       Записывает в Info.FilterFlags значение UE::Virtualization::Utils::FixFilterFlags(PathString, Info.CompressedSize, Info.FilterFlags)
115       Вызывает UE_LOGF(LogVirtualization, Display, "%02d    | %ls | %-10ls | %ls", Index, *LexToString(LocalPayloadIds[Index]), *BytesToString(Info.CompressedSize), *LexToString(Info.FilterFlags))
123   Если (VirtualizedPayloadIds.Num() > 0)
125     Вызывает UE_LOGF(LogVirtualization, Display, "VirtualizedPayloads:")
126     Вызывает UE_LOGF(LogVirtualization, Display, "Index|\t%-40ls|\tFilterReason", TEXT("PayloadIdentifier"))
127     Цикл — for (int32 Index = 0; Index < VirtualizedPayloadIds.Num(); ++Index)
129       Объявляет — FPayloadInfo Info = Trailer.GetPayloadInfo(VirtualizedPayloadIds[Index]);
130       Вызывает UE_LOGF(LogVirtualization, Display, "%02d:  |\t%ls|\t%ls", Index, *LexToString(VirtualizedPayloadIds[Index]), *LexToString(Info.FilterFlags))
```

<a id="sym-1146876"></a>

## ENUM_CLASS_FLAGS

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EOutputFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1146877"></a>

## FMountPointStatistics::FilteredDetails::AddFile

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 49 · function

```
void FMountPointStatistics::FilteredDetails::AddFile(UE::Virtualization::EPayloadFilterReason Reason,uint64 FileSize)
```

AST · строки 49–67

```
51 Если (Reason == UE::Virtualization::EPayloadFilterReason::None)
53   Операция — NumFiles[0]++
54   Обновляет TotalFileSize[0] операцией += с FileSize
56 Иначе
58   Цикл — for (uint16 Index = 1; Index < UE::Virtualization::NumPayloadFilterReasons; ++Index)
60     Если (((uint16)Reason & (1 << (Index-1))) != 0)
62       Операция — NumFiles[Index]++
63       Обновляет TotalFileSize[Index] операцией += с FileSize
```

<a id="sym-1146878"></a>

## FMountPointStatistics::FilteredDetails::GetCount

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 69 · function

```
uint64 FMountPointStatistics::FilteredDetails::GetCount(uint16 FilterReasonIndex) const
```

AST · строки 69–73

```
71 Вызывает check(FilterReasonIndex < UE::Virtualization::NumPayloadFilterReasons)
72 Возвращает NumFiles[FilterReasonIndex]
```

<a id="sym-1146879"></a>

## FMountPointStatistics::FilteredDetails::GetTotalSize

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 75 · function

```
uint64 FMountPointStatistics::FilteredDetails::GetTotalSize(uint16 FilterReasonIndex) const
```

AST · строки 75–79

```
77 Вызывает check(FilterReasonIndex < UE::Virtualization::NumPayloadFilterReasons)
78 Возвращает TotalFileSize[FilterReasonIndex]
```

<a id="sym-1146880"></a>

## FMountPointStatistics::FilteredDetails::operator +=

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 81 · function

```
FilteredDetails & FMountPointStatistics::FilteredDetails::operator +=(const FilteredDetails & Other)
```

Границы Ctags · строки 81–89

```
83 Цикл — for (uint16 Index = 0; Index < UE::Virtualization::NumPayloadFilterReasons; ++Index)
85   Обновляет NumFiles[Index] операцией += с Other.NumFiles[Index]
86   Обновляет TotalFileSize[Index] операцией += с Other.TotalFileSize[Index]
88 Возвращает *this
```

<a id="sym-1146881"></a>

## FMountPointStatistics::operator +=

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 96 · function

```
FMountPointStatistics & FMountPointStatistics::operator +=(const FMountPointStatistics & Other)
```

Границы Ctags · строки 96–112

```
98 Обновляет TotalFileSize операцией += с Other.TotalFileSize
99 Обновляет NumFiles операцией += с Other.NumFiles
100 Обновляет NumFilesWithPayloads операцией += с Other.NumFilesWithPayloads
101 Обновляет NumFilesWithPendingPayloads операцией += с Other.NumFilesWithPendingPayloads
103 Обновляет PendingPayloadCount операцией += с Other.PendingPayloadCount
104 Обновляет FilteredPayloadCount операцией += с Other.FilteredPayloadCount
106 Обновляет LocalPendingSize операцией += с Other.LocalPendingSize
107 Обновляет LocalFilteredSize операцией += с Other.LocalFilteredSize
109 Обновляет FilteredDetails операцией += с Other.FilteredDetails
111 Возвращает *this
```

<a id="sym-1146882"></a>

## ProcessMountPoint

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 115 · function

```
FMountPointStatistics ProcessMountPoint(FStringView RootPath,const TArray<FString> & FilePaths)
```

AST · строки 115–184

```
117 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessMountPoint)
119 Объявляет — FMountPointStatistics Stats;
120 Записывает в Stats.RootPath значение RootPath
122 Объявляет — TArray<FMountPointStatistics> ContextStats;
124 Вызывает ParallelForWithTaskContext(ContextStats, FilePaths.Num(), [&FilePaths](FMountPointStatistics& Stats, int32 Index) { const FString& FilePath = FilePaths[Index]; int64 FileSize = IFileManager::Get().FileSize(*FilePath); if (FileSize == INDEX_NONE) { UE_LOGF(LogVirtualization, Error, "Unable to find file '%ls'", *FilePath); return; } Stats.NumFiles++; Stats.TotalFileSize += FileSize; UE::FPackageTrailer Trailer; if (UE::FPackageTrailer::TryLoadFromFile(FilePath, Trailer)) { if (Trailer.GetNumPayloads(UE::EPayloadStorageType::Any) > 0) { Stats.NumFilesWithPayloads++; } bool bHasPendingPayloads = false; Trailer.ForEachPayload([&FilePath, &Stats, &bHasPendingPayloads](const FIoHash& Id, uint64 SizeOnDisk, uint64 RawSize, UE::EPayloadAccessMode Mode, UE::Virtualization::EPayloadFilterReason Filter)->void { if (Mode == UE::EPayloadAccessMode::Local) { Filter = UE::Virtualization::Utils::FixFilterFlags(FilePath, SizeOnDisk, Filter); Stats.FilteredDetails.AddFile(Filter, SizeOnDisk); if (Filter == UE::Virtualization::EPayloadFilterReason::None) { Stats.PendingPayloadCount++; Stats.LocalPendingSize += SizeOnDisk; bHasPendingPayloads = true; } else { Stats.FilteredPayloadCount++; Stats.LocalFilteredSize += SizeOnDisk; } } }); if (bHasPendingPayloads) { Stats.NumFilesWithPendingPayloads++; } } })
178 Перебор — for (const FMountPointStatistics& Context : ContextStats)
180   Обновляет Stats операцией += с Context
183 Возвращает Stats
```

<a id="sym-1146883"></a>

## ProcessMountPoint::__anond819015e0102

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 126 · function

```
ProcessMountPoint::__anond819015e0102(FMountPointStatistics& Stats, int32 Index)
```

Лямбда AST · строки 126–176

```
125 Захват лямбды — [&FilePaths]
127 Объявляет — const FString& FilePath = FilePaths[Index];
128 Объявляет — int64 FileSize = IFileManager::Get().FileSize(*FilePath);
129 Если (FileSize == INDEX_NONE)
131   Вызывает UE_LOGF(LogVirtualization, Error, "Unable to find file '%ls'", *FilePath)
132   Завершает вызов без значения
135 Операция — Stats.NumFiles++
136 Обновляет Stats.TotalFileSize операцией += с FileSize
138 Объявляет — UE::FPackageTrailer Trailer;
139 Если (UE::FPackageTrailer::TryLoadFromFile(FilePath, Trailer))
141   Если (Trailer.GetNumPayloads(UE::EPayloadStorageType::Any) > 0)
143     Операция — Stats.NumFilesWithPayloads++
146   Объявляет — bool bHasPendingPayloads = false;
148   Вызывает Trailer.ForEachPayload([&FilePath, &Stats, &bHasPendingPayloads](const FIoHash& Id, uint64 SizeOnDisk, uint64 RawSize, UE::EPayloadAccessMode Mode, UE::Virtualization::EPayloadFilterReason Filter)->void { if (Mode == UE::EPayloadAccessMode::Local) { Filter = UE::Virtualization::Utils::FixFilterFlags(FilePath, SizeOnDisk, Filter); Stats.FilteredDetails.AddFile(Filter, SizeOnDisk); if (Filter == UE::Virtualization::EPayloadFilterReason::None) { Stats.PendingPayloadCount++; Stats.LocalPendingSize += SizeOnDisk; bHasPendingPayloads = true; } else { Stats.FilteredPayloadCount++; Stats.LocalFilteredSize += SizeOnDisk; } } })
171   Если (bHasPendingPayloads)
173     Операция — Stats.NumFilesWithPendingPayloads++
```

<a id="sym-1146884"></a>

## ProcessMountPoint::__anond819015e0102::__anond819015e0202

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 149 · function

```
void ProcessMountPoint::__anond819015e0102::__anond819015e0202(const FIoHash& Id, uint64 SizeOnDisk, uint64 RawSize, UE::EPayloadAccessMode Mode, UE::Virtualization::EPayloadFilterReason Filter)
```

Лямбда AST · строки 149–169

```
148 Захват лямбды — [&FilePath, &Stats, &bHasPendingPayloads]
150 Если (Mode == UE::EPayloadAccessMode::Local)
152   Записывает в Filter значение UE::Virtualization::Utils::FixFilterFlags(FilePath, SizeOnDisk, Filter)
154   Вызывает Stats.FilteredDetails.AddFile(Filter, SizeOnDisk)
156   Если (Filter == UE::Virtualization::EPayloadFilterReason::None)
158     Операция — Stats.PendingPayloadCount++
159     Обновляет Stats.LocalPendingSize операцией += с SizeOnDisk
161     Записывает в bHasPendingPayloads значение true
163   Иначе
165     Операция — Stats.FilteredPayloadCount++
166     Обновляет Stats.LocalFilteredSize операцией += с SizeOnDisk
```

<a id="sym-1146885"></a>

## FormatByteOutput

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 186 · function

```
FAnsiStringBuilderBase & FormatByteOutput(FAnsiStringBuilderBase & Builder,uint64 Bytes,EByteFormatting ByteFormat)
```

Границы Ctags · строки 186–205

```
188 Выбор ветви — switch (ByteFormat)
190   Ветка EByteFormatting::Bytes
191     Операция — Builder << Bytes
192     Выходит из ближайшего цикла или switch — break;
193   Ветка EByteFormatting::MiB
194     Операция — Builder << (double)Bytes / (1024.0 * 1024.0)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка EByteFormatting::GiB
197     Операция — Builder << (double)Bytes / (1024.0 * 1024.0 * 1024.0)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200     Вызывает checkNoEntry()
204 Возвращает Builder
```

<a id="sym-1146886"></a>

## TryLexFromString

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 207 · function

```
bool TryLexFromString(FStringView String,EByteFormatting & OutFormat)
```

AST · строки 207–228

```
209 Если (String == TEXT("Bytes"))
211   Записывает в OutFormat значение EByteFormatting::Bytes
212   Возвращает true
214 Иначе
214   Если (String == TEXT("MiB"))
216     Записывает в OutFormat значение EByteFormatting::MiB
217     Возвращает true
219   Иначе
219     Если (String == TEXT("GiB"))
221       Записывает в OutFormat значение EByteFormatting::GiB
222       Возвращает true
224     Иначе
226       Возвращает false
```

<a id="sym-1146887"></a>

## OutputMountPointStatistics

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 230 · function

```
bool OutputMountPointStatistics(const FString & OutputFilePath,const TArray<FMountPointStatistics> & Statistics,EOutputFlags Flags,EByteFormatting ByteFormat)
```

AST · строки 230–319

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OutputMountPointStatistics)
234 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*OutputFilePath));
235 Если (!Ar.IsValid())
237   Вызывает UE_LOGFMT(LogVirtualization, Error, "Failed to open '{OutputFilePath}' for writing", OutputFilePath)
238   Возвращает false
242 Объявляет — TAnsiStringBuilder<512> Heading;
243 Записывает в Heading значение "Name,NumFiles,NumFilesWithPayloads,PendingPayloadCount,FilteredPayloadCount,VirtualizedPercent,TotalFileSize,StructuredDataSize,PendingPayloadSize,FilteredPayloadSize"
245 Если (EnumHasAllFlags(Flags, EOutputFlags::DetailedFilterReasons))
247   Цикл — for (uint16 FilterIdx = 1; FilterIdx < UE::Virtualization::NumPayloadFilterReasons; ++FilterIdx)
249     Операция — Heading << ",Filter (" << LexToString((UE::Virtualization::EPayloadFilterReason)(1 << (FilterIdx - 1))) << ") Size"
253 Если (EnumHasAllFlags(Flags, EOutputFlags::MountPointPaths))
255   Операция — Heading << ",Path"
258 Операция — Heading << "\n"
260 Вызывает Ar->Serialize((void*)Heading.GetData(), Heading.Len() * sizeof(FAnsiStringView::ElementType))
262 Если (Ar->IsError())
264   Вызывает UE_LOGFMT(LogVirtualization, Error, "Failed to write out csv headers to '{OutputFilePath}'", OutputFilePath)
265   Возвращает false
269 Перебор — for (const FMountPointStatistics& Stats : Statistics)
271   Объявляет — const double VirtualizedPercent = Stats.NumFiles > 0 ? ((double)(Stats.NumFiles - Stats.NumFilesWithPendingPayloads) / (double)Stats.NumFiles) * 100.0 : 0.0;
272   Объявляет — const uint64 StructuredDataSize = Stats.TotalFileSize - (Stats.LocalPendingSize + Stats.LocalFilteredSize);
274   Объявляет — TAnsiStringBuilder<256> Line;
275   Операция — Line << "\"" << FPathViews::GetPathLeaf(Stats.RootPath) << "\","
277   Операция — Line << Stats.NumFiles << ","
278   Операция — Line << Stats.NumFilesWithPayloads << ","
280   Операция — Line << Stats.PendingPayloadCount << ","
281   Операция — Line << Stats.FilteredPayloadCount << ","
283   Вызывает Line.Appendf("%.1f,", VirtualizedPercent)
285   Операция — FormatByteOutput(Line, Stats.TotalFileSize, ByteFormat) << ","
286   Операция — FormatByteOutput(Line, StructuredDataSize, ByteFormat) << ","
287   Операция — FormatByteOutput(Line, Stats.LocalPendingSize, ByteFormat) << ","
288   Вызывает FormatByteOutput(Line, Stats.LocalFilteredSize, ByteFormat)
290   Если (EnumHasAllFlags(Flags, EOutputFlags::DetailedFilterReasons))
292     Цикл — for (uint16 FilterIdx = 1; FilterIdx < UE::Virtualization::NumPayloadFilterReasons; ++FilterIdx)
294       Операция — Line << ","
295       Вызывает FormatByteOutput(Line, Stats.FilteredDetails.GetTotalSize(FilterIdx), ByteFormat)
299   Если (EnumHasAllFlags(Flags, EOutputFlags::MountPointPaths))
301     Операция — Line << ",\"" << Stats.RootPath << "\""
304   Операция — Line << "\n"
306   Вызывает Ar->Serialize((void*)Line.GetData(), Line.Len() * sizeof(FAnsiStringView::ElementType))
308   Если (Ar->IsError())
310     Вызывает UE_LOGFMT(LogVirtualization, Error, "Failed to write csv data to '{OutputFilePath}'", OutputFilePath)
311     Возвращает false
315 Вызывает Ar.Reset()
317 Вызывает UE_LOGFMT(LogVirtualization, Display, "Wrote output to : '{OutputFilePath}'", OutputFilePath)
318 Возвращает true
```

<a id="sym-1146888"></a>

## UGenerateMountPointPayloadManifestCommandlet::UGenerateMountPointPayloadManifestCommandlet

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 321 · function

```
UGenerateMountPointPayloadManifestCommandlet::UGenerateMountPointPayloadManifestCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 321–324

```
322 Инициализирует — : Super(ObjectInitializer)
323 Пустое тело функции.
```

<a id="sym-1146889"></a>

## UGenerateMountPointPayloadManifestCommandlet::Main

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 326 · function

```
int32 UGenerateMountPointPayloadManifestCommandlet::Main(const FString & Params)
```

AST · строки 326–412

```
328 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateMountPointPayloadManifestCommandlet)
330 Если (!TryParseCmdline(Params))
332   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to parse the command line correctly")
333   Возвращает -1
336 Вызывает UE_LOGF(LogVirtualization, Display, "Generating mount point summary for all files...")
338 Объявляет — TArray<FString> PackageNames = UE::Virtualization::DiscoverPackages(Params, UE::Virtualization::EFindPackageFlags::ExcludeEngineContent);
340 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d files to look in", PackageNames.Num())
343 Объявляет — TMap<FString, TArray<FString>> MountPointMap;
346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortingMountPoints)
347 Вызывает UE_LOGF(LogVirtualization, Display, "Sorting by mount point...")
349 Перебор — for (FString& Path : PackageNames)
351   Объявляет — int32 ContentIndex = Path.Find(TEXT("/Content/"));
352   Если (ContentIndex != INDEX_NONE)
354     Объявляет — int32 MountPointIndex = Path.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, ContentIndex);
355     Если (MountPointIndex != INDEX_NONE)
357       Операция — MountPointIndex++
359       Объявляет — FStringView MountPoint = FStringView(Path).SubStr(0, ContentIndex);
361       Если (TArray<FString>* ExistingPaths = MountPointMap.FindByHash(GetTypeHash(MountPoint), MountPoint))
363         Вызывает ExistingPaths->Add(MoveTemp(Path))
365       Иначе
367         Объявляет — TArray<FString> NewPaths;
368         Вызывает NewPaths.Add(MoveTemp(Path))
370         Вызывает MountPointMap.Add(FString(MountPoint), MoveTemp(NewPaths))
374   Иначе
376     Вызывает UE_LOGF(LogVirtualization, Warning, "Package '%ls' not under a valid content directory, skipping!", *Path)
381 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d mountpoints", MountPointMap.Num())
383 Объявляет — TArray<FMountPointStatistics> Stats;
384 Вызывает Stats.Reserve(MountPointMap.Num())
386 Вызывает UE_LOGF(LogVirtualization, Display, "Processing mountpoints...")
387 Перебор — for (const TPair<FString, TArray<FString>>& It : MountPointMap)
389   Объявляет — FMountPointStatistics MountPointStats = ProcessMountPoint(It.Key, It.Value);
390   Вызывает Stats.Add(MountPointStats)
393 Вызывает UE_LOGF(LogVirtualization, Display, "Processing mountpoints completed")
395 Объявляет — EOutputFlags Flags = EOutputFlags::None;
396 Если (bDetailedFilterReasons)
398   Обновляет Flags операцией |= с EOutputFlags::DetailedFilterReasons
401 Если (bOutputPaths)
403   Обновляет Flags операцией |= с EOutputFlags::MountPointPaths
406 Если (!OutputMountPointStatistics(OutputFilePath, Stats, Flags, ByteFormat))
408   Возвращает -1
411 Возвращает 0
```

<a id="sym-1146890"></a>

## UGenerateMountPointPayloadManifestCommandlet::TryParseCmdline

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 414 · function

```
bool UGenerateMountPointPayloadManifestCommandlet::TryParseCmdline(const FString & Params)
```

AST · строки 414–447

```
416 Объявляет — TArray<FString> Tokens;
417 Объявляет — TArray<FString> Switches;
419 Вызывает ParseCommandLine(*Params, Tokens, Switches)
421 Если (Switches.Contains(TEXT("DetailedFilterReasons")))
423   Записывает в bDetailedFilterReasons значение true
426 Если (Switches.Contains(TEXT("NoPaths")))
428   Записывает в bOutputPaths значение false
431 Объявляет — FString ByteFormatString;
432 Если (FParse::Value(*Params, TEXT("ByteFormat="), ByteFormatString))
434   Если (!TryLexFromString(ByteFormatString, ByteFormat))
436     Вызывает UE_LOGFMT(LogVirtualization, Error, "'{Arg}' is not a valid value for  -ByteFormat=", ByteFormatString)
437     Возвращает false
441 Если (!TryParseOutputPathFromCmdline(Params))
443   Возвращает false
446 Возвращает true
```

<a id="sym-1146891"></a>

## UGenerateMountPointPayloadManifestCommandlet::TryParseOutputPathFromCmdline

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.cpp, строка 449 · function

```
bool UGenerateMountPointPayloadManifestCommandlet::TryParseOutputPathFromCmdline(const FString & Params)
```

AST · строки 449–483

```
452 Вызывает FParse::Value(*Params, TEXT("OutputPath="), OutputFilePath)
455 Объявляет — FString CustomOutputName;
456 Если (FParse::Value(*Params, TEXT("OutputName="), CustomOutputName))
458   Если (!OutputFilePath.IsEmpty() && !CustomOutputName.IsEmpty())
460     Вызывает UE_LOGFMT(LogVirtualization, Error, "It is invalid to set both '-OutputPath=' and '-OutputName=' for the same command")
461     Возвращает false
464   Объявляет — TStringBuilder<512> Builder;
465   Операция — Builder << FPaths::ProjectSavedDir() << TEXT("PayloadManifest/") << CustomOutputName
467   Записывает в OutputFilePath значение Builder.ToView()
470 Если (OutputFilePath.IsEmpty())
472   Объявляет — TStringBuilder<512> Builder;
473   Операция — Builder << FPaths::ProjectSavedDir() << TEXT("PayloadManifest/mountpoints.csv")
475   Записывает в OutputFilePath значение Builder.ToView()
478 Вызывает FPaths::NormalizeFilename(OutputFilePath)
480 Вызывает UE_LOGFMT(LogVirtualization, Display, "Final output will be written to {OutputFilePath}", OutputFilePath)
482 Возвращает true
```

<a id="sym-1146892"></a>

## UGenerateMountPointPayloadManifestCommandlet::Main

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.h, строка 49 · prototype

```
int32 UGenerateMountPointPayloadManifestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146889)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146893"></a>

## UGenerateMountPointPayloadManifestCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.h, строка 52 · prototype

```
int32 UGenerateMountPointPayloadManifestCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146894"></a>

## UGenerateMountPointPayloadManifestCommandlet::TryParseCmdline

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.h, строка 56 · prototype

```
bool UGenerateMountPointPayloadManifestCommandlet::TryParseCmdline(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146890)

<a id="sym-1146895"></a>

## UGenerateMountPointPayloadManifestCommandlet::TryParseOutputPathFromCmdline

Source/Editor/VirtualizationEditor/Private/GenerateMountPointPayloadManifestCommandlet.h, строка 57 · prototype

```
bool UGenerateMountPointPayloadManifestCommandlet::TryParseOutputPathFromCmdline(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146891)

<a id="sym-1146896"></a>

## ENUM_CLASS_FLAGS

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 15 · prototype

```
ENUM_CLASS_FLAGS(UGeneratePayloadManifestCommandlet::EPayloadFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1146897"></a>

## FSpreadSheet::OpenNewSheet

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 21 · function

```
bool FSpreadSheet::OpenNewSheet()
```

AST · строки 21–49

```
23 Если (NumSheets == 0)
25   Если (!CleanupExistingFiles())
27     Возвращает false
31 Вызывает Ar.Reset()
33 Объявляет — TStringBuilder<512> CSVPath;
34 Вызывает CreateFilePath(++NumSheets, CSVPath)
36 Записывает в Ar значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(CSVPath.ToString()))
37 Если (Ar.IsValid())
39   Объявляет — const ANSICHAR* Headings = "Path,PayloadId,SizeOnDisk,UncompressedSize,StorageType, FilterReason\n";
40   Вызывает Ar->Serialize((void*)Headings, FPlatformString::Strlen(Headings))
42   Возвращает true
44 Иначе
46   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to open '%ls' for write", CSVPath.ToString())
47   Возвращает false
```

<a id="sym-1146898"></a>

## FSpreadSheet::PrintRow

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 51 · function

```
bool FSpreadSheet::PrintRow(FAnsiStringView Row)
```

AST · строки 51–66

```
53 Если (++NumRowsInSheet >= MaxNumRowsPerSheet || (Ar->Tell() + Row.Len()) >= MaxFileSize)
55   Если (!OpenNewSheet())
57     Возвращает false
60   Записывает в NumRowsInSheet значение 0
63 Вызывает Ar->Serialize((void*)Row.GetData(), Row.Len() * sizeof(FAnsiStringView::ElementType))
65 Возвращает true
```

<a id="sym-1146899"></a>

## FSpreadSheet::Flush

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 68 · function

```
void FSpreadSheet::Flush()
```

Передаёт управление Ar.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Ar.Reset()
```

<a id="sym-1146900"></a>

## FSpreadSheet::GetDebugInfo

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 73 · function

```
FString FSpreadSheet::GetDebugInfo() const
```

AST · строки 73–88

```
75 Объявляет — TStringBuilder<1024> Output;
77 Операция — Output << TEXT("Manifest is comprised of ") << NumSheets << TEXT(" sheet(s) written to:")
79 Цикл — for (int32 Index = 0; Index < NumSheets; ++Index)
81   Объявляет — TStringBuilder<512> Path;
82   Вызывает CreateFilePath(Index, Path)
84   Операция — Output << LINE_TERMINATOR << Path
87 Возвращает Output.ToString()
```

<a id="sym-1146901"></a>

## FSpreadSheet::CleanupExistingFiles

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 92 · function

```
bool FSpreadSheet::CleanupExistingFiles()
```

AST · строки 92–109

```
94 Объявляет — int32 SheetToDelete = 1;
95 Объявляет — TStringBuilder<512> Path;
96 Вызывает CreateFilePath(SheetToDelete, Path)
98 Цикл с условием — while (IFileManager::Get().FileExists(Path.ToString()))
100   Если (!IFileManager::Get().Delete(Path.ToString()))
102     Возвращает false
105   Вызывает CreateFilePath(++SheetToDelete, Path)
108 Возвращает true
```

<a id="sym-1146902"></a>

## FSpreadSheet::CreateFilePath

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 111 · function

```
void FSpreadSheet::CreateFilePath(int32 Index,FStringBuilderBase & Path)
```

AST · строки 111–115

```
113 Вызывает Path.Reset()
114 Операция — Path << FPaths::ProjectSavedDir() << TEXT("PayloadManifest/sheet") << Index << TEXT(".csv")
```

<a id="sym-1146903"></a>

## UGeneratePayloadManifestCommandlet::UGeneratePayloadManifestCommandlet

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 127 · function

```
UGeneratePayloadManifestCommandlet::UGeneratePayloadManifestCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 127–130

```
128 Инициализирует — : Super(ObjectInitializer)
129 Пустое тело функции.
```

<a id="sym-1146904"></a>

## UGeneratePayloadManifestCommandlet::Main

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 132 · function

```
int32 UGeneratePayloadManifestCommandlet::Main(const FString & Params)
```

AST · строки 132–225

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeneratePayloadManifestCommandlet)
136 Если (!ParseCmdline(Params))
138   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to parse the command line correctly")
139   Возвращает -1
142 Объявляет — TArray<FString> PackageNames = UE::Virtualization::DiscoverPackages(Params, UE::Virtualization::EFindPackageFlags::ExcludeEngineContent);
144 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d files to look in", PackageNames.Num())
146 Объявляет — int32 PackageTrailerCount = 0;
147 Объявляет — int32 PayloadCount = 0;
149 Объявляет — FSpreadSheet Sheet;
150 Если (!Sheet.OpenNewSheet())
152   Возвращает 1
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParsePackageTrailers)
158 Вызывает UE_LOGF(LogVirtualization, Display, "Parsing files...")
160 Объявляет — uint32 FilesParsed = 0;
161 Перебор — for (const FString& PackagePath : PackageNames)
163   Если (FPackageName::IsPackageFilename(PackagePath))
165     Объявляет — UE::FPackageTrailer Trailer;
166     Если (UE::FPackageTrailer::TryLoadFromFile(PackagePath, Trailer))
168       Операция — PackageTrailerCount++
170       Вызывает Trailer.ForEachPayload([&Sheet, &PackagePath, &PayloadCount, OutputFilter = Filter](const FIoHash& Id, uint64 SizeOnDisk, uint64 RawSize, UE::EPayloadAccessMode Mode, UE::Virtualization::EPayloadFilterReason Reason)->void { if (Mode != UE::EPayloadAccessMode::Virtualized) { if (EnumHasAllFlags(OutputFilter, EPayloadFilter::VirtualizedOnly)) { return; } Reason = UE::Virtualization::Utils::FixFilterFlags(PackagePath, SizeOnDisk, Reason); if (EnumHasAllFlags(OutputFilter, EPayloadFilter::PendingOnly) && Reason != UE::Virtualization::EPayloadFilterReason::None) { return; } if (EnumHasAllFlags(OutputFilter, EPayloadFilter::FilteredOnly) && Reason == UE::Virtualization::EPayloadFilterReason::None) { return; } } else { if (EnumHasAnyFlags(OutputFilter, EPayloadFilter::LocalOnly)) { return; } } PayloadCount++; TAnsiStringBuilder<256> LineBuilder; LineBuilder << PackagePath << "," << Id << "," << SizeOnDisk << "," << RawSize << "," << Mode << "," << *LexToString(Reason) <<"\n"; Sheet.PrintRow(LineBuilder); })
210   Если (++FilesParsed % 10000 == 0)
212     Объявляет — float PercentCompleted = ((float)FilesParsed / (float)PackageNames.Num()) * 100.0f;
213     Вызывает UE_LOGF(LogVirtualization, Display, "Parsed %d/%d (%.0f%%)", FilesParsed, PackageNames.Num(), PercentCompleted)
219 Вызывает Sheet.Flush()
221 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d package trailers with %d payloads", PackageTrailerCount, PayloadCount)
222 Вызывает UE_LOGF(LogVirtualization, Display, "%ls", *Sheet.GetDebugInfo())
224 Возвращает 0
```

<a id="sym-1146905"></a>

## UGeneratePayloadManifestCommandlet::Main::__anon9e6769c10102

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 171 · function

```
void UGeneratePayloadManifestCommandlet::Main::__anon9e6769c10102(const FIoHash& Id, uint64 SizeOnDisk, uint64 RawSize, UE::EPayloadAccessMode Mode, UE::Virtualization::EPayloadFilterReason Reason)
```

Лямбда AST · строки 171–205

```
170 Захват лямбды — [&Sheet, &PackagePath, &PayloadCount, OutputFilter = Filter]
172 Если (Mode != UE::EPayloadAccessMode::Virtualized)
174   Если (EnumHasAllFlags(OutputFilter, EPayloadFilter::VirtualizedOnly))
176     Завершает вызов без значения
179   Записывает в Reason значение UE::Virtualization::Utils::FixFilterFlags(PackagePath, SizeOnDisk, Reason)
181   Если (EnumHasAllFlags(OutputFilter, EPayloadFilter::PendingOnly) && Reason != UE::Virtualization::EPayloadFilterReason::None)
183     Завершает вызов без значения
186   Если (EnumHasAllFlags(OutputFilter, EPayloadFilter::FilteredOnly) && Reason == UE::Virtualization::EPayloadFilterReason::None)
188     Завершает вызов без значения
191 Иначе
193   Если (EnumHasAnyFlags(OutputFilter, EPayloadFilter::LocalOnly))
195     Завершает вызов без значения
199 Операция — PayloadCount++
201 Объявляет — TAnsiStringBuilder<256> LineBuilder;
202 Операция — LineBuilder << PackagePath << "," << Id << "," << SizeOnDisk << "," << RawSize << "," << Mode << "," << *LexToString(Reason) <<"\n"
204 Вызывает Sheet.PrintRow(LineBuilder)
```

<a id="sym-1146906"></a>

## UGeneratePayloadManifestCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 227 · function

```
bool UGeneratePayloadManifestCommandlet::ParseCmdline(const FString & Params)
```

AST · строки 227–267

```
229 Объявляет — TArray<FString> Tokens;
230 Объявляет — TArray<FString> Switches;
232 Вызывает ParseCommandLine(*Params, Tokens, Switches)
234 Объявляет — auto ApplyFilter = [this, &Switches](const TCHAR* FilterName, EPayloadFilter FilterType)->bool { if (Switches.Contains(FilterName)) { if (Filter != EPayloadFilter::None) { UE_LOGF(LogVirtualization, Error, "Comandlet cannot have multiple filters active at the same time"); return false; } Filter = FilterType; } return true; };
250 Объявляет — TPair<const TCHAR*, EPayloadFilter> Filters[] = { {TEXT("LocalOnly"), EPayloadFilter::LocalOnly}, {TEXT("PendingOnly"), EPayloadFilter::PendingOnly}, {TEXT("FilteredOnly"), EPayloadFilter::FilteredOnly}, {TEXT("VirtualizedOnly"), EPayloadFilter::VirtualizedOnly} };
258 Перебор — for (const TPair<const TCHAR*, EPayloadFilter>& It : Filters)
260   Если (!ApplyFilter(It.Key, It.Value))
262     Возвращает false
266 Возвращает true
```

<a id="sym-1146907"></a>

## UGeneratePayloadManifestCommandlet::ParseCmdline::__anon9e6769c10202

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.cpp, строка 235 · function

```
bool UGeneratePayloadManifestCommandlet::ParseCmdline::__anon9e6769c10202(const TCHAR* FilterName, EPayloadFilter FilterType)
```

Лямбда AST · строки 235–248

```
234 Захват лямбды — [this, &Switches]
236 Если (Switches.Contains(FilterName))
238   Если (Filter != EPayloadFilter::None)
240     Вызывает UE_LOGF(LogVirtualization, Error, "Comandlet cannot have multiple filters active at the same time")
241     Возвращает false
244   Записывает в Filter значение FilterType
247 Возвращает true
```

<a id="sym-1146908"></a>

## UGeneratePayloadManifestCommandlet::Main

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.h, строка 42 · prototype

```
int32 UGeneratePayloadManifestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146904)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146909"></a>

## UGeneratePayloadManifestCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.h, строка 45 · prototype

```
int32 UGeneratePayloadManifestCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146910"></a>

## UGeneratePayloadManifestCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.h, строка 49 · prototype

```
bool UGeneratePayloadManifestCommandlet::ParseCmdline(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146906)

<a id="sym-1146911"></a>

## UGeneratePayloadManifestCommandlet::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/VirtualizationEditor/Private/GeneratePayloadManifestCommandlet.h, строка 63 · prototype

```
UGeneratePayloadManifestCommandlet::FRIEND_ENUM_CLASS_FLAGS(EPayloadFilter)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1146912"></a>

## UPrecachePayloadsCommandlet::UPrecachePayloadsCommandlet

Source/Editor/VirtualizationEditor/Private/PrecachePayloadsCommandlet.cpp, строка 11 · function

```
UPrecachePayloadsCommandlet::UPrecachePayloadsCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1146913"></a>

## UPrecachePayloadsCommandlet::Main

Source/Editor/VirtualizationEditor/Private/PrecachePayloadsCommandlet.cpp, строка 16 · function

```
int32 UPrecachePayloadsCommandlet::Main(const FString & Params)
```

AST · строки 16–49

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPrecachePayloadsCommandlet)
20 Объявляет — TArray<FString> PackageNames = UE::Virtualization::DiscoverPackages(Params, UE::Virtualization::EFindPackageFlags::ExcludeEngineContent);
22 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d packages", PackageNames.Num())
24 Объявляет — TArray<FIoHash> PayloadIds = UE::Virtualization::FindVirtualizedPayloads(PackageNames);
26 Если (PayloadIds.IsEmpty())
28   Вызывает UE_LOGF(LogVirtualization, Display, "No virtualized payloads found")
29   Возвращает 0
32 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d virtualized payloads to precache", PayloadIds.Num())
33 Вызывает UE_LOGF(LogVirtualization, Display, "Precaching payloads...")
35 Объявляет — const int32 BatchSize = 64;
36 Вызывает UE::Virtualization::PullPayloadsThreaded(PayloadIds, BatchSize, TEXT("Cached"), [](const UE::Virtualization::FPullRequest& Request) { if (!Request.IsSuccess()) { UE_LOGF(LogVirtualization, Error, "%ls: Failed to precache payload", *LexToString(Request.GetIdentifier())); } })
44 Вызывает UE_LOGF(LogVirtualization, Display, "Precaching complete!")
46 Вызывает UE::Virtualization::IVirtualizationSystem::Get().DumpStats()
48 Возвращает 0
```

<a id="sym-1146914"></a>

## UPrecachePayloadsCommandlet::Main::__anon844771ed0102

Source/Editor/VirtualizationEditor/Private/PrecachePayloadsCommandlet.cpp, строка 37 · function

```
UPrecachePayloadsCommandlet::Main::__anon844771ed0102(const UE::Virtualization::FPullRequest& Request)
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — []
38 Если (!Request.IsSuccess())
40   Вызывает UE_LOGF(LogVirtualization, Error, "%ls: Failed to precache payload", *LexToString(Request.GetIdentifier()))
```

<a id="sym-1146915"></a>

## UPrecachePayloadsCommandlet::Main

Source/Editor/VirtualizationEditor/Private/PrecachePayloadsCommandlet.h, строка 29 · prototype

```
int32 UPrecachePayloadsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146913)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146916"></a>

## UPrecachePayloadsCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/PrecachePayloadsCommandlet.h, строка 32 · prototype

```
int32 UPrecachePayloadsCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146917"></a>

## URehydrateProjectCommandlet::URehydrateProjectCommandlet

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.cpp, строка 15 · function

```
URehydrateProjectCommandlet::URehydrateProjectCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1146918"></a>

## URehydrateProjectCommandlet::Main

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.cpp, строка 21 · function

```
int32 URehydrateProjectCommandlet::Main(const FString & Params)
```

AST · строки 21–76

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URehydrateProjectCommandlet)
25 Если (!ParseCmdline(Params))
27   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to parse the command line correctly")
28   Возвращает -1
31 Вызывает UE_LOGF(LogVirtualization, Display, "Scanning for project packages...")
32 Объявляет — TArray<FString> Packages = UE::Virtualization::DiscoverPackages(Params, UE::Virtualization::EFindPackageFlags::ExcludeEngineContent);
34 Вызывает UE_LOGF(LogVirtualization, Display, "Rehydrating packages...")
36 Объявляет — UE::Virtualization::IVirtualizationSystem& System = UE::Virtualization::IVirtualizationSystem::Get();
37 Объявляет — UE::Virtualization::FRehydrationResult Result = System.TryRehydratePackages(Packages, UE::Virtualization::ERehydrationOptions::Checkout);
38 Если (Result.WasSuccessful())
40   Вызывает UE_LOGF(LogVirtualization, Display, "Rehydrated %d package(s)", Result.RehydratedPackages.Num())
41   Если (!Result.CheckedOutPackages.IsEmpty())
43     Вызывает UE_LOGF(LogVirtualization, Display, "Checked out %d package(s) from revision control", Result.CheckedOutPackages.Num())
46   Если (bAutoCheckIn && !Result.CheckedOutPackages.IsEmpty())
48     Вызывает UE_LOGF(LogVirtualization, Display, "Attempting to check in modified packages to revision control...")
50     Объявляет — TArray<FString> CheckedOutPackages = SourceControlHelpers::PackageFilenames(Result.CheckedOutPackages);
52     Объявляет — const FText FinalDescription = FText::FromString(TEXT("Rehydrating project packages - automated submit from the RehydrateProject commandlet"));
54     Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
55     Вызывает CheckInOperation->SetDescription(FinalDescription)
57     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
58     Если (SourceControlProvider.Execute(CheckInOperation, CheckedOutPackages) == ECommandResult::Succeeded)
60       Вызывает UE_LOGF(LogVirtualization, Display, "Success! - %ls", *CheckInOperation->GetSuccessMessage().ToString())
62     Иначе
66       Вызывает UE_LOGF(LogVirtualization, Error, "Failed to check in the package(s) see the above LogSourceControl errors")
70   Возвращает 0
72 Иначе
74   Возвращает -1
```

<a id="sym-1146919"></a>

## URehydrateProjectCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.cpp, строка 78 · function

```
bool URehydrateProjectCommandlet::ParseCmdline(const FString & Params)
```

AST · строки 78–88

```
80 Объявляет — TArray<FString> Tokens;
81 Объявляет — TArray<FString> Switches;
83 Вызывает ParseCommandLine(*Params, Tokens, Switches)
85 Записывает в bAutoCheckIn значение Switches.Contains(TEXT("AutoCheckIn"))
87 Возвращает true
```

<a id="sym-1146920"></a>

## URehydrateProjectCommandlet::Main

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.h, строка 27 · prototype

```
int32 URehydrateProjectCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146918)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146921"></a>

## URehydrateProjectCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.h, строка 30 · prototype

```
int32 URehydrateProjectCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146922"></a>

## URehydrateProjectCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/RehydrateProjectCommandlet.h, строка 32 · prototype

```
bool URehydrateProjectCommandlet::ParseCmdline(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146919)

<a id="sym-1146923"></a>

## UE::Virtualization::RehydratePackages

Source/Editor/VirtualizationEditor/Private/RehydrationMenuEntry.cpp, строка 26 · function

```
void UE::Virtualization::RehydratePackages(TArray<FString> SelectedFiles)
```

AST · строки 26–57

```
30 Объявляет — FRehydrationResult Result = IVirtualizationSystem::Get().TryRehydratePackages(SelectedFiles, ERehydrationOptions::Checkout);
31 Если (Result.WasSuccessful())
36   Объявляет — const FText Message = LOCTEXT("RehydrationSucccess", "Files were successfully re-hydrated");
38   Объявляет — FNotificationInfo Info(Message);
39   Записывает в Info.bFireAndForget значение true
40   Записывает в Info.ExpireDuration значение 2.0f
42   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
44 Иначе
46   Объявляет — const bool bForceNotification = true;
48   Объявляет — FMessageLog Log("LogVirtualization");
55   Вызывает Log.Notify(LOCTEXT("RehydrationFailed", "Failed to rehydrate packages, see the message log for more info"), EMessageSeverity::Info, bForceNotification)
```

<a id="sym-1146924"></a>

## UE::Virtualization::BrowserItemsToFilePaths

Source/Editor/VirtualizationEditor/Private/RehydrationMenuEntry.cpp, строка 59 · function

```
void UE::Virtualization::BrowserItemsToFilePaths(const TArray<FContentBrowserItem> & Source,TArray<FString> & OutResult)
```

AST · строки 59–86

```
61 Перебор — for (const FContentBrowserItem& SelectedItem : Source)
63   Объявляет — const FContentBrowserItemData* SelectedItemData = SelectedItem.GetPrimaryInternalItem();
64   Если (SelectedItemData == nullptr)
66     Переходит к следующей итерации — continue;
69   Если (!SelectedItemData->IsFile())
71     Переходит к следующей итерации — continue;
74   Объявляет — UContentBrowserDataSource* DataSource = SelectedItemData->GetOwnerDataSource();
75   Если (DataSource == nullptr)
77     Переходит к следующей итерации — continue;
80   Объявляет — FString Path;
81   Если (DataSource->GetItemPhysicalPath(*SelectedItemData, Path))
83     Вызывает OutResult.Add(FPaths::ConvertRelativePathToFull(Path))
```

<a id="sym-1146925"></a>

## UE::Virtualization::SetupRehydrationContentMenuEntry

Source/Editor/VirtualizationEditor/Private/RehydrationMenuEntry.cpp, строка 88 · function

```
void UE::Virtualization::SetupRehydrationContentMenuEntry()
```

AST · строки 88–142

```
90 Объявляет — UToolMenus* ToolsMenu = UToolMenus::Get();
91 Если (ToolsMenu == nullptr)
93   Завершает вызов без значения
96 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.AssetActionsSubMenu");
97 Если (Menu == nullptr)
99   Завершает вызов без значения
102 Вызывает Menu->AddDynamicSection("VirtualizedAssetsDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { const UContentBrowserDataMenuContext_FileMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FileMenu>(); if (Context == nullptr) { return; } if (Context->bCanBeModified == false) { return; } // The user needs to enable this experimental editor setting before we display the // option in the context menu. if (GetDefault<UEditorExperimentalSettings>()->bVirtualizedAssetRehydration == false) { return; } TArray<FString> SelectedFiles; BrowserItemsToFilePaths(Context->SelectedItems, SelectedFiles); if (SelectedFiles.IsEmpty()) { return; } FToolMenuSection& Section = Menu->AddSection("VirtualizedAssets", LOCTEXT("VirtualizedAssetsHeading", "Virtualized Assets")); { Section.AddMenuEntry( "RehydrateAsset", LOCTEXT("RehydrateAsset", "Rehydrate Asset"), LOCTEXT("RehydrateAssetTooltip", "Pulls the assets virtualized payloads and stores them in the package file once more"), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&RehydratePackages, SelectedFiles)) ); } }))
```

<a id="sym-1146926"></a>

## UE::Virtualization::SetupRehydrationContentMenuEntry::__anon83144e010102

Source/Editor/VirtualizationEditor/Private/RehydrationMenuEntry.cpp, строка 103 · function

```
UE::Virtualization::SetupRehydrationContentMenuEntry::__anon83144e010102(UToolMenu* Menu)
```

Лямбда AST · строки 103–141

```
102 Захват лямбды — []
104 Объявляет — const UContentBrowserDataMenuContext_FileMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
106 Если (Context == nullptr)
108   Завершает вызов без значения
111 Если (Context->bCanBeModified == false)
113   Завершает вызов без значения
118 Если (GetDefault<UEditorExperimentalSettings>()->bVirtualizedAssetRehydration == false)
120   Завершает вызов без значения
123 Объявляет — TArray<FString> SelectedFiles;
124 Вызывает BrowserItemsToFilePaths(Context->SelectedItems, SelectedFiles)
126 Если (SelectedFiles.IsEmpty())
128   Завершает вызов без значения
131 Объявляет — FToolMenuSection& Section = Menu->AddSection("VirtualizedAssets", LOCTEXT("VirtualizedAssetsHeading", "Virtualized Assets"));
133 Вызывает Section.AddMenuEntry( "RehydrateAsset", LOCTEXT("RehydrateAsset", "Rehydrate Asset"), LOCTEXT("RehydrateAssetTooltip", "Pulls the assets virtualized payloads and stores them in the package file once more"), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&RehydratePackages, SelectedFiles)) )
```

<a id="sym-1146927"></a>

## UE::Virtualization::SetupRehydrationContentMenuEntry

Source/Editor/VirtualizationEditor/Private/RehydrationMenuEntry.h, строка 9 · prototype

```
void UE::Virtualization::SetupRehydrationContentMenuEntry()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146925)

Комментарий исходника

```
Adds an option to rehydrate packages under the asset context menu
```

<a id="sym-1146928"></a>

## __anonda33e1090111::SingleDecimalFormat

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 49 · function

```
FString __anonda33e1090111::SingleDecimalFormat(double Value)
```

AST · строки 49–56

```
51 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
55 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-1146929"></a>

## SVirtualAssetsStatisticsDialog::SVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 60 · function

```
SVirtualAssetsStatisticsDialog::SVirtualAssetsStatisticsDialog()
```

AST · строки 60–71

```
62 Объявляет — using namespace UE::Virtualization;
66 Если (IVirtualizationSystem::IsInitialized())
68   Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
69   Вызывает System.GetNotificationEvent().AddRaw(this, &SVirtualAssetsStatisticsDialog::OnNotificationEvent)
```

<a id="sym-1146930"></a>

## SVirtualAssetsStatisticsDialog::~SVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 73 · function

```
SVirtualAssetsStatisticsDialog::~SVirtualAssetsStatisticsDialog()
```

AST · строки 73–80

```
75 Объявляет — using namespace UE::Virtualization;
78 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
79 Вызывает System.GetNotificationEvent().RemoveAll(this)
```

<a id="sym-1146931"></a>

## SVirtualAssetsStatisticsDialog::OnNotificationEvent

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 82 · function

```
void SVirtualAssetsStatisticsDialog::OnNotificationEvent(UE::Virtualization::IVirtualizationSystem::ENotification Notification,const FIoHash & PayloadId)
```

AST · строки 82–118

```
84 Объявляет — using namespace UE::Virtualization;
86 Объявляет — FScopeLock SocpeLock(&NotificationCS);
88 Выбор ветви — switch (Notification)
90   Ветка IVirtualizationSystem::ENotification::PullBegunNotification
92     Записывает в IsPulling значение true
93     Операция — NumPullRequests++
95     Выходит из ближайшего цикла или switch — break;
98   Ветка IVirtualizationSystem::ENotification::PullEndedNotification
100     Если (IsPulling == true)
102       Операция — NumPullRequests--
103       Записывает в IsPulling значение NumPullRequests!=0
106     Выходит из ближайшего цикла или switch — break;
109   Ветка IVirtualizationSystem::ENotification::PullFailedNotification
111     Операция — NumPullRequestFailures++
112     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1146932"></a>

## SVirtualAssetsStatisticsDialog::Construct

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 120 · function

```
void SVirtualAssetsStatisticsDialog::Construct(const FArguments & InArgs)
```

AST · строки 120–142

```
122 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 20, 0, 0) .Expose(GridSlot) [ SAssignNew(ScrollBox, SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() [ GetGridPanel() ] ] ]
141 Вызывает RegisterActiveTimer(0.25f, FWidgetActiveTimerDelegate::CreateSP(this, &SVirtualAssetsStatisticsDialog::UpdateGridPanels))
```

<a id="sym-1146933"></a>

## SVirtualAssetsStatisticsDialog::UpdateGridPanels

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 144 · function

```
EActiveTimerReturnType SVirtualAssetsStatisticsDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 144–210

```
146 Вызывает ScrollBox->ClearChildren()
147 Операция — ScrollBox->AddSlot() [ GetGridPanel() ]
152 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
154 Объявляет — const float PullNotifactionTimeLimit=1.0f;
157 Если (NumPullRequests != 0)
159   Обновляет PullNotificationTimer операцией += с InDeltaTime
161 Иначе
163   Записывает в PullNotificationTimer значение 0.0f
166 Если ( PullNotificationTimer>PullNotifactionTimeLimit && PullRequestNotificationItem.IsValid()==false )
169   Объявляет — FNotificationInfo Info(LOCTEXT("PayloadSyncNotifcation", "Syncing Asset Payloads"));
170   Записывает в Info.bFireAndForget значение false
171   Записывает в Info.bUseLargeFont значение false
172   Записывает в Info.bUseThrobber значение false
173   Записывает в Info.FadeOutDuration значение 0.5f
174   Записывает в Info.ExpireDuration значение 0.0f
176   Записывает в PullRequestNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
178   Если (PullRequestNotificationItem.IsValid())
180     Вызывает PullRequestNotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
184 Если ( NumPullRequestFailures>0 && PullRequestFailedNotificationItem.IsValid()==false )
187   Объявляет — FNotificationInfo Info(LOCTEXT("PayloadFailedNotifcation", "Failed to sync some Virtual Asset payloads from available backends.\nSome assets may no longer be usable.."));
188   Записывает в Info.bFireAndForget значение false
189   Записывает в Info.bUseLargeFont значение false
190   Записывает в Info.bUseThrobber значение false
191   Записывает в Info.FadeOutDuration значение 0.5f
192   Записывает в Info.ExpireDuration значение 0.0f
193   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
194   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("PullFailedIgnore", "Ignore"), LOCTEXT("PullFailedIgnoreToolTip", "Ignore future warnings"), FSimpleDelegate::CreateSP(this, &SVirtualAssetsStatisticsDialog::OnWarningReasonIgnore), SNotificationItem::CS_None))
195   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("PullFailedOK", "Ok"), LOCTEXT("PullFailedOkToolTip", "Notify future warnings"), FSimpleDelegate::CreateSP(this, &SVirtualAssetsStatisticsDialog::OnWarningReasonOk), SNotificationItem::CS_None))
196   Записывает в Info.HyperlinkText значение LOCTEXT("PullFailed_ShowLog", "Show Message Log")
197   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([]() { FMessageLog("LogVirtualization").Open(EMessageSeverity::Warning, true); })
199   Записывает в PullRequestFailedNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
202 Если ( NumPullRequests==0 && PullRequestNotificationItem.IsValid()==true )
204   Вызывает PullRequestNotificationItem->SetCompletionState(SNotificationItem::CS_Success)
205   Вызывает PullRequestNotificationItem->ExpireAndFadeout()
206   Вызывает PullRequestNotificationItem.Reset()
209 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1146934"></a>

## SVirtualAssetsStatisticsDialog::UpdateGridPanels::__anonda33e1090202

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 197 · function

```
SVirtualAssetsStatisticsDialog::UpdateGridPanels::__anonda33e1090202()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Вызывает FMessageLog("LogVirtualization").Open(EMessageSeverity::Warning, true)
```

<a id="sym-1146935"></a>

## SVirtualAssetsStatisticsDialog::OnWarningReasonOk

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 212 · function

```
void SVirtualAssetsStatisticsDialog::OnWarningReasonOk()
```

AST · строки 212–220

```
214 Если (PullRequestFailedNotificationItem.IsValid() == true)
216   Вызывает PullRequestFailedNotificationItem->ExpireAndFadeout()
217   Вызывает PullRequestFailedNotificationItem.Reset()
218   Записывает в NumPullRequestFailures значение 0
```

<a id="sym-1146936"></a>

## SVirtualAssetsStatisticsDialog::OnWarningReasonIgnore

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 222 · function

```
void SVirtualAssetsStatisticsDialog::OnWarningReasonIgnore()
```

AST · строки 222–228

```
224 Если (PullRequestFailedNotificationItem.IsValid() == true)
226   Вызывает PullRequestFailedNotificationItem->ExpireAndFadeout()
```

<a id="sym-1146937"></a>

## SVirtualAssetsStatisticsDialog::GetGridPanel

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 230 · function

```
TSharedRef<SWidget> SVirtualAssetsStatisticsDialog::GetGridPanel()
```

AST с фрагментами · строки 230–421

```
232 Объявляет — using namespace UE::Virtualization;
234 Объявляет — const float RowMargin = 0.0f;
235 Объявляет — const float TitleMargin = 10.0f;
236 Объявляет — const float ColumnMargin = 10.0f;
237 Объявляет — const float BorderPadding = ColumnMargin / 2.0f;
239 Объявляет — const FMargin StdMargin(ColumnMargin, RowMargin);
240 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
241 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
243 Объявляет — FSlateColor Color = FStyleColors::Foreground;
244 Объявляет — FSlateFontInfo Font = FCoreStyle::GetDefaultFontStyle("Regular", 10);
246 Объявляет — struct FPanels { TSharedPtr<SGridPanel> Names; TSharedPtr<SGridPanel> Pull; TSharedPtr<SGridPanel> Cache; TSharedPtr<SGridPanel> Push; } Panels;
256 Если (IVirtualizationSystem::Get().IsEnabled() == false)
258   Возвращает SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Disabled", "Virtual Assets Are Disabled For This Project"))
266 Объявляет — TSharedRef<SHorizontalBox> Panel = SNew(SHorizontalBox);
267 Операция — Panel->AddSlot() .Padding(BorderPadding) .AutoWidth() [ SAssignNew(Panels.Names, SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin + (BorderPadding / 2.0f), RowMargin + (BorderPadding / 2.0f))) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Left) ] +SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Left) .Text(LOCTEXT("Backend", "Backend")) ] ]
291 Объявляет — auto CreateGridPanels = [&](FText&& Label) { TSharedPtr<SGridPanel> GridPanel; Panel->AddSlot() .Padding(BorderPadding) .AutoWidth() [ SNew(SBorder) .Padding(BorderPadding) [ SAssignNew(GridPanel, SGridPanel) + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(MoveTemp(Label)) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Count", "Count")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Size", "Size (MiB)")) ] + SGridPanel::Slot(2, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Time", "Avg (ms)")) ] ] ]; return GridPanel; };
345 Записывает в Panels.Pull значение CreateGridPanels(LOCTEXT("Download", "Download"))
346 Записывает в Panels.Cache значение CreateGridPanels(LOCTEXT("Cache", "Cache"))
347 Записывает в Panels.Push значение CreateGridPanels(LOCTEXT("Upload", "Upload"))
349 Объявляет — int32 RowIndex = 2;
350 Объявляет — auto DisplayPayloadActivityInfo = [&StdMargin, &Color, &Font, &RowIndex, &Panels](const FString& Name, const FPayloadActivityInfo& PayloadActivityInfo) { Panels.Names->AddSlot(0, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Left) .Text(FText::FromString(Name)) ]; auto FillPanelDetails = [&StdMargin, &Color, &Font, &RowIndex](TSharedPtr<SGridPanel>& Panel, const FPayloadActivityInfo::FActivity& Activity) { Panel->AddSlot(0, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(FString::Printf(TEXT("%" INT64_FMT), Activity.PayloadCount))) ]; const double TotalBytesMiB = static_cast<double>(Activity.TotalBytes) / (1024.0 * 1024.0); Panel->AddSlot(1, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(TotalBytesMiB))) ]; const double TotalTime = static_cast<double>(FPlatformTime::ToMilliseconds64(Activity.CyclesSpent)); const double Avg = Activity.PayloadCount > 0 ? TotalTime / static_cast<double>(Activity.PayloadCount) : 0.0; Panel->AddSlot(2, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(Avg))) ]; }; FillPanelDetails(Panels.Pull, PayloadActivityInfo.Pull); FillPanelDetails(Panels.Cache, PayloadActivityInfo.Cache); FillPanelDetails(Panels.Push, PayloadActivityInfo.Push); RowIndex++; };
407 Объявляет — TArray<FBackendStats> BackendStats = IVirtualizationSystem::Get().GetBackendStatistics();
408 Перебор — for (const FBackendStats& Stats : BackendStats)
410   Вызывает DisplayPayloadActivityInfo(Stats.ConfigName, Stats.PayloadActivity)
413 Объявляет — FPayloadActivityInfo AccumulatedPayloadAcitvityInfo = IVirtualizationSystem::Get().GetSystemStatistics();
415 Записывает в Color значение TitleColor
416 Записывает в Font значение TitleFont
418 Вызывает DisplayPayloadActivityInfo(FString("Total"), AccumulatedPayloadAcitvityInfo)
420 Возвращает Panel
```

<a id="sym-1146938"></a>

## SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090302

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 292 · function

```
SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090302(FText&& Label)
```

Лямбда AST · строки 292–343

```
291 Захват лямбды — [&]
293 Объявляет — TSharedPtr<SGridPanel> GridPanel;
295 Операция — Panel->AddSlot() .Padding(BorderPadding) .AutoWidth() [ SNew(SBorder) .Padding(BorderPadding) [ SAssignNew(GridPanel, SGridPanel) + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(MoveTemp(Label)) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Count", "Count")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Size", "Size (MiB)")) ] + SGridPanel::Slot(2, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin, 0.0f, TitleMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Time", "Avg (ms)")) ] ] ]
342 Возвращает GridPanel
```

<a id="sym-1146939"></a>

## SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090402

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 351 · function

```
SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090402(const FString& Name, const FPayloadActivityInfo& PayloadActivityInfo)
```

Лямбда AST с фрагментами · строки 351–405

```
350 Захват лямбды — [&StdMargin, &Color, &Font, &RowIndex, &Panels]
352 Операция — Panels.Names->AddSlot(0, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Left) .Text(FText::FromString(Name)) ]
362 Объявляет — auto FillPanelDetails = [&StdMargin, &Color, &Font, &RowIndex](TSharedPtr<SGridPanel>& Panel, const FPayloadActivityInfo::FActivity& Activity) { Panel->AddSlot(0, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(FString::Printf(TEXT("%" INT64_FMT), Activity.PayloadCount))) ]; const double TotalBytesMiB = static_cast<double>(Activity.TotalBytes) / (1024.0 * 1024.0); Panel->AddSlot(1, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(TotalBytesMiB))) ]; const double TotalTime = static_cast<double>(FPlatformTime::ToMilliseconds64(Activity.CyclesSpent)); const double Avg = Activity.PayloadCount > 0 ? TotalTime / static_cast<double>(Activity.PayloadCount) : 0.0; Panel->AddSlot(2, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(Avg))) ]; };
400 Вызывает FillPanelDetails(Panels.Pull, PayloadActivityInfo.Pull)
401 Вызывает FillPanelDetails(Panels.Cache, PayloadActivityInfo.Cache)
402 Вызывает FillPanelDetails(Panels.Push, PayloadActivityInfo.Push)
404 Операция — RowIndex++
```

<a id="sym-1146940"></a>

## SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090402::__anonda33e1090502

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.cpp, строка 363 · function

```
SVirtualAssetsStatisticsDialog::GetGridPanel::__anonda33e1090402::__anonda33e1090502(TSharedPtr<SGridPanel>& Panel, const FPayloadActivityInfo::FActivity& Activity)
```

Лямбда AST с фрагментами · строки 363–398

```
362 Захват лямбды — [&StdMargin, &Color, &Font, &RowIndex]
364 Операция — Panel->AddSlot(0, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(FString::Printf(TEXT("%" INT64_FMT), Activity.PayloadCount))) ]
374 Объявляет — const double TotalBytesMiB = static_cast<double>(Activity.TotalBytes) / (1024.0 * 1024.0);
376 Операция — Panel->AddSlot(1, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(TotalBytesMiB))) ]
386 Объявляет — const double TotalTime = static_cast<double>(FPlatformTime::ToMilliseconds64(Activity.CyclesSpent));
387 Объявляет — const double Avg = Activity.PayloadCount > 0 ? TotalTime / static_cast<double>(Activity.PayloadCount) : 0.0;
389 Операция — Panel->AddSlot(2, RowIndex) [ SNew(STextBlock) .Margin(StdMargin) .ColorAndOpacity(Color) .Font(Font) .Justification(ETextJustify::Center) .Text(FText::FromString(SingleDecimalFormat(Avg))) ]
```

<a id="sym-1146941"></a>

## SVirtualAssetsStatisticsDialog::SLATE_BEGIN_ARGS

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 21 · function

```
SVirtualAssetsStatisticsDialog::SLATE_BEGIN_ARGS(SVirtualAssetsStatisticsDialog)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1146942"></a>

## SVirtualAssetsStatisticsDialog::SLATE_END_ARGS

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 22 · prototype

```
SVirtualAssetsStatisticsDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1146943"></a>

## SVirtualAssetsStatisticsDialog::SVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 26 · prototype

```
SVirtualAssetsStatisticsDialog::SVirtualAssetsStatisticsDialog()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146929)

<a id="sym-1146944"></a>

## SVirtualAssetsStatisticsDialog::~SVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 27 · prototype

```
SVirtualAssetsStatisticsDialog::~SVirtualAssetsStatisticsDialog()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146930)

<a id="sym-1146945"></a>

## SVirtualAssetsStatisticsDialog::GetGridPanel

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 31 · prototype

```
TSharedRef<SWidget> SVirtualAssetsStatisticsDialog::GetGridPanel()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146937)

<a id="sym-1146946"></a>

## SVirtualAssetsStatisticsDialog::UpdateGridPanels

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 33 · prototype

```
EActiveTimerReturnType SVirtualAssetsStatisticsDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146933)

<a id="sym-1146947"></a>

## SVirtualAssetsStatisticsDialog::GetNotificationText

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 35 · prototype

```
FText SVirtualAssetsStatisticsDialog::GetNotificationText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1146948"></a>

## SVirtualAssetsStatisticsDialog::OnNotificationEvent

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 37 · prototype

```
void SVirtualAssetsStatisticsDialog::OnNotificationEvent(UE::Virtualization::IVirtualizationSystem::ENotification Notification,const FIoHash & PayloadId)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146931)

<a id="sym-1146949"></a>

## SVirtualAssetsStatisticsDialog::OnWarningReasonOk

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 38 · prototype

```
void SVirtualAssetsStatisticsDialog::OnWarningReasonOk()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146935)

<a id="sym-1146950"></a>

## SVirtualAssetsStatisticsDialog::OnWarningReasonIgnore

Source/Editor/VirtualizationEditor/Private/SVirtualAssetsStatistics.h, строка 39 · prototype

```
void SVirtualAssetsStatisticsDialog::OnWarningReasonIgnore()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146936)

<a id="sym-1146951"></a>

## UE::Virtualization::ValidatePayload

Source/Editor/VirtualizationEditor/Private/ValidatePackagePayloadsConsoleCommand.cpp, строка 14 · function

```
bool UE::Virtualization::ValidatePayload(FIoHash Id,FCompressedBuffer CompressedPayload)
```

AST · строки 14–44

```
16 Если (CompressedPayload.IsNull())
18   Вызывает UE_LOGF(LogVirtualization, Error, "\tCould not load payload '%ls'", *LexToString(Id))
19   Возвращает false
22 Если (CompressedPayload.GetRawHash() != Id)
24   Вызывает UE_LOGF(LogVirtualization, Error, "\tPayload '%ls' had the wrong hash (%ls) after loading", *LexToString(Id), *LexToString(CompressedPayload.GetRawHash()))
25   Возвращает false
28 Объявляет — FSharedBuffer UncompressedPayload = CompressedPayload.Decompress();
30 Если (UncompressedPayload.IsNull())
32   Вызывает UE_LOGF(LogVirtualization, Error, "\tCould not decompress payload '%ls'", *LexToString(Id))
33   Возвращает false
36 Объявляет — FIoHash UncompressedHash = FIoHash::HashBuffer(UncompressedPayload);
37 Если (UncompressedHash != Id)
39   Вызывает UE_LOGF(LogVirtualization, Error, "\tPayload '%ls' had the wrong hash (%ls) after decompression", *LexToString(Id), *LexToString(UncompressedHash))
40   Возвращает false
43 Возвращает true
```

<a id="sym-1146952"></a>

## UE::Virtualization::ValidatePackagePayloads

Source/Editor/VirtualizationEditor/Private/ValidatePackagePayloadsConsoleCommand.cpp, строка 45 · function

```
void UE::Virtualization::ValidatePackagePayloads(const TArray<FString> & Args)
```

AST · строки 45–115

```
47 Если (Args.IsEmpty())
49   Вызывает UE_LOGF(LogVirtualization, Error, "Command 'ValidatePackagePayloads' called without any arguments")
50   Завершает вызов без значения
53 Объявляет — TArray<TPair<FString, UE::FPackageTrailer>> Packages = LoadPackageTrailerFromArgs(Args);
55 Если (Packages.IsEmpty())
57   Вызывает UE_LOGF(LogVirtualization, Error, "Command 'ValidatePackagePayloads' failed to find any valid packages from the provided arguments")
58   Завершает вызов без значения
61 Перебор — for (const TPair<FString, UE::FPackageTrailer>& Package : Packages)
63   Объявляет — const FString& PackagePath = Package.Key;
64   Объявляет — const UE::FPackageTrailer& Trailer = Package.Value;
66   Вызывает UE_LOGF(LogVirtualization, Display, "Validating package '%ls'", *PackagePath)
68   Объявляет — int32 ValidLocalPayloads = 0;
69   Объявляет — TArray<FIoHash> LocalPayloads = Trailer.GetPayloads(EPayloadStorageType::Local);
71   Если (!LocalPayloads.IsEmpty())
73     Вызывает UE_LOGF(LogVirtualization, Display, "Checking Local Payloads...")
75     Объявляет — TUniquePtr<FArchive> Ar = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, Package.Key);
76     Вызывает check(Ar.IsValid())
78     Перебор — for (const FIoHash& Id : LocalPayloads)
80       Объявляет — FCompressedBuffer CompressedPayload = Trailer.LoadLocalPayload(Id, *Ar);
82       Если (ValidatePayload(Id, CompressedPayload))
84         Операция — ValidLocalPayloads++
89   Объявляет — int32 ValidVirtualizedPayloads = 0;
90   Объявляет — TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(EPayloadStorageType::Virtualized);
92   Если (!VirtualizedPayloads.IsEmpty())
94     Вызывает UE_LOGF(LogVirtualization, Display, "Checking Virtualized Payloads...")
96     Объявляет — TArray<FPullRequest> Requests = ToRequestArray(VirtualizedPayloads);
97     Вызывает IVirtualizationSystem::Get().PullData(Requests)
99     Вызывает check(Requests.Num() == VirtualizedPayloads.Num())
101     Цикл — for(int32 Index = 0; Index < VirtualizedPayloads.Num(); ++Index)
103       Объявляет — const FPullRequest& Request = Requests[Index];
105       Если (ValidatePayload(Request.GetIdentifier(), Request.GetPayload()))
107         Операция — ValidLocalPayloads++
112   Вызывает UE_CLOGF(!LocalPayloads.IsEmpty(), LogVirtualization, Display, "%d/%d local payloads are valid", ValidLocalPayloads, LocalPayloads.Num())
113   Вызывает UE_CLOGF(!VirtualizedPayloads.IsEmpty(), LogVirtualization, Display, "%d/%d virtualized payloads are valid", ValidVirtualizedPayloads, VirtualizedPayloads.Num())
```

<a id="sym-1146953"></a>

## UE::FIoHashToPackagesLookup::FIoHashToPackagesLookup

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 18 · function

```
UE::FIoHashToPackagesLookup::FIoHashToPackagesLookup(const TMap<FString,UE::FPackageTrailer> & InPackages)
```

AST · строки 18–33

```
20 Вызывает PackagePaths.SetNum(InPackages.Num())
22 Перебор — for (const TPair<FString, UE::FPackageTrailer>& Package : InPackages)
24   Объявляет — const int32 Index = PackagePaths.Num();
25   Вызывает PackagePaths.Add(Package.Key)
27   Объявляет — const TArray<FIoHash> VirtualizedPayloads = Package.Value.GetPayloads(UE::EPayloadStorageType::Virtualized);
28   Перебор — for (const FIoHash& Id : VirtualizedPayloads)
30     Вызывает PackageLookup.FindOrAdd(Id).Add(Index)
```

<a id="sym-1146954"></a>

## UE::FIoHashToPackagesLookup::PrintError

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 35 · function

```
void UE::FIoHashToPackagesLookup::PrintError(const FIoHash & Id,const TCHAR * ErrorMessage) const
```

AST · строки 35–46

```
37 Объявляет — TStringBuilder<1028> FinalMessage;
38 Операция — FinalMessage << TEXT("Payload ") << Id << TEXT(" - ") << ErrorMessage
40 Перебор — for (int32 PackageIndex : PackageLookup[Id])
42   Операция — FinalMessage << LINE_TERMINATOR << TEXT(" \t") << PackagePaths[PackageIndex]
45 Вызывает UE_LOGF(LogVirtualization, Error, "%ls", FinalMessage.ToString())
```

<a id="sym-1146955"></a>

## UValidateVirtualizedContentCommandlet::UValidateVirtualizedContentCommandlet

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 55 · function

```
UValidateVirtualizedContentCommandlet::UValidateVirtualizedContentCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–58

```
56 Инициализирует — : Super(ObjectInitializer)
57 Пустое тело функции.
```

<a id="sym-1146956"></a>

## UValidateVirtualizedContentCommandlet::Main

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 61 · function

```
int32 UValidateVirtualizedContentCommandlet::Main(const FString & Params)
```

AST · строки 61–107

```
63 Объявляет — using namespace UE::Virtualization;
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UValidateVirtualizedContentCommandlet)
67 Объявляет — TArray<FString> Tokens;
68 Объявляет — TArray<FString> Switches;
70 Вызывает ParseCommandLine(*Params, Tokens, Switches)
72 Объявляет — const bool bValidateContent = Switches.Contains(TEXT("ValidateContent"));
74 Вызывает UE_LOGF(LogVirtualization, Display, "Finding packages in the project...")
75 Объявляет — TArray<FString> PackagePaths = FindPackages(EFindPackageFlags::ExcludeEngineContent);
76 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d package(s)", PackagePaths.Num())
78 Объявляет — TMap<FString, UE::FPackageTrailer> Packages;
79 Объявляет — TSet<FIoHash> Payloads;
81 Вызывает UE_LOGF(LogVirtualization, Display, "Scanning package(s) for virtualized payloads...")
82 Вызывает FindVirtualizedPayloadsAndTrailers(PackagePaths, Packages, Payloads)
83 Вызывает UE_LOGF(LogVirtualization, Display, "Found %d virtualized package(s) with %d unique payload(s)", Packages.Num(), Payloads.Num())
85 Объявляет — UE::FIoHashToPackagesLookup PkgLookupTable(Packages);
87 Объявляет — int32 ErrorCount = 0;
88 Если (bValidateContent)
90   Записывает в ErrorCount значение ValidatePayloadContent(Packages, Payloads, PkgLookupTable)
92 Иначе
94   Записывает в ErrorCount значение ValidatePayloadsExists(Packages, Payloads)
97 Если (ErrorCount == 0)
99   Вызывает UE_LOGF(LogVirtualization, Display, "All virtualized payloads could be found in persistent storage")
100   Возвращает 0
102 Иначе
104   Вызывает UE_LOGF(LogVirtualization, Error, "%d/%d package(s) had at least one virtualized payload missing from persistent storage", ErrorCount, Packages.Num())
105   Возвращает 0
```

<a id="sym-1146957"></a>

## UValidateVirtualizedContentCommandlet::ValidatePayloadsExists

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 109 · function

```
int32 UValidateVirtualizedContentCommandlet::ValidatePayloadsExists(const TMap<FString,UE::FPackageTrailer> & Packages,const TSet<FIoHash> & Payloads)
```

AST · строки 109–163

```
111 Объявляет — using namespace UE::Virtualization;
113 Вызывает UE_LOGF(LogVirtualization, Display, "Validating payloads existence..")
115 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
117 Вызывает UE_LOGF(LogVirtualization, Display, "Querying the state of the virtualized payload(s) in persistent storage...")
118 Объявляет — TArray<EPayloadStatus> PayloadStatuses;
119 Если (System.QueryPayloadStatuses(Payloads.Array(), EStorageType::Persistent, PayloadStatuses) != EQueryResult::Success)
121   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to query the statuses of the payload(s)")
122   Возвращает 1
125 Объявляет — int32 ErrorCount = 0;
128 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ValidatePackages)
130 Вызывает UE_LOGF(LogVirtualization, Display, "Checking for missing payloads...")
132 Перебор — for (const TPair<FString, UE::FPackageTrailer>& Package : Packages)
134   Объявляет — bool bFoundErrors = false;
136   Объявляет — const UE::FPackageTrailer& Trailer = Package.Value;
137   Объявляет — const TArray<FIoHash> VirtualizedPayloads = Trailer.GetPayloads(UE::EPayloadStorageType::Virtualized);
139   Перебор — for (const FIoHash& PayloadId : VirtualizedPayloads)
141     Объявляет — const int32 Index = Payloads.FindId(PayloadId).AsInteger();
142     Если (PayloadStatuses[Index] == EPayloadStatus::FoundPartial)
145       Вызывает UE_LOGF(LogVirtualization, Error, "%ls: Payload '%ls' could not be found in all persistent backends", *Package.Key, *LexToString(PayloadId))
146       Записывает в bFoundErrors значение true
148     Иначе
148       Если (PayloadStatuses[Index] != EPayloadStatus::FoundAll)
150         Вызывает UE_LOGF(LogVirtualization, Error, "%ls: Payload '%ls' could not be found in any persistent backend", *Package.Key, *LexToString(PayloadId))
151         Записывает в bFoundErrors значение true
155   Если (bFoundErrors)
157     Операция — ErrorCount++
162 Возвращает ErrorCount
```

<a id="sym-1146958"></a>

## UValidateVirtualizedContentCommandlet::ValidatePayloadContent

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 165 · function

```
int32 UValidateVirtualizedContentCommandlet::ValidatePayloadContent(const TMap<FString,UE::FPackageTrailer> & Packages,const TSet<FIoHash> & Payloads,const UE::FIoHashToPackagesLookup & PkgLookupTable)
```

AST · строки 165–209

```
167 Вызывает UE_LOGF(LogVirtualization, Display, "Validating payloads existence and content...")
169 Объявляет — std::atomic<int32> ErrorCount = 0;
171 Объявляет — const int32 BatchSize = 64;
172 Вызывает UE::Virtualization::PullPayloadsThreaded(Payloads.Array(), BatchSize, TEXT("Validated"), [&PkgLookupTable , &ErrorCount](const UE::Virtualization::FPullRequest& Request) { if (!Request.IsSuccess() || Request.GetPayload().IsNull()) { PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("could not be pulled")); ErrorCount++; return; } if (Request.GetPayload().GetRawHash() != Request.GetIdentifier()) { PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("pulled a payload with the wrong hash")); ErrorCount++; return; } FSharedBuffer UncompressedPayload = Request.GetPayload().Decompress(); if (UncompressedPayload.IsNull()) { PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("could not be decompressed")); ErrorCount++; return; } if (FIoHash::HashBuffer(UncompressedPayload) != Request.GetIdentifier()) { PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("is corrupted")); ErrorCount++; return; } })
208 Возвращает ErrorCount
```

<a id="sym-1146959"></a>

## UValidateVirtualizedContentCommandlet::ValidatePayloadContent::__anon9df264ad0102

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.cpp, строка 173 · function

```
UValidateVirtualizedContentCommandlet::ValidatePayloadContent::__anon9df264ad0102(const UE::Virtualization::FPullRequest& Request)
```

Лямбда AST · строки 173–206

```
172 Захват лямбды — [&PkgLookupTable , &ErrorCount]
174 Если (!Request.IsSuccess() || Request.GetPayload().IsNull())
176   Вызывает PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("could not be pulled"))
178   Операция — ErrorCount++
179   Завершает вызов без значения
182 Если (Request.GetPayload().GetRawHash() != Request.GetIdentifier())
184   Вызывает PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("pulled a payload with the wrong hash"))
186   Операция — ErrorCount++
187   Завершает вызов без значения
190 Объявляет — FSharedBuffer UncompressedPayload = Request.GetPayload().Decompress();
191 Если (UncompressedPayload.IsNull())
193   Вызывает PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("could not be decompressed"))
195   Операция — ErrorCount++
196   Завершает вызов без значения
199 Если (FIoHash::HashBuffer(UncompressedPayload) != Request.GetIdentifier())
201   Вызывает PkgLookupTable.PrintError(Request.GetIdentifier(), TEXT("is corrupted"))
203   Операция — ErrorCount++
204   Завершает вызов без значения
```

<a id="sym-1146960"></a>

## UValidateVirtualizedContentCommandlet::Main

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.h, строка 41 · prototype

```
int32 UValidateVirtualizedContentCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146956)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146961"></a>

## UValidateVirtualizedContentCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.h, строка 44 · prototype

```
int32 UValidateVirtualizedContentCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146962"></a>

## UValidateVirtualizedContentCommandlet::ValidatePayloadsExists

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.h, строка 46 · prototype

```
int32 UValidateVirtualizedContentCommandlet::ValidatePayloadsExists(const TMap<FString,UE::FPackageTrailer> & Packages,const TSet<FIoHash> & Payloads)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146957)

<a id="sym-1146963"></a>

## UValidateVirtualizedContentCommandlet::ValidatePayloadContent

Source/Editor/VirtualizationEditor/Private/ValidateVirtualizedContentCommandlet.h, строка 48 · prototype

```
int32 UValidateVirtualizedContentCommandlet::ValidatePayloadContent(const TMap<FString,UE::FPackageTrailer> & Packages,const TSet<FIoHash> & Payloads,const UE::FIoHashToPackagesLookup & PkgLookupTable)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146958)

<a id="sym-1146964"></a>

## IMPLEMENT_MODULE

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FVirtualizationEditorModule,VirtualizationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1146965"></a>

## __anon9e1308430111::SetupMenuEntries

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 25 · function

```
void __anon9e1308430111::SetupMenuEntries()
```

Передаёт управление UE::Virtualization::SetupRehydrationContentMenuEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UE::Virtualization::SetupRehydrationContentMenuEntry()
```

<a id="sym-1146966"></a>

## FVirtualizationEditorModule::StartupModule

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 32 · function

```
void FVirtualizationEditorModule::StartupModule()
```

AST · строки 32–51

```
34 Объявляет — const FSlateIcon VirtaulAssetsStatisticsIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Statistics");
36 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(VirtualAssetsStatisticsTabName, FOnSpawnTab::CreateRaw(this, &FVirtualizationEditorModule::CreateVirtualAssetsStatisticsTab)) .SetDisplayName(LOCTEXT("VirtualAssetsStatisticsTabTitle", "Virtual Assets")) .SetTooltipText(LOCTEXT("VirtualAssetsStatisticsTabToolTipText", "Virtual Assets  Statistics")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetIcon(VirtaulAssetsStatisticsIcon)
42 Ветка препроцессора — #if WITH_RELOAD
44   Если (IsReloadActive() && FSlateApplication::IsInitialized())
46     Вызывает ShowVirtualAssetsStatisticsTab()
50 Вызывает SetupMenuEntries()
```

<a id="sym-1146967"></a>

## FVirtualizationEditorModule::ShutdownModule

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 53 · function

```
void FVirtualizationEditorModule::ShutdownModule()
```

AST · строки 53–64

```
55 Если (FSlateApplication::IsInitialized())
57   Если (VirtualAssetsStatisticsTab.IsValid())
59     Вызывает VirtualAssetsStatisticsTab.Pin()->RequestCloseTab()
62   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(VirtualAssetsStatisticsTabName)
```

<a id="sym-1146968"></a>

## FVirtualizationEditorModule::ShowVirtualAssetsStatisticsTab

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 66 · function

```
void FVirtualizationEditorModule::ShowVirtualAssetsStatisticsTab()
```

AST · строки 66–69

```
68 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(VirtualAssetsStatisticsTabName))
```

<a id="sym-1146969"></a>

## FVirtualizationEditorModule::CreateVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 71 · function

```
TSharedPtr<SWidget> FVirtualizationEditorModule::CreateVirtualAssetsStatisticsDialog()
```

Возвращает результат SNew с аргументами SVirtualAssetsStatisticsDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает SNew(SVirtualAssetsStatisticsDialog)
```

<a id="sym-1146970"></a>

## FVirtualizationEditorModule::CreateVirtualAssetsStatisticsTab

Source/Editor/VirtualizationEditor/Private/VirtualizationEditorModule.cpp, строка 76 · function

```
TSharedRef<SDockTab> FVirtualizationEditorModule::CreateVirtualAssetsStatisticsTab(const FSpawnTabArgs & Args)
```

AST · строки 76–83

```
78 Возвращает SAssignNew(VirtualAssetsStatisticsTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateVirtualAssetsStatisticsDialog().ToSharedRef() ]
```

<a id="sym-1146971"></a>

## UVirtualizeProjectCommandlet::UVirtualizeProjectCommandlet

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.cpp, строка 15 · function

```
UVirtualizeProjectCommandlet::UVirtualizeProjectCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1146972"></a>

## UVirtualizeProjectCommandlet::Main

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.cpp, строка 21 · function

```
int32 UVirtualizeProjectCommandlet::Main(const FString & Params)
```

AST · строки 21–83

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVirtualizeProjectCommandlet)
25 Если (!ParseCmdline(Params))
27   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to parse the command line correctly")
28   Возвращает -1
31 Вызывает UE_LOGF(LogVirtualization, Display, "Scanning for project packages...")
32 Объявляет — TArray<FString> Packages = UE::Virtualization::DiscoverPackages(Params, UE::Virtualization::EFindPackageFlags::ExcludeEngineContent);
33 Вызывает UE_LOGF(LogVirtualization, Display, "Virtualizing packages...")
35 Объявляет — UE::Virtualization::IVirtualizationSystem& System = UE::Virtualization::IVirtualizationSystem::Get();
36 Объявляет — UE::Virtualization::FVirtualizationResult Result = System.TryVirtualizePackages(Packages, UE::Virtualization::EVirtualizationOptions::Checkout);
37 Если (Result.WasSuccessful())
39   Вызывает UE_LOGF(LogVirtualization, Display, "Virtualized %d package(s)", Result.VirtualizedPackages.Num())
40   Если (!Result.CheckedOutPackages.IsEmpty())
42     Вызывает UE_LOGF(LogVirtualization, Display, "Checked out %d package(s) from revision control", Result.CheckedOutPackages.Num())
45   Если (bAutoCheckIn && !Result.CheckedOutPackages.IsEmpty())
47     Вызывает UE_LOGF(LogVirtualization, Display, "Attempting to check in modified packages to revision control...")
49     Объявляет — TArray<FString> CheckedOutPackages = SourceControlHelpers::PackageFilenames(Result.CheckedOutPackages);
51     Объявляет — FTextBuilder DescriptionBuilder;
52     Вызывает DescriptionBuilder.AppendLine(FText::FromString(TEXT("Virtualizing project packages - automated submit from the VirtualizeProject commandlet")))
54     Перебор — for (const FText& Line : Result.DescriptionTags)
56       Вызывает DescriptionBuilder.AppendLine(Line)
59     Объявляет — const FText CheckInDescription = DescriptionBuilder.ToText();
61     Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
62     Вызывает CheckInOperation->SetDescription(CheckInDescription)
64     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
65     Если (SourceControlProvider.Execute(CheckInOperation, CheckedOutPackages) == ECommandResult::Succeeded)
67       Вызывает UE_LOGF(LogVirtualization, Display, "Success! - %ls", *CheckInOperation->GetSuccessMessage().ToString())
69     Иначе
73       Вызывает UE_LOGF(LogVirtualization, Error, "Failed to check in the package(s) see the above LogSourceControl errors")
77   Возвращает 0
79 Иначе
81   Возвращает -1
```

<a id="sym-1146973"></a>

## UVirtualizeProjectCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.cpp, строка 85 · function

```
bool UVirtualizeProjectCommandlet::ParseCmdline(const FString & Params)
```

AST · строки 85–95

```
87 Объявляет — TArray<FString> Tokens;
88 Объявляет — TArray<FString> Switches;
90 Вызывает ParseCommandLine(*Params, Tokens, Switches)
92 Записывает в bAutoCheckIn значение Switches.Contains(TEXT("AutoCheckIn"))
94 Возвращает true
```

<a id="sym-1146974"></a>

## UVirtualizeProjectCommandlet::Main

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.h, строка 27 · prototype

```
int32 UVirtualizeProjectCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146972)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1146975"></a>

## UVirtualizeProjectCommandlet::StaticMain

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.h, строка 30 · prototype

```
int32 UVirtualizeProjectCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1146976"></a>

## UVirtualizeProjectCommandlet::ParseCmdline

Source/Editor/VirtualizationEditor/Private/VirtualizeProjectCommandlet.h, строка 32 · prototype

```
bool UVirtualizeProjectCommandlet::ParseCmdline(const FString & Params)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146973)

<a id="sym-1146977"></a>

## FVirtualizationEditorModule::StartupModule

Source/Editor/VirtualizationEditor/Public/VirtualizationEditorModule.h, строка 19 · prototype

```
void FVirtualizationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146966)

<a id="sym-1146978"></a>

## FVirtualizationEditorModule::ShutdownModule

Source/Editor/VirtualizationEditor/Public/VirtualizationEditorModule.h, строка 20 · prototype

```
void FVirtualizationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146967)

<a id="sym-1146979"></a>

## FVirtualizationEditorModule::ShowVirtualAssetsStatisticsTab

Source/Editor/VirtualizationEditor/Public/VirtualizationEditorModule.h, строка 22 · prototype

```
void FVirtualizationEditorModule::ShowVirtualAssetsStatisticsTab()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146968)

<a id="sym-1146980"></a>

## FVirtualizationEditorModule::CreateVirtualAssetsStatisticsDialog

Source/Editor/VirtualizationEditor/Public/VirtualizationEditorModule.h, строка 24 · prototype

```
TSharedPtr<SWidget> FVirtualizationEditorModule::CreateVirtualAssetsStatisticsDialog()
```

[Разбор связанной реализации](symbols-1147.md#sym-1146969)

<a id="sym-1146981"></a>

## FVirtualizationEditorModule::CreateVirtualAssetsStatisticsTab

Source/Editor/VirtualizationEditor/Public/VirtualizationEditorModule.h, строка 25 · prototype

```
TSharedRef<SDockTab> FVirtualizationEditorModule::CreateVirtualAssetsStatisticsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1147.md#sym-1146970)

<a id="sym-1146982"></a>

## IMPLEMENT_MODULE

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FWorkspaceMenuStructureModule,WorkspaceMenuStructure)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1146983"></a>

## FWorkspaceMenuStructure::GetStructureRoot

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 24 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetStructureRoot() const
```

Возвращает результат MenuRoot.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MenuRoot.ToSharedRef()
```

<a id="sym-1146984"></a>

## FWorkspaceMenuStructure::GetToolsStructureRoot

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 28 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetToolsStructureRoot() const
```

Возвращает результат ToolsMenuRoot.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает ToolsMenuRoot.ToSharedRef()
```

<a id="sym-1146985"></a>

## FWorkspaceMenuStructure::GetLevelEditorCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 33 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorCategory() const
```

Возвращает результат LevelEditorCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LevelEditorCategory.ToSharedRef()
```

<a id="sym-1146986"></a>

## FWorkspaceMenuStructure::GetLevelEditorViewportsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 38 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorViewportsCategory() const
```

Возвращает результат LevelEditorViewportsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LevelEditorViewportsCategory.ToSharedRef()
```

<a id="sym-1146987"></a>

## FWorkspaceMenuStructure::GetLevelEditorDetailsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 43 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorDetailsCategory() const
```

Возвращает результат LevelEditorDetailsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LevelEditorDetailsCategory.ToSharedRef()
```

<a id="sym-1146988"></a>

## FWorkspaceMenuStructure::GetLevelEditorModesCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 48 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorModesCategory() const
```

Возвращает результат LevelEditorModesCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LevelEditorModesCategory.ToSharedRef()
```

<a id="sym-1146989"></a>

## FWorkspaceMenuStructure::GetLevelEditorCinematicsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 53 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorCinematicsCategory() const
```

Возвращает результат LevelEditorCinematicsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LevelEditorCinematicsCategory.ToSharedRef()
```

<a id="sym-1146990"></a>

## FWorkspaceMenuStructure::GetLevelEditorMediaCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 58 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorMediaCategory() const
```

Возвращает результат LevelEditorMediaCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LevelEditorMediaCategory.ToSharedRef()
```

<a id="sym-1146991"></a>

## FWorkspaceMenuStructure::GetLevelEditorVirtualProductionCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 63 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorVirtualProductionCategory() const
```

Возвращает результат LevelEditorVirtualProductionCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LevelEditorVirtualProductionCategory.ToSharedRef()
```

<a id="sym-1146992"></a>

## FWorkspaceMenuStructure::GetLevelEditorWorldPartitionCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 68 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorWorldPartitionCategory() const
```

Возвращает результат LevelEditorWorldPartitionCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LevelEditorWorldPartitionCategory.ToSharedRef()
```

<a id="sym-1146993"></a>

## FWorkspaceMenuStructure::GetLevelEditorOutlinerCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 73 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetLevelEditorOutlinerCategory() const
```

Возвращает результат LevelEditorOutlinerCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LevelEditorOutlinerCategory.ToSharedRef()
```

<a id="sym-1146994"></a>

## FWorkspaceMenuStructure::GetToolsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 78 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetToolsCategory() const
```

Возвращает результат ToolsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает ToolsCategory.ToSharedRef()
```

<a id="sym-1146995"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsDebugCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 83 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsDebugCategory() const
```

Возвращает результат DeveloperToolsDebugCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает DeveloperToolsDebugCategory.ToSharedRef()
```

<a id="sym-1146996"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsLogCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 88 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsLogCategory() const
```

Возвращает результат DeveloperToolsLogCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает DeveloperToolsLogCategory.ToSharedRef()
```

<a id="sym-1146997"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsProfilingCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 93 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsProfilingCategory() const
```

Возвращает результат DeveloperToolsProfilingCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает DeveloperToolsProfilingCategory.ToSharedRef()
```

<a id="sym-1146998"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsAuditCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 98 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsAuditCategory() const
```

Возвращает результат DeveloperToolsAuditCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает DeveloperToolsAuditCategory.ToSharedRef()
```

<a id="sym-1146999"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsPlatformsCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 103 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsPlatformsCategory() const
```

Возвращает результат DeveloperToolsPlatformsCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает DeveloperToolsPlatformsCategory.ToSharedRef()
```

<a id="sym-1147000"></a>

## FWorkspaceMenuStructure::GetDeveloperToolsMiscCategory

Source/Editor/WorkspaceMenuStructure/Private/WorkspaceMenuStructureModule.cpp, строка 108 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceMenuStructure::GetDeveloperToolsMiscCategory() const
```

Возвращает результат DeveloperToolsMiscCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает DeveloperToolsMiscCategory.ToSharedRef()
```

