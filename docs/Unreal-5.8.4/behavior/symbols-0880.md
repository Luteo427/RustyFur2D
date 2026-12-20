# Записи 879001–880000

[По модулям](README.md) · [Предыдущий том](symbols-0879.md) · [Следующий том](symbols-0881.md)

<a id="sym-879001"></a>

## UDynamicMaterialInstanceThumbnailRenderer::Draw

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.h, строка 22 · prototype

```
void UDynamicMaterialInstanceThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,FRenderTarget * InRenderTarget,FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0879.md#sym-878998)

Комментарий исходника

```
~ Begin UThumbnailRenderer
```

<a id="sym-879002"></a>

## UDynamicMaterialInstanceThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.h, строка 24 · prototype

```
bool UDynamicMaterialInstanceThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878999)

<a id="sym-879003"></a>

## UDynamicMaterialInstanceThumbnailRenderer::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailRenderer.h, строка 28 · prototype

```
void UDynamicMaterialInstanceThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0879.md#sym-879000)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-879004"></a>

## FDynamicMaterialInstanceThumbnailScene::FDynamicMaterialInstanceThumbnailScene

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.cpp, строка 15 · function

```
FDynamicMaterialInstanceThumbnailScene::FDynamicMaterialInstanceThumbnailScene()
```

AST · строки 15–32

```
16 Инициализирует — : FThumbnailPreviewScene()
18 Записывает в bForceAllUsedMipsResident значение false
20 Объявляет — UWorld* World = GetWorld();
21 Вызывает check(World)
23 Объявляет — FActorSpawnParameters SpawnInfo;
24 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
25 Записывает в SpawnInfo.bNoFail значение true
26 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
27 Записывает в PreviewActor значение World->SpawnActor<AStaticMeshActor>(SpawnInfo)
29 Вызывает PreviewActor->GetStaticMeshComponent()->SetCanEverAffectNavigation(false)
30 Вызывает PreviewActor->GetStaticMeshComponent()->SetMobility(EComponentMobility::Movable)
31 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-879005"></a>

## FDynamicMaterialInstanceThumbnailScene::SetStaticMesh

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.cpp, строка 34 · function

```
void FDynamicMaterialInstanceThumbnailScene::SetStaticMesh(UStaticMesh * InStaticMesh)
```

AST · строки 34–64

```
36 Вызывает check(PreviewActor)
38 Объявляет — UStaticMeshComponent* StaticMeshComponent = PreviewActor->GetStaticMeshComponent();
39 Вызывает check(StaticMeshComponent)
41 Вызывает StaticMeshComponent->SetStaticMesh(InStaticMesh)
43 Если (InStaticMesh)
45   Объявляет — FTransform MeshTransform = FTransform::Identity;
47   Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), /* Sweep */ false)
50   Записывает в StaticMeshComponent->ForcedLodModel значение 1
52   Вызывает StaticMeshComponent->UpdateBounds()
55   Объявляет — const float BoundsZOffset = GetBoundsZOffset(StaticMeshComponent->Bounds);
57   Вызывает PreviewActor->SetActorLocation( -StaticMeshComponent->Bounds.Origin + FVector(0, 0, BoundsZOffset), /* Sweep */ false )
63 Вызывает StaticMeshComponent->RecreateRenderState_Concurrent()
```

<a id="sym-879006"></a>

## FDynamicMaterialInstanceThumbnailScene::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.cpp, строка 66 · function

```
void FDynamicMaterialInstanceThumbnailScene::SetDynamicMaterialInstance(UDynamicMaterialInstance * InMaterialInstance)
```

AST · строки 66–162

```
68 Вызывает check(PreviewActor)
70 Записывает в MaterialInstance значение InMaterialInstance
72 Объявляет — UStaticMeshComponent* StaticMeshComponent = PreviewActor->GetStaticMeshComponent();
73 Вызывает check(StaticMeshComponent)
75 Если (!InMaterialInstance)
77   Вызывает StaticMeshComponent->OverrideMaterials.Empty()
78   Завершает вызов без значения
81 Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
82 Вызывает check(Settings)
84 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(InMaterialInstance->ThumbnailInfo);
85 Объявляет — EThumbnailPrimType PrimitiveType = TPT_Plane;
87 Если (ThumbnailInfo && ThumbnailInfo->bUserModifiedShape)
89   Записывает в PrimitiveType значение ThumbnailInfo->PrimitiveType
91 Иначе
93   Выбор ветви — switch (Settings->ContentBrowserThumbnail.PreviewMesh)
95     Ветка default
96     Ветка EDMMaterialPreviewMesh::Plane
97       Записывает в PrimitiveType значение TPT_Plane
98       Выходит из ближайшего цикла или switch — break;
100     Ветка EDMMaterialPreviewMesh::Cube
101       Записывает в PrimitiveType значение TPT_Cube
102       Выходит из ближайшего цикла или switch — break;
104     Ветка EDMMaterialPreviewMesh::Sphere
105       Записывает в PrimitiveType значение TPT_Sphere
106       Выходит из ближайшего цикла или switch — break;
108     Ветка EDMMaterialPreviewMesh::Cylinder
109       Записывает в PrimitiveType значение TPT_Cylinder
110       Выходит из ближайшего цикла или switch — break;
112     Ветка EDMMaterialPreviewMesh::Custom
113       Записывает в PrimitiveType значение TPT_None
114       Выходит из ближайшего цикла или switch — break;
118 Выбор ветви — switch (PrimitiveType)
120   Ветка default
121   Ветка TPT_Plane
122     Вызывает SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorPlane)
123     Выходит из ближайшего цикла или switch — break;
125   Ветка TPT_Cube
126     Вызывает SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorCube)
127     Выходит из ближайшего цикла или switch — break;
129   Ветка TPT_Sphere
130     Вызывает SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorSphere)
131     Выходит из ближайшего цикла или switch — break;
133   Ветка TPT_Cylinder
134     Вызывает SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorCylinder)
135     Выходит из ближайшего цикла или switch — break;
137   Ветка TPT_None
139     Вызывает SetStaticMesh(Settings->CustomPreviewMesh.LoadSynchronous())
140     Выходит из ближайшего цикла или switch — break;
144 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
146 Если (!StaticMesh)
148   Вызывает StaticMeshComponent->OverrideMaterials.Empty()
149   Завершает вызов без значения
152 Объявляет — const int32 MaterialCount = StaticMesh->GetStaticMaterials().Num();
154 Вызывает StaticMeshComponent->OverrideMaterials.SetNumUninitialized(MaterialCount)
156 Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
158   Записывает в StaticMeshComponent->OverrideMaterials[Index] значение InMaterialInstance
161 Вызывает StaticMeshComponent->MarkRenderStateDirty()
```

<a id="sym-879007"></a>

## FDynamicMaterialInstanceThumbnailScene::GetViewMatrixParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.cpp, строка 164 · function

```
void FDynamicMaterialInstanceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 164–221

```
167 Вызывает check(MaterialInstance)
168 Вызывает check(PreviewActor)
169 Вызывает check(PreviewActor->GetStaticMeshComponent())
170 Вызывает check(PreviewActor->GetStaticMeshComponent()->GetStaticMesh())
172 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
174 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetStaticMeshComponent()->Bounds.SphereRadius * 1.15);
175 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
176 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
178 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(MaterialInstance->ThumbnailInfo);
180 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
182 Если (ThumbnailInfo)
184   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
186     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
189   Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
190   Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
191   Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
193 Иначе
195   Объявляет — const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>();
196   Вызывает check(Settings)
198   Выбор ветви — switch (Settings->ContentBrowserThumbnail.PreviewMesh)
200     Ветка EDMMaterialPreviewMesh::Plane
201     Ветка EDMMaterialPreviewMesh::Cylinder
202     Ветка EDMMaterialPreviewMesh::Sphere
203       Записывает в OutOrbitPitch значение 0.f
204       Записывает в OutOrbitYaw значение 0.f
205       Записывает в OutOrbitZoom значение TargetDistance
206       Выходит из ближайшего цикла или switch — break;
208     Ветка EDMMaterialPreviewMesh::Cube
209       Записывает в OutOrbitPitch значение -30.f
210       Записывает в OutOrbitYaw значение 30.f
211       Записывает в OutOrbitZoom значение TargetDistance
212       Выходит из ближайшего цикла или switch — break;
214     Ветка EDMMaterialPreviewMesh::Custom
215       Записывает в OutOrbitPitch значение -30.f
216       Записывает в OutOrbitYaw значение 152.f
217       Записывает в OutOrbitZoom значение TargetDistance - 409.f
218       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879008"></a>

## FDynamicMaterialInstanceThumbnailScene::FDynamicMaterialInstanceThumbnailScene

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.h, строка 15 · prototype

```
FDynamicMaterialInstanceThumbnailScene::FDynamicMaterialInstanceThumbnailScene()
```

[Разбор связанной реализации](symbols-0880.md#sym-879004)

<a id="sym-879009"></a>

## FDynamicMaterialInstanceThumbnailScene::SetStaticMesh

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.h, строка 18 · prototype

```
void FDynamicMaterialInstanceThumbnailScene::SetStaticMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0880.md#sym-879005)

Комментарий исходника

```
Sets the static mesh to render with.
```

<a id="sym-879010"></a>

## FDynamicMaterialInstanceThumbnailScene::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.h, строка 21 · prototype

```
void FDynamicMaterialInstanceThumbnailScene::SetDynamicMaterialInstance(UDynamicMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0880.md#sym-879006)

Комментарий исходника

```
Sets the Material Instance used on the mesh.
```

<a id="sym-879011"></a>

## FDynamicMaterialInstanceThumbnailScene::GetViewMatrixParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Utils/DynamicMaterialInstanceThumbnailScene.h, строка 25 · prototype

```
void FDynamicMaterialInstanceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879007)

Комментарий исходника

```
~ Begin FThumbnailPreviewScene
```

<a id="sym-879012"></a>

## FDMMaterialPreviewViewportClient::FDMMaterialPreviewViewportClient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 10 · function

```
FDMMaterialPreviewViewportClient::FDMMaterialPreviewViewportClient(const TSharedRef<SDMMaterialPreview> & InPreviewWidget,FAdvancedPreviewScene & InPreviewScene,TSharedRef<FEditorModeTools> InPreviewModeTools)
```

AST · строки 10–45

```
12 Инициализирует — : FEditorViewportClient(&*InPreviewModeTools, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InPreviewWidget))
15 Записывает в PreviewWidget значение InPreviewWidget
16 Записывает в PreviewModeTools значение InPreviewModeTools
18 Записывает в bDrawAxes значение false
21 Записывает в DrawHelper.bDrawPivot значение false
22 Записывает в DrawHelper.bDrawWorldBox значение false
23 Записывает в DrawHelper.bDrawKillZ значение false
24 Записывает в DrawHelper.bDrawGrid значение false
25 Записывает в DrawHelper.GridColorAxis значение FColor(80, 80, 80)
26 Записывает в DrawHelper.GridColorMajor значение FColor(72, 72, 72)
27 Записывает в DrawHelper.GridColorMinor значение FColor(64, 64, 64)
28 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
30 Вызывает SetViewMode(VMI_Lit)
31 Вызывает SetRealtime(true)
33 Вызывает EngineShowFlags.DisableAdvancedFeatures()
34 Вызывает EngineShowFlags.SetSnap(0)
35 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
36 Вызывает EngineShowFlags.SetPivot(false)
38 Вызывает OverrideNearClipPlane(1.0f)
39 Записывает в bUsingOrbitCamera значение true
42 Вызывает Widget->SetDefaultVisibility(false)
44 Записывает в AdvancedPreviewScene значение &InPreviewScene
```

<a id="sym-879013"></a>

## FDMMaterialPreviewViewportClient::FocusViewportOnBounds

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 47 · function

```
void FDMMaterialPreviewViewportClient::FocusViewportOnBounds(const FBoxSphereBounds & InBounds,bool bInInstant)
```

AST · строки 47–88

```
49 Объявляет — const FVector Position = InBounds.Origin;
50 Объявляет — float Radius = InBounds.SphereRadius;
52 Объявляет — float AspectToUse = AspectRatio;
53 Объявляет — FIntPoint ViewportSize = Viewport->GetSizeXY();
54 Если (!bUseControllingActorViewInfo && ViewportSize.X > 0 && ViewportSize.Y > 0)
56   Записывает в AspectToUse значение Viewport->GetDesiredAspectRatio()
59 Объявляет — constexpr bool bEnable = false;
60 Вызывает ToggleOrbitCamera(bEnable)
67 Если (AspectToUse > 1.0f)
69   Обновляет Radius операцией *= с AspectToUse
78 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(ViewFOV / 2.0f);
79 Объявляет — const float DistanceFromSphere = Radius / FMath::Sin(HalfFOVRadians);
80 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
81 Объявляет — FVector CameraOffsetVector = ViewTransform.GetRotation().Vector() * -DistanceFromSphere;
83 Вызывает ViewTransform.SetLookAt(Position)
84 Вызывает ViewTransform.TransitionToLocation(Position + CameraOffsetVector, EditorViewportWidget, bInInstant)
87 Вызывает Invalidate()
```

<a id="sym-879014"></a>

## FDMMaterialPreviewViewportClient::InputKey

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 90 · function

```
bool FDMMaterialPreviewViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 90–94

```
92 Возвращает FEditorViewportClient::InputKey(InEventArgs) || AdvancedPreviewScene->HandleInputKey(InEventArgs)
```

<a id="sym-879015"></a>

## FDMMaterialPreviewViewportClient::InputAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 96 · function

```
bool FDMMaterialPreviewViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 96–115

```
98 Объявляет — bool bResult = true;
100 Если (!bDisableInput)
102   Записывает в bResult значение AdvancedPreviewScene->HandleViewportInput(InEventArgs.Viewport, InEventArgs.InputDevice, InEventArgs.Key, InEventArgs.AmountDepressed, InEventArgs.DeltaTime, InEventArgs.NumSamples, InEventArgs.IsGamepad())
104   Если (bResult)
106     Вызывает Invalidate()
108   Иначе
110     Записывает в bResult значение FEditorViewportClient::InputAxis(InEventArgs)
114 Возвращает bResult
```

<a id="sym-879016"></a>

## FDMMaterialPreviewViewportClient::GetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 117 · function

```
FLinearColor FDMMaterialPreviewViewportClient::GetBackgroundColor() const
```

Возвращает результат AdvancedPreviewScene->GetBackgroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает AdvancedPreviewScene->GetBackgroundColor()
```

<a id="sym-879017"></a>

## FDMMaterialPreviewViewportClient::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 122 · function

```
void FDMMaterialPreviewViewportClient::Tick(float InDeltaSeconds)
```

AST · строки 122–134

```
124 Вызывает FEditorViewportClient::Tick(InDeltaSeconds)
127 Если (UWorld* World = PreviewScene->GetWorld())
129   Если (IsValid(World))
131     Вызывает World->Tick(LEVELTICK_All, InDeltaSeconds)
```

<a id="sym-879018"></a>

## FDMMaterialPreviewViewportClient::ShouldOrbitCamera

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.cpp, строка 136 · function

```
bool FDMMaterialPreviewViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-879019"></a>

## FDMMaterialPreviewViewportClient::FDMMaterialPreviewViewportClient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 17 · prototype

```
FDMMaterialPreviewViewportClient::FDMMaterialPreviewViewportClient(const TSharedRef<SDMMaterialPreview> & InPreviewWidget,FAdvancedPreviewScene & InPreviewScene,TSharedRef<FEditorModeTools> InPreviewModeTools)
```

[Разбор связанной реализации](symbols-0880.md#sym-879012)

<a id="sym-879020"></a>

## FDMMaterialPreviewViewportClient::FocusViewportOnBounds

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 26 · prototype

```
void FDMMaterialPreviewViewportClient::FocusViewportOnBounds(const FBoxSphereBounds & InBounds,bool bInInstant=false)
```

[Разбор связанной реализации](symbols-0880.md#sym-879013)

Комментарий исходника

```
Focuses the viewport to the center of the bounding box/sphere ensuring that the entire bounds are in view

@param InBounds   The bounds to focus
@param bInInstant Whether or not to focus the viewport instantly or over time
```

<a id="sym-879021"></a>

## FDMMaterialPreviewViewportClient::InputKey

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 29 · prototype

```
bool FDMMaterialPreviewViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0880.md#sym-879014)

Комментарий исходника

```
~ Begin FEditorViewportClient
```

<a id="sym-879022"></a>

## FDMMaterialPreviewViewportClient::InputAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 30 · prototype

```
bool FDMMaterialPreviewViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0880.md#sym-879015)

<a id="sym-879023"></a>

## FDMMaterialPreviewViewportClient::GetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 31 · prototype

```
FLinearColor FDMMaterialPreviewViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879016)

<a id="sym-879024"></a>

## FDMMaterialPreviewViewportClient::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 32 · prototype

```
void FDMMaterialPreviewViewportClient::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0880.md#sym-879017)

<a id="sym-879025"></a>

## FDMMaterialPreviewViewportClient::ShouldOrbitCamera

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/DMMaterialPreviewViewportClient.h, строка 33 · prototype

```
bool FDMMaterialPreviewViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879018)

<a id="sym-879026"></a>

## SDMMaterialEditor_Left::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.cpp, строка 15 · function

```
void SDMMaterialEditor_Left::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 15–24

```
17 Вызывает SDMMaterialEditor_LeftBase::Construct( SDMMaterialEditor_LeftBase::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879027"></a>

## SDMMaterialEditor_Left::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.cpp, строка 26 · function

```
TSharedRef<SWidget> SDMMaterialEditor_Left::CreateSlot_Left()
```

AST · строки 26–59

```
28 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
30 Объявляет — SVerticalBox::FSlot* MaterialPreviewSlotPtr = nullptr;
31 Объявляет — SVerticalBox::FSlot* PropertySelectorSlotPtr = nullptr;
33 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(MaterialPreviewSlotPtr) .AutoHeight() .Padding(0.f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(PropertySelectorSlotPtr) .FillHeight(1.0f) .Padding(0.f, 5.f, 0.f, 0.f) [ SNullWidget::NullWidget ] ];
55 Записывает в MaterialPreviewSlot значение TDMWidgetSlot<SWidget>(MaterialPreviewSlotPtr, CreateSlot_Preview())
56 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
58 Возвращает NewLeft
```

<a id="sym-879028"></a>

## SDMMaterialEditor_Left::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.cpp, строка 61 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_Left::CreateSlot_PropertySelector_Impl()
```

AST · строки 61–64

```
63 Возвращает SNew(SDMMaterialPropertySelector_Vertical, SharedThis(this))
```

<a id="sym-879029"></a>

## SDMMaterialEditor_Left::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.h, строка 9 · function

```
SDMMaterialEditor_Left::SLATE_BEGIN_ARGS(SDMMaterialEditor_Left)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879030"></a>

## SDMMaterialEditor_Left::~SDMMaterialEditor_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.h, строка 20 · prototype

```
SDMMaterialEditor_Left::~SDMMaterialEditor_Left()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879031"></a>

## SDMMaterialEditor_Left::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.h, строка 22 · prototype

```
void SDMMaterialEditor_Left::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879026)

<a id="sym-879032"></a>

## SDMMaterialEditor_Left::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_Left::CreateSlot_Left()
```

[Разбор связанной реализации](symbols-0880.md#sym-879027)

Комментарий исходника

```
~ Begin SDMMaterialEditor_LeftBase
```

<a id="sym-879033"></a>

## SDMMaterialEditor_Left::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_Left.h, строка 30 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_Left::CreateSlot_PropertySelector_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879028)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879034"></a>

## SDMMaterialEditor_LeftBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 18 · function

```
void SDMMaterialEditor_LeftBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 18–27

```
20 Вызывает SDMMaterialEditor::Construct( SDMMaterialEditor::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879035"></a>

## SDMMaterialEditor_LeftBase::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 29 · function

```
void SDMMaterialEditor_LeftBase::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

AST · строки 29–34

```
31 Вызывает SDMMaterialEditor::EditSlot_Impl(InSlot)
33 Вызывает RightSlot.Invalidate()
```

<a id="sym-879036"></a>

## SDMMaterialEditor_LeftBase::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 36 · function

```
void SDMMaterialEditor_LeftBase::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

AST · строки 36–44

```
38 Вызывает SDMMaterialEditor::EditComponent_Impl(InComponent)
40 Если (SelectionContext.bModeChanged)
42   Вызывает RightSlot.Invalidate()
```

<a id="sym-879037"></a>

## SDMMaterialEditor_LeftBase::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 46 · function

```
void SDMMaterialEditor_LeftBase::EditGlobalSettings_Impl()
```

AST · строки 46–54

```
48 Вызывает SDMMaterialEditor::EditGlobalSettings_Impl()
50 Если (SelectionContext.bModeChanged)
52   Вызывает RightSlot.Invalidate()
```

<a id="sym-879038"></a>

## SDMMaterialEditor_LeftBase::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 56 · function

```
void SDMMaterialEditor_LeftBase::EditProperties_Impl()
```

AST · строки 56–64

```
58 Вызывает SDMMaterialEditor::EditProperties_Impl()
60 Если (SelectionContext.bModeChanged)
62   Вызывает RightSlot.Invalidate()
```

<a id="sym-879039"></a>

## SDMMaterialEditor_LeftBase::ValidateSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 66 · function

```
void SDMMaterialEditor_LeftBase::ValidateSlots_Main()
```

AST · строки 66–77

```
68 Если (LeftSlot.HasBeenInvalidated())
70   Операция — LeftSlot << CreateSlot_Left()
73 Если (RightSlot.HasBeenInvalidated())
75   Операция — RightSlot << CreateSlot_Right()
```

<a id="sym-879040"></a>

## SDMMaterialEditor_LeftBase::ClearSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 79 · function

```
void SDMMaterialEditor_LeftBase::ClearSlots_Main()
```

AST · строки 79–83

```
81 Вызывает LeftSlot.ClearWidget()
82 Вызывает RightSlot.ClearWidget()
```

<a id="sym-879041"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 85 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Main()
```

AST · строки 85–109

```
87 Объявляет — SHorizontalBox::FSlot* LeftSlotPtr = nullptr;
88 Объявляет — SHorizontalBox::FSlot* RightSlotPtr = nullptr;
90 Объявляет — TSharedRef<SHorizontalBox> NewMain = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(LeftSlotPtr) .AutoWidth() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Expose(RightSlotPtr) .FillWidth(1.0f) [ SNullWidget::NullWidget ];
105 Записывает в LeftSlot значение TDMWidgetSlot<SWidget>(LeftSlotPtr, CreateSlot_Left())
106 Записывает в RightSlot значение TDMWidgetSlot<SWidget>(RightSlotPtr, CreateSlot_Right())
108 Возвращает NewMain
```

<a id="sym-879042"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 111 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Left()
```

AST · строки 111–144

```
113 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
115 Объявляет — SVerticalBox::FSlot* MaterialPreviewSlotPtr = nullptr;
116 Объявляет — SVerticalBox::FSlot* PropertySelectorSlotPtr = nullptr;
118 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(MaterialPreviewSlotPtr) .AutoHeight() .Padding(0.f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(PropertySelectorSlotPtr) .FillHeight(1.0f) .Padding(0.f, 5.f, 0.f, 0.f) [ SNullWidget::NullWidget ] ];
140 Записывает в MaterialPreviewSlot значение TDMWidgetSlot<SWidget>(MaterialPreviewSlotPtr, CreateSlot_Preview())
141 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
143 Возвращает NewLeft
```

<a id="sym-879043"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 146 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right()
```

AST · строки 146–185

```
148 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
150 Объявляет — const bool bHasSlotToEdit = SelectionContext.Slot.IsValid();
152 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::EditSlot && !bHasSlotToEdit)
154   Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::GlobalSettings
156 Иначе
156   Если (bHasSlotToEdit)
158     Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::EditSlot
161 Объявляет — TSharedPtr<SWidget> Content;
163 Выбор ветви — switch (SelectionContext.EditorMode)
165   Ветка default
166   Ветка EDMMaterialEditorMode::GlobalSettings
167     Записывает в Content значение CreateSlot_Right_GlobalSettings()
168     Выходит из ближайшего цикла или switch — break;
170   Ветка EDMMaterialEditorMode::Properties
171     Записывает в Content значение CreateSlot_Right_PropertyPreviews()
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EDMMaterialEditorMode::EditSlot
175     Записывает в Content значение CreateSlot_Right_EditSlot()
176     Выходит из ближайшего цикла или switch — break;
179 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(FMargin(0.f, 5.f)) [ Content.ToSharedRef() ]
```

<a id="sym-879044"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_GlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 187 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_GlobalSettings()
```

AST · строки 187–209

```
189 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
191 Объявляет — SScrollBox::FSlot* GlobalSettingsSlotPtr = nullptr;
193 Объявляет — TSharedRef<SBorder> NewRight = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) .Padding(0.f) [ SNew(SScrollBox) + SScrollBox::Slot() .Expose(GlobalSettingsSlotPtr) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNullWidget::NullWidget ] ];
206 Записывает в GlobalSettingsEditorSlot значение TDMWidgetSlot<SDMMaterialGlobalSettingsEditor>(GlobalSettingsSlotPtr, CreateSlot_GlobalSettingsEditor())
208 Возвращает NewRight
```

<a id="sym-879045"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_PropertyPreviews

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 211 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_PropertyPreviews()
```

AST · строки 211–233

```
213 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
215 Объявляет — SScrollBox::FSlot* PropertyPreviewsSlotPtr = nullptr;
217 Объявляет — TSharedRef<SBorder> NewRight = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) .Padding(0.f) [ SNew(SScrollBox) + SScrollBox::Slot() .Expose(PropertyPreviewsSlotPtr) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNullWidget::NullWidget ] ];
230 Записывает в MaterialPropertiesSlot значение TDMWidgetSlot<SDMMaterialProperties>(PropertyPreviewsSlotPtr, CreateSlot_MaterialProperties())
232 Возвращает NewRight
```

<a id="sym-879046"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.cpp, строка 235 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_EditSlot()
```

AST · строки 235–291

```
237 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
239 Объявляет — float SplitterValue = 0.5;
241 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
243   Записывает в SplitterValue значение Settings->SplitterLocation
246 Объявляет — TSharedPtr<SBorder> TopBox;
247 Объявляет — TSharedPtr<SBorder> BottomBox;
249 Объявляет — SSplitter::FSlot* ExplosedSlot = nullptr;
251 Объявляет — TSharedRef<SSplitter> NewRight = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(5.0f) .HitDetectionSplitterHandleSize(5.0f) .OnSplitterFinishedResizing(this, &SDMMaterialEditor_LeftBase::OnEditorSplitterResized) + SSplitter::Slot() .Expose(ExplosedSlot) .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(165) .Value(SplitterValue) [ SAssignNew(TopBox, SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) [ SNullWidget::NullWidget ] ] + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(60) .Value(1.f - SplitterValue) [ SAssignNew(BottomBox, SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) [ SNullWidget::NullWidget ] ];
286 Записывает в SplitterSlot значение ExplosedSlot
287 Записывает в SlotEditorSlot значение TDMWidgetSlot<SDMMaterialSlotEditor>(TopBox.ToSharedRef(), 0, CreateSlot_SlotEditor())
288 Записывает в ComponentEditorSlot значение TDMWidgetSlot<SDMMaterialComponentEditor>(BottomBox.ToSharedRef(), 0, CreateSlot_ComponentEditor())
290 Возвращает NewRight
```

<a id="sym-879047"></a>

## SDMMaterialEditor_LeftBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 9 · function

```
SDMMaterialEditor_LeftBase::SLATE_BEGIN_ARGS(SDMMaterialEditor_LeftBase)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879048"></a>

## SDMMaterialEditor_LeftBase::~SDMMaterialEditor_LeftBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 20 · prototype

```
SDMMaterialEditor_LeftBase::~SDMMaterialEditor_LeftBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879049"></a>

## SDMMaterialEditor_LeftBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 22 · prototype

```
void SDMMaterialEditor_LeftBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879034)

<a id="sym-879050"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 28 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Left()
```

[Разбор связанной реализации](symbols-0880.md#sym-879042)

<a id="sym-879051"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 30 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right()
```

[Разбор связанной реализации](symbols-0880.md#sym-879043)

<a id="sym-879052"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_GlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 32 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_GlobalSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879044)

<a id="sym-879053"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_PropertyPreviews

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 34 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_PropertyPreviews()
```

[Разбор связанной реализации](symbols-0880.md#sym-879045)

<a id="sym-879054"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Right_EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 36 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Right_EditSlot()
```

[Разбор связанной реализации](symbols-0880.md#sym-879046)

<a id="sym-879055"></a>

## SDMMaterialEditor_LeftBase::ValidateSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 39 · prototype

```
void SDMMaterialEditor_LeftBase::ValidateSlots_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879039)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879056"></a>

## SDMMaterialEditor_LeftBase::ClearSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 40 · prototype

```
void SDMMaterialEditor_LeftBase::ClearSlots_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879040)

<a id="sym-879057"></a>

## SDMMaterialEditor_LeftBase::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 41 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftBase::CreateSlot_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879041)

<a id="sym-879058"></a>

## SDMMaterialEditor_LeftBase::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 42 · prototype

```
void SDMMaterialEditor_LeftBase::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879035)

<a id="sym-879059"></a>

## SDMMaterialEditor_LeftBase::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 43 · prototype

```
void SDMMaterialEditor_LeftBase::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879036)

<a id="sym-879060"></a>

## SDMMaterialEditor_LeftBase::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 44 · prototype

```
void SDMMaterialEditor_LeftBase::EditGlobalSettings_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879037)

<a id="sym-879061"></a>

## SDMMaterialEditor_LeftBase::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftBase.h, строка 45 · prototype

```
void SDMMaterialEditor_LeftBase::EditProperties_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879038)

<a id="sym-879062"></a>

## SDMMaterialEditor_LeftSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.cpp, строка 13 · function

```
void SDMMaterialEditor_LeftSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 13–22

```
15 Вызывает SDMMaterialEditor_LeftBase::Construct( SDMMaterialEditor_LeftBase::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879063"></a>

## SDMMaterialEditor_LeftSlim::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.cpp, строка 24 · function

```
TSharedRef<SWidget> SDMMaterialEditor_LeftSlim::CreateSlot_Left()
```

AST · строки 24–45

```
26 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
28 Объявляет — SVerticalBox::FSlot* PropertySelectorSlotPtr = nullptr;
30 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(PropertySelectorSlotPtr) [ SNullWidget::NullWidget ] ];
42 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
44 Возвращает NewLeft
```

<a id="sym-879064"></a>

## SDMMaterialEditor_LeftSlim::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.cpp, строка 47 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_LeftSlim::CreateSlot_PropertySelector_Impl()
```

AST · строки 47–50

```
49 Возвращает SNew(SDMMaterialPropertySelector_VerticalSlim, SharedThis(this))
```

<a id="sym-879065"></a>

## SDMMaterialEditor_LeftSlim::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.h, строка 9 · function

```
SDMMaterialEditor_LeftSlim::SLATE_BEGIN_ARGS(SDMMaterialEditor_LeftSlim)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879066"></a>

## SDMMaterialEditor_LeftSlim::~SDMMaterialEditor_LeftSlim

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.h, строка 20 · prototype

```
SDMMaterialEditor_LeftSlim::~SDMMaterialEditor_LeftSlim()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879067"></a>

## SDMMaterialEditor_LeftSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.h, строка 22 · prototype

```
void SDMMaterialEditor_LeftSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879062)

<a id="sym-879068"></a>

## SDMMaterialEditor_LeftSlim::CreateSlot_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_LeftSlim::CreateSlot_Left()
```

[Разбор связанной реализации](symbols-0880.md#sym-879063)

Комментарий исходника

```
~ Begin SDMMaterialEditor_LeftBase
```

<a id="sym-879069"></a>

## SDMMaterialEditor_LeftSlim::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_LeftSlim.h, строка 30 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_LeftSlim::CreateSlot_PropertySelector_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879064)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879070"></a>

## SDMMaterialEditor_TopBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 16 · function

```
void SDMMaterialEditor_TopBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 16–25

```
18 Вызывает SDMMaterialEditor::Construct( SDMMaterialEditor::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879071"></a>

## SDMMaterialEditor_TopBase::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 27 · function

```
void SDMMaterialEditor_TopBase::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

AST · строки 27–32

```
29 Вызывает SDMMaterialEditor::EditSlot_Impl(InSlot)
31 Вызывает BottomSlot.Invalidate()
```

<a id="sym-879072"></a>

## SDMMaterialEditor_TopBase::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 34 · function

```
void SDMMaterialEditor_TopBase::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

AST · строки 34–42

```
36 Вызывает SDMMaterialEditor::EditComponent_Impl(InComponent)
38 Если (SelectionContext.bModeChanged)
40   Вызывает BottomSlot.Invalidate()
```

<a id="sym-879073"></a>

## SDMMaterialEditor_TopBase::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 44 · function

```
void SDMMaterialEditor_TopBase::EditGlobalSettings_Impl()
```

AST · строки 44–52

```
46 Вызывает SDMMaterialEditor::EditGlobalSettings_Impl()
48 Если (SelectionContext.bModeChanged)
50   Вызывает BottomSlot.Invalidate()
```

<a id="sym-879074"></a>

## SDMMaterialEditor_TopBase::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 54 · function

```
void SDMMaterialEditor_TopBase::EditProperties_Impl()
```

AST · строки 54–62

```
56 Вызывает SDMMaterialEditor::EditProperties_Impl()
58 Если (SelectionContext.bModeChanged)
60   Вызывает BottomSlot.Invalidate()
```

<a id="sym-879075"></a>

## SDMMaterialEditor_TopBase::ValidateSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 64 · function

```
void SDMMaterialEditor_TopBase::ValidateSlots_Main()
```

AST · строки 64–75

```
66 Если (TopSlot.HasBeenInvalidated())
68   Операция — TopSlot << CreateSlot_Top()
71 Если (BottomSlot.HasBeenInvalidated())
73   Операция — BottomSlot << CreateSlot_Bottom()
```

<a id="sym-879076"></a>

## SDMMaterialEditor_TopBase::ClearSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 77 · function

```
void SDMMaterialEditor_TopBase::ClearSlots_Main()
```

AST · строки 77–81

```
79 Вызывает TopSlot.ClearWidget()
80 Вызывает BottomSlot.ClearWidget()
```

<a id="sym-879077"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 83 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Main()
```

AST · строки 83–107

```
85 Объявляет — SVerticalBox::FSlot* TopSlotPtr = nullptr;
86 Объявляет — SVerticalBox::FSlot* BottomSlotPtr = nullptr;
88 Объявляет — TSharedRef<SVerticalBox> NewMain = SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(TopSlotPtr) .AutoHeight() [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(BottomSlotPtr) .FillHeight(1.0f) [ SNullWidget::NullWidget ];
103 Записывает в TopSlot значение TDMWidgetSlot<SWidget>(TopSlotPtr, CreateSlot_Top())
104 Записывает в BottomSlot значение TDMWidgetSlot<SWidget>(BottomSlotPtr, CreateSlot_Bottom())
106 Возвращает NewMain
```

<a id="sym-879078"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 109 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Top()
```

AST · строки 109–142

```
111 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
113 Объявляет — SVerticalBox::FSlot* MaterialPreviewSlotPtr = nullptr;
114 Объявляет — SVerticalBox::FSlot* PropertySelectorSlotPtr = nullptr;
116 Объявляет — TSharedRef<SWidget> NewTop = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(MaterialPreviewSlotPtr) .AutoHeight() .Padding(0.f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(PropertySelectorSlotPtr) .FillHeight(1.0f) .Padding(0.f, 5.f, 0.f, 0.f) [ SNullWidget::NullWidget ] ];
138 Записывает в MaterialPreviewSlot значение TDMWidgetSlot<SWidget>(MaterialPreviewSlotPtr, CreateSlot_Preview())
139 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
141 Возвращает NewTop
```

<a id="sym-879079"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 144 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom()
```

AST · строки 144–183

```
146 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
148 Объявляет — const bool bHasSlotToEdit = SelectionContext.Slot.IsValid();
150 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::EditSlot && !bHasSlotToEdit)
152   Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::GlobalSettings
154 Иначе
154   Если (bHasSlotToEdit)
156     Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::EditSlot
159 Объявляет — TSharedPtr<SWidget> Content;
161 Выбор ветви — switch (SelectionContext.EditorMode)
163   Ветка default
164   Ветка EDMMaterialEditorMode::GlobalSettings
165     Записывает в Content значение CreateSlot_Bottom_GlobalSettings()
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EDMMaterialEditorMode::Properties
169     Записывает в Content значение CreateSlot_Bottom_PropertyPreviews()
170     Выходит из ближайшего цикла или switch — break;
172   Ветка EDMMaterialEditorMode::EditSlot
173     Записывает в Content значение CreateSlot_Bottom_EditSlot()
174     Выходит из ближайшего цикла или switch — break;
177 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(FMargin(0.f, 5.f)) [ Content.ToSharedRef() ]
```

<a id="sym-879080"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_GlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 185 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_GlobalSettings()
```

AST · строки 185–207

```
187 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
189 Объявляет — SScrollBox::FSlot* GlobalSettingsSlotPtr = nullptr;
191 Объявляет — TSharedRef<SBorder> NewBottom = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) .Padding(0.f) [ SNew(SScrollBox) + SScrollBox::Slot() .Expose(GlobalSettingsSlotPtr) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNullWidget::NullWidget ] ];
204 Записывает в GlobalSettingsEditorSlot значение TDMWidgetSlot<SDMMaterialGlobalSettingsEditor>(GlobalSettingsSlotPtr, CreateSlot_GlobalSettingsEditor())
206 Возвращает NewBottom
```

<a id="sym-879081"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_PropertyPreviews

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 209 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_PropertyPreviews()
```

AST · строки 209–231

```
211 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
213 Объявляет — SScrollBox::FSlot* PropertyPreviewsSlotPtr = nullptr;
215 Объявляет — TSharedRef<SBorder> NewBottom = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) .Padding(0.f) [ SNew(SScrollBox) + SScrollBox::Slot() .Expose(PropertyPreviewsSlotPtr) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNullWidget::NullWidget ] ];
228 Записывает в MaterialPropertiesSlot значение TDMWidgetSlot<SDMMaterialProperties>(PropertyPreviewsSlotPtr, CreateSlot_MaterialProperties())
230 Возвращает NewBottom
```

<a id="sym-879082"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.cpp, строка 233 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_EditSlot()
```

AST · строки 233–289

```
235 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
237 Объявляет — float SplitterValue = 0.5;
239 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
241   Записывает в SplitterValue значение Settings->SplitterLocation
244 Объявляет — TSharedPtr<SBorder> TopBox;
245 Объявляет — TSharedPtr<SBorder> BottomBox;
247 Объявляет — SSplitter::FSlot* ExplosedSlot = nullptr;
249 Объявляет — TSharedRef<SSplitter> NewBottom = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(5.0f) .HitDetectionSplitterHandleSize(5.0f) .OnSplitterFinishedResizing(this, &SDMMaterialEditor_TopBase::OnEditorSplitterResized) + SSplitter::Slot() .Expose(ExplosedSlot) .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(165) .Value(SplitterValue) [ SAssignNew(TopBox, SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) [ SNullWidget::NullWidget ] ] + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(60) .Value(1.f - SplitterValue) [ SAssignNew(BottomBox, SBorder) .BorderImage(FAppStyle::GetBrush(EditorLightBackground)) [ SNullWidget::NullWidget ] ];
284 Записывает в SplitterSlot значение ExplosedSlot
285 Записывает в SlotEditorSlot значение TDMWidgetSlot<SDMMaterialSlotEditor>(TopBox.ToSharedRef(), 0, CreateSlot_SlotEditor())
286 Записывает в ComponentEditorSlot значение TDMWidgetSlot<SDMMaterialComponentEditor>(BottomBox.ToSharedRef(), 0, CreateSlot_ComponentEditor())
288 Возвращает NewBottom
```

<a id="sym-879083"></a>

## SDMMaterialEditor_TopBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 9 · function

```
SDMMaterialEditor_TopBase::SLATE_BEGIN_ARGS(SDMMaterialEditor_TopBase)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879084"></a>

## SDMMaterialEditor_TopBase::~SDMMaterialEditor_TopBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 20 · prototype

```
SDMMaterialEditor_TopBase::~SDMMaterialEditor_TopBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879085"></a>

## SDMMaterialEditor_TopBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 22 · prototype

```
void SDMMaterialEditor_TopBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879070)

<a id="sym-879086"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 28 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Top()
```

[Разбор связанной реализации](symbols-0880.md#sym-879078)

<a id="sym-879087"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 30 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom()
```

[Разбор связанной реализации](symbols-0880.md#sym-879079)

<a id="sym-879088"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_GlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 32 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_GlobalSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879080)

<a id="sym-879089"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_PropertyPreviews

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 34 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_PropertyPreviews()
```

[Разбор связанной реализации](symbols-0880.md#sym-879081)

<a id="sym-879090"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Bottom_EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 36 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Bottom_EditSlot()
```

[Разбор связанной реализации](symbols-0880.md#sym-879082)

<a id="sym-879091"></a>

## SDMMaterialEditor_TopBase::ValidateSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 39 · prototype

```
void SDMMaterialEditor_TopBase::ValidateSlots_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879075)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879092"></a>

## SDMMaterialEditor_TopBase::ClearSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 40 · prototype

```
void SDMMaterialEditor_TopBase::ClearSlots_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879076)

<a id="sym-879093"></a>

## SDMMaterialEditor_TopBase::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 41 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopBase::CreateSlot_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879077)

<a id="sym-879094"></a>

## SDMMaterialEditor_TopBase::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 42 · prototype

```
void SDMMaterialEditor_TopBase::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879071)

<a id="sym-879095"></a>

## SDMMaterialEditor_TopBase::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 43 · prototype

```
void SDMMaterialEditor_TopBase::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879072)

<a id="sym-879096"></a>

## SDMMaterialEditor_TopBase::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 44 · prototype

```
void SDMMaterialEditor_TopBase::EditGlobalSettings_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879073)

<a id="sym-879097"></a>

## SDMMaterialEditor_TopBase::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopBase.h, строка 45 · prototype

```
void SDMMaterialEditor_TopBase::EditProperties_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879074)

<a id="sym-879098"></a>

## SDMMaterialEditor_TopHorizontal::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.cpp, строка 14 · function

```
void SDMMaterialEditor_TopHorizontal::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 14–23

```
16 Вызывает SDMMaterialEditor_TopBase::Construct( SDMMaterialEditor_TopBase::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879099"></a>

## SDMMaterialEditor_TopHorizontal::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.cpp, строка 25 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopHorizontal::CreateSlot_Top()
```

AST · строки 25–58

```
27 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
29 Объявляет — SHorizontalBox::FSlot* MaterialPreviewSlotPtr = nullptr;
30 Объявляет — SHorizontalBox::FSlot* PropertySelectorSlotPtr = nullptr;
32 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f, 5.f, 5.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(MaterialPreviewSlotPtr) .AutoWidth() .Padding(0.f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Expose(PropertySelectorSlotPtr) .FillWidth(1.0f) .Padding(5.f, 0.f, 0.f, 0.f) [ SNullWidget::NullWidget ] ];
54 Записывает в MaterialPreviewSlot значение TDMWidgetSlot<SWidget>(MaterialPreviewSlotPtr, CreateSlot_Preview())
55 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
57 Возвращает NewLeft
```

<a id="sym-879100"></a>

## SDMMaterialEditor_TopHorizontal::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.cpp, строка 60 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopHorizontal::CreateSlot_PropertySelector_Impl()
```

AST · строки 60–63

```
62 Возвращает SNew(SDMMaterialPropertySelector_Wrap, SharedThis(this))
```

<a id="sym-879101"></a>

## SDMMaterialEditor_TopHorizontal::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.h, строка 9 · function

```
SDMMaterialEditor_TopHorizontal::SLATE_BEGIN_ARGS(SDMMaterialEditor_TopHorizontal)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879102"></a>

## SDMMaterialEditor_TopHorizontal::~SDMMaterialEditor_TopHorizontal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.h, строка 20 · prototype

```
SDMMaterialEditor_TopHorizontal::~SDMMaterialEditor_TopHorizontal()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879103"></a>

## SDMMaterialEditor_TopHorizontal::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.h, строка 22 · prototype

```
void SDMMaterialEditor_TopHorizontal::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879098)

<a id="sym-879104"></a>

## SDMMaterialEditor_TopHorizontal::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopHorizontal::CreateSlot_Top()
```

[Разбор связанной реализации](symbols-0880.md#sym-879099)

Комментарий исходника

```
~ Begin SDMMaterialEditor_TopBase
```

<a id="sym-879105"></a>

## SDMMaterialEditor_TopHorizontal::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopHorizontal.h, строка 30 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopHorizontal::CreateSlot_PropertySelector_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879100)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879106"></a>

## SDMMaterialEditor_TopSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.cpp, строка 13 · function

```
void SDMMaterialEditor_TopSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 13–22

```
15 Вызывает SDMMaterialEditor_TopBase::Construct( SDMMaterialEditor_TopBase::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879107"></a>

## SDMMaterialEditor_TopSlim::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.cpp, строка 24 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopSlim::CreateSlot_Top()
```

AST · строки 24–46

```
26 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
28 Объявляет — SHorizontalBox::FSlot* PropertySelectorSlotPtr = nullptr;
30 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(5.f, 5.f, 5.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(PropertySelectorSlotPtr) .FillWidth(1.0f) [ SNullWidget::NullWidget ] ];
43 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
45 Возвращает NewLeft
```

<a id="sym-879108"></a>

## SDMMaterialEditor_TopSlim::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.cpp, строка 48 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopSlim::CreateSlot_PropertySelector_Impl()
```

AST · строки 48–51

```
50 Возвращает SNew(SDMMaterialPropertySelector_WrapSlim, SharedThis(this))
```

<a id="sym-879109"></a>

## SDMMaterialEditor_TopSlim::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.h, строка 9 · function

```
SDMMaterialEditor_TopSlim::SLATE_BEGIN_ARGS(SDMMaterialEditor_TopSlim)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879110"></a>

## SDMMaterialEditor_TopSlim::~SDMMaterialEditor_TopSlim

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.h, строка 20 · prototype

```
SDMMaterialEditor_TopSlim::~SDMMaterialEditor_TopSlim()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879111"></a>

## SDMMaterialEditor_TopSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.h, строка 22 · prototype

```
void SDMMaterialEditor_TopSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879106)

<a id="sym-879112"></a>

## SDMMaterialEditor_TopSlim::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopSlim::CreateSlot_Top()
```

[Разбор связанной реализации](symbols-0880.md#sym-879107)

Комментарий исходника

```
~ Begin SDMMaterialEditor_TopBase
```

<a id="sym-879113"></a>

## SDMMaterialEditor_TopSlim::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopSlim.h, строка 30 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopSlim::CreateSlot_PropertySelector_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879108)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879114"></a>

## SDMMaterialEditor_TopVertical::SDMMaterialEditor_TopVertical

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 15 · function

```
SDMMaterialEditor_TopVertical::SDMMaterialEditor_TopVertical()
```

AST · строки 15–18

```
16 Инициализирует — : SplitterSlot_Top(nullptr)
17 Пустое тело функции.
```

<a id="sym-879115"></a>

## SDMMaterialEditor_TopVertical::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 20 · function

```
void SDMMaterialEditor_TopVertical::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 20–29

```
22 Вызывает SDMMaterialEditor_TopBase::Construct( SDMMaterialEditor_TopBase::FArguments() .MaterialModelBase(InArgs._MaterialModelBase) .MaterialProperty(InArgs._MaterialProperty) .PreviewMaterialModelBase(InArgs._PreviewMaterialModelBase), InDesignerWidget )
```

<a id="sym-879116"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 31 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopVertical::CreateSlot_Top()
```

AST · строки 31–64

```
33 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
35 Объявляет — SVerticalBox::FSlot* MaterialPreviewSlotPtr = nullptr;
36 Объявляет — SVerticalBox::FSlot* PropertySelectorSlotPtr = nullptr;
38 Объявляет — TSharedRef<SWidget> NewLeft = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(EditorDarkBackground)) .Padding(FMargin(5.f, 5.f, 5.f, 0.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(MaterialPreviewSlotPtr) .FillHeight(1.0f) .Padding(0.f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(PropertySelectorSlotPtr) .AutoHeight() .Padding(0.f, 5.f, 0.f, 0.f) [ SNullWidget::NullWidget ] ];
60 Записывает в MaterialPreviewSlot значение TDMWidgetSlot<SWidget>(MaterialPreviewSlotPtr, CreateSlot_Preview())
61 Записывает в PropertySelectorSlot значение TDMWidgetSlot<SDMMaterialPropertySelector>(PropertySelectorSlotPtr, CreateSlot_PropertySelector())
63 Возвращает NewLeft
```

<a id="sym-879117"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 66 · function

```
TSharedRef<SWidget> SDMMaterialEditor_TopVertical::CreateSlot_Main()
```

AST · строки 66–119

```
68 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
70 Объявляет — float SplitterValue = 0.333f;
72 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
74   Записывает в SplitterValue значение Settings->PreviewSplitterLocation
77 Объявляет — SSplitter::FSlot* SplitterSlotPtr = nullptr;
78 Объявляет — SSplitter::FSlot* BottomSlotPtr = nullptr;
79 Объявляет — TSharedPtr<SBox> TopBox;
81 Объявляет — TSharedRef<SSplitter> NewMain = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(5.0f) .HitDetectionSplitterHandleSize(5.0f) .OnSplitterFinishedResizing(this, &SDMMaterialEditor_TopVertical::OnTopSplitterResized) + SSplitter::Slot() .Expose(SplitterSlotPtr) .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(100) .Value(SplitterValue) [ SAssignNew(TopBox, SBox) .VAlign(EVerticalAlignment::VAlign_Fill) .Clipping(EWidgetClipping::ClipToBoundsAlways) [ SNullWidget::NullWidget ] ] + SSplitter::Slot() .Expose(BottomSlotPtr) .Resizable(true) .SizeRule(SSplitter::ESizeRule::FractionOfParent) .MinSize(250) .Value(1.f - SplitterValue) [ SNullWidget::NullWidget ];
114 Записывает в SplitterSlot_Top значение SplitterSlotPtr
115 Записывает в TopSlot значение TDMWidgetSlot<SWidget>(TopBox.ToSharedRef(), 0, CreateSlot_Top())
116 Записывает в BottomSlot значение TDMWidgetSlot<SWidget>(BottomSlotPtr, CreateSlot_Bottom())
118 Возвращает NewMain
```

<a id="sym-879118"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 121 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopVertical::CreateSlot_PropertySelector_Impl()
```

AST · строки 121–124

```
123 Возвращает SNew(SDMMaterialPropertySelector_Wrap, SharedThis(this))
```

<a id="sym-879119"></a>

## SDMMaterialEditor_TopVertical::OnTopSplitterResized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.cpp, строка 126 · function

```
void SDMMaterialEditor_TopVertical::OnTopSplitterResized()
```

AST · строки 126–137

```
128 Если (SplitterSlot_Top)
130   Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
132     Объявляет — const float SplitterLocation = static_cast<SSplitter::FSlot*>(SplitterSlot_Top)->GetSizeValue();
133     Записывает в Settings->PreviewSplitterLocation значение SplitterLocation
134     Вызывает Settings->SaveConfig()
```

<a id="sym-879120"></a>

## SDMMaterialEditor_TopVertical::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 9 · function

```
SDMMaterialEditor_TopVertical::SLATE_BEGIN_ARGS(SDMMaterialEditor_TopVertical)
```

AST · строки 9–13

```
10 Инициализирует — : _MaterialModelBase(nullptr) , _MaterialProperty(TOptional<FDMObjectMaterialProperty>()) , _PreviewMaterialModelBase(nullptr)
13 Пустое тело функции.
```

<a id="sym-879121"></a>

## SDMMaterialEditor_TopVertical::SDMMaterialEditor_TopVertical

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 20 · prototype

```
SDMMaterialEditor_TopVertical::SDMMaterialEditor_TopVertical()
```

[Разбор связанной реализации](symbols-0880.md#sym-879114)

<a id="sym-879122"></a>

## SDMMaterialEditor_TopVertical::~SDMMaterialEditor_TopVertical

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 22 · prototype

```
SDMMaterialEditor_TopVertical::~SDMMaterialEditor_TopVertical()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879123"></a>

## SDMMaterialEditor_TopVertical::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 24 · prototype

```
void SDMMaterialEditor_TopVertical::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879115)

<a id="sym-879124"></a>

## SDMMaterialEditor_TopVertical::OnTopSplitterResized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 29 · prototype

```
void SDMMaterialEditor_TopVertical::OnTopSplitterResized()
```

[Разбор связанной реализации](symbols-0880.md#sym-879119)

<a id="sym-879125"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_Top

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 32 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopVertical::CreateSlot_Top()
```

[Разбор связанной реализации](symbols-0880.md#sym-879116)

Комментарий исходника

```
~ Begin SDMMaterialEditor_TopBase
```

<a id="sym-879126"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 36 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor_TopVertical::CreateSlot_Main()
```

[Разбор связанной реализации](symbols-0880.md#sym-879117)

Комментарий исходника

```
~ Begin SDMMaterialEditor
```

<a id="sym-879127"></a>

## SDMMaterialEditor_TopVertical::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/EditorLayouts/SDMMaterialEditor_TopVertical.h, строка 37 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor_TopVertical::CreateSlot_PropertySelector_Impl()
```

[Разбор связанной реализации](symbols-0880.md#sym-879118)

<a id="sym-879128"></a>

## SDMMaterialPropertySelector_Vertical::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.cpp, строка 17 · function

```
void SDMMaterialPropertySelector_Vertical::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 17–23

```
19 Вызывает SDMMaterialPropertySelector_VerticalBase::Construct( SDMMaterialPropertySelector_VerticalBase::FArguments(), InEditorWidget )
```

<a id="sym-879129"></a>

## SDMMaterialPropertySelector_Vertical::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.cpp, строка 25 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_Vertical::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

AST · строки 25–65

```
27 Объявляет — const FText ButtonText = GetSelectButtonText(InPage, /* Short Name */ false);
28 Объявляет — const FText ToolTip = GetButtonToolTip(InPage);
30 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f) .IsEnabled(this, &SDMMaterialPropertySelector_Vertical::GetPropertySelectEnabled, InPage) .IsChecked(this, &SDMMaterialPropertySelector_Vertical::GetPropertySelectState, InPage) .OnCheckStateChanged(this, &SDMMaterialPropertySelector_Vertical::OnPropertySelectStateChanged, InPage) .ToolTipText(ToolTip) .Content() [ SNew(SBox) .WidthOverride(135.f) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SDMMaterialPropertySelector_Vertical::GetPropertySelectButtonChipColor, InPage) .DesiredSizeOverride(FVector2D(8, 17)) ] +SHorizontalBox::Slot() .Padding(5.f, 4.f) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ButtonText) ] ] ]
```

<a id="sym-879130"></a>

## SDMMaterialPropertySelector_Vertical::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.h, строка 11 · function

```
SDMMaterialPropertySelector_Vertical::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_Vertical)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-879131"></a>

## SDMMaterialPropertySelector_Vertical::~SDMMaterialPropertySelector_Vertical

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.h, строка 15 · prototype

```
SDMMaterialPropertySelector_Vertical::~SDMMaterialPropertySelector_Vertical()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879132"></a>

## SDMMaterialPropertySelector_Vertical::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.h, строка 17 · prototype

```
void SDMMaterialPropertySelector_Vertical::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879128)

<a id="sym-879133"></a>

## SDMMaterialPropertySelector_Vertical::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Vertical.h, строка 21 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_Vertical::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879129)

Комментарий исходника

```
~ Begin SDMMaterialPropertySelector
```

<a id="sym-879134"></a>

## SDMMaterialPropertySelector_VerticalBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.cpp, строка 16 · function

```
void SDMMaterialPropertySelector_VerticalBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 16–22

```
18 Вызывает SDMMaterialPropertySelector::Construct( SDMMaterialPropertySelector::FArguments(), InEditorWidget )
```

<a id="sym-879135"></a>

## SDMMaterialPropertySelector_VerticalBase::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.cpp, строка 24 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalBase::CreateSlot_PropertyList()
```

AST · строки 24–155

```
26 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
28 Объявляет — TSharedRef<SGridPanel> NewSlotList = SNew(SGridPanel) .FillColumn(PropertySelectorColumns::Select, 1.f);
31 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
33 Если (!EditorOnlyData)
35   Возвращает NewSlotList
38 Объявляет — const FMargin Padding = FMargin(0.f, 1.f);
40 Объявляет — int32 Row = 0;
42 Операция — NewSlotList->AddSlot(PropertySelectorColumns::Select, Row) .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::GlobalSettings) ]
48 Операция — ++Row
50 Операция — NewSlotList->AddSlot(PropertySelectorColumns::Select, Row) .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::Properties) ]
56 Операция — ++Row
59 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
61   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
63     Переходит к следующей итерации — continue;
67   Если (!PropertyPair.Value->IsValidForModel(*EditorOnlyData))
69     Переходит к следующей итерации — continue;
73   Если (!PropertyPair.Value->IsEnabled() || !EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
75     Переходит к следующей итерации — continue;
78   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Enable, Row) [ CreateSlot_EnabledButton(PropertyPair.Key) ]
83   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Select, Row) .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
89   Операция — ++Row
93 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
95   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
97     Переходит к следующей итерации — continue;
101   Если (!PropertyPair.Value->IsValidForModel(*EditorOnlyData))
103     Переходит к следующей итерации — continue;
107   Если (PropertyPair.Value->IsEnabled() && EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
109     Переходит к следующей итерации — continue;
112   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Enable, Row) [ CreateSlot_EnabledButton(PropertyPair.Key) ]
117   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Select, Row) .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
123   Операция — ++Row
127 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
129   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
131     Переходит к следующей итерации — continue;
135   Если (PropertyPair.Value->IsValidForModel(*EditorOnlyData))
137     Переходит к следующей итерации — continue;
140   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Enable, Row) [ CreateSlot_EnabledButton(PropertyPair.Key) ]
145   Операция — NewSlotList->AddSlot(PropertySelectorColumns::Select, Row) .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
151   Операция — ++Row
154 Возвращает NewSlotList
```

<a id="sym-879136"></a>

## SDMMaterialPropertySelector_VerticalBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.h, строка 9 · function

```
SDMMaterialPropertySelector_VerticalBase::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_VerticalBase)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-879137"></a>

## SDMMaterialPropertySelector_VerticalBase::~SDMMaterialPropertySelector_VerticalBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.h, строка 13 · prototype

```
SDMMaterialPropertySelector_VerticalBase::~SDMMaterialPropertySelector_VerticalBase()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879138"></a>

## SDMMaterialPropertySelector_VerticalBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.h, строка 15 · prototype

```
void SDMMaterialPropertySelector_VerticalBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879134)

<a id="sym-879139"></a>

## SDMMaterialPropertySelector_VerticalBase::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalBase.h, строка 19 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalBase::CreateSlot_PropertyList()
```

[Разбор связанной реализации](symbols-0880.md#sym-879135)

Комментарий исходника

```
~ Begin SDMMaterialPropertySelector
```

<a id="sym-879140"></a>

## SDMMaterialPropertySelector_VerticalSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.cpp, строка 19 · function

```
void SDMMaterialPropertySelector_VerticalSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 19–25

```
21 Вызывает SDMMaterialPropertySelector_VerticalBase::Construct( SDMMaterialPropertySelector_VerticalBase::FArguments(), InEditorWidget )
```

<a id="sym-879141"></a>

## SDMMaterialPropertySelector_VerticalSlim::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.cpp, строка 27 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalSlim::CreateSlot_PropertyList()
```

AST · строки 27–145

```
29 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
31 Объявляет — TSharedRef<SVerticalBox> NewSlotList = SNew(SVerticalBox);
33 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
35 Если (!EditorOnlyData)
37   Возвращает NewSlotList
40 Объявляет — const FMargin Padding = FMargin(0.f, 1.f);
42 Объявляет — TSharedRef<SWidget> PreviewButton = CreateSlot_SelectButton(FDMMaterialEditorPage::Preview);
43 Вызывает SetupMaterialPreviewButton(PreviewButton)
45 Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ PreviewButton ]
52 Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::GlobalSettings) ]
59 Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::Properties) ]
67 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
69   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
71     Переходит к следующей итерации — continue;
75   Если (!PropertyPair.Value->IsValidForModel(*EditorOnlyData))
77     Переходит к следующей итерации — continue;
81   Если (!PropertyPair.Value->IsEnabled() || !EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
83     Переходит к следующей итерации — continue;
86   Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
95 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
97   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
99     Переходит к следующей итерации — continue;
103   Если (!PropertyPair.Value->IsValidForModel(*EditorOnlyData))
105     Переходит к следующей итерации — continue;
109   Если (PropertyPair.Value->IsEnabled() && EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
111     Переходит к следующей итерации — continue;
114   Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
123 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
125   Если (!PropertyPair.Value || IsCustomMaterialProperty(PropertyPair.Key))
127     Переходит к следующей итерации — continue;
131   Если (PropertyPair.Value->IsValidForModel(*EditorOnlyData))
133     Переходит к следующей итерации — continue;
136   Операция — NewSlotList->AddSlot() .AutoHeight() .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
144 Возвращает NewSlotList
```

<a id="sym-879142"></a>

## SDMMaterialPropertySelector_VerticalSlim::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.cpp, строка 147 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalSlim::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

AST · строки 147–187

```
149 Объявляет — const FText ButtonText = GetSelectButtonText(InPage, /* Short Name */ true);
150 Объявляет — const FText ToolTip = GetButtonToolTip(InPage);
152 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f) .IsEnabled(this, &SDMMaterialPropertySelector_VerticalSlim::GetPropertySelectEnabled, InPage) .IsChecked(this, &SDMMaterialPropertySelector_VerticalSlim::GetPropertySelectState, InPage) .OnCheckStateChanged(this, &SDMMaterialPropertySelector_VerticalSlim::OnPropertySelectStateChanged, InPage) .ToolTipText(ToolTip) .Content() [ SNew(SBox) .WidthOverride(45.f) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SDMMaterialPropertySelector_VerticalSlim::GetPropertySelectButtonChipColor, InPage) .DesiredSizeOverride(FVector2D(8, 17)) ] +SHorizontalBox::Slot() .Padding(2.f, 4.f) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ButtonText) ] ] ]
```

<a id="sym-879143"></a>

## SDMMaterialPropertySelector_VerticalSlim::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.h, строка 11 · function

```
SDMMaterialPropertySelector_VerticalSlim::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_VerticalSlim)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-879144"></a>

## SDMMaterialPropertySelector_VerticalSlim::~SDMMaterialPropertySelector_VerticalSlim

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.h, строка 15 · prototype

```
SDMMaterialPropertySelector_VerticalSlim::~SDMMaterialPropertySelector_VerticalSlim()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879145"></a>

## SDMMaterialPropertySelector_VerticalSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.h, строка 17 · prototype

```
void SDMMaterialPropertySelector_VerticalSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879140)

<a id="sym-879146"></a>

## SDMMaterialPropertySelector_VerticalSlim::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.h, строка 21 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalSlim::CreateSlot_PropertyList()
```

[Разбор связанной реализации](symbols-0880.md#sym-879141)

Комментарий исходника

```
~ Begin SDMMaterialPropertySelector
```

<a id="sym-879147"></a>

## SDMMaterialPropertySelector_VerticalSlim::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_VerticalSlim.h, строка 22 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_VerticalSlim::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879142)

<a id="sym-879148"></a>

## SDMMaterialPropertySelector_Wrap::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Wrap.cpp, строка 7 · function

```
void SDMMaterialPropertySelector_Wrap::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 7–13

```
9 Вызывает SDMMaterialPropertySelector_WrapBase::Construct( SDMMaterialPropertySelector_WrapBase::FArguments(), InEditorWidget )
```

<a id="sym-879149"></a>

## SDMMaterialPropertySelector_Wrap::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Wrap.h, строка 9 · function

```
SDMMaterialPropertySelector_Wrap::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_Wrap)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-879150"></a>

## SDMMaterialPropertySelector_Wrap::~SDMMaterialPropertySelector_Wrap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Wrap.h, строка 13 · prototype

```
SDMMaterialPropertySelector_Wrap::~SDMMaterialPropertySelector_Wrap()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879151"></a>

## SDMMaterialPropertySelector_Wrap::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_Wrap.h, строка 15 · prototype

```
void SDMMaterialPropertySelector_Wrap::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879148)

<a id="sym-879152"></a>

## SDMMaterialPropertySelector_WrapBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.cpp, строка 20 · function

```
void SDMMaterialPropertySelector_WrapBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 20–26

```
22 Вызывает SDMMaterialPropertySelector::Construct( SDMMaterialPropertySelector::FArguments(), InEditorWidget )
```

<a id="sym-879153"></a>

## SDMMaterialPropertySelector_WrapBase::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.cpp, строка 28 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapBase::CreateSlot_PropertyList()
```

AST · строки 28–74

```
30 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
32 Объявляет — TSharedRef<SWrapBox> NewSlotList = SNew(SWrapBox) .InnerSlotPadding(FVector2D(6.f, 3.f)) .UseAllottedSize(true);
36 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
38 Если (!EditorOnlyData)
40   Возвращает NewSlotList
43 Объявляет — const FMargin Padding = FMargin(0.f, 1.f);
45 Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::GlobalSettings) ]
51 Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::Properties) ]
57 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
59   Если (!PropertyPair.Value || !PropertyPair.Value->IsEnabled() || IsCustomMaterialProperty(PropertyPair.Key) || !PropertyPair.Value->IsValidForModel(*EditorOnlyData) || !EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
63     Переходит к следующей итерации — continue;
66   Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
73 Возвращает NewSlotList
```

<a id="sym-879154"></a>

## SDMMaterialPropertySelector_WrapBase::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.cpp, строка 76 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapBase::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

AST · строки 76–112

```
78 Объявляет — const FText ButtonText = GetSelectButtonText(InPage, /* Short Name */ false);
79 Объявляет — const FText ToolTip = GetButtonToolTip(InPage);
81 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f) .IsEnabled(this, &SDMMaterialPropertySelector_WrapBase::GetPropertySelectEnabled, InPage) .IsChecked(this, &SDMMaterialPropertySelector_WrapBase::GetPropertySelectState, InPage) .OnCheckStateChanged(this, &SDMMaterialPropertySelector_WrapBase::OnPropertySelectStateChanged, InPage) .ToolTipText(ToolTip) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SDMMaterialPropertySelector_WrapBase::GetPropertySelectButtonChipColor, InPage) .DesiredSizeOverride(FVector2D(8, 17)) ] +SHorizontalBox::Slot() .Padding(4.f, 4.f) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ButtonText) .Justification(ETextJustify::Center) ] ]
```

<a id="sym-879155"></a>

## SDMMaterialPropertySelector_WrapBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.h, строка 11 · function

```
SDMMaterialPropertySelector_WrapBase::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_WrapBase)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-879156"></a>

## SDMMaterialPropertySelector_WrapBase::~SDMMaterialPropertySelector_WrapBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.h, строка 15 · prototype

```
SDMMaterialPropertySelector_WrapBase::~SDMMaterialPropertySelector_WrapBase()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879157"></a>

## SDMMaterialPropertySelector_WrapBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.h, строка 17 · prototype

```
void SDMMaterialPropertySelector_WrapBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879152)

<a id="sym-879158"></a>

## SDMMaterialPropertySelector_WrapBase::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.h, строка 21 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapBase::CreateSlot_PropertyList()
```

[Разбор связанной реализации](symbols-0880.md#sym-879153)

Комментарий исходника

```
~ Begin SDMMaterialPropertySelector
```

<a id="sym-879159"></a>

## SDMMaterialPropertySelector_WrapBase::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapBase.h, строка 22 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapBase::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879154)

<a id="sym-879160"></a>

## SDMMaterialPropertySelector_WrapSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.cpp, строка 19 · function

```
void SDMMaterialPropertySelector_WrapSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 19–25

```
21 Вызывает SDMMaterialPropertySelector_WrapBase::Construct( SDMMaterialPropertySelector_WrapBase::FArguments(), InEditorWidget )
```

<a id="sym-879161"></a>

## SDMMaterialPropertySelector_WrapSlim::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.cpp, строка 27 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapSlim::CreateSlot_PropertyList()
```

AST · строки 27–82

```
29 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
31 Объявляет — TSharedRef<SWrapBox> NewSlotList = SNew(SWrapBox) .InnerSlotPadding(FVector2D(6.f, 3.f)) .UseAllottedSize(true);
35 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
37 Если (!EditorOnlyData)
39   Возвращает NewSlotList
42 Объявляет — const FMargin Padding = FMargin(0.f, 1.f);
44 Объявляет — TSharedRef<SWidget> PreviewButton = CreateSlot_SelectButton(FDMMaterialEditorPage::Preview);
45 Вызывает SetupMaterialPreviewButton(PreviewButton)
47 Операция — NewSlotList->AddSlot() .Padding(Padding) [ PreviewButton ]
53 Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::GlobalSettings) ]
59 Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton(FDMMaterialEditorPage::Properties) ]
65 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
67   Если (!PropertyPair.Value || !PropertyPair.Value->IsEnabled() || IsCustomMaterialProperty(PropertyPair.Key) || !PropertyPair.Value->IsValidForModel(*EditorOnlyData) || !EditorOnlyData->GetSlotForMaterialProperty(PropertyPair.Value->GetMaterialProperty()))
71     Переходит к следующей итерации — continue;
74   Операция — NewSlotList->AddSlot() .Padding(Padding) [ CreateSlot_SelectButton({EDMMaterialEditorMode::EditSlot, PropertyPair.Key}) ]
81 Возвращает NewSlotList
```

<a id="sym-879162"></a>

## SDMMaterialPropertySelector_WrapSlim::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.cpp, строка 84 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapSlim::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

AST · строки 84–133

```
86 Если (const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>())
88   Если (Settings->bUseFullChannelNamesInTopSlimLayout)
90     Возвращает SDMMaterialPropertySelector_WrapBase::CreateSlot_SelectButton(InPage)
94 Объявляет — const FText ButtonText = GetSelectButtonText(InPage, /* Short Name */ true);
95 Объявляет — const FText ToolTip = GetButtonToolTip(InPage);
98 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f) .IsEnabled(this, &SDMMaterialPropertySelector_WrapSlim::GetPropertySelectEnabled, InPage) .IsChecked(this, &SDMMaterialPropertySelector_WrapSlim::GetPropertySelectState, InPage) .OnCheckStateChanged(this, &SDMMaterialPropertySelector_WrapSlim::OnPropertySelectStateChanged, InPage) .ToolTipText(ToolTip) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SDMMaterialPropertySelector_WrapSlim::GetPropertySelectButtonChipColor, InPage) .DesiredSizeOverride(FVector2D(8, 17)) ] +SHorizontalBox::Slot() .Padding(4.f, 4.f) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SBox) .WidthOverride(32.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ButtonText) .Justification(ETextJustify::Center) ] ] ]
```

<a id="sym-879163"></a>

## SDMMaterialPropertySelector_WrapSlim::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.h, строка 9 · function

```
SDMMaterialPropertySelector_WrapSlim::SLATE_BEGIN_ARGS(SDMMaterialPropertySelector_WrapSlim)
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-879164"></a>

## SDMMaterialPropertySelector_WrapSlim::~SDMMaterialPropertySelector_WrapSlim

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.h, строка 13 · prototype

```
SDMMaterialPropertySelector_WrapSlim::~SDMMaterialPropertySelector_WrapSlim()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879165"></a>

## SDMMaterialPropertySelector_WrapSlim::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.h, строка 15 · prototype

```
void SDMMaterialPropertySelector_WrapSlim::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879160)

<a id="sym-879166"></a>

## SDMMaterialPropertySelector_WrapSlim::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.h, строка 19 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapSlim::CreateSlot_PropertyList()
```

[Разбор связанной реализации](symbols-0880.md#sym-879161)

Комментарий исходника

```
~ Begin SDMMaterialPropertySelector
```

<a id="sym-879167"></a>

## SDMMaterialPropertySelector_WrapSlim::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/PropertySelectorLayouts/SDMMaterialPropertySelector_WrapSlim.h, строка 20 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector_WrapSlim::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879162)

<a id="sym-879168"></a>

## SDMMaterialComponentEditor::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 22 · function

```
void SDMMaterialComponentEditor::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-879169"></a>

## SDMMaterialComponentEditor::~SDMMaterialComponentEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 26 · function

```
SDMMaterialComponentEditor::~SDMMaterialComponentEditor()
```

AST · строки 26–37

```
28 Если (!FDynamicMaterialModule::AreUObjectsSafe())
30   Завершает вызов без значения
33 Если (UDMMaterialComponent* Component = GetComponent())
35   Вызывает Component->GetOnUpdate().RemoveAll(this)
```

<a id="sym-879170"></a>

## SDMMaterialComponentEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 39 · function

```
void SDMMaterialComponentEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InMaterialComponent)
```

AST · строки 39–54

```
42 Вызывает SetCanTick(false)
44 Вызывает SDMObjectEditorWidgetBase::Construct( SDMObjectEditorWidgetBase::FArguments(), InEditorWidget, InMaterialComponent )
50 Если (InMaterialComponent)
52   Вызывает InMaterialComponent->GetOnUpdate().AddSP(this, &SDMMaterialComponentEditor::OnComponentUpdated)
```

<a id="sym-879171"></a>

## SDMMaterialComponentEditor::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 56 · function

```
UDMMaterialComponent * SDMMaterialComponentEditor::GetComponent() const
```

AST · строки 56–59

```
58 Возвращает Cast<UDMMaterialComponent>(ObjectWeak.Get())
```

<a id="sym-879172"></a>

## SDMMaterialComponentEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 61 · function

```
UDMMaterialComponent * SDMMaterialComponentEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

AST · строки 61–76

```
63 Если (!InPreviewComponent)
65   Возвращает nullptr
68 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
70 Если (!EditorWidget.IsValid())
72   Возвращает nullptr
75 Возвращает EditorWidget->GetOriginalComponent(InPreviewComponent)
```

<a id="sym-879173"></a>

## SDMMaterialComponentEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 78 · function

```
void SDMMaterialComponentEditor::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 78–91

```
80 Вызывает SDMObjectEditorWidgetBase::NotifyPreChange(InPropertyAboutToChange)
82 Если (UDMMaterialComponent* Component = GetComponent())
84   Вызывает Component->NotifyPreChange(InPropertyAboutToChange)
86   Если (UDMMaterialComponent* OriginalComponent = GetOriginalComponent(Component))
88     Вызывает OriginalComponent->NotifyPreChange(InPropertyAboutToChange)
```

<a id="sym-879174"></a>

## SDMMaterialComponentEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 93 · function

```
void SDMMaterialComponentEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 93–106

```
95 Вызывает SDMObjectEditorWidgetBase::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
97 Если (UDMMaterialComponent* Component = GetComponent())
99   Вызывает Component->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
101   Если (UDMMaterialComponent* OriginalComponent = GetOriginalComponent(Component))
103     Вызывает OriginalComponent->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-879175"></a>

## SDMMaterialComponentEditor::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 108 · function

```
void SDMMaterialComponentEditor::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 108–149

```
110 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure | EDMUpdateType::RefreshDetailView))
112   Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
114     Вызывает EditorWidget->EditComponent(GetComponent(), /* Force refresh */ true)
119 Если (InUpdateType != EDMUpdateType::RefreshDetailView)
121   Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
123     Если (Settings->ShouldAutomaticallyCopyParametersToSourceMaterial())
125       Если (InComponent)
127         Если (UDMMaterialComponent* OriginalComponent = GetOriginalComponent(InComponent))
129           Если (GUndo)
131             Вызывает OriginalComponent->Modify()
134           Вызывает IDMParameterContainer::CopyParametersBetween(InComponent, OriginalComponent)
135           Завершает вызов без значения
142 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
144   Если (UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetOriginalMaterialModelBase())
146     Вызывает MaterialModelBase->MarkPreviewModified()
```

<a id="sym-879176"></a>

## SDMMaterialComponentEditor::GetDefaultCategory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 151 · function

```
TSharedRef<ICustomDetailsViewItem> SDMMaterialComponentEditor::GetDefaultCategory(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId)
```

AST · строки 151–181

```
154 Объявляет — UDMMaterialComponent* Component = GetComponent();
156 Если (!Component)
158   Возвращает SDMObjectEditorWidgetBase::GetDefaultCategory(InDetailsView, InRootId)
161 Если (!DefaultCategoryItem.IsValid())
163   Объявляет — const FText ComponentCategoryFormat = LOCTEXT("ComponantCategoryFormat", "{0} Settings");
164   Объявляет — const FText ComponentCategoryText = FText::Format(ComponentCategoryFormat, Component->GetComponentDescription());
165   Записывает в DefaultCategoryItem значение InDetailsView->CreateCustomCategoryItem(InDetailsView->GetRootItem(), DefaultCategoryName, ComponentCategoryText)->AsItem()
167   Вызывает InDetailsView->ExtendTree(InRootId, ECustomDetailsTreeInsertPosition::Child, DefaultCategoryItem.ToSharedRef())
169   Объявляет — bool bExpansionState = true;
170   Вызывает FDMWidgetLibrary::Get().GetExpansionState(ObjectWeak.Get(), DefaultCategoryName, bExpansionState)
172   Вызывает InDetailsView->SetItemExpansionState( DefaultCategoryItem->GetItemId(), bExpansionState ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed )
177   Вызывает Categories.Add(DefaultCategoryName)
180 Возвращает DefaultCategoryItem.ToSharedRef()
```

<a id="sym-879177"></a>

## SDMMaterialComponentEditor::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 183 · function

```
TArray<FDMPropertyHandle> SDMMaterialComponentEditor::GetPropertyRows()
```

AST · строки 183–207

```
185 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
187 Если (!EditorWidget)
189   Возвращает {}
192 Объявляет — TArray<FDMPropertyHandle> PropertyRows;
193 Объявляет — TSet<UObject*> ProcessedObjects;
195 Объявляет — FDMComponentPropertyRowGeneratorParams Params(PropertyRows, ProcessedObjects);
196 Записывает в Params.NotifyHook значение this
197 Записывает в Params.Owner значение this
198 Записывает в Params.Object значение GetComponent()
199 Записывает в Params.PreviewMaterialModelBase значение EditorWidget->GetPreviewMaterialModelBase()
200 Записывает в Params.OriginalMaterialModelBase значение EditorWidget->GetOriginalMaterialModelBase()
202 Вызывает FDynamicMaterialEditorModule::GeneratorComponentPropertyRows(Params)
204 Вызывает BindPropertyRowUpdateDelegates(PropertyRows)
206 Возвращает PropertyRows
```

<a id="sym-879178"></a>

## SDMMaterialComponentEditor::BindPropertyRowUpdateDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 209 · function

```
void SDMMaterialComponentEditor::BindPropertyRowUpdateDelegates(TConstArrayView<FDMPropertyHandle> InPropertyRows)
```

AST · строки 209–248

```
211 Перебор — for (const FDMPropertyHandle& PropertyRow : InPropertyRows)
213   Объявляет — TArray<UObject*> Outers;
215   Если (PropertyRow.PreviewHandle.PropertyHandle.IsValid())
217     Вызывает PropertyRow.PreviewHandle.PropertyHandle->GetOuterObjects(Outers)
219   Иначе
219     Если (PropertyRow.PreviewHandle.PropertyRowGenerator.IsValid())
221       Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : PropertyRow.PreviewHandle.PropertyRowGenerator->GetSelectedObjects())
223         Если (UObject* Object = WeakObject.Get())
225           Вызывает Outers.Add(Object)
230   Перебор — for (UObject* Outer : Outers)
232     Объявляет — UDMMaterialComponent* Component = Cast<UDMMaterialComponent>(Outer);
234     Если (!Component)
236       Записывает в Component значение Outer->GetTypedOuter<UDMMaterialComponent>()
239     Если (Component)
241       Если (!Component->GetOnUpdate().IsBoundToObject(this))
243         Вызывает Component->GetOnUpdate().AddSP(this, &SDMMaterialComponentEditor::OnComponentUpdated)
```

<a id="sym-879179"></a>

## SDMMaterialComponentEditor::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.cpp, строка 250 · function

```
void SDMMaterialComponentEditor::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 250–316

```
253 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
256 Если (InPropertyRow.ResetToDefaultOverride.IsSet())
258   Объявляет — FPropertyRowExtensionButton ResetToDefaultButton;
260   Если (InItem->CreateResetToDefaultButton(ResetToDefaultButton))
262     Вызывает ExtensionButtons.Add(MoveTemp(ResetToDefaultButton))
267 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
268 Объявляет — FOnGenerateGlobalRowExtensionArgs RowExtensionArgs;
269 Записывает в RowExtensionArgs.OwnerTreeNode значение InPropertyRow.OriginalHandle.DetailTreeNode
270 Записывает в RowExtensionArgs.PropertyHandle значение InPropertyRow.OriginalHandle.PropertyHandle
271 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(RowExtensionArgs, ExtensionButtons)
273 Объявляет — bool bValidPropertyHandles = false;
275 Если (InPropertyRow.PreviewHandle.PropertyHandle.IsValid() && InPropertyRow.OriginalHandle.PropertyHandle.IsValid())
278   Объявляет — TArray<UObject*> OuterPreview;
279   Объявляет — TArray<UObject*> OuterOriginal;
281   Вызывает InPropertyRow.PreviewHandle.PropertyHandle->GetOuterObjects(OuterPreview)
282   Вызывает InPropertyRow.OriginalHandle.PropertyHandle->GetOuterObjects(OuterOriginal)
284   Если (OuterPreview.Num() == 1 && OuterOriginal.Num() == 1 && IsValid(OuterPreview[0]) && IsValid(OuterOriginal[0]) && OuterPreview[0]->GetClass() == OuterOriginal[0]->GetClass())
288     Записывает в bValidPropertyHandles значение true
292     Если (InPropertyRow.bKeyframeable)
294       Если (TOptional<FPropertyRowExtensionButton> CreateKeyButton = CreateKeyframeButton( InPropertyRow.PreviewHandle.PropertyHandle, InPropertyRow.OriginalHandle.PropertyHandle))
298         Вызывает ExtensionButtons.Add(*CreateKeyButton)
304 Если (!bValidPropertyHandles)
306   Вызывает ExtensionButtons.Add(CreateNeedsApplyButton())
309 Если (ExtensionButtons.IsEmpty())
311   Вызывает InItem->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, SNullWidget::NullWidget)
312   Завершает вызов без значения
315 Вызывает InItem->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, InItem->CreateExtensionButtonWidget(ExtensionButtons))
```

<a id="sym-879180"></a>

## SDMMaterialComponentEditor::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 14 · function

```
SDMMaterialComponentEditor::SLATE_DECLARE_WIDGET(SDMMaterialComponentEditor,SCompoundWidget)
```

Границы Ctags · строки 14–16

```
16 Пустое тело функции.
```

<a id="sym-879181"></a>

## SDMMaterialComponentEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 22 · prototype

```
void SDMMaterialComponentEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InMaterialComponent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879170)

<a id="sym-879182"></a>

## SDMMaterialComponentEditor::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 24 · prototype

```
UDMMaterialComponent * SDMMaterialComponentEditor::GetComponent() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879171)

<a id="sym-879183"></a>

## SDMMaterialComponentEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 27 · prototype

```
void SDMMaterialComponentEditor::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0880.md#sym-879173)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-879184"></a>

## SDMMaterialComponentEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 28 · prototype

```
void SDMMaterialComponentEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0880.md#sym-879174)

<a id="sym-879185"></a>

## SDMMaterialComponentEditor::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 32 · prototype

```
void SDMMaterialComponentEditor::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879175)

<a id="sym-879186"></a>

## SDMMaterialComponentEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 34 · prototype

```
UDMMaterialComponent * SDMMaterialComponentEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879172)

<a id="sym-879187"></a>

## SDMMaterialComponentEditor::BindPropertyRowUpdateDelegates

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 36 · prototype

```
void SDMMaterialComponentEditor::BindPropertyRowUpdateDelegates(TConstArrayView<FDMPropertyHandle> InPropertyRows)
```

[Разбор связанной реализации](symbols-0880.md#sym-879178)

<a id="sym-879188"></a>

## SDMMaterialComponentEditor::GetDefaultCategory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 39 · prototype

```
TSharedRef<ICustomDetailsViewItem> SDMMaterialComponentEditor::GetDefaultCategory(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId)
```

[Разбор связанной реализации](symbols-0880.md#sym-879176)

Комментарий исходника

```
~ Begin SDMObjectEditorWidgetBase
```

<a id="sym-879189"></a>

## SDMMaterialComponentEditor::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 41 · prototype

```
TArray<FDMPropertyHandle> SDMMaterialComponentEditor::GetPropertyRows()
```

[Разбор связанной реализации](symbols-0880.md#sym-879177)

<a id="sym-879190"></a>

## SDMMaterialComponentEditor::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialComponentEditor.h, строка 42 · prototype

```
void SDMMaterialComponentEditor::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0880.md#sym-879179)

<a id="sym-879191"></a>

## SDMMaterialGlobalSettingsEditor::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 19 · function

```
void SDMMaterialGlobalSettingsEditor::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-879192"></a>

## SDMMaterialGlobalSettingsEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 23 · function

```
void SDMMaterialGlobalSettingsEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 23–32

```
25 Вызывает SetCanTick(false)
27 Вызывает SDMObjectEditorWidgetBase::Construct( SDMObjectEditorWidgetBase::FArguments(), InEditorWidget, InMaterialModelBase )
```

<a id="sym-879193"></a>

## SDMMaterialGlobalSettingsEditor::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 34 · function

```
UDynamicMaterialModelBase * SDMMaterialGlobalSettingsEditor::GetMaterialModelBase() const
```

AST · строки 34–37

```
36 Возвращает Cast<UDynamicMaterialModelBase>(ObjectWeak.Get())
```

<a id="sym-879194"></a>

## SDMMaterialGlobalSettingsEditor::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 39 · function

```
UDynamicMaterialModelBase * SDMMaterialGlobalSettingsEditor::GetOriginalMaterialModelBase() const
```

AST · строки 39–49

```
41 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
43 Если (!EditorWidget.IsValid())
45   Возвращает nullptr
48 Возвращает EditorWidget->GetOriginalMaterialModelBase()
```

<a id="sym-879195"></a>

## SDMMaterialGlobalSettingsEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 51 · function

```
void SDMMaterialGlobalSettingsEditor::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 51–78

```
53 Вызывает SDMObjectEditorWidgetBase::NotifyPreChange(InPropertyAboutToChange)
55 Объявляет — UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(GetMaterialModelBase());
57 Если (!PreviewMaterialModel)
59   Завершает вызов без значения
63 Объявляет — TArray<UDMMaterialValue*> Values = { PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOffsetValueName), PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalTilingValueName), PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRotationValueName) };
69 Перебор — for (UDMMaterialValue* Value : Values)
71   Вызывает Value->NotifyPreChange(InPropertyAboutToChange)
73   Если (UDMMaterialValue* OriginalValue = Cast<UDMMaterialValue>(GetOriginalComponent(Value)))
75     Вызывает OriginalValue->NotifyPreChange(InPropertyAboutToChange)
```

<a id="sym-879196"></a>

## SDMMaterialGlobalSettingsEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 80 · function

```
void SDMMaterialGlobalSettingsEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 80–107

```
82 Вызывает SDMObjectEditorWidgetBase::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
84 Объявляет — UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(GetMaterialModelBase());
86 Если (!PreviewMaterialModel)
88   Завершает вызов без значения
92 Объявляет — TArray<UDMMaterialValue*> Values = { PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOffsetValueName), PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalTilingValueName), PreviewMaterialModel->GetGlobalParameterValue(UDynamicMaterialModel::GlobalRotationValueName) };
98 Перебор — for (UDMMaterialValue* Value : Values)
100   Вызывает Value->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
102   Если (UDMMaterialValue* OriginalValue = Cast<UDMMaterialValue>(GetOriginalComponent(Value)))
104     Вызывает OriginalValue->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-879197"></a>

## SDMMaterialGlobalSettingsEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 109 · function

```
UDMMaterialComponent * SDMMaterialGlobalSettingsEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

AST · строки 109–124

```
111 Если (!InPreviewComponent)
113   Возвращает nullptr
116 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
118 Если (!EditorWidget.IsValid())
120   Возвращает nullptr
123 Возвращает EditorWidget->GetOriginalComponent(InPreviewComponent)
```

<a id="sym-879198"></a>

## SDMMaterialGlobalSettingsEditor::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 126 · function

```
void SDMMaterialGlobalSettingsEditor::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 126–151

```
129 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
131   Если (Settings->ShouldAutomaticallyCopyParametersToSourceMaterial())
133     Если (InComponent)
135       Если (UDMMaterialComponent* OriginalComponent = GetOriginalComponent(InComponent))
137         Вызывает IDMParameterContainer::CopyParametersBetween(InComponent, OriginalComponent)
138         Завершает вызов без значения
144 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
146   Если (UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetOriginalMaterialModelBase())
148     Вызывает MaterialModelBase->MarkPreviewModified()
```

<a id="sym-879199"></a>

## SDMMaterialGlobalSettingsEditor::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 153 · function

```
TArray<FDMPropertyHandle> SDMMaterialGlobalSettingsEditor::GetPropertyRows()
```

AST · строки 153–168

```
155 Объявляет — TArray<FDMPropertyHandle> PropertyRows;
156 Объявляет — TSet<UObject*> ProcessedObjects;
158 Объявляет — FDMComponentPropertyRowGeneratorParams Params(PropertyRows, ProcessedObjects);
159 Записывает в Params.Owner значение this
160 Записывает в Params.NotifyHook значение this
161 Записывает в Params.Object значение GetMaterialModelBase()
162 Записывает в Params.PreviewMaterialModelBase значение GetMaterialModelBase()
163 Записывает в Params.OriginalMaterialModelBase значение GetOriginalMaterialModelBase()
165 Вызывает FDMMaterialModelPropertyRowGenerator::AddMaterialModelProperties(Params)
167 Возвращает PropertyRows
```

<a id="sym-879200"></a>

## SDMMaterialGlobalSettingsEditor::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.cpp, строка 170 · function

```
void SDMMaterialGlobalSettingsEditor::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 170–254

```
173 Если (!InPropertyRow.PreviewHandle.PropertyHandle.IsValid())
175   Завершает вызов без значения
178 Объявляет — TArray<UObject*> OuterPreview;
179 Вызывает InPropertyRow.PreviewHandle.PropertyHandle->GetOuterObjects(OuterPreview)
181 Если (OuterPreview.Num() != 1 || !IsValid(OuterPreview[0]))
183   Завершает вызов без значения
186 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
189 Если (InPropertyRow.ResetToDefaultOverride.IsSet())
191   Объявляет — FPropertyRowExtensionButton ResetToDefaultButton;
193   Если (InItem->CreateResetToDefaultButton(ResetToDefaultButton))
195     Вызывает ExtensionButtons.Add(MoveTemp(ResetToDefaultButton))
200 Если (!OuterPreview[0]->IsA<UDynamicMaterialModelBase>())
202   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
203   Объявляет — FOnGenerateGlobalRowExtensionArgs RowExtensionArgs;
204   Записывает в RowExtensionArgs.OwnerTreeNode значение InPropertyRow.OriginalHandle.DetailTreeNode
205   Записывает в RowExtensionArgs.PropertyHandle значение InPropertyRow.OriginalHandle.PropertyHandle
206   Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(RowExtensionArgs, ExtensionButtons)
209 Объявляет — bool bValidPropertyHandles = false;
210 Объявляет — TArray<UObject*> OuterOriginal;
212 Если (InPropertyRow.OriginalHandle.PropertyHandle.IsValid())
214   Вызывает InPropertyRow.OriginalHandle.PropertyHandle->GetOuterObjects(OuterOriginal)
217 Если (OuterOriginal.Num() == 1 && IsValid(OuterOriginal[0]) && OuterPreview[0]->GetClass() == OuterOriginal[0]->GetClass())
219   Записывает в bValidPropertyHandles значение true
223   Если (InPropertyRow.bKeyframeable)
225     Если (TOptional<FPropertyRowExtensionButton> CreateKeyButton = CreateKeyframeButton( InPropertyRow.PreviewHandle.PropertyHandle, InPropertyRow.OriginalHandle.PropertyHandle))
229       Вызывает ExtensionButtons.Add(*CreateKeyButton)
232     Если (UDMMaterialComponent* PreviewComponent = Cast<UDMMaterialComponent>(OuterPreview[0]))
234       Если (!PreviewComponent->GetOnUpdate().IsBoundToObject(this))
236         Вызывает PreviewComponent->GetOnUpdate().AddSP(this, &SDMMaterialGlobalSettingsEditor::OnComponentUpdated)
242 Если (!bValidPropertyHandles)
244   Вызывает ExtensionButtons.Add(CreateNeedsApplyButton())
247 Если (ExtensionButtons.IsEmpty())
249   Вызывает InItem->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, SNullWidget::NullWidget)
250   Завершает вызов без значения
253 Вызывает InItem->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, InItem->CreateExtensionButtonWidget(ExtensionButtons))
```

<a id="sym-879201"></a>

## SDMMaterialGlobalSettingsEditor::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 13 · function

```
SDMMaterialGlobalSettingsEditor::SLATE_DECLARE_WIDGET(SDMMaterialGlobalSettingsEditor,SCompoundWidget)
```

Границы Ctags · строки 13–15

```
15 Пустое тело функции.
```

<a id="sym-879202"></a>

## SDMMaterialGlobalSettingsEditor::~SDMMaterialGlobalSettingsEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 19 · prototype

```
SDMMaterialGlobalSettingsEditor::~SDMMaterialGlobalSettingsEditor()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879203"></a>

## SDMMaterialGlobalSettingsEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 21 · prototype

```
void SDMMaterialGlobalSettingsEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879192)

<a id="sym-879204"></a>

## SDMMaterialGlobalSettingsEditor::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 24 · prototype

```
UDynamicMaterialModelBase * SDMMaterialGlobalSettingsEditor::GetMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879193)

<a id="sym-879205"></a>

## SDMMaterialGlobalSettingsEditor::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 26 · prototype

```
UDynamicMaterialModelBase * SDMMaterialGlobalSettingsEditor::GetOriginalMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879194)

<a id="sym-879206"></a>

## SDMMaterialGlobalSettingsEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 29 · prototype

```
void SDMMaterialGlobalSettingsEditor::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0880.md#sym-879195)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-879207"></a>

## SDMMaterialGlobalSettingsEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 30 · prototype

```
void SDMMaterialGlobalSettingsEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0880.md#sym-879196)

<a id="sym-879208"></a>

## SDMMaterialGlobalSettingsEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 34 · prototype

```
UDMMaterialComponent * SDMMaterialGlobalSettingsEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879197)

<a id="sym-879209"></a>

## SDMMaterialGlobalSettingsEditor::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 36 · prototype

```
void SDMMaterialGlobalSettingsEditor::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879198)

<a id="sym-879210"></a>

## SDMMaterialGlobalSettingsEditor::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 39 · prototype

```
TArray<FDMPropertyHandle> SDMMaterialGlobalSettingsEditor::GetPropertyRows()
```

[Разбор связанной реализации](symbols-0880.md#sym-879199)

Комментарий исходника

```
~ Begin SDMObjectEditorWidgetBase
```

<a id="sym-879211"></a>

## SDMMaterialGlobalSettingsEditor::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialGlobalSettingsEditor.h, строка 40 · prototype

```
void SDMMaterialGlobalSettingsEditor::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0880.md#sym-879200)

<a id="sym-879212"></a>

## SDMMaterialPreview::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 38 · function

```
void SDMMaterialPreview::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-879213"></a>

## SDMMaterialPreview::~SDMMaterialPreview

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 42 · function

```
SDMMaterialPreview::~SDMMaterialPreview()
```

AST · строки 42–65

```
44 Если (!FDynamicMaterialModule::AreUObjectsSafe())
46   Завершает вызов без значения
49 Если (PreviewMeshComponent != nullptr)
51   Вызывает PreviewMeshComponent->OverrideMaterials.Empty()
54 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
56 Если (UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine))
58   Вызывает Editor->OnPreviewShaderPlatformChanged().RemoveAll(this)
61 Если (UDynamicMaterialEditorSettings* EditorSettings = UDynamicMaterialEditorSettings::Get())
63   Вызывает EditorSettings->GetOnSettingsChanged().RemoveAll(this)
```

<a id="sym-879214"></a>

## SDMMaterialPreview::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 67 · function

```
void SDMMaterialPreview::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 67–121

```
70 Записывает в EditorWidgetWeak значение InEditorWidget
71 Записывает в bShowMenu значение InArgs._ShowMenu
72 Записывает в bIsPopout значение InArgs._IsPopout
73 Записывает в PreviewScene значение MakeShareable(new FAdvancedPreviewScene( FPreviewScene::ConstructionValues() .SetCreatePhysicsScene(false) .ShouldSimulatePhysics(false) ))
79 Записывает в PreviewMaterial значение nullptr
80 Записывает в PreviewMeshComponent значение nullptr
81 Записывает в PostProcessVolumeActor значение nullptr
83 Вызывает SetCanTick(false)
85 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments().ViewportSize(FVector2D(135.f)))
88 Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
90 Если (PreviewWorld != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
92   Вызывает PreviewWorld->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
95 Объявляет — UDynamicMaterialEditorSettings* EditorSettings = UDynamicMaterialEditorSettings::Get();
97 Если (EditorSettings)
99   Вызывает EditorSettings->GetOnSettingsChanged().AddSP(this, &SDMMaterialPreview::OnEditorSettingsChanged)
100   Вызывает SetPreviewType(EditorSettings->PreviewMesh)
103 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(PreviewScene, EditorViewportClient)
105 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SDMMaterialPreview::OnPropertyChanged)
107 Если (UEditorEngine* Editor = Cast<UEditorEngine>(GEngine))
109   Вызывает Editor->OnPreviewShaderPlatformChanged().AddSP(this, &SDMMaterialPreview::OnFeatureLevelChanged)
112 Если (UDynamicMaterialInstance* MaterialInstance = InMaterialModelBase->GetDynamicMaterialInstance())
114   Вызывает SetPreviewMaterial(MaterialInstance)
117 Если (EditorSettings)
119   Вызывает SetShowPreviewBackground(EditorSettings->bShowPreviewBackground)
```

<a id="sym-879215"></a>

## SDMMaterialPreview::PopulateViewportOverlays

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 123 · function

```
void SDMMaterialPreview::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 123–130

```
125 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ MakeViewportToolbarOverlay() ]
```

<a id="sym-879216"></a>

## SDMMaterialPreview::MakeViewportToolbarOverlay

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 132 · function

```
TSharedRef<SWidget> SDMMaterialPreview::MakeViewportToolbarOverlay()
```

AST · строки 132–155

```
134 Если (!bShowMenu)
136   Возвращает SNullWidget::NullWidget
139 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None, {});
141 Объявляет — const FName ToolBarStyle = TEXT("EditorViewportToolBar");
142 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
143 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
145 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SDMMaterialPreview::GenerateToolbarMenu), TAttribute<FText>(), LOCTEXT("ToolbarToolTip", "Material preview options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.OptionsDropdown"), /* Simple combo box */ true )
154 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-879217"></a>

## SDMMaterialPreview::RefreshViewport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 157 · function

```
void SDMMaterialPreview::RefreshViewport()
```

AST · строки 157–182

```
160 Если (PreviewMeshComponent != nullptr)
162   Вызывает PreviewMeshComponent->MarkRenderStateDirty()
165 Вызывает SceneViewport->InvalidateDisplay()
167 Если (EditorViewportClient.IsValid() && PreviewScene.IsValid())
169   Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
170   Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
172   Если (Settings->Profiles.IsValidIndex(ProfileIndex))
174     Вызывает PreviewScene->UpdateScene(Settings->Profiles[ProfileIndex])
176     Если (Settings->Profiles[ProfileIndex].bRotateLightingRig && !EditorViewportClient->IsRealtime())
178       Вызывает EditorViewportClient->SetRealtime(true)
```

<a id="sym-879218"></a>

## SDMMaterialPreview::SetPreviewType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 184 · function

```
void SDMMaterialPreview::SetPreviewType(EDMMaterialPreviewMesh InPrimitiveType)
```

AST · строки 184–218

```
186 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
188 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
190 Если (!Settings)
192   Завершает вызов без значения
195 Записывает в Settings->PreviewMesh значение InPrimitiveType
196 Вызывает Settings->SaveConfig()
198 Если (!SceneViewport.IsValid())
200   Завершает вызов без значения
203 Объявляет — UStaticMesh* Primitive = nullptr;
205 Выбор ветви — switch (InPrimitiveType)
207   Ветка EDMMaterialPreviewMesh::Plane
207     Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorPlane
207     Выходит из ближайшего цикла или switch — break;
208   Ветка EDMMaterialPreviewMesh::Cube
208     Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCube
208     Выходит из ближайшего цикла или switch — break;
209   Ветка EDMMaterialPreviewMesh::Sphere
209     Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorSphere
209     Выходит из ближайшего цикла или switch — break;
210   Ветка EDMMaterialPreviewMesh::Cylinder
210     Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCylinder
210     Выходит из ближайшего цикла или switch — break;
211   Ветка EDMMaterialPreviewMesh::Custom
211     Записывает в Primitive значение Settings->CustomPreviewMesh.LoadSynchronous()
211     Выходит из ближайшего цикла или switch — break;
212   Ветка default
212     Завершает вызов без значения
215 Вызывает SetPreviewAsset(Primitive)
217 Вызывает RefreshViewport()
```

<a id="sym-879219"></a>

## SDMMaterialPreview::IsPreviewTypeSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 220 · function

```
ECheckBoxState SDMMaterialPreview::IsPreviewTypeSet(EDMMaterialPreviewMesh InPrimitiveType) const
```

AST · строки 220–230

```
222 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
224   Возвращает Settings->PreviewMesh == InPrimitiveType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
229 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-879220"></a>

## SDMMaterialPreview::SetPreviewAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 232 · function

```
void SDMMaterialPreview::SetPreviewAsset(UObject * InAsset)
```

AST · строки 232–296

```
234 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(InAsset);
236 Если (!StaticMesh)
238   Завершает вызов без значения
241 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
243 Если (!Settings)
245   Завершает вызов без значения
249 Если (PreviewMeshComponent != nullptr)
251   Вызывает PreviewScene->RemoveComponent(PreviewMeshComponent)
252   Записывает в PreviewMeshComponent значение nullptr
255 Объявляет — FTransform Transform = FTransform::Identity;
258 Объявляет — UStaticMeshComponent* NewSMComponent = NewObject<UMaterialEditorMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
259 Вызывает NewSMComponent->SetStaticMesh(StaticMesh)
261 Записывает в PreviewMeshComponent значение NewSMComponent
263 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
266 Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorPlane)
268   Объявляет — const FRotator PlaneRotation(0.0f, 180.0f, 0.0f);
269   Вызывает Transform.SetRotation(FQuat(PlaneRotation))
271 Иначе
271   Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorCube)
273     Объявляет — const FRotator PlaneRotation(0.0f, -90.0f, 0.0f);
274     Вызывает Transform.SetRotation(FQuat(PlaneRotation))
275     Вызывает Transform.SetScale3D(FVector(0.75))
277   Иначе
277     Если (StaticMesh == Settings->CustomPreviewMesh)
279       Объявляет — const FRotator PlaneRotation(0.0f, -90.0f, 0.0f);
280       Вызывает Transform.SetRotation(FQuat(PlaneRotation))
281       Вызывает Transform.SetLocation(FVector(0, 0, -StaticMesh->GetBounds().BoxExtent.Z))
285 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
287   Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
290 Вызывает PreviewScene->AddComponent(PreviewMeshComponent, Transform)
292 Вызывает PreviewScene->SetFloorOffset(-PreviewMeshComponent->Bounds.Origin.Z + PreviewMeshComponent->Bounds.BoxExtent.Z)
295 Вызывает SetPreviewMaterial(PreviewMaterial)
```

<a id="sym-879221"></a>

## SDMMaterialPreview::SetPreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 298 · function

```
void SDMMaterialPreview::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

AST · строки 298–315

```
300 Записывает в PreviewMaterial значение InMaterialInterface
302 Если (!PreviewMaterial)
304   Завершает вызов без значения
307 Если (PreviewMaterial->GetMaterial()->IsPostProcessMaterial())
309   Вызывает ApplyPreviewMaterial_PostProcess()
311 Иначе
313   Вызывает ApplyPreviewMaterial_Default()
```

<a id="sym-879222"></a>

## SDMMaterialPreview::ApplyPreviewMaterial_Default

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 317 · function

```
void SDMMaterialPreview::ApplyPreviewMaterial_Default()
```

AST · строки 317–343

```
319 Если (PostProcessVolumeActor)
321   Вызывает PostProcessVolumeActor->Destroy()
322   Записывает в PostProcessVolumeActor значение nullptr
325 Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessing(false)
326 Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessMaterial(false)
328 Если (PreviewMeshComponent == nullptr)
330   Завершает вызов без значения
333 Вызывает PreviewMeshComponent->OverrideMaterials.Empty(3)
335 Если (PreviewMaterial)
337   Вызывает PreviewMeshComponent->OverrideMaterials.Add(PreviewMaterial)
338   Вызывает PreviewMeshComponent->OverrideMaterials.Add(PreviewMaterial)
339   Вызывает PreviewMeshComponent->OverrideMaterials.Add(PreviewMaterial)
342 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-879223"></a>

## SDMMaterialPreview::ApplyPreviewMaterial_PostProcess

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 345 · function

```
void SDMMaterialPreview::ApplyPreviewMaterial_PostProcess()
```

AST · строки 345–382

```
347 Если (PreviewMeshComponent == nullptr)
349   Завершает вызов без значения
352 Если (PostProcessVolumeActor == nullptr)
354   Записывает в PostProcessVolumeActor значение GetWorld()->SpawnActor<APostProcessVolume>(APostProcessVolume::StaticClass(), FTransform::Identity)
356   Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessing(true)
357   Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessMaterial(true)
361 Вызывает PostProcessVolumeActor->Settings.WeightedBlendables.Array.Empty(3)
363 Вызывает check(PreviewMaterial != nullptr)
364 Вызывает PostProcessVolumeActor->AddOrUpdateBlendable(PreviewMaterial)
365 Вызывает PostProcessVolumeActor->AddOrUpdateBlendable(PreviewMaterial)
366 Вызывает PostProcessVolumeActor->AddOrUpdateBlendable(PreviewMaterial)
367 Записывает в PostProcessVolumeActor->bEnabled значение true
368 Записывает в PostProcessVolumeActor->BlendWeight значение 1.0f
369 Записывает в PostProcessVolumeActor->bUnbound значение true
372 Записывает в PostProcessVolumeActor->Settings.PreviewBlendable значение PreviewMaterial
375 Если (PreviewMeshComponent != nullptr)
377   Вызывает PreviewMeshComponent->OverrideMaterials.Empty()
378   Вызывает PreviewMeshComponent->MarkRenderStateDirty()
381 Вызывает GetViewportClient()->RedrawRequested(GetSceneViewport().Get())
```

<a id="sym-879224"></a>

## SDMMaterialPreview::SetShowPreviewBackground

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 384 · function

```
void SDMMaterialPreview::SetShowPreviewBackground(bool bInShowBackground)
```

AST · строки 384–405

```
386 Объявляет — UDynamicMaterialEditorSettings* EditorSettings = UDynamicMaterialEditorSettings::Get();
388 Если (!EditorSettings)
390   Завершает вызов без значения
393 Записывает в EditorSettings->bShowPreviewBackground значение bInShowBackground
394 Вызывает EditorSettings->SaveConfig()
396 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
397 Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
399 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
401   Вызывает PreviewScene->SetEnvironmentVisibility(bInShowBackground)
404 Вызывает RefreshViewport()
```

<a id="sym-879225"></a>

## SDMMaterialPreview::TogglePreviewBackground

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 407 · function

```
void SDMMaterialPreview::TogglePreviewBackground()
```

AST · строки 407–410

```
409 Вызывает SetShowPreviewBackground(IsPreviewBackgroundEnabled() != ECheckBoxState::Checked)
```

<a id="sym-879226"></a>

## SDMMaterialPreview::IsPreviewBackgroundEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 412 · function

```
ECheckBoxState SDMMaterialPreview::IsPreviewBackgroundEnabled() const
```

AST · строки 412–427

```
414 Если (UAssetViewerSettings* Settings = UAssetViewerSettings::Get())
416   Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
418   Если (Settings->Profiles.IsValidIndex(ProfileIndex))
420     Возвращает Settings->Profiles[ProfileIndex].bShowEnvironment ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
426 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-879227"></a>

## SDMMaterialPreview::OnPropertyChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 429 · function

```
void SDMMaterialPreview::OnPropertyChanged(UObject * InObjectBeingModified,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 429–431

```
430 Пустое тело функции.
```

<a id="sym-879228"></a>

## SDMMaterialPreview::OnFeatureLevelChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 433 · function

```
void SDMMaterialPreview::OnFeatureLevelChanged(EShaderPlatform NewShaderPlatform)
```

AST · строки 433–440

```
435 Если (UWorld* World = PreviewScene->GetWorld())
437   Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-879229"></a>

## SDMMaterialPreview::GenerateToolbarMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 442 · function

```
TSharedRef<SWidget> SDMMaterialPreview::GenerateToolbarMenu()
```

AST · строки 442–485

```
444 Объявляет — const FName MenuName = TEXT("DMMaterialPreview");
446 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
448 Если (!ToolMenus->IsMenuRegistered(MenuName))
450   Объявляет — const FMaterialEditorCommands& MaterialEditorCommands = FMaterialEditorCommands::Get();
451   Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
453   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
455   Объявляет — FToolMenuSection& MeshSection = Menu->AddSection(TEXT("PreviewMesh"), LOCTEXT("PreviewMesh", "Preview Mesh"));
456   Вызывает MeshSection.AddEntry(FToolMenuEntry::InitMenuEntry(MaterialEditorCommands.SetPlanePreview))
457   Вызывает MeshSection.AddEntry(FToolMenuEntry::InitMenuEntry(MaterialEditorCommands.SetCubePreview))
458   Вызывает MeshSection.AddEntry(FToolMenuEntry::InitMenuEntry(MaterialEditorCommands.SetSpherePreview))
459   Вызывает MeshSection.AddEntry(FToolMenuEntry::InitMenuEntry(MaterialEditorCommands.SetCylinderPreview))
461   Вызывает MeshSection.AddEntry(FToolMenuEntry::InitMenuEntry( DMEditorCommands.SetCustomPreviewMesh, TAttribute<FText>(), TAttribute<FText>(), FSlateIconFinder::FindIcon(TEXT("GraphEditor.SpawnActor_16x")) ))
468   Объявляет — FToolMenuSection& SettingsSection = Menu->AddSection(TEXT("Settings"), LOCTEXT("Settings", "Settings"));
469   Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitMenuEntry(MaterialEditorCommands.TogglePreviewBackground))
471   Вызывает Menu->AddDynamicSection( TEXT("Actions"), FNewSectionConstructChoice(FNewToolMenuDelegate::CreateStatic(&SDMMaterialPreview::AddActionMenu)) )
477 Объявляет — UDMMaterialPreviewContext* PreviewContext = NewObject<UDMMaterialPreviewContext>();
478 Вызывает PreviewContext->SetPreviewWidget(SharedThis(this))
480 Объявляет — FToolMenuContext Context;
481 Вызывает Context.AppendCommandList(CommandList)
482 Вызывает Context.AddObject(PreviewContext)
484 Возвращает ToolMenus->GenerateWidget(MenuName, Context)
```

<a id="sym-879230"></a>

## SDMMaterialPreview::AddActionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 487 · function

```
void SDMMaterialPreview::AddActionMenu(UToolMenu * InMenu)
```

AST · строки 487–515

```
489 Объявляет — const UDMMaterialPreviewContext* Context = InMenu->FindContext<UDMMaterialPreviewContext>();
491 Если (!Context)
493   Завершает вызов без значения
496 Объявляет — TSharedPtr<SDMMaterialPreview> PreviewWidget = Context->GetPreviewWidget();
498 Если (!PreviewWidget.IsValid() || PreviewWidget->bIsPopout)
500   Завершает вызов без значения
503 Объявляет — FToolMenuSection& ActionsSection = InMenu->AddSection(TEXT("Actions"), LOCTEXT("Actions", "Actions"));
505 Объявляет — FUIAction OpenPreviewTabAction;
506 Вызывает OpenPreviewTabAction.ExecuteAction.BindSP(PreviewWidget.Get(), &SDMMaterialPreview::OpenMaterialPreviewTab)
508 Вызывает ActionsSection.AddEntry(FToolMenuEntry::InitMenuEntry( TEXT("PopoutMaterialPreviewTab"), LOCTEXT("OpenPreview", "Open Preview"), LOCTEXT("OpenPreviewToolTip", "Open a tab with a preview of the material."), TAttribute<FSlateIcon>(), OpenPreviewTabAction ))
```

<a id="sym-879231"></a>

## SDMMaterialPreview::OnEditorSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 517 · function

```
void SDMMaterialPreview::OnEditorSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 517–536

```
519 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
521 Если (!Settings)
523   Завершает вызов без значения
526 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
528 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, PreviewMesh))
530   Вызывает SetPreviewType(Settings->PreviewMesh)
532 Иначе
532   Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bShowPreviewBackground))
534     Вызывает SetShowPreviewBackground(Settings->bShowPreviewBackground)
```

<a id="sym-879232"></a>

## SDMMaterialPreview::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 538 · function

```
void SDMMaterialPreview::OpenMaterialPreviewTab()
```

AST · строки 538–548

```
540 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
542 Если (!EditorWidget.IsValid())
544   Завершает вызов без значения
547 Вызывает EditorWidget->OpenMaterialPreviewTab()
```

<a id="sym-879233"></a>

## SDMMaterialPreview::MakeEditorViewportClient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 550 · function

```
TSharedRef<FEditorViewportClient> SDMMaterialPreview::MakeEditorViewportClient()
```

AST · строки 550–565

```
552 Записывает в EditorViewportClient значение MakeShared<FDMMaterialPreviewViewportClient>(SharedThis(this), *PreviewScene.Get(), MakeShared<FEditorModeTools>())
553 Вызывает EditorViewportClient->SetViewLocation(FVector::ZeroVector)
554 Вызывает EditorViewportClient->SetViewRotation(FRotator(-15.0f, -90.0f, 0.0f))
555 Вызывает EditorViewportClient->SetViewLocationForOrbiting(FVector::ZeroVector)
556 Записывает в EditorViewportClient->bSetListenerPosition значение false
557 Вызывает EditorViewportClient->EngineShowFlags.EnableAdvancedFeatures()
558 Вызывает EditorViewportClient->EngineShowFlags.SetLighting(true)
559 Вызывает EditorViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
560 Вызывает EditorViewportClient->EngineShowFlags.SetPostProcessing(false)
561 Вызывает EditorViewportClient->Invalidate()
562 Вызывает EditorViewportClient->VisibilityDelegate.BindSP(this, &SDMMaterialPreview::IsVisible)
564 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-879234"></a>

## SDMMaterialPreview::OnGetViewportContentVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 567 · function

```
EVisibility SDMMaterialPreview::OnGetViewportContentVisibility() const
```

Возвращает результат SEditorViewport::OnGetViewportContentVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает SEditorViewport::OnGetViewportContentVisibility()
```

<a id="sym-879235"></a>

## SDMMaterialPreview::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 572 · function

```
void SDMMaterialPreview::BindCommands()
```

AST · строки 572–617

```
574 Вызывает SEditorViewport::BindCommands()
576 Объявляет — const FMaterialEditorCommands& MaterialEditorCommands = FMaterialEditorCommands::Get();
577 Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
579 Вызывает check(CommandList.IsValid())
582 Вызывает CommandList->MapAction( MaterialEditorCommands.SetPlanePreview, FExecuteAction::CreateSP(this, &SDMMaterialPreview::SetPreviewType, EDMMaterialPreviewMesh::Plane), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewTypeSet, EDMMaterialPreviewMesh::Plane))
588 Вызывает CommandList->MapAction( MaterialEditorCommands.SetCubePreview, FExecuteAction::CreateSP(this, &SDMMaterialPreview::SetPreviewType, EDMMaterialPreviewMesh::Cube), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewTypeSet, EDMMaterialPreviewMesh::Cube))
594 Вызывает CommandList->MapAction( MaterialEditorCommands.SetSpherePreview, FExecuteAction::CreateSP(this, &SDMMaterialPreview::SetPreviewType, EDMMaterialPreviewMesh::Sphere), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewTypeSet, EDMMaterialPreviewMesh::Sphere))
600 Вызывает CommandList->MapAction( MaterialEditorCommands.SetCylinderPreview, FExecuteAction::CreateSP(this, &SDMMaterialPreview::SetPreviewType, EDMMaterialPreviewMesh::Cylinder), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewTypeSet, EDMMaterialPreviewMesh::Cylinder))
606 Вызывает CommandList->MapAction( DMEditorCommands.SetCustomPreviewMesh, FExecuteAction::CreateSP(this, &SDMMaterialPreview::SetPreviewType, EDMMaterialPreviewMesh::Custom), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewTypeSet, EDMMaterialPreviewMesh::Custom))
612 Вызывает CommandList->MapAction( MaterialEditorCommands.TogglePreviewBackground, FExecuteAction::CreateSP(this, &SDMMaterialPreview::TogglePreviewBackground), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SDMMaterialPreview::IsPreviewBackgroundEnabled))
```

<a id="sym-879236"></a>

## SDMMaterialPreview::OnFocusViewportToSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 619 · function

```
void SDMMaterialPreview::OnFocusViewportToSelection()
```

AST · строки 619–625

```
621 Если (PreviewMeshComponent != nullptr)
623   Вызывает EditorViewportClient->FocusViewportOnBounds(PreviewMeshComponent->Bounds)
```

<a id="sym-879237"></a>

## SDMMaterialPreview::AddReferencedObjects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 627 · function

```
void SDMMaterialPreview::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 627–632

```
629 Вызывает InCollector.AddReferencedObject(PreviewMeshComponent)
630 Вызывает InCollector.AddReferencedObject(PreviewMaterial)
631 Вызывает InCollector.AddReferencedObject(PostProcessVolumeActor)
```

<a id="sym-879238"></a>

## SDMMaterialPreview::GetReferencerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.cpp, строка 634 · function

```
FString SDMMaterialPreview::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDMMaterialPreview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает TEXT("SDMMaterialPreview")
```

<a id="sym-879239"></a>

## UDMMaterialPreviewContext::SetPreviewWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 34 · function

```
void UDMMaterialPreviewContext::SetPreviewWidget(const TSharedRef<SDMMaterialPreview> & InPreviewWidget)
```

Выполняет присваивание PreviewWidgetWeak из InPreviewWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в PreviewWidgetWeak значение InPreviewWidget
```

<a id="sym-879240"></a>

## UDMMaterialPreviewContext::GetPreviewWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 39 · function

```
TSharedPtr<SDMMaterialPreview> UDMMaterialPreviewContext::GetPreviewWidget() const
```

Возвращает результат PreviewWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PreviewWidgetWeak.Pin()
```

<a id="sym-879241"></a>

## SDMMaterialPreview::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 52 · function

```
SDMMaterialPreview::SLATE_DECLARE_WIDGET(SDMMaterialPreview,SCompoundWidget)
```

Границы Ctags · строки 52–57

```
57 Пустое тело функции.
```

<a id="sym-879242"></a>

## SDMMaterialPreview::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 65 · prototype

```
void SDMMaterialPreview::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879214)

<a id="sym-879243"></a>

## SDMMaterialPreview::PopulateViewportOverlays

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 69 · prototype

```
void SDMMaterialPreview::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0880.md#sym-879215)

Комментарий исходника

```
~ Begin SEditorViewport
```

<a id="sym-879244"></a>

## SDMMaterialPreview::AddReferencedObjects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 73 · prototype

```
void SDMMaterialPreview::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0880.md#sym-879237)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-879245"></a>

## SDMMaterialPreview::GetReferencerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 74 · prototype

```
FString SDMMaterialPreview::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879238)

<a id="sym-879246"></a>

## SDMMaterialPreview::MakeViewportToolbarOverlay

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 89 · prototype

```
TSharedRef<SWidget> SDMMaterialPreview::MakeViewportToolbarOverlay()
```

[Разбор связанной реализации](symbols-0880.md#sym-879216)

<a id="sym-879247"></a>

## SDMMaterialPreview::RefreshViewport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 90 · prototype

```
void SDMMaterialPreview::RefreshViewport()
```

[Разбор связанной реализации](symbols-0880.md#sym-879217)

<a id="sym-879248"></a>

## SDMMaterialPreview::SetPreviewType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 92 · prototype

```
void SDMMaterialPreview::SetPreviewType(EDMMaterialPreviewMesh InPrimitiveType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879218)

<a id="sym-879249"></a>

## SDMMaterialPreview::IsPreviewTypeSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 94 · prototype

```
ECheckBoxState SDMMaterialPreview::IsPreviewTypeSet(EDMMaterialPreviewMesh InPrimitiveType) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879219)

<a id="sym-879250"></a>

## SDMMaterialPreview::SetPreviewAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 96 · prototype

```
void SDMMaterialPreview::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0880.md#sym-879220)

<a id="sym-879251"></a>

## SDMMaterialPreview::SetPreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 98 · prototype

```
void SDMMaterialPreview::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-0880.md#sym-879221)

<a id="sym-879252"></a>

## SDMMaterialPreview::ApplyPreviewMaterial_Default

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 100 · prototype

```
void SDMMaterialPreview::ApplyPreviewMaterial_Default()
```

[Разбор связанной реализации](symbols-0880.md#sym-879222)

<a id="sym-879253"></a>

## SDMMaterialPreview::ApplyPreviewMaterial_PostProcess

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 103 · prototype

```
void SDMMaterialPreview::ApplyPreviewMaterial_PostProcess()
```

[Разбор связанной реализации](symbols-0880.md#sym-879223)

Комментарий исходника

```
Spawn post processing volume actor if the material has post processing as domain.
```

<a id="sym-879254"></a>

## SDMMaterialPreview::SetShowPreviewBackground

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 105 · prototype

```
void SDMMaterialPreview::SetShowPreviewBackground(bool bInShowBackground)
```

[Разбор связанной реализации](symbols-0880.md#sym-879224)

<a id="sym-879255"></a>

## SDMMaterialPreview::TogglePreviewBackground

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 107 · prototype

```
void SDMMaterialPreview::TogglePreviewBackground()
```

[Разбор связанной реализации](symbols-0880.md#sym-879225)

<a id="sym-879256"></a>

## SDMMaterialPreview::IsPreviewBackgroundEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 109 · prototype

```
ECheckBoxState SDMMaterialPreview::IsPreviewBackgroundEnabled() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879226)

<a id="sym-879257"></a>

## SDMMaterialPreview::OnPropertyChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 111 · prototype

```
void SDMMaterialPreview::OnPropertyChanged(UObject * InObjectBeingModified,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879227)

<a id="sym-879258"></a>

## SDMMaterialPreview::OnFeatureLevelChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 113 · prototype

```
void SDMMaterialPreview::OnFeatureLevelChanged(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0880.md#sym-879228)

<a id="sym-879259"></a>

## SDMMaterialPreview::GenerateToolbarMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 115 · prototype

```
TSharedRef<SWidget> SDMMaterialPreview::GenerateToolbarMenu()
```

[Разбор связанной реализации](symbols-0880.md#sym-879229)

<a id="sym-879260"></a>

## SDMMaterialPreview::AddActionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 117 · prototype

```
void SDMMaterialPreview::AddActionMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0880.md#sym-879230)

<a id="sym-879261"></a>

## SDMMaterialPreview::OnEditorSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 119 · prototype

```
void SDMMaterialPreview::OnEditorSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879231)

<a id="sym-879262"></a>

## SDMMaterialPreview::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 121 · prototype

```
void SDMMaterialPreview::OpenMaterialPreviewTab()
```

[Разбор связанной реализации](symbols-0880.md#sym-879232)

<a id="sym-879263"></a>

## SDMMaterialPreview::MakeEditorViewportClient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 124 · prototype

```
TSharedRef<FEditorViewportClient> SDMMaterialPreview::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0880.md#sym-879233)

Комментарий исходника

```
~ Begin SEditorViewport
```

<a id="sym-879264"></a>

## SDMMaterialPreview::OnGetViewportContentVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 125 · prototype

```
EVisibility SDMMaterialPreview::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879234)

<a id="sym-879265"></a>

## SDMMaterialPreview::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 126 · prototype

```
void SDMMaterialPreview::BindCommands()
```

[Разбор связанной реализации](symbols-0880.md#sym-879235)

<a id="sym-879266"></a>

## SDMMaterialPreview::OnFocusViewportToSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPreview.h, строка 127 · prototype

```
void SDMMaterialPreview::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0880.md#sym-879236)

<a id="sym-879267"></a>

## SDMMaterialProperties::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 40 · function

```
void SDMMaterialProperties::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-879268"></a>

## SDMMaterialProperties::~SDMMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 44 · function

```
SDMMaterialProperties::~SDMMaterialProperties()
```

AST · строки 44–55

```
46 Если (!FDynamicMaterialModule::AreUObjectsSafe())
48   Завершает вызов без значения
51 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
53   Вызывает Settings->GetOnSettingsChanged().RemoveAll(this)
```

<a id="sym-879269"></a>

## SDMMaterialProperties::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 57 · function

```
void SDMMaterialProperties::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget)
```

AST · строки 57–67

```
59 Записывает в EditorWidgetWeak значение InEditorWidget
61 Записывает в Content значение TDMWidgetSlot<SWidget>(SharedThis(this), 0, CreateSlot_Content())
63 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
65   Вызывает Settings->GetOnSettingsChanged().AddSP(this, &SDMMaterialProperties::OnSettingsUpdated)
```

<a id="sym-879270"></a>

## SDMMaterialProperties::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 69 · function

```
void SDMMaterialProperties::Validate()
```

AST · строки 69–80

```
71 Если (Content.HasBeenInvalidated())
73   Вызывает GlobalItems.Empty()
74   Вызывает PropertyPreviewContainers.Empty()
75   Вызывает PropertyEmptyContainers.Empty()
76   Вызывает PropertyPreviews.Empty()
77   Вызывает SliderItems.Empty()
78   Операция — Content << CreateSlot_Content()
```

<a id="sym-879271"></a>

## SDMMaterialProperties::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 82 · function

```
void SDMMaterialProperties::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 82–139

```
84 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
86 Если (!EditorWidget.IsValid())
88   Завершает вызов без значения
91 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
93 Если (!MaterialModelBase)
95   Завершает вызов без значения
98 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel();
100 Если (!MaterialModel)
102   Завершает вызов без значения
105 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
107 Если (!EditorOnlyData)
109   Завершает вызов без значения
113 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [EditorOnlyData, InPropertyAboutToChange](EDMMaterialPropertyType InMaterialProperty) { if (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty)) { return EDMIterationResult::Continue; } if (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty)) { UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty); const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData); if (bIsActive) { if (UDMMaterialValue* Value = Cast<UDMMaterialValue>(MaterialProperty->GetComponent(UDynamicMaterialModelEditorOnlyData::AlphaValueName))) { Value->NotifyPreChange(InPropertyAboutToChange); } } } return EDMIterationResult::Continue; } )
```

<a id="sym-879272"></a>

## SDMMaterialProperties::NotifyPreChange::__anon0f3acec40102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 115 · function

```
SDMMaterialProperties::NotifyPreChange::__anon0f3acec40102(EDMMaterialPropertyType InMaterialProperty)
```

Лямбда AST · строки 115–137

```
114 Захват лямбды — [EditorOnlyData, InPropertyAboutToChange]
116 Если (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty))
118   Возвращает EDMIterationResult::Continue
121 Если (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty))
123   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty);
125   Объявляет — const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData);
127   Если (bIsActive)
129     Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(MaterialProperty->GetComponent(UDynamicMaterialModelEditorOnlyData::AlphaValueName)))
131       Вызывает Value->NotifyPreChange(InPropertyAboutToChange)
136 Возвращает EDMIterationResult::Continue
```

<a id="sym-879273"></a>

## SDMMaterialProperties::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 141 · function

```
void SDMMaterialProperties::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 141–198

```
143 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
145 Если (!EditorWidget.IsValid())
147   Завершает вызов без значения
150 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
152 Если (!MaterialModelBase)
154   Завершает вызов без значения
157 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel();
159 Если (!MaterialModel)
161   Завершает вызов без значения
164 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
166 Если (!EditorOnlyData)
168   Завершает вызов без значения
172 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [EditorOnlyData, &InPropertyChangedEvent, InPropertyThatChanged](EDMMaterialPropertyType InMaterialProperty) { if (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty)) { return EDMIterationResult::Continue; } if (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty)) { UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty); const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData); if (bIsActive) { if (UDMMaterialValue* Value = Cast<UDMMaterialValue>(MaterialProperty->GetComponent(UDynamicMaterialModelEditorOnlyData::AlphaValueName))) { Value->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged); } } } return EDMIterationResult::Continue; } )
```

<a id="sym-879274"></a>

## SDMMaterialProperties::NotifyPostChange::__anon0f3acec40202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 174 · function

```
SDMMaterialProperties::NotifyPostChange::__anon0f3acec40202(EDMMaterialPropertyType InMaterialProperty)
```

Лямбда AST · строки 174–196

```
173 Захват лямбды — [EditorOnlyData, &InPropertyChangedEvent, InPropertyThatChanged]
175 Если (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty))
177   Возвращает EDMIterationResult::Continue
180 Если (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty))
182   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty);
184   Объявляет — const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData);
186   Если (bIsActive)
188     Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(MaterialProperty->GetComponent(UDynamicMaterialModelEditorOnlyData::AlphaValueName)))
190       Вызывает Value->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
195 Возвращает EDMIterationResult::Continue
```

<a id="sym-879275"></a>

## SDMMaterialProperties::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 200 · function

```
void SDMMaterialProperties::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 200–224

```
202 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
204   Если (Settings->ShouldAutomaticallyCopyParametersToSourceMaterial())
206     Если (InComponent)
208       Если (UDMMaterialComponent* OriginalComponent = GetOriginalComponent(InComponent))
210         Вызывает IDMParameterContainer::CopyParametersBetween(InComponent, OriginalComponent)
211         Завершает вызов без значения
217 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
219   Если (UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetOriginalMaterialModelBase())
221     Вызывает MaterialModelBase->MarkPreviewModified()
```

<a id="sym-879276"></a>

## SDMMaterialProperties::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 226 · function

```
UDMMaterialComponent * SDMMaterialProperties::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

AST · строки 226–241

```
228 Если (!InPreviewComponent)
230   Возвращает nullptr
233 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
235 Если (!EditorWidget.IsValid())
237   Возвращает nullptr
240 Возвращает EditorWidget->GetOriginalComponent(InPreviewComponent)
```

<a id="sym-879277"></a>

## SDMMaterialProperties::CreateSlot_Content

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 243 · function

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_Content()
```

AST · строки 243–386

```
245 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
247 Если (!EditorWidget.IsValid())
249   Возвращает SNullWidget::NullWidget
252 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
254 Если (!MaterialModelBase)
256   Возвращает SNullWidget::NullWidget
259 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel();
261 Если (!MaterialModel)
263   Возвращает SNullWidget::NullWidget
266 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
268 Если (!EditorOnlyData)
270   Возвращает SNullWidget::NullWidget
273 Объявляет — TGuardValue<bool> ConstructGuard(bConstructing, true);
275 Объявляет — FCustomDetailsViewArgs Args;
276 Записывает в Args.bAllowGlobalExtensions значение false
277 Записывает в Args.bAllowResetToDefault значение false
278 Записывает в Args.bShowCategories значение true
279 Вызывает Args.OnExpansionStateChanged.AddSP(this, &SDMMaterialProperties::OnExpansionStateChanged)
281 Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(Args);
282 Объявляет — TSharedRef<ICustomDetailsViewItem> RootItem = DetailsView->GetRootItem();
284 Объявляет — auto CreateCategory = [&DetailsView, &RootItem, MaterialModelBase](FName InName, const FText& InDisplayName) { TSharedRef<ICustomDetailsViewItem> CategoryItem = DetailsView->CreateCustomCategoryItem(RootItem, InName, InDisplayName)->AsItem(); DetailsView->ExtendTree(RootItem->GetItemId(), ECustomDetailsTreeInsertPosition::Child, CategoryItem); bool bExpansionState = true; FDMWidgetLibrary::Get().GetExpansionState(MaterialModelBase, InName, bExpansionState); DetailsView->SetItemExpansionState( CategoryItem->GetItemId(), bExpansionState ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed ); return CategoryItem; };
300 Объявляет — TSharedRef<ICustomDetailsViewItem> ActiveCategory = CreateCategory(TEXT("Active"), LOCTEXT("ActiveCategory", "Active Channels"));
301 Объявляет — TSharedRef<ICustomDetailsViewItem> InactiveCategory = CreateCategory(TEXT("Inactive"), LOCTEXT("InactiveCategory", "Inactive Channels"));
302 Объявляет — TSharedRef<ICustomDetailsViewItem> IncompatibleCategory = CreateCategory(TEXT("Incompatible"), LOCTEXT("IncompatibleCategory", "Incompatible Channels"));
304 Объявляет — TSharedRef<SVerticalBox> List = SNew(SVerticalBox);
307 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &DetailsView, &ActiveCategory, EditorOnlyData](EDMMaterialPropertyType InMaterialProperty) { if (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty)) { return EDMIterationResult::Continue; } if (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty)) { UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty); const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData); if (bIsActive) { AddProperty(DetailsView, ActiveCategory, MaterialProperty); } } return EDMIterationResult::Continue; } )
332 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &DetailsView, &InactiveCategory, EditorOnlyData](EDMMaterialPropertyType InMaterialProperty) { if (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty)) { return EDMIterationResult::Continue; } if (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty)) { UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty); const bool bIsActive = Slot && MaterialProperty->IsEnabled(); const bool bIsValid = MaterialProperty->IsValidForModel(*EditorOnlyData); if (!bIsActive && bIsValid) { AddProperty(DetailsView, InactiveCategory, MaterialProperty); } } return EDMIterationResult::Continue; } )
358 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &DetailsView, &IncompatibleCategory, EditorOnlyData](EDMMaterialPropertyType InMaterialProperty) { if (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty)) { return EDMIterationResult::Continue; } if (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty)) { UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty); const bool bIsActive = Slot && MaterialProperty->IsEnabled(); const bool bIsValid = MaterialProperty->IsValidForModel(*EditorOnlyData); if (!bIsActive && !bIsValid) { AddProperty(DetailsView, IncompatibleCategory, MaterialProperty); } } return EDMIterationResult::Continue; } )
383 Вызывает DetailsView->RebuildTree(ECustomDetailsViewBuildType::InstantBuild)
385 Возвращает DetailsView
```

<a id="sym-879278"></a>

## SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 285 · function

```
SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40302(FName InName, const FText& InDisplayName)
```

Лямбда AST · строки 285–298

```
284 Захват лямбды — [&DetailsView, &RootItem, MaterialModelBase]
286 Объявляет — TSharedRef<ICustomDetailsViewItem> CategoryItem = DetailsView->CreateCustomCategoryItem(RootItem, InName, InDisplayName)->AsItem();
287 Вызывает DetailsView->ExtendTree(RootItem->GetItemId(), ECustomDetailsTreeInsertPosition::Child, CategoryItem)
289 Объявляет — bool bExpansionState = true;
290 Вызывает FDMWidgetLibrary::Get().GetExpansionState(MaterialModelBase, InName, bExpansionState)
292 Вызывает DetailsView->SetItemExpansionState( CategoryItem->GetItemId(), bExpansionState ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed )
297 Возвращает CategoryItem
```

<a id="sym-879279"></a>

## SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 309 · function

```
SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40402(EDMMaterialPropertyType InMaterialProperty)
```

Лямбда AST · строки 309–328

```
308 Захват лямбды — [this, &DetailsView, &ActiveCategory, EditorOnlyData]
310 Если (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty))
312   Возвращает EDMIterationResult::Continue
315 Если (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty))
317   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty);
319   Объявляет — const bool bIsActive = Slot && MaterialProperty->IsEnabled() && MaterialProperty->IsValidForModel(*EditorOnlyData);
321   Если (bIsActive)
323     Вызывает AddProperty(DetailsView, ActiveCategory, MaterialProperty)
327 Возвращает EDMIterationResult::Continue
```

<a id="sym-879280"></a>

## SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 334 · function

```
SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40502(EDMMaterialPropertyType InMaterialProperty)
```

Лямбда AST · строки 334–354

```
333 Захват лямбды — [this, &DetailsView, &InactiveCategory, EditorOnlyData]
335 Если (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty))
337   Возвращает EDMIterationResult::Continue
340 Если (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty))
342   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty);
344   Объявляет — const bool bIsActive = Slot && MaterialProperty->IsEnabled();
345   Объявляет — const bool bIsValid = MaterialProperty->IsValidForModel(*EditorOnlyData);
347   Если (!bIsActive && bIsValid)
349     Вызывает AddProperty(DetailsView, InactiveCategory, MaterialProperty)
353 Возвращает EDMIterationResult::Continue
```

<a id="sym-879281"></a>

## SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 360 · function

```
SDMMaterialProperties::CreateSlot_Content::__anon0f3acec40602(EDMMaterialPropertyType InMaterialProperty)
```

Лямбда AST · строки 360–380

```
359 Захват лямбды — [this, &DetailsView, &IncompatibleCategory, EditorOnlyData]
361 Если (UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(InMaterialProperty))
363   Возвращает EDMIterationResult::Continue
366 Если (UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty))
368   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForEnabledMaterialProperty(InMaterialProperty);
370   Объявляет — const bool bIsActive = Slot && MaterialProperty->IsEnabled();
371   Объявляет — const bool bIsValid = MaterialProperty->IsValidForModel(*EditorOnlyData);
373   Если (!bIsActive && !bIsValid)
375     Вызывает AddProperty(DetailsView, IncompatibleCategory, MaterialProperty)
379 Возвращает EDMIterationResult::Continue
```

<a id="sym-879282"></a>

## SDMMaterialProperties::AddProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 388 · function

```
void SDMMaterialProperties::AddProperty(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InCategory,UDMMaterialProperty * InProperty)
```

AST · строки 388–434

```
391 Если (!InProperty)
393   Завершает вызов без значения
396 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
398 Если (!Settings)
400   Завершает вызов без значения
403 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
405 Если (!EditorWidget.IsValid())
407   Завершает вызов без значения
410 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
412 Если (!MaterialModel)
414   Завершает вызов без значения
417 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
419 Если (!EditorOnlyData)
421   Завершает вызов без значения
424 Объявляет — TSharedPtr<ICustomDetailsViewCustomItem> Item = InDetailsView->CreateCustomItem(InCategory, InProperty->GetClass()->GetFName());
426 Если (!Item.IsValid())
428   Завершает вызов без значения
431 Вызывает Item->SetWholeRowWidget(CreatePropertyRow(InProperty))
433 Вызывает InDetailsView->ExtendTree(InCategory->GetItemId(), ECustomDetailsTreeInsertPosition::Child, Item->AsItem())
```

<a id="sym-879283"></a>

## SDMMaterialProperties::CreatePropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 436 · function

```
TSharedRef<SWidget> SDMMaterialProperties::CreatePropertyRow(UDMMaterialProperty * InProperty)
```

AST · строки 436–553

```
439 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
440 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
441 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModelBase);
442 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
443 Объявляет — const EDMMaterialPropertyType MaterialProperty = InProperty->GetMaterialProperty();
445 Объявляет — TSharedRef<SBox> PreviewWidgetContainer = SNew(SBox) .WidthOverride(Settings->PropertyPreviewSize + 4.f) .HeightOverride(18.f);
449 Объявляет — TSharedRef<SWidget> PropertyName = CreateSlot_PropertyName(MaterialProperty);
451 Объявляет — TSharedRef<SWidget> Slider = SNullWidget::NullWidget;
453 Объявляет — const bool bValidProperty = InProperty->IsValidForModel(*EditorOnlyData);
454 Объявляет — const bool bPropertyEnabled = bValidProperty && InProperty->IsEnabled() && EditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
454 Операция — ;
456 Если (bPropertyEnabled)
458   Объявляет — TSharedPtr<SDMMaterialComponentPreview> PreviewImage;
460   Записывает в PreviewWidgetContainer значение SNew(SBox) .WidthOverride(Settings->PropertyPreviewSize + 4.f) .HeightOverride(Settings->PropertyPreviewSize + 4.f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(1, 1, 1, 1.f)) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush(UE::DynamicMaterialEditor::Private::EditorDarkBackground)) [ SAssignNew(PreviewImage, SDMMaterialComponentPreview, EditorWidget.ToSharedRef(), InProperty) .PreviewSize(FVector2D(Settings->PropertyPreviewSize)) ] ]
474   Вызывает PropertyPreviewContainers.Add(PreviewWidgetContainer)
475   Вызывает PropertyPreviews.Add(PreviewImage.ToSharedRef())
477   Вызывает PreviewWidgetContainer->SetCursor(EMouseCursor::Hand)
478   Вызывает PreviewWidgetContainer->SetOnMouseButtonUp(FPointerEventHandler::CreateSP(this, &SDMMaterialProperties::OnPropertyClicked, MaterialProperty))
480   Вызывает PropertyName->SetCursor(EMouseCursor::Hand)
481   Вызывает PropertyName->SetOnMouseButtonUp(FPointerEventHandler::CreateSP(this, &SDMMaterialProperties::OnPropertyClicked, MaterialProperty))
483   Записывает в Slider значение CreateGlobalSlider(InProperty)
485 Иначе
487   Вызывает PropertyEmptyContainers.Add(PreviewWidgetContainer)
492 Объявляет — TSharedRef<SHorizontalBox> PropertyWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.f, 5.f, 0.f, 5.f) [ PreviewWidgetContainer ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) .Padding(5.f, 5.f, 0.f, 5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) [ CreateSlot_EnabledButton(MaterialProperty) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) [ PropertyName ] ] + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ Slider ] ];
542 Если (!bPropertyEnabled || !MaterialModelBase->IsA<UDynamicMaterialModel>())
544   Возвращает PropertyWidget
547 Возвращает SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMMaterialProperties::OnAssetDraggedOver, MaterialProperty) .OnAssetsDropped(this, &SDMMaterialProperties::OnAssetsDropped, MaterialProperty) [ PropertyWidget ]
```

<a id="sym-879284"></a>

## SDMMaterialProperties::CreateSlot_EnabledButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 555 · function

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_EnabledButton(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 555–566

```
557 Объявляет — const FDMMaterialEditorPage Page = {EDMMaterialEditorMode::EditSlot, InMaterialProperty};
558 Объявляет — const FText Format = LOCTEXT("PropertyEnableFormat", "Toggle the {0} property.\n\nProperty must be valid for the Material Type.");
559 Объявляет — const FText ToolTip = FText::Format(Format, SDMMaterialPropertySelector::GetSelectButtonText(Page, /* Short Name */ false));
561 Возвращает SNew(SCheckBox) .IsEnabled(this, &SDMMaterialProperties::GetPropertyEnabledEnabled, InMaterialProperty) .IsChecked(this, &SDMMaterialProperties::GetPropertyEnabledState, InMaterialProperty) .OnCheckStateChanged(this, &SDMMaterialProperties::OnPropertyEnabledStateChanged, InMaterialProperty) .ToolTipText(ToolTip)
```

<a id="sym-879285"></a>

## SDMMaterialProperties::CreateSlot_PropertyName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 568 · function

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_PropertyName(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 568–576

```
570 Объявляет — const FDMMaterialEditorPage Page = {EDMMaterialEditorMode::EditSlot, InMaterialProperty};
572 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(SDMMaterialPropertySelector::GetSelectButtonText(Page, /* Short Name */ false)) .ToolTipText(SDMMaterialPropertySelector::GetSelectButtonText(Page, /* Short Name */ false))
```

<a id="sym-879286"></a>

## SDMMaterialProperties::GetPropertyEnabledEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 578 · function

```
bool SDMMaterialProperties::GetPropertyEnabledEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 578–609

```
580 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
582 Если (!EditorWidget.IsValid())
584   Возвращает false
587 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
589 Если (!MaterialModel)
591   Возвращает false
594 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
596 Если (!EditorOnlyData)
598   Возвращает false
601 Объявляет — UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
603 Если (!Property)
605   Возвращает false
608 Возвращает Property->IsValidForModel(*EditorOnlyData)
```

<a id="sym-879287"></a>

## SDMMaterialProperties::GetPropertyEnabledState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 611 · function

```
ECheckBoxState SDMMaterialProperties::GetPropertyEnabledState(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 611–644

```
613 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
615 Если (!EditorWidget.IsValid())
617   Возвращает ECheckBoxState::Unchecked
620 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
622 Если (!MaterialModel)
624   Возвращает ECheckBoxState::Unchecked
627 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
629 Если (!EditorOnlyData)
631   Возвращает ECheckBoxState::Unchecked
634 Объявляет — UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
636 Если (!Property)
638   Возвращает ECheckBoxState::Unchecked
641 Возвращает (Property->IsEnabled() && EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-879288"></a>

## SDMMaterialProperties::OnPropertyEnabledStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 646 · function

```
void SDMMaterialProperties::OnPropertyEnabledStateChanged(ECheckBoxState InState,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 646–694

```
648 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
650 Если (!EditorWidget.IsValid())
652   Завершает вызов без значения
655 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
657 Если (!MaterialModel)
659   Завершает вызов без значения
662 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
664 Если (!EditorOnlyData)
666   Завершает вызов без значения
669 Объявляет — UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
671 Если (!MaterialProperty)
673   Завершает вызов без значения
676 Объявляет — const bool bEnabled = InState == ECheckBoxState::Checked;
678 Вызывает MaterialProperty->SetEnabled(bEnabled)
680 Если (bEnabled)
682   Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty);
684   Если (!Slot)
686     Вызывает EditorOnlyData->AddSlotForMaterialProperty(InMaterialProperty)
690 Вызывает Content.Invalidate()
693 Вызывает EditorWidget->EditProperties()
```

<a id="sym-879289"></a>

## SDMMaterialProperties::OnPropertyClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 696 · function

```
FReply SDMMaterialProperties::OnPropertyClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 696–730

```
699 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
701 Если (!EditorWidget.IsValid())
703   Возвращает FReply::Handled()
706 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
708 Если (!MaterialModel)
710   Возвращает FReply::Handled()
713 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
715 Если (!EditorOnlyData)
717   Возвращает FReply::Handled()
720 Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty);
722 Если (!Slot)
724   Возвращает FReply::Handled()
727 Вызывает EditorWidget->SelectProperty(InMaterialProperty)
729 Возвращает FReply::Handled()
```

<a id="sym-879290"></a>

## SDMMaterialProperties::CreateGlobalSlider

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 732 · function

```
TSharedRef<SWidget> SDMMaterialProperties::CreateGlobalSlider(UDMMaterialProperty * InProperty)
```

AST · строки 732–879

```
734 Если (!InProperty)
736   Возвращает SNullWidget::NullWidget
739 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
741 Если (!EditorWidget.IsValid())
743   Возвращает SNullWidget::NullWidget
746 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
748 Если (!PreviewMaterialModelBase)
750   Возвращает SNullWidget::NullWidget
753 Объявляет — UObject* AlphaObject = InProperty->GetComponent(UDynamicMaterialModelEditorOnlyData::AlphaValueName);
755 Если (!AlphaObject)
757   Возвращает SNullWidget::NullWidget
760 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
762   Записывает в AlphaObject значение MaterialModelDynamic->GetComponentDynamic(AlphaObject->GetFName())
764   Если (!AlphaObject)
766     Возвращает SNullWidget::NullWidget
770 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = nullptr;
772 Если (UDynamicMaterialModelBase* OriginalMaterialModelBase = EditorWidget->GetOriginalMaterialModelBase())
774   Если (UWorld* World = OriginalMaterialModelBase->GetWorld())
776     Если (const UDMWorldSubsystem* const WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
778       Записывает в KeyframeHandler значение WorldSubsystem->GetKeyframeHandler()
783 Объявляет — FCustomDetailsViewArgs Args;
784 Записывает в Args.KeyframeHandler значение KeyframeHandler
785 Записывает в Args.bAllowGlobalExtensions значение true
786 Записывает в Args.bAllowResetToDefault значение true
787 Записывает в Args.bShowCategories значение false
789 Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(Args);
790 Объявляет — FCustomDetailsViewItemId RootId = DetailsView->GetRootItem()->GetItemId();
792 Объявляет — FDMPropertyHandleGenerateParams Params;
793 Записывает в Params.Widget значение this
794 Записывает в Params.NotifyHook значение this
795 Записывает в Params.Object значение AlphaObject
796 Записывает в Params.PreviewMaterialModelBase значение EditorWidget->GetPreviewMaterialModelBase()
797 Записывает в Params.OriginalMaterialModelBase значение EditorWidget->GetOriginalMaterialModelBase()
798 Записывает в Params.PropertyName значение UDMMaterialValue::ValueName
800 Объявляет — FDMPropertyHandle PropertyHandle = FDMWidgetLibrary::Get().GetPropertyHandle(Params);
802 Объявляет — TSharedRef<ICustomDetailsViewItem> AlphaItem = DetailsView->CreateDetailTreeItem(DetailsView->GetRootItem(), PropertyHandle.PreviewHandle.DetailTreeNode.ToSharedRef());
804 Если (UDMMaterialValue* AlphaValue = Cast<UDMMaterialValue>(AlphaObject))
806   Вызывает AlphaItem->SetResetToDefaultOverride(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(AlphaValue, &UDMMaterialValue::CanResetToDefault), FResetToDefaultHandler::CreateUObject(AlphaValue, &UDMMaterialValue::ResetToDefault) ))
811   Если (!AlphaValue->GetOnUpdate().IsBoundToObject(this))
813     Вызывает AlphaValue->GetOnUpdate().AddSP(this, &SDMMaterialProperties::OnComponentUpdated)
816 Иначе
816   Если (UDMMaterialValueDynamic* AlphaValueDynamic = Cast<UDMMaterialValueDynamic>(AlphaObject))
818     Вызывает AlphaItem->SetResetToDefaultOverride(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(AlphaValueDynamic, &UDMMaterialValueDynamic::CanResetToDefault), FResetToDefaultHandler::CreateUObject(AlphaValueDynamic, &UDMMaterialValueDynamic::ResetToDefault) ))
823     Если (!AlphaValueDynamic->GetOnUpdate().IsBoundToObject(this))
825       Вызывает AlphaValueDynamic->GetOnUpdate().AddSP(this, &SDMMaterialProperties::OnComponentUpdated)
829 Вызывает AlphaItem->MakeWidget(nullptr, SharedThis(this))
831 Вызывает SliderItems.Add(AlphaItem)
833 Объявляет — TSharedPtr<SWidget> ValueWidget = AlphaItem->GetWidget(ECustomDetailsViewWidgetType::Value);
834 Объявляет — TSharedPtr<SWidget> ExtensionWidget = AlphaItem->GetWidget(ECustomDetailsViewWidgetType::Extensions);
836 Если (ValueWidget.IsValid())
838   Если (TSharedPtr<SWidget> FoundPropertyValueWidget = FDMWidgetLibrary::Get().FindWidgetInHierarchy(ValueWidget.ToSharedRef(), FDMWidgetLibrary::PropertyValueWidget))
840     Если (TSharedPtr<SWidget> InnerPropertyWidget = FDMWidgetLibrary::Get().GetInnerPropertyValueWidget(FoundPropertyValueWidget.ToSharedRef()))
842       Записывает в ValueWidget значение InnerPropertyWidget
847 Объявляет — const FText PropertyGlobalSliderToolTipFormat = LOCTEXT("PropertyGlobalSliderToolTipFormat", "Change the global {0} value.");
849 Объявляет — const FText PropertyGlobalSliderToolTip = FText::Format( PropertyGlobalSliderToolTipFormat, UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(InProperty->GetMaterialProperty()) );
854 Возвращает SNew(SHorizontalBox) .ToolTipText(PropertyGlobalSliderToolTip) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SBox) .HeightOverride(32.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ ValueWidget.IsValid() ? ValueWidget.ToSharedRef() : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HeightOverride(32.f) .VAlign(EVerticalAlignment::VAlign_Center) [ ExtensionWidget.IsValid() ? ExtensionWidget.ToSharedRef() : SNullWidget::NullWidget ] ]
```

<a id="sym-879291"></a>

## SDMMaterialProperties::OnExpansionStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 881 · function

```
void SDMMaterialProperties::OnExpansionStateChanged(const TSharedRef<ICustomDetailsViewItem> & InItem,bool bInExpansionState)
```

AST · строки 881–910

```
883 Если (bConstructing)
885   Завершает вызов без значения
888 Объявляет — const FCustomDetailsViewItemId& ItemId = InItem->GetItemId();
890 Если (ItemId.GetItemType() != static_cast<uint32>(EDetailNodeType::Category))
892   Завершает вызов без значения
895 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
897 Если (!EditorWidget.IsValid())
899   Завершает вызов без значения
902 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
904 Если (!MaterialModelBase)
906   Завершает вызов без значения
909 Вызывает FDMWidgetLibrary::Get().SetExpansionState(MaterialModelBase, *ItemId.GetItemName(), bInExpansionState)
```

<a id="sym-879292"></a>

## SDMMaterialProperties::OnSettingsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 912 · function

```
void SDMMaterialProperties::OnSettingsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 912–941

```
914 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
916 Если (!Settings)
918   Завершает вызов без значения
921 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
923 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, PropertyPreviewSize))
925   Перебор — for (const TSharedRef<SBox>& PropertyPreviewContainer : PropertyPreviewContainers)
927     Вызывает PropertyPreviewContainer->SetWidthOverride(Settings->PropertyPreviewSize + 4.f)
928     Вызывает PropertyPreviewContainer->SetHeightOverride(Settings->PropertyPreviewSize + 4.f)
931   Перебор — for (const TSharedRef<SBox>& PropertyEmptyContainer : PropertyEmptyContainers)
933     Вызывает PropertyEmptyContainer->SetWidthOverride(Settings->PropertyPreviewSize + 4.f)
936   Перебор — for (const TSharedRef<SDMMaterialComponentPreview>& PropertyPreview : PropertyPreviews)
938     Вызывает PropertyPreview->SetPreviewSize(FVector2D(Settings->PropertyPreviewSize))
```

<a id="sym-879293"></a>

## SDMMaterialProperties::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 943 · function

```
bool SDMMaterialProperties::OnAssetDraggedOver(TArrayView<FAssetData> InAssets,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 943–998

```
945 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
947 Если (!EditorWidget.IsValid())
949   Возвращает false
952 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
954 Если (!MaterialModel)
956   Возвращает false
959 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
961 Если (!EditorOnlyData)
963   Возвращает false
966 Объявляет — UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
968 Если (!Property || !Property->IsEnabled())
970   Возвращает false
973 Объявляет — const TArray<UClass*> AllowedClasses = { UTexture::StaticClass() };
977 Объявляет — TArray<FAssetData> Textures;
979 Перебор — for (const FAssetData& Asset : InAssets)
981   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
983   Если (!AssetClass)
985     Переходит к следующей итерации — continue;
988   Перебор — for (UClass* AllowedClass : AllowedClasses)
990     Если (AssetClass->IsChildOf(AllowedClass))
992       Вызывает Textures.Add(Asset)
997 Возвращает Textures.Num() == 1
```

<a id="sym-879294"></a>

## SDMMaterialProperties::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 1000 · function

```
void SDMMaterialProperties::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 1000–1018

```
1003 Перебор — for (const FAssetData& Asset : InAssets)
1005   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
1007   Если (!AssetClass)
1009     Переходит к следующей итерации — continue;
1012   Если (AssetClass->IsChildOf(UTexture::StaticClass()))
1014     Вызывает HandleDrop_Texture(Cast<UTexture>(Asset.GetAsset()), InMaterialProperty)
1015     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879295"></a>

## SDMMaterialProperties::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.cpp, строка 1020 · function

```
void SDMMaterialProperties::HandleDrop_Texture(UTexture * InTexture,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 1020–1083

```
1022 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
1024 Если (!EditorWidget.IsValid())
1026   Завершает вызов без значения
1029 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
1031 Если (!MaterialModel)
1033   Завершает вызов без значения
1036 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
1038 Если (!EditorOnlyData)
1040   Завершает вызов без значения
1043 Объявляет — UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
1045 Если (!Property || !Property->IsEnabled())
1047   Завершает вызов без значения
1050 Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty);
1052 Если (!Slot)
1054   Завершает вызов без значения
1057 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("ReplaceSlotsTextureSet", "Material Designer Channel.\n\n" "Replace Slot?\n\n" "- Yes: Delete Layers.\n" "- No: Add Layer.\n" "- Cancel") );
1067 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DropTexture", "Drop Texture On Channel"));
1069 Выбор ветви — switch (Result)
1071   Ветка EAppReturnType::Yes
1072     Вызывает UDMMaterialSlotFunctionLibrary::AddTextureLayer(Slot, InTexture, InMaterialProperty, /* Replace Slot */ true)
1073     Выходит из ближайшего цикла или switch — break;
1075   Ветка EAppReturnType::No
1076     Вызывает UDMMaterialSlotFunctionLibrary::AddTextureLayer(Slot, InTexture, InMaterialProperty, /* Replace Slot */ false)
1077     Выходит из ближайшего цикла или switch — break;
1079   Ветка default
1080     Вызывает Transaction.Transaction.Cancel()
1081     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879296"></a>

## SDMMaterialProperties::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 28 · function

```
SDMMaterialProperties::SLATE_DECLARE_WIDGET(SDMMaterialProperties,SCompoundWidget)
```

Границы Ctags · строки 28–30

```
30 Пустое тело функции.
```

<a id="sym-879297"></a>

## SDMMaterialProperties::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 36 · prototype

```
void SDMMaterialProperties::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879269)

<a id="sym-879298"></a>

## SDMMaterialProperties::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 38 · prototype

```
void SDMMaterialProperties::Validate()
```

[Разбор связанной реализации](symbols-0880.md#sym-879270)

<a id="sym-879299"></a>

## SDMMaterialProperties::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 41 · prototype

```
void SDMMaterialProperties::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0880.md#sym-879271)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-879300"></a>

## SDMMaterialProperties::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 42 · prototype

```
void SDMMaterialProperties::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0880.md#sym-879273)

<a id="sym-879301"></a>

## SDMMaterialProperties::CreateSlot_Content

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 58 · prototype

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_Content()
```

[Разбор связанной реализации](symbols-0880.md#sym-879277)

<a id="sym-879302"></a>

## SDMMaterialProperties::AddProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 60 · prototype

```
void SDMMaterialProperties::AddProperty(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InCategory,UDMMaterialProperty * InProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879282)

<a id="sym-879303"></a>

## SDMMaterialProperties::CreatePropertyRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 63 · prototype

```
TSharedRef<SWidget> SDMMaterialProperties::CreatePropertyRow(UDMMaterialProperty * InProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879283)

<a id="sym-879304"></a>

## SDMMaterialProperties::CreateSlot_EnabledButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 65 · prototype

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_EnabledButton(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879284)

<a id="sym-879305"></a>

## SDMMaterialProperties::CreateSlot_PropertyName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 67 · prototype

```
TSharedRef<SWidget> SDMMaterialProperties::CreateSlot_PropertyName(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879285)

<a id="sym-879306"></a>

## SDMMaterialProperties::GetPropertyEnabledEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 69 · prototype

```
bool SDMMaterialProperties::GetPropertyEnabledEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879286)

<a id="sym-879307"></a>

## SDMMaterialProperties::GetPropertyEnabledState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 70 · prototype

```
ECheckBoxState SDMMaterialProperties::GetPropertyEnabledState(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879287)

<a id="sym-879308"></a>

## SDMMaterialProperties::OnPropertyEnabledStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 71 · prototype

```
void SDMMaterialProperties::OnPropertyEnabledStateChanged(ECheckBoxState InState,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879288)

<a id="sym-879309"></a>

## SDMMaterialProperties::OnPropertyClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 73 · prototype

```
FReply SDMMaterialProperties::OnPropertyClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879289)

<a id="sym-879310"></a>

## SDMMaterialProperties::CreateGlobalSlider

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 75 · prototype

```
TSharedRef<SWidget> SDMMaterialProperties::CreateGlobalSlider(UDMMaterialProperty * InProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879290)

<a id="sym-879311"></a>

## SDMMaterialProperties::OnExpansionStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 77 · prototype

```
void SDMMaterialProperties::OnExpansionStateChanged(const TSharedRef<ICustomDetailsViewItem> & InItem,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-0880.md#sym-879291)

<a id="sym-879312"></a>

## SDMMaterialProperties::OnSettingsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 79 · prototype

```
void SDMMaterialProperties::OnSettingsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879292)

<a id="sym-879313"></a>

## SDMMaterialProperties::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 81 · prototype

```
bool SDMMaterialProperties::OnAssetDraggedOver(TArrayView<FAssetData> InAssets,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879293)

<a id="sym-879314"></a>

## SDMMaterialProperties::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 83 · prototype

```
void SDMMaterialProperties::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879294)

<a id="sym-879315"></a>

## SDMMaterialProperties::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 85 · prototype

```
void SDMMaterialProperties::HandleDrop_Texture(UTexture * InTexture,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879295)

<a id="sym-879316"></a>

## SDMMaterialProperties::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 87 · prototype

```
void SDMMaterialProperties::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879275)

<a id="sym-879317"></a>

## SDMMaterialProperties::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialProperties.h, строка 89 · prototype

```
UDMMaterialComponent * SDMMaterialProperties::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879276)

<a id="sym-879318"></a>

## SDMMaterialPropertySelector::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 24 · function

```
void SDMMaterialPropertySelector::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-879319"></a>

## SDMMaterialPropertySelector::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 28 · function

```
void SDMMaterialPropertySelector::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

AST · строки 28–43

```
30 Записывает в EditorWidgetWeak значение InEditorWidget
32 Вызывает SetCanTick(false)
34 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() [ CreateSlot_PropertyList() ] ]
```

<a id="sym-879320"></a>

## SDMMaterialPropertySelector::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 45 · function

```
TSharedPtr<SDMMaterialEditor> SDMMaterialPropertySelector::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-879321"></a>

## SDMMaterialPropertySelector::SetSelectedProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 50 · function

```
void SDMMaterialPropertySelector::SetSelectedProperty(const FDMMaterialEditorPage & InPage)
```

AST · строки 50–69

```
52 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
54 Если (!EditorWidget.IsValid())
56   Завершает вызов без значения
59 Выбор ветви — switch (InPage.EditorMode)
61   Ветка EDMMaterialEditorMode::MaterialPreview
62     Вызывает OpenMaterialPreviewTab()
63     Выходит из ближайшего цикла или switch — break;
65   Ветка default
66     Вызывает EditorWidget->SetActivePage(InPage)
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879322"></a>

## SDMMaterialPropertySelector::SetupMaterialPreviewButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 71 · function

```
void SDMMaterialPropertySelector::SetupMaterialPreviewButton(const TSharedRef<SWidget> & InSelectButton)
```

AST · строки 71–88

```
73 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
75 Если (!EditorWidget.IsValid())
77   Завершает вызов без значения
80 Объявляет — TSharedPtr<IToolTip> PreviewToolTip = EditorWidget->GetMaterialPreviewToolTip();
82 Если (!PreviewToolTip.IsValid())
84   Завершает вызов без значения
87 Вызывает InSelectButton->SetToolTip(PreviewToolTip)
```

<a id="sym-879323"></a>

## SDMMaterialPropertySelector::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 90 · function

```
void SDMMaterialPropertySelector::OpenMaterialPreviewTab()
```

AST · строки 90–100

```
92 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
94 Если (!EditorWidget.IsValid())
96   Завершает вызов без значения
99 Вызывает EditorWidget->OpenMaterialPreviewTab()
```

<a id="sym-879324"></a>

## SDMMaterialPropertySelector::GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 102 · function

```
UDynamicMaterialModelEditorOnlyData * SDMMaterialPropertySelector::GetEditorOnlyData() const
```

AST · строки 102–119

```
104 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
106 Если (!EditorWidget.IsValid())
108   Возвращает nullptr
111 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
113 Если (!IsValid(MaterialModel))
115   Возвращает nullptr
118 Возвращает UDynamicMaterialModelEditorOnlyData::Get(MaterialModel)
```

<a id="sym-879325"></a>

## SDMMaterialPropertySelector::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 121 · function

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialPropertySelector::GetSlotEditorWidget() const
```

AST · строки 121–131

```
123 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
125 Если (!EditorWidget.IsValid())
127   Возвращает nullptr
130 Возвращает EditorWidget->GetSlotEditorWidget()
```

<a id="sym-879326"></a>

## SDMMaterialPropertySelector::CreateSlot_EnabledButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 133 · function

```
TSharedRef<SWidget> SDMMaterialPropertySelector::CreateSlot_EnabledButton(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 133–143

```
135 Объявляет — const FText Format = LOCTEXT("PropertyEnableFormat", "Toggle the {0} property.\n\nProperty must be valid for the Material Type.");
136 Объявляет — const FText ToolTip = FText::Format(Format, GetSelectButtonText({EDMMaterialEditorMode::EditSlot, InMaterialProperty}, /* Short Name */ false));
138 Возвращает SNew(SCheckBox) .IsEnabled(this, &SDMMaterialPropertySelector::GetPropertyEnabledEnabled, InMaterialProperty) .IsChecked(this, &SDMMaterialPropertySelector::GetPropertyEnabledState, InMaterialProperty) .OnCheckStateChanged(this, &SDMMaterialPropertySelector::OnPropertyEnabledStateChanged, InMaterialProperty) .ToolTipText(ToolTip)
```

<a id="sym-879327"></a>

## SDMMaterialPropertySelector::GetSelectButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 145 · function

```
FText SDMMaterialPropertySelector::GetSelectButtonText(const FDMMaterialEditorPage & InPage,bool bInShortName)
```

AST · строки 145–173

```
148 Выбор ветви — switch (InPage.EditorMode)
150   Ветка EDMMaterialEditorMode::MaterialPreview
151     Возвращает bInShortName ? LOCTEXT("MaterialPreviewShort", "Prev") : LOCTEXT("MaterialPreview", "Material Preview")
155   Ветка EDMMaterialEditorMode::GlobalSettings
156     Возвращает bInShortName ? LOCTEXT("GlobalSettingsShort", "Global") : LOCTEXT("GlobalSettings", "Global Settings")
160   Ветка EDMMaterialEditorMode::Properties
161     Возвращает bInShortName ? LOCTEXT("ChannelsShort", "Chans") : LOCTEXT("Channels", "Channels")
165   Ветка EDMMaterialEditorMode::EditSlot
166     Возвращает bInShortName ? UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(InPage.MaterialProperty) : UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(InPage.MaterialProperty)
170   Ветка default
171     Возвращает FText::GetEmpty()
```

<a id="sym-879328"></a>

## SDMMaterialPropertySelector::GetButtonToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 175 · function

```
FText SDMMaterialPropertySelector::GetButtonToolTip(const FDMMaterialEditorPage & InPage)
```

AST · строки 175–197

```
177 Выбор ветви — switch (InPage.EditorMode)
179   Ветка EDMMaterialEditorMode::MaterialPreview
180     Возвращает LOCTEXT("MaterialPreviewToolTip", "Show a preview of the Material.")
182   Ветка EDMMaterialEditorMode::GlobalSettings
183     Возвращает LOCTEXT("GeneralSettingsToolTip", "Edit the Material Global Settings.")
185   Ветка EDMMaterialEditorMode::Properties
186     Возвращает LOCTEXT("PropertyPreviewsToolTip", "Preview and toggle the Material Channels.")
188   Ветка EDMMaterialEditorMode::EditSlot
190     Объявляет — const FText Format = LOCTEXT("PropertySelectFormat", "Edit the {0} channel.");
191     Возвращает FText::Format(Format, GetSelectButtonText(InPage, /* Short Name */ false))
194   Ветка default
195     Возвращает FText::GetEmpty()
```

<a id="sym-879329"></a>

## SDMMaterialPropertySelector::IsPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 199 · function

```
bool SDMMaterialPropertySelector::IsPropertyEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 199–209

```
201 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
203 Если (!EditorOnlyData)
205   Возвращает false
208 Возвращает !!EditorOnlyData->GetMaterialProperty(InMaterialProperty)
```

<a id="sym-879330"></a>

## SDMMaterialPropertySelector::SetPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 211 · function

```
bool SDMMaterialPropertySelector::SetPropertyEnabled(EDMMaterialPropertyType InMaterialProperty,bool bInEnabled)
```

AST · строки 211–249

```
213 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
215 Если (!EditorOnlyData)
217   Возвращает false
220 Объявляет — UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
222 Если (!MaterialProperty)
224   Возвращает false
227 Вызывает MaterialProperty->SetEnabled(bInEnabled)
229 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
231   Если (InMaterialProperty == EditorWidget->GetSelectedPropertyType())
233     Вызывает SetSelectedProperty(FDMMaterialEditorPage::GlobalSettings)
237 Если (!bInEnabled)
239   Возвращает true
242 Если (EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty))
244   Возвращает true
248 Возвращает !!EditorOnlyData->AddSlotForMaterialProperty(InMaterialProperty)
```

<a id="sym-879331"></a>

## SDMMaterialPropertySelector::DoesPropertySlotExist

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 251 · function

```
bool SDMMaterialPropertySelector::DoesPropertySlotExist(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 251–273

```
253 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
255 Если (!EditorOnlyData)
257   Возвращает false
260 Объявляет — UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
262 Если (!MaterialProperty)
264   Возвращает false
267 Если (!MaterialProperty->IsEnabled())
269   Возвращает false
272 Возвращает !!EditorOnlyData->GetSlotForMaterialProperty(InMaterialProperty)
```

<a id="sym-879332"></a>

## SDMMaterialPropertySelector::GetPropertyEnabledEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 275 · function

```
bool SDMMaterialPropertySelector::GetPropertyEnabledEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 275–292

```
277 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetEditorOnlyData();
279 Если (!EditorOnlyData)
281   Возвращает false
284 Объявляет — UDMMaterialProperty* MaterialProperty = EditorOnlyData->GetMaterialProperty(InMaterialProperty);
286 Если (!MaterialProperty)
288   Возвращает false
291 Возвращает MaterialProperty->IsValidForModel(*EditorOnlyData)
```

<a id="sym-879333"></a>

## SDMMaterialPropertySelector::GetPropertyEnabledState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 294 · function

```
ECheckBoxState SDMMaterialPropertySelector::GetPropertyEnabledState(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 294–299

```
296 Возвращает (GetPropertyEnabledEnabled(InMaterialProperty) && DoesPropertySlotExist(InMaterialProperty)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-879334"></a>

## SDMMaterialPropertySelector::OnPropertyEnabledStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 301 · function

```
void SDMMaterialPropertySelector::OnPropertyEnabledStateChanged(ECheckBoxState InState,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 301–312

```
303 Объявляет — const bool bSetEnabled = InState == ECheckBoxState::Checked;
305 Если (SetPropertyEnabled(InMaterialProperty, /* Enabled */ bSetEnabled))
307   Если (bSetEnabled)
309     Вызывает SetSelectedProperty({EDMMaterialEditorMode::EditSlot, InMaterialProperty})
```

<a id="sym-879335"></a>

## SDMMaterialPropertySelector::GetPropertySelectEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 314 · function

```
bool SDMMaterialPropertySelector::GetPropertySelectEnabled(FDMMaterialEditorPage InPage) const
```

AST · строки 314–324

```
316 Выбор ветви — switch (InPage.EditorMode)
318   Ветка EDMMaterialEditorMode::EditSlot
319     Возвращает GetPropertyEnabledEnabled(InPage.MaterialProperty) && DoesPropertySlotExist(InPage.MaterialProperty)
321   Ветка default
322     Возвращает true
```

<a id="sym-879336"></a>

## SDMMaterialPropertySelector::GetPropertySelectState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 326 · function

```
ECheckBoxState SDMMaterialPropertySelector::GetPropertySelectState(FDMMaterialEditorPage InPage) const
```

AST · строки 326–350

```
328 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
330 Если (!EditorWidget.IsValid())
332   Возвращает ECheckBoxState::Undetermined
335 Выбор ветви — switch (InPage.EditorMode)
337   Ветка default
338     Возвращает EditorWidget->GetEditMode() == InPage.EditorMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
342   Ветка EDMMaterialEditorMode::MaterialPreview
343     Возвращает ECheckBoxState::Unchecked
345   Ветка EDMMaterialEditorMode::EditSlot
346     Возвращает InPage.MaterialProperty == EditorWidget->GetSelectedPropertyType() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-879337"></a>

## SDMMaterialPropertySelector::OnPropertySelectStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 352 · function

```
void SDMMaterialPropertySelector::OnPropertySelectStateChanged(ECheckBoxState InState,FDMMaterialEditorPage InPage)
```

AST · строки 352–360

```
354 Если (InState != ECheckBoxState::Checked)
356   Завершает вызов без значения
359 Вызывает SetSelectedProperty(InPage)
```

<a id="sym-879338"></a>

## SDMMaterialPropertySelector::GetPropertySelectButtonChipColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.cpp, строка 362 · function

```
FSlateColor SDMMaterialPropertySelector::GetPropertySelectButtonChipColor(FDMMaterialEditorPage InPage) const
```

AST · строки 362–382

```
364 Выбор ветви — switch (InPage.EditorMode)
366   Ветка EDMMaterialEditorMode::MaterialPreview
367   Ветка EDMMaterialEditorMode::GlobalSettings
368   Ветка EDMMaterialEditorMode::Properties
369     Возвращает FStyleColors::AccentGreen
371   Ветка EDMMaterialEditorMode::EditSlot
372     Если (GetPropertySelectEnabled({EDMMaterialEditorMode::EditSlot, InPage.MaterialProperty}))
374       Возвращает FStyleColors::Primary
379   Ветка default
380     Возвращает FStyleColors::Panel
```

<a id="sym-879339"></a>

## SDMMaterialPropertySelector::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 32 · function

```
SDMMaterialPropertySelector::SLATE_DECLARE_WIDGET(SDMMaterialPropertySelector,SCompoundWidget)
```

Границы Ctags · строки 32–34

```
34 Пустое тело функции.
```

<a id="sym-879340"></a>

## SDMMaterialPropertySelector::GetSelectButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 38 · prototype

```
FText SDMMaterialPropertySelector::GetSelectButtonText(const FDMMaterialEditorPage & InPage,bool bInShortName)
```

[Разбор связанной реализации](symbols-0880.md#sym-879327)

<a id="sym-879341"></a>

## SDMMaterialPropertySelector::GetButtonToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 40 · prototype

```
FText SDMMaterialPropertySelector::GetButtonToolTip(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879328)

<a id="sym-879342"></a>

## SDMMaterialPropertySelector::~SDMMaterialPropertySelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 42 · prototype

```
SDMMaterialPropertySelector::~SDMMaterialPropertySelector()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879343"></a>

## SDMMaterialPropertySelector::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 44 · prototype

```
void SDMMaterialPropertySelector::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> InEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879319)

<a id="sym-879344"></a>

## SDMMaterialPropertySelector::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 46 · prototype

```
TSharedPtr<SDMMaterialEditor> SDMMaterialPropertySelector::GetEditorWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879320)

<a id="sym-879345"></a>

## SDMMaterialPropertySelector::GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 51 · prototype

```
UDynamicMaterialModelEditorOnlyData * SDMMaterialPropertySelector::GetEditorOnlyData() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879324)

<a id="sym-879346"></a>

## SDMMaterialPropertySelector::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 53 · prototype

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialPropertySelector::GetSlotEditorWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879325)

<a id="sym-879347"></a>

## SDMMaterialPropertySelector::CreateSlot_PropertyList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 55 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector::CreateSlot_PropertyList()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-879348"></a>

## SDMMaterialPropertySelector::CreateSlot_EnabledButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 57 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector::CreateSlot_EnabledButton(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879326)

<a id="sym-879349"></a>

## SDMMaterialPropertySelector::CreateSlot_SelectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 59 · prototype

```
TSharedRef<SWidget> SDMMaterialPropertySelector::CreateSlot_SelectButton(const FDMMaterialEditorPage & InPage)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-879350"></a>

## SDMMaterialPropertySelector::IsPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 61 · prototype

```
bool SDMMaterialPropertySelector::IsPropertyEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879329)

<a id="sym-879351"></a>

## SDMMaterialPropertySelector::SetPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 63 · prototype

```
bool SDMMaterialPropertySelector::SetPropertyEnabled(EDMMaterialPropertyType InMaterialProperty,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0880.md#sym-879330)

<a id="sym-879352"></a>

## SDMMaterialPropertySelector::DoesPropertySlotExist

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 65 · prototype

```
bool SDMMaterialPropertySelector::DoesPropertySlotExist(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879331)

<a id="sym-879353"></a>

## SDMMaterialPropertySelector::GetPropertyEnabledEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 67 · prototype

```
bool SDMMaterialPropertySelector::GetPropertyEnabledEnabled(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879332)

<a id="sym-879354"></a>

## SDMMaterialPropertySelector::GetPropertyEnabledState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 68 · prototype

```
ECheckBoxState SDMMaterialPropertySelector::GetPropertyEnabledState(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879333)

<a id="sym-879355"></a>

## SDMMaterialPropertySelector::OnPropertyEnabledStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 69 · prototype

```
void SDMMaterialPropertySelector::OnPropertyEnabledStateChanged(ECheckBoxState InState,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879334)

<a id="sym-879356"></a>

## SDMMaterialPropertySelector::GetPropertySelectEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 71 · prototype

```
bool SDMMaterialPropertySelector::GetPropertySelectEnabled(FDMMaterialEditorPage InPage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879335)

<a id="sym-879357"></a>

## SDMMaterialPropertySelector::GetPropertySelectState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 72 · prototype

```
ECheckBoxState SDMMaterialPropertySelector::GetPropertySelectState(FDMMaterialEditorPage InPage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879336)

<a id="sym-879358"></a>

## SDMMaterialPropertySelector::OnPropertySelectStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 73 · prototype

```
void SDMMaterialPropertySelector::OnPropertySelectStateChanged(ECheckBoxState InState,FDMMaterialEditorPage InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879337)

<a id="sym-879359"></a>

## SDMMaterialPropertySelector::GetPropertySelectButtonChipColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 74 · prototype

```
FSlateColor SDMMaterialPropertySelector::GetPropertySelectButtonChipColor(FDMMaterialEditorPage InPage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879338)

<a id="sym-879360"></a>

## SDMMaterialPropertySelector::SetSelectedProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 76 · prototype

```
void SDMMaterialPropertySelector::SetSelectedProperty(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879321)

<a id="sym-879361"></a>

## SDMMaterialPropertySelector::SetupMaterialPreviewButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 78 · prototype

```
void SDMMaterialPropertySelector::SetupMaterialPreviewButton(const TSharedRef<SWidget> & InSelectButton)
```

[Разбор связанной реализации](symbols-0880.md#sym-879322)

<a id="sym-879362"></a>

## SDMMaterialPropertySelector::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialPropertySelector.h, строка 80 · prototype

```
void SDMMaterialPropertySelector::OpenMaterialPreviewTab()
```

[Разбор связанной реализации](symbols-0880.md#sym-879323)

<a id="sym-879363"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 64 · function

```
UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::SLATE_DECLARE_WIDGET(SDMLayerOpacityEditor,SDMMaterialComponentEditor)
```

Границы Ctags · строки 64–67

```
67 Пустое тело функции.
```

<a id="sym-879364"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::SDMLayerOpacityEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 71 · function

```
UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::SDMLayerOpacityEditor()
```

Выполняет присваивание bShowCategories из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в bShowCategories значение false
```

<a id="sym-879365"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::~SDMLayerOpacityEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 76 · prototype

```
UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::~SDMLayerOpacityEditor()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879366"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 78 · function

```
void UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InMaterialComponent)
```

AST · строки 78–85

```
80 Вызывает SDMMaterialComponentEditor::Construct( SDMMaterialComponentEditor::FArguments(), InEditorWidget, InMaterialComponent )
```

<a id="sym-879367"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 89 · function

```
TArray<FDMPropertyHandle> UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::GetPropertyRows()
```

AST · строки 89–124

```
91 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
93 Если (!EditorWidget)
95   Возвращает {}
98 Объявляет — TArray<FDMPropertyHandle> PropertyRows;
99 Объявляет — TSet<UObject*> ProcessedObjects;
101 Объявляет — UDMMaterialValue* Value = Cast<UDMMaterialValue>(GetComponent());
103 Объявляет — FDMComponentPropertyRowGeneratorParams Params(PropertyRows, ProcessedObjects);
104 Записывает в Params.NotifyHook значение this
105 Записывает в Params.Owner значение this
106 Записывает в Params.Object значение Value
107 Записывает в Params.PreviewMaterialModelBase значение EditorWidget->GetPreviewMaterialModelBase()
108 Записывает в Params.OriginalMaterialModelBase значение EditorWidget->GetOriginalMaterialModelBase()
110 Объявляет — FDMPropertyHandle& Handle = Params.PropertyRows->Add_GetRef( FDMWidgetLibrary::Get().GetPropertyHandle(Params.CreatePropertyHandleParams(UDMMaterialValue::ValueName)) );
114 Записывает в Handle.NameOverride значение LOCTEXT("LayerOpacity", "Layer Opacity")
116 Записывает в Handle.ResetToDefaultOverride значение FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateUObject(Value, &UDMMaterialValue::CanResetToDefault), FResetToDefaultHandler::CreateUObject(Value, &UDMMaterialValue::ResetToDefault) )
121 Вызывает BindPropertyRowUpdateDelegates(PropertyRows)
123 Возвращает PropertyRows
```

<a id="sym-879368"></a>

## UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 128 · function

```
void UE::DynamicMaterialEditor::Private::SDMLayerOpacityEditor::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-879369"></a>

## SDMMaterialSlotEditor::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 133 · function

```
void SDMMaterialSlotEditor::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-879370"></a>

## SDMMaterialSlotEditor::~SDMMaterialSlotEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 137 · function

```
SDMMaterialSlotEditor::~SDMMaterialSlotEditor()
```

AST · строки 137–151

```
139 Вызывает FDMWidgetLibrary::Get().ClearPropertyHandles(this)
141 Если (!FDynamicMaterialModule::AreUObjectsSafe())
143   Завершает вызов без значения
146 Если (UDMMaterialSlot* Slot = GetSlot())
148   Вызывает Slot->GetOnPropertiesUpdateDelegate().RemoveAll(this)
149   Вызывает Slot->GetOnLayersUpdateDelegate().RemoveAll(this)
```

<a id="sym-879371"></a>

## SDMMaterialSlotEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 153 · function

```
void SDMMaterialSlotEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialSlot * InSlot)
```

AST · строки 153–173

```
155 Записывает в EditorWidgetWeak значение InEditorWidget
156 Записывает в MaterialSlotWeak значение InSlot
158 Вызывает SetCanTick(false)
160 Записывает в bIsDynamic значение !Cast<UDynamicMaterialModel>(InEditorWidget->GetPreviewMaterialModelBase())
162 Записывает в ContentSlot значение TDMWidgetSlot<SWidget>(SharedThis(this), 0, SNullWidget::NullWidget)
164 Если (!IsValid(InSlot))
166   Завершает вызов без значения
169 Вызывает InSlot->GetOnPropertiesUpdateDelegate().AddSP(this, &SDMMaterialSlotEditor::OnSlotPropertiesUpdated)
170 Вызывает InSlot->GetOnLayersUpdateDelegate().AddSP(this, &SDMMaterialSlotEditor::OnSlotLayersUpdated)
172 Операция — ContentSlot << CreateSlot_Container()
```

<a id="sym-879372"></a>

## SDMMaterialSlotEditor::ValidateSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 175 · function

```
void SDMMaterialSlotEditor::ValidateSlots()
```

AST · строки 175–208

```
177 Если (!MaterialSlotWeak.IsValid())
179   Если (ContentSlot.HasWidget())
181     Вызывает ContentSlot.ClearWidget()
184   Завершает вызов без значения
187 Если (ContentSlot.HasBeenInvalidated())
189   Операция — ContentSlot << CreateSlot_Container()
191 Иначе
193   Если (SlotSettingsSlot.HasBeenInvalidated())
195     Операция — SlotSettingsSlot << CreateSlot_SlotSettings()
198   Если (LayerViewSlot.HasBeenInvalidated())
200     Операция — LayerViewSlot << CreateSlot_LayerView()
203   Если (LayerSettingsSlot.HasBeenInvalidated())
205     Операция — LayerSettingsSlot << CreateSlot_LayerSettings()
```

<a id="sym-879373"></a>

## SDMMaterialSlotEditor::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 210 · function

```
TSharedPtr<SDMMaterialEditor> SDMMaterialSlotEditor::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-879374"></a>

## SDMMaterialSlotEditor::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 215 · function

```
UDMMaterialSlot * SDMMaterialSlotEditor::GetSlot() const
```

Возвращает результат MaterialSlotWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает MaterialSlotWeak.Get()
```

<a id="sym-879375"></a>

## SDMMaterialSlotEditor::ClearSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 220 · function

```
void SDMMaterialSlotEditor::ClearSelection()
```

Передаёт управление LayerViewSlot->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает LayerViewSlot->ClearSelection()
```

<a id="sym-879376"></a>

## SDMMaterialSlotEditor::CanAddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 225 · function

```
bool SDMMaterialSlotEditor::CanAddNewLayer() const
```

AST · строки 225–242

```
227 Объявляет — UDMMaterialSlot* Slot = GetSlot();
229 Если (!Slot)
231   Возвращает false
234 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
236 Если (!EditorOnlyData)
238   Возвращает false
241 Возвращает !EditorOnlyData->GetMaterialPropertiesForSlot(Slot).IsEmpty()
```

<a id="sym-879377"></a>

## SDMMaterialSlotEditor::AddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 244 · function

```
void SDMMaterialSlotEditor::AddNewLayer()
```

AST · строки 244–275

```
246 Объявляет — UDMMaterialSlot* Slot = GetSlot();
248 Если (!Slot)
250   Завершает вызов без значения
253 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
254 Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = EditorOnlyData->GetMaterialPropertiesForSlot(Slot);
256 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("AddNewLayer", "Add New Layer"));
257 Вызывает Slot->Modify()
259 Объявляет — UDMMaterialLayerObject* NewLayer = Slot->AddDefaultLayer(SlotProperties[0]);
261 Если (!NewLayer)
263   Завершает вызов без значения
266 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
268   Вызывает EditorWidget->EditSlot(Slot)
270   Если (UDMMaterialStage* Stage = NewLayer->GetFirstValidStage(EDMMaterialLayerStage::All))
272     Вызывает EditorWidget->EditComponent(Stage)
```

<a id="sym-879378"></a>

## SDMMaterialSlotEditor::CanInsertNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 277 · function

```
bool SDMMaterialSlotEditor::CanInsertNewLayer() const
```

AST · строки 277–280

```
279 Возвращает !!LayerViewSlot->GetSelectedLayer()
```

<a id="sym-879379"></a>

## SDMMaterialSlotEditor::InsertNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 282 · function

```
void SDMMaterialSlotEditor::InsertNewLayer()
```

AST · строки 282–320

```
284 Объявляет — UDMMaterialLayerObject* SelectedLayer = LayerViewSlot->GetSelectedLayer();
286 Если (!SelectedLayer)
288   Завершает вызов без значения
291 Объявляет — UDMMaterialSlot* Slot = GetSlot();
293 Если (!Slot)
295   Завершает вызов без значения
298 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("InsertNewLayer", "Insert New Layer"));
299 Вызывает Slot->Modify()
301 Объявляет — UDMMaterialLayerObject* NewLayer = Slot->AddDefaultLayer(SelectedLayer->GetMaterialProperty());
303 Если (!NewLayer)
305   Вызывает Transaction.Transaction.Cancel()
306   Завершает вызов без значения
309 Вызывает Slot->MoveLayerAfter(SelectedLayer, NewLayer)
311 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
313   Вызывает EditorWidget->EditSlot(Slot)
315   Если (UDMMaterialStage* Stage = NewLayer->GetFirstValidStage(EDMMaterialLayerStage::All))
317     Вызывает EditorWidget->EditComponent(Stage)
```

<a id="sym-879380"></a>

## SDMMaterialSlotEditor::CanCopySelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 322 · function

```
bool SDMMaterialSlotEditor::CanCopySelectedLayer() const
```

AST · строки 322–325

```
324 Возвращает !!LayerViewSlot->GetSelectedLayer()
```

<a id="sym-879381"></a>

## SDMMaterialSlotEditor::CopySelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 327 · function

```
void SDMMaterialSlotEditor::CopySelectedLayer()
```

AST · строки 327–332

```
329 Объявляет — UDMMaterialLayerObject* SelectedLayer = LayerViewSlot->GetSelectedLayer();
331 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedLayer->SerializeToString())
```

<a id="sym-879382"></a>

## SDMMaterialSlotEditor::CanCutSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 334 · function

```
bool SDMMaterialSlotEditor::CanCutSelectedLayer() const
```

AST · строки 334–337

```
336 Возвращает CanCopySelectedLayer() && CanDeleteSelectedLayer()
```

<a id="sym-879383"></a>

## SDMMaterialSlotEditor::CutSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 339 · function

```
void SDMMaterialSlotEditor::CutSelectedLayer()
```

AST · строки 339–345

```
341 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("CutLayer", "Cut Layer"));
343 Вызывает CopySelectedLayer()
344 Вызывает DeleteSelectedLayer()
```

<a id="sym-879384"></a>

## SDMMaterialSlotEditor::CanPasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 347 · function

```
bool SDMMaterialSlotEditor::CanPasteLayer() const
```

AST · строки 347–353

```
349 Объявляет — FString ClipboardContent;
350 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
352 Возвращает !ClipboardContent.IsEmpty()
```

<a id="sym-879385"></a>

## SDMMaterialSlotEditor::PasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 355 · function

```
void SDMMaterialSlotEditor::PasteLayer()
```

AST · строки 355–388

```
357 Объявляет — UDMMaterialSlot* Slot = GetSlot();
359 Если (!Slot)
361   Завершает вызов без значения
364 Объявляет — FString ClipboardContent;
365 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
367 Объявляет — UDMMaterialLayerObject* PastedLayer = UDMMaterialLayerObject::DeserializeFromString(Slot, ClipboardContent);
369 Если (!PastedLayer)
371   Завершает вызов без значения
374 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("PasteLayer", "Paste Layer"));
375 Вызывает Slot->Modify()
377 Вызывает Slot->PasteLayer(PastedLayer)
379 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
381   Вызывает EditorWidget->EditSlot(Slot)
383   Если (UDMMaterialStage* Stage = PastedLayer->GetFirstValidStage(EDMMaterialLayerStage::All))
385     Вызывает EditorWidget->EditComponent(Stage)
```

<a id="sym-879386"></a>

## SDMMaterialSlotEditor::CanDuplicateSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 390 · function

```
bool SDMMaterialSlotEditor::CanDuplicateSelectedLayer() const
```

Возвращает результат CanCopySelectedLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–394

```
393 Возвращает CanCopySelectedLayer()
```

<a id="sym-879387"></a>

## SDMMaterialSlotEditor::DuplicateSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 396 · function

```
void SDMMaterialSlotEditor::DuplicateSelectedLayer()
```

AST · строки 396–408

```
398 Объявляет — FString PastedText;
399 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
402 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DuplicateLayer", "Duplicate Layer"));
404 Вызывает CopySelectedLayer()
405 Вызывает PasteLayer()
407 Вызывает FPlatformApplicationMisc::ClipboardCopy(*PastedText)
```

<a id="sym-879388"></a>

## SDMMaterialSlotEditor::CanDeleteSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 410 · function

```
bool SDMMaterialSlotEditor::CanDeleteSelectedLayer() const
```

AST · строки 410–427

```
412 Объявляет — UDMMaterialSlot* Slot = GetSlot();
414 Если (!Slot)
416   Возвращает false
419 Объявляет — UDMMaterialLayerObject* SelectedLayer = LayerViewSlot->GetSelectedLayer();
421 Если (!SelectedLayer)
423   Возвращает false
426 Возвращает Slot->CanRemoveLayer(SelectedLayer)
```

<a id="sym-879389"></a>

## SDMMaterialSlotEditor::DeleteSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 429 · function

```
void SDMMaterialSlotEditor::DeleteSelectedLayer()
```

AST · строки 429–439

```
431 Объявляет — UDMMaterialSlot* Slot = GetSlot();
432 Объявляет — UDMMaterialLayerObject* SelectedLayer = LayerViewSlot->GetSelectedLayer();
434 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DeleteLayer", "Delete Layer"));
435 Вызывает Slot->Modify()
436 Вызывает SelectedLayer->Modify()
438 Вызывает Slot->RemoveLayer(SelectedLayer)
```

<a id="sym-879390"></a>

## SDMMaterialSlotEditor::SelectLayer_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 441 · function

```
bool SDMMaterialSlotEditor::SelectLayer_CanExecute(int32 InIndex) const
```

AST · строки 441–444

```
443 Возвращает LayerViewSlot.HasWidget() && LayerViewSlot->GetItems().IsValidIndex(InIndex)
```

<a id="sym-879391"></a>

## SDMMaterialSlotEditor::SelectLayer_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 446 · function

```
void SDMMaterialSlotEditor::SelectLayer_Execute(int32 InIndex)
```

AST · строки 446–511

```
448 Если (!SelectLayer_CanExecute(InIndex))
450   Завершает вызов без значения
453 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
455 Если (!EditorWidget.IsValid())
457   Завершает вызов без значения
460 Объявляет — UDMMaterialSlot* Slot = GetSlot();
462 Если (!Slot)
464   Завершает вызов без значения
467 Объявляет — TArray<UDMMaterialLayerObject*> Layers = Slot->GetLayers();
470 Объявляет — const int32 LayerIndex = Layers.Num() - 1 - InIndex;
472 Если (!Layers.IsValidIndex(InIndex))
474   Завершает вызов без значения
477 Объявляет — UDMMaterialLayerObject* Layer = Layers[LayerIndex];
480 Если (LayerViewSlot->GetSelectedLayer() == Layer)
482   Если (TSharedPtr<SDMMaterialComponentEditor> ComponentEditorWidget = EditorWidget->GetComponentEditorWidget())
484     Объявляет — UDMMaterialStage* BaseStage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::Base);
485     Объявляет — UDMMaterialStage* MaskStage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::Mask);
487     Если (MaskStage && ComponentEditorWidget->GetObject() == BaseStage)
489       Вызывает EditorWidget->EditComponent(MaskStage)
491     Иначе
491       Если (BaseStage && ComponentEditorWidget->GetObject() == MaskStage)
493         Вызывает EditorWidget->EditComponent(BaseStage)
498 Иначе
500   Вызывает LayerViewSlot->SetSelectedLayer(Layer)
502   Если (UDMMaterialStage* Stage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::All))
504     Вызывает EditorWidget->EditComponent(Stage, /* Force Refersh */ false)
506   Иначе
508     Вызывает EditorWidget->EditComponent(nullptr)
```

<a id="sym-879392"></a>

## SDMMaterialSlotEditor::SetOpacity_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 513 · function

```
bool SDMMaterialSlotEditor::SetOpacity_CanExecute()
```

Возвращает результат LayerOpacityValueWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает LayerOpacityValueWeak.IsValid()
```

<a id="sym-879393"></a>

## SDMMaterialSlotEditor::SetOpacity_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 518 · function

```
void SDMMaterialSlotEditor::SetOpacity_Execute(float InOpacity)
```

AST · строки 518–524

```
520 Если (UDMMaterialValueFloat1* OpacityValue = LayerOpacityValueWeak.Get())
522   Вызывает OpacityValue->SetValue(InOpacity)
```

<a id="sym-879394"></a>

## SDMMaterialSlotEditor::GetLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 526 · function

```
TSharedRef<SDMMaterialSlotLayerView> SDMMaterialSlotEditor::GetLayerView() const
```

AST · строки 526–529

```
528 Возвращает *LayerViewSlot
```

<a id="sym-879395"></a>

## SDMMaterialSlotEditor::InvalidateSlotSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 531 · function

```
void SDMMaterialSlotEditor::InvalidateSlotSettings()
```

Передаёт управление SlotSettingsSlot.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает SlotSettingsSlot.Invalidate()
```

<a id="sym-879396"></a>

## SDMMaterialSlotEditor::InvalidateLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 536 · function

```
void SDMMaterialSlotEditor::InvalidateLayerView()
```

Передаёт управление LayerViewSlot.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает LayerViewSlot.Invalidate()
```

<a id="sym-879397"></a>

## SDMMaterialSlotEditor::InvalidateLayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 541 · function

```
void SDMMaterialSlotEditor::InvalidateLayerSettings()
```

Передаёт управление LayerSettingsSlot.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает LayerSettingsSlot.Invalidate()
```

<a id="sym-879398"></a>

## SDMMaterialSlotEditor::SetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 546 · function

```
void SDMMaterialSlotEditor::SetSelectedLayer(UDMMaterialLayerObject * InLayer)
```

AST · строки 546–552

```
548 Если (LayerViewSlot.HasWidget())
550   Вызывает LayerViewSlot->SetSelectedLayer(InLayer)
```

<a id="sym-879399"></a>

## SDMMaterialSlotEditor::TriggerLayerSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 554 · function

```
void SDMMaterialSlotEditor::TriggerLayerSelectionChange(const TSharedRef<SDMMaterialSlotLayerView> & InLayerView,const TSharedPtr<FDMMaterialLayerReference> & InLayerReference)
```

AST · строки 554–560

```
557 Вызывает SlotSettingsSlot.Invalidate()
559 Вызывает OnLayerSelectionChanged.Broadcast(InLayerView, InLayerReference)
```

<a id="sym-879400"></a>

## SDMMaterialSlotEditor::TriggerStageSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 562 · function

```
void SDMMaterialSlotEditor::TriggerStageSelectionChange(const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem,UDMMaterialStage * InStage)
```

AST · строки 562–570

```
564 Если (UDMMaterialLayerObject* Layer = InStage->GetLayer())
566   Вызывает SetSelectedLayer(Layer)
569 Вызывает OnStageSelectionChanged.Broadcast(InLayerItem, InStage)
```

<a id="sym-879401"></a>

## SDMMaterialSlotEditor::TriggerEffectSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 572 · function

```
void SDMMaterialSlotEditor::TriggerEffectSelectionChange(const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InEffect)
```

Передаёт управление OnEffectSelectionChanged.Broadcast с аргументами InEffectView, InEffect. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает OnEffectSelectionChanged.Broadcast(InEffectView, InEffect)
```

<a id="sym-879402"></a>

## SDMMaterialSlotEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 577 · function

```
void SDMMaterialSlotEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 577–583

```
579 Если (UDMMaterialValue* OpacityValue = LayerOpacityValueWeak.Get())
581   Вызывает OpacityValue->NotifyPreChange(PropertyAboutToChange)
```

<a id="sym-879403"></a>

## SDMMaterialSlotEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 585 · function

```
void SDMMaterialSlotEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 585–591

```
587 Если (UDMMaterialValue* OpacityValue = LayerOpacityValueWeak.Get())
589   Вызывает OpacityValue->NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
```

<a id="sym-879404"></a>

## SDMMaterialSlotEditor::CreateSlot_Container

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 593 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_Container()
```

AST · строки 593–740

```
595 Объявляет — SVerticalBox::FSlot* SettingsSlotPtr = nullptr;
596 Объявляет — SScrollBox::FSlot* LayerViewSlotPtr = nullptr;
597 Объявляет — SVerticalBox::FSlot* LayerSettingsSlotPtr = nullptr;
599 Объявляет — TSharedPtr<SAssetDropTarget> DropTarget;
601 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Vertical) .HideWhenNotInUse(true) .Style(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar"));
606 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Horizontal) .HideWhenNotInUse(true) .Style(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar"));
611 Объявляет — TSharedRef<SVerticalBox> NewContainer = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(32.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(SettingsSlotPtr) .AutoHeight() [ SNullWidget::NullWidget ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("LayerView.Background")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(DropTarget, SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMMaterialSlotEditor::OnAreAssetsAcceptableForDrop) .OnAssetsDropped(this, &SDMMaterialSlotEditor::OnAssetsDropped) .bSupportsMultiDrop(true) //.bPlaceDropTargetOnTop(false) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) + SScrollBox::Slot() .FillSize(1.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) .ExternalScrollbar(VerticalScrollBar) + SScrollBox::Slot() .Expose(LayerViewSlotPtr) .VAlign(EVerticalAlignment::VAlign_Fill) .Padding(0.f, 0.f, 0.f, 20.f) [ SNullWidget::NullWidget ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ HorizontalScrollBar ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(12.f) .HeightOverride(12.f) ] ] ] ] ] ] + SVerticalBox::Slot() .Expose(LayerSettingsSlotPtr) .AutoHeight() [ SNullWidget::NullWidget ];
707 Записывает в SlotSettingsSlot значение TDMWidgetSlot<SWidget>(SettingsSlotPtr, CreateSlot_SlotSettings())
708 Записывает в LayerViewSlot значение TDMWidgetSlot<SDMMaterialSlotLayerView>(LayerViewSlotPtr, CreateSlot_LayerView())
709 Записывает в LayerSettingsSlot значение TDMWidgetSlot<SWidget>(LayerSettingsSlotPtr, CreateSlot_LayerSettings())
711 Если (UDMMaterialSlot* Slot = GetSlot())
713   Объявляет — const TArray<UDMMaterialLayerObject*> Layers = Slot->GetLayers();
715   Если (!Layers.IsEmpty())
717     Вызывает LayerViewSlot->SetSelectedLayer(Layers[0])
722 Объявляет — TSharedRef<SWidget> DropTargetFirstChild = DropTarget->GetChildren()->GetChildAt(0);
723 Вызывает check(DropTargetFirstChild->GetWidgetClass().GetWidgetType() == SOverlay::StaticWidgetClass().GetWidgetType())
725 Объявляет — FChildren* DropTargetOverlayChildren = DropTargetFirstChild->GetChildren();
727 Объявляет — TSharedRef<SWidget> FirstChild = DropTargetOverlayChildren->GetSlotAt(0).GetWidget();
728 Объявляет — TSharedRef<SWidget> SecondChild = DropTargetOverlayChildren->GetSlotAt(1).GetWidget();
730 Вызывает const_cast<FSlotBase&>(DropTargetOverlayChildren->GetSlotAt(0)).DetachWidget()
731 Вызывает const_cast<FSlotBase&>(DropTargetOverlayChildren->GetSlotAt(1)).DetachWidget()
733 Вызывает const_cast<FSlotBase&>(DropTargetOverlayChildren->GetSlotAt(0)).AttachWidget(SecondChild)
734 Вызывает const_cast<FSlotBase&>(DropTargetOverlayChildren->GetSlotAt(1)).AttachWidget(FirstChild)
736 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
737 Вызывает DropTarget::SetInvalidColor(DropTarget.Get(), FStyleColors::Transparent)
739 Возвращает NewContainer
```

<a id="sym-879405"></a>

## SDMMaterialSlotEditor::CreateSlot_SlotSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 742 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_SlotSettings()
```

AST · строки 742–747

```
744 Вызывает FDMWidgetLibrary::Get().ClearPropertyHandles(this)
746 Возвращает CreateSlot_LayerOpacity()
```

<a id="sym-879406"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerOpacity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 749 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_LayerOpacity()
```

AST · строки 749–797

```
751 Вызывает LayerOpacityValueWeak.Reset()
752 Записывает в LayerOpacityItem значение nullptr
754 Если (TSharedPtr<SDMMaterialEditor> MaterialEditor = EditorWidgetWeak.Pin())
756   Если (LayerViewSlot.IsValid())
758     Если (const UDMMaterialLayerObject* SelectedLayer = LayerViewSlot->GetSelectedLayer())
760       Если (UDMMaterialStage* ValidStage = SelectedLayer->GetFirstValidStage(EDMMaterialLayerStage::All))
762         Если (UDMMaterialStageInputValue* SelectedOpacityStageInputValue = UDMMaterialStageFunctionLibrary::FindDefaultStageOpacityInputValue(ValidStage))
764           Если (UDMMaterialValueFloat1* OpacityValue = Cast<UDMMaterialValueFloat1>(SelectedOpacityStageInputValue->GetValue()))
766             Объявляет — using namespace UE::DynamicMaterialEditor::Private;
768             Записывает в LayerOpacityValueWeak значение OpacityValue
769             Записывает в LayerOpacityItem значение SNew(SDMLayerOpacityEditor, MaterialEditor.ToSharedRef(), OpacityValue)
777 Если (!LayerOpacityItem.IsValid())
779   Возвращает SNullWidget::NullWidget
783 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .ToolTipText(LOCTEXT("MaterialDesignerInstanceLayerOpacityTooltip", "Change the Opacity of the selected Material Layer.")) [ SNew(SBox) .HeightOverride(32.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.f, 3.f, 0.f, 3.f) [ LayerOpacityItem.ToSharedRef() ] ]
```

<a id="sym-879407"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 799 · function

```
TSharedRef<SDMMaterialSlotLayerView> SDMMaterialSlotEditor::CreateSlot_LayerView()
```

AST · строки 799–805

```
801 Объявляет — TSharedRef<SDMMaterialSlotLayerView> NewLayerView = SNew(SDMMaterialSlotLayerView, SharedThis(this));
802 Вызывает NewLayerView->EnsureSelectedStage()
804 Возвращает NewLayerView
```

<a id="sym-879408"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 807 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_LayerSettings()
```

AST · строки 807–896

```
809 Объявляет — TSharedPtr<SDropTarget> DropTarget;
811 Объявляет — TSharedRef<SHorizontalBox> NewLayerSettings = SNew(SHorizontalBox) .IsEnabled(!bIsDynamic) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "SlotLayerInfo") .ColorAndOpacity(FSlateColor::UseForeground()) .Text(GetLayerButtonsDescription()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SComboButton) .HasDownArrow(false) .IsFocusable(true) .ContentPadding(4.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly.Bordered.Dark") .ToolTipText(LOCTEXT("AddLayerEffecTooltip", "Add Layer Effect")) .IsEnabled(this, &SDMMaterialSlotEditor::GetLayerCanAddEffect) .OnGetMenuContent(this, &SDMMaterialSlotEditor::GetLayerEffectsMenuContent) .ButtonContent() [ SNew(SImage) .Image(FDynamicMaterialEditorStyle::Get().GetBrush("EffectsView.Row.Fx")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16.0f)) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SComboButton) .HasDownArrow(false) .IsFocusable(true) .ContentPadding(4.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly.Bordered.Dark") .ToolTipText(LOCTEXT("AddLayerTooltip", "Add New Layer")) .OnGetMenuContent(this, &SDMMaterialSlotEditor::GetLayerButtonsMenuContent) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16.0f)) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(5.0f, 2.0f, 0.0f, 2.0f) [ SAssignNew(DropTarget, SDropTarget) .OnIsRecognized(this, &SDMMaterialSlotEditor::IsValidLayerDropForDelete) .OnAllowDrop(this, &SDMMaterialSlotEditor::CanDropLayerForDelete) .OnDropped(this, &SDMMaterialSlotEditor::OnLayerDroppedForDelete) [ SNew(SButton) .ContentPadding(4.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly.Bordered.Dark") .ToolTipText(LOCTEXT("RemoveLayerTooltip", "Remove Selected Layer\n\nThe last layer cannot be removed.")) .IsEnabled(this, &SDMMaterialSlotEditor::GetLayerRowsButtonsCanRemove) .OnClicked(this, &SDMMaterialSlotEditor::OnLayerRowButtonsRemoveClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16.0f)) ] ] ];
895 Возвращает NewLayerSettings
```

<a id="sym-879409"></a>

## SDMMaterialSlotEditor::OnSlotLayersUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 898 · function

```
void SDMMaterialSlotEditor::OnSlotLayersUpdated(UDMMaterialSlot * InSlot)
```

AST · строки 898–904

```
900 Если (InSlot != GetSlot())
902   Завершает вызов без значения
```

<a id="sym-879410"></a>

## SDMMaterialSlotEditor::OnSlotPropertiesUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 906 · function

```
void SDMMaterialSlotEditor::OnSlotPropertiesUpdated(UDMMaterialSlot * InSlot)
```

AST · строки 906–912

```
908 Если (InSlot != GetSlot())
910   Завершает вызов без значения
```

<a id="sym-879411"></a>

## SDMMaterialSlotEditor::GetLayerButtonsDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 914 · function

```
FText SDMMaterialSlotEditor::GetLayerButtonsDescription() const
```

AST · строки 914–928

```
916 Объявляет — UDMMaterialSlot* Slot = GetSlot();
918 Если (!Slot)
920   Возвращает FText::GetEmpty()
923 Объявляет — const int32 SlotLayerCount = Slot->GetLayers().Num();
925 Возвращает SlotLayerCount == 1 ? LOCTEXT("SlotLayerInfo_OneLayer", "1 Layer") : FText::Format(LOCTEXT("SlotLayerInfo", "{0}|plural(one=Layer, other=Layers)"), SlotLayerCount)
```

<a id="sym-879412"></a>

## SDMMaterialSlotEditor::GetLayerButtonsMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 930 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::GetLayerButtonsMenuContent()
```

AST · строки 930–933

```
932 Возвращает FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu(SharedThis(this), nullptr)
```

<a id="sym-879413"></a>

## SDMMaterialSlotEditor::GetLayerCanAddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 935 · function

```
bool SDMMaterialSlotEditor::GetLayerCanAddEffect() const
```

AST · строки 935–938

```
937 Возвращает !!LayerViewSlot->GetSelectedLayer()
```

<a id="sym-879414"></a>

## SDMMaterialSlotEditor::GetLayerEffectsMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 940 · function

```
TSharedRef<SWidget> SDMMaterialSlotEditor::GetLayerEffectsMenuContent()
```

AST · строки 940–948

```
942 Если (UDMMaterialLayerObject* LayerObject = LayerViewSlot->GetSelectedLayer())
944   Возвращает FDMMaterialSlotLayerAddEffectMenus::OpenAddEffectMenu(EditorWidgetWeak.Pin(), LayerObject)
947 Возвращает SNullWidget::NullWidget
```

<a id="sym-879415"></a>

## SDMMaterialSlotEditor::GetLayerRowsButtonsCanDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 950 · function

```
bool SDMMaterialSlotEditor::GetLayerRowsButtonsCanDuplicate() const
```

Возвращает результат CanDuplicateSelectedLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает CanDuplicateSelectedLayer()
```

<a id="sym-879416"></a>

## SDMMaterialSlotEditor::OnLayerRowButtonsDuplicateClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 955 · function

```
FReply SDMMaterialSlotEditor::OnLayerRowButtonsDuplicateClicked()
```

AST · строки 955–960

```
957 Вызывает DuplicateSelectedLayer()
959 Возвращает FReply::Handled()
```

<a id="sym-879417"></a>

## SDMMaterialSlotEditor::GetLayerRowsButtonsCanRemove

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 962 · function

```
bool SDMMaterialSlotEditor::GetLayerRowsButtonsCanRemove() const
```

Возвращает результат CanDeleteSelectedLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает CanDeleteSelectedLayer()
```

<a id="sym-879418"></a>

## SDMMaterialSlotEditor::OnLayerRowButtonsRemoveClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 967 · function

```
FReply SDMMaterialSlotEditor::OnLayerRowButtonsRemoveClicked()
```

AST · строки 967–972

```
969 Вызывает DeleteSelectedLayer()
971 Возвращает FReply::Handled()
```

<a id="sym-879419"></a>

## SDMMaterialSlotEditor::OnOpacityUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 974 · function

```
void SDMMaterialSlotEditor::OnOpacityUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 974–992

```
976 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
978   Если (Settings->ShouldAutomaticallyCopyParametersToSourceMaterial())
980     Если (InComponent)
982       Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
984         Если (UDMMaterialComponent* OriginalComponent = EditorWidget->GetOriginalComponent(InComponent))
986           Вызывает IDMParameterContainer::CopyParametersBetween(InComponent, OriginalComponent)
```

<a id="sym-879420"></a>

## SDMMaterialSlotEditor::OnAreAssetsAcceptableForDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 994 · function

```
bool SDMMaterialSlotEditor::OnAreAssetsAcceptableForDrop(TArrayView<FAssetData> InAssets)
```

AST · строки 994–1052

```
996 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
998 Если (!EditorWidget.IsValid())
1000   Возвращает false
1003 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
1005 Если (PreviewMaterialModelBase->IsA<UDynamicMaterialModelDynamic>())
1007   Возвращает false
1010 Объявляет — UDMMaterialSlot* Slot = GetSlot();
1012 Если (!Slot)
1014   Возвращает false
1017 Объявляет — const TArray<UClass*> AllowedClasses = { UMaterialFunctionInterface::StaticClass() };
1021 Объявляет — TArray<FAssetData> DroppedTextures;
1023 Перебор — for (const FAssetData& Asset : InAssets)
1025   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
1027   Если (!AssetClass)
1029     Переходит к следующей итерации — continue;
1032   Перебор — for (UClass* AllowedClass : AllowedClasses)
1034     Если (AssetClass->IsChildOf(AllowedClass))
1036       Возвращает true
1040   Если (AssetClass->IsChildOf(UTexture::StaticClass()))
1042     Вызывает DroppedTextures.Add(Asset)
1046 Если (DroppedTextures.Num() == 1)
1048   Возвращает true
1051 Возвращает false
```

<a id="sym-879421"></a>

## SDMMaterialSlotEditor::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1054 · function

```
void SDMMaterialSlotEditor::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

AST · строки 1054–1115

```
1056 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
1058 Если (!EditorWidget.IsValid())
1060   Завершает вызов без значения
1063 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
1065 Если (PreviewMaterialModelBase->IsA<UDynamicMaterialModelDynamic>())
1067   Завершает вызов без значения
1070 Объявляет — UDMMaterialSlot* Slot = GetSlot();
1072 Если (!Slot)
1074   Завершает вызов без значения
1077 Объявляет — TArray<FAssetData> DroppedTextures;
1079 Перебор — for (const FAssetData& Asset : InAssets)
1081   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
1083   Если (!AssetClass)
1085     Переходит к следующей итерации — continue;
1088   Если (AssetClass->IsChildOf(UTexture::StaticClass()))
1090     Вызывает DroppedTextures.Add(Asset)
1091     Переходит к следующей итерации — continue;
1094   Если (AssetClass->IsChildOf(UDMTextureSet::StaticClass()))
1096     Вызывает HandleDrop_TextureSet(Cast<UDMTextureSet>(Asset.GetAsset()))
1097     Завершает вызов без значения
1100   Если (AssetClass->IsChildOf(UMaterialFunctionInterface::StaticClass()))
1102     Вызывает HandleDrop_MaterialFunction(Cast<UMaterialFunctionInterface>(Asset.GetAsset()))
1103     Завершает вызов без значения
1107 Если (DroppedTextures.Num() == 1)
1109   Вызывает HandleDrop_Texture(Cast<UTexture>(DroppedTextures[0].GetAsset()))
1111 Иначе
1111   Если (DroppedTextures.Num() > 1)
1113     Вызывает HandleDrop_CreateTextureSet(DroppedTextures)
```

<a id="sym-879422"></a>

## SDMMaterialSlotEditor::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1117 · function

```
void SDMMaterialSlotEditor::HandleDrop_Texture(UTexture * InTexture)
```

AST · строки 1117–1163

```
1119 Объявляет — UDMMaterialSlot* Slot = GetSlot();
1121 Если (!Slot)
1123   Завершает вызов без значения
1126 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DropTexture", "Drop Texture"));
1127 Вызывает Slot->Modify()
1129 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
1130 Вызывает UDMMaterialSlotFunctionLibrary::AddNewLayer(Slot, NewStage)
1132 Объявляет — UDMMaterialStageInputExpression* InputExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( NewStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
1141 Объявляет — UDMMaterialSubStage* SubStage = InputExpression->GetSubStage();
1143 Если (ensure(SubStage))
1145   Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
1153   Если (ensure(InputValue))
1155     Объявляет — UDMMaterialValueTexture* InputTexture = Cast<UDMMaterialValueTexture>(InputValue->GetValue());
1157     Если (ensure(InputTexture))
1159       Вызывает InputTexture->SetValue(InTexture)
```

<a id="sym-879423"></a>

## SDMMaterialSlotEditor::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1165 · function

```
void SDMMaterialSlotEditor::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

AST · строки 1165–1175

```
1167 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
1169 Если (!EditorWidget.IsValid())
1171   Завершает вызов без значения
1174 Вызывает EditorWidget->HandleDrop_CreateTextureSet(InTextureAssets)
```

<a id="sym-879424"></a>

## SDMMaterialSlotEditor::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1177 · function

```
void SDMMaterialSlotEditor::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

AST · строки 1177–1187

```
1179 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
1181 Если (!EditorWidget.IsValid())
1183   Завершает вызов без значения
1186 Вызывает EditorWidget->HandleDrop_TextureSet(InTextureSet)
```

<a id="sym-879425"></a>

## SDMMaterialSlotEditor::HandleDrop_MaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1189 · function

```
void SDMMaterialSlotEditor::HandleDrop_MaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 1189–1221

```
1191 Объявляет — UDMMaterialSlot* Slot = GetSlot();
1193 Если (!Slot)
1195   Завершает вызов без значения
1198 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DropFunction", "Drop Material Function"));
1199 Вызывает Slot->Modify()
1201 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
1202 Объявляет — UDMMaterialLayerObject* Layer = UDMMaterialSlotFunctionLibrary::AddNewLayer(Slot, NewStage);
1204 Если (ensure(Layer))
1206   Объявляет — UDMMaterialStageInputFunction* NewFunction = UDMMaterialStageInputFunction::ChangeStageInput_Function( NewStage, InMaterialFunction, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
1216   Если (!NewFunction->GetMaterialFunction())
1218     Вызывает Slot->RemoveLayer(Layer)
```

<a id="sym-879426"></a>

## SDMMaterialSlotEditor::IsValidLayerDropForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1223 · function

```
bool SDMMaterialSlotEditor::IsValidLayerDropForDelete(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

AST · строки 1223–1228

```
1225 Возвращает InDragDropOperation.IsValid() && (InDragDropOperation->IsOfType<FDMSlotLayerDragDropOperation>() || InDragDropOperation->IsOfType<FDMLayerEffectsDragDropOperation>())
```

<a id="sym-879427"></a>

## SDMMaterialSlotEditor::CanDropLayerForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1230 · function

```
bool SDMMaterialSlotEditor::CanDropLayerForDelete(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

AST · строки 1230–1248

```
1232 Если (InDragDropOperation->IsOfType<FDMSlotLayerDragDropOperation>())
1234   Если (UDMMaterialLayerObject* Layer = StaticCastSharedPtr<FDMSlotLayerDragDropOperation>(InDragDropOperation)->GetLayer())
1236     Если (UDMMaterialSlot* Slot = Layer->GetSlot())
1238       Возвращает Slot->CanRemoveLayer(Layer)
1242 Иначе
1242   Если (InDragDropOperation->IsOfType<FDMLayerEffectsDragDropOperation>())
1244     Возвращает IsValid(StaticCastSharedPtr<FDMLayerEffectsDragDropOperation>(InDragDropOperation)->GetMaterialEffect())
1247 Возвращает false
```

<a id="sym-879428"></a>

## SDMMaterialSlotEditor::OnLayerDroppedForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.cpp, строка 1250 · function

```
FReply SDMMaterialSlotEditor::OnLayerDroppedForDelete(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1250–1274

```
1252 Если (TSharedPtr<FDMSlotLayerDragDropOperation> LayerDragDropOperation = InDragDropEvent.GetOperationAs<FDMSlotLayerDragDropOperation>())
1254   Если (UDMMaterialLayerObject* Layer = LayerDragDropOperation->GetLayer())
1256     Если (UDMMaterialSlot* Slot = Layer->GetSlot())
1258       Вызывает Slot->RemoveLayer(Layer)
1262 Иначе
1262   Если (TSharedPtr<FDMLayerEffectsDragDropOperation> EffectDragDropOperation = InDragDropEvent.GetOperationAs<FDMLayerEffectsDragDropOperation>())
1264     Если (UDMMaterialEffect* Effect = EffectDragDropOperation->GetMaterialEffect())
1266       Если (UDMMaterialEffectStack* EffectStack = Effect->GetEffectStack())
1268         Вызывает EffectStack->RemoveEffect(Effect)
1273 Возвращает FReply::Handled()
```

<a id="sym-879429"></a>

## SDMMaterialSlotEditor::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 32 · function

```
SDMMaterialSlotEditor::SLATE_DECLARE_WIDGET(SDMMaterialSlotEditor,SCompoundWidget)
```

Границы Ctags · строки 32–34

```
34 Пустое тело функции.
```

<a id="sym-879430"></a>

## SDMMaterialSlotEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 38 · prototype

```
SDMMaterialSlotEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLayerSelectionChanged,const TSharedRef<SDMMaterialSlotLayerView> &,const TSharedPtr<FDMMaterialLayerReference> &)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLayerSelectionChanged,const TSharedRef<SDMMaterialSlotLayerView> &,const TSharedPtr<FDMMaterialLayerReference> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-879431"></a>

## SDMMaterialSlotEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 49 · prototype

```
void SDMMaterialSlotEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879371)

<a id="sym-879432"></a>

## SDMMaterialSlotEditor::ValidateSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 51 · prototype

```
void SDMMaterialSlotEditor::ValidateSlots()
```

[Разбор связанной реализации](symbols-0880.md#sym-879372)

<a id="sym-879433"></a>

## SDMMaterialSlotEditor::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 53 · prototype

```
TSharedPtr<SDMMaterialEditor> SDMMaterialSlotEditor::GetEditorWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879373)

<a id="sym-879434"></a>

## SDMMaterialSlotEditor::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 55 · prototype

```
DLLEXPORT UDMMaterialSlot * SDMMaterialSlotEditor::GetSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-879435"></a>

## SDMMaterialSlotEditor::ClearSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 58 · prototype

```
void SDMMaterialSlotEditor::ClearSelection()
```

[Разбор связанной реализации](symbols-0880.md#sym-879375)

Комментарий исходника

```
Actions
```

<a id="sym-879436"></a>

## SDMMaterialSlotEditor::CanAddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 60 · prototype

```
bool SDMMaterialSlotEditor::CanAddNewLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879376)

<a id="sym-879437"></a>

## SDMMaterialSlotEditor::AddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 61 · prototype

```
void SDMMaterialSlotEditor::AddNewLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879377)

<a id="sym-879438"></a>

## SDMMaterialSlotEditor::CanInsertNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 63 · prototype

```
bool SDMMaterialSlotEditor::CanInsertNewLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879378)

<a id="sym-879439"></a>

## SDMMaterialSlotEditor::InsertNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 64 · prototype

```
void SDMMaterialSlotEditor::InsertNewLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879379)

<a id="sym-879440"></a>

## SDMMaterialSlotEditor::CanCopySelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 66 · prototype

```
bool SDMMaterialSlotEditor::CanCopySelectedLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879380)

<a id="sym-879441"></a>

## SDMMaterialSlotEditor::CopySelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 67 · prototype

```
void SDMMaterialSlotEditor::CopySelectedLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879381)

<a id="sym-879442"></a>

## SDMMaterialSlotEditor::CanCutSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 69 · prototype

```
bool SDMMaterialSlotEditor::CanCutSelectedLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879382)

<a id="sym-879443"></a>

## SDMMaterialSlotEditor::CutSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 70 · prototype

```
void SDMMaterialSlotEditor::CutSelectedLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879383)

<a id="sym-879444"></a>

## SDMMaterialSlotEditor::CanPasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 72 · prototype

```
bool SDMMaterialSlotEditor::CanPasteLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879384)

<a id="sym-879445"></a>

## SDMMaterialSlotEditor::PasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 73 · prototype

```
void SDMMaterialSlotEditor::PasteLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879385)

<a id="sym-879446"></a>

## SDMMaterialSlotEditor::CanDuplicateSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 75 · prototype

```
bool SDMMaterialSlotEditor::CanDuplicateSelectedLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879386)

<a id="sym-879447"></a>

## SDMMaterialSlotEditor::DuplicateSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 76 · prototype

```
void SDMMaterialSlotEditor::DuplicateSelectedLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879387)

<a id="sym-879448"></a>

## SDMMaterialSlotEditor::CanDeleteSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 78 · prototype

```
bool SDMMaterialSlotEditor::CanDeleteSelectedLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879388)

<a id="sym-879449"></a>

## SDMMaterialSlotEditor::DeleteSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 79 · prototype

```
void SDMMaterialSlotEditor::DeleteSelectedLayer()
```

[Разбор связанной реализации](symbols-0880.md#sym-879389)

<a id="sym-879450"></a>

## SDMMaterialSlotEditor::SelectLayer_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 81 · prototype

```
bool SDMMaterialSlotEditor::SelectLayer_CanExecute(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879390)

<a id="sym-879451"></a>

## SDMMaterialSlotEditor::SelectLayer_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 82 · prototype

```
void SDMMaterialSlotEditor::SelectLayer_Execute(int32 InIndex)
```

[Разбор связанной реализации](symbols-0880.md#sym-879391)

<a id="sym-879452"></a>

## SDMMaterialSlotEditor::SetOpacity_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 84 · prototype

```
bool SDMMaterialSlotEditor::SetOpacity_CanExecute()
```

[Разбор связанной реализации](symbols-0880.md#sym-879392)

<a id="sym-879453"></a>

## SDMMaterialSlotEditor::SetOpacity_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 85 · prototype

```
void SDMMaterialSlotEditor::SetOpacity_Execute(float InOpacity)
```

[Разбор связанной реализации](symbols-0880.md#sym-879393)

<a id="sym-879454"></a>

## SDMMaterialSlotEditor::GetLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 88 · prototype

```
TSharedRef<SDMMaterialSlotLayerView> SDMMaterialSlotEditor::GetLayerView() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879394)

Комментарий исходника

```
Slots
```

<a id="sym-879455"></a>

## SDMMaterialSlotEditor::InvalidateSlotSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 90 · prototype

```
void SDMMaterialSlotEditor::InvalidateSlotSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879395)

<a id="sym-879456"></a>

## SDMMaterialSlotEditor::InvalidateLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 92 · prototype

```
void SDMMaterialSlotEditor::InvalidateLayerView()
```

[Разбор связанной реализации](symbols-0880.md#sym-879396)

<a id="sym-879457"></a>

## SDMMaterialSlotEditor::InvalidateLayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 94 · prototype

```
void SDMMaterialSlotEditor::InvalidateLayerSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879397)

<a id="sym-879458"></a>

## SDMMaterialSlotEditor::SetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 97 · prototype

```
void SDMMaterialSlotEditor::SetSelectedLayer(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0880.md#sym-879398)

Комментарий исходника

```
Actions
```

<a id="sym-879459"></a>

## SDMMaterialSlotEditor::GetOnLayerSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 100 · function

```
FOnLayerSelectionChanged::RegistrationType & SDMMaterialSlotEditor::GetOnLayerSelectionChanged()
```

Границы Ctags · строки 100–100

```
100 Возвращает OnLayerSelectionChanged
```

<a id="sym-879460"></a>

## SDMMaterialSlotEditor::TriggerLayerSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 101 · prototype

```
void SDMMaterialSlotEditor::TriggerLayerSelectionChange(const TSharedRef<SDMMaterialSlotLayerView> & InLayerView,const TSharedPtr<FDMMaterialLayerReference> & InLayerReference)
```

[Разбор связанной реализации](symbols-0880.md#sym-879399)

<a id="sym-879461"></a>

## SDMMaterialSlotEditor::GetOnStageSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 103 · function

```
FOnStageSelectionChanged::RegistrationType & SDMMaterialSlotEditor::GetOnStageSelectionChanged()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnStageSelectionChanged
```

<a id="sym-879462"></a>

## SDMMaterialSlotEditor::TriggerStageSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 104 · prototype

```
void SDMMaterialSlotEditor::TriggerStageSelectionChange(const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem,UDMMaterialStage * InStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879400)

<a id="sym-879463"></a>

## SDMMaterialSlotEditor::GetOnEffectSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 106 · function

```
FOnEffectSelectionChanged::RegistrationType & SDMMaterialSlotEditor::GetOnEffectSelectionChanged()
```

Границы Ctags · строки 106–106

```
106 Возвращает OnEffectSelectionChanged
```

<a id="sym-879464"></a>

## SDMMaterialSlotEditor::TriggerEffectSelectionChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 107 · prototype

```
void SDMMaterialSlotEditor::TriggerEffectSelectionChange(const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0880.md#sym-879401)

<a id="sym-879465"></a>

## SDMMaterialSlotEditor::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 110 · prototype

```
void SDMMaterialSlotEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0880.md#sym-879402)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-879466"></a>

## SDMMaterialSlotEditor::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 111 · prototype

```
void SDMMaterialSlotEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0880.md#sym-879403)

<a id="sym-879467"></a>

## SDMMaterialSlotEditor::CreateSlot_Container

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 131 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_Container()
```

[Разбор связанной реализации](symbols-0880.md#sym-879404)

<a id="sym-879468"></a>

## SDMMaterialSlotEditor::CreateSlot_SlotSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 133 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_SlotSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879405)

<a id="sym-879469"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerOpacity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 135 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_LayerOpacity()
```

[Разбор связанной реализации](symbols-0880.md#sym-879406)

<a id="sym-879470"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 137 · prototype

```
TSharedRef<SDMMaterialSlotLayerView> SDMMaterialSlotEditor::CreateSlot_LayerView()
```

[Разбор связанной реализации](symbols-0880.md#sym-879407)

<a id="sym-879471"></a>

## SDMMaterialSlotEditor::CreateSlot_LayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 139 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::CreateSlot_LayerSettings()
```

[Разбор связанной реализации](symbols-0880.md#sym-879408)

<a id="sym-879472"></a>

## SDMMaterialSlotEditor::OnSlotLayersUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 141 · prototype

```
void SDMMaterialSlotEditor::OnSlotLayersUpdated(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879409)

<a id="sym-879473"></a>

## SDMMaterialSlotEditor::OnSlotPropertiesUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 143 · prototype

```
void SDMMaterialSlotEditor::OnSlotPropertiesUpdated(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879410)

<a id="sym-879474"></a>

## SDMMaterialSlotEditor::GetLayerButtonsDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 145 · prototype

```
FText SDMMaterialSlotEditor::GetLayerButtonsDescription() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879411)

<a id="sym-879475"></a>

## SDMMaterialSlotEditor::GetLayerButtonsMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 146 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::GetLayerButtonsMenuContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879412)

<a id="sym-879476"></a>

## SDMMaterialSlotEditor::GetLayerCanAddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 148 · prototype

```
bool SDMMaterialSlotEditor::GetLayerCanAddEffect() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879413)

<a id="sym-879477"></a>

## SDMMaterialSlotEditor::GetLayerEffectsMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 149 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotEditor::GetLayerEffectsMenuContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879414)

<a id="sym-879478"></a>

## SDMMaterialSlotEditor::GetLayerRowsButtonsCanDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 151 · prototype

```
bool SDMMaterialSlotEditor::GetLayerRowsButtonsCanDuplicate() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879415)

<a id="sym-879479"></a>

## SDMMaterialSlotEditor::OnLayerRowButtonsDuplicateClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 152 · prototype

```
FReply SDMMaterialSlotEditor::OnLayerRowButtonsDuplicateClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879416)

<a id="sym-879480"></a>

## SDMMaterialSlotEditor::GetLayerRowsButtonsCanRemove

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 154 · prototype

```
bool SDMMaterialSlotEditor::GetLayerRowsButtonsCanRemove() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879417)

<a id="sym-879481"></a>

## SDMMaterialSlotEditor::OnLayerRowButtonsRemoveClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 155 · prototype

```
FReply SDMMaterialSlotEditor::OnLayerRowButtonsRemoveClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879418)

<a id="sym-879482"></a>

## SDMMaterialSlotEditor::OnOpacityUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 157 · prototype

```
void SDMMaterialSlotEditor::OnOpacityUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879419)

<a id="sym-879483"></a>

## SDMMaterialSlotEditor::OnAreAssetsAcceptableForDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 160 · prototype

```
bool SDMMaterialSlotEditor::OnAreAssetsAcceptableForDrop(TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879420)

Комментарий исходника

```
Drag and drop.
```

<a id="sym-879484"></a>

## SDMMaterialSlotEditor::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 162 · prototype

```
void SDMMaterialSlotEditor::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879421)

<a id="sym-879485"></a>

## SDMMaterialSlotEditor::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 164 · prototype

```
void SDMMaterialSlotEditor::HandleDrop_Texture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0880.md#sym-879422)

<a id="sym-879486"></a>

## SDMMaterialSlotEditor::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 166 · prototype

```
void SDMMaterialSlotEditor::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879423)

<a id="sym-879487"></a>

## SDMMaterialSlotEditor::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 168 · prototype

```
void SDMMaterialSlotEditor::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

[Разбор связанной реализации](symbols-0880.md#sym-879424)

<a id="sym-879488"></a>

## SDMMaterialSlotEditor::HandleDrop_MaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 170 · prototype

```
void SDMMaterialSlotEditor::HandleDrop_MaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0880.md#sym-879425)

<a id="sym-879489"></a>

## SDMMaterialSlotEditor::IsValidLayerDropForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 172 · prototype

```
bool SDMMaterialSlotEditor::IsValidLayerDropForDelete(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

[Разбор связанной реализации](symbols-0880.md#sym-879426)

<a id="sym-879490"></a>

## SDMMaterialSlotEditor::CanDropLayerForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 174 · prototype

```
bool SDMMaterialSlotEditor::CanDropLayerForDelete(TSharedPtr<FDragDropOperation> InDragDropOperation)
```

[Разбор связанной реализации](symbols-0880.md#sym-879427)

<a id="sym-879491"></a>

## SDMMaterialSlotEditor::OnLayerDroppedForDelete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMMaterialSlotEditor.h, строка 176 · prototype

```
FReply SDMMaterialSlotEditor::OnLayerDroppedForDelete(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879428)

<a id="sym-879492"></a>

## SDMObjectEditorWidgetBase::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 26 · function

```
void SDMObjectEditorWidgetBase::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-879493"></a>

## SDMObjectEditorWidgetBase::~SDMObjectEditorWidgetBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 30 · function

```
SDMObjectEditorWidgetBase::~SDMObjectEditorWidgetBase()
```

AST · строки 30–33

```
32 Вызывает FDMWidgetLibrary::Get().ClearPropertyHandles(this)
```

<a id="sym-879494"></a>

## SDMObjectEditorWidgetBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 35 · function

```
void SDMObjectEditorWidgetBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UObject * InObject)
```

AST · строки 35–63

```
37 Записывает в EditorWidgetWeak значение InEditorWidget
38 Записывает в ObjectWeak значение InObject
39 Записывает в bConstructing значение false
40 Записывает в KeyframeHandler значение nullptr
42 Объявляет — TGuardValue<bool> Constructing = TGuardValue<bool>(bConstructing, true);
44 Объявляет — UObject* WorldContext = InObject;
46 Если (!WorldContext || !WorldContext->GetWorld())
48   Записывает в WorldContext значение InEditorWidget->GetOriginalMaterialModelBase()
51 Если (WorldContext)
53   Если (const UWorld* const World = WorldContext->GetWorld())
55     Если (const UDMWorldSubsystem* const WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
57       Записывает в KeyframeHandler значение WorldSubsystem->GetKeyframeHandler()
62 Записывает в ContentSlot значение TDMWidgetSlot<SWidget>(const_cast<FSlotBase*>(&GetChildren()->GetSlotAt(0)), CreateWidget())
```

<a id="sym-879495"></a>

## SDMObjectEditorWidgetBase::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 65 · function

```
void SDMObjectEditorWidgetBase::Validate()
```

AST · строки 65–71

```
67 Если (!ObjectWeak.IsValid())
69   Вызывает ContentSlot.ClearWidget()
```

<a id="sym-879496"></a>

## SDMObjectEditorWidgetBase::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 73 · function

```
void SDMObjectEditorWidgetBase::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-879497"></a>

## SDMObjectEditorWidgetBase::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 77 · function

```
void SDMObjectEditorWidgetBase::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-879498"></a>

## SDMObjectEditorWidgetBase::CreateWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 81 · function

```
TSharedRef<SWidget> SDMObjectEditorWidgetBase::CreateWidget()
```

AST · строки 81–150

```
83 Вызывает FDMWidgetLibrary::Get().ClearPropertyHandles(this)
85 Объявляет — UObject* Object = ObjectWeak.Get();
87 Объявляет — FCustomDetailsViewArgs Args;
88 Записывает в Args.KeyframeHandler значение KeyframeHandler
89 Записывает в Args.bAllowGlobalExtensions значение true
90 Записывает в Args.bAllowResetToDefault значение true
91 Записывает в Args.bShowCategories значение bShowCategories
92 Записывает в Args.RightColumnMinWidth значение 75.f
93 Вызывает Args.OnExpansionStateChanged.AddSP(this, &SDMObjectEditorWidgetBase::OnExpansionStateChanged)
95 Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(Args);
96 Объявляет — FCustomDetailsViewItemId RootId = DetailsView->GetRootItem()->GetItemId();
98 Объявляет — TArray<FDMPropertyHandle> PropertyRows = GetPropertyRows();
100 Перебор — for (const FDMPropertyHandle& PropertyRow : PropertyRows)
102   Объявляет — const bool bHasValidCustomWidget = PropertyRow.ValueWidget.IsValid() && !PropertyRow.ValueName.IsNone();
104   Если (!PropertyRow.PreviewHandle.DetailTreeNode && !bHasValidCustomWidget)
106     Переходит к следующей итерации — continue;
109   Объявляет — ECustomDetailsTreeInsertPosition Position;
111   Выбор ветви — switch (PropertyRow.Priority)
113     Ветка EDMPropertyHandlePriority::High
114       Записывает в Position значение ECustomDetailsTreeInsertPosition::FirstChild
115       Выходит из ближайшего цикла или switch — break;
117     Ветка EDMPropertyHandlePriority::Low
118       Записывает в Position значение ECustomDetailsTreeInsertPosition::LastChild
119       Выходит из ближайшего цикла или switch — break;
121     Ветка default
122       Записывает в Position значение ECustomDetailsTreeInsertPosition::Child
123       Выходит из ближайшего цикла или switch — break;
126   Объявляет — TSharedPtr<ICustomDetailsViewItem> Parent;
128   Если (bShowCategories)
130     Записывает в Parent значение GetCategoryForRow(DetailsView, RootId, PropertyRow)
132   Иначе
134     Записывает в Parent значение DetailsView->GetRootItem()
137   Если (bHasValidCustomWidget)
139     Вызывает AddCustomRow(DetailsView, Parent.ToSharedRef(), Position, PropertyRow)
141   Иначе
141     Если (PropertyRow.PreviewHandle.DetailTreeNode)
143       Вызывает AddDetailTreeRow(DetailsView, Parent.ToSharedRef(), Position, PropertyRow)
147 Вызывает DetailsView->RebuildTree(ECustomDetailsViewBuildType::InstantBuild)
149 Возвращает DetailsView
```

<a id="sym-879499"></a>

## SDMObjectEditorWidgetBase::GetDefaultCategory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 152 · function

```
TSharedRef<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::GetDefaultCategory(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId)
```

AST · строки 152–172

```
155 Если (!DefaultCategoryItem.IsValid())
157   Записывает в DefaultCategoryItem значение InDetailsView->CreateCustomCategoryItem(InDetailsView->GetRootItem(), DefaultCategoryName, LOCTEXT("General", "General"))->AsItem()
158   Вызывает InDetailsView->ExtendTree(InRootId, ECustomDetailsTreeInsertPosition::Child, DefaultCategoryItem.ToSharedRef())
160   Объявляет — bool bExpansionState = true;
161   Вызывает FDMWidgetLibrary::Get().GetExpansionState(ObjectWeak.Get(), DefaultCategoryName, bExpansionState)
163   Вызывает InDetailsView->SetItemExpansionState( DefaultCategoryItem->GetItemId(), bExpansionState ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed )
168   Вызывает Categories.Add(DefaultCategoryName)
171 Возвращает DefaultCategoryItem.ToSharedRef()
```

<a id="sym-879500"></a>

## SDMObjectEditorWidgetBase::GetCategoryForRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 174 · function

```
TSharedRef<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::GetCategoryForRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId,const FDMPropertyHandle & InPropertyRow)
```

AST · строки 174–224

```
177 Объявляет — FName CategoryName = InPropertyRow.CategoryOverrideName;
179 Если (CategoryName.IsNone() && InPropertyRow.PreviewHandle.PropertyHandle.IsValid())
182   Если (TSharedPtr<IPropertyHandle> SubCategoryProperty = InPropertyRow.PreviewHandle.PropertyHandle->GetParentHandle())
184     Если (SubCategoryProperty->IsCategoryHandle())
187       Если (TSharedPtr<IPropertyHandle> MaterialDesignerCategoryProperty = SubCategoryProperty->GetParentHandle())
189         Если (MaterialDesignerCategoryProperty->IsCategoryHandle())
191           Записывает в CategoryName значение *SubCategoryProperty->GetPropertyDisplayName().ToString()
198 Если (CategoryName.IsNone())
200   Возвращает GetDefaultCategory(InDetailsView, InRootId)
203 Объявляет — TSharedPtr<ICustomDetailsViewItem> CategoryItem = InDetailsView->FindCustomItem(CategoryName);
205 Если (CategoryItem.IsValid())
207   Возвращает CategoryItem.ToSharedRef()
210 Записывает в CategoryItem значение InDetailsView->CreateCustomCategoryItem(InDetailsView->GetRootItem(), CategoryName, FText::FromName(CategoryName))->AsItem()
211 Вызывает InDetailsView->ExtendTree(InRootId, ECustomDetailsTreeInsertPosition::Child, CategoryItem.ToSharedRef())
213 Объявляет — bool bExpansionState = true;
214 Вызывает FDMWidgetLibrary::Get().GetExpansionState(ObjectWeak.Get(), CategoryName, bExpansionState)
216 Вызывает InDetailsView->SetItemExpansionState( CategoryItem->GetItemId(), bExpansionState ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed )
221 Вызывает Categories.Add(CategoryName)
223 Возвращает CategoryItem.ToSharedRef()
```

<a id="sym-879501"></a>

## SDMObjectEditorWidgetBase::AddDetailTreeRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 226 · function

```
void SDMObjectEditorWidgetBase::AddDetailTreeRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,ECustomDetailsTreeInsertPosition InPosition,const FDMPropertyHandle & InPropertyRow)
```

AST · строки 226–275

```
229 Объявляет — TSharedRef<ICustomDetailsViewItem> Item = InDetailsView->CreateDetailTreeItem(InParent, InPropertyRow.PreviewHandle.DetailTreeNode.ToSharedRef());
231 Вызывает CustomizeItemContextMenu(Item, InPropertyRow)
233 Если (InPropertyRow.NameOverride.IsSet())
235   Вызывает Item->SetOverrideWidget( ECustomDetailsViewWidgetType::Name, SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InPropertyRow.NameOverride.GetValue()) .ToolTipText(InPropertyRow.NameToolTipOverride.Get(FText::GetEmpty())) )
244 Если (!InPropertyRow.bEnabled)
246   Вызывает Item->SetEnabledOverride(false)
249   Вызывает Item->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, SNew(SBox))
252 Если (!InPropertyRow.bKeyframeable)
254   Вызывает Item->SetKeyframeEnabled(false)
257 Если (InPropertyRow.ResetToDefaultOverride.IsSet())
259   Вызывает Item->SetResetToDefaultOverride(InPropertyRow.ResetToDefaultOverride.GetValue())
262 Если (InPropertyRow.MaxWidth.IsSet())
264   Вызывает Item->SetValueWidgetWidthOverride(InPropertyRow.MaxWidth)
267 Вызывает Item->SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem::CreateSP(this, &SDMObjectEditorWidgetBase::CreateChildItem, InPropertyRow))
269 Если (InPropertyRow.PreviewHandle.PropertyHandle.IsValid())
271   Вызывает AddDetailTreeRowExtensionWidgets(InDetailsView, InPropertyRow, Item, InPropertyRow.PreviewHandle.PropertyHandle.ToSharedRef())
274 Вызывает InDetailsView->ExtendTree(InParent->GetItemId(), InPosition, Item)
```

<a id="sym-879502"></a>

## SDMObjectEditorWidgetBase::AddCustomRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 277 · function

```
void SDMObjectEditorWidgetBase::AddCustomRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,ECustomDetailsTreeInsertPosition InPosition,const FDMPropertyHandle & InPropertyRow)
```

AST · строки 277–326

```
281 Объявляет — const FText RowDisplayName = InPropertyRow.NameOverride.Get(FText::GetEmpty());
282 Объявляет — const bool bIsWholeRow = RowDisplayName.IsEmpty();
284 Объявляет — TSharedPtr<ICustomDetailsViewCustomItem> Item = InDetailsView->CreateCustomItem( InParent, InPropertyRow.ValueName, RowDisplayName, InPropertyRow.NameToolTipOverride.Get(FText::GetEmpty()) );
291 Если (!Item.IsValid())
293   Завершает вызов без значения
296 Вызывает CustomizeItemContextMenu(Item->AsItem(), InPropertyRow)
298 Если (bIsWholeRow)
300   Вызывает Item->SetWholeRowWidget(InPropertyRow.ValueWidget.ToSharedRef())
302 Иначе
304   Вызывает Item->SetValueWidget(InPropertyRow.ValueWidget.ToSharedRef())
306   Если (!InPropertyRow.bEnabled)
308     Вызывает Item->AsItem()->SetEnabledOverride(false)
311     Вызывает Item->SetExpansionWidget(SNew(SBox))
314   Если (InPropertyRow.MaxWidth.IsSet())
316     Вызывает Item->AsItem()->SetValueWidgetWidthOverride(InPropertyRow.MaxWidth)
319   Если (InPropertyRow.PreviewHandle.PropertyHandle.IsValid())
321     Вызывает AddDetailTreeRowExtensionWidgets(InDetailsView, InPropertyRow, Item->AsItem(), InPropertyRow.PreviewHandle.PropertyHandle.ToSharedRef())
325 Вызывает InDetailsView->ExtendTree(InParent->GetItemId(), InPosition, Item->AsItem())
```

<a id="sym-879503"></a>

## SDMObjectEditorWidgetBase::OnExpansionStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 328 · function

```
void SDMObjectEditorWidgetBase::OnExpansionStateChanged(const TSharedRef<ICustomDetailsViewItem> & InItem,bool bInExpansionState)
```

AST · строки 328–343

```
330 Если (bConstructing)
332   Завершает вызов без значения
335 Объявляет — const FCustomDetailsViewItemId& ItemId = InItem->GetItemId();
337 Если (ItemId.GetItemType() != static_cast<uint32>(EDetailNodeType::Category))
339   Завершает вызов без значения
342 Вызывает FDMWidgetLibrary::Get().SetExpansionState(ObjectWeak.Get(), *ItemId.GetItemName(), bInExpansionState)
```

<a id="sym-879504"></a>

## SDMObjectEditorWidgetBase::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 345 · function

```
void SDMObjectEditorWidgetBase::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 345–348

```
347 Пустое тело функции.
```

<a id="sym-879505"></a>

## SDMObjectEditorWidgetBase::CreateKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 350 · function

```
TOptional<FPropertyRowExtensionButton> SDMObjectEditorWidgetBase::CreateKeyframeButton(TSharedPtr<IPropertyHandle> InPreviewPropertyHandle,TSharedPtr<IPropertyHandle> InOriginalPropertyHandle)
```

AST · строки 350–396

```
353 Если (!InPreviewPropertyHandle.IsValid() || !InOriginalPropertyHandle.IsValid() || !InPreviewPropertyHandle->IsValidHandle() || !InOriginalPropertyHandle->IsValidHandle())
356   Возвращает {}
359 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
360 Вызывает FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(KeyframeHandler, InPreviewPropertyHandle, ExtensionButtons)
362 Если (ExtensionButtons.IsEmpty())
364   Возвращает {}
367 Записывает в ExtensionButtons[0].Icon значение TAttribute<FSlateIcon>::CreateSP( this, &SDMObjectEditorWidgetBase::GetCreateKeyIcon, InPreviewPropertyHandle.ToWeakPtr(), InOriginalPropertyHandle.ToWeakPtr() )
374 Вызывает ExtensionButtons[0].UIAction.CanExecuteAction.BindSP( this, &SDMObjectEditorWidgetBase::CanCreateKeyFrame, InPreviewPropertyHandle.ToWeakPtr(), InOriginalPropertyHandle.ToWeakPtr() )
381 Вызывает ExtensionButtons[0].UIAction.IsActionVisibleDelegate.BindSP( this, &SDMObjectEditorWidgetBase::CanCreateKeyFrame, InPreviewPropertyHandle.ToWeakPtr(), InOriginalPropertyHandle.ToWeakPtr() )
388 Вызывает ExtensionButtons[0].UIAction.ExecuteAction.BindSP( this, &SDMObjectEditorWidgetBase::CreateKeyFrame, InPreviewPropertyHandle.ToWeakPtr(), InOriginalPropertyHandle.ToWeakPtr() )
395 Возвращает ExtensionButtons[0]
```

<a id="sym-879506"></a>

## SDMObjectEditorWidgetBase::GetCreateKeyIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 398 · function

```
FSlateIcon SDMObjectEditorWidgetBase::GetCreateKeyIcon(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak) const
```

AST · строки 398–436

```
401 Если (!CanCreateKeyFrame(InPreviewPropertyHandleWeak, InOriginalPropertyHandleWeak))
403   Возвращает FSlateIcon()
406 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
408 Если (KeyframeHandler.IsValid())
410   Записывает в KeyedStatus значение KeyframeHandler->GetPropertyKeyedStatus(*InOriginalPropertyHandleWeak.Pin())
413 Объявляет — FName FoundIcon;
415 Выбор ветви — switch (KeyedStatus)
417   Ветка default
418   Ветка EPropertyKeyedStatus::NotKeyed
419     Записывает в FoundIcon значение TEXT("Sequencer.KeyedStatus.NotKeyed")
420     Выходит из ближайшего цикла или switch — break;
422   Ветка EPropertyKeyedStatus::KeyedInFrame
423     Записывает в FoundIcon значение TEXT("Sequencer.KeyedStatus.Keyed")
424     Выходит из ближайшего цикла или switch — break;
426   Ветка EPropertyKeyedStatus::KeyedInOtherFrame
427     Записывает в FoundIcon значение TEXT("Sequencer.KeyedStatus.Animated")
428     Выходит из ближайшего цикла или switch — break;
430   Ветка EPropertyKeyedStatus::PartiallyKeyed
431     Записывает в FoundIcon значение TEXT("Sequencer.KeyedStatus.PartialKey")
432     Выходит из ближайшего цикла или switch — break;
435 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), FoundIcon)
```

<a id="sym-879507"></a>

## SDMObjectEditorWidgetBase::CanCreateKeyFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 438 · function

```
bool SDMObjectEditorWidgetBase::CanCreateKeyFrame(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak) const
```

AST · строки 438–471

```
441 Если (!KeyframeHandler.IsValid())
443   Возвращает false
446 Объявляет — TSharedPtr<IPropertyHandle> PreviewPropertyHandle = InPreviewPropertyHandleWeak.Pin();
448 Если (!PreviewPropertyHandle.IsValid())
450   Возвращает false
453 Объявляет — TSharedPtr<IPropertyHandle> OriginalPropertyHandle = InOriginalPropertyHandleWeak.Pin();
455 Если (!OriginalPropertyHandle.IsValid())
457   Возвращает false
460 Если (!PreviewPropertyHandle->IsValidHandle() || !OriginalPropertyHandle->IsValidHandle())
462   Возвращает false
465 Если (UObject* Object = GetObject())
467   Возвращает KeyframeHandler->IsPropertyKeyable(Object->GetClass(), *OriginalPropertyHandle)
470 Возвращает false
```

<a id="sym-879508"></a>

## SDMObjectEditorWidgetBase::CreateKeyFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 473 · function

```
void SDMObjectEditorWidgetBase::CreateKeyFrame(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak)
```

AST · строки 473–513

```
476 Объявляет — TSharedPtr<IPropertyHandle> PreviewPropertyHandle = InPreviewPropertyHandleWeak.Pin();
477 Объявляет — TSharedPtr<IPropertyHandle> OriginalPropertyHandle = InOriginalPropertyHandleWeak.Pin();
479 Если (!PreviewPropertyHandle.IsValid() || !OriginalPropertyHandle.IsValid() || !PreviewPropertyHandle->IsValidHandle() || !OriginalPropertyHandle->IsValidHandle())
482   Завершает вызов без значения
485 Объявляет — TArray<UObject*> OriginalObjects;
486 Вызывает OriginalPropertyHandle->GetOuterObjects(OriginalObjects)
488 Если (OriginalObjects.IsEmpty())
490   Завершает вызов без значения
493 Объявляет — FString Value;
494 Вызывает PreviewPropertyHandle->GetValueAsFormattedString(Value)
496 Если (Value.IsEmpty())
498   Завершает вызов без значения
501 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateKeyFrame", "Create Key Frame"));
503 Перебор — for (UObject* Object : OriginalObjects)
505   Если (IsValid(Object))
507     Вызывает Object->Modify()
511 Вызывает OriginalPropertyHandle->SetValueFromFormattedString(Value)
512 Вызывает KeyframeHandler->OnKeyPropertyClicked(*OriginalPropertyHandle)
```

<a id="sym-879509"></a>

## SDMObjectEditorWidgetBase::CreateNeedsApplyButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 515 · function

```
FPropertyRowExtensionButton SDMObjectEditorWidgetBase::CreateNeedsApplyButton() const
```

AST · строки 515–523

```
517 Объявляет — FPropertyRowExtensionButton NeedsApplyButton;
518 Записывает в NeedsApplyButton.Label значение LOCTEXT("NeedsApply", "Needs Apply")
519 Записывает в NeedsApplyButton.Icon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("MaterialEditor.Apply"))
520 Записывает в NeedsApplyButton.ToolTip значение LOCTEXT("NeedsApplyTooltip", "This property only exists in the preview material. Apply changes to add this to the source material.")
522 Возвращает NeedsApplyButton
```

<a id="sym-879510"></a>

## SDMObjectEditorWidgetBase::CreateChildItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 525 · function

```
TSharedPtr<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::CreateChildItem(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParent,const TSharedRef<IDetailTreeNode> & InChildNode,FDMPropertyHandle InOriginalRow)
```

AST · строки 525–574

```
528 Если (!InParent.IsValid())
530   Возвращает nullptr
533 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InChildNode->CreatePropertyHandle();
535 Если (!PropertyHandle)
537   Возвращает nullptr
541 Если (PropertyHandle->GetPropertyPath().Find(TEXT("->")) == INDEX_NONE)
543   Возвращает nullptr
546 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
548 Если (!EditorWidget.IsValid())
550   Возвращает nullptr
553 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
555 Если (!PreviewMaterialModelBase)
557   Возвращает nullptr
560 Объявляет — TArray<UObject*> Objects;
561 Вызывает PropertyHandle->GetOuterObjects(Objects)
563 Если (Objects.Num() != 1 || !IsValid(Objects[0]))
565   Возвращает nullptr
568 Если (!Objects[0]->IsIn(PreviewMaterialModelBase))
570   Возвращает nullptr
573 Возвращает CreateChildItem_Impl(InDetailsView, InParent.ToSharedRef(), InChildNode, PropertyHandle.ToSharedRef(), InOriginalRow)
```

<a id="sym-879511"></a>

## SDMObjectEditorWidgetBase::CreateChildItem_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 576 · function

```
TSharedPtr<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::CreateChildItem_Impl(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,const TSharedRef<IDetailTreeNode> & InChildNode,const TSharedRef<IPropertyHandle> & InPropertyHandle,const FDMPropertyHandle & InOriginalRow)
```

AST · строки 576–612

```
580 Объявляет — TSharedRef<ICustomDetailsViewItem> Item = InDetailsView->CreateDetailTreeItem(InParent, InChildNode);
582 Вызывает CustomizeItemContextMenu(Item, InOriginalRow)
584 Если (!InOriginalRow.bEnabled)
586   Вызывает Item->SetEnabledOverride(false)
589   Вызывает Item->SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, SNew(SBox))
592 Если (!InOriginalRow.bKeyframeable)
594   Вызывает Item->SetKeyframeEnabled(false)
597 Если (InOriginalRow.ResetToDefaultOverride.IsSet())
599   Вызывает Item->SetResetToDefaultOverride(InOriginalRow.ResetToDefaultOverride.GetValue())
602 Если (InOriginalRow.MaxWidth.IsSet())
604   Вызывает Item->SetValueWidgetWidthOverride(InOriginalRow.MaxWidth)
607 Вызывает Item->SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem::CreateSP(this, &SDMObjectEditorWidgetBase::CreateChildItem, InOriginalRow))
609 Вызывает AddDetailTreeRowExtensionWidgets(InDetailsView, InOriginalRow, Item, InPropertyHandle)
611 Возвращает Item
```

<a id="sym-879512"></a>

## SDMObjectEditorWidgetBase::CustomizeItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 614 · function

```
void SDMObjectEditorWidgetBase::CustomizeItemContextMenu(const TSharedRef<ICustomDetailsViewItem> & InItem,const FDMPropertyHandle & InPropertyRow)
```

AST · строки 614–628

```
616 Если (InPropertyRow.PreviewHandle.DetailTreeNode.IsValid())
618   Вызывает InItem->SetCustomizeItemMenuContext(FOnCustomDetailsViewCustomizeItemMenuContext::CreateSPLambda(this, [this, InPropertyRow](const TSharedRef<ICustomDetailsView>&, const TSharedPtr<ICustomDetailsViewItem>&, UObject*, TArray<TSharedPtr<IPropertyHandle>>& InPropertyHandles) { if (InPropertyRow.OriginalHandle.PropertyHandle.IsValid()) { InPropertyHandles.Add(InPropertyRow.OriginalHandle.PropertyHandle); } } ))
```

<a id="sym-879513"></a>

## SDMObjectEditorWidgetBase::CustomizeItemContextMenu::__anon7807ef650102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.cpp, строка 620 · function

```
SDMObjectEditorWidgetBase::CustomizeItemContextMenu::__anon7807ef650102(const TSharedRef<ICustomDetailsView>&, const TSharedPtr<ICustomDetailsViewItem>&, UObject*, TArray<TSharedPtr<IPropertyHandle>>& InPropertyHandles)
```

Лямбда AST · строки 620–625

```
619 Захват лямбды — [this, InPropertyRow]
621 Если (InPropertyRow.OriginalHandle.PropertyHandle.IsValid())
623   Вызывает InPropertyHandles.Add(InPropertyRow.OriginalHandle.PropertyHandle)
```

<a id="sym-879514"></a>

## SDMObjectEditorWidgetBase::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 30 · function

```
SDMObjectEditorWidgetBase::SLATE_DECLARE_WIDGET(SDMObjectEditorWidgetBase,SCompoundWidget)
```

Границы Ctags · строки 30–32

```
32 Пустое тело функции.
```

<a id="sym-879515"></a>

## SDMObjectEditorWidgetBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 38 · prototype

```
void SDMObjectEditorWidgetBase::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UObject * InObject)
```

[Разбор связанной реализации](symbols-0880.md#sym-879494)

<a id="sym-879516"></a>

## SDMObjectEditorWidgetBase::GetObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 40 · function

```
UObject * SDMObjectEditorWidgetBase::GetObject() const
```

Возвращает результат ObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает ObjectWeak.Get()
```

<a id="sym-879517"></a>

## SDMObjectEditorWidgetBase::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 42 · function

```
TSharedPtr<SDMMaterialEditor> SDMObjectEditorWidgetBase::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-879518"></a>

## SDMObjectEditorWidgetBase::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 44 · prototype

```
void SDMObjectEditorWidgetBase::Validate()
```

[Разбор связанной реализации](symbols-0880.md#sym-879495)

<a id="sym-879519"></a>

## SDMObjectEditorWidgetBase::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 47 · prototype

```
void SDMObjectEditorWidgetBase::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0880.md#sym-879496)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-879520"></a>

## SDMObjectEditorWidgetBase::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 48 · prototype

```
void SDMObjectEditorWidgetBase::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0880.md#sym-879497)

<a id="sym-879521"></a>

## SDMObjectEditorWidgetBase::CreateWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 65 · prototype

```
TSharedRef<SWidget> SDMObjectEditorWidgetBase::CreateWidget()
```

[Разбор связанной реализации](symbols-0880.md#sym-879498)

<a id="sym-879522"></a>

## SDMObjectEditorWidgetBase::GetDefaultCategory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 67 · prototype

```
TSharedRef<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::GetDefaultCategory(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId)
```

[Разбор связанной реализации](symbols-0880.md#sym-879499)

<a id="sym-879523"></a>

## SDMObjectEditorWidgetBase::GetCategoryForRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 70 · prototype

```
TSharedRef<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::GetCategoryForRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const FCustomDetailsViewItemId & InRootId,const FDMPropertyHandle & InPropertyRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879500)

<a id="sym-879524"></a>

## SDMObjectEditorWidgetBase::AddDetailTreeRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 73 · prototype

```
void SDMObjectEditorWidgetBase::AddDetailTreeRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,ECustomDetailsTreeInsertPosition InPosition,const FDMPropertyHandle & InPropertyRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879501)

<a id="sym-879525"></a>

## SDMObjectEditorWidgetBase::AddCustomRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 76 · prototype

```
void SDMObjectEditorWidgetBase::AddCustomRow(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,ECustomDetailsTreeInsertPosition InPosition,const FDMPropertyHandle & InPropertyRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879502)

<a id="sym-879526"></a>

## SDMObjectEditorWidgetBase::OnExpansionStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 79 · prototype

```
void SDMObjectEditorWidgetBase::OnExpansionStateChanged(const TSharedRef<ICustomDetailsViewItem> & InItem,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-0880.md#sym-879503)

<a id="sym-879527"></a>

## SDMObjectEditorWidgetBase::GetPropertyRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 81 · prototype

```
TArray<FDMPropertyHandle> SDMObjectEditorWidgetBase::GetPropertyRows()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-879528"></a>

## SDMObjectEditorWidgetBase::AddDetailTreeRowExtensionWidgets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 83 · prototype

```
void SDMObjectEditorWidgetBase::AddDetailTreeRowExtensionWidgets(const TSharedRef<ICustomDetailsView> & InDetailsView,const FDMPropertyHandle & InPropertyRow,const TSharedRef<ICustomDetailsViewItem> & InItem,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0880.md#sym-879504)

<a id="sym-879529"></a>

## SDMObjectEditorWidgetBase::CreateKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 86 · prototype

```
TOptional<FPropertyRowExtensionButton> SDMObjectEditorWidgetBase::CreateKeyframeButton(TSharedPtr<IPropertyHandle> InPreviewPropertyHandle,TSharedPtr<IPropertyHandle> InOriginalPropertyHandle)
```

[Разбор связанной реализации](symbols-0880.md#sym-879505)

<a id="sym-879530"></a>

## SDMObjectEditorWidgetBase::GetCreateKeyIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 88 · prototype

```
FSlateIcon SDMObjectEditorWidgetBase::GetCreateKeyIcon(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879506)

<a id="sym-879531"></a>

## SDMObjectEditorWidgetBase::CanCreateKeyFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 90 · prototype

```
bool SDMObjectEditorWidgetBase::CanCreateKeyFrame(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879507)

<a id="sym-879532"></a>

## SDMObjectEditorWidgetBase::CreateKeyFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 92 · prototype

```
void SDMObjectEditorWidgetBase::CreateKeyFrame(TWeakPtr<IPropertyHandle> InPreviewPropertyHandleWeak,TWeakPtr<IPropertyHandle> InOriginalPropertyHandleWeak)
```

[Разбор связанной реализации](symbols-0880.md#sym-879508)

<a id="sym-879533"></a>

## SDMObjectEditorWidgetBase::CreateNeedsApplyButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 94 · prototype

```
FPropertyRowExtensionButton SDMObjectEditorWidgetBase::CreateNeedsApplyButton() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879509)

<a id="sym-879534"></a>

## SDMObjectEditorWidgetBase::CreateChildItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 96 · prototype

```
TSharedPtr<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::CreateChildItem(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParent,const TSharedRef<IDetailTreeNode> & InChildNode,FDMPropertyHandle InOriginalRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879510)

<a id="sym-879535"></a>

## SDMObjectEditorWidgetBase::CreateChildItem_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 99 · prototype

```
TSharedPtr<ICustomDetailsViewItem> SDMObjectEditorWidgetBase::CreateChildItem_Impl(const TSharedRef<ICustomDetailsView> & InDetailsView,const TSharedRef<ICustomDetailsViewItem> & InParent,const TSharedRef<IDetailTreeNode> & InChildNode,const TSharedRef<IPropertyHandle> & InPropertyHandle,const FDMPropertyHandle & InOriginalRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879511)

<a id="sym-879536"></a>

## SDMObjectEditorWidgetBase::CustomizeItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMObjectEditorWidgetBase.h, строка 102 · prototype

```
void SDMObjectEditorWidgetBase::CustomizeItemContextMenu(const TSharedRef<ICustomDetailsViewItem> & InItem,const FDMPropertyHandle & InPropertyRow)
```

[Разбор связанной реализации](symbols-0880.md#sym-879512)

<a id="sym-879537"></a>

## SDMStatusBar::~SDMStatusBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 15 · function

```
SDMStatusBar::~SDMStatusBar()
```

AST · строки 15–44

```
17 Если (!FDynamicMaterialModule::AreUObjectsSafe())
19   Завершает вызов без значения
22 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
24 Если (!EditorWidget.IsValid())
26   Завершает вызов без значения
29 Объявляет — UDynamicMaterialModel* MaterialModel = EditorWidget->GetPreviewMaterialModel();
31 Если (!MaterialModel)
33   Завершает вызов без значения
36 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
38 Если (!EditorOnlyData)
40   Завершает вызов без значения
43 Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().RemoveAll(this)
```

<a id="sym-879538"></a>

## SDMStatusBar::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 46 · function

```
void SDMStatusBar::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 46–79

```
48 Вызывает ensure(IsValid(InMaterialModelBase))
49 Записывает в MaterialModelBaseWeak значение InMaterialModelBase
50 Записывает в EditorWidgetWeak значение InEditorWidget
52 Вызывает SetCanTick(false)
54 Объявляет — UDynamicMaterialModel* MaterialModel = InEditorWidget->GetPreviewMaterialModel();
56 Если (!MaterialModel)
58   Завершает вызов без значения
61 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
63 Если (!EditorOnlyData)
65   Завершает вызов без значения
68 Записывает в CachedMaterialStats значение EditorOnlyData->GetMaterialStats()
70 Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().AddSP(this, &SDMStatusBar::OnMaterialBuilt)
72 Записывает в ContentSlot значение TDMWidgetSlot<SWidget>(SharedThis(this), 0, SNullWidget::NullWidget)
75 Если (CachedMaterialStats.NumPixelShaderInstructions > 0)
77   Операция — ContentSlot << CreateContent()
```

<a id="sym-879539"></a>

## SDMStatusBar::CreateContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 81 · function

```
TSharedRef<SWidget> SDMStatusBar::CreateContent()
```

AST · строки 81–106

```
83 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("Border.Top")) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.05f)) [ SNew(SWrapBox) .HAlign(HAlign_Right) .InnerSlotPadding(FVector2D(5.0f)) .UseAllottedSize(true) + CreateStatsWrapBoxEntry( GetNumPixelShaderInstructionsText(), LOCTEXT("NumPixelShaderInstructions_ToolTip", "Pixel shader instruction count") ) + CreateStatsWrapBoxEntry( GetNumVertexShaderInstructionsText(), LOCTEXT("NumVertexShaderInstructions_ToolTip", "Vertex shader instruction count") ) + CreateStatsWrapBoxEntry( GetNumSamplersText(), LOCTEXT("NumSamplers_ToolTip", "Sampler count") ) ]
```

<a id="sym-879540"></a>

## SDMStatusBar::CreateStatsWrapBoxEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 108 · function

```
SWrapBox::FSlot::FSlotArguments SDMStatusBar::CreateStatsWrapBoxEntry(const FText & InText,const FText & InTooltipText)
```

AST · строки 108–141

```
110 Объявляет — constexpr FLinearColor SeparatorColor = FLinearColor(1, 1, 1, 0.1f);
112 Объявляет — SWrapBox::FSlot::FSlotArguments SlotArgs(SWrapBox::Slot());
114 Операция — SlotArgs .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) .ToolTipText(InTooltipText) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderBackgroundColor(SeparatorColor) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("Border.Left")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(InText) ] ]
140 Возвращает SlotArgs
```

<a id="sym-879541"></a>

## SDMStatusBar::GetNumPixelShaderInstructionsText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 143 · function

```
FText SDMStatusBar::GetNumPixelShaderInstructionsText() const
```

AST · строки 143–146

```
145 Возвращает FText::Format(LOCTEXT("NumPixelShaderInstructions_Text", "PS Instructions {0}"), CachedMaterialStats.NumPixelShaderInstructions)
```

<a id="sym-879542"></a>

## SDMStatusBar::GetNumVertexShaderInstructionsText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 148 · function

```
FText SDMStatusBar::GetNumVertexShaderInstructionsText() const
```

AST · строки 148–151

```
150 Возвращает FText::Format(LOCTEXT("NumVertexShaderInstructions_Text", "VS Instructions {0}"), CachedMaterialStats.NumVertexShaderInstructions)
```

<a id="sym-879543"></a>

## SDMStatusBar::GetNumSamplersText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 153 · function

```
FText SDMStatusBar::GetNumSamplersText() const
```

AST · строки 153–156

```
155 Возвращает FText::Format(LOCTEXT("NumSamplers_Text", "Samplers {0}"), CachedMaterialStats.NumSamplers)
```

<a id="sym-879544"></a>

## SDMStatusBar::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.cpp, строка 158 · function

```
void SDMStatusBar::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 158–170

```
160 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(InMaterialModelBase);
162 Если (!EditorOnlyData)
164   Завершает вызов без значения
167 Записывает в CachedMaterialStats значение EditorOnlyData->GetMaterialStats()
169 Операция — ContentSlot << CreateContent()
```

<a id="sym-879545"></a>

## SDMStatusBar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 16 · function

```
SDMStatusBar::SLATE_BEGIN_ARGS(SDMStatusBar)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-879546"></a>

## SDMStatusBar::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 22 · prototype

```
void SDMStatusBar::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879538)

<a id="sym-879547"></a>

## SDMStatusBar::CreateContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 36 · prototype

```
TSharedRef<SWidget> SDMStatusBar::CreateContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879539)

<a id="sym-879548"></a>

## SDMStatusBar::CreateStatsWrapBoxEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 38 · prototype

```
SWrapBox::FSlot::FSlotArguments SDMStatusBar::CreateStatsWrapBoxEntry(const FText & InText,const FText & InTooltipText)
```

[Разбор связанной реализации](symbols-0880.md#sym-879540)

<a id="sym-879549"></a>

## SDMStatusBar::GetNumPixelShaderInstructionsText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 40 · prototype

```
FText SDMStatusBar::GetNumPixelShaderInstructionsText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879541)

<a id="sym-879550"></a>

## SDMStatusBar::GetNumVertexShaderInstructionsText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 41 · prototype

```
FText SDMStatusBar::GetNumVertexShaderInstructionsText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879542)

<a id="sym-879551"></a>

## SDMStatusBar::GetNumSamplersText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 42 · prototype

```
FText SDMStatusBar::GetNumSamplersText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879543)

<a id="sym-879552"></a>

## SDMStatusBar::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMStatusBar.h, строка 44 · prototype

```
void SDMStatusBar::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879544)

<a id="sym-879553"></a>

## SDMToolBar::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 50 · function

```
void SDMToolBar::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,const FDMObjectMaterialProperty & InObjectProperty)
```

AST · строки 50–87

```
52 Записывает в EditorWidgetWeak значение InEditorWidget
54 Если (UObject* Outer = InObjectProperty.GetOuter())
56   Если (AActor* OuterActor = Cast<AActor>(Outer))
58     Записывает в MaterialActorWeak значение OuterActor
60   Иначе
60     Если (AActor* OuterActorOuter = Outer->GetTypedOuter<AActor>())
62       Записывает в MaterialActorWeak значение OuterActorOuter
66 Записывает в SelectedMaterialElementIndex значение InObjectProperty.GetIndex()
68 Вызывает SetCanTick(false)
70 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("Border.Bottom")) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.05f)) .Padding(0.f, 3.f, 0.f, 3.f) [ CreateToolBarEntries() ] ]
85 Вызывает SetActorPropertySelected(InObjectProperty)
86 Вызывает UpdateButtonVisibilities()
```

<a id="sym-879554"></a>

## SDMToolBar::CreateToolBarEntries

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 89 · function

```
TSharedRef<SWidget> SDMToolBar::CreateToolBarEntries()
```

AST · строки 89–389

```
91 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
93 Объявляет — const FSlateBrush* ActorBrush = nullptr;
95 Если (AActor* Actor = MaterialActorWeak.Get())
97   Записывает в ActorBrush значение FSlateIconFinder::FindIconBrushForClass(Actor->GetClass())
100 Если (!ActorBrush)
102   Записывает в ActorBrush значение FSlateIconFinder::FindIconBrushForClass(AActor::StaticClass())
105 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SWrapBox) .Orientation(Orient_Horizontal) .UseAllottedSize(true) .HAlign(HAlign_Left) .InnerSlotPadding(FVector2D(5.0f)) + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(AssetRowWidget, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerBrowseTooltip", "Browse to the selected asset in the content browser.")) .OnClicked(this, &SDMToolBar::OnBrowseClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.BrowseContent"))) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 0.f) [ SAssignNew(AssetNameWidget, STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "ActorName") ] ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(SaveButtonWidget, SButton) .Visibility(EVisibility::Collapsed) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerSaveTooltip", "Save the Material Designer Asset\n\nCaution: If this asset lives inside an actor, the actor/level will be saved.")) .OnClicked(this, &SDMToolBar::OnSaveClicked) [ SNew(SImage) .Image(this, &SDMToolBar::GetSaveIcon) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f) [ SAssignNew(OpenParentButton, SButton) .Visibility(EVisibility::Collapsed) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerOpenParentTooltip", "Open the parent of this Material Designer Instance.")) .OnClicked(this, &SDMToolBar::OnOpenParentClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Blueprints"))) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f) [ SAssignNew(ConvertToEditableButton, SButton) .Visibility(EVisibility::Collapsed) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerConvertToEditableTooltip", "Convert this Material Designer Instance to a fully editable Material (and create a new shader).")) .OnClicked(this, &SDMToolBar::OnConvertToEditableClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Edit"))) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f) [ SAssignNew(ConvertToInstanceButton, SButton) .Visibility(EVisibility::Collapsed) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerConvertToInstanceTooltip", "Convert this Material Designer Material to an Instance, creating a local Instance inside the Actor.")) .OnClicked(this, &SDMToolBar::OnConvertToInstanceClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Toolbar.Export"))) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(InstanceWidget, STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "ActorName") .Text(LOCTEXT("Instance", "(Inst)")) .Visibility(EVisibility::Collapsed) ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ActorRowWidget, SHorizontalBox) .Visibility(EVisibility::Collapsed) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 5.f, 0.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .Image(ActorBrush) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(ActorNameWidget, STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "ActorName") ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(PropertySelectorContainer, SBox) [ CreateSlotsComboBoxWidget() ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(LargeIconToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerUseTooltip", "Replace the material in this slot with the one selected in the content browser.")) .OnClicked(this, &SDMToolBar::OnUseClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Use"))) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(LargeIconToolBarButtonContentPadding) .Visibility(this, &SDMToolBar::GetAutoApplyVisibility) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerAutoApplyTooltip", "Auto Apply to Source\n\nWhen enabled, and when the preview material is recompiled, it will automatically apply the changes to the source asset.\n\nToggling on Auto Apply to Source will cause any compiled changes to apply to the source immediately.")) .OnClicked(this, &SDMToolBar::OnAutoApplyClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("MaterialEditor.Apply")) .ColorAndOpacity(this, &SDMToolBar::GetAutoApplyColor) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(LargeIconToolBarButtonContentPadding) .Visibility(this, &SDMToolBar::GetAutoCompileVisibility) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerAutoCompileTooltip", "Live Preview\n\nWhen enabled the preview material will be compiled for every structural change.\n\nToggling on Live Preview will cause any uncompiled changes to compile immediately.")) .OnClicked(this, &SDMToolBar::OnAutoCompileClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("MaterialEditor.LiveUpdate")) .ColorAndOpacity(this, &SDMToolBar::GetAutoCompileColor) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(LargeIconToolBarButtonContentPadding) .Visibility(this, &SDMToolBar::GetLiveEditVisibility) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerCombinedAutoApplyTooltip", "Live Edit\n\nWhen enabled the preview and source material will recompile for every structural change made to the material (such as adding new layers or changing layer types).\n\nWhen disabled the material is freely editable and will not trigger any material compiles until this option is enabled.")) .OnClicked(this, &SDMToolBar::OnLiveEditClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("MaterialEditor.Apply")) .ColorAndOpacity(this, &SDMToolBar::GetLiveEditColor) .DesiredSizeOverride(LargeIconToolBarButtonSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(DefaultToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerFollowSelectionTooltip", "Follow Selection\n\nWhen enabled the Material Designer will open newly selected objects, assets and actors.")) .OnClicked(this, &SDMToolBar::OnFollowSelectionButtonClicked) [ SNew(SImage) .Image(this, &SDMToolBar::GetFollowSelectionBrush) .DesiredSizeOverride(DefaultToolBarButtonSize) .ColorAndOpacity(this, &SDMToolBar::GetFollowSelectionColor) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .HasDownArrow(false) .IsFocusable(true) .ContentPadding(DefaultToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialDesignerSettingsTooltip", "Material Designer Settings")) .OnGetMenuContent(this, &SDMToolBar::GenerateSettingsMenu) .ButtonContent() [ SNew(SImage) .Image(FDynamicMaterialEditorStyle::Get().GetBrush("Icons.Menu.Dropdown")) .DesiredSizeOverride(DefaultToolBarButtonSize) ] ]
```

<a id="sym-879555"></a>

## SDMToolBar::SetActorPropertySelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 391 · function

```
void SDMToolBar::SetActorPropertySelected(const FDMObjectMaterialProperty & InObjectProperty)
```

AST · строки 391–437

```
393 Объявляет — AActor* Actor = nullptr;
395 Если (UObject* Outer = InObjectProperty.GetOuter())
397   Если (AActor* OuterActor = Cast<AActor>(Outer))
399     Записывает в Actor значение OuterActor
401   Иначе
401     Если (AActor* OuterActorOuter = Outer->GetTypedOuter<AActor>())
403       Записывает в Actor значение OuterActorOuter
408 Если (Actor && InObjectProperty.IsValid() && InObjectProperty.IsElement())
410   Записывает в MaterialActorWeak значение Actor
411   Записывает в SelectedMaterialElementIndex значение InObjectProperty.GetIndex()
413   Вызывает ActorNameWidget->SetText(GetActorName())
414   Вызывает ActorRowWidget->SetVisibility(EVisibility::Visible)
416   Объявляет — TArray<FDMObjectMaterialProperty> ActorProperties = UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties(Actor);
417   Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase();
419   Объявляет — const int32 ActorPropertyCount = ActorProperties.Num();
420   Вызывает ActorMaterialProperties.Empty(ActorPropertyCount)
422   Цикл — for (int32 MaterialPropertyIdx = 0; MaterialPropertyIdx < ActorPropertyCount; ++MaterialPropertyIdx)
424     Объявляет — const FDMObjectMaterialProperty& MaterialProperty = ActorProperties[MaterialPropertyIdx];
425     Вызывает ActorMaterialProperties.Add(MakeShared<FDMObjectMaterialProperty>(MaterialProperty))
428 Иначе
430   Вызывает MaterialActorWeak.Reset()
431   Вызывает ActorMaterialProperties.Empty(0)
432   Вызывает ActorNameWidget->SetText(FText::GetEmpty())
433   Вызывает ActorRowWidget->SetVisibility(EVisibility::Collapsed)
436 Вызывает PropertySelectorContainer->SetContent(CreateSlotsComboBoxWidget())
```

<a id="sym-879556"></a>

## SDMToolBar::UpdateButtonVisibilities

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 439 · function

```
void SDMToolBar::UpdateButtonVisibilities()
```

AST · строки 439–508

```
441 Объявляет — bool bIsAsset = false;
442 Объявляет — bool bIsDynamic = false;
444 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase();
446 Если (IsValid(MaterialModelBase))
448   Если (MaterialModelBase->IsAsset())
450     Записывает в bIsAsset значение true
452   Иначе
452     Если (UDynamicMaterialInstance* MaterialInstance = MaterialModelBase->GetDynamicMaterialInstance())
454       Если (MaterialInstance->IsAsset())
456         Записывает в bIsAsset значение true
460   Записывает в bIsDynamic значение !MaterialModelBase->IsA<UDynamicMaterialModel>()
463 Если (bIsAsset)
465   Вызывает SaveButtonWidget->SetVisibility(EVisibility::Visible)
467   Вызывает AssetNameWidget->SetText(GetAssetName())
468   Вызывает AssetNameWidget->SetToolTipText(GetAssetToolTip())
469   Вызывает AssetNameWidget->SetVisibility(EVisibility::Visible)
471   Вызывает AssetRowWidget->SetVisibility(EVisibility::Visible)
473 Иначе
475   Вызывает SaveButtonWidget->SetVisibility(EVisibility::Collapsed)
477   Вызывает AssetNameWidget->SetText(FText::GetEmpty())
478   Вызывает AssetNameWidget->SetToolTipText(FText::GetEmpty())
479   Вызывает AssetNameWidget->SetVisibility(EVisibility::Collapsed)
481   Вызывает AssetRowWidget->SetVisibility(EVisibility::Collapsed)
484 Если (bIsDynamic)
486   Вызывает OpenParentButton->SetVisibility(EVisibility::Visible)
487   Вызывает ConvertToEditableButton->SetVisibility(EVisibility::Visible)
488   Вызывает InstanceWidget->SetVisibility(EVisibility::Visible)
490 Иначе
492   Вызывает OpenParentButton->SetVisibility(EVisibility::Collapsed)
493   Вызывает ConvertToEditableButton->SetVisibility(EVisibility::Collapsed)
494   Вызывает InstanceWidget->SetVisibility(EVisibility::Collapsed)
497 Если (bIsAsset && !bIsDynamic && !ActorMaterialProperties.IsEmpty() && ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex) && ActorMaterialProperties[SelectedMaterialElementIndex].IsValid() && GetMaterialActor())
502   Вызывает ConvertToInstanceButton->SetVisibility(EVisibility::Visible)
504 Иначе
506   Вызывает ConvertToInstanceButton->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-879557"></a>

## SDMToolBar::CreateToolBarButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 510 · function

```
TSharedRef<SWidget> SDMToolBar::CreateToolBarButton(TAttribute<const FSlateBrush * > InImageBrush,const TAttribute<FText> & InTooltipText,FOnClicked InOnClicked)
```

AST · строки 510–524

```
512 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
514 Возвращает SNew(SButton) .ContentPadding(DefaultToolBarButtonContentPadding) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(InTooltipText) .OnClicked(InOnClicked) [ SNew(SImage) .Image(InImageBrush) .DesiredSizeOverride(DefaultToolBarButtonSize) ]
```

<a id="sym-879558"></a>

## SDMToolBar::CreateSlotsComboBoxWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 526 · function

```
TSharedRef<SWidget> SDMToolBar::CreateSlotsComboBoxWidget()
```

AST · строки 526–550

```
528 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase();
530 Если (!MaterialActorWeak.IsValid() || !IsValid(MaterialModelBase))
532   Возвращает SNullWidget::NullWidget
535 Объявляет — const TSharedPtr<FDMObjectMaterialProperty> InitiallySelectedItem = ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex) ? ActorMaterialProperties[SelectedMaterialElementIndex] : nullptr;
538 Возвращает SNew(SComboBox<TSharedPtr<FDMObjectMaterialProperty>>) .IsEnabled(ActorMaterialProperties.Num() > 1) .InitiallySelectedItem(InitiallySelectedItem) .OptionsSource(&ActorMaterialProperties) .OnGenerateWidget(this, &SDMToolBar::GenerateSelectedMaterialSlotRow) .OnSelectionChanged(this, &SDMToolBar::OnMaterialSlotChanged) [ SNew(STextBlock) .MinDesiredWidth(100.0f) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(this, &SDMToolBar::GetSelectedMaterialSlotName) ]
```

<a id="sym-879559"></a>

## SDMToolBar::GenerateSelectedMaterialSlotRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 552 · function

```
TSharedRef<SWidget> SDMToolBar::GenerateSelectedMaterialSlotRow(TSharedPtr<FDMObjectMaterialProperty> InSelectedSlot) const
```

AST · строки 552–564

```
554 Если (!InSelectedSlot.IsValid() || InSelectedSlot->IsProperty())
556   Возвращает SNullWidget::NullWidget
559 Возвращает SNew(STextBlock) .MinDesiredWidth(100.f) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(this, &SDMToolBar::GetSlotDisplayName, InSelectedSlot.ToWeakPtr()) .IsEnabled(this, &SDMToolBar::GetSlotEnabled, InSelectedSlot.ToWeakPtr())
```

<a id="sym-879560"></a>

## SDMToolBar::GetDuplicateIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 566 · function

```
int32 SDMToolBar::GetDuplicateIndex(const FDMObjectMaterialProperty & InObjectProperty) const
```

AST · строки 566–597

```
568 Объявляет — UPrimitiveComponent* Outer = Cast<UPrimitiveComponent>(InObjectProperty.GetOuter());
570 Если (!Outer)
572   Возвращает INDEX_NONE
575 Объявляет — UDynamicMaterialModelBase* MyModel = InObjectProperty.GetMaterialModelBase();
577 Если (!MyModel)
579   Возвращает INDEX_NONE
582 Объявляет — const int32 CurrentIndex = InObjectProperty.GetIndex();
584 Объявляет — int32 SameMaterialAsSlot = -1;
586 Цикл — for (int32 Index = 0; Index < CurrentIndex; ++Index)
588   Объявляет — UDynamicMaterialModelBase* Model = FDMObjectMaterialProperty(Outer, Index).GetMaterialModelBase();
590   Если (Model && Model == MyModel)
592     Возвращает Index
596 Возвращает INDEX_NONE
```

<a id="sym-879561"></a>

## SDMToolBar::GetSlotDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 599 · function

```
FText SDMToolBar::GetSlotDisplayName(TWeakPtr<FDMObjectMaterialProperty> InSlotWeak) const
```

AST · строки 599–627

```
601 Объявляет — TSharedPtr<FDMObjectMaterialProperty> Slot = InSlotWeak.Pin();
603 Если (!Slot.IsValid())
605   Возвращает FText::GetEmpty()
608 Объявляет — UPrimitiveComponent* Outer = Cast<UPrimitiveComponent>(Slot->GetOuter());
610 Если (!Outer)
612   Возвращает FText::GetEmpty()
615 Объявляет — const int32 DuplicateIndex = GetDuplicateIndex(*Slot);
617 Если (DuplicateIndex != INDEX_NONE)
619   Возвращает FText::Format( LOCTEXT("ElementXCopy", "Element {0} [Duplicate of {1}]"), FText::AsNumber(Slot->GetIndex()), FText::AsNumber(DuplicateIndex) )
626 Возвращает Slot->GetPropertyName(/* Ignore "create new" status */ false)
```

<a id="sym-879562"></a>

## SDMToolBar::GetSlotEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 629 · function

```
bool SDMToolBar::GetSlotEnabled(TWeakPtr<FDMObjectMaterialProperty> InSlotWeak) const
```

AST · строки 629–639

```
631 Объявляет — TSharedPtr<FDMObjectMaterialProperty> Slot = InSlotWeak.Pin();
633 Если (!Slot.IsValid())
635   Возвращает false
638 Возвращает GetDuplicateIndex(*Slot) == INDEX_NONE
```

<a id="sym-879563"></a>

## SDMToolBar::GetSelectedMaterialSlotName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 641 · function

```
FText SDMToolBar::GetSelectedMaterialSlotName() const
```

AST · строки 641–648

```
643 Если (ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex) && ActorMaterialProperties[SelectedMaterialElementIndex].IsValid())
645   Возвращает GetSlotDisplayName(ActorMaterialProperties[SelectedMaterialElementIndex])
647 Возвращает FText::GetEmpty()
```

<a id="sym-879564"></a>

## SDMToolBar::OnMaterialSlotChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 650 · function

```
void SDMToolBar::OnMaterialSlotChanged(TSharedPtr<FDMObjectMaterialProperty> InSelectedSlot,ESelectInfo::Type InSelectInfoType)
```

AST · строки 650–694

```
652 Если (!InSelectedSlot.IsValid())
654   Завершает вызов без значения
657 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
659 Если (!EditorWidget.IsValid())
661   Завершает вызов без значения
664 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = EditorWidget->GetDesignerWidget();
666 Если (!DesignerWidget.IsValid())
668   Завершает вызов без значения
671 Если (GetDuplicateIndex(*InSelectedSlot) != INDEX_NONE)
673   Завершает вызов без значения
676 Объявляет — UDynamicMaterialModelBase* SelectedMaterialModelBase = InSelectedSlot->GetMaterialModelBase();
678 Если (EditorWidget->GetOriginalMaterialModelBase() == SelectedMaterialModelBase)
680   Завершает вызов без значения
683 Если (IsValid(SelectedMaterialModelBase))
685   Вызывает DesignerWidget->OpenObjectMaterialProperty(*InSelectedSlot)
687 Иначе
687   Если (InSelectedSlot->GetOuter())
689     Если (UDynamicMaterialModel* NewModel = UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject(*InSelectedSlot.Get()))
691       Вызывает DesignerWidget->OpenObjectMaterialProperty(*InSelectedSlot)
```

<a id="sym-879565"></a>

## SDMToolBar::IsDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 696 · function

```
bool SDMToolBar::IsDynamicMaterialModel() const
```

AST · строки 696–707

```
698 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
700   Если (UDynamicMaterialModelBase* MaterialModelBase = EditorWidget->GetPreviewMaterialModel())
702     Возвращает MaterialModelBase->IsA<UDynamicMaterialModelDynamic>()
706 Возвращает false
```

<a id="sym-879566"></a>

## SDMToolBar::IsAutoCompileAndApplyOverridden

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 709 · function

```
bool SDMToolBar::IsAutoCompileAndApplyOverridden() const
```

AST · строки 709–717

```
711 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
713   Возвращает Settings->LiveEditMode != EDMLiveEditMode::Disabled
716 Возвращает true
```

<a id="sym-879567"></a>

## SDMToolBar::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 719 · function

```
UDynamicMaterialModelBase * SDMToolBar::GetOriginalMaterialModelBase() const
```

AST · строки 719–727

```
721 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
723   Возвращает EditorWidget->GetOriginalMaterialModelBase()
726 Возвращает nullptr
```

<a id="sym-879568"></a>

## SDMToolBar::GetFollowSelectionBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 729 · function

```
const FSlateBrush * SDMToolBar::GetFollowSelectionBrush() const
```

AST · строки 729–740

```
731 Объявляет — static const FSlateBrush* Unlocked = FAppStyle::Get().GetBrush("Icons.Unlock");
732 Объявляет — static const FSlateBrush* Locked = FAppStyle::Get().GetBrush("Icons.Lock");
734 Если (!SDMMaterialDesigner::IsFollowingSelection())
736   Возвращает Locked
739 Возвращает Unlocked
```

<a id="sym-879569"></a>

## SDMToolBar::GetFollowSelectionColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 742 · function

```
FSlateColor SDMToolBar::GetFollowSelectionColor() const
```

AST · строки 742–754

```
745 Объявляет — static FSlateColor EnabledColor = FSlateColor(EStyleColor::AccentGray);
746 Объявляет — static FSlateColor DisabledColor = FSlateColor(EStyleColor::AccentBlue);
748 Если (SDMMaterialDesigner::IsFollowingSelection())
750   Возвращает EnabledColor
753 Возвращает DisabledColor
```

<a id="sym-879570"></a>

## SDMToolBar::OnFollowSelectionButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 756 · function

```
FReply SDMToolBar::OnFollowSelectionButtonClicked()
```

AST · строки 756–765

```
758 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
760   Записывает в Settings->bFollowSelection значение !Settings->bFollowSelection
761   Вызывает Settings->SaveConfig()
764 Возвращает FReply::Handled()
```

<a id="sym-879571"></a>

## SDMToolBar::OnExportMaterialInstanceButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 767 · function

```
FReply SDMToolBar::OnExportMaterialInstanceButtonClicked()
```

AST · строки 767–800

```
769 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget();
771 Если (!EditorWidget.IsValid())
773   Возвращает FReply::Handled()
776 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = EditorWidget->GetDesignerWidget();
778 Если (!DesignerWidget.IsValid())
780   Возвращает FReply::Handled()
783 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase();
785 Если (!MaterialModelBase)
787   Возвращает FReply::Handled()
790 Объявляет — UDynamicMaterialInstance* NewInstance = UDMMaterialModelFunctionLibrary::ExportMaterial(MaterialModelBase);
792 Если (!NewInstance)
794   Возвращает FReply::Handled()
797 Вызывает DesignerWidget->OpenMaterialInstance(NewInstance)
799 Возвращает FReply::Handled()
```

<a id="sym-879572"></a>

## SDMToolBar::OnBrowseClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 802 · function

```
FReply SDMToolBar::OnBrowseClicked()
```

AST · строки 802–835

```
804 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase();
806 Если (!IsValid(MaterialModelBase))
808   Возвращает FReply::Handled()
811 Объявляет — UObject* Asset = nullptr;
813 Если (MaterialModelBase->IsAsset())
815   Записывает в Asset значение MaterialModelBase
817 Иначе
817   Если (UDynamicMaterialInstance* MaterialInstance = MaterialModelBase->GetDynamicMaterialInstance())
819     Если (MaterialInstance->IsAsset())
821       Записывает в Asset значение MaterialInstance
825 Если (!Asset)
827   Возвращает FReply::Handled()
830 Объявляет — TArray<FAssetData> AssetDataList;
831 Вызывает AssetDataList.Add(Asset)
832 Вызывает GEditor->SyncBrowserToObjects(AssetDataList)
834 Возвращает FReply::Handled()
```

<a id="sym-879573"></a>

## SDMToolBar::OnUseClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 837 · function

```
FReply SDMToolBar::OnUseClicked()
```

AST · строки 837–917

```
839 Если (!ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex))
841   Возвращает FReply::Handled()
844 Объявляет — UDynamicMaterialModelBase* CurrentModelBase = GetOriginalMaterialModelBase();
845 Объявляет — UDMWorldSubsystem* DMSubsystem = nullptr;
847 Если (CurrentModelBase)
849   Объявляет — AActor* Actor = MaterialActorWeak.Get();
851   Если (!IsValid(Actor))
853     Возвращает FReply::Handled()
856   Объявляет — UWorld* World = Actor->GetWorld();
858   Если (!IsValid(World))
860     Возвращает FReply::Handled()
863   Записывает в DMSubsystem значение World->GetSubsystem<UDMWorldSubsystem>()
865   Если (!DMSubsystem)
867     Возвращает FReply::Handled()
871 Объявляет — USelection* Selection = GEditor->GetSelectedObjects();
873 Если (!Selection)
875   Возвращает FReply::Handled()
878 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
880 Объявляет — UDynamicMaterialInstance* SelectedInstance = nullptr;
882 Объявляет — TArray<UDynamicMaterialInstance*> SelectedInstances;
883 Вызывает Selection->GetSelectedObjects(SelectedInstances)
885 Перебор — for (UDynamicMaterialInstance* SelectedInstanceIter : SelectedInstances)
887   Если (!IsValid(SelectedInstanceIter) || !SelectedInstanceIter->IsAsset())
889     Переходит к следующей итерации — continue;
892   Записывает в SelectedInstance значение SelectedInstanceIter
893   Выходит из ближайшего цикла или switch — break;
896 Если (!SelectedInstance)
898   Возвращает FReply::Handled()
901 Объявляет — FDMObjectMaterialProperty& CurrentActorProperty = *ActorMaterialProperties[SelectedMaterialElementIndex];
903 Если (!UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(CurrentActorProperty, SelectedInstance))
905   Возвращает FReply::Handled()
908 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
910   Если (TSharedPtr<SDMMaterialDesigner> DesignerWidget = EditorWidget->GetDesignerWidget())
912     Вызывает DesignerWidget->OpenObjectMaterialProperty(CurrentActorProperty)
916 Возвращает FReply::Handled()
```

<a id="sym-879574"></a>

## SDMToolBar::GetActorName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 919 · function

```
FText SDMToolBar::GetActorName() const
```

AST · строки 919–927

```
921 Если (const AActor* const SlotActor = GetMaterialActor())
923   Возвращает FText::FromString(SlotActor->GetActorLabel())
926 Возвращает FText::GetEmpty()
```

<a id="sym-879575"></a>

## SDMToolBar::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 929 · function

```
TSharedPtr<SDMMaterialEditor> SDMToolBar::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-879576"></a>

## SDMToolBar::GetAssetName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 934 · function

```
FText SDMToolBar::GetAssetName() const
```

AST · строки 934–952

```
936 Если (UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase())
938   Если (UDynamicMaterialInstance* MaterialInstance = MaterialModelBase->GetDynamicMaterialInstance())
940     Если (MaterialInstance->IsAsset())
942       Возвращает FText::FromString(MaterialInstance->GetName())
945   Иначе
945     Если (MaterialModelBase->IsAsset())
947       Возвращает FText::FromString(MaterialModelBase->GetName())
951 Возвращает FText::GetEmpty()
```

<a id="sym-879577"></a>

## SDMToolBar::GetAssetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 954 · function

```
FText SDMToolBar::GetAssetToolTip() const
```

AST · строки 954–972

```
956 Если (UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase())
958   Если (UDynamicMaterialInstance* MaterialInstance = MaterialModelBase->GetDynamicMaterialInstance())
960     Если (MaterialInstance->IsAsset())
962       Возвращает FText::FromString(MaterialInstance->GetPathName())
965   Иначе
965     Если (MaterialModelBase->IsAsset())
967       Возвращает FText::FromString(MaterialModelBase->GetPathName())
971 Возвращает FText::GetEmpty()
```

<a id="sym-879578"></a>

## SDMToolBar::GetSaveIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 974 · function

```
const FSlateBrush * SDMToolBar::GetSaveIcon() const
```

AST · строки 974–985

```
976 Если (UPackage* Package = SDMMaterialEditor::GetSaveablePackage(GetOriginalMaterialModelBase()))
978   Если (Package->IsDirty())
980     Возвращает FAppStyle::Get().GetBrush("Icons.SaveModified")
984 Возвращает FAppStyle::Get().GetBrush("Icons.Save")
```

<a id="sym-879579"></a>

## SDMToolBar::OnSaveClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 987 · function

```
FReply SDMToolBar::OnSaveClicked()
```

AST · строки 987–996

```
989 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
991   Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveOriginalMaterial", "Save Original Material"));
992   Вызывает EditorWidget->SaveOriginal()
995 Возвращает FReply::Handled()
```

<a id="sym-879580"></a>

## SDMToolBar::OnOpenParentClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 998 · function

```
FReply SDMToolBar::OnOpenParentClicked()
```

AST · строки 998–1015

```
1000 Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
1002   Если (TSharedPtr<SDMMaterialDesigner> DesignerWidget = EditorWidget->GetDesignerWidget())
1004     Если (UDynamicMaterialModelDynamic* DynamicMaterialModel = Cast<UDynamicMaterialModelDynamic>(GetOriginalMaterialModelBase()))
1006       Если (UDynamicMaterialModel* ParentModel = DynamicMaterialModel->ResolveMaterialModel())
1008         Вызывает DesignerWidget->OpenMaterialModelBase(ParentModel)
1014 Возвращает FReply::Handled()
```

<a id="sym-879581"></a>

## SDMToolBar::OnConvertToEditableClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1017 · function

```
FReply SDMToolBar::OnConvertToEditableClicked()
```

AST · строки 1017–1115

```
1019 Объявляет — UDynamicMaterialModelDynamic* CurrentModelDynamic = Cast<UDynamicMaterialModelDynamic>(GetOriginalMaterialModelBase());
1021 Если (!CurrentModelDynamic)
1023   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Tried to convert a null or non-dynamic model to editable.")
1024   Возвращает FReply::Handled()
1027 Объявляет — UDynamicMaterialModel* ParentModel = CurrentModelDynamic->GetParentModel();
1029 Если (!ParentModel)
1031   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find parent model.")
1032   Возвращает FReply::Handled()
1035 Объявляет — UDynamicMaterialInstance* OldInstance = CurrentModelDynamic->GetDynamicMaterialInstance();
1037 Объявляет — bool bIsAsset = false;
1039 Если (CurrentModelDynamic->IsAsset())
1041   Записывает в bIsAsset значение true
1043 Иначе
1043   Если (OldInstance)
1045     Если (OldInstance->IsAsset())
1047       Записывает в bIsAsset значение true
1051 Объявляет — UDMWorldSubsystem* DMSubsystem = nullptr;
1052 Объявляет — AActor* Actor = MaterialActorWeak.Get();
1053 Объявляет — TSharedPtr<FDMObjectMaterialProperty> CurrentActorProperty = nullptr;
1055 Если (Actor && ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex) && ActorMaterialProperties[SelectedMaterialElementIndex].IsValid())
1057   Объявляет — UWorld* World = Actor->GetWorld();
1059   Если (IsValid(World))
1061     Записывает в DMSubsystem значение World->GetSubsystem<UDMWorldSubsystem>()
1064   Записывает в CurrentActorProperty значение ActorMaterialProperties[SelectedMaterialElementIndex]
1068 Если (!bIsAsset && !DMSubsystem)
1070   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Cannot create a new asset for embedded instances without an active world subsystem.")
1071   Возвращает FReply::Handled()
1074 Объявляет — UDynamicMaterialInstance* NewInstance = nullptr;
1075 Объявляет — UDynamicMaterialModel* NewModel = nullptr;
1077 Если (OldInstance)
1079   Записывает в NewInstance значение UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial(CurrentModelDynamic)
1081   Если (NewInstance)
1083     Записывает в NewModel значение NewInstance->GetMaterialModel()
1086 Иначе
1088   Записывает в NewModel значение UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel(CurrentModelDynamic)
1091 Если (!NewModel)
1093   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to create new model.")
1094   Возвращает FReply::Handled()
1098 Если (NewInstance && CurrentActorProperty.IsValid())
1101   Вызывает UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(*CurrentActorProperty, NewInstance)
1103 Иначе
1105   Если (TSharedPtr<SDMMaterialEditor> EditorWidget = GetEditorWidget())
1107     Если (TSharedPtr<SDMMaterialDesigner> DesignerWidget = EditorWidget->GetDesignerWidget())
1109       Вызывает DesignerWidget->OpenMaterialModelBase(NewModel)
1114 Возвращает FReply::Handled()
```

<a id="sym-879582"></a>

## SDMToolBar::OnConvertToInstanceClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1117 · function

```
FReply SDMToolBar::OnConvertToInstanceClicked()
```

AST · строки 1117–1198

```
1119 Объявляет — UDynamicMaterialModel* CurrentModel = Cast<UDynamicMaterialModel>(GetOriginalMaterialModelBase());
1121 Если (!CurrentModel)
1123   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Tried to convert a null or dynamic model to an instance.")
1124   Возвращает FReply::Handled()
1127 Объявляет — UDynamicMaterialInstance* OldInstance = CurrentModel->GetDynamicMaterialInstance();
1129 Если (!OldInstance)
1131   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Unable to find material to replace.")
1132   Возвращает FReply::Handled()
1135 Объявляет — bool bIsAsset = false;
1137 Если (CurrentModel->IsAsset())
1139   Записывает в bIsAsset значение true
1141 Иначе
1141   Если (OldInstance)
1143     Если (OldInstance->IsAsset())
1145       Записывает в bIsAsset значение true
1149 Если (!bIsAsset)
1151   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Tried to convert a non-asset material to an instance.")
1152   Возвращает FReply::Handled()
1155 Если (ActorMaterialProperties.IsEmpty() || !ActorMaterialProperties.IsValidIndex(SelectedMaterialElementIndex) || !ActorMaterialProperties[SelectedMaterialElementIndex].IsValid() || !GetMaterialActor())
1160   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Unable to find actor or actor property to insert the new instance.")
1161   Возвращает FReply::Handled()
1164 Объявляет — FDMObjectMaterialProperty& Property = *ActorMaterialProperties[SelectedMaterialElementIndex];
1166 Объявляет — UDynamicMaterialInstanceFactory* InstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
1167 Вызывает check(InstanceFactory)
1169 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(InstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), Property.GetOuter(), NAME_None, RF_Transactional, nullptr, GWarn ));
1178 Если (!NewInstance)
1180   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to create new material.")
1181   Возвращает FReply::Handled()
1184 Если (!UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial(CurrentModel, NewInstance))
1186   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to create new material model instance.")
1187   Возвращает FReply::Handled()
1191 Если (!UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(Property, NewInstance))
1193   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to assign new material to actor.")
1194   Возвращает FReply::Handled()
1197 Возвращает FReply::Handled()
```

<a id="sym-879583"></a>

## SDMToolBar::GenerateSettingsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1200 · function

```
TSharedRef<SWidget> SDMToolBar::GenerateSettingsMenu()
```

AST · строки 1200–1203

```
1202 Возвращает FDMToolBarMenus::MakeEditorLayoutMenu(GetEditorWidget())
```

<a id="sym-879584"></a>

## SDMToolBar::GetAutoCompileVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1205 · function

```
EVisibility SDMToolBar::GetAutoCompileVisibility() const
```

AST · строки 1205–1210

```
1207 Возвращает IsDynamicMaterialModel() || IsAutoCompileAndApplyOverridden() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-879585"></a>

## SDMToolBar::GetAutoCompileColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1212 · function

```
FSlateColor SDMToolBar::GetAutoCompileColor() const
```

AST · строки 1212–1226

```
1214 Объявляет — static FSlateColor EnabledColor = FSlateColor(EStyleColor::AccentBlue);
1215 Объявляет — static FSlateColor DisabledColor = FSlateColor(EStyleColor::AccentGray);
1217 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1219   Если (Settings->bAutomaticallyCompilePreviewMaterial)
1221     Возвращает EnabledColor
1225 Возвращает DisabledColor
```

<a id="sym-879586"></a>

## SDMToolBar::OnAutoCompileClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1228 · function

```
FReply SDMToolBar::OnAutoCompileClicked()
```

AST · строки 1228–1256

```
1230 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1232   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleAutoPreviewCompile", "Toggle Live Preview"));
1233   Вызывает Settings->Modify()
1234   Записывает в Settings->bAutomaticallyCompilePreviewMaterial значение !Settings->bAutomaticallyCompilePreviewMaterial
1235   Вызывает Settings->SaveConfig()
1237   Если (Settings->bAutomaticallyCompilePreviewMaterial)
1239     Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
1241       Если (UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(EditorWidget->GetPreviewMaterialModelBase()))
1243         Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(PreviewMaterialModel))
1245           Если (EditorOnlyData->HasBuildBeenRequested())
1247             Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
1255 Возвращает FReply::Handled()
```

<a id="sym-879587"></a>

## SDMToolBar::GetAutoApplyVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1258 · function

```
EVisibility SDMToolBar::GetAutoApplyVisibility() const
```

AST · строки 1258–1263

```
1260 Возвращает IsDynamicMaterialModel() || IsAutoCompileAndApplyOverridden() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-879588"></a>

## SDMToolBar::GetAutoApplyColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1265 · function

```
FSlateColor SDMToolBar::GetAutoApplyColor() const
```

AST · строки 1265–1279

```
1267 Объявляет — static FSlateColor EnabledColor = FSlateColor(EStyleColor::AccentBlue);
1268 Объявляет — static FSlateColor DisabledColor = FSlateColor(EStyleColor::AccentGray);
1270 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1272   Если (Settings->bAutomaticallyApplyToSourceOnPreviewCompile)
1274     Возвращает EnabledColor
1278 Возвращает DisabledColor
```

<a id="sym-879589"></a>

## SDMToolBar::OnAutoApplyClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1281 · function

```
FReply SDMToolBar::OnAutoApplyClicked()
```

AST · строки 1281–1300

```
1283 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1285   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleAutoApply", "Toggle Auto Apply to Source"));
1286   Вызывает Settings->Modify()
1287   Записывает в Settings->bAutomaticallyApplyToSourceOnPreviewCompile значение !Settings->bAutomaticallyApplyToSourceOnPreviewCompile
1288   Вызывает Settings->SaveConfig()
1290   Если (Settings->bAutomaticallyApplyToSourceOnPreviewCompile)
1292     Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
1294       Вызывает EditorWidget->ApplyToOriginal()
1299 Возвращает FReply::Handled()
```

<a id="sym-879590"></a>

## SDMToolBar::GetLiveEditVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1302 · function

```
EVisibility SDMToolBar::GetLiveEditVisibility() const
```

AST · строки 1302–1307

```
1304 Возвращает IsDynamicMaterialModel() || !IsAutoCompileAndApplyOverridden() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-879591"></a>

## SDMToolBar::GetLiveEditColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1309 · function

```
FSlateColor SDMToolBar::GetLiveEditColor() const
```

AST · строки 1309–1323

```
1311 Объявляет — static FSlateColor EnabledColor = FSlateColor(EStyleColor::AccentBlue);
1312 Объявляет — static FSlateColor DisabledColor = FSlateColor(EStyleColor::AccentGray);
1314 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1316   Если (Settings->LiveEditMode == EDMLiveEditMode::LiveEditOn)
1318     Возвращает EnabledColor
1322 Возвращает DisabledColor
```

<a id="sym-879592"></a>

## SDMToolBar::OnLiveEditClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.cpp, строка 1325 · function

```
FReply SDMToolBar::OnLiveEditClicked()
```

AST · строки 1325–1355

```
1327 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1329   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleLiveEdit", "Toggle Live Edit"));
1330   Вызывает Settings->Modify()
1332   Выбор ветви — switch (Settings->LiveEditMode)
1334     Ветка EDMLiveEditMode::LiveEditOn
1335       Записывает в Settings->LiveEditMode значение EDMLiveEditMode::LiveEditOff
1336       Выходит из ближайшего цикла или switch — break;
1338     Ветка EDMLiveEditMode::LiveEditOff
1339       Записывает в Settings->LiveEditMode значение EDMLiveEditMode::LiveEditOn
1340       Выходит из ближайшего цикла или switch — break;
1343   Вызывает Settings->SaveConfig()
1345   Если (Settings->ShouldAutomaticallyApplyToSourceOnPreviewCompile())
1347     Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
1349       Вызывает EditorWidget->ApplyToOriginal()
1354 Возвращает FReply::Handled()
```

<a id="sym-879593"></a>

## SDMToolBar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 36 · function

```
SDMToolBar::SLATE_BEGIN_ARGS(SDMToolBar)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-879594"></a>

## SDMToolBar::~SDMToolBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 39 · prototype

```
SLATE_END_ARGS () SDMToolBar::~SDMToolBar()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879595"></a>

## SDMToolBar::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 41 · prototype

```
void SDMToolBar::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,const FDMObjectMaterialProperty & InObjectProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879553)

<a id="sym-879596"></a>

## SDMToolBar::GetMaterialActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 43 · function

```
AActor * SDMToolBar::GetMaterialActor() const
```

Возвращает результат MaterialActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает MaterialActorWeak.Get()
```

<a id="sym-879597"></a>

## SDMToolBar::GetActorName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 45 · prototype

```
FText SDMToolBar::GetActorName() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879574)

<a id="sym-879598"></a>

## SDMToolBar::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 47 · prototype

```
TSharedPtr<SDMMaterialEditor> SDMToolBar::GetEditorWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879575)

<a id="sym-879599"></a>

## SDMToolBar::IsDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 67 · prototype

```
bool SDMToolBar::IsDynamicMaterialModel() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879565)

<a id="sym-879600"></a>

## SDMToolBar::IsAutoCompileAndApplyOverridden

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 69 · prototype

```
bool SDMToolBar::IsAutoCompileAndApplyOverridden() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879566)

<a id="sym-879601"></a>

## SDMToolBar::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 71 · prototype

```
UDynamicMaterialModelBase * SDMToolBar::GetOriginalMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879567)

<a id="sym-879602"></a>

## SDMToolBar::CreateToolBarEntries

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 73 · prototype

```
TSharedRef<SWidget> SDMToolBar::CreateToolBarEntries()
```

[Разбор связанной реализации](symbols-0880.md#sym-879554)

<a id="sym-879603"></a>

## SDMToolBar::SetActorPropertySelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 75 · prototype

```
void SDMToolBar::SetActorPropertySelected(const FDMObjectMaterialProperty & InObjectProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879555)

<a id="sym-879604"></a>

## SDMToolBar::GetDuplicateIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 77 · prototype

```
int32 SDMToolBar::GetDuplicateIndex(const FDMObjectMaterialProperty & InObjectProperty) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879560)

<a id="sym-879605"></a>

## SDMToolBar::UpdateButtonVisibilities

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 79 · prototype

```
void SDMToolBar::UpdateButtonVisibilities()
```

[Разбор связанной реализации](symbols-0880.md#sym-879556)

<a id="sym-879606"></a>

## SDMToolBar::CreateToolBarButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 81 · prototype

```
TSharedRef<SWidget> SDMToolBar::CreateToolBarButton(TAttribute<const FSlateBrush * > InImageBrush,const TAttribute<FText> & InTooltipText,FOnClicked InOnClicked)
```

[Разбор связанной реализации](symbols-0880.md#sym-879557)

<a id="sym-879607"></a>

## SDMToolBar::CreateSlotsComboBoxWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 83 · prototype

```
TSharedRef<SWidget> SDMToolBar::CreateSlotsComboBoxWidget()
```

[Разбор связанной реализации](symbols-0880.md#sym-879558)

<a id="sym-879608"></a>

## SDMToolBar::GenerateSelectedMaterialSlotRow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 85 · prototype

```
TSharedRef<SWidget> SDMToolBar::GenerateSelectedMaterialSlotRow(TSharedPtr<FDMObjectMaterialProperty> InSelectedSlot) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879559)

<a id="sym-879609"></a>

## SDMToolBar::GetSlotDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 86 · prototype

```
FText SDMToolBar::GetSlotDisplayName(TWeakPtr<FDMObjectMaterialProperty> InSlotWeak) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879561)

<a id="sym-879610"></a>

## SDMToolBar::GetSlotEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 87 · prototype

```
bool SDMToolBar::GetSlotEnabled(TWeakPtr<FDMObjectMaterialProperty> InSlotWeak) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879562)

<a id="sym-879611"></a>

## SDMToolBar::GetSelectedMaterialSlotName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 88 · prototype

```
FText SDMToolBar::GetSelectedMaterialSlotName() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879563)

<a id="sym-879612"></a>

## SDMToolBar::OnMaterialSlotChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 89 · prototype

```
void SDMToolBar::OnMaterialSlotChanged(TSharedPtr<FDMObjectMaterialProperty> InSelectedSlot,ESelectInfo::Type InSelectInfoType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879564)

<a id="sym-879613"></a>

## SDMToolBar::GetFollowSelectionBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 91 · prototype

```
const FSlateBrush * SDMToolBar::GetFollowSelectionBrush() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879568)

<a id="sym-879614"></a>

## SDMToolBar::GetFollowSelectionColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 92 · prototype

```
FSlateColor SDMToolBar::GetFollowSelectionColor() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879569)

<a id="sym-879615"></a>

## SDMToolBar::OnFollowSelectionButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 93 · prototype

```
FReply SDMToolBar::OnFollowSelectionButtonClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879570)

<a id="sym-879616"></a>

## SDMToolBar::OnExportMaterialInstanceButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 95 · prototype

```
FReply SDMToolBar::OnExportMaterialInstanceButtonClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879571)

<a id="sym-879617"></a>

## SDMToolBar::OnBrowseClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 97 · prototype

```
FReply SDMToolBar::OnBrowseClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879572)

<a id="sym-879618"></a>

## SDMToolBar::OnUseClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 99 · prototype

```
FReply SDMToolBar::OnUseClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879573)

<a id="sym-879619"></a>

## SDMToolBar::GetAssetName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 101 · prototype

```
FText SDMToolBar::GetAssetName() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879576)

<a id="sym-879620"></a>

## SDMToolBar::GetAssetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 103 · prototype

```
FText SDMToolBar::GetAssetToolTip() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879577)

<a id="sym-879621"></a>

## SDMToolBar::GetSaveIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 105 · prototype

```
const FSlateBrush * SDMToolBar::GetSaveIcon() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879578)

<a id="sym-879622"></a>

## SDMToolBar::OnSaveClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 107 · prototype

```
FReply SDMToolBar::OnSaveClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879579)

<a id="sym-879623"></a>

## SDMToolBar::OnOpenParentClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 109 · prototype

```
FReply SDMToolBar::OnOpenParentClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879580)

<a id="sym-879624"></a>

## SDMToolBar::OnConvertToEditableClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 111 · prototype

```
FReply SDMToolBar::OnConvertToEditableClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879581)

<a id="sym-879625"></a>

## SDMToolBar::OnConvertToInstanceClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 113 · prototype

```
FReply SDMToolBar::OnConvertToInstanceClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879582)

<a id="sym-879626"></a>

## SDMToolBar::GenerateSettingsMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 115 · prototype

```
TSharedRef<SWidget> SDMToolBar::GenerateSettingsMenu()
```

[Разбор связанной реализации](symbols-0880.md#sym-879583)

<a id="sym-879627"></a>

## SDMToolBar::GetAutoCompileVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 117 · prototype

```
EVisibility SDMToolBar::GetAutoCompileVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879584)

<a id="sym-879628"></a>

## SDMToolBar::GetAutoCompileColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 118 · prototype

```
FSlateColor SDMToolBar::GetAutoCompileColor() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879585)

<a id="sym-879629"></a>

## SDMToolBar::OnAutoCompileClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 119 · prototype

```
FReply SDMToolBar::OnAutoCompileClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879586)

<a id="sym-879630"></a>

## SDMToolBar::GetAutoApplyVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 121 · prototype

```
EVisibility SDMToolBar::GetAutoApplyVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879587)

<a id="sym-879631"></a>

## SDMToolBar::GetAutoApplyColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 122 · prototype

```
FSlateColor SDMToolBar::GetAutoApplyColor() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879588)

<a id="sym-879632"></a>

## SDMToolBar::OnAutoApplyClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 123 · prototype

```
FReply SDMToolBar::OnAutoApplyClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879589)

<a id="sym-879633"></a>

## SDMToolBar::GetLiveEditVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 125 · prototype

```
EVisibility SDMToolBar::GetLiveEditVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879590)

<a id="sym-879634"></a>

## SDMToolBar::GetLiveEditColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 126 · prototype

```
FSlateColor SDMToolBar::GetLiveEditColor() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879591)

<a id="sym-879635"></a>

## SDMToolBar::OnLiveEditClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SDMToolBar.h, строка 127 · prototype

```
FReply SDMToolBar::OnLiveEditClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879592)

<a id="sym-879636"></a>

## UE::DynamicMaterialEditor::Private::SupportedBlendCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 61 · function

```
const TArray<FDMBlendCategory> & UE::DynamicMaterialEditor::Private::SupportedBlendCategories()
```

Границы Ctags · строки 61–130

```
63 Объявляет — static TArray<FDMBlendCategory> OutBlendCategories;
65 Если (OutBlendCategories.IsEmpty() == false)
67   Возвращает OutBlendCategories
70 Вызывает OutBlendCategories.Append({ { LOCTEXT("BlendNormal", "Normal Blends"), { UDMMaterialStageBlendNormal::StaticClass() } }, { LOCTEXT("BlendDarken", "Darken Blends"), { UDMMaterialStageBlendDarken::StaticClass(), UDMMaterialStageBlendDarkenColor::StaticClass(), UDMMaterialStageBlendMultiply::StaticClass(), UDMMaterialStageBlendColorBurn::StaticClass(), UDMMaterialStageBlendLinearBurn::StaticClass() } }, { LOCTEXT("BlendLighten", "Lighten Blends"), { UDMMaterialStageBlendLighten::StaticClass(), UDMMaterialStageBlendLightenColor::StaticClass(), UDMMaterialStageBlendScreen::StaticClass(), UDMMaterialStageBlendColorDodge::StaticClass(), UDMMaterialStageBlendLinearDodge::StaticClass() } }, { LOCTEXT("BlendContrast", "Contrast Blends"), { UDMMaterialStageBlendOverlay::StaticClass(), UDMMaterialStageBlendSoftLight::StaticClass(), UDMMaterialStageBlendHardLight::StaticClass(), UDMMaterialStageBlendVividLight::StaticClass(), UDMMaterialStageBlendLinearLight::StaticClass(), UDMMaterialStageBlendPinLight::StaticClass(), UDMMaterialStageBlendHardMix::StaticClass() } }, { LOCTEXT("BlendInversion", "Inversion Blends"), { UDMMaterialStageBlendDifference::StaticClass(), UDMMaterialStageBlendExclusion::StaticClass(), UDMMaterialStageBlendSubtract::StaticClass(), UDMMaterialStageBlendDivide::StaticClass() } }, { LOCTEXT("BlendHSL", "HSL Blends"), { UDMMaterialStageBlendColor::StaticClass(), UDMMaterialStageBlendHue::StaticClass(), UDMMaterialStageBlendSaturation::StaticClass(), UDMMaterialStageBlendLuminosity::StaticClass() } } })
129 Возвращает OutBlendCategories
```

<a id="sym-879637"></a>

## UDMSourceBlendModeContextObject::GetBlendModeWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 136 · function

```
TSharedPtr<SDMMaterialLayerBlendMode> UDMSourceBlendModeContextObject::GetBlendModeWidget() const
```

Возвращает результат BlendModeWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает BlendModeWidgetWeak.Pin()
```

<a id="sym-879638"></a>

## UDMSourceBlendModeContextObject::SetBlendModeWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 141 · function

```
void UDMSourceBlendModeContextObject::SetBlendModeWidget(const TSharedPtr<SDMMaterialLayerBlendMode> & InBlendModeWidget)
```

Выполняет присваивание BlendModeWidgetWeak из InBlendModeWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в BlendModeWidgetWeak значение InBlendModeWidget
```

<a id="sym-879639"></a>

## SDMMaterialLayerBlendMode::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 146 · function

```
void SDMMaterialLayerBlendMode::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> InLayerItem)
```

AST · строки 146–185

```
148 Записывает в LayerItemWidgetWeak значение InLayerItem
149 Записывает в SelectedItem значение InArgs._SelectedItem
151 Вызывает SetCanTick(false)
153 Вызывает EnsureBlendMap()
154 Вызывает EnsureMenuRegistered()
156 Объявляет — FName InitialSourceBlendModeName = NAME_None;
158 Если (TSubclassOf<UDMMaterialStageBlend> Blend = SelectedItem.Get())
160   Записывает в InitialSourceBlendModeName значение Blend->GetFName()
163 Объявляет — const FComboBoxStyle& ComboBoxStyle = FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox");
164 Объявляет — const FComboButtonStyle& ComboButtonStyle = ComboBoxStyle.ComboButtonStyle;
165 Объявляет — const FButtonStyle& ButtonStyle = ComboButtonStyle.ButtonStyle;
167 Операция — ChildSlot [ SNew(SComboButton) .ComboButtonStyle(&ComboButtonStyle) .ButtonStyle(&ButtonStyle) .ContentPadding(ComboBoxStyle.ContentPadding) .IsFocusable(true) .IsEnabled(this, &SDMMaterialLayerBlendMode::IsSelectorEnabled) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("SourceBlendMode", "Source Blend Mode")) .OnGetMenuContent(this, &SDMMaterialLayerBlendMode::MakeSourceBlendMenuWidget) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SDMMaterialLayerBlendMode::GetSelectedItemText) ] ]
```

<a id="sym-879640"></a>

## SDMMaterialLayerBlendMode::EnsureBlendMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 187 · function

```
void SDMMaterialLayerBlendMode::EnsureBlendMap()
```

AST · строки 187–212

```
189 Если (SupportedBlendClasses.IsEmpty() == false)
191   Завершает вызов без значения
194 Записывает в SupportedBlendClasses значение UDMMaterialStageBlend::GetAvailableBlends()
196 Перебор — for (const TStrongObjectPtr<UClass>& BlendClass : SupportedBlendClasses)
198   Объявляет — UDMMaterialStageBlend* StageBlendCDO = Cast<UDMMaterialStageBlend>(BlendClass->GetDefaultObject());
200   Если (ensure(IsValid(StageBlendCDO)))
202     Объявляет — const FName BlendClassName = BlendClass->GetFName();
203     Объявляет — const FText BlendClassText = StageBlendCDO->GetDescription();
204     Объявляет — const TSubclassOf<UDMMaterialStageBlend> BlendClassObject = TSubclassOf<UDMMaterialStageBlend>(BlendClass.Get());
206     Если (!BlendClassName.IsNone() && !BlendClassText.IsEmpty())
208       Вызывает BlendMap.Emplace(BlendClassName, {BlendClassText, BlendClassObject})
```

<a id="sym-879641"></a>

## SDMMaterialLayerBlendMode::EnsureMenuRegistered

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 214 · function

```
void SDMMaterialLayerBlendMode::EnsureMenuRegistered()
```

AST · строки 214–237

```
216 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
218 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
220 Если (ToolMenus->IsMenuRegistered(SourceBlendMenuName))
222   Завершает вызов без значения
225 Объявляет — UToolMenu* NewMenu = ToolMenus->RegisterMenu(SourceBlendMenuName, NAME_None, EMultiBoxType::Menu, false);
227 Если (!IsValid(NewMenu))
229   Завершает вызов без значения
232 Записывает в NewMenu->bToolBarForceSmallIcons значение true
233 Записывает в NewMenu->bShouldCloseWindowAfterMenuSelection значение true
234 Записывает в NewMenu->bCloseSelfOnly значение true
236 Вызывает NewMenu->AddDynamicSection("PopulateToolBar", FNewToolMenuDelegate::CreateStatic(&SDMMaterialLayerBlendMode::MakeSourceBlendMenu))
```

<a id="sym-879642"></a>

## SDMMaterialLayerBlendMode::OnGenerateWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 239 · function

```
TSharedRef<SWidget> SDMMaterialLayerBlendMode::OnGenerateWidget(const FName InItem)
```

AST · строки 239–251

```
241 Вызывает EnsureBlendMap()
243 Если (!InItem.IsValid() || !BlendMap.Contains(InItem))
245   Возвращает SNullWidget::NullWidget
248 Возвращает SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(BlendMap[InItem].BlendName)
```

<a id="sym-879643"></a>

## SDMMaterialLayerBlendMode::GetSelectedItemText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 253 · function

```
FText SDMMaterialLayerBlendMode::GetSelectedItemText() const
```

AST · строки 253–266

```
255 Если (TSubclassOf<UDMMaterialStageBlend> Blend = SelectedItem.Get())
257   Объявляет — const FName SelectedName = Blend->GetFName();
259   Если (BlendMap.Contains(SelectedName))
261     Возвращает BlendMap[SelectedName].BlendName
265 Возвращает FText::GetEmpty()
```

<a id="sym-879644"></a>

## SDMMaterialLayerBlendMode::MakeSourceBlendMenuWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 268 · function

```
TSharedRef<SWidget> SDMMaterialLayerBlendMode::MakeSourceBlendMenuWidget()
```

AST · строки 268–276

```
270 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
272 Объявляет — UDMSourceBlendModeContextObject* Context = NewObject<UDMSourceBlendModeContextObject>();
273 Вызывает Context->SetBlendModeWidget(SharedThis(this))
275 Возвращает UToolMenus::Get()->GenerateWidget(SourceBlendMenuName, FToolMenuContext(Context))
```

<a id="sym-879645"></a>

## SDMMaterialLayerBlendMode::OnBlendModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 278 · function

```
void SDMMaterialLayerBlendMode::OnBlendModeSelected(UClass * InBlendClass)
```

AST · строки 278–318

```
280 Записывает в SelectedItem значение InBlendClass
282 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> LayerItemWiget = LayerItemWidgetWeak.Pin();
284 Если (!LayerItemWiget.IsValid())
286   Завершает вызов без значения
289 Объявляет — UDMMaterialLayerObject* Layer = LayerItemWiget->GetLayer();
291 Если (!Layer)
293   Завершает вызов без значения
297 Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base, /* Check Enabled */ true);
299 Если (!BaseStage)
301   Завершает вызов без значения
304 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("SetStageBlendMode", "Set Blend Mode"));
305 Вызывает BaseStage->Modify()
306 Вызывает BaseStage->ChangeSource<UDMMaterialStageBlend>(InBlendClass)
308 Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = LayerItemWidgetWeak.Pin())
310   Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = LayerItem->GetSlotLayerView())
312     Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget())
314       Вызывает SlotEditorWidget->InvalidateSlotSettings()
```

<a id="sym-879646"></a>

## SDMMaterialLayerBlendMode::CanSelectBlendMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 320 · function

```
bool SDMMaterialLayerBlendMode::CanSelectBlendMode(UClass * InBlendClass)
```

AST · строки 320–323

```
322 Возвращает SelectedItem.Get() != InBlendClass
```

<a id="sym-879647"></a>

## SDMMaterialLayerBlendMode::InBlendModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 325 · function

```
bool SDMMaterialLayerBlendMode::InBlendModeSelected(UClass * InBlendClass)
```

AST · строки 325–328

```
327 Возвращает SelectedItem.Get() == InBlendClass
```

<a id="sym-879648"></a>

## SDMMaterialLayerBlendMode::IsSelectorEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 330 · function

```
bool SDMMaterialLayerBlendMode::IsSelectorEnabled() const
```

AST · строки 330–370

```
332 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> LayerItemWidget = LayerItemWidgetWeak.Pin();
334 Если (!LayerItemWidget.IsValid())
336   Возвращает false
339 Объявляет — UDMMaterialLayerObject* Layer = LayerItemWidget->GetLayer();
341 Если (!Layer)
343   Возвращает false
347 Если (!Layer->GetStage(EDMMaterialLayerStage::Base, /* Check Enabled */ true))
349   Возвращает false
352 Если (TSharedPtr<SDMMaterialSlotLayerView> SlotLayerView = LayerItemWidget->GetSlotLayerView())
354   Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotLayerView->GetSlotEditorWidget())
356     Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget())
358       Если (UDynamicMaterialModelBase* ModelBase = EditorWidget->GetOriginalMaterialModelBase())
360         Если (ModelBase->IsA<UDynamicMaterialModel>())
362           Возвращает true
369 Возвращает false
```

<a id="sym-879649"></a>

## SDMMaterialLayerBlendMode::MakeSourceBlendMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 372 · function

```
void SDMMaterialLayerBlendMode::MakeSourceBlendMenu(UToolMenu * InToolMenu)
```

AST · строки 372–475

```
374 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
376 Объявляет — static const TArray<FDMBlendCategory> BlendCategories = SupportedBlendCategories();
378 Если (SupportedBlendClasses.IsEmpty())
380   Завершает вызов без значения
383 Объявляет — UDMSourceBlendModeContextObject* ContextObject = InToolMenu->FindContext<UDMSourceBlendModeContextObject>();
385 Если (!ContextObject)
387   Завершает вызов без значения
390 Объявляет — TSharedPtr<SDMMaterialLayerBlendMode> SourceBlendWidget = ContextObject->GetBlendModeWidget();
392 Если (!SourceBlendWidget.IsValid())
394   Завершает вызов без значения
397 Объявляет — auto AddClassToSection = [&SourceBlendWidget](FToolMenuSection& InSection, const FText& InName, UClass* InBlendClass) { if (!InBlendClass) { return; } if (InBlendClass->GetClassFlags() & EClassFlags::CLASS_Deprecated) { return; } UDMMaterialStageBlend* BlendCDO = InBlendClass->GetDefaultObject<UDMMaterialStageBlend>(); if (!BlendCDO) { return; } InSection.AddMenuEntry( NAME_None, InName, BlendCDO->GetBlendDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::OnBlendModeSelected, InBlendClass), FCanExecuteAction::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::CanSelectBlendMode, InBlendClass), FIsActionChecked::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::InBlendModeSelected, InBlendClass), EUIActionRepeatMode::RepeatDisabled ) ); };
430 Перебор — for (const FDMBlendCategory& BlendCategory : BlendCategories)
432   Объявляет — FToolMenuSection& BlendCategorySection = InToolMenu->AddSection(FName(BlendCategory.Name.ToString()), BlendCategory.Name);
434   Перебор — for (UClass* BlendCategoryClass : BlendCategory.Classes)
436     Если (UDMMaterialStageBlend* BlendCDO = Cast<UDMMaterialStageBlend>(BlendCategoryClass->GetDefaultObject()))
438       Вызывает AddClassToSection(BlendCategorySection, BlendCDO->GetDescription(), BlendCategoryClass)
443 Объявляет — FToolMenuSection& UncategorizedSection = InToolMenu->AddSection(TEXT("OtherBlends"), LOCTEXT("OtherBlends", "Other Blends"));
445 Перебор — for (TStrongObjectPtr<UClass> BlendClass : SupportedBlendClasses)
447   Объявляет — UDMMaterialStageBlend* BlendCDO = Cast<UDMMaterialStageBlend>(BlendClass->GetDefaultObject());
449   Если (!BlendCDO)
451     Переходит к следующей итерации — continue;
454   Объявляет — bool bInBlendCategories = false;
456   Перебор — for (const FDMBlendCategory& BlendCategory : BlendCategories)
458     Перебор — for (UClass* BlendCategoryClass : BlendCategory.Classes)
460       Если (BlendClass.Get() == BlendCategoryClass)
462         Записывает в bInBlendCategories значение true
463         Выходит из ближайшего цикла или switch — break;
468   Если (bInBlendCategories)
470     Переходит к следующей итерации — continue;
473   Вызывает AddClassToSection(UncategorizedSection, BlendCDO->GetDescription(), BlendClass.Get())
```

<a id="sym-879650"></a>

## SDMMaterialLayerBlendMode::MakeSourceBlendMenu::__anoncbf079b60102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.cpp, строка 398 · function

```
SDMMaterialLayerBlendMode::MakeSourceBlendMenu::__anoncbf079b60102(FToolMenuSection& InSection, const FText& InName, UClass* InBlendClass)
```

Лямбда AST · строки 398–428

```
397 Захват лямбды — [&SourceBlendWidget]
399 Если (!InBlendClass)
401   Завершает вызов без значения
404 Если (InBlendClass->GetClassFlags() & EClassFlags::CLASS_Deprecated)
406   Завершает вызов без значения
409 Объявляет — UDMMaterialStageBlend* BlendCDO = InBlendClass->GetDefaultObject<UDMMaterialStageBlend>();
411 Если (!BlendCDO)
413   Завершает вызов без значения
416 Вызывает InSection.AddMenuEntry( NAME_None, InName, BlendCDO->GetBlendDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::OnBlendModeSelected, InBlendClass), FCanExecuteAction::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::CanSelectBlendMode, InBlendClass), FIsActionChecked::CreateSP(SourceBlendWidget.ToSharedRef(), &SDMMaterialLayerBlendMode::InBlendModeSelected, InBlendClass), EUIActionRepeatMode::RepeatDisabled ) )
```

<a id="sym-879651"></a>

## UDMSourceBlendModeContextObject::GetBlendModeWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 30 · prototype

```
TSharedPtr<SDMMaterialLayerBlendMode> UDMSourceBlendModeContextObject::GetBlendModeWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879637)

<a id="sym-879652"></a>

## UDMSourceBlendModeContextObject::SetBlendModeWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 32 · prototype

```
void UDMSourceBlendModeContextObject::SetBlendModeWidget(const TSharedPtr<SDMMaterialLayerBlendMode> & InBlendModeWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879638)

<a id="sym-879653"></a>

## SDMMaterialLayerBlendMode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 47 · function

```
SDMMaterialLayerBlendMode::SLATE_BEGIN_ARGS(SDMMaterialLayerBlendMode)
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-879654"></a>

## SDMMaterialLayerBlendMode::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 49 · prototype

```
SDMMaterialLayerBlendMode::SLATE_ATTRIBUTE(TSubclassOf<UDMMaterialStageBlend>,SelectedItem)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-879655"></a>

## SDMMaterialLayerBlendMode::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 54 · prototype

```
void SDMMaterialLayerBlendMode::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> InLayerItem)
```

[Разбор связанной реализации](symbols-0880.md#sym-879639)

<a id="sym-879656"></a>

## SDMMaterialLayerBlendMode::EnsureBlendMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 60 · prototype

```
void SDMMaterialLayerBlendMode::EnsureBlendMap()
```

[Разбор связанной реализации](symbols-0880.md#sym-879640)

<a id="sym-879657"></a>

## SDMMaterialLayerBlendMode::EnsureMenuRegistered

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 61 · prototype

```
void SDMMaterialLayerBlendMode::EnsureMenuRegistered()
```

[Разбор связанной реализации](symbols-0880.md#sym-879641)

<a id="sym-879658"></a>

## SDMMaterialLayerBlendMode::MakeSourceBlendMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 62 · prototype

```
void SDMMaterialLayerBlendMode::MakeSourceBlendMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0880.md#sym-879649)

<a id="sym-879659"></a>

## SDMMaterialLayerBlendMode::OnGenerateWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 67 · prototype

```
TSharedRef<SWidget> SDMMaterialLayerBlendMode::OnGenerateWidget(const FName InItem)
```

[Разбор связанной реализации](symbols-0880.md#sym-879642)

<a id="sym-879660"></a>

## SDMMaterialLayerBlendMode::GetSelectedItemText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 69 · prototype

```
FText SDMMaterialLayerBlendMode::GetSelectedItemText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879643)

<a id="sym-879661"></a>

## SDMMaterialLayerBlendMode::MakeSourceBlendMenuWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 71 · prototype

```
TSharedRef<SWidget> SDMMaterialLayerBlendMode::MakeSourceBlendMenuWidget()
```

[Разбор связанной реализации](symbols-0880.md#sym-879644)

<a id="sym-879662"></a>

## SDMMaterialLayerBlendMode::OnBlendModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 73 · prototype

```
void SDMMaterialLayerBlendMode::OnBlendModeSelected(UClass * InBlendClass)
```

[Разбор связанной реализации](symbols-0880.md#sym-879645)

<a id="sym-879663"></a>

## SDMMaterialLayerBlendMode::CanSelectBlendMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 74 · prototype

```
bool SDMMaterialLayerBlendMode::CanSelectBlendMode(UClass * InBlendClass)
```

[Разбор связанной реализации](symbols-0880.md#sym-879646)

<a id="sym-879664"></a>

## SDMMaterialLayerBlendMode::InBlendModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 75 · prototype

```
bool SDMMaterialLayerBlendMode::InBlendModeSelected(UClass * InBlendClass)
```

[Разбор связанной реализации](symbols-0880.md#sym-879647)

<a id="sym-879665"></a>

## SDMMaterialLayerBlendMode::IsSelectorEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialLayerBlendMode.h, строка 77 · prototype

```
bool SDMMaterialLayerBlendMode::IsSelectorEnabled() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879648)

<a id="sym-879666"></a>

## SDMMaterialSlotLayerEffectItem::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 19 · function

```
void SDMMaterialSlotLayerEffectItem::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-879667"></a>

## SDMMaterialSlotLayerEffectItem::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 23 · function

```
void SDMMaterialSlotLayerEffectItem::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InMaterialEffect)
```

AST · строки 23–45

```
26 Записывает в EffectViewWeak значение InEffectView
27 Записывает в EffectWeak значение InMaterialEffect
29 Вызывает STableRow<UDMMaterialEffect*>::Construct( STableRow<UDMMaterialEffect*>::FArguments() .Padding(2.0f) .ShowSelection(true) .ToolTipText(GetToolTipText()) .Style(FDynamicMaterialEditorStyle::Get(), "EffectsView.Row") .OnPaintDropIndicator(this, &SDMMaterialSlotLayerEffectItem::OnEffectItemPaintDropIndicator) .OnCanAcceptDrop(this, &SDMMaterialSlotLayerEffectItem::OnEffectItemCanAcceptDrop) .OnDragDetected(this, &SDMMaterialSlotLayerEffectItem::OnEffectItemDragDetected) .OnAcceptDrop(this, &SDMMaterialSlotLayerEffectItem::OnEffectItemAcceptDrop) , InEffectView )
42 Вызывает SetContent(CreateMainContent())
44 Вызывает SetCursor(EMouseCursor::GrabHand)
```

<a id="sym-879668"></a>

## SDMMaterialSlotLayerEffectItem::GetEffectView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 47 · function

```
TSharedPtr<SDMMaterialSlotLayerEffectView> SDMMaterialSlotLayerEffectItem::GetEffectView() const
```

Возвращает результат EffectViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает EffectViewWeak.Pin()
```

<a id="sym-879669"></a>

## SDMMaterialSlotLayerEffectItem::GetMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 52 · function

```
UDMMaterialEffect * SDMMaterialSlotLayerEffectItem::GetMaterialEffect() const
```

Возвращает результат EffectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает EffectWeak.Get()
```

<a id="sym-879670"></a>

## SDMMaterialSlotLayerEffectItem::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 57 · function

```
FCursorReply SDMMaterialSlotLayerEffectItem::OnCursorQuery(const FGeometry & InMyGeometry,const FPointerEvent & InCursorEvent) const
```

AST · строки 57–65

```
59 Если (InCursorEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
61   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
64 Возвращает STableRow<UDMMaterialEffect*>::OnCursorQuery(InMyGeometry, InCursorEvent)
```

<a id="sym-879671"></a>

## SDMMaterialSlotLayerEffectItem::OnLayerBypassButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 67 · function

```
FReply SDMMaterialSlotLayerEffectItem::OnLayerBypassButtonClick()
```

AST · строки 67–77

```
69 Если (UDMMaterialEffect* MaterialEffect = GetMaterialEffect())
71   Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("ToggleEffectEnabled", "Toggle Effect"));
72   Вызывает MaterialEffect->Modify()
73   Вызывает MaterialEffect->SetEnabled(!MaterialEffect->IsEnabled())
76 Возвращает FReply::Handled()
```

<a id="sym-879672"></a>

## SDMMaterialSlotLayerEffectItem::CreateMainContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 79 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateMainContent()
```

AST · строки 79–121

```
81 Объявляет — constexpr float HorizontalSpacing = 2.f;
82 Объявляет — constexpr float HorizontalSpacingEnd = 3.f;
83 Объявляет — constexpr float VerticalSpacing = 2.f;
85 Возвращает SNew(SHorizontalBox) .ToolTipText(GetToolTipText()) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalSpacingEnd, VerticalSpacing, HorizontalSpacingEnd, VerticalSpacing) [ CreateLayerBypassButton() ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(HorizontalSpacing, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "SmallFont") .Text(GetLayerHeaderText()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(HorizontalSpacing, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ CreateBrowseToEffectButton() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(HorizontalSpacingEnd, VerticalSpacing, HorizontalSpacingEnd, VerticalSpacing) [ CreateLayerRemoveButton() ]
```

<a id="sym-879673"></a>

## SDMMaterialSlotLayerEffectItem::CreateLayerBypassButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 123 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateLayerBypassButton()
```

AST · строки 123–137

```
125 Возвращает SNew(SButton) .ContentPadding(FMargin(2.0f, 2.f)) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("LayerBypassTooltip", "Toggle the bypassing of this layer.")) .Cursor(EMouseCursor::Default) .IsEnabled(CanModifyMaterialModel()) .OnClicked(this, &SDMMaterialSlotLayerEffectItem::OnLayerBypassButtonClick) [ SNew(SImage) .Image(this, &SDMMaterialSlotLayerEffectItem::GetLayerBypassButtonImage) .DesiredSizeOverride(FVector2D(12.0f)) ]
```

<a id="sym-879674"></a>

## SDMMaterialSlotLayerEffectItem::CreateLayerRemoveButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 139 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateLayerRemoveButton()
```

AST · строки 139–153

```
141 Возвращает SNew(SButton) .ContentPadding(FMargin(2.0f, 2.f)) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("RemoveEffectTooltip", "Remove Effect")) .Cursor(EMouseCursor::Default) .IsEnabled(CanModifyMaterialModel()) .OnClicked(this, &SDMMaterialSlotLayerEffectItem::OnLayerRemoveButtonClick) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(12.0f)) ]
```

<a id="sym-879675"></a>

## SDMMaterialSlotLayerEffectItem::CreateBrowseToEffectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 155 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateBrowseToEffectButton()
```

AST · строки 155–169

```
157 Возвращает SNew(SButton) .Visibility(!!GetEffectAsset() ? EVisibility::Visible : EVisibility::Collapsed) .ContentPadding(FMargin(2.0f, 2.f)) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("BrowseToEffectTooltip", "Browse to Effect in Content Browser")) .Cursor(EMouseCursor::Default) .OnClicked(this, &SDMMaterialSlotLayerEffectItem::OnBrowseToEffectButtonClick) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SystemWideCommands.FindInContentBrowser")) .DesiredSizeOverride(FVector2D(12.0f)) ]
```

<a id="sym-879676"></a>

## SDMMaterialSlotLayerEffectItem::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 171 · function

```
FText SDMMaterialSlotLayerEffectItem::GetToolTipText() const
```

AST · строки 171–179

```
173 Если (UDMMaterialEffect* MaterialEffect = GetMaterialEffect())
175   Возвращает MaterialEffect->GetEffectDescription()
178 Возвращает FText::GetEmpty()
```

<a id="sym-879677"></a>

## SDMMaterialSlotLayerEffectItem::GetLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 181 · function

```
FText SDMMaterialSlotLayerEffectItem::GetLayerHeaderText() const
```

AST · строки 181–189

```
183 Если (UDMMaterialEffect* MaterialEffect = GetMaterialEffect())
185   Возвращает MaterialEffect->GetEffectName()
188 Возвращает FText::GetEmpty()
```

<a id="sym-879678"></a>

## SDMMaterialSlotLayerEffectItem::CanModifyMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 191 · function

```
bool SDMMaterialSlotLayerEffectItem::CanModifyMaterialModel() const
```

AST · строки 191–214

```
193 Если (TSharedPtr<SDMMaterialSlotLayerEffectView> EffectView = GetEffectView())
195   Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = EffectView->GetLayerItem())
197     Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = LayerItem->GetSlotLayerView())
199       Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget())
201         Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget())
203           Если (UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase())
205             Возвращает PreviewMaterialModelBase->IsA<UDynamicMaterialModel>()
213 Возвращает false
```

<a id="sym-879679"></a>

## SDMMaterialSlotLayerEffectItem::GetLayerBypassButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 216 · function

```
const FSlateBrush * SDMMaterialSlotLayerEffectItem::GetLayerBypassButtonImage() const
```

AST · строки 216–230

```
218 Объявляет — static const FSlateIcon VisibleIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Visible");
219 Объявляет — static const FSlateIcon InvisibleIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Hidden");
221 Если (UDMMaterialEffect* MaterialEffect = GetMaterialEffect())
223   Если (MaterialEffect->IsEnabled())
225     Возвращает VisibleIcon.GetIcon()
229 Возвращает InvisibleIcon.GetIcon()
```

<a id="sym-879680"></a>

## SDMMaterialSlotLayerEffectItem::OnLayerRemoveButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 232 · function

```
FReply SDMMaterialSlotLayerEffectItem::OnLayerRemoveButtonClick()
```

AST · строки 232–245

```
234 Если (UDMMaterialEffect* MaterialEffect = GetMaterialEffect())
236   Если (UDMMaterialEffectStack* EffectStack = MaterialEffect->GetEffectStack())
238     Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("RemoveEffect", "Remove Effect"));
239     Вызывает EffectStack->Modify()
240     Вызывает EffectStack->RemoveEffect(MaterialEffect)
244 Возвращает FReply::Handled()
```

<a id="sym-879681"></a>

## SDMMaterialSlotLayerEffectItem::OnBrowseToEffectButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 247 · function

```
FReply SDMMaterialSlotLayerEffectItem::OnBrowseToEffectButtonClick()
```

AST · строки 247–256

```
249 Если (UObject* Asset = GetEffectAsset())
251   Объявляет — TArray<UObject*> Assets = {Asset};
252   Вызывает GEditor->SyncBrowserToObjects(Assets)
255 Возвращает FReply::Handled()
```

<a id="sym-879682"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemPaintDropIndicator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 258 · function

```
int32 SDMMaterialSlotLayerEffectItem::OnEffectItemPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 258–279

```
262 Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InItemDropZone);
263 Объявляет — static float OffsetX = 10.0f;
264 Объявляет — FVector2D Offset(OffsetX * GetIndentLevel(), 0.0f);
266 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId++, InAllottedGeometry.ToPaintGeometry( FVector2D(InAllottedGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset) ), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
278 Возвращает InLayerId
```

<a id="sym-879683"></a>

## SDMMaterialSlotLayerEffectItem::GetEffectAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 281 · function

```
UObject * SDMMaterialSlotLayerEffectItem::GetEffectAsset() const
```

AST · строки 281–298

```
283 Если (GEditor)
285   Если (UDMMaterialEffect* Effect = GetMaterialEffect())
287     Если (UObject* Asset = Effect->GetAsset())
289       Если (Asset->IsAsset())
291         Возвращает Asset
297 Возвращает nullptr
```

<a id="sym-879684"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemCanAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 300 · function

```
TOptional<EItemDropZone> SDMMaterialSlotLayerEffectItem::OnEffectItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UDMMaterialEffect * InMaterialEffect) const
```

AST · строки 300–314

```
303 Если (IsValid(InMaterialEffect))
305   Объявляет — TSharedPtr<FDMLayerEffectsDragDropOperation> DragDropOperation = InDragDropEvent.GetOperationAs<FDMLayerEffectsDragDropOperation>();
307   Если (DragDropOperation.IsValid())
309     Возвращает InDropZone
313 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-879685"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 316 · function

```
FReply SDMMaterialSlotLayerEffectItem::OnEffectItemDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 316–323

```
318 Объявляет — const bool bShouldDuplicate = InMouseEvent.IsAltDown();
320 Объявляет — TSharedRef<FDMLayerEffectsDragDropOperation> DragDropOperation = MakeShared<FDMLayerEffectsDragDropOperation>(SharedThis(this), bShouldDuplicate);
322 Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
```

<a id="sym-879686"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.cpp, строка 325 · function

```
FReply SDMMaterialSlotLayerEffectItem::OnEffectItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UDMMaterialEffect * InMaterialEffect)
```

AST · строки 325–394

```
328 Если (!IsValid(InMaterialEffect))
330   Возвращает FReply::Handled()
333 Объявляет — UDMMaterialEffectStack* MaterialEffectStack = InMaterialEffect->GetEffectStack();
335 Если (!MaterialEffectStack)
337   Возвращает FReply::Handled()
340 Объявляет — TSharedPtr<FDMLayerEffectsDragDropOperation> DragDropOperation = InDragDropEvent.GetOperationAs<FDMLayerEffectsDragDropOperation>();
342 Если (!DragDropOperation.IsValid())
344   Возвращает FReply::Handled()
347 Объявляет — TSharedPtr<SDMMaterialSlotLayerEffectItem> DraggedWidget = DragDropOperation->GetLayerItemWidget();
349 Если (!DraggedWidget.IsValid())
351   Возвращает FReply::Handled()
354 Объявляет — UDMMaterialEffect* DraggedMaterialEffect = DraggedWidget->GetMaterialEffect();
356 Если (!IsValid(DraggedMaterialEffect) || DraggedMaterialEffect == InMaterialEffect)
358   Возвращает FReply::Handled()
361 Объявляет — UDMMaterialEffectStack* DraggedMaterialEffectStack = DraggedMaterialEffect->GetEffectStack();
363 Если (!IsValid(DraggedMaterialEffectStack) || DraggedMaterialEffectStack != MaterialEffectStack)
365   Возвращает FReply::Handled()
368 Объявляет — const int32 MaterialEffectIndex = InMaterialEffect->FindIndex();
370 Если (MaterialEffectIndex == INDEX_NONE)
372   Возвращает FReply::Handled()
375 Объявляет — const int32 DraggedMaterialEffectIndex = DraggedMaterialEffect->FindIndex();
377 Если (DraggedMaterialEffectIndex == INDEX_NONE)
379   Возвращает FReply::Handled()
382 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("MoveEffect", "Move Effect"));
384 Если (InDropZone == EItemDropZone::AboveItem)
386   Вызывает MaterialEffectStack->MoveEffect(DraggedMaterialEffect, MaterialEffectIndex)
388 Иначе
390   Вызывает MaterialEffectStack->MoveEffect(DraggedMaterialEffect, MaterialEffectIndex + 1)
393 Возвращает FReply::Handled()
```

<a id="sym-879687"></a>

## SDMMaterialSlotLayerEffectItem::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 17 · function

```
SDMMaterialSlotLayerEffectItem::SLATE_DECLARE_WIDGET(SDMMaterialSlotLayerEffectItem,STableRow<UDMMaterialEffect * >)
```

Границы Ctags · строки 17–19

```
19 Пустое тело функции.
```

<a id="sym-879688"></a>

## SDMMaterialSlotLayerEffectItem::~SDMMaterialSlotLayerEffectItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 23 · prototype

```
SDMMaterialSlotLayerEffectItem::~SDMMaterialSlotLayerEffectItem()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879689"></a>

## SDMMaterialSlotLayerEffectItem::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 25 · prototype

```
void SDMMaterialSlotLayerEffectItem::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InMaterialEffect)
```

[Разбор связанной реализации](symbols-0880.md#sym-879667)

<a id="sym-879690"></a>

## SDMMaterialSlotLayerEffectItem::GetEffectView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 27 · prototype

```
TSharedPtr<SDMMaterialSlotLayerEffectView> SDMMaterialSlotLayerEffectItem::GetEffectView() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879668)

<a id="sym-879691"></a>

## SDMMaterialSlotLayerEffectItem::GetMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 29 · prototype

```
UDMMaterialEffect * SDMMaterialSlotLayerEffectItem::GetMaterialEffect() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879669)

<a id="sym-879692"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemPaintDropIndicator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 35 · prototype

```
int32 SDMMaterialSlotLayerEffectItem::OnEffectItemPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879682)

<a id="sym-879693"></a>

## SDMMaterialSlotLayerEffectItem::GetEffectAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 39 · prototype

```
UObject * SDMMaterialSlotLayerEffectItem::GetEffectAsset() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879683)

<a id="sym-879694"></a>

## SDMMaterialSlotLayerEffectItem::CreateMainContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 42 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateMainContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879672)

Комментарий исходника

```
Slots
```

<a id="sym-879695"></a>

## SDMMaterialSlotLayerEffectItem::CreateLayerBypassButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 44 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateLayerBypassButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879673)

<a id="sym-879696"></a>

## SDMMaterialSlotLayerEffectItem::CreateLayerRemoveButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 46 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateLayerRemoveButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879674)

<a id="sym-879697"></a>

## SDMMaterialSlotLayerEffectItem::CreateBrowseToEffectButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 48 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerEffectItem::CreateBrowseToEffectButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879675)

<a id="sym-879698"></a>

## SDMMaterialSlotLayerEffectItem::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 50 · prototype

```
FText SDMMaterialSlotLayerEffectItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879676)

<a id="sym-879699"></a>

## SDMMaterialSlotLayerEffectItem::GetLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 52 · prototype

```
FText SDMMaterialSlotLayerEffectItem::GetLayerHeaderText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879677)

<a id="sym-879700"></a>

## SDMMaterialSlotLayerEffectItem::CanModifyMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 54 · prototype

```
bool SDMMaterialSlotLayerEffectItem::CanModifyMaterialModel() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879678)

<a id="sym-879701"></a>

## SDMMaterialSlotLayerEffectItem::GetLayerBypassButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 56 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerEffectItem::GetLayerBypassButtonImage() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879679)

<a id="sym-879702"></a>

## SDMMaterialSlotLayerEffectItem::OnLayerRemoveButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 58 · prototype

```
FReply SDMMaterialSlotLayerEffectItem::OnLayerRemoveButtonClick()
```

[Разбор связанной реализации](symbols-0880.md#sym-879680)

<a id="sym-879703"></a>

## SDMMaterialSlotLayerEffectItem::OnBrowseToEffectButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 60 · prototype

```
FReply SDMMaterialSlotLayerEffectItem::OnBrowseToEffectButtonClick()
```

[Разбор связанной реализации](symbols-0880.md#sym-879681)

<a id="sym-879704"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemCanAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 63 · prototype

```
TOptional<EItemDropZone> SDMMaterialSlotLayerEffectItem::OnEffectItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UDMMaterialEffect * InMaterialEffect) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879684)

Комментарий исходника

```
Drag and Drop
```

<a id="sym-879705"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 66 · prototype

```
FReply SDMMaterialSlotLayerEffectItem::OnEffectItemDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879685)

<a id="sym-879706"></a>

## SDMMaterialSlotLayerEffectItem::OnEffectItemAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 68 · prototype

```
FReply SDMMaterialSlotLayerEffectItem::OnEffectItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UDMMaterialEffect * InMaterialEffect)
```

[Разбор связанной реализации](symbols-0880.md#sym-879686)

<a id="sym-879707"></a>

## SDMMaterialSlotLayerEffectItem::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 72 · prototype

```
FCursorReply SDMMaterialSlotLayerEffectItem::OnCursorQuery(const FGeometry & InMyGeometry,const FPointerEvent & InCursorEvent) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879670)

Комментарий исходника

```
Events
```

<a id="sym-879708"></a>

## SDMMaterialSlotLayerEffectItem::OnLayerBypassButtonClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectItem.h, строка 74 · prototype

```
FReply SDMMaterialSlotLayerEffectItem::OnLayerBypassButtonClick()
```

[Разбор связанной реализации](symbols-0880.md#sym-879671)

<a id="sym-879709"></a>

## SDMMaterialSlotLayerEffectView::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 19 · function

```
void SDMMaterialSlotLayerEffectView::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-879710"></a>

## SDMMaterialSlotLayerEffectView::~SDMMaterialSlotLayerEffectView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 23 · function

```
SDMMaterialSlotLayerEffectView::~SDMMaterialSlotLayerEffectView()
```

AST · строки 23–54

```
25 Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = LayerItemWeak.Pin())
27   Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = LayerItem->GetSlotLayerView())
29     Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget())
31       Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget())
33         Вызывает EditorWidget->GetOnEditedComponentChanged().AddSP(this, &SDMMaterialSlotLayerEffectView::OnEditedComponentChanged)
39 Если (!FDynamicMaterialModule::AreUObjectsSafe())
41   Завершает вызов без значения
44 Если (TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = LayerItemWeak.Pin())
46   Если (UDMMaterialLayerObject* Layer = LayerItem->GetLayer())
48     Если (UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack())
50       Вызывает EffectStack->GetOnUpdate().RemoveAll(this)
```

<a id="sym-879711"></a>

## SDMMaterialSlotLayerEffectView::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 56 · function

```
void SDMMaterialSlotLayerEffectView::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem)
```

AST · строки 56–93

```
58 Записывает в LayerItemWeak значение InLayerItem
60 Вызывает SListView::Construct(SListView::FArguments() .ListItemsSource(&Effects) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .EnableAnimatedScrolling(false) .ScrollbarVisibility(EVisibility::Collapsed) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .OnGenerateRow(this, &SDMMaterialSlotLayerEffectView::OnGenerateEffectItemWidget) .OnSelectionChanged(this, &SDMMaterialSlotLayerEffectView::OnEffectItemSelectionChanged) .OnContextMenuOpening(this, &SDMMaterialSlotLayerEffectView::CreateEffectItemContextMenu) )
72 Вызывает RegenerateItems()
73 Вызывает RequestListRefresh()
75 Если (UDMMaterialLayerObject* Layer = InLayerItem->GetLayer())
77   Если (UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack())
79     Вызывает EffectStack->GetOnUpdate().AddSP(this, &SDMMaterialSlotLayerEffectView::OnEffectStackUpdate)
83 Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = InLayerItem->GetSlotLayerView())
85   Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget())
87     Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget())
89       Вызывает EditorWidget->GetOnEditedComponentChanged().AddSP(this, &SDMMaterialSlotLayerEffectView::OnEditedComponentChanged)
```

<a id="sym-879712"></a>

## SDMMaterialSlotLayerEffectView::GetLayerItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 95 · function

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerEffectView::GetLayerItem() const
```

Возвращает результат LayerItemWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает LayerItemWeak.Pin()
```

<a id="sym-879713"></a>

## SDMMaterialSlotLayerEffectView::GetSelectedEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 100 · function

```
UDMMaterialEffect * SDMMaterialSlotLayerEffectView::GetSelectedEffect() const
```

AST · строки 100–110

```
102 Объявляет — TArray<UDMMaterialEffect*> SelectedEffects = GetSelectedItems();
104 Если (!SelectedEffects.IsEmpty())
106   Возвращает SelectedEffects[0]
109 Возвращает nullptr
```

<a id="sym-879714"></a>

## SDMMaterialSlotLayerEffectView::SetSelectedEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 112 · function

```
void SDMMaterialSlotLayerEffectView::SetSelectedEffect(UDMMaterialEffect * InEffect)
```

AST · строки 112–116

```
114 Вызывает ClearSelection()
115 Вызывает SetItemSelection(InEffect, /* Selected */ true)
```

<a id="sym-879715"></a>

## SDMMaterialSlotLayerEffectView::GetWidgetForEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 118 · function

```
TSharedPtr<SDMMaterialSlotLayerEffectItem> SDMMaterialSlotLayerEffectView::GetWidgetForEffect(UDMMaterialEffect * InEffect) const
```

AST · строки 118–121

```
120 Возвращает StaticCastSharedPtr<SDMMaterialSlotLayerEffectItem>(WidgetFromItem(InEffect))
```

<a id="sym-879716"></a>

## SDMMaterialSlotLayerEffectView::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 123 · function

```
void SDMMaterialSlotLayerEffectView::PostUndo(bool bSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает OnUndo()
```

<a id="sym-879717"></a>

## SDMMaterialSlotLayerEffectView::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 128 · function

```
void SDMMaterialSlotLayerEffectView::PostRedo(bool bSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает OnUndo()
```

<a id="sym-879718"></a>

## SDMMaterialSlotLayerEffectView::RegenerateItems

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 133 · function

```
void SDMMaterialSlotLayerEffectView::RegenerateItems()
```

AST · строки 133–157

```
135 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = LayerItemWeak.Pin();
137 Если (!LayerItem.IsValid())
139   Завершает вызов без значения
142 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
144 Если (!Layer)
146   Завершает вызов без значения
149 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
151 Если (!EffectStack)
153   Завершает вызов без значения
156 Записывает в Effects значение EffectStack->GetEffects()
```

<a id="sym-879719"></a>

## SDMMaterialSlotLayerEffectView::OnGenerateEffectItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 159 · function

```
TSharedRef<ITableRow> SDMMaterialSlotLayerEffectView::OnGenerateEffectItemWidget(UDMMaterialEffect * InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 159–168

```
161 Объявляет — TSharedRef<SDMMaterialSlotLayerEffectItem> LayerItem = SNew( SDMMaterialSlotLayerEffectItem, StaticCastSharedRef<SDMMaterialSlotLayerEffectView>(InOwnerTable), InItem );
167 Возвращает LayerItem
```

<a id="sym-879720"></a>

## SDMMaterialSlotLayerEffectView::OnEffectItemSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 170 · function

```
void SDMMaterialSlotLayerEffectView::OnEffectItemSelectionChanged(UDMMaterialEffect * InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 170–220

```
172 Если (!IsValid(InSelectedItem))
174   Завершает вызов без значения
177 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> LayerItem = LayerItemWeak.Pin();
179 Если (!LayerItem.IsValid())
181   Завершает вызов без значения
184 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> LayerView = LayerItem->GetSlotLayerView();
186 Если (!LayerView.IsValid())
188   Завершает вызов без значения
191 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
193 Если (!Layer)
195   Завершает вызов без значения
198 Объявляет — UDMMaterialEffectStack* MaterialEffectStack = InSelectedItem->GetEffectStack();
200 Если (!MaterialEffectStack)
202   Завершает вызов без значения
205 Если (Layer != MaterialEffectStack->GetLayer())
207   Завершает вызов без значения
210 Вызывает LayerView->SetSelectedLayer(Layer)
212 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget();
214 Если (!SlotEditorWidget.IsValid())
216   Завершает вызов без значения
219 Вызывает SlotEditorWidget->TriggerEffectSelectionChange(SharedThis(this), InSelectedItem)
```

<a id="sym-879721"></a>

## SDMMaterialSlotLayerEffectView::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 222 · function

```
void SDMMaterialSlotLayerEffectView::OnUndo()
```

AST · строки 222–226

```
224 Вызывает RegenerateItems()
225 Вызывает RequestListRefresh()
```

<a id="sym-879722"></a>

## SDMMaterialSlotLayerEffectView::OnEffectStackUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 228 · function

```
void SDMMaterialSlotLayerEffectView::OnEffectStackUpdate(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 228–235

```
230 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
232   Вызывает RegenerateItems()
233   Вызывает RequestListRefresh()
```

<a id="sym-879723"></a>

## SDMMaterialSlotLayerEffectView::CreateEffectItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 237 · function

```
TSharedPtr<SWidget> SDMMaterialSlotLayerEffectView::CreateEffectItemContextMenu()
```

AST · строки 237–240

```
239 Возвращает SNullWidget::NullWidget
```

<a id="sym-879724"></a>

## SDMMaterialSlotLayerEffectView::OnEditedComponentChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.cpp, строка 242 · function

```
void SDMMaterialSlotLayerEffectView::OnEditedComponentChanged(const TSharedRef<SDMMaterialComponentEditor> & InComponentEditor,UDMMaterialComponent * InComponent)
```

AST · строки 242–254

```
245 Объявляет — UDMMaterialEffect* SelectedEffect = GetSelectedEffect();
246 Объявляет — UDMMaterialEffect* MaterialEffect = Cast<UDMMaterialEffect>(InComponent);
248 Если (SelectedEffect == MaterialEffect)
250   Завершает вызов без значения
253 Вызывает SetSelectedEffect(MaterialEffect)
```

<a id="sym-879725"></a>

## SDMMaterialSlotLayerEffectView::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 19 · function

```
SDMMaterialSlotLayerEffectView::SLATE_DECLARE_WIDGET(SDMMaterialSlotLayerEffectView,SListView<UDMMaterialEffect * >)
```

Границы Ctags · строки 19–21

```
21 Пустое тело функции.
```

<a id="sym-879726"></a>

## SDMMaterialSlotLayerEffectView::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 27 · prototype

```
void SDMMaterialSlotLayerEffectView::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem)
```

[Разбор связанной реализации](symbols-0880.md#sym-879711)

<a id="sym-879727"></a>

## SDMMaterialSlotLayerEffectView::GetLayerItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 29 · prototype

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerEffectView::GetLayerItem() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879712)

<a id="sym-879728"></a>

## SDMMaterialSlotLayerEffectView::GetSelectedEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 31 · prototype

```
UDMMaterialEffect * SDMMaterialSlotLayerEffectView::GetSelectedEffect() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879713)

<a id="sym-879729"></a>

## SDMMaterialSlotLayerEffectView::SetSelectedEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 33 · prototype

```
void SDMMaterialSlotLayerEffectView::SetSelectedEffect(UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0880.md#sym-879714)

<a id="sym-879730"></a>

## SDMMaterialSlotLayerEffectView::GetWidgetForEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 35 · prototype

```
TSharedPtr<SDMMaterialSlotLayerEffectItem> SDMMaterialSlotLayerEffectView::GetWidgetForEffect(UDMMaterialEffect * InEffect) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879715)

<a id="sym-879731"></a>

## SDMMaterialSlotLayerEffectView::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 38 · prototype

```
void SDMMaterialSlotLayerEffectView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0880.md#sym-879716)

Комментарий исходника

```
~ Begin FUndoClient
```

<a id="sym-879732"></a>

## SDMMaterialSlotLayerEffectView::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 39 · prototype

```
void SDMMaterialSlotLayerEffectView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0880.md#sym-879717)

<a id="sym-879733"></a>

## SDMMaterialSlotLayerEffectView::RegenerateItems

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 47 · prototype

```
void SDMMaterialSlotLayerEffectView::RegenerateItems()
```

[Разбор связанной реализации](symbols-0880.md#sym-879718)

Комментарий исходника

```
List
```

<a id="sym-879734"></a>

## SDMMaterialSlotLayerEffectView::OnGenerateEffectItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 49 · prototype

```
TSharedRef<ITableRow> SDMMaterialSlotLayerEffectView::OnGenerateEffectItemWidget(UDMMaterialEffect * InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0880.md#sym-879719)

<a id="sym-879735"></a>

## SDMMaterialSlotLayerEffectView::OnEffectItemSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 51 · prototype

```
void SDMMaterialSlotLayerEffectView::OnEffectItemSelectionChanged(UDMMaterialEffect * InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0880.md#sym-879720)

<a id="sym-879736"></a>

## SDMMaterialSlotLayerEffectView::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 54 · prototype

```
void SDMMaterialSlotLayerEffectView::OnUndo()
```

[Разбор связанной реализации](symbols-0880.md#sym-879721)

Комментарий исходника

```
Events
```

<a id="sym-879737"></a>

## SDMMaterialSlotLayerEffectView::OnEffectStackUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 56 · prototype

```
void SDMMaterialSlotLayerEffectView::OnEffectStackUpdate(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879722)

<a id="sym-879738"></a>

## SDMMaterialSlotLayerEffectView::CreateEffectItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 58 · prototype

```
TSharedPtr<SWidget> SDMMaterialSlotLayerEffectView::CreateEffectItemContextMenu()
```

[Разбор связанной реализации](symbols-0880.md#sym-879723)

<a id="sym-879739"></a>

## SDMMaterialSlotLayerEffectView::OnEditedComponentChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerEffectView.h, строка 60 · prototype

```
void SDMMaterialSlotLayerEffectView::OnEditedComponentChanged(const TSharedRef<SDMMaterialComponentEditor> & InComponentEditor,UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879724)

<a id="sym-879740"></a>

## SDMMaterialSlotLayerItem::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 42 · function

```
void SDMMaterialSlotLayerItem::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-879741"></a>

## SDMMaterialSlotLayerItem::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 46 · function

```
void SDMMaterialSlotLayerItem::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerView> & InLayerView,const TSharedPtr<FDMMaterialLayerReference> & InLayerReferenceItem)
```

AST · строки 46–78

```
49 Записывает в LayerViewWeak значение InLayerView
50 Записывает в LayerItem значение InLayerReferenceItem
52 Записывает в bIsDynamic значение false
54 Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditor = InLayerView->GetSlotEditorWidget())
56   Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget())
58     Записывает в bIsDynamic значение EditorWidget->IsDynamicModel()
62 Вызывает STableRow<TSharedPtr<FDMMaterialLayerReference>>::Construct( STableRow<TSharedPtr<FDMMaterialLayerReference>>::FArguments() .Padding(2.0f) .ShowSelection(true) .ToolTipText(GetToolTipText()) .Style(FDynamicMaterialEditorStyle::Get(), "LayerView.Row") .OnPaintDropIndicator(this, &SDMMaterialSlotLayerItem::OnLayerItemPaintDropIndicator) .OnCanAcceptDrop(this, &SDMMaterialSlotLayerItem::OnLayerItemCanAcceptDrop) .OnDragDetected(this, &SDMMaterialSlotLayerItem::OnLayerItemDragDetected) .OnAcceptDrop(this, &SDMMaterialSlotLayerItem::OnLayerItemAcceptDrop) , InLayerView )
75 Вызывает SetContent(CreateMainContent())
77 Вызывает SetCursor(EMouseCursor::GrabHand)
```

<a id="sym-879742"></a>

## SDMMaterialSlotLayerItem::GetSlotLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 80 · function

```
TSharedPtr<SDMMaterialSlotLayerView> SDMMaterialSlotLayerItem::GetSlotLayerView() const
```

Возвращает результат LayerViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LayerViewWeak.Pin()
```

<a id="sym-879743"></a>

## SDMMaterialSlotLayerItem::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 85 · function

```
UDMMaterialLayerObject * SDMMaterialSlotLayerItem::GetLayer() const
```

AST · строки 85–93

```
87 Если (LayerItem.IsValid())
89   Возвращает LayerItem->GetLayer()
92 Возвращает nullptr
```

<a id="sym-879744"></a>

## SDMMaterialSlotLayerItem::GetLayerIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 95 · function

```
int32 SDMMaterialSlotLayerItem::GetLayerIndex() const
```

AST · строки 95–103

```
97 Если (UDMMaterialLayerObject* Layer = GetLayer())
99   Возвращает Layer->FindIndex()
102 Возвращает INDEX_NONE
```

<a id="sym-879745"></a>

## SDMMaterialSlotLayerItem::GetEffectView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 105 · function

```
TSharedPtr<SDMMaterialSlotLayerEffectView> SDMMaterialSlotLayerItem::GetEffectView() const
```

AST · строки 105–108

```
107 Возвращает EffectView
```

<a id="sym-879746"></a>

## SDMMaterialSlotLayerItem::AreEffectsExpanded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 110 · function

```
bool SDMMaterialSlotLayerItem::AreEffectsExpanded() const
```

AST · строки 110–121

```
113 Объявляет — bool bExpanded = true;
115 Если (UDMMaterialLayerObject* Layer = GetLayer())
117   Вызывает FDMWidgetLibrary::Get().GetExpansionState(Layer, EffectViewName, bExpanded)
120 Возвращает bExpanded
```

<a id="sym-879747"></a>

## SDMMaterialSlotLayerItem::SetEffectsExpanded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 123 · function

```
void SDMMaterialSlotLayerItem::SetEffectsExpanded(bool bInExpanded)
```

AST · строки 123–129

```
125 Если (UDMMaterialLayerObject* Layer = GetLayer())
127   Вызывает FDMWidgetLibrary::Get().SetExpansionState(Layer, EffectViewName, bInExpanded)
```

<a id="sym-879748"></a>

## SDMMaterialSlotLayerItem::GetWidgetForStageType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 131 · function

```
TSharedPtr<SDMMaterialStage> SDMMaterialSlotLayerItem::GetWidgetForStageType(EDMMaterialLayerStage InLayerStage) const
```

AST · строки 131–148

```
133 Если (EnumHasAnyFlags(InLayerStage, EDMMaterialLayerStage::Base))
136   Если (BaseStageWidget.IsValid())
138     Возвращает BaseStageWidget
142 Если (EnumHasAnyFlags(InLayerStage, EDMMaterialLayerStage::Mask))
144   Возвращает MaskStageWidget
147 Возвращает nullptr
```

<a id="sym-879749"></a>

## SDMMaterialSlotLayerItem::GetWidgetForStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 150 · function

```
TSharedPtr<SDMMaterialStage> SDMMaterialSlotLayerItem::GetWidgetForStage(UDMMaterialStage * InStage) const
```

AST · строки 150–163

```
152 Если (BaseStageWidget.IsValid() && BaseStageWidget->GetStage() == InStage)
154   Возвращает BaseStageWidget
157 Если (MaskStageWidget.IsValid() && MaskStageWidget->GetStage() == InStage)
159   Возвращает MaskStageWidget
162 Возвращает nullptr
```

<a id="sym-879750"></a>

## SDMMaterialSlotLayerItem::AreStagesLinked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 165 · function

```
bool SDMMaterialSlotLayerItem::AreStagesLinked() const
```

AST · строки 165–173

```
167 Если (const UDMMaterialLayerObject* Layer = GetLayer())
169   Возвращает Layer->IsTextureUVLinkEnabled()
172 Возвращает false
```

<a id="sym-879751"></a>

## SDMMaterialSlotLayerItem::CreateMainContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 175 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateMainContent()
```

AST · строки 175–205

```
177 Объявляет — UDMMaterialEffectStack* EffectStack = nullptr;
179 Если (LayerItem.IsValid())
181   Если (UDMMaterialLayerObject* Layer = LayerItem->GetLayer())
183     Записывает в EffectStack значение Layer->GetEffectStack()
187 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateHeaderRowContent() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(56.0f, 0.0f, 2.0f, 2.0f) [ CreateEffectsRowContent() ]
```

<a id="sym-879752"></a>

## SDMMaterialSlotLayerItem::CreateHeaderRowContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 207 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateHeaderRowContent()
```

AST · строки 207–321

```
209 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
211 Объявляет — constexpr float HorizontalSpacing = 1.f;
212 Объявляет — constexpr float VerticalSpacing = 3.f;
214 Возвращает SNew(SBox) .MinDesiredWidth(310.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ CreateLayerBypassButton() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CreateLayerBaseToggleButton() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CreateStageSourceButton(EDMMaterialLayerStage::Base) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ CreateStageWidget(EDMMaterialLayerStage::Base) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ CreateLayerLinkToggleButton() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CreateLayerMaskToggleButton() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CreateStageSourceButton(EDMMaterialLayerStage::Mask) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, HorizontalSpacing, VerticalSpacing) [ CreateStageWidget(EDMMaterialLayerStage::Mask) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(HorizontalSpacing + 5.f, VerticalSpacing, HorizontalSpacing, VerticalSpacing + 5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, 0.0f, VerticalSpacing) [ SAssignNew(LayerHeaderTextContainer, SBox) [ CreateLayerHeaderText() ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, 0.0f, VerticalSpacing) [ CreateBlendModeSelector() ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, VerticalSpacing, 5.0f, VerticalSpacing) [ CreateEffectsToggleButton() ] ]
```

<a id="sym-879753"></a>

## SDMMaterialSlotLayerItem::CreateEffectsRowContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 323 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateEffectsRowContent()
```

AST · строки 323–355

```
325 Возвращает SNew(SHorizontalBox) .Visibility(this, &SDMMaterialSlotLayerItem::GetEffectsListVisibility) .Cursor(EMouseCursor::Default) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(3.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.2f)) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("Border.Right")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(1.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.2f)) .BorderImage(FDynamicMaterialEditorStyle::Get().GetBrush("Border.Left")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(EffectView, SDMMaterialSlotLayerEffectView, SharedThis(this)) ]
```

<a id="sym-879754"></a>

## SDMMaterialSlotLayerItem::CreateStageWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 357 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateStageWidget(EDMMaterialLayerStage InLayerStage)
```

AST · строки 357–383

```
359 Если (!LayerItem.IsValid())
361   Возвращает SNullWidget::NullWidget
364 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
366 Если (!Layer)
368   Возвращает SNullWidget::NullWidget
371 Объявляет — UDMMaterialStage* Stage = Layer->GetStage(InLayerStage);
373 Выбор ветви — switch (InLayerStage)
375   Ветка EDMMaterialLayerStage::Base
376     Возвращает SAssignNew(BaseStageWidget, SDMMaterialStage, SharedThis(this), Stage)
378   Ветка EDMMaterialLayerStage::Mask
379     Возвращает SAssignNew(MaskStageWidget, SDMMaterialStage, SharedThis(this), Stage)
382 Возвращает SNullWidget::NullWidget
```

<a id="sym-879755"></a>

## SDMMaterialSlotLayerItem::CreateHandleWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 385 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateHandleWidget()
```

AST · строки 385–417

```
387 Объявляет — TSharedRef<SBox> LayerIndexTextHandleWidget = SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Cursor(bIsDynamic ? EMouseCursor::Default : EMouseCursor::GrabHand) .ToolTipText(this, &SDMMaterialSlotLayerItem::GetToolTipText) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(this, &SDMMaterialSlotLayerItem::GetRowHandleBrush) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(&FDynamicMaterialEditorStyle::Get(), "LayerView.Row.HeaderText.Small") .Text(this, &SDMMaterialSlotLayerItem::GetLayerIndexText) ] ] ];
412 Объявляет — constexpr float HandleThickness = 20.0f;
414 Вызывает LayerIndexTextHandleWidget->SetHeightOverride(HandleThickness)
416 Возвращает LayerIndexTextHandleWidget
```

<a id="sym-879756"></a>

## SDMMaterialSlotLayerItem::CreateLayerBypassButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 419 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerBypassButton()
```

AST · строки 419–433

```
421 Возвращает SNew(SButton) .IsEnabled(!bIsDynamic) .ContentPadding(4.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .Cursor(EMouseCursor::Default) .ToolTipText(LOCTEXT("LayerBypassTooltip", "Toggle the bypassing of this layer.")) .OnClicked(this, &SDMMaterialSlotLayerItem::OnCreateLayerBypassButtonClicked) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f)) .Image(this, &SDMMaterialSlotLayerItem::GetCreateLayerBypassButtonImage) ]
```

<a id="sym-879757"></a>

## SDMMaterialSlotLayerItem::CreateTogglesWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 435 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateTogglesWidget()
```

AST · строки 435–460

```
437 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateLayerBaseToggleButton() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateLayerMaskToggleButton() ] ]
```

<a id="sym-879758"></a>

## SDMMaterialSlotLayerItem::CreateLayerBaseToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 462 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerBaseToggleButton()
```

AST · строки 462–475

```
464 Возвращает SNew(SButton) .IsEnabled(!bIsDynamic) .ContentPadding(0.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .Cursor(EMouseCursor::Default) .ToolTipText(LOCTEXT("MaterialLayerBaseToggleTooltip", "Toggle the Layer Base.")) .OnClicked(this, &SDMMaterialSlotLayerItem::OnStageToggleButtonClicked, EDMMaterialLayerStage::Base) [ SNew(SImage) .Image(this, &SDMMaterialSlotLayerItem::GetStageToggleButtonImage, EDMMaterialLayerStage::Base) ]
```

<a id="sym-879759"></a>

## SDMMaterialSlotLayerItem::CreateLayerMaskToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 477 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerMaskToggleButton()
```

AST · строки 477–490

```
479 Возвращает SNew(SButton) .IsEnabled(!bIsDynamic) .ContentPadding(0.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialLayerMaskToggleTooltip", "Toggle the Layer Mask.")) .Cursor(EMouseCursor::Default) .OnClicked(this, &SDMMaterialSlotLayerItem::OnStageToggleButtonClicked, EDMMaterialLayerStage::Mask) [ SNew(SImage) .Image(this, &SDMMaterialSlotLayerItem::GetStageToggleButtonImage, EDMMaterialLayerStage::Mask) ]
```

<a id="sym-879760"></a>

## SDMMaterialSlotLayerItem::CreateLayerLinkToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 492 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerLinkToggleButton()
```

AST · строки 492–506

```
494 Возвращает SNew(SButton) .IsEnabled(!bIsDynamic) .ContentPadding(0.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialStageLinkTooltip", "Toggle Layer UV Link.")) .Cursor(EMouseCursor::Default) .OnClicked(this, &SDMMaterialSlotLayerItem::OnLayerLinkToggleButton) .Visibility(this, &SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonVisibility) [ SNew(SImage) .Image(this, &SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonImage) ]
```

<a id="sym-879761"></a>

## SDMMaterialSlotLayerItem::CreateLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 508 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerHeaderText()
```

AST · строки 508–538

```
510 Объявляет — TSharedRef<SWidget> TextBlock = SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::PrimaryHover)) .TextStyle(FDynamicMaterialEditorStyle::Get(), "SmallFont") .Text(GetLayerHeaderText());
515 Если (!bIsDynamic)
517   Вызывает TextBlock->SetCursor(EMouseCursor::TextEditBeam)
519   Вызывает TextBlock->SetOnMouseButtonDown(FPointerEventHandler::CreateSPLambda( this, [this](const FGeometry& InGeometry, const FPointerEvent& InPointerEvent) { if (LayerHeaderTextContainer.IsValid()) { if (TSharedPtr<SWidget> EditableContent = CreateLayerHeaderEditableText()) { LayerHeaderTextContainer->SetContent(EditableContent.ToSharedRef()); FSlateApplication::Get().SetKeyboardFocus(EditableContent); } } return FReply::Handled(); } ))
537 Возвращает TextBlock
```

<a id="sym-879762"></a>

## SDMMaterialSlotLayerItem::CreateLayerHeaderText::__anon731dfa3d0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 522 · function

```
SDMMaterialSlotLayerItem::CreateLayerHeaderText::__anon731dfa3d0102(const FGeometry& InGeometry, const FPointerEvent& InPointerEvent)
```

Лямбда AST · строки 522–533

```
521 Захват лямбды — [this]
523 Если (LayerHeaderTextContainer.IsValid())
525   Если (TSharedPtr<SWidget> EditableContent = CreateLayerHeaderEditableText())
527     Вызывает LayerHeaderTextContainer->SetContent(EditableContent.ToSharedRef())
528     Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableContent)
532 Возвращает FReply::Handled()
```

<a id="sym-879763"></a>

## SDMMaterialSlotLayerItem::CreateLayerHeaderEditableText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 540 · function

```
TSharedPtr<SWidget> SDMMaterialSlotLayerItem::CreateLayerHeaderEditableText()
```

AST · строки 540–563

```
542 Если (!LayerItem.IsValid())
544   Возвращает nullptr
547 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
549 Если (!Layer)
551   Возвращает nullptr
554 Объявляет — FText LayerName = Layer->GetLayerName();
556 Возвращает SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .HintText(LOCTEXT("LayerName", "Layer Name")) .IsEnabled(true) .Text(LayerName) .Style(FDynamicMaterialEditorStyle::Get(), "InlineEditableTextBoxStyle") .OnTextCommitted(FOnTextCommitted::CreateSP(this, &SDMMaterialSlotLayerItem::OnLayerNameChangeCommited))
```

<a id="sym-879764"></a>

## SDMMaterialSlotLayerItem::CreateEffectsToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 565 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateEffectsToggleButton()
```

AST · строки 565–578

```
567 Возвращает SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MaterialLayerFxTooltip", "Show or hide the effect list.")) .Visibility(this, &SDMMaterialSlotLayerItem::GetEffectsToggleButtonVisibility) .Cursor(EMouseCursor::Default) .OnClicked(this, &SDMMaterialSlotLayerItem::OnEffectsToggleButtonClicked) [ SNew(SImage) .Image(this, &SDMMaterialSlotLayerItem::GetEffectsToggleButtonImage) ]
```

<a id="sym-879765"></a>

## SDMMaterialSlotLayerItem::CreateStageSourceButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 580 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateStageSourceButton(EDMMaterialLayerStage InStage)
```

AST · строки 580–594

```
582 Возвращает SNew(SButton) .IsEnabled(!bIsDynamic) .ContentPadding(5.f) .ButtonStyle(FDynamicMaterialEditorStyle::Get(), "HoverHintOnly") .ToolTipText(this, &SDMMaterialSlotLayerItem::GetStageSourceButtonToolTip, InStage) .Cursor(EMouseCursor::Default) .OnClicked(this, &SDMMaterialSlotLayerItem::OnStageSourceButtonClicked, InStage) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(this, &SDMMaterialSlotLayerItem::GetStageSourceButtonImage, InStage) ]
```

<a id="sym-879766"></a>

## SDMMaterialSlotLayerItem::CreateBlendModeSelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 596 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateBlendModeSelector()
```

AST · строки 596–613

```
598 Объявляет — TSubclassOf<UDMMaterialStageBlend> SelectedBlendMode = nullptr;
600 Если (const UDMMaterialLayerObject* Layer = GetLayer())
602   Если (UDMMaterialStage* BaseStage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::Base))
604     Если (UDMMaterialStageSource* BaseStageSource = BaseStage->GetSource())
606       Записывает в SelectedBlendMode значение BaseStageSource->GetClass()
611 Возвращает SNew(SDMMaterialLayerBlendMode, SharedThis(this)) .SelectedItem(SelectedBlendMode)
```

<a id="sym-879767"></a>

## SDMMaterialSlotLayerItem::GetEffectsListVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 615 · function

```
EVisibility SDMMaterialSlotLayerItem::GetEffectsListVisibility() const
```

AST · строки 615–639

```
617 Если (!LayerItem.IsValid())
619   Возвращает EVisibility::Collapsed
622 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
624 Если (!Layer)
626   Возвращает EVisibility::Collapsed
629 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
631 Если (!EffectStack || EffectStack->GetEffects().IsEmpty())
633   Возвращает EVisibility::Collapsed
636 Возвращает AreEffectsExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-879768"></a>

## SDMMaterialSlotLayerItem::GetEffectsToggleButtonVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 641 · function

```
EVisibility SDMMaterialSlotLayerItem::GetEffectsToggleButtonVisibility() const
```

AST · строки 641–658

```
643 Если (LayerItem.IsValid())
645   Если (UDMMaterialLayerObject* Layer = LayerItem->GetLayer())
647     Если (UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack())
649       Если (!EffectStack->GetEffects().IsEmpty())
651         Возвращает EVisibility::Visible
657 Возвращает EVisibility::Hidden
```

<a id="sym-879769"></a>

## SDMMaterialSlotLayerItem::OnLayerNameChangeCommited

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 660 · function

```
void SDMMaterialSlotLayerItem::OnLayerNameChangeCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST с фрагментами · строки 660–689

```
662 Операция — ON_SCOPE_EXIT { LayerHeaderTextContainer->SetContent(CreateLayerHeaderText()); }
667 Выбор ветви — switch (InCommitType)
669   Ветка ETextCommit::OnUserMovedFocus
670   Ветка ETextCommit::OnCleared
671     Завершает вызов без значения
674 Если (!LayerItem.IsValid())
676   Завершает вызов без значения
679 Объявляет — UDMMaterialLayerObject* Layer = LayerItem->GetLayer();
681 Если (!Layer)
683   Завершает вызов без значения
686 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("ChangeLayerName", "Change Layer Name"));
687 Вызывает Layer->Modify()
688 Вызывает Layer->SetLayerName(InText)
```

<a id="sym-879770"></a>

## SDMMaterialSlotLayerItem::OnEffectsToggleButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 691 · function

```
FReply SDMMaterialSlotLayerItem::OnEffectsToggleButtonClicked()
```

AST · строки 691–696

```
693 Вызывает SetEffectsExpanded(!AreEffectsExpanded())
695 Возвращает FReply::Handled()
```

<a id="sym-879771"></a>

## SDMMaterialSlotLayerItem::GetEffectsToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 698 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetEffectsToggleButtonImage() const
```

AST · строки 698–709

```
700 Объявляет — static const FSlateBrush* Displayed = FDynamicMaterialEditorStyle::Get().GetBrush("EffectsView.Row.Fx.Opened");
701 Объявляет — static const FSlateBrush* Hidden = FDynamicMaterialEditorStyle::Get().GetBrush("EffectsView.Row.Fx.Closed");
703 Если (AreEffectsExpanded())
705   Возвращает Displayed
708 Возвращает Hidden
```

<a id="sym-879772"></a>

## SDMMaterialSlotLayerItem::GetRowHandleBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 711 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetRowHandleBrush() const
```

AST · строки 711–737

```
713 Объявляет — static const FSlateBrush* const Default = FDynamicMaterialEditorStyle::Get().GetBrush("LayerView.Row.Handle.Left");
714 Объявляет — static const FSlateBrush* const Selected = FDynamicMaterialEditorStyle::Get().GetBrush("LayerView.Row.Handle.Left.Select");
715 Объявляет — static const FSlateBrush* const Hovered = FDynamicMaterialEditorStyle::Get().GetBrush("LayerView.Row.Handle.Left.Hover");
716 Объявляет — static const FSlateBrush* const SelectedHovered = FDynamicMaterialEditorStyle::Get().GetBrush("LayerView.Row.Handle.Left.Select.Hover");
718 Объявляет — const bool bSelected = IsSelected();
719 Объявляет — const bool bHovered = IsHovered();
721 Если (bSelected && bHovered)
723   Возвращает SelectedHovered
725 Иначе
725   Если (bSelected)
727     Возвращает Selected
729   Иначе
729     Если (bHovered)
731       Возвращает Hovered
733     Иначе
735       Возвращает Default
```

<a id="sym-879773"></a>

## SDMMaterialSlotLayerItem::GetCreateLayerBypassButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 739 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetCreateLayerBypassButtonImage() const
```

AST · строки 739–753

```
741 Объявляет — static const FSlateBrush* const ExposeBrush = FCoreStyle::Get().GetBrush("Kismet.VariableList.ExposeForInstance");
742 Объявляет — static const FSlateBrush* const HideBrush = FCoreStyle::Get().GetBrush("Kismet.VariableList.HideForInstance");
744 Если (const UDMMaterialLayerObject* Layer = GetLayer())
746   Если (Layer->IsEnabled())
748     Возвращает ExposeBrush
752 Возвращает HideBrush
```

<a id="sym-879774"></a>

## SDMMaterialSlotLayerItem::OnCreateLayerBypassButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 755 · function

```
FReply SDMMaterialSlotLayerItem::OnCreateLayerBypassButtonClicked()
```

AST · строки 755–767

```
757 Если (UDMMaterialLayerObject* Layer = GetLayer())
759   Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("ToggledLayerVisibility", "Toggle Layer Visibility"));
760   Вызывает Layer->Modify()
761   Вызывает Layer->SetEnabled(!Layer->IsEnabled())
763   Возвращает FReply::Handled()
766 Возвращает FReply::Unhandled()
```

<a id="sym-879775"></a>

## SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 769 · function

```
EVisibility SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonVisibility() const
```

AST · строки 769–794

```
771 Если (const UDMMaterialLayerObject* Layer = GetLayer())
773   Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base))
775     Если (UDMMaterialStageSource* const StageSource = BaseStage->GetSource())
777       Если (StageSource->IsA<UDMMaterialStageInputTextureUV>())
779         Возвращает EVisibility::Visible
782       Если (const UDMMaterialStageThroughput* const Throughput = Cast<UDMMaterialStageThroughput>(StageSource))
784         Если (Throughput->SupportsLayerMaskTextureUVLink())
786           Возвращает EVisibility::Visible
793 Возвращает EVisibility::Hidden
```

<a id="sym-879776"></a>

## SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 796 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonImage() const
```

AST · строки 796–802

```
798 Объявляет — static const FSlateBrush* const Unlinked = FDynamicMaterialEditorStyle::Get().GetBrush("Icons.Stage.ChainUnlinked.Vertical");
799 Объявляет — static const FSlateBrush* const Linked = FDynamicMaterialEditorStyle::Get().GetBrush("Icons.Stage.ChainLinked.Vertical");
801 Возвращает AreStagesLinked() ? Linked : Unlinked
```

<a id="sym-879777"></a>

## SDMMaterialSlotLayerItem::OnLayerLinkToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 804 · function

```
FReply SDMMaterialSlotLayerItem::OnLayerLinkToggleButton()
```

AST · строки 804–837

```
806 Если (UDMMaterialLayerObject* Layer = GetLayer())
808   Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("UVLayerLinkToggle", "Toggle Layer UV Link"));
809   Вызывает Layer->Modify()
810   Вызывает Layer->ToggleTextureUVLinkEnabled()
812   Если (MaskStageWidget.IsValid())
814     Если (UDMMaterialStage* MaskStage = MaskStageWidget->GetStage())
816       Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = GetSlotLayerView())
818         Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditor = LayerView->GetSlotEditorWidget())
820           Если (TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget())
822             Если (TSharedPtr<SDMMaterialComponentEditor> ComponentEditor = EditorWidget->GetComponentEditorWidget())
824               Если (ComponentEditor->GetObject() == MaskStage)
826                 Вызывает EditorWidget->EditComponent(MaskStage, /* Force Refresh */ true)
836 Возвращает FReply::Handled()
```

<a id="sym-879778"></a>

## SDMMaterialSlotLayerItem::GetStageToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 839 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetStageToggleButtonImage(EDMMaterialLayerStage InLayerStage) const
```

AST · строки 839–856

```
841 Объявляет — static const FSlateBrush* Disabled = FDynamicMaterialEditorStyle::Get().GetBrush("Icons.Stage.Disabled");
842 Объявляет — static const FSlateBrush* Enabled = FDynamicMaterialEditorStyle::Get().GetBrush("Icons.Stage.Enabled");
844 Если (const UDMMaterialLayerObject* Layer = GetLayer())
846   Если (UDMMaterialStage* Stage = Layer->GetStage(InLayerStage))
848     Если (Stage->IsEnabled())
850       Возвращает Enabled
855 Возвращает Disabled
```

<a id="sym-879779"></a>

## SDMMaterialSlotLayerItem::OnStageToggleButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 858 · function

```
FReply SDMMaterialSlotLayerItem::OnStageToggleButtonClicked(EDMMaterialLayerStage InLayerStage)
```

AST · строки 858–875

```
860 Если (const UDMMaterialLayerObject* Layer = GetLayer())
862   Если (UDMMaterialStage* Stage = Layer->GetStage(InLayerStage))
864     Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("ToggleBaseStageEnabled", "Toggle Stage Enabled"));
865     Вызывает Stage->Modify()
867     Если (!Stage->SetEnabled(!Stage->IsEnabled()))
869       Вызывает Transaction.Transaction.Cancel()
874 Возвращает FReply::Handled()
```

<a id="sym-879780"></a>

## SDMMaterialSlotLayerItem::GetStageSourceButtonToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 877 · function

```
FText SDMMaterialSlotLayerItem::GetStageSourceButtonToolTip(EDMMaterialLayerStage InLayerStage) const
```

AST · строки 877–891

```
879 Если (UDMMaterialLayerObject* Layer = GetLayer())
881   Если (UDMMaterialStage* Stage = Layer->GetFirstEnabledStage(InLayerStage))
883     Возвращает FText::Format( LOCTEXT("StageSourceToolTipFormat", "Click to change the Material Stage Source.\n\nSource: {0}."), Stage->GetComponentDescription() )
890 Возвращает GetDefault<UDMMaterialStage>()->GetComponentDescription()
```

<a id="sym-879781"></a>

## SDMMaterialSlotLayerItem::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 893 · function

```
FText SDMMaterialSlotLayerItem::GetToolTipText() const
```

AST · строки 893–901

```
895 Если (UDMMaterialLayerObject* Layer = GetLayer())
897   Возвращает Layer->GetComponentDescription()
900 Возвращает FText::GetEmpty()
```

<a id="sym-879782"></a>

## SDMMaterialSlotLayerItem::GetLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 903 · function

```
FText SDMMaterialSlotLayerItem::GetLayerHeaderText() const
```

AST · строки 903–911

```
905 Если (UDMMaterialLayerObject* Layer = GetLayer())
907   Возвращает Layer->GetComponentDescription()
910 Возвращает FText::GetEmpty()
```

<a id="sym-879783"></a>

## SDMMaterialSlotLayerItem::GetLayerIndexText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 913 · function

```
FText SDMMaterialSlotLayerItem::GetLayerIndexText() const
```

AST · строки 913–916

```
915 Возвращает FText::Format(LOCTEXT("LayerIndexText", "{0}"), GetLayerIndex())
```

<a id="sym-879784"></a>

## SDMMaterialSlotLayerItem::GetBlendModeText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 918 · function

```
FText SDMMaterialSlotLayerItem::GetBlendModeText() const
```

AST · строки 918–935

```
920 Если (UDMMaterialLayerObject* Layer = GetLayer())
922   Если (UDMMaterialSlot* Slot = Layer->GetSlot())
924     Если (UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
926       Если (UDMMaterialProperty* Property = ModelEditorOnlyData->GetMaterialProperty(Layer->GetMaterialProperty()))
928         Возвращает Property->GetDescription()
934 Возвращает LOCTEXT("Error", "Error")
```

<a id="sym-879785"></a>

## SDMMaterialSlotLayerItem::GetStageSourceButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 937 · function

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetStageSourceButtonImage(EDMMaterialLayerStage InLayerStage) const
```

AST · строки 937–948

```
939 Если (UDMMaterialLayerObject* Layer = GetLayer())
941   Если (UDMMaterialStage* Stage = Layer->GetFirstValidStage(InLayerStage))
943     Возвращает Stage->GetComponentIcon().GetIcon()
947 Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
```

<a id="sym-879786"></a>

## SDMMaterialSlotLayerItem::OnStageSourceButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 950 · function

```
FReply SDMMaterialSlotLayerItem::OnStageSourceButtonClicked(EDMMaterialLayerStage InLayerStage)
```

AST · строки 950–963

```
952 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
954 Вызывает SlateApplication.PushMenu( SharedThis(this), FWidgetPath(), GetStageSourceMenuContent(InLayerStage), SlateApplication.GetCursorPos(), FPopupTransitionEffect::ContextMenu )
962 Возвращает FReply::Handled()
```

<a id="sym-879787"></a>

## SDMMaterialSlotLayerItem::GetStageSourceMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 965 · function

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::GetStageSourceMenuContent(EDMMaterialLayerStage InLayerStage)
```

AST · строки 965–992

```
967 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> LayerView = GetSlotLayerView();
969 Если (!LayerView.IsValid())
971   Возвращает SNullWidget::NullWidget
974 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = LayerView->GetSlotEditorWidget();
976 Если (!SlotEditorWidget.IsValid())
978   Возвращает SNullWidget::NullWidget
981 Выбор ветви — switch (InLayerStage)
983   Ветка EDMMaterialLayerStage::Base
984     Возвращает FDMMaterialStageSourceMenus::MakeChangeSourceMenu(SlotEditorWidget, BaseStageWidget)
986   Ветка EDMMaterialLayerStage::Mask
987     Возвращает FDMMaterialStageSourceMenus::MakeChangeSourceMenu(SlotEditorWidget, MaskStageWidget)
989   Ветка default
990     Возвращает SNullWidget::NullWidget
```

<a id="sym-879788"></a>

## SDMMaterialSlotLayerItem::OnLayerItemPaintDropIndicator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 994 · function

```
int32 SDMMaterialSlotLayerItem::OnLayerItemPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 994–1015

```
998 Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InItemDropZone);
999 Объявляет — static float OffsetX = 10.0f;
1000 Объявляет — FVector2D Offset(OffsetX * GetIndentLevel(), 0.0f);
1002 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId++, InAllottedGeometry.ToPaintGeometry( FVector2D(InAllottedGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset) ), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
1014 Возвращает InLayerId
```

<a id="sym-879789"></a>

## SDMMaterialSlotLayerItem::OnLayerItemCanAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 1017 · function

```
TOptional<EItemDropZone> SDMMaterialSlotLayerItem::OnLayerItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FDMMaterialLayerReference> InSlotLayer) const
```

AST · строки 1017–1077

```
1020 Если (!InSlotLayer.IsValid())
1022   Возвращает TOptional<EItemDropZone>()
1025 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
1027 Если (!Layer)
1029   Возвращает TOptional<EItemDropZone>()
1032 Если (TSharedPtr<FDMSlotLayerDragDropOperation> SlotLayerDragDropOp = InDragDropEvent.GetOperationAs<FDMSlotLayerDragDropOperation>())
1034   Объявляет — UDMMaterialLayerObject* DraggedSlotLayer = SlotLayerDragDropOp->GetLayer();
1036   Если (!DraggedSlotLayer)
1038     Возвращает TOptional<EItemDropZone>()
1041   Вызывает SlotLayerDragDropOp->SetToInvalidDropLocation()
1043   Выбор ветви — switch (InDropZone)
1045     Ветка EItemDropZone::AboveItem
1046       Если (Layer->CanMoveLayerAbove(DraggedSlotLayer))
1048         Вызывает SlotLayerDragDropOp->SetToValidDropLocation()
1049         Возвращает InDropZone
1051       Выходит из ближайшего цикла или switch — break;
1053     Ветка EItemDropZone::OntoItem
1054     Ветка EItemDropZone::BelowItem
1055       Если (Layer->CanMoveLayerBelow(DraggedSlotLayer))
1057         Вызывает SlotLayerDragDropOp->SetToValidDropLocation()
1058         Возвращает EItemDropZone::BelowItem
1060       Выходит из ближайшего цикла или switch — break;
1063 Иначе
1063   Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentBrowserDragDropOp = InDragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
1065     Перебор — for (const FAssetData& DraggedAsset : ContentBrowserDragDropOp->GetAssets())
1067       Объявляет — UClass* AssetClass = DraggedAsset.GetClass(EResolveClass::Yes);
1069       Если (AssetClass && AssetClass->IsChildOf(UMaterialFunctionInterface::StaticClass()))
1071         Возвращает EItemDropZone::OntoItem
1076 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-879790"></a>

## SDMMaterialSlotLayerItem::OnLayerItemDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 1079 · function

```
FReply SDMMaterialSlotLayerItem::OnLayerItemDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1079–1094

```
1081 Если (bIsDynamic)
1083   Возвращает FReply::Handled()
1086 Объявляет — const bool bShouldDuplicate = InMouseEvent.IsAltDown();
1088 Объявляет — TSharedRef<FDMSlotLayerDragDropOperation> SlotLayerDragDropOp = MakeShared<FDMSlotLayerDragDropOperation>( SharedThis(this), bShouldDuplicate );
1093 Возвращает FReply::Handled().BeginDragDrop(SlotLayerDragDropOp)
```

<a id="sym-879791"></a>

## SDMMaterialSlotLayerItem::OnLayerItemAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 1096 · function

```
FReply SDMMaterialSlotLayerItem::OnLayerItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FDMMaterialLayerReference> InSlotLayer)
```

AST · строки 1096–1122

```
1099 Если (!InSlotLayer.IsValid())
1101   Возвращает FReply::Handled()
1104 Объявляет — UDMMaterialLayerObject* DraggedOverLayer = GetLayer();
1106 Если (!DraggedOverLayer)
1108   Возвращает FReply::Handled()
1111 Если (TSharedPtr<FDMSlotLayerDragDropOperation> SlotLayerDragDropOp = InDragDropEvent.GetOperationAs<FDMSlotLayerDragDropOperation>())
1113   Если (DraggedOverLayer->GetStage(EDMMaterialLayerStage::Base))
1115     Вызывает HandleLayerDrop(SlotLayerDragDropOp)
1118   Возвращает FReply::Handled()
1121 Возвращает FReply::Unhandled()
```

<a id="sym-879792"></a>

## SDMMaterialSlotLayerItem::HandleLayerDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.cpp, строка 1124 · function

```
void SDMMaterialSlotLayerItem::HandleLayerDrop(const TSharedPtr<FDMSlotLayerDragDropOperation> & InOperation)
```

AST · строки 1124–1160

```
1126 Объявляет — UDMMaterialLayerObject* DraggedLayer = InOperation->GetLayer();
1128 Если (!DraggedLayer || !DraggedLayer->GetStage(EDMMaterialLayerStage::Base))
1130   Завершает вызов без значения
1133 Объявляет — const int32 ThisLayerIndex = GetLayerIndex();
1135 Если (ThisLayerIndex == INDEX_NONE)
1137   Завершает вызов без значения
1140 Объявляет — UDMMaterialSlot* const Slot = DraggedLayer->GetSlot();
1142 Если (!Slot)
1144   Завершает вызов без значения
1147 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("MoveLayer", "Move Material Designer Layer"));
1148 Вызывает Slot->Modify()
1149 Вызывает Slot->MoveLayer(DraggedLayer, ThisLayerIndex)
1151 Если (TSharedPtr<SDMMaterialSlotLayerView> LayerView = LayerViewWeak.Pin())
1153   Вызывает LayerView->RequestListRefresh()
1155   Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditor = LayerView->GetSlotEditorWidget())
1157     Вызывает SlotEditor->InvalidateSlotSettings()
```

<a id="sym-879793"></a>

## SDMMaterialSlotLayerItem::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 29 · function

```
SDMMaterialSlotLayerItem::SLATE_DECLARE_WIDGET(SDMMaterialSlotLayerItem,STableRow<TSharedPtr<FDMMaterialLayerReference>>)
```

Границы Ctags · строки 29–31

```
31 Пустое тело функции.
```

<a id="sym-879794"></a>

## SDMMaterialSlotLayerItem::SLATE_END_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 32 · prototype

```
SDMMaterialSlotLayerItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-879795"></a>

## SDMMaterialSlotLayerItem::GetSlotLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 37 · prototype

```
TSharedPtr<SDMMaterialSlotLayerView> SDMMaterialSlotLayerItem::GetSlotLayerView() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879742)

<a id="sym-879796"></a>

## SDMMaterialSlotLayerItem::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 39 · prototype

```
UDMMaterialLayerObject * SDMMaterialSlotLayerItem::GetLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879743)

<a id="sym-879797"></a>

## SDMMaterialSlotLayerItem::GetLayerIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 41 · prototype

```
int32 SDMMaterialSlotLayerItem::GetLayerIndex() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879744)

<a id="sym-879798"></a>

## SDMMaterialSlotLayerItem::GetEffectView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 43 · prototype

```
TSharedPtr<SDMMaterialSlotLayerEffectView> SDMMaterialSlotLayerItem::GetEffectView() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879745)

<a id="sym-879799"></a>

## SDMMaterialSlotLayerItem::AreEffectsExpanded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 45 · prototype

```
bool SDMMaterialSlotLayerItem::AreEffectsExpanded() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879746)

<a id="sym-879800"></a>

## SDMMaterialSlotLayerItem::SetEffectsExpanded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 47 · prototype

```
void SDMMaterialSlotLayerItem::SetEffectsExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0880.md#sym-879747)

<a id="sym-879801"></a>

## SDMMaterialSlotLayerItem::GetWidgetForStageType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 49 · prototype

```
TSharedPtr<SDMMaterialStage> SDMMaterialSlotLayerItem::GetWidgetForStageType(EDMMaterialLayerStage InLayerStage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879748)

<a id="sym-879802"></a>

## SDMMaterialSlotLayerItem::GetWidgetForStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 51 · prototype

```
TSharedPtr<SDMMaterialStage> SDMMaterialSlotLayerItem::GetWidgetForStage(UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879749)

<a id="sym-879803"></a>

## SDMMaterialSlotLayerItem::AreStagesLinked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 65 · prototype

```
bool SDMMaterialSlotLayerItem::AreStagesLinked() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879750)

<a id="sym-879804"></a>

## SDMMaterialSlotLayerItem::CreateMainContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 68 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateMainContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879751)

Комментарий исходника

```
Slots
```

<a id="sym-879805"></a>

## SDMMaterialSlotLayerItem::CreateHeaderRowContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 69 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateHeaderRowContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879752)

<a id="sym-879806"></a>

## SDMMaterialSlotLayerItem::CreateEffectsRowContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 70 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateEffectsRowContent()
```

[Разбор связанной реализации](symbols-0880.md#sym-879753)

<a id="sym-879807"></a>

## SDMMaterialSlotLayerItem::CreateStageWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 73 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateStageWidget(EDMMaterialLayerStage InLayerStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879754)

Комментарий исходника

```
Create components of the slot layer.
```

<a id="sym-879808"></a>

## SDMMaterialSlotLayerItem::CreateHandleWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 74 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateHandleWidget()
```

[Разбор связанной реализации](symbols-0880.md#sym-879755)

<a id="sym-879809"></a>

## SDMMaterialSlotLayerItem::CreateLayerBypassButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 76 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerBypassButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879756)

<a id="sym-879810"></a>

## SDMMaterialSlotLayerItem::CreateTogglesWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 77 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateTogglesWidget()
```

[Разбор связанной реализации](symbols-0880.md#sym-879757)

<a id="sym-879811"></a>

## SDMMaterialSlotLayerItem::CreateLayerBaseToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 78 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerBaseToggleButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879758)

<a id="sym-879812"></a>

## SDMMaterialSlotLayerItem::CreateLayerMaskToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 79 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerMaskToggleButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879759)

<a id="sym-879813"></a>

## SDMMaterialSlotLayerItem::CreateLayerLinkToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 80 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerLinkToggleButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879760)

<a id="sym-879814"></a>

## SDMMaterialSlotLayerItem::CreateLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 81 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateLayerHeaderText()
```

[Разбор связанной реализации](symbols-0880.md#sym-879761)

<a id="sym-879815"></a>

## SDMMaterialSlotLayerItem::CreateLayerHeaderEditableText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 82 · prototype

```
TSharedPtr<SWidget> SDMMaterialSlotLayerItem::CreateLayerHeaderEditableText()
```

[Разбор связанной реализации](symbols-0880.md#sym-879763)

<a id="sym-879816"></a>

## SDMMaterialSlotLayerItem::CreateEffectsToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 83 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateEffectsToggleButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879764)

<a id="sym-879817"></a>

## SDMMaterialSlotLayerItem::CreateStageSourceButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 84 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateStageSourceButton(EDMMaterialLayerStage InStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879765)

<a id="sym-879818"></a>

## SDMMaterialSlotLayerItem::CreateBlendModeSelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 85 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::CreateBlendModeSelector()
```

[Разбор связанной реализации](symbols-0880.md#sym-879766)

<a id="sym-879819"></a>

## SDMMaterialSlotLayerItem::GetEffectsListVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 87 · prototype

```
EVisibility SDMMaterialSlotLayerItem::GetEffectsListVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879767)

<a id="sym-879820"></a>

## SDMMaterialSlotLayerItem::GetEffectsToggleButtonVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 88 · prototype

```
EVisibility SDMMaterialSlotLayerItem::GetEffectsToggleButtonVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879768)

<a id="sym-879821"></a>

## SDMMaterialSlotLayerItem::OnLayerNameChangeCommited

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 90 · prototype

```
void SDMMaterialSlotLayerItem::OnLayerNameChangeCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879769)

<a id="sym-879822"></a>

## SDMMaterialSlotLayerItem::GetEffectsToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 92 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetEffectsToggleButtonImage() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879771)

<a id="sym-879823"></a>

## SDMMaterialSlotLayerItem::OnEffectsToggleButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 93 · prototype

```
FReply SDMMaterialSlotLayerItem::OnEffectsToggleButtonClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879770)

<a id="sym-879824"></a>

## SDMMaterialSlotLayerItem::GetRowHandleBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 95 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetRowHandleBrush() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879772)

<a id="sym-879825"></a>

## SDMMaterialSlotLayerItem::GetCreateLayerBypassButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 97 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetCreateLayerBypassButtonImage() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879773)

<a id="sym-879826"></a>

## SDMMaterialSlotLayerItem::OnCreateLayerBypassButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 98 · prototype

```
FReply SDMMaterialSlotLayerItem::OnCreateLayerBypassButtonClicked()
```

[Разбор связанной реализации](symbols-0880.md#sym-879774)

<a id="sym-879827"></a>

## SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 100 · prototype

```
EVisibility SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879775)

<a id="sym-879828"></a>

## SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 101 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetLayerLinkToggleButtonImage() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879776)

<a id="sym-879829"></a>

## SDMMaterialSlotLayerItem::OnLayerLinkToggleButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 102 · prototype

```
FReply SDMMaterialSlotLayerItem::OnLayerLinkToggleButton()
```

[Разбор связанной реализации](symbols-0880.md#sym-879777)

<a id="sym-879830"></a>

## SDMMaterialSlotLayerItem::GetStageToggleButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 104 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetStageToggleButtonImage(EDMMaterialLayerStage InLayerStage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879778)

<a id="sym-879831"></a>

## SDMMaterialSlotLayerItem::OnStageToggleButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 105 · prototype

```
FReply SDMMaterialSlotLayerItem::OnStageToggleButtonClicked(EDMMaterialLayerStage InLayerStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879779)

<a id="sym-879832"></a>

## SDMMaterialSlotLayerItem::GetStageSourceButtonToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 107 · prototype

```
FText SDMMaterialSlotLayerItem::GetStageSourceButtonToolTip(EDMMaterialLayerStage InLayerStage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879780)

<a id="sym-879833"></a>

## SDMMaterialSlotLayerItem::GetStageSourceButtonImage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 108 · prototype

```
const FSlateBrush * SDMMaterialSlotLayerItem::GetStageSourceButtonImage(EDMMaterialLayerStage InLayerStage) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879785)

<a id="sym-879834"></a>

## SDMMaterialSlotLayerItem::OnStageSourceButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 109 · prototype

```
FReply SDMMaterialSlotLayerItem::OnStageSourceButtonClicked(EDMMaterialLayerStage InLayerStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879786)

<a id="sym-879835"></a>

## SDMMaterialSlotLayerItem::GetStageSourceMenuContent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 110 · prototype

```
TSharedRef<SWidget> SDMMaterialSlotLayerItem::GetStageSourceMenuContent(EDMMaterialLayerStage InLayerStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879787)

<a id="sym-879836"></a>

## SDMMaterialSlotLayerItem::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 113 · prototype

```
FText SDMMaterialSlotLayerItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879781)

Комментарий исходника

```
Text
```

<a id="sym-879837"></a>

## SDMMaterialSlotLayerItem::GetLayerHeaderText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 114 · prototype

```
FText SDMMaterialSlotLayerItem::GetLayerHeaderText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879782)

<a id="sym-879838"></a>

## SDMMaterialSlotLayerItem::GetLayerIndexText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 115 · prototype

```
FText SDMMaterialSlotLayerItem::GetLayerIndexText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879783)

<a id="sym-879839"></a>

## SDMMaterialSlotLayerItem::GetBlendModeText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 116 · prototype

```
FText SDMMaterialSlotLayerItem::GetBlendModeText() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879784)

<a id="sym-879840"></a>

## SDMMaterialSlotLayerItem::OnLayerItemPaintDropIndicator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 119 · prototype

```
int32 SDMMaterialSlotLayerItem::OnLayerItemPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879788)

Комментарий исходника

```
Drag and Drop
```

<a id="sym-879841"></a>

## SDMMaterialSlotLayerItem::OnLayerItemCanAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 123 · prototype

```
TOptional<EItemDropZone> SDMMaterialSlotLayerItem::OnLayerItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FDMMaterialLayerReference> InSlotLayer) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879789)

<a id="sym-879842"></a>

## SDMMaterialSlotLayerItem::OnLayerItemDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 126 · prototype

```
FReply SDMMaterialSlotLayerItem::OnLayerItemDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879790)

<a id="sym-879843"></a>

## SDMMaterialSlotLayerItem::OnLayerItemAcceptDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 128 · prototype

```
FReply SDMMaterialSlotLayerItem::OnLayerItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FDMMaterialLayerReference> InSlotLayer)
```

[Разбор связанной реализации](symbols-0880.md#sym-879791)

<a id="sym-879844"></a>

## SDMMaterialSlotLayerItem::HandleLayerDrop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerItem.h, строка 131 · prototype

```
void SDMMaterialSlotLayerItem::HandleLayerDrop(const TSharedPtr<FDMSlotLayerDragDropOperation> & InOperation)
```

[Разбор связанной реализации](symbols-0880.md#sym-879792)

<a id="sym-879845"></a>

## SDMMaterialSlotLayerView::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 22 · function

```
void SDMMaterialSlotLayerView::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-879846"></a>

## SDMMaterialSlotLayerView::~SDMMaterialSlotLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 26 · function

```
SDMMaterialSlotLayerView::~SDMMaterialSlotLayerView()
```

AST · строки 26–42

```
28 Вызывает UnbindCommands()
30 Если (!FDynamicMaterialModule::AreUObjectsSafe())
32   Завершает вызов без значения
35 Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotEditorWidgetWeak.Pin())
37   Если (UDMMaterialSlot* Slot = SlotEditorWidget->GetSlot())
39     Вызывает Slot->GetOnLayersUpdateDelegate().RemoveAll(this)
```

<a id="sym-879847"></a>

## SDMMaterialSlotLayerView::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 44 · function

```
void SDMMaterialSlotLayerView::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotEditor> InSlotEditorWidget)
```

AST · строки 44–68

```
46 Записывает в SlotEditorWidgetWeak значение InSlotEditorWidget
48 Объявляет — UDMMaterialSlot* Slot = InSlotEditorWidget->GetSlot();
49 Вызывает ensure(Slot)
51 Вызывает SListView::Construct(SListView::FArguments() .ListItemsSource(&LayerItems) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .EnableAnimatedScrolling(true) .ScrollbarVisibility(EVisibility::Visible) .ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) .OnGenerateRow(this, &SDMMaterialSlotLayerView::OnGenerateLayerItemWidget) .OnSelectionChanged(this, &SDMMaterialSlotLayerView::OnLayerItemSelectionChanged) .OnContextMenuOpening(this, &SDMMaterialSlotLayerView::CreateLayerItemContextMenu) )
63 Вызывает RegenerateItems()
64 Вызывает RequestListRefresh()
65 Вызывает BindCommands()
67 Вызывает Slot->GetOnLayersUpdateDelegate().AddSP(this, &SDMMaterialSlotLayerView::OnLayersUpdated)
```

<a id="sym-879848"></a>

## SDMMaterialSlotLayerView::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 70 · function

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialSlotLayerView::GetSlotEditorWidget() const
```

Возвращает результат SlotEditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SlotEditorWidgetWeak.Pin()
```

<a id="sym-879849"></a>

## SDMMaterialSlotLayerView::GetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 75 · function

```
UDMMaterialLayerObject * SDMMaterialSlotLayerView::GetSelectedLayer() const
```

AST · строки 75–90

```
77 Если (SelectedItems.Num() != 1)
79   Возвращает nullptr
82 Объявляет — TArray<TSharedPtr<FDMMaterialLayerReference>> SelectedLayers = GetSelectedItems();
84 Если (!SelectedLayers[0]->IsValid())
86   Возвращает nullptr
89 Возвращает SelectedLayers[0]->GetLayer()
```

<a id="sym-879850"></a>

## SDMMaterialSlotLayerView::SetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 92 · function

```
void SDMMaterialSlotLayerView::SetSelectedLayer(UDMMaterialLayerObject * InLayer)
```

AST · строки 92–111

```
94 Объявляет — UDMMaterialLayerObject* SelectedLayer = GetSelectedLayer();
96 Если (InLayer == SelectedLayer)
98   Завершает вызов без значения
101 Вызывает ClearSelection()
103 Перебор — for (const TSharedPtr<FDMMaterialLayerReference>& LayerItem : LayerItems)
105   Если (LayerItem->LayerWeak == InLayer)
107     Вызывает SetItemSelection(LayerItem, /* Selected */ true)
108     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879851"></a>

## SDMMaterialSlotLayerView::GetWidgetForLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 113 · function

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerView::GetWidgetForLayer(UDMMaterialLayerObject * InLayer) const
```

AST · строки 113–124

```
115 Перебор — for (const TSharedPtr<FDMMaterialLayerReference>& LayerItem : LayerItems)
117   Если (LayerItem->LayerWeak == InLayer)
119     Возвращает WidgetFromLayerItem(LayerItem)
123 Возвращает nullptr
```

<a id="sym-879852"></a>

## SDMMaterialSlotLayerView::EnsureSelectedStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 126 · function

```
void SDMMaterialSlotLayerView::EnsureSelectedStage()
```

AST · строки 126–176

```
128 Если (GetSelectedLayer())
130   Завершает вызов без значения
133 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = GetSlotEditorWidget();
135 Если (!SlotEditorWidget.IsValid())
137   Завершает вызов без значения
140 Объявляет — UDMMaterialSlot* Slot = SlotEditorWidget->GetSlot();
142 Если (!Slot)
144   Завершает вызов без значения
147 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget();
149 Если (!EditorWidget.IsValid())
151   Завершает вызов без значения
154 Если (UDMMaterialComponent* ComponentToEdit = EditorWidget->GetSelectedComponent())
156   Если (ComponentToEdit->GetTypedParent<UDMMaterialSlot>(/* Allow Subclasses */ true) == Slot)
158     Завершает вызов без значения
162 Объявляет — const TArray<UDMMaterialLayerObject*>& Layers = Slot->GetLayers();
164 Если (Layers.IsEmpty())
166   Завершает вызов без значения
169 Объявляет — UDMMaterialLayerObject* LastLayer = Layers.Last();
170 Вызывает SetSelectedLayer(LastLayer)
172 Если (UDMMaterialStage* Stage = LastLayer->GetFirstEnabledStage(EDMMaterialLayerStage::All))
174   Вызывает EditorWidget->EditComponent(Stage)
```

<a id="sym-879853"></a>

## SDMMaterialSlotLayerView::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 178 · function

```
void SDMMaterialSlotLayerView::PostUndo(bool bSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает OnUndo()
```

<a id="sym-879854"></a>

## SDMMaterialSlotLayerView::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 183 · function

```
void SDMMaterialSlotLayerView::PostRedo(bool bSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает OnUndo()
```

<a id="sym-879855"></a>

## SDMMaterialSlotLayerView::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 188 · function

```
void SDMMaterialSlotLayerView::BindCommands()
```

AST · строки 188–231

```
190 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
192 Если (!SlotEditor.IsValid())
194   Завершает вызов без значения
197 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget();
199 Если (!EditorWidget)
201   Завершает вызов без значения
204 Объявляет — const TSharedRef<FUICommandList> CommandList = EditorWidget->GetCommandList();
206 Объявляет — const FDynamicMaterialEditorCommands& Commands = FDynamicMaterialEditorCommands::Get();
208 Вызывает CommandList->MapAction( Commands.SelectLayerBaseStage, FExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::ExecuteSelectLayerStage, EDMMaterialLayerStage::Base), FCanExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::CanSelectLayerStage, EDMMaterialLayerStage::Base) )
214 Вызывает CommandList->MapAction( Commands.SelectLayerMaskStage, FExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::ExecuteSelectLayerStage, EDMMaterialLayerStage::Mask), FCanExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::CanSelectLayerStage, EDMMaterialLayerStage::Mask) )
220 Вызывает CommandList->MapAction( Commands.MoveLayerUp, FExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::ExecuteMoveLayer, -1), FCanExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::CanMoveLayer, -1) )
226 Вызывает CommandList->MapAction( Commands.MoveLayerDown, FExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::ExecuteMoveLayer, 1), FCanExecuteAction::CreateSP(this, &SDMMaterialSlotLayerView::CanMoveLayer, 1) )
```

<a id="sym-879856"></a>

## SDMMaterialSlotLayerView::UnbindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 233 · function

```
void SDMMaterialSlotLayerView::UnbindCommands()
```

AST · строки 233–256

```
235 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
237 Если (!SlotEditor.IsValid())
239   Завершает вызов без значения
242 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget();
244 Если (!EditorWidget)
246   Завершает вызов без значения
249 Объявляет — const TSharedRef<FUICommandList> CommandList = EditorWidget->GetCommandList();
250 Объявляет — const FDynamicMaterialEditorCommands& Commands = FDynamicMaterialEditorCommands::Get();
252 Вызывает CommandList->UnmapAction(Commands.SelectLayerBaseStage)
253 Вызывает CommandList->UnmapAction(Commands.SelectLayerMaskStage)
254 Вызывает CommandList->UnmapAction(Commands.MoveLayerUp)
255 Вызывает CommandList->UnmapAction(Commands.MoveLayerDown)
```

<a id="sym-879857"></a>

## SDMMaterialSlotLayerView::RegenerateItems

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 258 · function

```
void SDMMaterialSlotLayerView::RegenerateItems()
```

AST · строки 258–285

```
260 Вызывает LayerItems.Empty()
262 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
264 Если (!SlotEditor.IsValid())
266   Завершает вызов без значения
269 Объявляет — UDMMaterialSlot* Slot = SlotEditor->GetSlot();
271 Если (!Slot)
273   Завершает вызов без значения
276 Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>>& SlotLayers = Slot->GetLayers();
277 Объявляет — const int32 LayerCount = SlotLayers.Num();
279 Вызывает LayerItems.Reserve(LayerCount)
281 Цикл — for (int32 LayerIdx = LayerCount - 1; LayerIdx >= 0; --LayerIdx)
283   Вызывает LayerItems.Add(MakeShared<FDMMaterialLayerReference>(SlotLayers[LayerIdx]))
```

<a id="sym-879858"></a>

## SDMMaterialSlotLayerView::OnGenerateLayerItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 287 · function

```
TSharedRef<ITableRow> SDMMaterialSlotLayerView::OnGenerateLayerItemWidget(TSharedPtr<FDMMaterialLayerReference> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 287–297

```
290 Объявляет — TSharedRef<SDMMaterialSlotLayerItem> LayerItem = SNew( SDMMaterialSlotLayerItem, StaticCastSharedRef<SDMMaterialSlotLayerView>(InOwnerTable), InItem );
296 Возвращает LayerItem
```

<a id="sym-879859"></a>

## SDMMaterialSlotLayerView::OnLayerItemSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 299 · function

```
void SDMMaterialSlotLayerView::OnLayerItemSelectionChanged(TSharedPtr<FDMMaterialLayerReference> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 299–306

```
302 Если (TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = GetSlotEditorWidget())
304   Вызывает SlotEditorWidget->TriggerLayerSelectionChange(SharedThis(this), InSelectedItem)
```

<a id="sym-879860"></a>

## SDMMaterialSlotLayerView::CreateLayerItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 308 · function

```
TSharedPtr<SWidget> SDMMaterialSlotLayerView::CreateLayerItemContextMenu()
```

AST · строки 308–318

```
310 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
312 Если (!SlotEditor.IsValid())
314   Возвращает nullptr
317 Возвращает FDMMaterialSlotLayerMenus::GenerateSlotLayerMenu(SlotEditor, GetSelectedLayer())
```

<a id="sym-879861"></a>

## SDMMaterialSlotLayerView::WidgetFromLayerItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 320 · function

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerView::WidgetFromLayerItem(const TSharedPtr<FDMMaterialLayerReference> & InItem) const
```

AST · строки 320–323

```
322 Возвращает StaticCastSharedPtr<SDMMaterialSlotLayerItem>(WidgetFromItem(InItem))
```

<a id="sym-879862"></a>

## SDMMaterialSlotLayerView::CanSelectLayerStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 325 · function

```
bool SDMMaterialSlotLayerView::CanSelectLayerStage(EDMMaterialLayerStage InStageType) const
```

AST · строки 325–354

```
327 Если (SelectedItems.Num() != 1)
329   Возвращает false
332 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
334 Если (!SlotEditor.IsValid())
336   Возвращает false
339 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget();
341 Если (!EditorWidget.IsValid())
343   Возвращает false
346 Объявляет — UDMMaterialLayerObject* SelectedLayer = GetSelectedLayer();
348 Если (!SelectedLayer)
350   Возвращает false
353 Возвращает !!SelectedLayer->GetFirstValidStage(InStageType)
```

<a id="sym-879863"></a>

## SDMMaterialSlotLayerView::ExecuteSelectLayerStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 356 · function

```
void SDMMaterialSlotLayerView::ExecuteSelectLayerStage(EDMMaterialLayerStage InStageType)
```

AST · строки 356–364

```
358 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditor = GetSlotEditorWidget();
359 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditor->GetEditorWidget();
360 Объявляет — UDMMaterialLayerObject* SelectedLayer = GetSelectedLayer();
361 Объявляет — UDMMaterialStage* Stage = SelectedLayer->GetStage(InStageType);
363 Вызывает EditorWidget->EditComponent(Stage)
```

<a id="sym-879864"></a>

## SDMMaterialSlotLayerView::CanMoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 366 · function

```
bool SDMMaterialSlotLayerView::CanMoveLayer(int32 InOffset) const
```

AST · строки 366–415

```
368 Если (SelectedItems.Num() != 1)
370   Возвращает false
373 Объявляет — UDMMaterialLayerObject* SelectedLayer = GetSelectedLayer();
375 Если (!SelectedLayer)
377   Возвращает false
380 Объявляет — UDMMaterialSlot* Slot = SelectedLayer->GetSlot();
382 Если (!Slot)
384   Возвращает false
387 Объявляет — const int32 LayerIndex = SelectedLayer->FindIndex();
389 Если (LayerIndex == INDEX_NONE)
391   Возвращает false
394 Выбор ветви — switch (InOffset)
396   Ветка -1
397     Если (LayerIndex == 0)
399       Возвращает false
401     Выходит из ближайшего цикла или switch — break;
403   Ветка 1
404     Если (LayerIndex == (Slot->GetLayers().Num() - 1))
406       Возвращает false
408     Выходит из ближайшего цикла или switch — break;
410   Ветка default
411     Возвращает false
414 Возвращает true
```

<a id="sym-879865"></a>

## SDMMaterialSlotLayerView::ExecuteMoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 417 · function

```
void SDMMaterialSlotLayerView::ExecuteMoveLayer(int32 InOffset)
```

AST · строки 417–431

```
419 Объявляет — UDMMaterialLayerObject* SelectedLayer = GetSelectedLayer();
420 Объявляет — UDMMaterialSlot* Slot = SelectedLayer->GetSlot();
421 Объявляет — const int32 LayerIndex = SelectedLayer->FindIndex();
423 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("MoveLayer", "Move Layer"));
424 Вызывает Slot->Modify()
425 Вызывает SelectedLayer->Modify()
427 Если (!Slot->MoveLayer(SelectedLayer, LayerIndex + InOffset))
429   Вызывает Transaction.Transaction.Cancel()
```

<a id="sym-879866"></a>

## SDMMaterialSlotLayerView::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 433 · function

```
void SDMMaterialSlotLayerView::OnUndo()
```

AST · строки 433–437

```
435 Вызывает RegenerateItems()
436 Вызывает RequestListRefresh()
```

<a id="sym-879867"></a>

## SDMMaterialSlotLayerView::OnLayersUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.cpp, строка 439 · function

```
void SDMMaterialSlotLayerView::OnLayersUpdated(UDMMaterialSlot * InSlot)
```

AST · строки 439–444

```
441 Вызывает RegenerateItems()
442 Вызывает RequestListRefresh()
443 Вызывает EnsureSelectedStage()
```

<a id="sym-879868"></a>

## SDMMaterialSlotLayerView::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 18 · function

```
SDMMaterialSlotLayerView::SLATE_DECLARE_WIDGET(SDMMaterialSlotLayerView,SListView<TSharedPtr<FDMMaterialLayerReference>>)
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-879869"></a>

## SDMMaterialSlotLayerView::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 26 · prototype

```
void SDMMaterialSlotLayerView::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotEditor> InSlotEditorWidget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879847)

<a id="sym-879870"></a>

## SDMMaterialSlotLayerView::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 28 · prototype

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialSlotLayerView::GetSlotEditorWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879848)

<a id="sym-879871"></a>

## SDMMaterialSlotLayerView::GetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 30 · prototype

```
UDMMaterialLayerObject * SDMMaterialSlotLayerView::GetSelectedLayer() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879849)

<a id="sym-879872"></a>

## SDMMaterialSlotLayerView::SetSelectedLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 32 · prototype

```
void SDMMaterialSlotLayerView::SetSelectedLayer(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0880.md#sym-879850)

<a id="sym-879873"></a>

## SDMMaterialSlotLayerView::GetWidgetForLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 34 · prototype

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerView::GetWidgetForLayer(UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879851)

<a id="sym-879874"></a>

## SDMMaterialSlotLayerView::EnsureSelectedStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 36 · prototype

```
void SDMMaterialSlotLayerView::EnsureSelectedStage()
```

[Разбор связанной реализации](symbols-0880.md#sym-879852)

<a id="sym-879875"></a>

## SDMMaterialSlotLayerView::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 39 · prototype

```
void SDMMaterialSlotLayerView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0880.md#sym-879853)

Комментарий исходника

```
~ Begin FUndoClient
```

<a id="sym-879876"></a>

## SDMMaterialSlotLayerView::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 40 · prototype

```
void SDMMaterialSlotLayerView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0880.md#sym-879854)

<a id="sym-879877"></a>

## SDMMaterialSlotLayerView::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 48 · prototype

```
void SDMMaterialSlotLayerView::BindCommands()
```

[Разбор связанной реализации](symbols-0880.md#sym-879855)

<a id="sym-879878"></a>

## SDMMaterialSlotLayerView::UnbindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 50 · prototype

```
void SDMMaterialSlotLayerView::UnbindCommands()
```

[Разбор связанной реализации](symbols-0880.md#sym-879856)

<a id="sym-879879"></a>

## SDMMaterialSlotLayerView::RegenerateItems

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 53 · prototype

```
void SDMMaterialSlotLayerView::RegenerateItems()
```

[Разбор связанной реализации](symbols-0880.md#sym-879857)

Комментарий исходника

```
List
```

<a id="sym-879880"></a>

## SDMMaterialSlotLayerView::OnGenerateLayerItemWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 55 · prototype

```
TSharedRef<ITableRow> SDMMaterialSlotLayerView::OnGenerateLayerItemWidget(TSharedPtr<FDMMaterialLayerReference> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0880.md#sym-879858)

<a id="sym-879881"></a>

## SDMMaterialSlotLayerView::OnLayerItemSelectionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 57 · prototype

```
void SDMMaterialSlotLayerView::OnLayerItemSelectionChanged(TSharedPtr<FDMMaterialLayerReference> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0880.md#sym-879859)

<a id="sym-879882"></a>

## SDMMaterialSlotLayerView::CreateLayerItemContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 59 · prototype

```
TSharedPtr<SWidget> SDMMaterialSlotLayerView::CreateLayerItemContextMenu()
```

[Разбор связанной реализации](symbols-0880.md#sym-879860)

<a id="sym-879883"></a>

## SDMMaterialSlotLayerView::WidgetFromLayerItem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 61 · prototype

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialSlotLayerView::WidgetFromLayerItem(const TSharedPtr<FDMMaterialLayerReference> & InItem) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879861)

<a id="sym-879884"></a>

## SDMMaterialSlotLayerView::CanSelectLayerStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 64 · prototype

```
bool SDMMaterialSlotLayerView::CanSelectLayerStage(EDMMaterialLayerStage InStageType) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879862)

Комментарий исходника

```
Commands
```

<a id="sym-879885"></a>

## SDMMaterialSlotLayerView::ExecuteSelectLayerStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 66 · prototype

```
void SDMMaterialSlotLayerView::ExecuteSelectLayerStage(EDMMaterialLayerStage InStageType)
```

[Разбор связанной реализации](symbols-0880.md#sym-879863)

<a id="sym-879886"></a>

## SDMMaterialSlotLayerView::CanMoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 68 · prototype

```
bool SDMMaterialSlotLayerView::CanMoveLayer(int32 InOffset) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879864)

<a id="sym-879887"></a>

## SDMMaterialSlotLayerView::ExecuteMoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 70 · prototype

```
void SDMMaterialSlotLayerView::ExecuteMoveLayer(int32 InOffset)
```

[Разбор связанной реализации](symbols-0880.md#sym-879865)

<a id="sym-879888"></a>

## SDMMaterialSlotLayerView::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 73 · prototype

```
void SDMMaterialSlotLayerView::OnUndo()
```

[Разбор связанной реализации](symbols-0880.md#sym-879866)

Комментарий исходника

```
Events
```

<a id="sym-879889"></a>

## SDMMaterialSlotLayerView::OnLayersUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialSlotLayerView.h, строка 75 · prototype

```
void SDMMaterialSlotLayerView::OnLayersUpdated(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0880.md#sym-879867)

<a id="sym-879890"></a>

## SDMMaterialStage::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 42 · function

```
void SDMMaterialStage::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-879891"></a>

## SDMMaterialStage::~SDMMaterialStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 46 · function

```
SDMMaterialStage::~SDMMaterialStage()
```

AST · строки 46–57

```
48 Если (!FDynamicMaterialModule::AreUObjectsSafe())
50   Завершает вызов без значения
53 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
55   Вызывает Settings->GetOnSettingsChanged().RemoveAll(this)
```

<a id="sym-879892"></a>

## SDMMaterialStage::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 59 · function

```
void SDMMaterialStage::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> & InSlotLayerItem,UDMMaterialStage * InStage)
```

AST · строки 59–165

```
62 Записывает в SlotLayerItemWeak значение InSlotLayerItem
63 Записывает в StageWeak значение InStage
65 Вызывает SetCanTick(false)
66 Вызывает SetCursor(EMouseCursor::Default)
68 Если (!IsValid(InStage))
70   Завершает вызов без значения
73 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
75 Если (!Settings)
77   Завершает вызов без значения
80 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> SlotLayerView = InSlotLayerItem->GetSlotLayerView();
82 Если (!SlotLayerView.IsValid())
84   Завершает вызов без значения
87 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotLayerView->GetSlotEditorWidget();
89 Если (!SlotEditorWidget.IsValid())
91   Завершает вызов без значения
94 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget();
96 Если (!EditorWidget.IsValid())
98   Завершает вызов без значения
101 Операция — ChildSlot [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMMaterialStage::OnAssetDraggedOver) .OnAssetsDropped(this, &SDMMaterialStage::OnAssetsDropped) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.5f)) .Padding(2.0f) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.AssetTileItem.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) .BorderBackgroundColor(FLinearColor::Transparent) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(PreviewImage, SDMMaterialComponentPreview, EditorWidget.ToSharedRef(), InStage) .PreviewSize(FVector2D(Settings->StagePreviewSize)) ] + SOverlay::Slot() .Padding(5.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(Settings->StagePreviewSize - 10.f)) .ColorAndOpacity(FStyleColors::AccentRed) .Visibility(this, &SDMMaterialStage::GetDisabledOverlayVisibility) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(1.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::White) .BorderImage(this, &SDMMaterialStage::GetBorderBrush) ] ] ] ]
154 Вызывает SetToolTip( SNew(SToolTip) .IsInteractive(false) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.Background")) [ SAssignNew(ToolTipImage, SDMMaterialComponentPreview, EditorWidget.ToSharedRef(), InStage) .PreviewSize(FVector2D(Settings->ThumbnailSize)) ] )
164 Вызывает Settings->GetOnSettingsChanged().AddSP(this, &SDMMaterialStage::OnSettingsUpdated)
```

<a id="sym-879893"></a>

## SDMMaterialStage::GetSlotLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 167 · function

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialStage::GetSlotLayerView() const
```

Возвращает результат SlotLayerItemWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает SlotLayerItemWeak.Pin()
```

<a id="sym-879894"></a>

## SDMMaterialStage::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 172 · function

```
UDMMaterialStage * SDMMaterialStage::GetStage() const
```

Возвращает результат StageWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает StageWeak.Get()
```

<a id="sym-879895"></a>

## SDMMaterialStage::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 177 · function

```
FReply SDMMaterialStage::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 177–203

```
179 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
181   Вызывает OnMouseButtonDown_Left()
182   Возвращает FReply::Handled()
185 Ветка препроцессора — #if UE_BUILD_DEBUG
186   Объявляет — else if (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton && InMouseEvent.IsShiftDown() && InMouseEvent.IsControlDown())
189   Если (PreviewImage.IsValid())
191     Если (UMaterial* PreviewMaterial = PreviewImage->GetPreviewMaterial())
193       Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
194       Вызывает AssetTools.OpenEditorForAssets({PreviewMaterial})
196       Возвращает FReply::Handled()
202 Возвращает FReply::Unhandled()
```

<a id="sym-879896"></a>

## SDMMaterialStage::OnMouseButtonUp

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 205 · function

```
FReply SDMMaterialStage::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 205–214

```
207 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
209   Вызывает OnMouseButtonUp_Right()
210   Возвращает FReply::Handled()
213 Возвращает FReply::Unhandled()
```

<a id="sym-879897"></a>

## SDMMaterialStage::IsStageSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 216 · function

```
bool SDMMaterialStage::IsStageSelected() const
```

AST · строки 216–261

```
218 Объявляет — UDMMaterialStage* Stage = GetStage();
220 Если (!Stage)
222   Возвращает false
225 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> SlotLayerItem = SlotLayerItemWeak.Pin();
227 Если (!SlotLayerItem.IsValid())
229   Возвращает false
232 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> SlotLayerView = SlotLayerItem->GetSlotLayerView();
234 Если (!SlotLayerView.IsValid())
236   Возвращает false
239 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotLayerView->GetSlotEditorWidget();
241 Если (!SlotEditorWidget.IsValid())
243   Возвращает false
246 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = SlotEditorWidget->GetEditorWidget();
248 Если (!EditorWidget.IsValid())
250   Возвращает false
253 Объявляет — TSharedPtr<SDMMaterialComponentEditor> ComponentEditorWidget = EditorWidget->GetComponentEditorWidget();
255 Если (!ComponentEditorWidget.IsValid())
257   Возвращает false
260 Возвращает ComponentEditorWidget->GetObject() == Stage
```

<a id="sym-879898"></a>

## SDMMaterialStage::GetBorderBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 263 · function

```
const FSlateBrush * SDMMaterialStage::GetBorderBrush() const
```

AST · строки 263–287

```
265 Объявляет — UDMMaterialStage* Stage = GetStage();
267 Если (!Stage)
269   Возвращает FDynamicMaterialEditorStyle::Get().GetBrush(TEXT("Stage.Inactive"))
272 Объявляет — FString BrushName = Stage->IsEnabled() ? TEXT("Stage.Enabled") : TEXT("Stage.Disabled");
276 Если (IsStageSelected())
278   Вызывает BrushName.Append(".Select")
281 Если (IsHovered())
283   Вызывает BrushName.Append(".Hover")
286 Возвращает FDynamicMaterialEditorStyle::Get().GetBrush(*BrushName)
```

<a id="sym-879899"></a>

## SDMMaterialStage::GetDisabledOverlayVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 289 · function

```
EVisibility SDMMaterialStage::GetDisabledOverlayVisibility() const
```

AST · строки 289–299

```
291 Если (UDMMaterialStage* Stage = GetStage())
293   Возвращает Stage->IsEnabled() ? EVisibility::Collapsed : EVisibility::HitTestInvisible
298 Возвращает EVisibility::Collapsed
```

<a id="sym-879900"></a>

## SDMMaterialStage::OnSettingsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 302 · function

```
void SDMMaterialStage::OnSettingsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 302–327

```
304 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
306 Если (!Settings)
308   Завершает вызов без значения
311 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
313 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, StagePreviewSize))
315   Если (PreviewImage.IsValid())
317     Вызывает PreviewImage->SetPreviewSize(FVector2D(Settings->StagePreviewSize))
320 Иначе
320   Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, ThumbnailSize))
322     Если (ToolTipImage.IsValid())
324       Вызывает ToolTipImage->SetPreviewSize(FVector2D(Settings->ThumbnailSize))
```

<a id="sym-879901"></a>

## SDMMaterialStage::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 329 · function

```
bool SDMMaterialStage::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

AST · строки 329–361

```
331 Объявляет — UDMMaterialStage* Stage = GetStage();
333 Если (!Stage || !Stage->IsEnabled())
335   Возвращает false
338 Объявляет — const TArray<UClass*> AllowedClasses = { UTexture::StaticClass() };
342 Перебор — for (const FAssetData& Asset : InAssets)
344   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
346   Если (!AssetClass)
348     Переходит к следующей итерации — continue;
351   Перебор — for (UClass* AllowedClass : AllowedClasses)
353     Если (AssetClass->IsChildOf(AllowedClass))
355       Возвращает true
360 Возвращает false
```

<a id="sym-879902"></a>

## SDMMaterialStage::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 363 · function

```
void SDMMaterialStage::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

AST · строки 363–380

```
365 Перебор — for (const FAssetData& Asset : InAssets)
367   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
369   Если (!AssetClass)
371     Переходит к следующей итерации — continue;
374   Если (AssetClass->IsChildOf(UTexture::StaticClass()))
376     Вызывает HandleDrop_Texture(Cast<UTexture>(Asset.GetAsset()))
377     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879903"></a>

## SDMMaterialStage::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 382 · function

```
void SDMMaterialStage::HandleDrop_Texture(UTexture * InTexture)
```

AST · строки 382–467

```
384 Объявляет — UDMMaterialStage* Stage = GetStage();
386 Если (!Stage || !Stage->IsEnabled())
388   Завершает вызов без значения
391 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DragTextureOntoStage", "Drag Texture onto Stage"), !FDMInitializationGuard::IsInitializing());
392 Объявляет — UDMMaterialValueTexture* TextureValue = nullptr;
394 Вызывает Stage->Modify()
396 Объявляет — UDMMaterialStageSource* StageSource = Stage->GetSource();
397 Вызывает StageSource->Modify()
399 Если (StageSource->IsA<UDMMaterialStageBlend>())
401   Объявляет — UDMMaterialStageInputExpression* NewInput = UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
410   Объявляет — UDMMaterialSubStage* SubStage = NewInput->GetSubStage();
412   Объявляет — UDMMaterialStageInputValue* NewInputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
420   Записывает в TextureValue значение Cast<UDMMaterialValueTexture>(NewInputValue->GetValue())
422 Иначе
422   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
424     Объявляет — const bool bHasAlpha = UE::DynamicMaterial::Private::HasAlpha(InTexture);
426     Объявляет — UDMMaterialStageInputExpression* NewInput = UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), 2, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, bHasAlpha ? 1 : 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
435     Объявляет — UDMMaterialSubStage* SubStage = NewInput->GetSubStage();
437     Объявляет — UDMMaterialStageInputValue* NewInputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
445     Записывает в TextureValue значение Cast<UDMMaterialValueTexture>(NewInputValue->GetValue())
447   Иначе
449     Объявляет — UDMMaterialStageExpression* NewExpression = Stage->ChangeSource<UDMMaterialStageExpressionTextureSample>();
451     Объявляет — UDMMaterialStageInputValue* NewInputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
459     Записывает в TextureValue значение Cast<UDMMaterialValueTexture>(NewInputValue->GetValue())
462 Если (TextureValue)
464   Вызывает TextureValue->Modify()
465   Вызывает TextureValue->SetValue(InTexture)
```

<a id="sym-879904"></a>

## SDMMaterialStage::OnMouseButtonDown_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 469 · function

```
void SDMMaterialStage::OnMouseButtonDown_Left()
```

AST · строки 469–500

```
471 Объявляет — UDMMaterialStage* Stage = GetStage();
473 Если (!Stage)
475   Завершает вызов без значения
478 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> SlotLayerItem = SlotLayerItemWeak.Pin();
480 Если (!SlotLayerItem.IsValid())
482   Завершает вызов без значения
485 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> SlotLayerView = SlotLayerItem->GetSlotLayerView();
487 Если (!SlotLayerView.IsValid())
489   Завершает вызов без значения
492 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotLayerView->GetSlotEditorWidget();
494 Если (!SlotEditorWidget.IsValid())
496   Завершает вызов без значения
499 Вызывает SlotEditorWidget->TriggerStageSelectionChange(SlotLayerItem.ToSharedRef(), Stage)
```

<a id="sym-879905"></a>

## SDMMaterialStage::OnMouseButtonUp_Right

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.cpp, строка 502 · function

```
void SDMMaterialStage::OnMouseButtonUp_Right()
```

AST · строки 502–541

```
504 Объявляет — UDMMaterialStage* Stage = GetStage();
506 Если (!Stage)
508   Завершает вызов без значения
511 Объявляет — TSharedPtr<SDMMaterialSlotLayerItem> SlotLayerItem = SlotLayerItemWeak.Pin();
513 Если (!SlotLayerItem.IsValid())
515   Завершает вызов без значения
518 Объявляет — TSharedPtr<SDMMaterialSlotLayerView> SlotLayerView = SlotLayerItem->GetSlotLayerView();
520 Если (!SlotLayerView.IsValid())
522   Завершает вызов без значения
525 Объявляет — TSharedPtr<SDMMaterialSlotEditor> SlotEditorWidget = SlotLayerView->GetSlotEditorWidget();
527 Если (!SlotEditorWidget.IsValid())
529   Завершает вызов без значения
532 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
534 Вызывает SlateApplication.PushMenu( SharedThis(this), FWidgetPath(), FDMMaterialStageMenus::GenerateStageMenu(SlotEditorWidget.ToSharedRef(), SharedThis(this)), SlateApplication.GetCursorPos(), FPopupTransitionEffect::ContextMenu )
```

<a id="sym-879906"></a>

## SDMMaterialStage::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 19 · function

```
SDMMaterialStage::SLATE_DECLARE_WIDGET(SDMMaterialStage,SCompoundWidget)
```

Границы Ctags · строки 19–21

```
21 Пустое тело функции.
```

<a id="sym-879907"></a>

## SDMMaterialStage::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 27 · prototype

```
void SDMMaterialStage::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialSlotLayerItem> & InSlotLayerItem,UDMMaterialStage * InStage)
```

[Разбор связанной реализации](symbols-0880.md#sym-879892)

<a id="sym-879908"></a>

## SDMMaterialStage::GetSlotLayerView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 29 · prototype

```
TSharedPtr<SDMMaterialSlotLayerItem> SDMMaterialStage::GetSlotLayerView() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879893)

<a id="sym-879909"></a>

## SDMMaterialStage::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 31 · prototype

```
UDMMaterialStage * SDMMaterialStage::GetStage() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879894)

<a id="sym-879910"></a>

## SDMMaterialStage::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 34 · prototype

```
FReply SDMMaterialStage::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879895)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-879911"></a>

## SDMMaterialStage::OnMouseButtonUp

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 35 · prototype

```
FReply SDMMaterialStage::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879896)

<a id="sym-879912"></a>

## SDMMaterialStage::IsStageSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 44 · prototype

```
bool SDMMaterialStage::IsStageSelected() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879897)

<a id="sym-879913"></a>

## SDMMaterialStage::GetBorderBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 46 · prototype

```
const FSlateBrush * SDMMaterialStage::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879898)

<a id="sym-879914"></a>

## SDMMaterialStage::GetDisabledOverlayVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 48 · prototype

```
EVisibility SDMMaterialStage::GetDisabledOverlayVisibility() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879899)

<a id="sym-879915"></a>

## SDMMaterialStage::OnSettingsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 50 · prototype

```
void SDMMaterialStage::OnSettingsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879900)

<a id="sym-879916"></a>

## SDMMaterialStage::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 53 · prototype

```
bool SDMMaterialStage::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879901)

Комментарий исходника

```
Drag and drop.
```

<a id="sym-879917"></a>

## SDMMaterialStage::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 55 · prototype

```
void SDMMaterialStage::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879902)

<a id="sym-879918"></a>

## SDMMaterialStage::HandleDrop_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 57 · prototype

```
void SDMMaterialStage::HandleDrop_Texture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0880.md#sym-879903)

<a id="sym-879919"></a>

## SDMMaterialStage::OnMouseButtonDown_Left

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 59 · prototype

```
void SDMMaterialStage::OnMouseButtonDown_Left()
```

[Разбор связанной реализации](symbols-0880.md#sym-879904)

<a id="sym-879920"></a>

## SDMMaterialStage::OnMouseButtonUp_Right

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Editor/SlotEditor/SDMMaterialStage.h, строка 61 · prototype

```
void SDMMaterialStage::OnMouseButtonUp_Right()
```

[Разбор связанной реализации](symbols-0880.md#sym-879905)

<a id="sym-879921"></a>

## SDMActorMaterialSelector::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 26 · function

```
void SDMActorMaterialSelector::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-879922"></a>

## SDMActorMaterialSelector::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 30 · function

```
void SDMActorMaterialSelector::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget,AActor * InActor,TArray<FDMObjectMaterialProperty> && InActorProperties)
```

AST · строки 30–50

```
33 Записывает в DesignerWidgetWeak значение InDesignerWidget
34 Записывает в ActorWeak значение InActor
35 Записывает в ActorProperties значение MoveTemp(InActorProperties)
37 Вызывает SetCanTick(false)
39 Операция — ChildSlot [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(10.f) [ ActorProperties.IsEmpty() ? CreateNoPropertiesLayout() : CreateSelectorLayout() ] ]
```

<a id="sym-879923"></a>

## SDMActorMaterialSelector::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 52 · function

```
TSharedPtr<SDMMaterialDesigner> SDMActorMaterialSelector::GetDesignerWidget() const
```

Возвращает результат DesignerWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает DesignerWidgetWeak.Pin()
```

<a id="sym-879924"></a>

## SDMActorMaterialSelector::CreateSelectorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 57 · function

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateSelectorLayout()
```

AST · строки 57–124

```
59 Объявляет — AActor* Actor = ActorWeak.Get();
61 Объявляет — TSharedRef<SVerticalBox> ListOuter = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 20.0f, 0.0f, 20.0f) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "ActorNameBig") .Text(Actor ? FText::FromString(Actor->GetActorLabel()) : FText::GetEmpty()) ];
73 Объявляет — const UObject* CurrentOuter = nullptr;
75 Цикл — for (int32 Index = 0; Index < ActorProperties.Num(); ++Index)
77   Объявляет — const FDMObjectMaterialProperty& ActorMaterialProperty = ActorProperties[Index];
79   Если (!ActorMaterialProperty.IsValid())
81     Переходит к следующей итерации — continue;
84   Объявляет — const UObject* Outer = ActorMaterialProperty.GetOuter();
86   Если (!IsValid(Outer))
88     Переходит к следующей итерации — continue;
91   Если (Outer != CurrentOuter)
93     Операция — ListOuter->AddSlot() .AutoHeight() .Padding(0.f, CurrentOuter == nullptr ? 0.f : 10.f, 0.f, 5.f) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "ComponentNameBig") .Text(FText::FromString(Outer->GetName())) ]
102     Записывает в CurrentOuter значение Outer
105   Операция — ListOuter->AddSlot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) [ CreateActorMaterialPropertyEntry(Index, Cast<UPrimitiveComponent>(ActorMaterialProperty.GetOuter())) ]
113 Если (ListOuter->NumSlots() == 1)
115   Возвращает CreateNoPropertiesLayout()
118 Возвращает SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() [ ListOuter ]
```

<a id="sym-879925"></a>

## SDMActorMaterialSelector::CreateNoPropertiesLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 126 · function

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateNoPropertiesLayout()
```

AST · строки 126–133

```
128 Возвращает SNew(STextBlock) .Justification(ETextJustify::Center) .AutoWrapText(true) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(LOCTEXT("NoMaterialSlot", "\n\nThe selected actor contains no primitive components with material slots."))
```

<a id="sym-879926"></a>

## SDMActorMaterialSelector::CreateActorMaterialPropertyEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 135 · function

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateActorMaterialPropertyEntry(int32 InActorPropertyIndex,UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 135–193

```
137 Объявляет — const FDMObjectMaterialProperty& ActorMaterialProperty = ActorProperties[InActorPropertyIndex];
139 Объявляет — constexpr int32 ThumbnailSize = 48;
141 Объявляет — UMaterialInterface* Material = InPrimitiveComponent ? InPrimitiveComponent->GetMaterial(ActorMaterialProperty.GetIndex()) : ActorMaterialProperty.GetMaterialInterface();
145 Объявляет — TSharedRef<FAssetThumbnail> Thumbnail = MakeShared<FAssetThumbnail>( Material, ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool() );
152 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
153 Записывает в ThumbnailConfig.GenericThumbnailSize значение ThumbnailSize
155 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 5.f, 5.f, 5.f) .VAlign(EVerticalAlignment::VAlign_Center) [ Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 5.f, 0.5, 5.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f, 0.f, 5.f) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(ActorMaterialProperty.GetPropertyName(true)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(SButton) .ContentPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .OnClicked(this, &SDMActorMaterialSelector::OnCreateMaterialButtonClicked, InActorPropertyIndex) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(LOCTEXT("CreateMaterial", "Create Material")) ] ] ]
```

<a id="sym-879927"></a>

## SDMActorMaterialSelector::OnCreateMaterialButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.cpp, строка 195 · function

```
FReply SDMActorMaterialSelector::OnCreateMaterialButtonClicked(int32 InActorPropertyIndex)
```

AST · строки 195–224

```
197 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = DesignerWidgetWeak.Pin();
199 Если (!DesignerWidget.IsValid())
201   Возвращает FReply::Handled()
204 Если (!ActorProperties.IsValidIndex(InActorPropertyIndex))
206   Возвращает FReply::Handled()
209 Объявляет — const FDMScopedUITransaction Transaction(LOCTEXT("CreateMaterialDesignerMaterialInActor", "Create Material Designer Material in Actor"));
211 Если (UObject* Outer = ActorProperties[InActorPropertyIndex].GetOuter())
213   Вызывает Outer->Modify()
216 Объявляет — UDynamicMaterialModel* NewMaterialModel = UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject(ActorProperties[InActorPropertyIndex]);
218 Если (NewMaterialModel)
220   Вызывает DesignerWidget->OnObjectMaterialPropertySelected(ActorProperties[InActorPropertyIndex])
223 Возвращает FReply::Handled()
```

<a id="sym-879928"></a>

## SDMActorMaterialSelector::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 18 · function

```
SDMActorMaterialSelector::SLATE_DECLARE_WIDGET(SDMActorMaterialSelector,SCompoundWidget)
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-879929"></a>

## SDMActorMaterialSelector::~SDMActorMaterialSelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 23 · prototype

```
SLATE_END_ARGS () SDMActorMaterialSelector::~SDMActorMaterialSelector()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-879930"></a>

## SDMActorMaterialSelector::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 25 · prototype

```
void SDMActorMaterialSelector::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget,AActor * InActor,TArray<FDMObjectMaterialProperty> && InActorProperties)
```

[Разбор связанной реализации](symbols-0880.md#sym-879922)

<a id="sym-879931"></a>

## SDMActorMaterialSelector::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 28 · prototype

```
TSharedPtr<SDMMaterialDesigner> SDMActorMaterialSelector::GetDesignerWidget() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879923)

<a id="sym-879932"></a>

## SDMActorMaterialSelector::CreateSelectorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 35 · prototype

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateSelectorLayout()
```

[Разбор связанной реализации](symbols-0880.md#sym-879924)

<a id="sym-879933"></a>

## SDMActorMaterialSelector::CreateNoPropertiesLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 37 · prototype

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateNoPropertiesLayout()
```

[Разбор связанной реализации](symbols-0880.md#sym-879925)

<a id="sym-879934"></a>

## SDMActorMaterialSelector::CreateActorMaterialPropertyEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 39 · prototype

```
TSharedRef<SWidget> SDMActorMaterialSelector::CreateActorMaterialPropertyEntry(int32 InActorPropertyIndex,UPrimitiveComponent * InPrimitiveComponent=nullptr)
```

[Разбор связанной реализации](symbols-0880.md#sym-879926)

<a id="sym-879935"></a>

## SDMActorMaterialSelector::OnCreateMaterialButtonClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMActorMaterialSelector.h, строка 41 · prototype

```
FReply SDMActorMaterialSelector::OnCreateMaterialButtonClicked(int32 InActorPropertyIndex)
```

[Разбор связанной реализации](symbols-0880.md#sym-879927)

<a id="sym-879936"></a>

## SDMMaterialDesigner::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 29 · function

```
void SDMMaterialDesigner::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-879937"></a>

## SDMMaterialDesigner::~SDMMaterialDesigner

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 33 · function

```
SDMMaterialDesigner::~SDMMaterialDesigner()
```

AST · строки 33–44

```
35 Если (!FDynamicMaterialModule::AreUObjectsSafe())
37   Завершает вызов без значения
40 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
42   Вызывает Settings->GetOnSettingsChanged().RemoveAll(this)
```

<a id="sym-879938"></a>

## SDMMaterialDesigner::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 46 · function

```
void SDMMaterialDesigner::Construct(const FArguments & InArgs)
```

AST · строки 46–58

```
48 Вызывает SetCanTick(true)
50 Записывает в ContentSlot значение TDMWidgetSlot<SWidget>(SharedThis(this), 0, SNullWidget::NullWidget)
52 Вызывает SetSelectPromptView()
54 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
56   Вызывает Settings->GetOnSettingsChanged().AddSP(this, &SDMMaterialDesigner::OnSettingsChanged)
```

<a id="sym-879939"></a>

## SDMMaterialDesigner::OpenMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 60 · function

```
bool SDMMaterialDesigner::OpenMaterialModelBase(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 60–69

```
62 Если (IsValid(InMaterialModelBase) && UDMMaterialModelFunctionLibrary::IsModelValid(InMaterialModelBase))
64   Вызывает OpenMaterialModelBase_Internal(InMaterialModelBase)
65   Возвращает true
68 Возвращает false
```

<a id="sym-879940"></a>

## SDMMaterialDesigner::OpenMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 71 · function

```
bool SDMMaterialDesigner::OpenMaterialInstance(UDynamicMaterialInstance * InMaterialInstance)
```

AST · строки 71–83

```
73 Если (IsValid(InMaterialInstance))
75   Если (UDynamicMaterialModelBase* MaterialModelBase = InMaterialInstance->GetMaterialModelBase())
77     Вызывает OpenMaterialModelBase(MaterialModelBase)
78     Возвращает true
82 Возвращает false
```

<a id="sym-879941"></a>

## SDMMaterialDesigner::OpenObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 85 · function

```
bool SDMMaterialDesigner::OpenObjectMaterialProperty(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

AST · строки 85–94

```
87 Если (InObjectMaterialProperty.IsValid())
89   Вызывает OpenObjectMaterialProperty_Internal(InObjectMaterialProperty)
90   Возвращает true
93 Возвращает false
```

<a id="sym-879942"></a>

## SDMMaterialDesigner::OpenActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 96 · function

```
bool SDMMaterialDesigner::OpenActor(AActor * InActor)
```

AST · строки 96–105

```
98 Если (IsValid(InActor))
100   Вызывает OpenActor_Internal(InActor)
101   Возвращает true
104 Возвращает false
```

<a id="sym-879943"></a>

## SDMMaterialDesigner::ShowSelectPrompt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 107 · function

```
void SDMMaterialDesigner::ShowSelectPrompt()
```

Передаёт управление SetSelectPromptView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает SetSelectPromptView()
```

<a id="sym-879944"></a>

## SDMMaterialDesigner::Empty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 112 · function

```
void SDMMaterialDesigner::Empty()
```

Передаёт управление SetEmptyView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает SetEmptyView()
```

<a id="sym-879945"></a>

## SDMMaterialDesigner::OnMaterialModelBaseSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 117 · function

```
void SDMMaterialDesigner::OnMaterialModelBaseSelected(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 117–123

```
119 Если (ShouldFollowSelection())
121   Вызывает OpenMaterialModelBase(InMaterialModelBase)
```

<a id="sym-879946"></a>

## SDMMaterialDesigner::OnMaterialInstanceSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 125 · function

```
void SDMMaterialDesigner::OnMaterialInstanceSelected(UDynamicMaterialInstance * InMaterialInstance)
```

AST · строки 125–131

```
127 Если (ShouldFollowSelection())
129   Вызывает OpenMaterialModelBase(InMaterialInstance->GetMaterialModel())
```

<a id="sym-879947"></a>

## SDMMaterialDesigner::OnObjectMaterialPropertySelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 133 · function

```
void SDMMaterialDesigner::OnObjectMaterialPropertySelected(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

AST · строки 133–139

```
135 Если (ShouldFollowSelection())
137   Вызывает OpenObjectMaterialProperty(InObjectMaterialProperty)
```

<a id="sym-879948"></a>

## SDMMaterialDesigner::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 141 · function

```
void SDMMaterialDesigner::OnActorSelected(AActor * InActor)
```

AST · строки 141–147

```
143 Если (ShouldFollowSelection())
145   Вызывает OpenActor(InActor)
```

<a id="sym-879949"></a>

## SDMMaterialDesigner::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 149 · function

```
UDynamicMaterialModelBase * SDMMaterialDesigner::GetOriginalMaterialModelBase() const
```

AST · строки 149–167

```
151 Если (!Content.IsValid())
153   Возвращает nullptr
156 Если (Content->GetWidgetClass().GetWidgetType() == SDMMaterialEditor::StaticWidgetClass().GetWidgetType())
158   Возвращает StaticCastSharedPtr<SDMMaterialEditor>(Content)->GetOriginalMaterialModelBase()
161 Если (Content->GetWidgetClass().GetWidgetType() == SDMMaterialWizard::StaticWidgetClass().GetWidgetType())
163   Возвращает StaticCastSharedPtr<SDMMaterialWizard>(Content)->GetMaterialModel()
166 Возвращает nullptr
```

<a id="sym-879950"></a>

## SDMMaterialDesigner::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 169 · function

```
void SDMMaterialDesigner::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 169–177

```
171 Если (Content.IsValid() && Content->GetWidgetClass().GetWidgetType() == SDMMaterialEditor::StaticWidgetClass().GetWidgetType())
173   Вызывает StaticCastSharedPtr<SDMMaterialEditor>(Content)->Validate()
176 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-879951"></a>

## SDMMaterialDesigner::OpenMaterialModelBase_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 179 · function

```
void SDMMaterialDesigner::OpenMaterialModelBase_Internal(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 179–188

```
181 Если (NeedsWizard(InMaterialModelBase))
183   Вызывает SetWizardView(Cast<UDynamicMaterialModel>(InMaterialModelBase))
184   Завершает вызов без значения
187 Вызывает SetEditorView(InMaterialModelBase)
```

<a id="sym-879952"></a>

## SDMMaterialDesigner::OpenObjectMaterialProperty_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 190 · function

```
void SDMMaterialDesigner::OpenObjectMaterialProperty_Internal(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

AST · строки 190–207

```
192 Если (UDynamicMaterialModelBase* ModelBase = InObjectMaterialProperty.GetMaterialModelBase())
194   Если (NeedsWizard(ModelBase))
196     Вызывает SetWizardView(InObjectMaterialProperty)
198   Иначе
200     Вызывает SetEditorView(InObjectMaterialProperty)
203 Иначе
205   Вызывает SetWizardView(InObjectMaterialProperty)
```

<a id="sym-879953"></a>

## SDMMaterialDesigner::OpenActor_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 209 · function

```
void SDMMaterialDesigner::OpenActor_Internal(AActor * InActor)
```

AST · строки 209–238

```
211 Вызывает SetWidget(SNullWidget::NullWidget, /* Include Drop Target */ true)
213 Объявляет — TArray<FDMObjectMaterialProperty> ActorProperties = UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties(InActor);
215 Если (ActorProperties.IsEmpty())
217   Вызывает SetSelectPromptView()
218   Завершает вызов без значения
221 Перебор — for (const FDMObjectMaterialProperty& MaterialProperty : ActorProperties)
223   Если (MaterialProperty.GetMaterialModelBase())
225     Вызывает OpenObjectMaterialProperty(MaterialProperty)
226     Завершает вызов без значения
230 Если (ActorProperties.Num() == 1)
232   Вызывает OpenObjectMaterialProperty_Internal(ActorProperties[0])
234 Иначе
236   Вызывает SetMaterialSelectorView(InActor, MoveTemp(ActorProperties))
```

<a id="sym-879954"></a>

## SDMMaterialDesigner::SetEmptyView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 240 · function

```
void SDMMaterialDesigner::SetEmptyView()
```

Передаёт управление SetWidget с аргументами SNullWidget::NullWidget, /* Include drop target */ true. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает SetWidget(SNullWidget::NullWidget, /* Include drop target */ true)
```

<a id="sym-879955"></a>

## SDMMaterialDesigner::SetSelectPromptView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 245 · function

```
void SDMMaterialDesigner::SetSelectPromptView()
```

AST · строки 245–248

```
247 Вызывает SetWidget(SNew(SDMMaterialSelectPrompt), /* Include Drop Target */ true)
```

<a id="sym-879956"></a>

## SDMMaterialDesigner::SetMaterialSelectorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 250 · function

```
void SDMMaterialDesigner::SetMaterialSelectorView(AActor * InActor,TArray<FDMObjectMaterialProperty> && InActorProperties)
```

AST · строки 250–260

```
252 Объявляет — TSharedRef<SDMActorMaterialSelector> Selector = SNew( SDMActorMaterialSelector, SharedThis(this), InActor, Forward<TArray<FDMObjectMaterialProperty>>(InActorProperties) );
259 Вызывает SetWidget(Selector, /* Include Drop Target */ true)
```

<a id="sym-879957"></a>

## SDMMaterialDesigner::SetWizardView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 262 · function

```
void SDMMaterialDesigner::SetWizardView(UDynamicMaterialModel * InMaterialModel)
```

AST · строки 262–268

```
264 Объявляет — TSharedRef<SDMMaterialWizard> Wizard = SNew(SDMMaterialWizard, SharedThis(this)) .MaterialModel(InMaterialModel);
267 Вызывает SetWidget(Wizard, /* Include Drop Target */ true)
```

<a id="sym-879958"></a>

## SDMMaterialDesigner::SetWizardView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 270 · function

```
void SDMMaterialDesigner::SetWizardView(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

AST · строки 270–276

```
272 Объявляет — TSharedRef<SDMMaterialWizard> Wizard = SNew(SDMMaterialWizard, SharedThis(this)) .MaterialProperty(InObjectMaterialProperty);
275 Вызывает SetWidget(Wizard, /* Include Drop Target */ true)
```

<a id="sym-879959"></a>

## SDMMaterialDesigner::SetEditorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 278 · function

```
void SDMMaterialDesigner::SetEditorView(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 278–288

```
280 Объявляет — EDMMaterialEditorLayout Layout = EDMMaterialEditorLayout::Left;
282 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
284   Записывает в Layout значение Settings->Layout
287 Вызывает SetEditorLayout(Layout, InMaterialModelBase, nullptr)
```

<a id="sym-879960"></a>

## SDMMaterialDesigner::SetEditorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 290 · function

```
void SDMMaterialDesigner::SetEditorView(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

AST · строки 290–300

```
292 Объявляет — EDMMaterialEditorLayout Layout = EDMMaterialEditorLayout::Left;
294 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
296   Записывает в Layout значение Settings->Layout
299 Вызывает SetEditorLayout(Layout, InObjectMaterialProperty, nullptr)
```

<a id="sym-879961"></a>

## SDMMaterialDesigner::SetWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 302 · function

```
void SDMMaterialDesigner::SetWidget(const TSharedRef<SWidget> & InWidget,bool bInIncludeAssetDropTarget)
```

AST · строки 302–325

```
304 Записывает в Content значение InWidget
306 Если (!bInIncludeAssetDropTarget)
308   Операция — ContentSlot << InWidget
310 Иначе
312   Объявляет — TSharedRef<SAssetDropTarget> DropTarget = SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMMaterialDesigner::OnAssetDraggedOver) .OnAssetsDropped(this, &SDMMaterialDesigner::OnAssetsDropped) .bSupportsMultiDrop(true) [ InWidget ];
320   Объявляет — using namespace UE::DynamicMaterialEditor::Private;
321   Вызывает DropTarget::SetInvalidColor(&DropTarget.Get(), FStyleColors::Transparent)
323   Операция — ContentSlot << DropTarget
```

<a id="sym-879962"></a>

## SDMMaterialDesigner::IsFollowingSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 327 · function

```
bool SDMMaterialDesigner::IsFollowingSelection()
```

AST · строки 327–335

```
329 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
331   Возвращает Settings->bFollowSelection
334 Возвращает false
```

<a id="sym-879963"></a>

## SDMMaterialDesigner::NeedsWizard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 337 · function

```
bool SDMMaterialDesigner::NeedsWizard(UDynamicMaterialModelBase * InMaterialModelBase) const
```

AST · строки 337–351

```
339 Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(InMaterialModelBase))
341   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
343     Если (EditorOnlyData->NeedsWizard())
345       Возвращает true
350 Возвращает false
```

<a id="sym-879964"></a>

## SDMMaterialDesigner::ShouldFollowSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 353 · function

```
bool SDMMaterialDesigner::ShouldFollowSelection() const
```

AST · строки 353–356

```
355 Возвращает IsFollowingSelection() || !GetOriginalMaterialModelBase()
```

<a id="sym-879965"></a>

## SDMMaterialDesigner::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 358 · function

```
bool SDMMaterialDesigner::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

AST · строки 358–408

```
360 Объявляет — TArray<UClass*> AllowedClasses = { AActor::StaticClass(), UDynamicMaterialModelBase::StaticClass(), UDynamicMaterialInstance::StaticClass() };
366 Объявляет — const bool bIsEditor = Content.IsValid() && Content->GetWidgetClass().GetWidgetType() == SDMMaterialEditor::StaticWidgetClass().GetWidgetType();
369 Объявляет — const bool bIsWizard = Content.IsValid() && Content->GetWidgetClass().GetWidgetType() == SDMMaterialWizard::StaticWidgetClass().GetWidgetType();
372 Если (bIsEditor || bIsWizard)
374   Вызывает AllowedClasses.Add(UDMTextureSet::StaticClass())
377 Объявляет — TArray<FAssetData> DroppedTextures;
379 Перебор — for (const FAssetData& Asset : InAssets)
381   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
383   Если (!AssetClass)
385     Переходит к следующей итерации — continue;
388   Перебор — for (UClass* AllowedClass : AllowedClasses)
390     Если (AssetClass->IsChildOf(AllowedClass))
392       Возвращает true
396   Если (AssetClass->IsChildOf(UTexture::StaticClass()))
398     Вызывает DroppedTextures.Add(Asset)
402 Если ((bIsEditor || bIsWizard) && DroppedTextures.Num() > 1)
404   Возвращает true
407 Возвращает false
```

<a id="sym-879966"></a>

## SDMMaterialDesigner::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 410 · function

```
void SDMMaterialDesigner::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

AST · строки 410–481

```
412 Объявляет — TArray<FAssetData> DroppedTextures;
414 Объявляет — const bool bIsEditor = Content.IsValid() && Content->GetWidgetClass().GetWidgetType() == SDMMaterialEditor::StaticWidgetClass().GetWidgetType();
417 Объявляет — const bool bIsWizard = Content.IsValid() && Content->GetWidgetClass().GetWidgetType() == SDMMaterialWizard::StaticWidgetClass().GetWidgetType();
420 Перебор — for (const FAssetData& Asset : InAssets)
422   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
424   Если (!AssetClass)
426     Переходит к следующей итерации — continue;
429   Если (AssetClass->IsChildOf(AActor::StaticClass()))
431     Если (OpenActor(Cast<AActor>(Asset.GetAsset())))
433       Завершает вызов без значения
436   Иначе
436     Если (AssetClass->IsChildOf(UDynamicMaterialModelBase::StaticClass()))
438       Если (OpenMaterialModelBase(Cast<UDynamicMaterialModelBase>(Asset.GetAsset())))
440         Завершает вызов без значения
443     Иначе
443       Если (AssetClass->IsChildOf(UDynamicMaterialInstance::StaticClass()))
445         Если (OpenMaterialInstance(Cast<UDynamicMaterialInstance>(Asset.GetAsset())))
447           Завершает вызов без значения
450       Иначе
450         Если (AssetClass->IsChildOf(UTexture::StaticClass()))
452           Вызывает DroppedTextures.Add(Asset)
454         Иначе
454           Если (AssetClass->IsChildOf(UDMTextureSet::StaticClass()))
456             Если (bIsEditor)
458               Вызывает StaticCastSharedPtr<SDMMaterialEditor>(Content)->HandleDrop_TextureSet(Cast<UDMTextureSet>(Asset.GetAsset()))
459               Завершает вызов без значения
462             Если (bIsWizard)
464               Вызывает StaticCastSharedPtr<SDMMaterialWizard>(Content)->HandleDrop_TextureSet(Cast<UDMTextureSet>(Asset.GetAsset()))
465               Завершает вызов без значения
470 Если (DroppedTextures.Num() > 1)
472   Если (bIsEditor)
474     Вызывает StaticCastSharedPtr<SDMMaterialEditor>(Content)->HandleDrop_CreateTextureSet(DroppedTextures)
476   Иначе
476     Если (bIsWizard)
478       Вызывает StaticCastSharedPtr<SDMMaterialWizard>(Content)->HandleDrop_CreateTextureSet(DroppedTextures)
```

<a id="sym-879967"></a>

## SDMMaterialDesigner::OnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 483 · function

```
void SDMMaterialDesigner::OnSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 483–496

```
485 Если (!Content.IsValid() || Content->GetWidgetClass().GetWidgetType() != SDMMaterialEditor::StaticWidgetClass().GetWidgetType())
487   Завершает вызов без значения
490 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
492 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, Layout))
494   Вызывает OnLayoutChanged()
```

<a id="sym-879968"></a>

## SDMMaterialDesigner::OnLayoutChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 498 · function

```
void SDMMaterialDesigner::OnLayoutChanged()
```

AST · строки 498–563

```
500 Объявляет — UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>();
502 Если (!Settings)
504   Завершает вызов без значения
508 Объявляет — TSharedPtr<SDMMaterialEditor> CurrentEditor = StaticCastSharedRef<SDMMaterialEditor>(Content.ToSharedRef());
510 Объявляет — UDynamicMaterialModelBase* OriginalMaterialModelBase = CurrentEditor->GetOriginalMaterialModelBase();
511 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = CurrentEditor->GetPreviewMaterialModelBase();
512 Объявляет — const FDMObjectMaterialProperty* MaterialObjectProperty = CurrentEditor->GetMaterialObjectProperty();
513 Объявляет — EDMMaterialEditorMode EditorMode = CurrentEditor->GetEditMode();
514 Объявляет — EDMMaterialPropertyType SelectedProperty = CurrentEditor->GetSelectedPropertyType();
515 Объявляет — UDMMaterialComponent* EditedComponent = nullptr;
517 Если (EditorMode == EDMMaterialEditorMode::EditSlot)
519   Если (TSharedPtr<SDMMaterialComponentEditor> ComponentEditorWidget = CurrentEditor->GetComponentEditorWidget())
521     Записывает в EditedComponent значение ComponentEditorWidget->GetComponent()
525 Если (MaterialObjectProperty)
527   Если (!SetEditorLayout(Settings->Layout, *MaterialObjectProperty, PreviewMaterialModelBase))
529     Завершает вызов без значения
532 Иначе
534   Если (!SetEditorLayout(Settings->Layout, OriginalMaterialModelBase, PreviewMaterialModelBase))
536     Завершает вызов без значения
540 Объявляет — TSharedRef<SDMMaterialEditor> NewEditor = StaticCastSharedRef<SDMMaterialEditor>(Content.ToSharedRef());
542 Выбор ветви — switch (EditorMode)
544   Ветка default
545   Ветка EDMMaterialEditorMode::GlobalSettings
546     Вызывает NewEditor->EditGlobalSettings()
547     Выходит из ближайшего цикла или switch — break;
549   Ветка EDMMaterialEditorMode::Properties
550     Вызывает NewEditor->EditProperties()
551     Выходит из ближайшего цикла или switch — break;
553   Ветка EDMMaterialEditorMode::EditSlot
554     Вызывает NewEditor->SelectProperty(SelectedProperty)
556     Если (EditedComponent)
558       Вызывает NewEditor->EditComponent(EditedComponent)
561     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-879969"></a>

## SDMMaterialDesigner::SetEditorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 565 · function

```
bool SDMMaterialDesigner::SetEditorLayout(EDMMaterialEditorLayout InLayout,UDynamicMaterialModelBase * InMaterialModelBase,UDynamicMaterialModelBase * InCurrentPreviewMaterial)
```

AST · строки 565–602

```
568 Объявляет — TSharedPtr<SDMMaterialEditor> NewEditor;
570 Выбор ветви — switch (InLayout)
572   Ветка EDMMaterialEditorLayout::Left
573     Записывает в NewEditor значение SNew(SDMMaterialEditor_Left, SharedThis(this)) .MaterialModelBase(InMaterialModelBase) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
576     Выходит из ближайшего цикла или switch — break;
578   Ветка EDMMaterialEditorLayout::Top
579     Записывает в NewEditor значение SNew(SDMMaterialEditor_TopVertical, SharedThis(this)) .MaterialModelBase(InMaterialModelBase) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
582     Выходит из ближайшего цикла или switch — break;
584   Ветка EDMMaterialEditorLayout::TopSlim
585     Записывает в NewEditor значение SNew(SDMMaterialEditor_TopSlim, SharedThis(this)) .MaterialModelBase(InMaterialModelBase) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
588     Выходит из ближайшего цикла или switch — break;
590   Ветка default
591     Выходит из ближайшего цикла или switch — break;
594 Если (!NewEditor.IsValid())
596   Возвращает false
599 Вызывает SetWidget(NewEditor.ToSharedRef(), /* Include Drop Target */ true)
601 Возвращает true
```

<a id="sym-879970"></a>

## SDMMaterialDesigner::SetEditorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.cpp, строка 604 · function

```
bool SDMMaterialDesigner::SetEditorLayout(EDMMaterialEditorLayout InLayout,const FDMObjectMaterialProperty & InObjectMaterialProperty,UDynamicMaterialModelBase * InCurrentPreviewMaterial)
```

AST · строки 604–641

```
607 Объявляет — TSharedPtr<SDMMaterialEditor> NewEditor;
609 Выбор ветви — switch (InLayout)
611   Ветка EDMMaterialEditorLayout::Left
612     Записывает в NewEditor значение SNew(SDMMaterialEditor_Left, SharedThis(this)) .MaterialProperty(InObjectMaterialProperty) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
615     Выходит из ближайшего цикла или switch — break;
617   Ветка EDMMaterialEditorLayout::Top
618     Записывает в NewEditor значение SNew(SDMMaterialEditor_TopVertical, SharedThis(this)) .MaterialProperty(InObjectMaterialProperty) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
621     Выходит из ближайшего цикла или switch — break;
623   Ветка EDMMaterialEditorLayout::TopSlim
624     Записывает в NewEditor значение SNew(SDMMaterialEditor_TopSlim, SharedThis(this)) .MaterialProperty(InObjectMaterialProperty) .PreviewMaterialModelBase(InCurrentPreviewMaterial)
627     Выходит из ближайшего цикла или switch — break;
629   Ветка default
630     Выходит из ближайшего цикла или switch — break;
633 Если (!NewEditor.IsValid())
635   Возвращает false
638 Вызывает SetWidget(NewEditor.ToSharedRef(), /* Include Drop Target */ true)
640 Возвращает true
```

<a id="sym-879971"></a>

## SDMMaterialDesigner::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 23 · function

```
SDMMaterialDesigner::SLATE_DECLARE_WIDGET(SDMMaterialDesigner,SCompoundWidget)
```

Границы Ctags · строки 23–25

```
25 Пустое тело функции.
```

<a id="sym-879972"></a>

## SDMMaterialDesigner::IsFollowingSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 29 · prototype

```
bool SDMMaterialDesigner::IsFollowingSelection()
```

[Разбор связанной реализации](symbols-0880.md#sym-879962)

<a id="sym-879973"></a>

## SDMMaterialDesigner::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 33 · prototype

```
void SDMMaterialDesigner::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0880.md#sym-879938)

<a id="sym-879974"></a>

## SDMMaterialDesigner::OpenMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 36 · prototype

```
bool SDMMaterialDesigner::OpenMaterialModelBase(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879939)

Комментарий исходника

```
Open specific types of objects.
```

<a id="sym-879975"></a>

## SDMMaterialDesigner::OpenMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 38 · prototype

```
bool SDMMaterialDesigner::OpenMaterialInstance(UDynamicMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0880.md#sym-879940)

<a id="sym-879976"></a>

## SDMMaterialDesigner::OpenObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 40 · prototype

```
bool SDMMaterialDesigner::OpenObjectMaterialProperty(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879941)

<a id="sym-879977"></a>

## SDMMaterialDesigner::OpenActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 42 · prototype

```
bool SDMMaterialDesigner::OpenActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0880.md#sym-879942)

<a id="sym-879978"></a>

## SDMMaterialDesigner::ShowSelectPrompt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 45 · prototype

```
void SDMMaterialDesigner::ShowSelectPrompt()
```

[Разбор связанной реализации](symbols-0880.md#sym-879943)

Комментарий исходника

```
Displays a "select something" message.
```

<a id="sym-879979"></a>

## SDMMaterialDesigner::Empty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 48 · prototype

```
void SDMMaterialDesigner::Empty()
```

[Разбор связанной реализации](symbols-0880.md#sym-879944)

Комментарий исходника

```
Displays nothing.
```

<a id="sym-879980"></a>

## SDMMaterialDesigner::OnMaterialModelBaseSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 51 · prototype

```
void SDMMaterialDesigner::OnMaterialModelBaseSelected(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879945)

Комментарий исходника

```
Events based on editor selection.
```

<a id="sym-879981"></a>

## SDMMaterialDesigner::OnMaterialInstanceSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 53 · prototype

```
void SDMMaterialDesigner::OnMaterialInstanceSelected(UDynamicMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0880.md#sym-879946)

<a id="sym-879982"></a>

## SDMMaterialDesigner::OnObjectMaterialPropertySelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 55 · prototype

```
void SDMMaterialDesigner::OnObjectMaterialPropertySelected(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879947)

<a id="sym-879983"></a>

## SDMMaterialDesigner::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 57 · prototype

```
void SDMMaterialDesigner::OnActorSelected(AActor * InActor)
```

[Разбор связанной реализации](symbols-0880.md#sym-879948)

<a id="sym-879984"></a>

## SDMMaterialDesigner::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 60 · prototype

```
UDynamicMaterialModelBase * SDMMaterialDesigner::GetOriginalMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879949)

Комментарий исходника

```
Getters
```

<a id="sym-879985"></a>

## SDMMaterialDesigner::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 63 · prototype

```
void SDMMaterialDesigner::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0880.md#sym-879950)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-879986"></a>

## SDMMaterialDesigner::OpenMaterialModelBase_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 71 · prototype

```
void SDMMaterialDesigner::OpenMaterialModelBase_Internal(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879951)

Комментарий исходника

```
Opens assets in specific widget modes.
```

<a id="sym-879987"></a>

## SDMMaterialDesigner::OpenObjectMaterialProperty_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 73 · prototype

```
void SDMMaterialDesigner::OpenObjectMaterialProperty_Internal(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879952)

<a id="sym-879988"></a>

## SDMMaterialDesigner::OpenActor_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 75 · prototype

```
void SDMMaterialDesigner::OpenActor_Internal(AActor * InActor)
```

[Разбор связанной реализации](symbols-0880.md#sym-879953)

<a id="sym-879989"></a>

## SDMMaterialDesigner::SetEmptyView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 78 · prototype

```
void SDMMaterialDesigner::SetEmptyView()
```

[Разбор связанной реализации](symbols-0880.md#sym-879954)

Комментарий исходника

```
Widget modes.
```

<a id="sym-879990"></a>

## SDMMaterialDesigner::SetSelectPromptView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 80 · prototype

```
void SDMMaterialDesigner::SetSelectPromptView()
```

[Разбор связанной реализации](symbols-0880.md#sym-879955)

<a id="sym-879991"></a>

## SDMMaterialDesigner::SetMaterialSelectorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 82 · prototype

```
void SDMMaterialDesigner::SetMaterialSelectorView(AActor * InActor,TArray<FDMObjectMaterialProperty> && InActorProperties)
```

[Разбор связанной реализации](symbols-0880.md#sym-879956)

<a id="sym-879992"></a>

## SDMMaterialDesigner::SetWizardView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 84 · prototype

```
void SDMMaterialDesigner::SetWizardView(UDynamicMaterialModel * InMaterialModel)
```

[Разбор связанной реализации](symbols-0880.md#sym-879957)

<a id="sym-879993"></a>

## SDMMaterialDesigner::SetWizardView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 86 · prototype

```
void SDMMaterialDesigner::SetWizardView(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879958)

<a id="sym-879994"></a>

## SDMMaterialDesigner::SetEditorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 88 · prototype

```
void SDMMaterialDesigner::SetEditorView(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0880.md#sym-879959)

<a id="sym-879995"></a>

## SDMMaterialDesigner::SetEditorView

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 90 · prototype

```
void SDMMaterialDesigner::SetEditorView(const FDMObjectMaterialProperty & InObjectMaterialProperty)
```

[Разбор связанной реализации](symbols-0880.md#sym-879960)

<a id="sym-879996"></a>

## SDMMaterialDesigner::SetWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 93 · prototype

```
void SDMMaterialDesigner::SetWidget(const TSharedRef<SWidget> & InWidget,bool bInIncludeAssetDropTarget)
```

[Разбор связанной реализации](symbols-0880.md#sym-879961)

Комментарий исходника

```
Utility methods.
```

<a id="sym-879997"></a>

## SDMMaterialDesigner::NeedsWizard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 95 · prototype

```
bool SDMMaterialDesigner::NeedsWizard(UDynamicMaterialModelBase * InMaterialModelBase) const
```

[Разбор связанной реализации](symbols-0880.md#sym-879963)

<a id="sym-879998"></a>

## SDMMaterialDesigner::ShouldFollowSelection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 97 · prototype

```
bool SDMMaterialDesigner::ShouldFollowSelection() const
```

[Разбор связанной реализации](symbols-0880.md#sym-879964)

<a id="sym-879999"></a>

## SDMMaterialDesigner::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 100 · prototype

```
bool SDMMaterialDesigner::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879965)

Комментарий исходника

```
Drag and drop.
```

<a id="sym-880000"></a>

## SDMMaterialDesigner::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 102 · prototype

```
void SDMMaterialDesigner::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0880.md#sym-879966)

