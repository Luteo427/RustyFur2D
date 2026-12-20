# Записи 1061001–1062000

[По модулям](README.md) · [Предыдущий том](symbols-1061.md) · [Следующий том](symbols-1063.md)

<a id="sym-1061001"></a>

## MeshPaintHelpers::IsInVRMode

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 89 · prototype

```
UE_API bool MeshPaintHelpers::IsInVRMode(const FEditorViewportClient * ViewportClient)
```

Комментарий исходника

```
Checks whether or not the given Viewport Client is a VR editor viewport client
```

<a id="sym-1061002"></a>

## MeshPaintHelpers::SetViewportColorMode

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 92 · prototype

```
UE_API void MeshPaintHelpers::SetViewportColorMode(EMeshPaintColorViewMode ColorViewMode,FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060763)

Комментарий исходника

```
Forces the Viewport Client to render using the given Viewport Color ViewMode
```

<a id="sym-1061003"></a>

## MeshPaintHelpers::SetRealtimeViewport

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 95 · prototype

```
UE_API void MeshPaintHelpers::SetRealtimeViewport(bool bRealtime)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060764)

Комментарий исходника

```
Sets whether or not the level viewport should be real time rendered move or viewport as parameter?
```

<a id="sym-1061004"></a>

## MeshPaintHelpers::ForceRenderMeshLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 98 · prototype

```
UE_API void MeshPaintHelpers::ForceRenderMeshLOD(UMeshComponent * Component,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060765)

Комментарий исходника

```
Forces the component to render LOD level at LODIndex instead of the view-based LOD level ( X = 0 means do not force the LOD, X > 0 means force the lod to X - 1 )
```

<a id="sym-1061005"></a>

## MeshPaintHelpers::ClearMeshTextureOverrides

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 101 · prototype

```
UE_API void MeshPaintHelpers::ClearMeshTextureOverrides(const IMeshPaintGeometryAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060766)

Комментарий исходника

```
Clears all texture overrides for this component.
```

<a id="sym-1061006"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 104 · prototype

```
UE_API void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060767)

Комментарий исходника

```
Applies vertex color painting found on LOD 0 to all lower LODs.
```

<a id="sym-1061007"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 107 · prototype

```
UE_API void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060768)

Комментарий исходника

```
Applies the vertex colors found in LOD level 0 to all contained LOD levels in the StaticMeshComponent
```

<a id="sym-1061008"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 110 · prototype

```
UE_API void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060784)

Комментарий исходника

```
Applies the vertex colors found in LOD level 0 to all contained LOD levels in the SkeletalMeshComponent
```

<a id="sym-1061009"></a>

## MeshPaintHelpers::GetNumberOfLODs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 113 · prototype

```
UE_API int32 MeshPaintHelpers::GetNumberOfLODs(const UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060770)

Комментарий исходника

```
Returns the number of Mesh LODs for the given MeshComponent
```

<a id="sym-1061010"></a>

## MeshPaintHelpers::TryGetNumberOfLODs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 116 · prototype

```
UE_API bool MeshPaintHelpers::TryGetNumberOfLODs(const UMeshComponent * MeshComponent,int32 & OutNumLODs)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060769)

Комментарий исходника

```
OutNumLODs is set to number of Mesh LODs for the given MeshComponent and returns true, or returns false of given mesh component has no valid LODs
```

<a id="sym-1061011"></a>

## MeshPaintHelpers::GetNumberOfUVs

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 119 · prototype

```
UE_API int32 MeshPaintHelpers::GetNumberOfUVs(const UMeshComponent * MeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060771)

Комментарий исходника

```
Returns the number of Texture Coordinates for the given MeshComponent
```

<a id="sym-1061012"></a>

## MeshPaintHelpers::DoesMeshComponentContainPerLODColors

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 122 · prototype

```
UE_API bool MeshPaintHelpers::DoesMeshComponentContainPerLODColors(const UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060772)

Комментарий исходника

```
Checks whether or not the mesh components contains per lod colors (for all LODs)
```

<a id="sym-1061013"></a>

## MeshPaintHelpers::GetInstanceColorDataInfo

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 125 · prototype

```
UE_API void MeshPaintHelpers::GetInstanceColorDataInfo(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,int32 & OutTotalInstanceVertexColorBytes)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060773)

Комментарий исходника

```
Retrieves the number of bytes used to store the per-instance LOD vertex color data from the static mesh component
```

<a id="sym-1061014"></a>

## MeshPaintHelpers::ApplyPerVertexPaintAction

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 128 · prototype

```
UE_API bool MeshPaintHelpers::ApplyPerVertexPaintAction(FPerVertexPaintActionArgs & InArgs,FPerVertexPaintAction Action)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060779)

Комментарий исходника

```
Given arguments for an action, and an action - retrieves influences vertices and applies Action to them
```

<a id="sym-1061015"></a>

## MeshPaintHelpers::GetPerVertexPaintInfluencedVertices

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 130 · prototype

```
UE_API bool MeshPaintHelpers::GetPerVertexPaintInfluencedVertices(FPerVertexPaintActionArgs & InArgs,TSet<int32> & InfluencedVertices)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060778)

<a id="sym-1061016"></a>

## MeshPaintHelpers::ApplyPerTrianglePaintAction

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 133 · prototype

```
UE_API bool MeshPaintHelpers::ApplyPerTrianglePaintAction(IMeshPaintGeometryAdapter * Adapter,const FVector & CameraPosition,const FVector & HitPosition,const UPaintBrushSettings * Settings,FPerTrianglePaintAction Action)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060780)

Комментарий исходника

```
Given the adapter, settings and view-information retrieves influences triangles and applies Action to them
```

<a id="sym-1061017"></a>

## MeshPaintHelpers::PaintVertex

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 136 · prototype

```
UE_API bool MeshPaintHelpers::PaintVertex(const FVector & InVertexPosition,const FMeshPaintParameters & InParams,FColor & InOutVertexColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060744)

Комментарий исходника

```
Applies vertex painting to InOutvertexColor according to the given parameters
```

<a id="sym-1061018"></a>

## MeshPaintHelpers::ApplyVertexColorPaint

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 139 · prototype

```
UE_API void MeshPaintHelpers::ApplyVertexColorPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060745)

Комментарий исходника

```
Applies Vertex Color Painting according to the given parameters
```

<a id="sym-1061019"></a>

## MeshPaintHelpers::ApplyVertexWeightPaint

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 142 · prototype

```
UE_API void MeshPaintHelpers::ApplyVertexWeightPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,const float PaintAmount,FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060746)

Комментарий исходника

```
Applies Vertex Blend Weight Painting according to the given parameters
```

<a id="sym-1061020"></a>

## MeshPaintHelpers::GenerateColorForTextureWeight

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 145 · prototype

```
UE_API FLinearColor MeshPaintHelpers::GenerateColorForTextureWeight(const int32 NumWeights,const int32 WeightIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060747)

Комментарий исходника

```
Generate texture weight color for given number of weights and the to-paint index
```

<a id="sym-1061021"></a>

## MeshPaintHelpers::ComputePaintMultiplier

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 148 · prototype

```
UE_API float MeshPaintHelpers::ComputePaintMultiplier(float SquaredDistanceToVertex2D,float BrushStrength,float BrushInnerRadius,float BrushRadialFalloff,float BrushInnerDepth,float BrushDepthFallof,float VertexDepthToBrush)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060748)

Комментарий исходника

```
Computes the Paint power multiplier value
```

<a id="sym-1061022"></a>

## MeshPaintHelpers::IsPointInfluencedByBrush

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 151 · prototype

```
UE_API bool MeshPaintHelpers::IsPointInfluencedByBrush(const FVector & InPosition,const FMeshPaintParameters & InParams,float & OutSquaredDistanceToVertex2D,float & OutVertexDepthToBrush)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060749)

Комментарий исходника

```
Checks whether or not a point is influenced by the painting brush according to the given parameters
```

<a id="sym-1061023"></a>

## MeshPaintHelpers::IsPointInfluencedByBrush

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 153 · prototype

```
UE_API bool MeshPaintHelpers::IsPointInfluencedByBrush(const FVector2D & BrushSpacePosition,const float BrushRadiusSquared,float & OutInRangeValue)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060750)

<a id="sym-1061024"></a>

## MeshPaintHelpers::ApplyBrushToVertex

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 156 · prototype

```
void MeshPaintHelpers::ApplyBrushToVertex(const FVector & VertexPosition,const FMatrix & InverseBrushMatrix,const float BrushRadius,const float BrushFalloffAmount,const float BrushStrength,const T & PaintValue,T & InOutValue)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061030)

<a id="sym-1061025"></a>

## MeshPaintHelpers::RetrieveViewportPaintRays

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 167 · prototype

```
UE_API bool MeshPaintHelpers::RetrieveViewportPaintRays(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,TArray<FPaintRay> & OutPaintRays)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060751)

<a id="sym-1061026"></a>

## MeshPaintHelpers::ImportVertexColorsToStaticMesh

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 170 · prototype

```
UE_API void MeshPaintHelpers::ImportVertexColorsToStaticMesh(UStaticMesh * StaticMesh,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060774)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Static Mesh according to user-set options
```

<a id="sym-1061027"></a>

## MeshPaintHelpers::ImportVertexColorsToStaticMeshComponent

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 173 · prototype

```
UE_API void MeshPaintHelpers::ImportVertexColorsToStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060775)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Static Mesh Component according to user-set options
```

<a id="sym-1061028"></a>

## MeshPaintHelpers::ImportVertexColorsToSkeletalMesh

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 176 · prototype

```
UE_API void MeshPaintHelpers::ImportVertexColorsToSkeletalMesh(USkeletalMesh * SkeletalMesh,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060776)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Skeletal Mesh according to user-set options
```

<a id="sym-1061029"></a>

## MeshPaintHelpers::PickVertexColorFromTextureData

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 179 · prototype

```
UE_API FColor MeshPaintHelpers::PickVertexColorFromTextureData(const uint8 * MipData,const FVector2D & UVCoordinate,const UTexture2D * Texture,const FColor ColorMask)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060777)

Комментарий исходника

```
Helper function to retrieve vertex color from a UTexture given a UVCoordinate
```

<a id="sym-1061030"></a>

## MeshPaintHelpers::ApplyBrushToVertex

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 183 · function

```
void MeshPaintHelpers::ApplyBrushToVertex(const FVector & VertexPosition,const FMatrix & InverseBrushMatrix,const float BrushRadius,const float BrushFalloffAmount,const float BrushStrength,const T & PaintValue,T & InOutValue)
```

AST · строки 183–197

```
185 Объявляет — const FVector BrushSpacePosition = InverseBrushMatrix.TransformPosition(VertexPosition);
186 Объявляет — const FVector2D BrushSpacePosition2D(BrushSpacePosition.X, BrushSpacePosition.Y);
188 Объявляет — float InfluencedValue = 0.0f;
189 Если (IsPointInfluencedByBrush(BrushSpacePosition2D, BrushRadius * BrushRadius, InfluencedValue))
191   Объявляет — float InnerBrushRadius = BrushFalloffAmount * BrushRadius;
192   Объявляет — float PaintStrength = MeshPaintHelpers::ComputePaintMultiplier(BrushSpacePosition2D.SizeSquared(), BrushStrength, InnerBrushRadius, BrushRadius - InnerBrushRadius, 1.0f, 1.0f, 1.0f);
194   Объявляет — const T OldValue = InOutValue;
195   Записывает в InOutValue значение FMath::LerpStable(OldValue, PaintValue, PaintStrength)
```

<a id="sym-1061031"></a>

## IMeshPaintModule::RegisterGeometryAdapterFactory

Source/Editor/MeshPaint/Public/MeshPaintModule.h, строка 17 · prototype

```
void IMeshPaintModule::RegisterGeometryAdapterFactory(TSharedRef<IMeshPaintGeometryAdapterFactory> Factory)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061032"></a>

## IMeshPaintModule::UnregisterGeometryAdapterFactory

Source/Editor/MeshPaint/Public/MeshPaintModule.h, строка 18 · prototype

```
void IMeshPaintModule::UnregisterGeometryAdapterFactory(TSharedRef<IMeshPaintGeometryAdapterFactory> Factory)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061033"></a>

## UPaintBrushSettings::PostEditChangeProperty

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 40 · prototype

```
UE_API void UPaintBrushSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060796)

<a id="sym-1061034"></a>

## UPaintBrushSettings::~UPaintBrushSettings

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 42 · prototype

```
UE_API UPaintBrushSettings::~UPaintBrushSettings()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060792)

<a id="sym-1061035"></a>

## UPaintBrushSettings::GetBrushRadius

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 44 · function

```
float UPaintBrushSettings::GetBrushRadius() const
```

AST · строки 44–44

```
44 Возвращает BrushRadius
```

<a id="sym-1061036"></a>

## UPaintBrushSettings::SetBrushRadius

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 45 · prototype

```
UE_API void UPaintBrushSettings::SetBrushRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060793)

<a id="sym-1061037"></a>

## UPaintBrushSettings::GetBrushStrength

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 47 · function

```
float UPaintBrushSettings::GetBrushStrength() const
```

AST · строки 47–47

```
47 Возвращает BrushStrength
```

<a id="sym-1061038"></a>

## UPaintBrushSettings::SetBrushStrength

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 48 · prototype

```
UE_API void UPaintBrushSettings::SetBrushStrength(float InStrength)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060794)

<a id="sym-1061039"></a>

## UPaintBrushSettings::GetBrushFalloff

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 50 · function

```
float UPaintBrushSettings::GetBrushFalloff() const
```

AST · строки 50–50

```
50 Возвращает BrushFalloffAmount
```

<a id="sym-1061040"></a>

## UPaintBrushSettings::SetBrushFalloff

Source/Editor/MeshPaint/Public/MeshPaintSettings.h, строка 51 · prototype

```
UE_API void UPaintBrushSettings::SetBrushFalloff(float InFalloff)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060795)

<a id="sym-1061041"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 26 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060806)

<a id="sym-1061042"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 27 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060816)

<a id="sym-1061043"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 28 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060807)

<a id="sym-1061044"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::Construct

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 31 · prototype

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060800)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-1061045"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::~FMeshPaintGeometryAdapterForSkeletalMeshes

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 32 · prototype

```
FMeshPaintGeometryAdapterForSkeletalMeshes::~FMeshPaintGeometryAdapterForSkeletalMeshes()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060801)

<a id="sym-1061046"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::Initialize

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 33 · prototype

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::Initialize()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060804)

<a id="sym-1061047"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 34 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060808)

<a id="sym-1061048"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 35 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060810)

<a id="sym-1061049"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::IsValid

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 36 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::IsValid() const
```

AST · строки 36–36

```
36 Возвращает SkeletalMeshComponent && ReferencedSkeletalMesh && SkeletalMeshComponent->GetSkeletalMeshAsset() == ReferencedSkeletalMesh
```

<a id="sym-1061050"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::SupportsTexturePaint

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 37 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1061051"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::SupportsVertexPaint

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 38 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::SupportsVertexPaint() const
```

Результат определяет оператор != для левого операнда SkeletalMeshComponent и правого операнда nullptr.

AST · строки 38–38

```
38 Возвращает SkeletalMeshComponent != nullptr
```

<a id="sym-1061052"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::LineTraceComponent

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 39 · prototype

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060813)

<a id="sym-1061053"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::QueryPaintableTextures

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 40 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060814)

<a id="sym-1061054"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::ApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 41 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060815)

<a id="sym-1061055"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjects

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 42 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060817)

<a id="sym-1061056"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::PreEdit

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 43 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::PreEdit()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060819)

<a id="sym-1061057"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::PostEdit

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 44 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::PostEdit()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060820)

<a id="sym-1061058"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetTextureCoordinate

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 45 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060818)

<a id="sym-1061059"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetVertexColor

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 46 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060821)

<a id="sym-1061060"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::SetVertexColor

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 47 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060822)

<a id="sym-1061061"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetComponentToWorldMatrix

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 48 · prototype

```
FMatrix FMeshPaintGeometryAdapterForSkeletalMeshes::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060823)

<a id="sym-1061062"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeVertexData

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 52 · prototype

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeVertexData()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060805)

Комментарий исходника

```
Start FBaseMeshPaintGeometryAdapter Overrides
```

<a id="sym-1061063"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnSkeletalMeshChanged

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 56 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnSkeletalMeshChanged()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060802)

Комментарий исходника

```
Callback for when the skeletal mesh on the component is changed
```

<a id="sym-1061064"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnPostMeshCached

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 58 · prototype

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnPostMeshCached(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060803)

Комментарий исходника

```
Callback for when skeletal mesh DDC data is rebuild
```

<a id="sym-1061065"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::FSkeletalMeshReferencers::FSkeletalMeshReferencers

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 80 · function

```
FMeshPaintGeometryAdapterForSkeletalMeshes::FSkeletalMeshReferencers::FSkeletalMeshReferencers()
```

AST · строки 80–82

```
81 Инициализирует — : RestoreBodySetup(nullptr)
82 Пустое тело функции.
```

<a id="sym-1061066"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::FSkeletalMeshReferencers::FReferencersInfo::FReferencersInfo

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 86 · function

```
FMeshPaintGeometryAdapterForSkeletalMeshes::FSkeletalMeshReferencers::FReferencersInfo::FReferencersInfo(USkeletalMeshComponent * InSkeletalMeshComponent,ECollisionEnabled::Type InCachedCollisionType)
```

AST · строки 86–89

```
87 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent) , CachedCollisionType(InCachedCollisionType)
89 Пустое тело функции.
```

<a id="sym-1061067"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshesFactory::Construct

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 109 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForSkeletalMeshesFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060824)

<a id="sym-1061068"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshesFactory::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 110 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshesFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals()
```

<a id="sym-1061069"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshesFactory::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 111 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshesFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-1061070"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshesFactory::CleanupGlobals

Source/Editor/MeshPaint/Public/MeshPaintSkeletalMeshAdapter.h, строка 112 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshesFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals()
```

<a id="sym-1061071"></a>

## FMeshPaintGeometryAdapterForSplineMeshes::InitializeVertexData

Source/Editor/MeshPaint/Public/MeshPaintSplineMeshAdapter.h, строка 14 · prototype

```
bool FMeshPaintGeometryAdapterForSplineMeshes::InitializeVertexData()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060825)

<a id="sym-1061072"></a>

## FMeshPaintGeometryAdapterForSplineMeshesFactory::Construct

Source/Editor/MeshPaint/Public/MeshPaintSplineMeshAdapter.h, строка 23 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForSplineMeshesFactory::Construct(class UMeshComponent * InComponent,int32 MeshLODIndex) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060826)

<a id="sym-1061073"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 22 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060834)

<a id="sym-1061074"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 23 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060844)

<a id="sym-1061075"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 24 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060835)

<a id="sym-1061076"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::Construct

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 27 · prototype

```
bool FMeshPaintGeometryAdapterForStaticMeshes::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060827)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-1061077"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::~FMeshPaintGeometryAdapterForStaticMeshes

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 28 · prototype

```
FMeshPaintGeometryAdapterForStaticMeshes::~FMeshPaintGeometryAdapterForStaticMeshes()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060828)

<a id="sym-1061078"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::Initialize

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 29 · prototype

```
bool FMeshPaintGeometryAdapterForStaticMeshes::Initialize()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060831)

<a id="sym-1061079"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnAdded

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 30 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnAdded()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060836)

<a id="sym-1061080"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 31 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060838)

<a id="sym-1061081"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::IsValid

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 32 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::IsValid() const
```

AST · строки 32–32

```
32 Возвращает StaticMeshComponent && StaticMeshComponent->GetStaticMesh() == ReferencedStaticMesh
```

<a id="sym-1061082"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::SupportsTexturePaint

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 33 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1061083"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::SupportsVertexPaint

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 34 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::SupportsVertexPaint() const
```

AST · строки 34–34

```
34 Возвращает StaticMeshComponent && StaticMeshComponent->CanMeshPaintVertexColors()
```

<a id="sym-1061084"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::LineTraceComponent

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 35 · prototype

```
bool FMeshPaintGeometryAdapterForStaticMeshes::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060841)

<a id="sym-1061085"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::QueryPaintableTextures

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 36 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060842)

<a id="sym-1061086"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::ApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 37 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060843)

<a id="sym-1061087"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjects

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 38 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060845)

<a id="sym-1061088"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetTextureCoordinate

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 39 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060849)

<a id="sym-1061089"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetVertexColor

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 40 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060846)

<a id="sym-1061090"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::SetVertexColor

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 41 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060847)

<a id="sym-1061091"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetComponentToWorldMatrix

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 42 · prototype

```
FMatrix FMeshPaintGeometryAdapterForStaticMeshes::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060848)

<a id="sym-1061092"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::PreEdit

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 43 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::PreEdit()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060850)

<a id="sym-1061093"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::PostEdit

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 44 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::PostEdit()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060833)

<a id="sym-1061094"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::InitializeVertexData

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 48 · prototype

```
bool FMeshPaintGeometryAdapterForStaticMeshes::InitializeVertexData()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060832)

Комментарий исходника

```
Begin FMeshBasePaintGeometryAdapter
```

<a id="sym-1061095"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 53 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060829)

Комментарий исходника

```
Callback for when the static mesh data is rebuilt
```

<a id="sym-1061096"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnStaticMeshChanged

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 55 · prototype

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnStaticMeshChanged(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060830)

Комментарий исходника

```
Callback for when the static mesh on the component is changed
```

<a id="sym-1061097"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::FStaticMeshReferencers::FStaticMeshReferencers

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 69 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::FStaticMeshReferencers::FStaticMeshReferencers()
```

AST · строки 69–71

```
70 Инициализирует — : RestoreBodySetup(nullptr)
71 Пустое тело функции.
```

<a id="sym-1061098"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::FStaticMeshReferencers::FReferencersInfo::FReferencersInfo

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 75 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::FStaticMeshReferencers::FReferencersInfo::FReferencersInfo(UStaticMeshComponent * InStaticMeshComponent,ECollisionEnabled::Type InCachedCollisionType)
```

AST · строки 75–78

```
76 Инициализирует — : StaticMeshComponent(InStaticMeshComponent) , CachedCollisionType(InCachedCollisionType)
78 Пустое тело функции.
```

<a id="sym-1061099"></a>

## FMeshPaintGeometryAdapterForStaticMeshesFactory::Construct

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 98 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForStaticMeshesFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060851)

<a id="sym-1061100"></a>

## FMeshPaintGeometryAdapterForStaticMeshesFactory::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 99 · function

```
void FMeshPaintGeometryAdapterForStaticMeshesFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals()
```

<a id="sym-1061101"></a>

## FMeshPaintGeometryAdapterForStaticMeshesFactory::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 100 · function

```
void FMeshPaintGeometryAdapterForStaticMeshesFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-1061102"></a>

## FMeshPaintGeometryAdapterForStaticMeshesFactory::CleanupGlobals

Source/Editor/MeshPaint/Public/MeshPaintStaticMeshAdapter.h, строка 101 · function

```
void FMeshPaintGeometryAdapterForStaticMeshesFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals()
```

<a id="sym-1061103"></a>

## FPaintableTexture::FPaintableTexture

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 87 · function

```
FPaintableTexture::FPaintableTexture()
```

AST · строки 87–90

```
88 Инициализирует — : Texture(nullptr) , UVChannelIndex(0)
90 Пустое тело функции.
```

<a id="sym-1061104"></a>

## FPaintableTexture::FPaintableTexture

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 96 · function

```
FPaintableTexture::FPaintableTexture(T InTexture,uint32 InUVChannelIndex=0)
```

AST · строки 96–99

```
97 Инициализирует — : Texture(InTexture) , UVChannelIndex(InUVChannelIndex)
99 Пустое тело функции.
```

<a id="sym-1061105"></a>

## FPaintableTexture::operator ==

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 102 · function

```
bool FPaintableTexture::operator ==(const FPaintableTexture & rhs) const
```

AST · строки 102–106

```
104 Возвращает (Texture == rhs.Texture)
```

<a id="sym-1061106"></a>

## FPaintTexture2DData::FPaintTexture2DData

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 128 · function

```
FPaintTexture2DData::FPaintTexture2DData()
```

AST · строки 128–134

```
128 Инициализирует — : PaintingTexture2D(nullptr), bIsPaintingTexture2DModified(false), PaintingTexture2DDuplicate(nullptr), PaintRenderTargetTexture(nullptr), CloneRenderTargetTexture(nullptr)
134 Пустое тело функции.
```

<a id="sym-1061107"></a>

## FPaintTexture2DData::FPaintTexture2DData

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 136 · function

```
FPaintTexture2DData::FPaintTexture2DData(UTexture2D * InPaintingTexture2D,bool InbIsPaintingTexture2DModified=false)
```

AST · строки 136–141

```
136 Инициализирует — : PaintingTexture2D(InPaintingTexture2D), bIsPaintingTexture2DModified(InbIsPaintingTexture2DModified), PaintRenderTargetTexture(nullptr), CloneRenderTargetTexture(nullptr)
141 Пустое тело функции.
```

<a id="sym-1061108"></a>

## FPaintTexture2DData::AddReferencedObjects

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 144 · function

```
void FPaintTexture2DData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 144–154

```
147 Вызывает Collector.AddReferencedObject(PaintingTexture2D)
148 Вызывает Collector.AddReferencedObject(PaintRenderTargetTexture)
149 Вызывает Collector.AddReferencedObject(CloneRenderTargetTexture)
150 Цикл — for (int32 Index = 0; Index < PaintingMaterials.Num(); Index++)
152   Вызывает Collector.AddReferencedObject(PaintingMaterials[Index])
```

<a id="sym-1061109"></a>

## FTextureTargetListInfo::FTextureTargetListInfo

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 175 · function

```
FTextureTargetListInfo::FTextureTargetListInfo(UTexture2D * InTextureData,int32 InUVChannelIndex,bool InbIsSelected=false)
```

AST · строки 175–180

```
176 Инициализирует — : TextureData(InTextureData) , bIsSelected(InbIsSelected) , UndoCount(0) , UVChannelIndex(InUVChannelIndex)
180 Пустое тело функции.
```

<a id="sym-1061110"></a>

## FMeshSelectedMaterialInfo::FMeshSelectedMaterialInfo

Source/Editor/MeshPaint/Public/MeshPaintTypes.h, строка 191 · function

```
FMeshSelectedMaterialInfo::FMeshSelectedMaterialInfo(int32 InNumMaterials)
```

AST · строки 191–194

```
192 Инициализирует — : NumMaterials(InNumMaterials) , SelectedMaterialIndex(0)
194 Пустое тело функции.
```

<a id="sym-1061111"></a>

## FMeshPainterCommands::FMeshPainterCommands

Source/Editor/MeshPaint/Public/MeshPainterCommands.h, строка 17 · prototype

```
FMeshPainterCommands::FMeshPainterCommands()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060852)

<a id="sym-1061112"></a>

## FMeshPainterCommands::RegisterCommands

Source/Editor/MeshPaint/Public/MeshPainterCommands.h, строка 22 · prototype

```
void FMeshPainterCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060853)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1061113"></a>

## FMeshPaintTriangleOctreeSemantics::GetBoundingBox

Source/Editor/MeshPaint/Public/TMeshPaintOctree.h, строка 34 · function

```
FBoxCenterAndExtent FMeshPaintTriangleOctreeSemantics::GetBoundingBox(const FMeshPaintTriangle & Element)
```

AST · строки 34–37

```
36 Возвращает Element.BoxCenterAndExtent
```

<a id="sym-1061114"></a>

## FMeshPaintTriangleOctreeSemantics::AreElementsEqual

Source/Editor/MeshPaint/Public/TMeshPaintOctree.h, строка 48 · function

```
bool FMeshPaintTriangleOctreeSemantics::AreElementsEqual(const FMeshPaintTriangle & A,const FMeshPaintTriangle & B)
```

AST · строки 48–51

```
50 Возвращает (A.Index == B.Index)
```

<a id="sym-1061115"></a>

## FMeshPaintTriangleOctreeSemantics::SetElementId

Source/Editor/MeshPaint/Public/TMeshPaintOctree.h, строка 54 · function

```
void FMeshPaintTriangleOctreeSemantics::SetElementId(const FMeshPaintTriangle & Element,FOctreeElementId2 Id)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1061116"></a>

## FMeshPaintBatchedElementParameters::BindShaders

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 20 · function

```
void FMeshPaintBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

Передаёт управление MeshPaintRendering::SetMeshPaintShaders с аргументами RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает MeshPaintRendering::SetMeshPaintShaders(RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams)
```

<a id="sym-1061117"></a>

## FMeshPaintDilateBatchedElementParameters::BindShaders

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 36 · function

```
void FMeshPaintDilateBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

Передаёт управление MeshPaintRendering::SetMeshPaintDilateShaders с аргументами RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает MeshPaintRendering::SetMeshPaintDilateShaders(RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams)
```

<a id="sym-1061118"></a>

## TexturePaintHelpers::CopyTextureToRenderTargetTexture

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 65 · prototype

```
UE_API void TexturePaintHelpers::CopyTextureToRenderTargetTexture(UTexture * SourceTexture,UTextureRenderTarget2D * RenderTargetTexture,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060866)

Комментарий исходника

```
Static: Copies a texture to a render target texture
```

<a id="sym-1061119"></a>

## TexturePaintHelpers::GenerateSeamMask

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 68 · prototype

```
UE_API bool TexturePaintHelpers::GenerateSeamMask(UMeshComponent * MeshComponent,int32 UVSet,UTextureRenderTarget2D * SeamRenderTexture,UTexture2D * Texture,UTextureRenderTarget2D * RenderTargetTexture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060868)

Комментарий исходника

```
Will generate a mask texture, used for texture dilation, and store it in the passed in render target
```

<a id="sym-1061120"></a>

## TexturePaintHelpers::GetMaxSupportedBytesPerPixelForPainting

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 71 · prototype

```
UE_API int32 TexturePaintHelpers::GetMaxSupportedBytesPerPixelForPainting()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060870)

Комментарий исходника

```
Returns the maximum bytes per pixel that are supported for source textures when painting. This limitation is set by CreateTempUncompressedTexture.
```

<a id="sym-1061121"></a>

## TexturePaintHelpers::GetTempUncompressedTexturePixelFormat

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 74 · prototype

```
UE_API EPixelFormat TexturePaintHelpers::GetTempUncompressedTexturePixelFormat()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060871)

Комментарий исходника

```
Returns the pixel format that CreateTempUncompressedTexture uses to create render target data for painting.
```

<a id="sym-1061122"></a>

## TexturePaintHelpers::CreateTempUncompressedTexture

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 77 · prototype

```
UE_API UTexture2D * TexturePaintHelpers::CreateTempUncompressedTexture(UTexture2D * SourceTexture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060872)

Комментарий исходника

```
Static: Creates a temporary texture used to transfer data to a render target in memory
```

<a id="sym-1061123"></a>

## TexturePaintHelpers::SetupInitialRenderTargetData

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 80 · prototype

```
UE_API void TexturePaintHelpers::SetupInitialRenderTargetData(UTexture2D * InTextureSource,UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060873)

Комментарий исходника

```
Makes sure that the render target is ready to paint on
```

<a id="sym-1061124"></a>

## TexturePaintHelpers::FindMaterialIndicesUsingTexture

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 83 · prototype

```
UE_API void TexturePaintHelpers::FindMaterialIndicesUsingTexture(const UTexture * Texture,const UMeshComponent * MeshComponent,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060874)

Комментарий исходника

```
Tries to find Materials using the given Texture and retrieve the corresponding material indices from the MEsh Compon
```

<a id="sym-1061125"></a>

## TexturePaintHelpers::RetrieveMeshSectionsForTextures

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 86 · prototype

```
UE_API void TexturePaintHelpers::RetrieveMeshSectionsForTextures(const UMeshComponent * MeshComponent,int32 LODIndex,TArray<const UTexture * > Textures,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060875)

Комментарий исходника

```
Retrieve LOD mesh sections from MeshComponent which use one of the given textures
```

<a id="sym-1061126"></a>

## TexturePaintHelpers::RetrieveMeshSectionsForMaterialIndices

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 89 · prototype

```
UE_API void TexturePaintHelpers::RetrieveMeshSectionsForMaterialIndices(const UMeshComponent * MeshComponent,int32 LODIndex,const TArray<int32> & MaterialIndices,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060876)

Комментарий исходника

```
Retrieve LOD mesh sections from MeshComponent which contain one of the Material Indices
```

<a id="sym-1061127"></a>

## TexturePaintHelpers::RetrieveTexturesForComponent

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 92 · prototype

```
UE_API void TexturePaintHelpers::RetrieveTexturesForComponent(const UMeshComponent * Component,IMeshPaintGeometryAdapter * Adapter,TArray<FPaintableTexture> & OutTextures)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060878)

Комментарий исходника

```
Retrieves all Paintable Textures from the given MeshComponent
```

<a id="sym-1061128"></a>

## TexturePaintHelpers::DoesMeshComponentUseTexture

Source/Editor/MeshPaint/Public/TexturePaintHelpers.h, строка 95 · prototype

```
UE_API bool TexturePaintHelpers::DoesMeshComponentUseTexture(UMeshComponent * MeshComponent,UTexture * Texture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060877)

Комментарий исходника

```
Checks whether or not the given MeshComponent's materials use the specified texture
```

<a id="sym-1061129"></a>

## FSkeletonTreeMirrorScopeItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 27 · prototype

```
FSkeletonTreeMirrorScopeItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreeMirrorScopeItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1061130"></a>

## FSkeletonTreeMirrorScopeItem::FSkeletonTreeMirrorScopeItem

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 29 · function

```
FSkeletonTreeMirrorScopeItem::FSkeletonTreeMirrorScopeItem(const TWeakObjectPtr<UMirrorDataTable> & InMirrorDataTable,const FName & InBoneName,bool bInIsVirtualBone,const TSharedRef<ISkeletonTree> & InSkeletonTree)
```

AST · строки 29–35

```
30 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , MirrorTable(InMirrorDataTable) , bIsVirtualBone(bInIsVirtualBone) , BoneName(InBoneName)
34 Пустое тело функции.
```

<a id="sym-1061131"></a>

## FSkeletonTreeMirrorScopeItem::GenerateWidgetForNameColumn

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 38 · function

```
void FSkeletonTreeMirrorScopeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 38–63

```
40 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 1.0f)) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FSkeletonTreeMirrorScopeItem::GetCheckBoxState) .OnCheckStateChanged(this, &FSkeletonTreeMirrorScopeItem::OnCheckBoxStateChanged) .ToolTipText(this, &FSkeletonTreeMirrorScopeItem::GetBoneToolTip) ]
51 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &FSkeletonTreeMirrorScopeItem::GetBoneTextColor, InIsSelected) .Text(FText::FromName(GetRowItemName())) .HighlightText(FilterText) .Font(this, &FSkeletonTreeMirrorScopeItem::GetBoneTextFont) .ToolTipText(this, &FSkeletonTreeMirrorScopeItem::GetBoneToolTip) ]
```

<a id="sym-1061132"></a>

## FSkeletonTreeMirrorScopeItem::GenerateWidgetForDataColumn

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 65 · function

```
TSharedRef<SWidget> FSkeletonTreeMirrorScopeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 65–68

```
67 Возвращает SNullWidget::NullWidget
```

<a id="sym-1061133"></a>

## FSkeletonTreeMirrorScopeItem::GetRowItemName

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 70 · function

```
FName FSkeletonTreeMirrorScopeItem::GetRowItemName() const
```

AST · строки 70–73

```
72 Возвращает BoneName
```

<a id="sym-1061134"></a>

## FSkeletonTreeMirrorScopeItem::GetCheckBoxState

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 78 · function

```
ECheckBoxState FSkeletonTreeMirrorScopeItem::GetCheckBoxState() const
```

AST · строки 78–83

```
80 Возвращает (MirrorTable.IsValid() && MirrorTable->BoneScopeNameList.Contains(BoneName)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1061135"></a>

## FSkeletonTreeMirrorScopeItem::OnCheckBoxStateChanged

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 85 · function

```
void FSkeletonTreeMirrorScopeItem::OnCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 85–100

```
87 Если (MirrorTable.IsValid())
89   Если (NewState == ECheckBoxState::Checked)
91     Вызывает MirrorTable->BoneScopeNameList.Add(BoneName)
93   Иначе
95     Вызывает MirrorTable->BoneScopeNameList.Remove(BoneName)
98   Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061136"></a>

## FSkeletonTreeMirrorScopeItem::GetBoneTextFont

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 102 · function

```
FSlateFontInfo FSkeletonTreeMirrorScopeItem::GetBoneTextFont() const
```

AST · строки 102–108

```
104 Объявляет — const bool bInScope = MirrorTable.IsValid() && MirrorTable->BoneScopeNameList.Contains(BoneName);
105 Возвращает bInScope ? FAppStyle::GetWidgetStyle<FTextBlockStyle>("SkeletonTree.NormalFont").Font : FAppStyle::GetWidgetStyle<FTextBlockStyle>("SkeletonTree.ItalicFont").Font
```

<a id="sym-1061137"></a>

## FSkeletonTreeMirrorScopeItem::GetBoneTextColor

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 110 · function

```
FSlateColor FSkeletonTreeMirrorScopeItem::GetBoneTextColor(FIsSelected InIsSelected) const
```

AST · строки 110–118

```
112 Объявляет — const bool bInScope = MirrorTable.IsValid() && MirrorTable->BoneScopeNameList.Contains(GetRowItemName());
113 Если (bInScope)
115   Возвращает !bIsVirtualBone ? FSlateColor::UseForeground() : FSlateColor(FLinearColor(0.4f, 0.4f, 1.f))
117 Возвращает !bIsVirtualBone ? FSlateColor::UseSubduedForeground() : FSlateColor(FLinearColor(0.4f, 0.4f, 1.f, 0.5f))
```

<a id="sym-1061138"></a>

## FSkeletonTreeMirrorScopeItem::GetBoneToolTip

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 120 · function

```
FText FSkeletonTreeMirrorScopeItem::GetBoneToolTip() const
```

AST · строки 120–128

```
122 Если (MirrorTable.IsValid() && MirrorTable->BoneScopeNameList.Contains(BoneName))
124   Возвращает LOCTEXT("IncludedBone_ToolTip", "This bone will be included when refreshing the mirror table. Right-click to remove it.")
127 Возвращает LOCTEXT("ExcludedBone_ToolTip", "This bone will be skipped when refreshing the mirror table. Right-click to include it.")
```

<a id="sym-1061139"></a>

## FMirrorDataTableEditorSkeletonTreeBuilder::FMirrorDataTableEditorSkeletonTreeBuilder

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 142 · function

```
FMirrorDataTableEditorSkeletonTreeBuilder::FMirrorDataTableEditorSkeletonTreeBuilder(const TWeakObjectPtr<UMirrorDataTable> & InMirrorDataTable,const FSkeletonTreeBuilderArgs & InBuilderArgs)
```

AST · строки 142–146

```
143 Инициализирует — : FSkeletonTreeBuilder(InBuilderArgs) , MirrorTable(InMirrorDataTable)
145 Пустое тело функции.
```

<a id="sym-1061140"></a>

## FMirrorDataTableEditorSkeletonTreeBuilder::Build

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 149 · function

```
void FMirrorDataTableEditorSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 149–251

```
151 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
152 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
154   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
155   Завершает вызов без значения
158 Объявляет — const USkeleton& Skeleton = EditableSkeleton->GetSkeleton();
159 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.GetReferenceSkeleton();
161 Операция — struct FBoneInfo { FBoneInfo(const FName& InBoneName, const FName& InParentName, int32 InDepth) : BoneName(InBoneName) , ParentName(InParentName) , Depth(InDepth) { SortString = BoneName.ToString(); SortNumber = 0; SortLength = SortString.Len(); // Split the bone name into string prefix and numeric suffix for sorting (different from FName to support leading zeros in the numeric suffix) int32 Index = SortLength - 1; for (int32 PlaceValue = 1; Index >= 0 && FChar::IsDigit(SortString[Index]); --Index, PlaceValue *= 10) { SortNumber += static_cast<int32>(SortString[Index] - '0') * PlaceValue; } SortString.LeftInline(Index + 1, EAllowShrinking::No); } bool operator<(const FBoneInfo& RHS) { // Sort parents before children if (Depth != RHS.Depth) { return Depth < RHS.Depth; } // Sort alphabetically by string prefix if (int32 SplitNameComparison = SortString.Compare(RHS.SortString)) { return SplitNameComparison < 0; } // Sort by number if the string prefixes match if (SortNumber != RHS.SortNumber) { return SortNumber < RHS.SortNumber; } // Sort by length to give us the equivalent to alphabetical sorting if the numbers match (which gives us the following sort order: bone_, bone_0, bone_00, bone_000, bone_001, bone_01, bone_1, etc) return (SortNumber == 0) ? SortLength < RHS.SortLength : SortLength > RHS.SortLength; } FName BoneName = NAME_None; FName ParentName = NAME_None; int32 Depth = 0; FString SortString; int32 SortNumber = 0; int32 SortLength = 0; }
214 Объявляет — TArray<FBoneInfo> Bones;
215 Вызывает Bones.Reserve(RefSkeleton.GetRawBoneNum())
218 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
220   Объявляет — const FName& BoneName = RefSkeleton.GetBoneName(BoneIndex);
222   Объявляет — FName ParentName = NAME_None;
223   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
224   Объявляет — int32 Depth = 0;
225   Если (ParentIndex != INDEX_NONE)
227     Записывает в ParentName значение RefSkeleton.GetBoneName(ParentIndex)
228     Записывает в Depth значение Bones[ParentIndex].Depth + 1
231   Вызывает Bones.Emplace(BoneName, ParentName, Depth)
235 Вызывает Algo::Sort(Bones)
238 Перебор — for (const FBoneInfo& Bone : Bones)
240   Объявляет — TSharedRef<ISkeletonTreeItem> DisplayBone = MakeShareable(new FSkeletonTreeMirrorScopeItem(MirrorTable, Bone.BoneName, false, SkeletonTreePtr.Pin().ToSharedRef()));
241   Вызывает Output.Add(DisplayBone, Bone.ParentName, FSkeletonTreeMirrorScopeItem::GetTypeId())
245 Объявляет — const TArray<FVirtualBone>& VirtualBones = EditableSkeleton->GetSkeleton().GetVirtualBones();
246 Перебор — for (const FVirtualBone& VirtualBone : VirtualBones)
248   Объявляет — TSharedRef<ISkeletonTreeItem> DisplayBone = MakeShareable(new FSkeletonTreeMirrorScopeItem(MirrorTable, VirtualBone.VirtualBoneName, true, SkeletonTreePtr.Pin().ToSharedRef()));
249   Вызывает Output.Add(DisplayBone, VirtualBone.SourceBoneName, FSkeletonTreeMirrorScopeItem::GetTypeId(), true)
```

<a id="sym-1061141"></a>

## FMirrorDataTableEditorSkeletonTreeBuilder::Build::FBoneInfo::FBoneInfo

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 163 · function

```
FMirrorDataTableEditorSkeletonTreeBuilder::Build::FBoneInfo::FBoneInfo(const FName & InBoneName,const FName & InParentName,int32 InDepth)
```

AST · строки 163–179

```
164 Инициализирует — : BoneName(InBoneName) , ParentName(InParentName) , Depth(InDepth)
168 Записывает в SortString значение BoneName.ToString()
169 Записывает в SortNumber значение 0
170 Записывает в SortLength значение SortString.Len()
173 Объявляет — int32 Index = SortLength - 1;
174 Цикл — for (int32 PlaceValue = 1; Index >= 0 && FChar::IsDigit(SortString[Index]); --Index, PlaceValue *= 10)
176   Обновляет SortNumber операцией += с static_cast<int32>(SortString[Index] - '0') * PlaceValue
178 Вызывает SortString.LeftInline(Index + 1, EAllowShrinking::No)
```

<a id="sym-1061142"></a>

## FMirrorDataTableEditorSkeletonTreeBuilder::Build::FBoneInfo::operator <

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 181 · function

```
bool FMirrorDataTableEditorSkeletonTreeBuilder::Build::FBoneInfo::operator <(const FBoneInfo & RHS)
```

AST · строки 181–203

```
184 Если (Depth != RHS.Depth)
186   Возвращает Depth < RHS.Depth
190 Если (int32 SplitNameComparison = SortString.Compare(RHS.SortString))
192   Возвращает SplitNameComparison < 0
196 Если (SortNumber != RHS.SortNumber)
198   Возвращает SortNumber < RHS.SortNumber
202 Возвращает (SortNumber == 0) ? SortLength < RHS.SortLength : SortLength > RHS.SortLength
```

<a id="sym-1061143"></a>

## FMirrorDataTableCustomization::MakeInstance

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 259 · function

```
TSharedRef<IDetailCustomization> FMirrorDataTableCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMirrorDataTableCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает MakeShareable(new FMirrorDataTableCustomization)
```

<a id="sym-1061144"></a>

## FMirrorDataTableCustomization::CustomizeDetails

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 264 · function

```
void FMirrorDataTableCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 264–728

```
266 Записывает в DetailLayoutBuilder значение &DetailBuilder
270 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
271 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
273 Если (Objects.Num() > 0)
275   Записывает в MirrorTable значение Cast<UMirrorDataTable>(Objects[0].Get())
281 Объявляет — FSkeletonTreeBuilderArgs BuilderArgs;
282 Записывает в BuilderArgs.bShowBones значение true
283 Записывает в BuilderArgs.bShowSockets значение false
284 Записывает в BuilderArgs.bShowAttachedAssets значение false
285 Записывает в BuilderArgs.bShowVirtualBones значение true
287 Объявляет — FSkeletonTreeArgs TreeArgs;
288 Записывает в TreeArgs.Mode значение ESkeletonTreeMode::Picker
289 Записывает в TreeArgs.bAllowMeshOperations значение false
290 Записывает в TreeArgs.bAllowSkeletonOperations значение false
291 Записывает в TreeArgs.bShowBlendProfiles значение false
292 Записывает в TreeArgs.bShowFilterMenu значение false
293 Записывает в TreeArgs.bHideBonesByDefault значение false
294 Записывает в TreeArgs.bAllowInvisibleItemSelection значение true
295 Записывает в TreeArgs.ContextName значение TEXT("MirrorDataTableCustomization")
296 Записывает в TreeArgs.Builder значение SkeletonTreeBuilder = MakeShared<FMirrorDataTableEditorSkeletonTreeBuilder>(MirrorTable, BuilderArgs)
297 Записывает в TreeArgs.Extenders значение MakeShared<FExtender>()
298 Вызывает TreeArgs.Extenders->AddMenuExtension("SkeletonTreeContextMenu", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { // Returns the given bone and all its descendants from the skeleton hierarchy. // Works for both regular and virtual bones since both are present in FReferenceSkeleton. auto GetBoneAndDescendants = [this](FName BoneName) -> TArray<FName> { TArray<FName> Result; if (!MirrorTable.IsValid() || !MirrorTable->Skeleton) { return Result; } const FReferenceSkeleton& RefSkel = MirrorTable->Skeleton->GetReferenceSkeleton(); const int32 RootIndex = RefSkel.FindBoneIndex(BoneName); if (RootIndex == INDEX_NONE) { return Result; } Result.Add(BoneName); const int32 NumBones = RefSkel.GetNum(); for (int32 i = RootIndex + 1; i < NumBones; ++i) { int32 ParentIndex = RefSkel.GetParentIndex(i); while (ParentIndex != INDEX_NONE) { if (ParentIndex == RootIndex) { Result.Add(RefSkel.GetBoneName(i)); break; } if (ParentIndex < RootIndex) { break; } ParentIndex = RefSkel.GetParentIndex(ParentIndex); } } return Result; }; InMenuBuilder.BeginSection("MirrorTableScope", LOCTEXT("MirrorTableScopeSection", "Scope")); InMenuBuilder.AddMenuEntry( LOCTEXT("MenuLabel", "Include bone"), LOCTEXT("MenuTooltip", "This bone will be included the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("IncludeBone", "Include bone when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { MirrorTable->BoneScopeNameList.Add(SelectedItem->GetRowItemName()); } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { if (!MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName())) { return true; } } return false; }) ) ); InMenuBuilder.AddMenuEntry( LOCTEXT("RemoveMenuLabel", "Exclude bone"), LOCTEXT("RemoveMenuTooltip", "This bone will be skipped the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("ExcludeBone", "Exclude bone when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { MirrorTable->BoneScopeNameList.Remove(SelectedItem->GetRowItemName()); } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { if (MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName())) { return true; } } return false; }) ) ); InMenuBuilder.AddMenuEntry( LOCTEXT("IncludeWithChildrenLabel", "Include bone and children"), LOCTEXT("IncludeWithChildrenTooltip", "This bone and all its children will be included the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("IncludeBoneAndChildren", "Include bone and children when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { MirrorTable->BoneScopeNameList.Add(BoneName); } } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { if (!MirrorTable->BoneScopeNameList.Contains(BoneName)) { return true; } } } return false; }) ) ); InMenuBuilder.AddMenuEntry( LOCTEXT("ExcludeWithChildrenLabel", "Exclude bone and children"), LOCTEXT("ExcludeWithChildrenTooltip", "This bone and all its children will be excluded the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("ExcludeBoneAndChildren", "Exclude bone and children when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { MirrorTable->BoneScopeNameList.Remove(BoneName); } } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { if (MirrorTable->BoneScopeNameList.Contains(BoneName)) { return true; } } } return false; }) ) ); InMenuBuilder.EndSection(); }) )
531 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
533 Если (MirrorTable.IsValid() && MirrorTable->Skeleton)
535   Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(MirrorTable->Skeleton, TreeArgs)
541 Объявляет — IDetailCategoryBuilder& CreateTableCategory = DetailBuilder.EditCategory("CreateTable");
542 Объявляет — TSharedPtr<IPropertyHandle> FindReplaceHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UMirrorDataTable, MirrorFindReplaceExpressions));
545 Если (FindReplaceHandle.IsValid())
547   Объявляет — IDetailPropertyRow& Row = CreateTableCategory.AddProperty(FindReplaceHandle);
549   Объявляет — static const FText InfoText = LOCTEXT("FindReplaceOrderInfo", "Expressions are evaluated from top to bottom. The first matching expression is used.");
552   Операция — Row.CustomWidget(true) .NameContent() [ SNew(SHorizontalBox) .ToolTipText(InfoText) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ FindReplaceHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Info")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
579 Объявляет — IDetailCategoryBuilder& ImportCategory = DetailBuilder.EditCategory("Import");
580 Вызывает ImportCategory.SetSortOrder(INT_MAX)
582 Записывает в BoneScopeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMirrorDataTable, BoneScope))
585 Вызывает ImportCategory.AddProperty(BoneScopeHandle)
588 Вызывает BoneScopeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { if (DetailLayoutBuilder) { DetailLayoutBuilder->ForceRefreshDetails(); } }) )
598 Операция — ImportCategory.AddCustomRow(LOCTEXT("SpecificBoneListFilter", "Specific Bone List")) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { if (!BoneScopeHandle.IsValid()) { return EVisibility::Collapsed; } uint8 RawValue = 0; if (BoneScopeHandle->GetValue(RawValue) != FPropertyAccess::Success) { return EVisibility::Collapsed; } const EMirrorTableBoneRefreshScope Scope = static_cast<EMirrorTableBoneRefreshScope>(RawValue); return Scope == EMirrorTableBoneRefreshScope::ExplicitBoneList ? EVisibility::Visible : EVisibility::Collapsed; }) ) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(-8.f, 0.f, 0.f, 0.f)) [ SNew(SExpandableArea) .InitiallyCollapsed(false) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Padding(FMargin(0.f, 4.f, 0.f, 0.f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SpecificBoneListLabel", "Specific Bones")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text_Lambda([this]() { if (!MirrorTable.IsValid() || MirrorTable->BoneScopeNameList.Num() == 0) { return LOCTEXT("SelectedBoneCountEmpty", "(none — add bones below)"); } return FText::Format(LOCTEXT("SelectedBoneCount", "({0} selected)"), MirrorTable->BoneScopeNameList.Num()); }) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.f) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("SelectAllBonesLabel", "Select All")) .ToolTipText(LOCTEXT("SelectAllBonesTooltip", "Add all bones from the skeleton to the list.")) .IsEnabled_Lambda([this]() { if (!MirrorTable.IsValid() || !MirrorTable->Skeleton) { return false; } const int32 TotalBones = MirrorTable->Skeleton->GetReferenceSkeleton().GetRawBoneNum(); return MirrorTable->BoneScopeNameList.Num() < TotalBones; }) .OnClicked_Lambda([this]() { if (MirrorTable.IsValid() && MirrorTable->Skeleton) { const FReferenceSkeleton& RefSkeleton = MirrorTable->Skeleton->GetReferenceSkeleton(); for (int32 i = 0; i < RefSkeleton.GetRawBoneNum(); ++i) { MirrorTable->BoneScopeNameList.Add(RefSkeleton.GetBoneName(i)); } MirrorTable->InvalidateCachedSkeletonData(); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ClearAllBonesLabel", "Clear All")) .ToolTipText(LOCTEXT("ClearAllBonesTooltip", "Clear the bone list and switch back to using the full skeleton.")) .OnClicked_Lambda([this]() { if (MirrorTable.IsValid() && BoneScopeHandle.IsValid()) { MirrorTable->BoneScopeNameList.Empty(); MirrorTable->InvalidateCachedSkeletonData(); BoneScopeHandle->SetValue(static_cast<uint8>(EMirrorTableBoneRefreshScope::FullSkeleton)); } return FReply::Handled(); }) ] ] .BodyContent() [ SNew(SBox) .MinDesiredWidth(300.f) .MaxDesiredHeight(600.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SkeletonTree.IsValid() ? StaticCastSharedRef<SWidget>(SkeletonTree.ToSharedRef()) : StaticCastSharedRef<SWidget>(SNew(STextBlock).Text(LOCTEXT("NoSkeleton", "No skeleton available."))) ] ] ] ] ]
```

<a id="sym-1061145"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 299 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 299–528

```
298 Захват лямбды — [this]
302 Объявляет — auto GetBoneAndDescendants = [this](FName BoneName) -> TArray<FName> { TArray<FName> Result; if (!MirrorTable.IsValid() || !MirrorTable->Skeleton) { return Result; } const FReferenceSkeleton& RefSkel = MirrorTable->Skeleton->GetReferenceSkeleton(); const int32 RootIndex = RefSkel.FindBoneIndex(BoneName); if (RootIndex == INDEX_NONE) { return Result; } Result.Add(BoneName); const int32 NumBones = RefSkel.GetNum(); for (int32 i = RootIndex + 1; i < NumBones; ++i) { int32 ParentIndex = RefSkel.GetParentIndex(i); while (ParentIndex != INDEX_NONE) { if (ParentIndex == RootIndex) { Result.Add(RefSkel.GetBoneName(i)); break; } if (ParentIndex < RootIndex) { break; } ParentIndex = RefSkel.GetParentIndex(ParentIndex); } } return Result; };
342 Вызывает InMenuBuilder.BeginSection("MirrorTableScope", LOCTEXT("MirrorTableScopeSection", "Scope"))
344 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("MenuLabel", "Include bone"), LOCTEXT("MenuTooltip", "This bone will be included the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("IncludeBone", "Include bone when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { MirrorTable->BoneScopeNameList.Add(SelectedItem->GetRowItemName()); } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { if (!MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName())) { return true; } } return false; }) ) )
387 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("RemoveMenuLabel", "Exclude bone"), LOCTEXT("RemoveMenuTooltip", "This bone will be skipped the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("ExcludeBone", "Exclude bone when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { MirrorTable->BoneScopeNameList.Remove(SelectedItem->GetRowItemName()); } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { if (MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName())) { return true; } } return false; }) ) )
430 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("IncludeWithChildrenLabel", "Include bone and children"), LOCTEXT("IncludeWithChildrenTooltip", "This bone and all its children will be included the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("IncludeBoneAndChildren", "Include bone and children when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { MirrorTable->BoneScopeNameList.Add(BoneName); } } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { if (!MirrorTable->BoneScopeNameList.Contains(BoneName)) { return true; } } } return false; }) ) )
479 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ExcludeWithChildrenLabel", "Exclude bone and children"), LOCTEXT("ExcludeWithChildrenTooltip", "This bone and all its children will be excluded the next time the mirror table is refreshed from the skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return; } FScopedTransaction Transaction(LOCTEXT("ExcludeBoneAndChildren", "Exclude bone and children when refreshing")); MirrorTable->Modify(); for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { MirrorTable->BoneScopeNameList.Remove(BoneName); } } MirrorTable->InvalidateCachedSkeletonData(); }), FCanExecuteAction::CreateLambda([this, GetBoneAndDescendants]() { if (!MirrorTable.IsValid() || !SkeletonTree.IsValid()) { return false; } for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems()) { for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName())) { if (MirrorTable->BoneScopeNameList.Contains(BoneName)) { return true; } } } return false; }) ) )
527 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1061146"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0202

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 303 · function

```
TArray<FName> FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0202(FName BoneName)
```

Лямбда AST · строки 303–340

```
302 Захват лямбды — [this]
304 Объявляет — TArray<FName> Result;
305 Если (!MirrorTable.IsValid() || !MirrorTable->Skeleton)
307   Возвращает Result
310 Объявляет — const FReferenceSkeleton& RefSkel = MirrorTable->Skeleton->GetReferenceSkeleton();
311 Объявляет — const int32 RootIndex = RefSkel.FindBoneIndex(BoneName);
312 Если (RootIndex == INDEX_NONE)
314   Возвращает Result
317 Вызывает Result.Add(BoneName)
319 Объявляет — const int32 NumBones = RefSkel.GetNum();
320 Цикл — for (int32 i = RootIndex + 1; i < NumBones; ++i)
322   Объявляет — int32 ParentIndex = RefSkel.GetParentIndex(i);
323   Цикл с условием — while (ParentIndex != INDEX_NONE)
325     Если (ParentIndex == RootIndex)
327       Вызывает Result.Add(RefSkel.GetBoneName(i))
327       Выходит из ближайшего цикла или switch — break;
330     Если (ParentIndex < RootIndex)
332       Выходит из ближайшего цикла или switch — break;
335     Записывает в ParentIndex значение RefSkel.GetParentIndex(ParentIndex)
339 Возвращает Result
```

<a id="sym-1061147"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0302

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 350 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0302()
```

Лямбда AST · строки 350–366

```
349 Захват лямбды — [this]
351 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
353   Завершает вызов без значения
356 Объявляет — FScopedTransaction Transaction(LOCTEXT("IncludeBone", "Include bone when refreshing"));
358 Вызывает MirrorTable->Modify()
360 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
362   Вызывает MirrorTable->BoneScopeNameList.Add(SelectedItem->GetRowItemName())
365 Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061148"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0402

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 368 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0402()
```

Лямбда AST · строки 368–383

```
367 Захват лямбды — [this]
369 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
371   Возвращает false
374 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
376   Если (!MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName()))
378     Возвращает true
382 Возвращает false
```

<a id="sym-1061149"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0502

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 393 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0502()
```

Лямбда AST · строки 393–409

```
392 Захват лямбды — [this]
394 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
396   Завершает вызов без значения
399 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExcludeBone", "Exclude bone when refreshing"));
401 Вызывает MirrorTable->Modify()
403 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
405   Вызывает MirrorTable->BoneScopeNameList.Remove(SelectedItem->GetRowItemName())
408 Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061150"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0602

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 411 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0602()
```

Лямбда AST · строки 411–426

```
410 Захват лямбды — [this]
412 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
414   Возвращает false
417 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
419   Если (MirrorTable->BoneScopeNameList.Contains(SelectedItem->GetRowItemName()))
421     Возвращает true
425 Возвращает false
```

<a id="sym-1061151"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0702

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 436 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0702()
```

Лямбда AST · строки 436–455

```
435 Захват лямбды — [this, GetBoneAndDescendants]
437 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
439   Завершает вызов без значения
442 Объявляет — FScopedTransaction Transaction(LOCTEXT("IncludeBoneAndChildren", "Include bone and children when refreshing"));
444 Вызывает MirrorTable->Modify()
446 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
448   Перебор — for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName()))
450     Вызывает MirrorTable->BoneScopeNameList.Add(BoneName)
454 Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061152"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0802

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 457 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0802()
```

Лямбда AST · строки 457–475

```
456 Захват лямбды — [this, GetBoneAndDescendants]
458 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
460   Возвращает false
463 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
465   Перебор — for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName()))
467     Если (!MirrorTable->BoneScopeNameList.Contains(BoneName))
469       Возвращает true
474 Возвращает false
```

<a id="sym-1061153"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0902

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 485 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0902()
```

Лямбда AST · строки 485–504

```
484 Захват лямбды — [this, GetBoneAndDescendants]
486 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
488   Завершает вызов без значения
491 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExcludeBoneAndChildren", "Exclude bone and children when refreshing"));
493 Вызывает MirrorTable->Modify()
495 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
497   Перебор — for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName()))
499     Вызывает MirrorTable->BoneScopeNameList.Remove(BoneName)
503 Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061154"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0a02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 506 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0102::__anon9ecb46ff0a02()
```

Лямбда AST · строки 506–523

```
505 Захват лямбды — [this, GetBoneAndDescendants]
507 Если (!MirrorTable.IsValid() || !SkeletonTree.IsValid())
509   Возвращает false
512 Перебор — for (TSharedPtr<ISkeletonTreeItem> SelectedItem : SkeletonTree->GetSelectedItems())
514   Перебор — for (const FName& BoneName : GetBoneAndDescendants(SelectedItem->GetRowItemName()))
516     Если (MirrorTable->BoneScopeNameList.Contains(BoneName))
518       Возвращает true
522 Возвращает false
```

<a id="sym-1061155"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0b02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 589 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0b02()
```

Лямбда AST · строки 589–594

```
588 Захват лямбды — [this]
590 Если (DetailLayoutBuilder)
592   Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1061156"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0c02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 600 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0c02()
```

Лямбда AST · строки 600–614

```
599 Захват лямбды — [this]
601 Если (!BoneScopeHandle.IsValid())
603   Возвращает EVisibility::Collapsed
606 Объявляет — uint8 RawValue = 0;
607 Если (BoneScopeHandle->GetValue(RawValue) != FPropertyAccess::Success)
609   Возвращает EVisibility::Collapsed
612 Объявляет — const EMirrorTableBoneRefreshScope Scope = static_cast<EMirrorTableBoneRefreshScope>(RawValue);
613 Возвращает Scope == EMirrorTableBoneRefreshScope::ExplicitBoneList ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1061157"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0d02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 645 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0d02()
```

Лямбда AST · строки 645–651

```
644 Захват лямбды — [this]
646 Если (!MirrorTable.IsValid() || MirrorTable->BoneScopeNameList.Num() == 0)
648   Возвращает LOCTEXT("SelectedBoneCountEmpty", "(none — add bones below)")
650 Возвращает FText::Format(LOCTEXT("SelectedBoneCount", "({0} selected)"), MirrorTable->BoneScopeNameList.Num())
```

<a id="sym-1061158"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0e02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 668 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0e02()
```

Лямбда AST · строки 668–675

```
667 Захват лямбды — [this]
669 Если (!MirrorTable.IsValid() || !MirrorTable->Skeleton)
671   Возвращает false
673 Объявляет — const int32 TotalBones = MirrorTable->Skeleton->GetReferenceSkeleton().GetRawBoneNum();
674 Возвращает MirrorTable->BoneScopeNameList.Num() < TotalBones
```

<a id="sym-1061159"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0f02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 677 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff0f02()
```

Лямбда AST · строки 677–688

```
676 Захват лямбды — [this]
678 Если (MirrorTable.IsValid() && MirrorTable->Skeleton)
680   Объявляет — const FReferenceSkeleton& RefSkeleton = MirrorTable->Skeleton->GetReferenceSkeleton();
681   Цикл — for (int32 i = 0; i < RefSkeleton.GetRawBoneNum(); ++i)
683     Вызывает MirrorTable->BoneScopeNameList.Add(RefSkeleton.GetBoneName(i))
685   Вызывает MirrorTable->InvalidateCachedSkeletonData()
687 Возвращает FReply::Handled()
```

<a id="sym-1061160"></a>

## FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff1002

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.cpp, строка 699 · function

```
FMirrorDataTableCustomization::CustomizeDetails::__anon9ecb46ff1002()
```

Лямбда AST · строки 699–708

```
698 Захват лямбды — [this]
700 Если (MirrorTable.IsValid() && BoneScopeHandle.IsValid())
702   Вызывает MirrorTable->BoneScopeNameList.Empty()
703   Вызывает MirrorTable->InvalidateCachedSkeletonData()
705   Вызывает BoneScopeHandle->SetValue(static_cast<uint8>(EMirrorTableBoneRefreshScope::FullSkeleton))
707 Возвращает FReply::Handled()
```

<a id="sym-1061161"></a>

## FMirrorDataTableCustomization::MakeInstance

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FMirrorDataTableCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061143)

<a id="sym-1061162"></a>

## FMirrorDataTableCustomization::CustomizeDetails

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableCustomization.h, строка 22 · prototype

```
void FMirrorDataTableCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061144)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1061163"></a>

## GetMirrorDataTableFromContext

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 29 · function

```
UMirrorDataTable * GetMirrorDataTableFromContext(const FToolMenuContext & Context)
```

AST · строки 29–46

```
31 Если (const UAssetEditorToolkitMenuContext* ToolkitMenuContext = Context.FindContext<UAssetEditorToolkitMenuContext>())
33   Если (ToolkitMenuContext && ToolkitMenuContext->Toolkit.IsValid())
35     Перебор — for (UObject* Object : ToolkitMenuContext->GetEditingObjects())
37       Если (Object && Object->IsA<UMirrorDataTable>())
39         Возвращает Cast<UMirrorDataTable>(Object)
45 Возвращает nullptr
```

<a id="sym-1061164"></a>

## GetMirrorTableRowFromContext

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 49 · function

```
FMirrorTableRow * GetMirrorTableRowFromContext(const FToolMenuContext & Context)
```

AST · строки 49–64

```
51 Объявляет — UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context);
52 Если (!MirrorTable)
54   Возвращает nullptr
57 Объявляет — const UDataTableRowMenuContext* RowCtx = Context.FindContext<UDataTableRowMenuContext>();
58 Если (!RowCtx || !RowCtx->RowDataPtr)
60   Возвращает nullptr
63 Возвращает MirrorTable->FindRow<FMirrorTableRow>(RowCtx->RowDataPtr->RowId, TEXT(""))
```

<a id="sym-1061165"></a>

## FMirrorDataTableEditorModule::StartupModule

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 66 · function

```
void FMirrorDataTableEditorModule::StartupModule()
```

AST · строки 66–90

```
69 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FMirrorDataTableEditorModule::RegisterMenus))
72 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
73 Вызывает PropertyModule.RegisterCustomClassLayout("MirrorDataTable", FOnGetDetailCustomizationInstance::CreateStatic(&FMirrorDataTableCustomization::MakeInstance))
76 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FMirrorDataTableEditorModule::OnPropertyChanged)
79 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { if (GEditor) { if (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { OnAssetOpenedHandle = AssetEditorSubsystem->OnAssetOpenedInEditor().AddRaw(this, &FMirrorDataTableEditorModule::OnAssetOpenedInEditor); } } } )
```

<a id="sym-1061166"></a>

## FMirrorDataTableEditorModule::StartupModule::__anon8a85cd130102

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 80 · function

```
FMirrorDataTableEditorModule::StartupModule::__anon8a85cd130102()
```

Лямбда AST · строки 80–88

```
79 Захват лямбды — [this]
81 Если (GEditor)
83   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
85     Записывает в OnAssetOpenedHandle значение AssetEditorSubsystem->OnAssetOpenedInEditor().AddRaw(this, &FMirrorDataTableEditorModule::OnAssetOpenedInEditor)
```

<a id="sym-1061167"></a>

## FMirrorDataTableEditorModule::ShutdownModule

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 92 · function

```
void FMirrorDataTableEditorModule::ShutdownModule()
```

AST · строки 92–124

```
94 Вызывает UToolMenus::UnRegisterStartupCallback(this)
96 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
98   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
99   Вызывает PropertyModule.UnregisterCustomClassLayout("MirrorDataTable")
103 Объявляет — TArray<TWeakObjectPtr<UMirrorDataTable>> Keys;
104 Вызывает ActiveSkeletonCallbacks.GetKeys(Keys)
105 Перебор — for (const TWeakObjectPtr<UMirrorDataTable>& WeakMirrorTable : Keys)
107   Если (UMirrorDataTable* MirrorTable = WeakMirrorTable.Get())
109     Вызывает UnbindSkeletonCallbacks(MirrorTable)
112 Вызывает ActiveSkeletonCallbacks.Empty()
115 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
117 Если (GEditor)
119   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
121     Вызывает AssetEditorSubsystem->OnAssetOpenedInEditor().Remove(OnAssetOpenedHandle)
```

<a id="sym-1061168"></a>

## FMirrorDataTableEditorModule::RegisterMenus

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 126 · function

```
void FMirrorDataTableEditorModule::RegisterMenus()
```

AST · строки 126–427

```
128 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
130 Если (UToolMenu* MirrorToolBarMenu = UToolMenus::Get()->ExtendMenu("AssetEditor.DataTableEditor.ToolBar"))
132   Вызывает MirrorToolBarMenu->AddDynamicSection("MirrorDataTableDynamicSection", FNewSectionConstructChoice( FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { if (!InMenu) { return; } // Don't extend anything if we're editing any other data table type. UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(InMenu->Context); if (!MirrorTable) { return; } // Our commands will go here. FToolMenuSection& Section = InMenu->FindOrAddSection("MirrorDataTable"); // Do a full sync/reimport from skeleton. FToolMenuEntry& ReimportFromSkeleton = Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_ReimportFromSkeleton", FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::Sync().WithNotification()); } ), LOCTEXT("ReimportLabel", "Reimport from Skeleton"), TAttribute<FText>::CreateLambda([MirrorTable]() -> FText { static const FText OperationDescription = LOCTEXT("ReimportOperationDescription", "Syncs the table with the skeleton: adds missing entries, updates existing ones, and disables stale entries."); if (!MirrorTable) { return OperationDescription; } switch (MirrorTable->GetSkeletonSyncStatus()) { case UMirrorDataTable::ESyncStatus::Stale: return FText::Format(LOCTEXT("ReimportToolTip_Stale", "(Out of sync): {0}"), OperationDescription); case UMirrorDataTable::ESyncStatus::UpToDate: return FText::Format(LOCTEXT("ReimportToolTip_UpToDate", "(Up to date): {0}"), OperationDescription); default: return FText::Format(LOCTEXT("ReimportToolTip_Unknown", "(Unknown): {0}"), OperationDescription); } }), TAttribute<FSlateIcon>::CreateStatic(&FMirrorDataTableEditorModule::GetStatusIcon, MirrorTable) )); ReimportFromSkeleton.StyleNameOverride = FName("CalloutToolbar"); // Reimport from skeleton partially. FToolMenuEntry& ReimportFromSkeletonOptions = Section.AddEntry(FToolMenuEntry::InitComboButton( "MDT_ReimportFromSkeletonOptions", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([this](const FToolMenuContext& Context) { static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ReimportFromSkeletonMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); FToolMenuSection& ActionsSection = Menu->FindOrAddSection("Modes", LOCTEXT("ModesLabel", "Actions")); // Only add missing entries. ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("AddMissingLabel", "Add Missing Entries"), LOCTEXT("AddMissingTooltip", "Only add rows for skeleton entries that do not yet exist in the mirror data table."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::AddMissingOnly().WithNotification() ); } ) ); // Update existing entries. ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("UpdateExistingEntriesLabel", "Update Existing Entries"), LOCTEXT("UpdateExistingEntriesTooltip", "Only update existing rows."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::UpdateExisting().WithNotification() ); } ) ); ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("DisableStaleEntriesLabel", "Disable Stale Entries"), LOCTEXT("DisableStaleEntriesToolTip", "Only disables entries found in table but not in skeleton."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { UMirrorDataTable::FFindReplaceOptions Options; Options.Flags |= UMirrorDataTable::FFindReplaceOptions::EFlags::DisableStaleRows; Options.bShowNotification = true; ExecuteMenuAction_ReimportFromSkeleton(Context, Options); } ) ); FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("OptionsLabel", "Options")); OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("MapToSelfLabel", "Default to self on find/replace failure"), LOCTEXT("MapToSelfTooltip", "Maps entry name to itself when the find/replace fails to find a mirror entry name."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf = !AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } return false; } ) ), EUserInterfaceActionType::Check ); } return UToolMenus::Get()->GenerateWidget(MenuName, Context); }) ), FText::GetEmpty(), LOCTEXT("ReimportFromSkeletonOptions", "Choose a reimport action") )); ReimportFromSkeletonOptions.StyleNameOverride = FName("CalloutToolbar"); ReimportFromSkeletonOptions.ToolBarData.bSimpleComboBox = true;; // Validate and inform user. FToolMenuEntry& Validate = Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_Validate", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_Validate), LOCTEXT("ValidateLabel", "Validate"), LOCTEXT("ValidateTooltip", "Validate mirror data table is properly set up."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Validate") )); Validate.StyleNameOverride = FName("CalloutToolbar"); // Validation options. FToolMenuEntry& ValidateOptions = Section.AddEntry(FToolMenuEntry::InitComboButton( "MDT_ValidateOptions", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([](const FToolMenuContext& Context) { static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ValidateMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("ValidateOptionsLabel", "Options")); OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("ValidateOnOpenLabel", "Validate on Open"), LOCTEXT("ValidateOnOpenTooltip", "Automatically validate the mirror data table when it is opened in the editor. Only shows a notification if issues are found."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bValidateMirrorDataTableOnOpen = !AnimationSettings->bValidateMirrorDataTableOnOpen; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bValidateMirrorDataTableOnOpen; } return false; } ) ), EUserInterfaceActionType::Check ); } return UToolMenus::Get()->GenerateWidget(MenuName, Context); }) ), FText::GetEmpty(), LOCTEXT("ValidateOptionsTooltip", "Validation options") )); ValidateOptions.StyleNameOverride = FName("CalloutToolbar"); ValidateOptions.ToolBarData.bSimpleComboBox = true; // Only update existing entries (no stale entries). Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_AutoPair", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair), LOCTEXT("AutoPairLabel", "Auto Pair"), LOCTEXT("AutoPairTooltip", "Auto Pair using Find Replace Expressions"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AutomationTools.MenuIcon") )); // Clear all rows from the mirror data table. Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_ClearAll", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet), LOCTEXT("ClearAllLabel", "Clear Sheet"), LOCTEXT("ClearAllTooltip", "Remove all rows from the mirror data table."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete") )); // @todo: Preview changes option. Useful for big skeletons like meta human. }) ))
368 Если (UToolMenu* RowContextMenu = UToolMenus::Get()->ExtendMenu("DataTableEditor.RowContextMenu"))
370   Вызывает RowContextMenu->AddDynamicSection("MirrorDataTableRowDynamicSection", FNewSectionConstructChoice( FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (!InMenu) { return; } // Only add mirror-specific row actions when editing a MirrorDataTable. if (!GetMirrorDataTableFromContext(InMenu->Context)) { return; } const FMirrorTableRow* Row = GetMirrorTableRowFromContext(InMenu->Context); const bool bIsEnabled = Row ? Row->bEnabled : false; FToolMenuSection& Section = InMenu->FindOrAddSection("MirrorRowActions", LOCTEXT("MirrorRowActionsLabel", "Mirror")); // Toggle this row on/off without removing it from the table. { const FText EnableLabel = LOCTEXT("EnableRowLabel", "Enable Row"); const FText DisableLabel = LOCTEXT("DisableRowLabel", "Disable Row"); const FText EnableTooltip = LOCTEXT("EnableRowTooltip", "Mark this entry as active so it is used when mirroring animations."); const FText DisableTooltip = LOCTEXT("DisableRowTooltip", "Mark this entry as inactive. It stays in the table but won't be used when mirroring animations."); const FSlateIcon EnableIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"); const FSlateIcon DisableIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Hidden"); Section.AddMenuEntry( "MDT_ToggleRowEnabled", bIsEnabled ? DisableLabel : EnableLabel, bIsEnabled ? DisableTooltip : EnableTooltip, bIsEnabled ? DisableIcon : EnableIcon, FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled) ); } // Swap which name is the source and which is the mirror. Section.AddMenuEntry( "MDT_SwapPair", LOCTEXT("SwapPairLabel", "Swap Mirror Pair"), LOCTEXT("SwapPairTooltip", "Swap the source and mirror names for this entry."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "UMGEditor.Mirror"), FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair) ); // Auto-fill the mirrored name using the table's naming rules.
					Section.AddMenuEntry(
						"MDT_AutoPairRow",
						LOCTEXT("AutoPairRowLabel", "Auto Pair Row"),
						LOCTEXT("AutoPairRowTooltip", "Automatically fill in the mirrored name for this entry using the table's find/replace expressions."),
						FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AutomationTools.MenuIcon"), FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow) ); }) ))
```

<a id="sym-1061169"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 134 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202(UToolMenu* InMenu)
```

Лямбда AST · строки 134–363

```
133 Захват лямбды — [this]
135 Если (!InMenu)
137   Завершает вызов без значения
141 Объявляет — UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(InMenu->Context);
142 Если (!MirrorTable)
144   Завершает вызов без значения
148 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("MirrorDataTable");
151 Объявляет — FToolMenuEntry& ReimportFromSkeleton = Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_ReimportFromSkeleton", FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::Sync().WithNotification()); } ), LOCTEXT("ReimportLabel", "Reimport from Skeleton"), TAttribute<FText>::CreateLambda([MirrorTable]() -> FText { static const FText OperationDescription = LOCTEXT("ReimportOperationDescription", "Syncs the table with the skeleton: adds missing entries, updates existing ones, and disables stale entries."); if (!MirrorTable) { return OperationDescription; } switch (MirrorTable->GetSkeletonSyncStatus()) { case UMirrorDataTable::ESyncStatus::Stale: return FText::Format(LOCTEXT("ReimportToolTip_Stale", "(Out of sync): {0}"), OperationDescription); case UMirrorDataTable::ESyncStatus::UpToDate: return FText::Format(LOCTEXT("ReimportToolTip_UpToDate", "(Up to date): {0}"), OperationDescription); default: return FText::Format(LOCTEXT("ReimportToolTip_Unknown", "(Unknown): {0}"), OperationDescription); } }), TAttribute<FSlateIcon>::CreateStatic(&FMirrorDataTableEditorModule::GetStatusIcon, MirrorTable) ));
180 Записывает в ReimportFromSkeleton.StyleNameOverride значение FName("CalloutToolbar")
183 Объявляет — FToolMenuEntry& ReimportFromSkeletonOptions = Section.AddEntry(FToolMenuEntry::InitComboButton( "MDT_ReimportFromSkeletonOptions", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([this](const FToolMenuContext& Context) { static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ReimportFromSkeletonMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); FToolMenuSection& ActionsSection = Menu->FindOrAddSection("Modes", LOCTEXT("ModesLabel", "Actions")); // Only add missing entries. ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("AddMissingLabel", "Add Missing Entries"), LOCTEXT("AddMissingTooltip", "Only add rows for skeleton entries that do not yet exist in the mirror data table."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::AddMissingOnly().WithNotification() ); } ) ); // Update existing entries. ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("UpdateExistingEntriesLabel", "Update Existing Entries"), LOCTEXT("UpdateExistingEntriesTooltip", "Only update existing rows."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::UpdateExisting().WithNotification() ); } ) ); ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("DisableStaleEntriesLabel", "Disable Stale Entries"), LOCTEXT("DisableStaleEntriesToolTip", "Only disables entries found in table but not in skeleton."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { UMirrorDataTable::FFindReplaceOptions Options; Options.Flags |= UMirrorDataTable::FFindReplaceOptions::EFlags::DisableStaleRows; Options.bShowNotification = true; ExecuteMenuAction_ReimportFromSkeleton(Context, Options); } ) ); FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("OptionsLabel", "Options")); OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("MapToSelfLabel", "Default to self on find/replace failure"), LOCTEXT("MapToSelfTooltip", "Maps entry name to itself when the find/replace fails to find a mirror entry name."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf = !AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } return false; } ) ), EUserInterfaceActionType::Check ); } return UToolMenus::Get()->GenerateWidget(MenuName, Context); }) ), FText::GetEmpty(), LOCTEXT("ReimportFromSkeletonOptions", "Choose a reimport action") ));
279 Записывает в ReimportFromSkeletonOptions.StyleNameOverride значение FName("CalloutToolbar")
280 Записывает в ReimportFromSkeletonOptions.ToolBarData.bSimpleComboBox значение true
280 Операция — ;
283 Объявляет — FToolMenuEntry& Validate = Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_Validate", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_Validate), LOCTEXT("ValidateLabel", "Validate"), LOCTEXT("ValidateTooltip", "Validate mirror data table is properly set up."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Validate") ));
290 Записывает в Validate.StyleNameOverride значение FName("CalloutToolbar")
293 Объявляет — FToolMenuEntry& ValidateOptions = Section.AddEntry(FToolMenuEntry::InitComboButton( "MDT_ValidateOptions", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([](const FToolMenuContext& Context) { static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ValidateMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("ValidateOptionsLabel", "Options")); OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("ValidateOnOpenLabel", "Validate on Open"), LOCTEXT("ValidateOnOpenTooltip", "Automatically validate the mirror data table when it is opened in the editor. Only shows a notification if issues are found."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bValidateMirrorDataTableOnOpen = !AnimationSettings->bValidateMirrorDataTableOnOpen; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bValidateMirrorDataTableOnOpen; } return false; } ) ), EUserInterfaceActionType::Check ); } return UToolMenus::Get()->GenerateWidget(MenuName, Context); }) ), FText::GetEmpty(), LOCTEXT("ValidateOptionsTooltip", "Validation options") ));
341 Записывает в ValidateOptions.StyleNameOverride значение FName("CalloutToolbar")
342 Записывает в ValidateOptions.ToolBarData.bSimpleComboBox значение true
345 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_AutoPair", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair), LOCTEXT("AutoPairLabel", "Auto Pair"), LOCTEXT("AutoPairTooltip", "Auto Pair using Find Replace Expressions"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AutomationTools.MenuIcon") ))
354 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "MDT_ClearAll", FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet), LOCTEXT("ClearAllLabel", "Clear Sheet"), LOCTEXT("ClearAllTooltip", "Remove all rows from the mirror data table."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete") ))
```

<a id="sym-1061170"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130302

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 154 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130302(const FToolMenuContext& Context)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Вызывает ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::Sync().WithNotification())
```

<a id="sym-1061171"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130402

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 160 · function

```
FText FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130402()
```

Лямбда AST · строки 160–177

```
159 Захват лямбды — [MirrorTable]
161 Объявляет — static const FText OperationDescription = LOCTEXT("ReimportOperationDescription", "Syncs the table with the skeleton: adds missing entries, updates existing ones, and disables stale entries.");
163 Если (!MirrorTable)
165   Возвращает OperationDescription
168 Выбор ветви — switch (MirrorTable->GetSkeletonSyncStatus())
170   Ветка UMirrorDataTable::ESyncStatus::Stale
171     Возвращает FText::Format(LOCTEXT("ReimportToolTip_Stale", "(Out of sync): {0}"), OperationDescription)
172   Ветка UMirrorDataTable::ESyncStatus::UpToDate
173     Возвращает FText::Format(LOCTEXT("ReimportToolTip_UpToDate", "(Up to date): {0}"), OperationDescription)
174   Ветка default
175     Возвращает FText::Format(LOCTEXT("ReimportToolTip_Unknown", "(Unknown): {0}"), OperationDescription)
```

<a id="sym-1061172"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 187 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502(const FToolMenuContext& Context)
```

Лямбда AST · строки 187–274

```
186 Захват лямбды — [this]
188 Объявляет — static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ReimportFromSkeletonMenu";
190 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
192   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
193   Объявляет — FToolMenuSection& ActionsSection = Menu->FindOrAddSection("Modes", LOCTEXT("ModesLabel", "Actions"));
196   Вызывает ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("AddMissingLabel", "Add Missing Entries"), LOCTEXT("AddMissingTooltip", "Only add rows for skeleton entries that do not yet exist in the mirror data table."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::AddMissingOnly().WithNotification() ); } ) )
211   Вызывает ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("UpdateExistingEntriesLabel", "Update Existing Entries"), LOCTEXT("UpdateExistingEntriesTooltip", "Only update existing rows."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::UpdateExisting().WithNotification() ); } ) )
225   Вызывает ActionsSection.AddMenuEntry( NAME_None, LOCTEXT("DisableStaleEntriesLabel", "Disable Stale Entries"), LOCTEXT("DisableStaleEntriesToolTip", "Only disables entries found in table but not in skeleton."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { UMirrorDataTable::FFindReplaceOptions Options; Options.Flags |= UMirrorDataTable::FFindReplaceOptions::EFlags::DisableStaleRows; Options.bShowNotification = true; ExecuteMenuAction_ReimportFromSkeleton(Context, Options); } ) )
241   Объявляет — FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("OptionsLabel", "Options"));
243   Вызывает OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("MapToSelfLabel", "Default to self on find/replace failure"), LOCTEXT("MapToSelfTooltip", "Maps entry name to itself when the find/replace fails to find a mirror entry name."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf = !AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf; } return false; } ) ), EUserInterfaceActionType::Check )
273 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Context)
```

<a id="sym-1061173"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130602

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 202 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130602(const FToolMenuContext& Context)
```

Лямбда AST · строки 202–206

```
201 Захват лямбды — []
203 Вызывает ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::AddMissingOnly().WithNotification() )
```

<a id="sym-1061174"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130702

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 217 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130702(const FToolMenuContext& Context)
```

Лямбда AST · строки 217–221

```
216 Захват лямбды — []
218 Вызывает ExecuteMenuAction_ReimportFromSkeleton(Context, UMirrorDataTable::FFindReplaceOptions::UpdateExisting().WithNotification() )
```

<a id="sym-1061175"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130802

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 231 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130802(const FToolMenuContext& Context)
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — []
232 Объявляет — UMirrorDataTable::FFindReplaceOptions Options;
233 Обновляет Options.Flags операцией |= с UMirrorDataTable::FFindReplaceOptions::EFlags::DisableStaleRows
234 Записывает в Options.bShowNotification значение true
236 Вызывает ExecuteMenuAction_ReimportFromSkeleton(Context, Options)
```

<a id="sym-1061176"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130902

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 250 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130902()
```

Лямбда AST · строки 250–255

```
249 Захват лямбды — []
251 Если (UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
253   Записывает в AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf значение !AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf
```

<a id="sym-1061177"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130a02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 259 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130502::__anon8a85cd130a02()
```

Лямбда AST · строки 259–266

```
258 Захват лямбды — []
260 Если (UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
262   Возвращает AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf
265 Возвращает false
```

<a id="sym-1061178"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 297 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02(const FToolMenuContext& Context)
```

Лямбда AST · строки 297–336

```
296 Захват лямбды — []
298 Объявляет — static const FName MenuName = "AssetEditor.MirrorDataTableEditor.ValidateMenu";
300 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
302   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
303   Объявляет — FToolMenuSection& OptionsSection = Menu->FindOrAddSection("Options", LOCTEXT("ValidateOptionsLabel", "Options"));
305   Вызывает OptionsSection.AddMenuEntry( NAME_None, LOCTEXT("ValidateOnOpenLabel", "Validate on Open"), LOCTEXT("ValidateOnOpenTooltip", "Automatically validate the mirror data table when it is opened in the editor. Only shows a notification if issues are found."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { AnimationSettings->bValidateMirrorDataTableOnOpen = !AnimationSettings->bValidateMirrorDataTableOnOpen; } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get()) { return AnimationSettings->bValidateMirrorDataTableOnOpen; } return false; } ) ), EUserInterfaceActionType::Check )
335 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Context)
```

<a id="sym-1061179"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02::__anon8a85cd130c02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 312 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02::__anon8a85cd130c02()
```

Лямбда AST · строки 312–317

```
311 Захват лямбды — []
313 Если (UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
315   Записывает в AnimationSettings->bValidateMirrorDataTableOnOpen значение !AnimationSettings->bValidateMirrorDataTableOnOpen
```

<a id="sym-1061180"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02::__anon8a85cd130d02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 321 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130202::__anon8a85cd130b02::__anon8a85cd130d02()
```

Лямбда AST · строки 321–328

```
320 Захват лямбды — []
322 Если (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
324   Возвращает AnimationSettings->bValidateMirrorDataTableOnOpen
327 Возвращает false
```

<a id="sym-1061181"></a>

## FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130e02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 372 · function

```
FMirrorDataTableEditorModule::RegisterMenus::__anon8a85cd130e02(UToolMenu* InMenu)
```

Лямбда AST · строки 372–424

```
371 Захват лямбды — []
373 Если (!InMenu)
375   Завершает вызов без значения
379 Если (!GetMirrorDataTableFromContext(InMenu->Context))
381   Завершает вызов без значения
384 Объявляет — const FMirrorTableRow* Row = GetMirrorTableRowFromContext(InMenu->Context);
385 Объявляет — const bool bIsEnabled = Row ? Row->bEnabled : false;
387 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("MirrorRowActions", LOCTEXT("MirrorRowActionsLabel", "Mirror"));
391 Объявляет — const FText EnableLabel = LOCTEXT("EnableRowLabel", "Enable Row");
392 Объявляет — const FText DisableLabel = LOCTEXT("DisableRowLabel", "Disable Row");
393 Объявляет — const FText EnableTooltip = LOCTEXT("EnableRowTooltip", "Mark this entry as active so it is used when mirroring animations.");
394 Объявляет — const FText DisableTooltip = LOCTEXT("DisableRowTooltip", "Mark this entry as inactive. It stays in the table but won't be used when mirroring animations.");
395 Объявляет — const FSlateIcon EnableIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible");
396 Объявляет — const FSlateIcon DisableIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Hidden");
398 Вызывает Section.AddMenuEntry( "MDT_ToggleRowEnabled", bIsEnabled ? DisableLabel : EnableLabel, bIsEnabled ? DisableTooltip : EnableTooltip, bIsEnabled ? DisableIcon : EnableIcon, FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled) )
408 Вызывает Section.AddMenuEntry( "MDT_SwapPair", LOCTEXT("SwapPairLabel", "Swap Mirror Pair"), LOCTEXT("SwapPairTooltip", "Swap the source and mirror names for this entry."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "UMGEditor.Mirror"), FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair) )
417 Вызывает Section.AddMenuEntry( "MDT_AutoPairRow", LOCTEXT("AutoPairRowLabel", "Auto Pair Row"), LOCTEXT("AutoPairRowTooltip", "Automatically fill in the mirrored name for this entry using the table's find/replace expressions."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AutomationTools.MenuIcon"), FToolMenuExecuteAction::CreateStatic(&FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow) )
```

<a id="sym-1061182"></a>

## FMirrorDataTableEditorModule::BindSkeletonCallbacks

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 429 · function

```
void FMirrorDataTableEditorModule::BindSkeletonCallbacks(UMirrorDataTable * MirrorTable)
```

AST · строки 429–487

```
431 Если (!MirrorTable || !MirrorTable->Skeleton)
433   Завершает вызов без значения
437 Вызывает UnbindSkeletonCallbacks(MirrorTable)
439 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
440 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(MirrorTable->Skeleton);
442 Объявляет — FSkeletonCallbackHandles Handles;
443 Записывает в Handles.EditableSkeleton значение EditableSkeleton
444 Записывает в Handles.BoundSkeleton значение MirrorTable->Skeleton
447 Вызывает MirrorTable->Skeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateWeakLambda(MirrorTable, [MirrorTable]() { if (!MirrorTable->Skeleton) { return; } if (MirrorTable->GetSkeletonSyncStatus() == UMirrorDataTable::ESyncStatus::UpToDate) { return; } UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton hierarchy changed. Updating entries.", *MirrorTable->GetName()); MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync()); } ))
465 Если (EditableSkeleton && EditableSkeleton->IsSkeletonValid())
467   Вызывает EditableSkeleton->RegisterOnNotifiesChanged(FSimpleMulticastDelegate::FDelegate::CreateWeakLambda(MirrorTable, [MirrorTable]() { UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton notifies and/or sync markers changed. Updating entries.", *MirrorTable->GetName()); MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync()); } ))
476 Если (UAnimCurveMetaData* AnimCurveMetaData = MirrorTable->Skeleton->GetAssetUserData<UAnimCurveMetaData>())
478   Записывает в Handles.CurveMetaDataChangedHandle значение AnimCurveMetaData->RegisterOnCurveMetaDataChanged(FSimpleMulticastDelegate::FDelegate::CreateWeakLambda(MirrorTable, [MirrorTable]() { UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton curve names changed. Updating entries.", *MirrorTable->GetName()); MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync()); } ))
486 Вызывает ActiveSkeletonCallbacks.Add(MirrorTable, MoveTemp(Handles))
```

<a id="sym-1061183"></a>

## FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd130f02

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 448 · function

```
FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd130f02()
```

Лямбда AST · строки 448–461

```
447 Захват лямбды — [MirrorTable]
449 Если (!MirrorTable->Skeleton)
451   Завершает вызов без значения
454 Если (MirrorTable->GetSkeletonSyncStatus() == UMirrorDataTable::ESyncStatus::UpToDate)
456   Завершает вызов без значения
459 Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton hierarchy changed. Updating entries.", *MirrorTable->GetName())
460 Вызывает MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync())
```

<a id="sym-1061184"></a>

## FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd131002

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 468 · function

```
FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd131002()
```

Лямбда AST · строки 468–471

```
467 Захват лямбды — [MirrorTable]
469 Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton notifies and/or sync markers changed. Updating entries.", *MirrorTable->GetName())
470 Вызывает MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync())
```

<a id="sym-1061185"></a>

## FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd131102

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 479 · function

```
FMirrorDataTableEditorModule::BindSkeletonCallbacks::__anon8a85cd131102()
```

Лямбда AST · строки 479–482

```
478 Захват лямбды — [MirrorTable]
480 Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Skeleton curve names changed. Updating entries.", *MirrorTable->GetName())
481 Вызывает MirrorTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::Sync())
```

<a id="sym-1061186"></a>

## FMirrorDataTableEditorModule::UnbindSkeletonCallbacks

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 489 · function

```
void FMirrorDataTableEditorModule::UnbindSkeletonCallbacks(UMirrorDataTable * MirrorTable)
```

AST · строки 489–517

```
491 Объявляет — FSkeletonCallbackHandles* Handles = ActiveSkeletonCallbacks.Find(MirrorTable);
492 Если (!Handles)
494   Завершает вызов без значения
498 Если (USkeleton* BoundSkeleton = Handles->BoundSkeleton.Get())
500   Вызывает BoundSkeleton->UnregisterOnSkeletonHierarchyChanged(MirrorTable)
502   Если (Handles->EditableSkeleton)
504     Вызывает Handles->EditableSkeleton->UnregisterOnNotifiesChanged(MirrorTable)
507   Если (Handles->CurveMetaDataChangedHandle.IsValid())
509     Если (UAnimCurveMetaData* AnimCurveMetaData = BoundSkeleton->GetAssetUserData<UAnimCurveMetaData>())
511       Вызывает AnimCurveMetaData->UnregisterOnCurveMetaDataChanged(Handles->CurveMetaDataChangedHandle)
516 Вызывает ActiveSkeletonCallbacks.Remove(MirrorTable)
```

<a id="sym-1061187"></a>

## FMirrorDataTableEditorModule::OnAssetOpenedInEditor

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 519 · function

```
void FMirrorDataTableEditorModule::OnAssetOpenedInEditor(UObject * Asset,IAssetEditorInstance * EditorInstance)
```

AST · строки 519–537

```
521 Объявляет — UMirrorDataTable* MirrorTable = Cast<UMirrorDataTable>(Asset);
522 Если (!MirrorTable)
524   Завершает вызов без значения
527 Вызывает BindSkeletonCallbacks(MirrorTable)
529 Если (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
531   Если (AnimationSettings->bValidateMirrorDataTableOnOpen)
534     Вызывает ValidateMirrorDataTable(MirrorTable, false)
```

<a id="sym-1061188"></a>

## FMirrorDataTableEditorModule::OnPropertyChanged

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 539 · function

```
void FMirrorDataTableEditorModule::OnPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 539–560

```
541 Объявляет — UMirrorDataTable* MirrorTable = Cast<UMirrorDataTable>(Object);
542 Если (!MirrorTable)
544   Завершает вызов без значения
547 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
550 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMirrorDataTable, Skeleton))
552   Вызывает BindSkeletonCallbacks(MirrorTable)
555 Иначе
555   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMirrorDataTable, BoneScope) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMirrorDataTable, BoneScopeNameList))
558     Вызывает MirrorTable->InvalidateCachedSkeletonData()
```

<a id="sym-1061189"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ReimportFromSkeleton

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 562 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ReimportFromSkeleton(const FToolMenuContext & Context,const UMirrorDataTable::FFindReplaceOptions & Options)
```

AST · строки 562–572

```
564 Если (UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context))
566   Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_ReimportFromSkeleton", "Re-import missing data from the associated Skeleton."));
568   Вызывает MirrorTable->UpdateFromFindReplaceExpressions(Options)
570   Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061190"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_Validate

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 574 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_Validate(const FToolMenuContext & Context)
```

AST · строки 574–580

```
576 Если (UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context))
578   Вызывает ValidateMirrorDataTable(MirrorTable, true)
```

<a id="sym-1061191"></a>

## FMirrorDataTableEditorModule::ValidateMirrorDataTable

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 582 · function

```
void FMirrorDataTableEditorModule::ValidateMirrorDataTable(UMirrorDataTable * MirrorTable,bool bNotifyOnCleanPass)
```

AST · строки 582–631

```
584 Объявляет — const FMirrorDataTableValidator::FResult Result = FMirrorDataTableValidator::Validate(*MirrorTable);
586 Объявляет — uint32 NumErrors = 0;
587 Объявляет — uint32 NumWarnings = 0;
589 Перебор — for (const FMirrorDataTableValidator::FIssue& Issue : Result.Issues)
591   Объявляет — const TCHAR* LogFormatString = !Issue.RowName.IsNone() ? TEXT("MirrorDataTable '{0}': Row '{1}': {2}") : TEXT("MirrorDataTable '{0}': {2}");
592   Объявляет — const FString FormattedString = FString::Format(LogFormatString, { MirrorTable->GetName(), Issue.RowName.ToString(), Issue.Message.ToString() });
594   Выбор ветви — switch (Issue.Severity)
596     Ветка FMirrorDataTableValidator::FIssue::ESeverity::Info
597       Вызывает UE_LOGF(LogAnimation, Log, "%ls", *FormattedString)
598       Выходит из ближайшего цикла или switch — break;
599     Ветка FMirrorDataTableValidator::FIssue::ESeverity::Warning
600       Вызывает UE_LOGF(LogAnimation, Warning, "%ls", *FormattedString)
601       Операция — ++NumWarnings
602       Выходит из ближайшего цикла или switch — break;
603     Ветка FMirrorDataTableValidator::FIssue::ESeverity::Error
604       Вызывает UE_LOGF(LogAnimation, Error, "%ls", *FormattedString)
605       Операция — ++NumErrors
606       Выходит из ближайшего цикла или switch — break;
610 Объявляет — const bool bHasIssues = NumErrors > 0 || NumWarnings > 0;
611 Если (!bHasIssues && !bNotifyOnCleanPass)
613   Завершает вызов без значения
616 Объявляет — const FText CleanPassedSummary = LOCTEXT("PassedSummary_Validate", "Validation passed.");
617 Объявляет — const FText PassWithWarningsSummary = FText::Format(LOCTEXT("PassedWithWarningsSummary_Validate", "Validation passed with {0} warnings. See log for details."), NumWarnings);
618 Объявляет — const FText FinalPassedSummary = NumWarnings == 0 ? CleanPassedSummary : PassWithWarningsSummary;
619 Объявляет — const FText FailedSummary = FText::Format(LOCTEXT("FailedSummary_Validate", "Validation failed. Found {0} errors and {1} warnings. See log for details."), NumErrors, NumWarnings);
620 Объявляет — const FText Summary = NumErrors <= 0 ? FinalPassedSummary : FailedSummary;
622 Объявляет — FNotificationInfo Info = FNotificationInfo(Summary);
623 Записывает в Info.bFireAndForget значение true
624 Записывает в Info.ExpireDuration значение 4.0f
625 Записывает в Info.bUseSuccessFailIcons значение true
627 Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info))
629   Вызывает Notification->SetCompletionState(NumErrors > 0 ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success)
```

<a id="sym-1061192"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 633 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair(const FToolMenuContext & Context)
```

AST · строки 633–644

```
635 Если (UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context))
637   Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_AutoPairMirrorEntries", "Automatically find mirror pairs for all entries in table."));
639   Объявляет — UMirrorDataTable::FFindReplaceOptions Options { UMirrorDataTable::FFindReplaceOptions::EFlags::UpdateExistingRows, true};
640   Вызывает MirrorTable->UpdateFromFindReplaceExpressions(Options)
642   Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061193"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 646 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet(const FToolMenuContext & Context)
```

AST · строки 646–664

```
648 Если (UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context))
650   Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_ClearSheet", "Clear all rows from the mirror data table."));
652   Вызывает MirrorTable->Modify()
655   Вызывает MirrorTable->EmptyTable()
656   Вызывает MirrorTable->InvalidateCachedSkeletonData()
657   Вызывает MirrorTable->OnDataTableChanged().Broadcast()
660   Вызывает FDataTableEditorUtils::BroadcastPostChange(MirrorTable, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
662   Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061194"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 666 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled(const FToolMenuContext & Context)
```

AST · строки 666–691

```
668 Объявляет — UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context);
669 Объявляет — const UDataTableRowMenuContext* RowCtx = Context.FindContext<UDataTableRowMenuContext>();
670 Если (!MirrorTable || !RowCtx || !RowCtx->RowDataPtr)
672   Завершает вызов без значения
675 Объявляет — FMirrorTableRow* Row = MirrorTable->FindRow<FMirrorTableRow>(RowCtx->RowDataPtr->RowId, TEXT(""));
676 Если (!Row)
678   Завершает вызов без значения
681 Объявляет — FScopedTransaction Transaction(Row->bEnabled ? LOCTEXT("UndoAction_DisableRow", "Disable Row") : LOCTEXT("UndoAction_EnableRow", "Enable Row"));
682 Вызывает MirrorTable->Modify()
685 Записывает в Row->bEnabled значение !Row->bEnabled
686 Вызывает MirrorTable->OnDataTableChanged().Broadcast()
689 Вызывает FDataTableEditorUtils::BroadcastPostChange(MirrorTable, FDataTableEditorUtils::EDataTableChangeInfo::RowData)
690 Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061195"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 693 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair(const FToolMenuContext & Context)
```

AST · строки 693–718

```
695 Объявляет — UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context);
696 Объявляет — const UDataTableRowMenuContext* RowCtx = Context.FindContext<UDataTableRowMenuContext>();
697 Если (!MirrorTable || !RowCtx || !RowCtx->RowDataPtr)
699   Завершает вызов без значения
702 Объявляет — FMirrorTableRow* Row = MirrorTable->FindRow<FMirrorTableRow>(RowCtx->RowDataPtr->RowId, TEXT(""));
703 Если (!Row)
705   Завершает вызов без значения
708 Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_SwapPair", "Swap Mirror Pair"));
709 Вызывает MirrorTable->Modify()
712 Вызывает Swap(Row->Name, Row->MirroredName)
713 Вызывает MirrorTable->OnDataTableChanged().Broadcast()
716 Вызывает FDataTableEditorUtils::BroadcastPostChange(MirrorTable, FDataTableEditorUtils::EDataTableChangeInfo::RowData)
717 Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061196"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 720 · function

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow(const FToolMenuContext & Context)
```

AST · строки 720–751

```
722 Объявляет — UMirrorDataTable* MirrorTable = GetMirrorDataTableFromContext(Context);
723 Объявляет — const UDataTableRowMenuContext* RowCtx = Context.FindContext<UDataTableRowMenuContext>();
724 Если (!MirrorTable || !RowCtx || !RowCtx->RowDataPtr)
726   Завершает вызов без значения
729 Объявляет — FMirrorTableRow* Row = MirrorTable->FindRow<FMirrorTableRow>(RowCtx->RowDataPtr->RowId, TEXT(""));
730 Если (!Row)
732   Завершает вызов без значения
736 Объявляет — const FName MirroredName = MirrorTable->FindReplace(Row->Name);
737 Если (MirroredName.IsNone())
739   Завершает вызов без значения
742 Объявляет — FScopedTransaction Transaction(LOCTEXT("UndoAction_AutoPairRow", "Auto Pair Row"));
743 Вызывает MirrorTable->Modify()
745 Записывает в Row->MirroredName значение MirroredName
746 Вызывает MirrorTable->OnDataTableChanged().Broadcast()
749 Вызывает FDataTableEditorUtils::BroadcastPostChange(MirrorTable, FDataTableEditorUtils::EDataTableChangeInfo::RowData)
750 Вызывает MirrorTable->MarkPackageDirty()
```

<a id="sym-1061197"></a>

## FMirrorDataTableEditorModule::GetStatusIcon

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableEditorModule.cpp, строка 753 · function

```
FSlateIcon FMirrorDataTableEditorModule::GetStatusIcon(UMirrorDataTable * InMirrorDataTable)
```

AST · строки 753–780

```
755 Объявляет — static const FName ReimportStatusBackground("Persona.AssetClass.Skeleton");
756 Объявляет — static const FName ReimportStatusUnknown("Blueprint.CompileStatus.Overlay.Unknown");
757 Объявляет — static const FName ReimportStatusError("Blueprint.CompileStatus.Overlay.Error");
758 Объявляет — static const FName ReimportStatusGood("Blueprint.CompileStatus.Overlay.Good");
759 Объявляет — static const FName ReimportStatusWarning("Blueprint.CompileStatus.Overlay.Warning");
761 Если (InMirrorDataTable)
763   Если (!InMirrorDataTable->Skeleton)
765     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ReimportStatusBackground, NAME_None, ReimportStatusError)
768   Выбор ветви — switch (InMirrorDataTable->GetSkeletonSyncStatus())
770     Ветка UMirrorDataTable::ESyncStatus::UpToDate
771       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ReimportStatusBackground, NAME_None, ReimportStatusGood)
772     Ветка UMirrorDataTable::ESyncStatus::Stale
773       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ReimportStatusBackground, NAME_None, ReimportStatusWarning)
774     Ветка default
775       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ReimportStatusBackground, NAME_None, ReimportStatusUnknown)
779 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ReimportStatusBackground, NAME_None, ReimportStatusUnknown)
```

<a id="sym-1061198"></a>

## FMirrorDataTableValidator::Validate

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 21 · function

```
FMirrorDataTableValidator::FResult FMirrorDataTableValidator::Validate(const UMirrorDataTable & MirrorDataTable)
```

AST · строки 21–47

```
23 Объявляет — FResult OutResult;
26 Объявляет — constexpr int32 NumProgressSteps = 3;
27 Объявляет — FScopedSlowTask Progress(NumProgressSteps, LOCTEXT("ValidatorProgress", "Validating Mirror Data Table..."));
30 Объявляет — constexpr bool bShowCancelButton = true;
31 Вызывает Progress.MakeDialog(bShowCancelButton)
34 Если (MirrorDataTable.BoneScope == EMirrorTableBoneRefreshScope::ExplicitBoneList && MirrorDataTable.BoneScopeNameList.Num() == 0)
36   Вызывает OutResult.AddIssue( FIssue::ESeverity::Warning, LOCTEXT("EmptyBoneScopeList", "Bone scope is set to 'Explicit Bone List' but no bones are selected. The full skeleton will be used as a fallback when refreshing.") )
42 Вызывает ValidateSkeletonBackedEntries(MirrorDataTable, OutResult, Progress)
43 Вызывает ValidateDuplicateMappings(MirrorDataTable, OutResult, Progress)
44 Вызывает ValidateReverseMappings(MirrorDataTable, OutResult, Progress)
46 Возвращает OutResult
```

<a id="sym-1061199"></a>

## FMirrorDataTableValidator::ValidateSkeletonBackedEntries

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 49 · function

```
void FMirrorDataTableValidator::ValidateSkeletonBackedEntries(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

AST · строки 49–214

```
51 Вызывает InOutProgress.EnterProgressFrame(1.0f, LOCTEXT("ValidateSkeletonEntries", "Checking for missing or stale skeleton entries..."))
53 Если (!MirrorDataTable.Skeleton)
55   Вызывает OutResult.AddIssue( FIssue::ESeverity::Error, LOCTEXT("MissingSkeleton", "Mirror Data Table has no associated skeleton.") )
59   Завершает вызов без значения
62 Объявляет — TSet<FName> SourceEntriesPerCategory[NumSkeletonBackedRowTypes];
63 Объявляет — TSet<FName> DisabledEntriesPerCategory[NumSkeletonBackedRowTypes];
65 Объявляет — TArray<FName> SkeletonCurveNames;
66 Вызывает MirrorDataTable.Skeleton->GetCurveMetaDataNames(SkeletonCurveNames)
68 Объявляет — auto DoesSkeletonEntryExist = [&SkeletonCurveNames](const UMirrorDataTable& MirrorDataTable, EMirrorRowType::Type RowType, FName EntryName) -> bool { if (EntryName.IsNone() || !MirrorDataTable.Skeleton) { return false; } switch (RowType) { case EMirrorRowType::Bone: return MirrorDataTable.Skeleton->GetReferenceSkeleton().FindBoneIndex(EntryName) != INDEX_NONE; case EMirrorRowType::AnimationNotify: return MirrorDataTable.Skeleton->AnimationNotifies.Contains(EntryName); case EMirrorRowType::Curve: return SkeletonCurveNames.Contains(EntryName); case EMirrorRowType::SyncMarker: return MirrorDataTable.Skeleton->GetExistingMarkerNames().Contains(EntryName); case EMirrorRowType::Custom: default: return false; } };
95 Вызывает MirrorDataTable.ForeachRow<FMirrorTableRow>(TEXT("ValidateSkeletonEntries"), [&DoesSkeletonEntryExist, &MirrorDataTable, &OutResult, &SourceEntriesPerCategory, &DisabledEntriesPerCategory](const FName & RowName, const FMirrorTableRow& Row) { // Custom row entry does not rely on skeleton. Skip validation. if (Row.MirrorEntryType == EMirrorRowType::Custom) { return; } // Determine severity. FIssue::ESeverity IssueSeverity = Row.bEnabled ? FIssue::ESeverity::Error : FIssue::ESeverity::Warning; FText DisabledSuffix; // Don't fail validation when disabled.
		if (!Row.bEnabled)
		{
			DisabledSuffix = LOCTEXT("DisabledEntry", " This entry is disabled.");
			
			DisabledEntriesPerCategory[Row.MirrorEntryType].Add(Row.Name);
		}
			
		// Check for entry being invalid.
		if (Row.Name.IsNone())
		{
			OutResult.AddIssue(
				FIssue::ESeverity::Error,
				LOCTEXT("InvalidSourceEntry", "Entry not specified."),
				RowName
			);
		}
			
		// Always track the source entry so the second pass doesn't falsely report it as missing. SourceEntriesPerCategory[Row.MirrorEntryType].Add(Row.Name); // Check for mirror entry being invalid. if (Row.MirroredName.IsNone()) { OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("InvalidMirroredEntry", "Mirrored entry not specified.{0}"), DisabledSuffix), RowName ); } // Stale entries (missing in skeleton, found in table) // Check for row entry name being stale if (!Row.Name.IsNone() && !DoesSkeletonEntryExist(MirrorDataTable, Row.MirrorEntryType, Row.Name)) { OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingSourceEntry", "{1} '{0}' no longer exists in skeleton data.{2}"), FText::FromName(Row.Name), RowTypeLabels[Row.MirrorEntryType], DisabledSuffix), RowName ); } // Check for row mirror pair name being stale if (!Row.MirroredName.IsNone() && !DoesSkeletonEntryExist(MirrorDataTable, Row.MirrorEntryType, Row.MirroredName)) { OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingMirroredEntry", "Mirrored {1} '{0}' no longer exists in skeleton data.{2}"), FText::FromName(Row.MirroredName), RowTypeLabels[Row.MirrorEntryType], DisabledSuffix), RowName ); } })
163 Объявляет — auto ProcessEntry = [&DisabledEntriesPerCategory, &OutResult, &SourceEntriesPerCategory](EMirrorRowType::Type RowType, FName EntryName) { if (!SourceEntriesPerCategory[RowType].Contains(EntryName)) { const bool bIsEnabled = !DisabledEntriesPerCategory[RowType].Contains(EntryName); FIssue::ESeverity IssueSeverity = bIsEnabled ? FIssue::ESeverity::Error : FIssue::ESeverity::Warning; FText DisabledSuffix = !bIsEnabled ? LOCTEXT("DisabledEntry", " This entry is disabled.") : FText::GetEmpty(); OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingEntry", "{0} '{1}' is missing from the table.{2}"), RowTypeLabels[RowType], FText::FromName(EntryName), DisabledSuffix) ); } };
179 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = MirrorDataTable.Skeleton->GetReferenceSkeleton();
180 Если (MirrorDataTable.BoneScope == EMirrorTableBoneRefreshScope::ExplicitBoneList && MirrorDataTable.BoneScopeNameList.Num() > 0)
182   Перебор — for (const FName& Name : MirrorDataTable.BoneScopeNameList)
184     Если (ReferenceSkeleton.FindBoneIndex(Name) != INDEX_NONE)
186       Вызывает ProcessEntry(EMirrorRowType::Bone, Name)
190 Иначе
192   Цикл — for (int32 BoneIndex = 0; BoneIndex < ReferenceSkeleton.GetNum(); ++BoneIndex)
194     Объявляет — const FName Name = ReferenceSkeleton.GetBoneName(BoneIndex);
195     Вызывает ProcessEntry(EMirrorRowType::Bone, Name)
199 Перебор — for (const FName& Name : MirrorDataTable.Skeleton->AnimationNotifies)
201   Вызывает ProcessEntry(EMirrorRowType::AnimationNotify, Name)
204 Перебор — for (const FName& Name : MirrorDataTable.Skeleton->GetExistingMarkerNames())
206   Вызывает ProcessEntry(EMirrorRowType::SyncMarker, Name)
209 Перебор — for (const FName& Name : SkeletonCurveNames)
211   Вызывает ProcessEntry(EMirrorRowType::Curve, Name)
```

<a id="sym-1061200"></a>

## FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0102

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 69 · function

```
bool FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0102(const UMirrorDataTable& MirrorDataTable, EMirrorRowType::Type RowType, FName EntryName)
```

Лямбда AST · строки 69–93

```
68 Захват лямбды — [&SkeletonCurveNames]
70 Если (EntryName.IsNone() || !MirrorDataTable.Skeleton)
72   Возвращает false
75 Выбор ветви — switch (RowType)
77   Ветка EMirrorRowType::Bone
78     Возвращает MirrorDataTable.Skeleton->GetReferenceSkeleton().FindBoneIndex(EntryName) != INDEX_NONE
80   Ветка EMirrorRowType::AnimationNotify
81     Возвращает MirrorDataTable.Skeleton->AnimationNotifies.Contains(EntryName)
83   Ветка EMirrorRowType::Curve
84     Возвращает SkeletonCurveNames.Contains(EntryName)
86   Ветка EMirrorRowType::SyncMarker
87     Возвращает MirrorDataTable.Skeleton->GetExistingMarkerNames().Contains(EntryName)
89   Ветка EMirrorRowType::Custom
90   Ветка default
91     Возвращает false
```

<a id="sym-1061201"></a>

## FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0202

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 96 · function

```
FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0202(const FName & RowName, const FMirrorTableRow& Row)
```

Лямбда AST · строки 96–159

```
95 Захват лямбды — [&DoesSkeletonEntryExist, &MirrorDataTable, &OutResult, &SourceEntriesPerCategory, &DisabledEntriesPerCategory]
98 Если (Row.MirrorEntryType == EMirrorRowType::Custom)
100   Завершает вызов без значения
104 Объявляет — FIssue::ESeverity IssueSeverity = Row.bEnabled ? FIssue::ESeverity::Error : FIssue::ESeverity::Warning;
105 Объявляет — FText DisabledSuffix;
108 Если (!Row.bEnabled)
110   Записывает в DisabledSuffix значение LOCTEXT("DisabledEntry", " This entry is disabled.")
112   Вызывает DisabledEntriesPerCategory[Row.MirrorEntryType].Add(Row.Name)
116 Если (Row.Name.IsNone())
118   Вызывает OutResult.AddIssue( FIssue::ESeverity::Error, LOCTEXT("InvalidSourceEntry", "Entry not specified."), RowName )
126 Вызывает SourceEntriesPerCategory[Row.MirrorEntryType].Add(Row.Name)
129 Если (Row.MirroredName.IsNone())
131   Вызывает OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("InvalidMirroredEntry", "Mirrored entry not specified.{0}"), DisabledSuffix), RowName )
141 Если (!Row.Name.IsNone() && !DoesSkeletonEntryExist(MirrorDataTable, Row.MirrorEntryType, Row.Name))
143   Вызывает OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingSourceEntry", "{1} '{0}' no longer exists in skeleton data.{2}"), FText::FromName(Row.Name), RowTypeLabels[Row.MirrorEntryType], DisabledSuffix), RowName )
151 Если (!Row.MirroredName.IsNone() && !DoesSkeletonEntryExist(MirrorDataTable, Row.MirrorEntryType, Row.MirroredName))
153   Вызывает OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingMirroredEntry", "Mirrored {1} '{0}' no longer exists in skeleton data.{2}"), FText::FromName(Row.MirroredName), RowTypeLabels[Row.MirrorEntryType], DisabledSuffix), RowName )
```

<a id="sym-1061202"></a>

## FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0302

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 164 · function

```
FMirrorDataTableValidator::ValidateSkeletonBackedEntries::__anon7c5926cc0302(EMirrorRowType::Type RowType, FName EntryName)
```

Лямбда AST · строки 164–177

```
163 Захват лямбды — [&DisabledEntriesPerCategory, &OutResult, &SourceEntriesPerCategory]
165 Если (!SourceEntriesPerCategory[RowType].Contains(EntryName))
167   Объявляет — const bool bIsEnabled = !DisabledEntriesPerCategory[RowType].Contains(EntryName);
168   Объявляет — FIssue::ESeverity IssueSeverity = bIsEnabled ? FIssue::ESeverity::Error : FIssue::ESeverity::Warning;
169   Объявляет — FText DisabledSuffix = !bIsEnabled ? LOCTEXT("DisabledEntry", " This entry is disabled.") : FText::GetEmpty();
172   Вызывает OutResult.AddIssue( IssueSeverity, FText::Format(LOCTEXT("MissingEntry", "{0} '{1}' is missing from the table.{2}"), RowTypeLabels[RowType], FText::FromName(EntryName), DisabledSuffix) )
```

<a id="sym-1061203"></a>

## FMirrorDataTableValidator::ValidateDuplicateMappings

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 216 · function

```
void FMirrorDataTableValidator::ValidateDuplicateMappings(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

AST · строки 216–252

```
218 Вызывает InOutProgress.EnterProgressFrame(1.0f, LOCTEXT("ValidateDuplicateMappings", "Checking for duplicate entries..."))
220 Объявляет — TMap<FName, TArray<FName>> CategoryMappings[NumRowTypes];
222 Вызывает MirrorDataTable.ForeachRow<FMirrorTableRow>(TEXT("ValidateDuplicateMappings"), [&MirrorDataTable, &OutResult, &CategoryMappings](const FName & RowName, const FMirrorTableRow& Row) { TArray<FName>& RowNames = CategoryMappings[Row.MirrorEntryType].FindOrAdd(Row.Name); RowNames.Add(RowName); })
229 Цикл — for (int CategoryIndex = 0; CategoryIndex < NumRowTypes; CategoryIndex++)
232   Перебор — for (const TTuple<FName, TArray<FName>>& EntryDuplicates : CategoryMappings[CategoryIndex])
234     Объявляет — const TArray<FName> & RowNames = EntryDuplicates.Value;
235     Если (RowNames.Num() <= 1)
237       Переходит к следующей итерации — continue;
241     Объявляет — const FName EntryName = EntryDuplicates.Key;
242     Перебор — for (const FName& RowName : RowNames)
244       Вызывает OutResult.AddIssue( FIssue::ESeverity::Error, FText::Format(LOCTEXT("DuplicateMappings", "Found duplicate mappings for entry '{0}'."), FText::FromName(EntryName)), RowName )
```

<a id="sym-1061204"></a>

## FMirrorDataTableValidator::ValidateDuplicateMappings::__anon7c5926cc0402

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 223 · function

```
FMirrorDataTableValidator::ValidateDuplicateMappings::__anon7c5926cc0402(const FName & RowName, const FMirrorTableRow& Row)
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [&MirrorDataTable, &OutResult, &CategoryMappings]
224 Объявляет — TArray<FName>& RowNames = CategoryMappings[Row.MirrorEntryType].FindOrAdd(Row.Name);
225 Вызывает RowNames.Add(RowName)
```

<a id="sym-1061205"></a>

## FMirrorDataTableValidator::ValidateReverseMappings

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 254 · function

```
void FMirrorDataTableValidator::ValidateReverseMappings(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

AST · строки 254–348

```
256 Вызывает InOutProgress.EnterProgressFrame(1.0f, LOCTEXT("ValidateReverseMappings", "Checking that mirroring is invertible..."))
258 Объявляет — TMap<FName, FName> EntryNameToRowName[NumRowTypes];
260 Вызывает MirrorDataTable.ForeachRow<FMirrorTableRow>(TEXT("ValidateReverseMappings"), [&MirrorDataTable, &OutResult, &EntryNameToRowName](const FName & RowName, const FMirrorTableRow& Row) { EntryNameToRowName[Row.MirrorEntryType].FindOrAdd(Row.Name) = RowName; })
265 Объявляет — const bool bUsingExplicitBoneList = MirrorDataTable.BoneScope == EMirrorTableBoneRefreshScope::ExplicitBoneList && MirrorDataTable.BoneScopeNameList.Num() > 0;
267 Вызывает MirrorDataTable.ForeachRow<FMirrorTableRow>(TEXT("ValidateReverseMappings"), [&MirrorDataTable, &OutResult, &EntryNameToRowName, bUsingExplicitBoneList](const FName & RowName, const FMirrorTableRow& Row) { FName MirroredRowName = EntryNameToRowName[Row.MirrorEntryType].FindRef(Row.MirroredName); const FMirrorTableRow* MirroredRow = MirrorDataTable.FindRow<FMirrorTableRow>(MirroredRowName, TEXT("ValidateReverseMappings"), false); FIssue::ESeverity IssueSeverity = !Row.bEnabled ? FIssue::ESeverity::Warning : FIssue::ESeverity::Error; FText DisabledSuffix = !Row.bEnabled ? LOCTEXT("DisabledEntry", " This entry is disabled.") : FText::GetEmpty(); // When using an explicit bone list, skip reverse mapping validation for bone rows where either side is out of scope. // Bones that mirror to nothing still fall through to the regular checks below. if (bUsingExplicitBoneList && Row.MirrorEntryType == EMirrorRowType::Bone && !Row.MirroredName.IsNone()) { const bool bSourceInScope = MirrorDataTable.BoneScopeNameList.Contains(Row.Name); const bool bMirrorInScope = MirrorDataTable.BoneScopeNameList.Contains(Row.MirroredName); if (!bSourceInScope || !bMirrorInScope) { if (bSourceInScope && !bMirrorInScope) { OutResult.AddIssue( FIssue::ESeverity::Info, FText::Format( LOCTEXT("MirrorTargetOutOfScope", "Bone '{0}' is in the bone scope list but its mirror target '{1}' is not. The reverse entry may not be updated on the next refresh.{2}"), FText::FromName(Row.Name), FText::FromName(Row.MirroredName), DisabledSuffix ), RowName ); } return; } } if (!MirroredRow && !Row.MirroredName.IsNone()) { OutResult.AddIssue( IssueSeverity, FText::Format( LOCTEXT("MissingInvertibleMapping", "{0} '{1}' mirrors to '{2}', but '{2}' does not have a matching reverse entry.{3}"), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), DisabledSuffix ), RowName ); } if (MirroredRow) { if (MirroredRow->MirroredName != Row.Name) { OutResult.AddIssue( IssueSeverity, FText::Format( LOCTEXT("NonInvertibleMapping", "{0} '{1}' mirrors to '{2}', but '{2}' mirrors to '{3}' instead."), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), FText::FromName(MirroredRow->MirroredName) ), RowName ); } else if (Row.bEnabled && !MirroredRow->bEnabled) { OutResult.AddIssue( FIssue::ESeverity::Error, FText::Format( LOCTEXT("DisabledReverseMapping", "{0} '{1}' mirrors to '{2}', but the matching reverse entry '{3}' is disabled."), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), FText::FromName(MirroredRowName) ), RowName ); } } })
```

<a id="sym-1061206"></a>

## FMirrorDataTableValidator::ValidateReverseMappings::__anon7c5926cc0502

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 261 · function

```
FMirrorDataTableValidator::ValidateReverseMappings::__anon7c5926cc0502(const FName & RowName, const FMirrorTableRow& Row)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&MirrorDataTable, &OutResult, &EntryNameToRowName]
262 Записывает в EntryNameToRowName[Row.MirrorEntryType].FindOrAdd(Row.Name) значение RowName
```

<a id="sym-1061207"></a>

## FMirrorDataTableValidator::ValidateReverseMappings::__anon7c5926cc0602

Source/Editor/MirrorDataTableEditor/Private/MirrorDataTableValidator.cpp, строка 268 · function

```
FMirrorDataTableValidator::ValidateReverseMappings::__anon7c5926cc0602(const FName & RowName, const FMirrorTableRow& Row)
```

Лямбда AST · строки 268–347

```
267 Захват лямбды — [&MirrorDataTable, &OutResult, &EntryNameToRowName, bUsingExplicitBoneList]
269 Объявляет — FName MirroredRowName = EntryNameToRowName[Row.MirrorEntryType].FindRef(Row.MirroredName);
270 Объявляет — const FMirrorTableRow* MirroredRow = MirrorDataTable.FindRow<FMirrorTableRow>(MirroredRowName, TEXT("ValidateReverseMappings"), false);
272 Объявляет — FIssue::ESeverity IssueSeverity = !Row.bEnabled ? FIssue::ESeverity::Warning : FIssue::ESeverity::Error;
273 Объявляет — FText DisabledSuffix = !Row.bEnabled ? LOCTEXT("DisabledEntry", " This entry is disabled.") : FText::GetEmpty();
277 Если (bUsingExplicitBoneList && Row.MirrorEntryType == EMirrorRowType::Bone && !Row.MirroredName.IsNone())
279   Объявляет — const bool bSourceInScope = MirrorDataTable.BoneScopeNameList.Contains(Row.Name);
280   Объявляет — const bool bMirrorInScope = MirrorDataTable.BoneScopeNameList.Contains(Row.MirroredName);
282   Если (!bSourceInScope || !bMirrorInScope)
284     Если (bSourceInScope && !bMirrorInScope)
286       Вызывает OutResult.AddIssue( FIssue::ESeverity::Info, FText::Format( LOCTEXT("MirrorTargetOutOfScope", "Bone '{0}' is in the bone scope list but its mirror target '{1}' is not. The reverse entry may not be updated on the next refresh.{2}"), FText::FromName(Row.Name), FText::FromName(Row.MirroredName), DisabledSuffix ), RowName )
297     Завершает вызов без значения
301 Если (!MirroredRow && !Row.MirroredName.IsNone())
303   Вызывает OutResult.AddIssue( IssueSeverity, FText::Format( LOCTEXT("MissingInvertibleMapping", "{0} '{1}' mirrors to '{2}', but '{2}' does not have a matching reverse entry.{3}"), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), DisabledSuffix ), RowName )
316 Если (MirroredRow)
318   Если (MirroredRow->MirroredName != Row.Name)
320     Вызывает OutResult.AddIssue( IssueSeverity, FText::Format( LOCTEXT("NonInvertibleMapping", "{0} '{1}' mirrors to '{2}', but '{2}' mirrors to '{3}' instead."), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), FText::FromName(MirroredRow->MirroredName) ), RowName )
332   Иначе
332     Если (Row.bEnabled && !MirroredRow->bEnabled)
334       Вызывает OutResult.AddIssue( FIssue::ESeverity::Error, FText::Format( LOCTEXT("DisabledReverseMapping", "{0} '{1}' mirrors to '{2}', but the matching reverse entry '{3}' is disabled."), RowTypeLabels[Row.MirrorEntryType], FText::FromName(Row.Name), FText::FromName(Row.MirroredName), FText::FromName(MirroredRowName) ), RowName )
```

<a id="sym-1061208"></a>

## FMirrorDataTableEditorModule::StartupModule

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 21 · prototype

```
void FMirrorDataTableEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061165)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-1061209"></a>

## FMirrorDataTableEditorModule::ShutdownModule

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 22 · prototype

```
void FMirrorDataTableEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061167)

<a id="sym-1061210"></a>

## FMirrorDataTableEditorModule::RegisterMenus

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 26 · prototype

```
void FMirrorDataTableEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061168)

Комментарий исходника

```
Register tool menus specific when editing a mirror data tables
```

<a id="sym-1061211"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ReimportFromSkeleton

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 29 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ReimportFromSkeleton(const FToolMenuContext & Context,const UMirrorDataTable::FFindReplaceOptions & Options)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061189)

Комментарий исходника

```
Reimports and syncs the active mirror data table from its skeleton.
```

<a id="sym-1061212"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_Validate

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 32 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_Validate(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061190)

Комментарий исходника

```
Validates the active mirror data table.
```

<a id="sym-1061213"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 35 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPair(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061192)

Комментарий исходника

```
Auto-generates mirror pairs for the active mirror data table.
```

<a id="sym-1061214"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 38 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ClearSheet(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061193)

Комментарий исходника

```
Clears all rows from the active mirror data table.
```

<a id="sym-1061215"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 41 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_ToggleRowEnabled(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061194)

Комментарий исходника

```
Toggles the enabled state of the selected row in the active mirror data table.
```

<a id="sym-1061216"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 44 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_SwapPair(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061195)

Комментарий исходника

```
Swaps the Name and MirroredName of the selected row.
```

<a id="sym-1061217"></a>

## FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 47 · prototype

```
void FMirrorDataTableEditorModule::ExecuteMenuAction_AutoPairRow(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061196)

Комментарий исходника

```
Applies find/replace expressions to the selected row to derive its mirrored name.
```

<a id="sym-1061218"></a>

## FMirrorDataTableEditorModule::GetStatusIcon

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 50 · prototype

```
FSlateIcon FMirrorDataTableEditorModule::GetStatusIcon(UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061197)

Комментарий исходника

```
Returns the status icon for the given mirror data table.
```

<a id="sym-1061219"></a>

## FMirrorDataTableEditorModule::ValidateMirrorDataTable

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 55 · prototype

```
void FMirrorDataTableEditorModule::ValidateMirrorDataTable(UMirrorDataTable * MirrorTable,bool bNotifyOnCleanPass)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061191)

Комментарий исходника

```
Validates the given mirror data table and logs all issues. Skips showing notification on validation passed if requested.
```

<a id="sym-1061220"></a>

## FMirrorDataTableEditorModule::BindSkeletonCallbacks

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 71 · prototype

```
void FMirrorDataTableEditorModule::BindSkeletonCallbacks(UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061182)

Комментарий исходника

```
Binds skeleton change callbacks for the given MirrorTable. Unbinds any existing callbacks first if the MirrorTable was previously bound.
```

<a id="sym-1061221"></a>

## FMirrorDataTableEditorModule::UnbindSkeletonCallbacks

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 74 · prototype

```
void FMirrorDataTableEditorModule::UnbindSkeletonCallbacks(UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061186)

Комментарий исходника

```
Unbinds all skeleton change callbacks for the given MirrorTable and removes its entry from ActiveSkeletonCallbacks.
```

<a id="sym-1061222"></a>

## FMirrorDataTableEditorModule::OnAssetOpenedInEditor

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 77 · prototype

```
void FMirrorDataTableEditorModule::OnAssetOpenedInEditor(UObject * Asset,IAssetEditorInstance * EditorInstance)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061187)

Комментарий исходника

```
Called when any asset is opened in the editor. Binds skeleton callbacks if the asset is a mirror data table.
```

<a id="sym-1061223"></a>

## FMirrorDataTableEditorModule::OnPropertyChanged

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableEditorModule.h, строка 80 · prototype

```
void FMirrorDataTableEditorModule::OnPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061188)

Комментарий исходника

```
Called when a property changes on any UObject. Rebinds skeleton callbacks when the Skeleton property changes on a mirror data table.
```

<a id="sym-1061224"></a>

## FMirrorDataTableValidator::FResult::HasErrors

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 41 · function

```
bool FMirrorDataTableValidator::FResult::HasErrors() const
```

AST · строки 41–52

```
43 Перебор — for (const FIssue& Issue : Issues)
45   Если (Issue.Severity == FIssue::ESeverity::Error)
47     Возвращает true
51 Возвращает false
```

<a id="sym-1061225"></a>

## FMirrorDataTableValidator::FResult::HasWarnings

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 55 · function

```
bool FMirrorDataTableValidator::FResult::HasWarnings() const
```

AST · строки 55–66

```
57 Перебор — for (const FIssue& Issue : Issues)
59   Если (Issue.Severity == FIssue::ESeverity::Warning)
61     Возвращает true
65 Возвращает false
```

<a id="sym-1061226"></a>

## FMirrorDataTableValidator::FResult::AddIssue

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 69 · function

```
void FMirrorDataTableValidator::FResult::AddIssue(FIssue::ESeverity Severity,const FText & Message,FName RowName=NAME_None)
```

AST · строки 69–75

```
71 Объявляет — FIssue& Issue = Issues.AddDefaulted_GetRef();
72 Записывает в Issue.Severity значение Severity
73 Записывает в Issue.Message значение Message
74 Записывает в Issue.RowName значение RowName
```

<a id="sym-1061227"></a>

## FMirrorDataTableValidator::Validate

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 79 · prototype

```
FResult FMirrorDataTableValidator::Validate(const UMirrorDataTable & MirrorDataTable)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061198)

Комментарий исходника

```
Looks for any issues with the provided data table and record them.
```

<a id="sym-1061228"></a>

## FMirrorDataTableValidator::ValidateSkeletonBackedEntries

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 84 · prototype

```
void FMirrorDataTableValidator::ValidateSkeletonBackedEntries(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061199)

Комментарий исходника

```
Checks for missing or stale skeleton entries.
```

<a id="sym-1061229"></a>

## FMirrorDataTableValidator::ValidateDuplicateMappings

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 87 · prototype

```
void FMirrorDataTableValidator::ValidateDuplicateMappings(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061203)

Комментарий исходника

```
Catches duplicate logical source entries of the same row type.
```

<a id="sym-1061230"></a>

## FMirrorDataTableValidator::ValidateReverseMappings

Source/Editor/MirrorDataTableEditor/Public/MirrorDataTableValidator.h, строка 90 · prototype

```
void FMirrorDataTableValidator::ValidateReverseMappings(const UMirrorDataTable & MirrorDataTable,FResult & OutResult,FScopedSlowTask & InOutProgress)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061205)

Комментарий исходника

```
Checks for two entries mapping to the same mirror entry causing the operation to no be invertible. Ex. A -> B and C -> B.
```

<a id="sym-1061231"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 74 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FOnStartCapture,UMovieSceneCapture *)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnStartCapture,UMovieSceneCapture *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1061232"></a>

## SRenderMovieSceneSettings::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 78 · function

```
SRenderMovieSceneSettings::SLATE_BEGIN_ARGS(SRenderMovieSceneSettings)
```

AST · строки 78–78

```
78 Инициализирует — : _InitialObject(nullptr)
78 Пустое тело функции.
```

<a id="sym-1061233"></a>

## SRenderMovieSceneSettings::SLATE_EVENT

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 79 · function

```
SRenderMovieSceneSettings::SLATE_EVENT(FOnStartCapture,OnStartCapture)
```

Границы Ctags · строки 79–135

```
86 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
88 Объявляет — FDetailsViewArgs DetailsViewArgs;
89 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
90 Записывает в DetailsViewArgs.bLockable значение false
91 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
92 Записывает в DetailsViewArgs.ViewIdentifier значение "RenderMovieScene"
94 Записывает в DetailView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
95 Вызывает DetailView->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFrameNumberDetailsCustomization::MakeInstance, InArgs._NumericTypeInterface))
97 Записывает в OnStartCapture значение InArgs._OnStartCapture
99 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ DetailView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ErrorText, STextBlock) .Visibility(EVisibility::Hidden) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.f) [ SNew(SButton) .IsEnabled(this, &SRenderMovieSceneSettings::CanStartCapture) .ContentPadding(FMargin(10, 5)) .Text(this, &SRenderMovieSceneSettings::GetStartCaptureText) .OnClicked(this, &SRenderMovieSceneSettings::OnStartClicked) ] ]
129 Записывает в MovieSceneCapture значение nullptr
131 Если (InArgs._InitialObject)
133   Вызывает SetObject(InArgs._InitialObject)
```

<a id="sym-1061234"></a>

## SRenderMovieSceneSettings::SetObject

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 137 · function

```
void SRenderMovieSceneSettings::SetObject(UMovieSceneCapture * InMovieSceneCapture)
```

AST · строки 137–145

```
139 Записывает в MovieSceneCapture значение InMovieSceneCapture
141 Вызывает DetailView->SetObject(InMovieSceneCapture)
143 Вызывает ErrorText->SetText(FText())
144 Вызывает ErrorText->SetVisibility(EVisibility::Hidden)
```

<a id="sym-1061235"></a>

## SRenderMovieSceneSettings::AddReferencedObjects

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 147 · function

```
void SRenderMovieSceneSettings::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MovieSceneCapture. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Collector.AddReferencedObject(MovieSceneCapture)
```

<a id="sym-1061236"></a>

## SRenderMovieSceneSettings::GetReferencerName

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 151 · function

```
FString SRenderMovieSceneSettings::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SRenderMovieSceneSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TEXT("SRenderMovieSceneSettings")
```

<a id="sym-1061237"></a>

## SRenderMovieSceneSettings::OnStartClicked

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 158 · function

```
FReply SRenderMovieSceneSettings::OnStartClicked()
```

AST · строки 158–170

```
160 Объявляет — FText Error;
161 Если (OnStartCapture.IsBound())
163   Записывает в Error значение OnStartCapture.Execute(MovieSceneCapture)
166 Вызывает ErrorText->SetText(Error)
167 Вызывает ErrorText->SetVisibility(Error.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible)
169 Возвращает FReply::Handled()
```

<a id="sym-1061238"></a>

## SRenderMovieSceneSettings::GetStartCaptureText

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 172 · function

```
FText SRenderMovieSceneSettings::GetStartCaptureText() const
```

AST · строки 172–186

```
174 Если (MovieSceneCapture && !MovieSceneCapture->bUseSeparateProcess)
176   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
178     Если (Context.WorldType == EWorldType::PIE)
180       Возвращает LOCTEXT("ExportExitPIE", "(Exit PIE to start)")
185 Возвращает LOCTEXT("Export", "Capture Movie")
```

<a id="sym-1061239"></a>

## SRenderMovieSceneSettings::CanStartCapture

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 188 · function

```
bool SRenderMovieSceneSettings::CanStartCapture() const
```

AST · строки 188–208

```
190 Если (!MovieSceneCapture)
192   Возвращает false
194 Иначе
194   Если (MovieSceneCapture->bUseSeparateProcess)
196     Возвращает true
199 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
201   Если (Context.WorldType == EWorldType::PIE)
203     Возвращает false
207 Возвращает true
```

<a id="sym-1061240"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 216 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCaptureFinished,bool)
```

Явное объявление · строки 216–216

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCaptureFinished,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1061241"></a>

## SCaptureMovieNotification::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 221 · function

```
SCaptureMovieNotification::SLATE_BEGIN_ARGS(SCaptureMovieNotification)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1061242"></a>

## SCaptureMovieNotification::SLATE_ATTRIBUTE

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 223 · function

```
SCaptureMovieNotification::SLATE_ATTRIBUTE(FCaptureState,CaptureState)
```

Границы Ctags · строки 223–324

```
235 Записывает в CaptureState значение InArgs._CaptureState
236 Записывает в OnCaptureFinished значение InArgs._OnCaptureFinished
237 Записывает в OnCancel значение InArgs._OnCancel
239 Записывает в CachedState значение FCaptureState(ECaptureStatus::Pending)
241 Объявляет — FString CapturePath = FPaths::ConvertRelativePathToFull(InArgs._CapturePath);
242 Вызывает CapturePath.RemoveFromEnd(TEXT("\\"))
244 Объявляет — auto OnBrowseToFolder = [=]{ FString TrimmedPath; if (CapturePath.Split(TEXT("{"), &TrimmedPath, nullptr)) { FPaths::NormalizeDirectoryName(TrimmedPath); FPlatformProcess::ExploreFolder(*TrimmedPath); } else { FPlatformProcess::ExploreFolder(*CapturePath); } };
257 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(15.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(TextBlock, STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontBold"))) .Text(LOCTEXT("RenderingVideo", "Capturing video")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(15.f,0,0,0)) [ SAssignNew(Throbber, SThrobber) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0,0,0,5.0f)) .HAlign(HAlign_Right) [ SAssignNew(DetailedTextBlock, STextBlock) .Visibility(EVisibility::Collapsed) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(Hyperlink, SHyperlink) .Text(LOCTEXT("OpenFolder", "Open Capture Folder...")) .OnNavigate_Lambda(OnBrowseToFolder) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f,0,0,0)) .VAlign(VAlign_Center) [ SAssignNew(Button, SButton) .Text(LOCTEXT("StopButton", "Stop Capture")) .OnClicked(this, &SCaptureMovieNotification::ButtonClicked) ] ] ] ]
```

<a id="sym-1061243"></a>

## SCaptureMovieNotification::SLATE_ATTRIBUTE::__anon450f16af0102

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 244 · function

```
SCaptureMovieNotification::SLATE_ATTRIBUTE::__anon450f16af0102
```

Лямбда AST · строки 244–255

```
244 Захват лямбды — [=]
245 Объявляет — FString TrimmedPath;
246 Если (CapturePath.Split(TEXT("{"), &TrimmedPath, nullptr))
248   Вызывает FPaths::NormalizeDirectoryName(TrimmedPath)
249   Вызывает FPlatformProcess::ExploreFolder(*TrimmedPath)
251 Иначе
253   Вызывает FPlatformProcess::ExploreFolder(*CapturePath)
```

<a id="sym-1061244"></a>

## SCaptureMovieNotification::Tick

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 326 · function

```
void SCaptureMovieNotification::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 326–360

```
328 Если (State != SNotificationItem::CS_Pending)
330   Завершает вызов без значения
333 Объявляет — FCaptureState StateThisFrame = CaptureState.Get();
335 Если (CachedState.Status != StateThisFrame.Status)
337   Записывает в CachedState значение StateThisFrame
339   Если (CachedState.Status == ECaptureStatus::Success)
341     Вызывает TextBlock->SetText(LOCTEXT("CaptureFinished", "Capture Finished"))
342     Вызывает OnCaptureFinished.ExecuteIfBound(true)
344   Иначе
344     Если (CachedState.Status == ECaptureStatus::Failure)
346       Вызывает TextBlock->SetText(LOCTEXT("CaptureFailed", "Capture Failed"))
347       Объявляет — FText DetailText = CachedState.GetDetailText();
348       Если (!DetailText.IsEmpty())
350         Вызывает DetailedTextBlock->SetText(DetailText)
351         Вызывает DetailedTextBlock->SetVisibility(EVisibility::Visible)
353       Вызывает OnCaptureFinished.ExecuteIfBound(false)
355     Иначе
357       Вызывает ensureMsgf(false, TEXT("Cannot move from a finished to a pending state."))
```

<a id="sym-1061245"></a>

## SCaptureMovieNotification::OnSetCompletionState

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 362 · function

```
void SCaptureMovieNotification::OnSetCompletionState(SNotificationItem::ECompletionState InState)
```

AST · строки 362–370

```
364 Записывает в State значение InState
365 Если (State != SNotificationItem::CS_Pending)
367   Вызывает Throbber->SetVisibility(EVisibility::Collapsed)
368   Вызывает Button->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1061246"></a>

## SCaptureMovieNotification::AsWidget

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 372 · function

```
TSharedRef<SWidget> SCaptureMovieNotification::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает AsShared()
```

<a id="sym-1061247"></a>

## SCaptureMovieNotification::ButtonClicked

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 379 · function

```
FReply SCaptureMovieNotification::ButtonClicked()
```

AST · строки 379–386

```
381 Если (State == SNotificationItem::CS_Pending)
383   Вызывает OnCancel.ExecuteIfBound()
385 Возвращает FReply::Handled()
```

<a id="sym-1061248"></a>

## FInEditorCapture::Start

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 400 · function

```
void FInEditorCapture::Start()
```

AST · строки 400–468

```
402 Объявляет — ULevelEditorPlaySettings* PlayInEditorSettings = GetMutableDefault<ULevelEditorPlaySettings>();
404 Записывает в bScreenMessagesWereEnabled значение GAreScreenMessagesEnabled
405 Записывает в GAreScreenMessagesEnabled значение false
407 Если (!CaptureObject->Settings.bEnableTextureStreaming)
409   Объявляет — const int32 UndefinedTexturePoolSize = -1;
410   Объявляет — IConsoleVariable* CVarStreamingPoolSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.PoolSize"));
411   Если (CVarStreamingPoolSize)
413     Записывает в BackedUpStreamingPoolSize значение CVarStreamingPoolSize->GetInt()
414     Вызывает CVarStreamingPoolSize->Set(UndefinedTexturePoolSize, ECVF_SetByConsole)
417   Объявляет — IConsoleVariable* CVarUseFixedPoolSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.UseFixedPoolSize"));
418   Если (CVarUseFixedPoolSize)
420     Записывает в BackedUpUseFixedPoolSize значение CVarUseFixedPoolSize->GetInt()
421     Вызывает CVarUseFixedPoolSize->Set(0, ECVF_SetByConsole)
424   Объявляет — IConsoleVariable* CVarTextureStreaming = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TextureStreaming"));
425   Если (CVarTextureStreaming)
427     Записывает в BackedUpTextureStreaming значение CVarTextureStreaming->GetInt()
428     Вызывает CVarTextureStreaming->Set(0, ECVF_SetByConsole)
432 Вызывает FObjectWriter(PlayInEditorSettings, BackedUpPlaySettings)
433 Вызывает OverridePlaySettings(PlayInEditorSettings)
435 Вызывает CaptureObject->AddToRoot()
436 Вызывает CaptureObject->OnCaptureFinished().AddRaw(this, &FInEditorCapture::OnLevelSequenceFinished)
438 Вызывает UGameViewportClient::OnViewportCreated().AddRaw(this, &FInEditorCapture::OnPIEViewportStarted)
439 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FInEditorCapture::OnEndPIE)
441 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
442 Если (AudioDevice)
444   Записывает в TransientPrimaryVolume значение AudioDevice->GetTransientPrimaryVolume()
445   Вызывает AudioDevice->SetTransientPrimaryVolume(0.0f)
448 Объявляет — TSharedRef<SWindow> CustomWindow = SNew(SWindow) .Title(LOCTEXT("MovieRenderPreviewTitle", "Movie Render - Preview")) .AutoCenter(EAutoCenter::PrimaryWorkArea) .UseOSWindowBorder(true) .FocusWhenFirstShown(false) .ActivationPolicy(EWindowActivationPolicy::Never) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(true) .MaxWidth(CaptureObject->GetSettings().Resolution.ResX) .MaxHeight(CaptureObject->GetSettings().Resolution.ResY) .SizingRule(ESizingRule::FixedSize);
461 Вызывает FSlateApplication::Get().AddWindow(CustomWindow)
463 Объявляет — FRequestPlaySessionParams Params;
464 Записывает в Params.EditorPlaySettings значение PlayInEditorSettings
465 Записывает в Params.CustomPIEWindow значение CustomWindow
467 Вызывает GEditor->RequestPlaySession(Params)
```

<a id="sym-1061249"></a>

## FInEditorCapture::Cancel

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 470 · function

```
void FInEditorCapture::Cancel()
```

Передаёт управление GEditor->RequestEndPlayMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–476

```
475 Вызывает GEditor->RequestEndPlayMap()
```

<a id="sym-1061250"></a>

## FInEditorCapture::OverridePlaySettings

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 478 · function

```
void FInEditorCapture::OverridePlaySettings(ULevelEditorPlaySettings * PlayInEditorSettings)
```

AST · строки 478–506

```
480 Объявляет — const FMovieSceneCaptureSettings& Settings = CaptureObject->GetSettings();
482 Записывает в PlayInEditorSettings->NewWindowWidth значение Settings.Resolution.ResX
483 Записывает в PlayInEditorSettings->NewWindowHeight значение Settings.Resolution.ResY
484 Записывает в PlayInEditorSettings->CenterNewWindow значение false
485 Записывает в PlayInEditorSettings->NewWindowPosition значение FIntPoint::NoneValue
486 Записывает в PlayInEditorSettings->LastExecutedPlayModeType значение EPlayModeType::PlayMode_InEditorFloating
489 Записывает в PlayInEditorSettings->GameGetsMouseControl значение false
490 Записывает в PlayInEditorSettings->ShowMouseControlLabel значение false
491 Записывает в PlayInEditorSettings->ViewportGetsHMDControl значение false
492 Записывает в PlayInEditorSettings->ShouldMinimizeEditorOnVRPIE значение true
493 Записывает в PlayInEditorSettings->EnableGameSound значение CaptureObject->AudioCaptureProtocolType != UNullAudioCaptureProtocol::StaticClass()
494 Записывает в PlayInEditorSettings->bOnlyLoadVisibleLevelsInPIE значение false
495 Записывает в PlayInEditorSettings->bPreferToStreamLevelsInPIE значение false
496 Записывает в PlayInEditorSettings->PIEAlwaysOnTop значение false
497 Записывает в PlayInEditorSettings->DisableStandaloneSound значение false
498 Записывает в PlayInEditorSettings->AdditionalLaunchParameters значение TEXT("")
499 Записывает в PlayInEditorSettings->BuildGameBeforeLaunch значение EPlayOnBuildMode::PlayOnBuild_Never
500 Записывает в PlayInEditorSettings->LaunchConfiguration значение EPlayOnLaunchConfiguration::LaunchConfig_Default
501 Записывает в PlayInEditorSettings->PackFilesForLaunch значение EPlayOnPakFileMode::NoPak
502 Вызывает PlayInEditorSettings->SetPlayNetMode(EPlayNetMode::PIE_Standalone)
503 Вызывает PlayInEditorSettings->SetRunUnderOneProcess(true)
504 Записывает в PlayInEditorSettings->bLaunchSeparateServer значение false
505 Вызывает PlayInEditorSettings->SetPlayNumberOfClients(1)
```

<a id="sym-1061251"></a>

## FInEditorCapture::OnPIEViewportStarted

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 508 · function

```
void FInEditorCapture::OnPIEViewportStarted()
```

AST · строки 508–562

```
510 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
512   Если (Context.WorldType == EWorldType::PIE)
514     Объявляет — FSlatePlayInEditorInfo* SlatePlayInEditorSession = GEditor->SlatePlayInEditorMap.Find(Context.ContextHandle);
515     Если (SlatePlayInEditorSession)
517       Записывает в CapturingFromWorld значение Context.World()
519       Объявляет — TSharedPtr<SWindow> Window = SlatePlayInEditorSession->SlatePlayInEditorWindow.Pin();
521       Объявляет — const FMovieSceneCaptureSettings& Settings = CaptureObject->GetSettings();
523       Вызывает SlatePlayInEditorSession->SlatePlayInEditorWindowViewport->SetViewportSize(Settings.Resolution.ResX,Settings.Resolution.ResY)
525       Объявляет — FVector2D PreviewWindowSize(Settings.Resolution.ResX, Settings.Resolution.ResY);
529       Объявляет — FDisplayMetrics DisplayMetrics;
530       Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
532       Цикл с условием — while(PreviewWindowSize.X >= DisplayMetrics.PrimaryDisplayWidth*.5f || PreviewWindowSize.Y >= DisplayMetrics.PrimaryDisplayHeight*.5f)
534         Обновляет PreviewWindowSize операцией *= с .5f
539       Объявляет — FVector2D PreviewWindowPosition(50, 50);
540       Вызывает Window->ReshapeWindow(PreviewWindowPosition, PreviewWindowSize)
542       Если (CaptureObject->Settings.GameModeOverride != nullptr)
544         Записывает в CachedGameMode значение CapturingFromWorld->GetWorldSettings()->DefaultGameMode
545         Записывает в CapturingFromWorld->GetWorldSettings()->DefaultGameMode значение CaptureObject->Settings.GameModeOverride
548       Записывает в CachedEngineShowFlags значение SlatePlayInEditorSession->SlatePlayInEditorWindowViewport->GetClient()->GetEngineShowFlags()
549       Если (CachedEngineShowFlags && Settings.bUsePathTracer)
551         Записывает в CachedPathTracingMode значение CachedEngineShowFlags->PathTracing
552         Вызывает CachedEngineShowFlags->SetPathTracing(true)
554       Вызывает CaptureObject->Initialize(SlatePlayInEditorSession->SlatePlayInEditorWindowViewport, Context.PIEInstance)
555       Вызывает OnCaptureStarted()
557     Завершает вызов без значения
561 Вызывает UE_LOGF(LogTemp, Warning, "Received PIE Creation callback but failed to find PIE World or missing FSlatePlayInEditorInfo for world.")
```

<a id="sym-1061252"></a>

## FInEditorCapture::Shutdown

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 564 · function

```
void FInEditorCapture::Shutdown()
```

AST · строки 564–614

```
566 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
567 Вызывает UGameViewportClient::OnViewportCreated().RemoveAll(this)
568 Вызывает CaptureObject->OnCaptureFinished().RemoveAll(this)
570 Записывает в GAreScreenMessagesEnabled значение bScreenMessagesWereEnabled
572 Если (!CaptureObject->Settings.bEnableTextureStreaming)
574   Объявляет — IConsoleVariable* CVarStreamingPoolSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.PoolSize"));
575   Если (CVarStreamingPoolSize)
577     Вызывает CVarStreamingPoolSize->Set(BackedUpStreamingPoolSize, ECVF_SetByConsole)
580   Объявляет — IConsoleVariable* CVarUseFixedPoolSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.UseFixedPoolSize"));
581   Если (CVarUseFixedPoolSize)
583     Вызывает CVarUseFixedPoolSize->Set(BackedUpUseFixedPoolSize, ECVF_SetByConsole)
586   Объявляет — IConsoleVariable* CVarTextureStreaming = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TextureStreaming"));
587   Если (CVarTextureStreaming)
589     Вызывает CVarTextureStreaming->Set(BackedUpTextureStreaming, ECVF_SetByConsole)
593 Если (CaptureObject->Settings.GameModeOverride != nullptr && CapturingFromWorld != nullptr)
595   Записывает в CapturingFromWorld->GetWorldSettings()->DefaultGameMode значение CachedGameMode
598 Если (CachedEngineShowFlags)
600   Вызывает CachedEngineShowFlags->SetPathTracing(CachedPathTracingMode)
603 Вызывает FObjectReader(GetMutableDefault<ULevelEditorPlaySettings>(), BackedUpPlaySettings)
605 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
606 Если (AudioDevice)
608   Вызывает AudioDevice->SetTransientPrimaryVolume(TransientPrimaryVolume)
611 Вызывает CaptureObject->Close()
612 Вызывает CaptureObject->RemoveFromRoot()
```

<a id="sym-1061253"></a>

## FInEditorCapture::OnEndPIE

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 616 · function

```
void FInEditorCapture::OnEndPIE(bool bIsSimulating)
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает Shutdown()
```

<a id="sym-1061254"></a>

## FInEditorCapture::OnLevelSequenceFinished

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 621 · function

```
void FInEditorCapture::OnLevelSequenceFinished()
```

AST · строки 621–626

```
623 Вызывает Shutdown()
625 Вызывает GEditor->RequestEndPlayMap()
```

<a id="sym-1061255"></a>

## FInEditorCapture::OnCaptureStarted

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 628 · function

```
void FInEditorCapture::OnCaptureStarted()
```

AST · строки 628–645

```
630 Объявляет — FString CapturePath = CaptureObject->ResolveFileFormat(CaptureObject->Settings.OutputDirectory.Path, FFrameMetrics());
632 Объявляет — FNotificationInfo Info ( SNew(SCaptureMovieNotification) .CaptureState_Raw(this, &FInEditorCapture::GetCaptureState) .CapturePath(CapturePath) .OnCaptureFinished_Raw(this, &FInEditorCapture::OnCaptureFinished) .OnCancel_Raw(this, &FInEditorCapture::Cancel) );
641 Записывает в Info.bFireAndForget значение false
642 Записывает в Info.ExpireDuration значение 5.f
643 Записывает в InProgressCaptureNotification значение FSlateNotificationManager::Get().AddNotification(Info)
644 Вызывает InProgressCaptureNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1061256"></a>

## FInEditorCapture::GetCaptureState

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 647 · function

```
FCaptureState FInEditorCapture::GetCaptureState() const
```

AST · строки 647–658

```
649 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
651   Если (Context.WorldType == EWorldType::PIE)
653     Возвращает FCaptureState(ECaptureStatus::Pending)
657 Возвращает FCaptureState(ECaptureStatus::Success)
```

<a id="sym-1061257"></a>

## FMovieSceneCaptureBase::OnCaptureFinished

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 660 · function

```
void FMovieSceneCaptureBase::OnCaptureFinished(bool bSuccess)
```

AST · строки 660–679

```
662 Если (bSuccess)
664   Вызывает InProgressCaptureNotification->SetCompletionState(SNotificationItem::CS_Success)
666 Иначе
668   Вызывает UE_LOGF(LogTemp, Error, "MovieSceneCapture failed to capture.")
669   Вызывает InProgressCaptureNotification->SetCompletionState(SNotificationItem::CS_Fail)
672 Вызывает InProgressCaptureNotification->ExpireAndFadeout()
673 Записывает в InProgressCaptureNotification значение nullptr
675 Если (OnFinishedCallback)
677   Вызывает OnFinishedCallback(bSuccess)
```

<a id="sym-1061258"></a>

## FNewProcessCapture::Start

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 681 · function

```
void FNewProcessCapture::Start()
```

AST · строки 681–768

```
684 Объявляет — FString Filename = FPaths::ProjectSavedDir() / TEXT("MovieSceneCapture/Manifest.json");
686 Объявляет — TSharedRef<FJsonObject> Object = MakeShareable(new FJsonObject);
687 Если (FJsonObjectConverter::UStructToJsonObject(CaptureObject->GetClass(), CaptureObject, Object, 0, 0))
689   Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
690   Вызывает RootObject->SetField(TEXT("Type"), MakeShareable(new FJsonValueString(CaptureObject->GetClass()->GetPathName())))
691   Вызывает RootObject->SetField(TEXT("Data"), MakeShareable(new FJsonValueObject(Object)))
693   Объявляет — TSharedRef<FJsonObject> AdditionalJson = MakeShareable(new FJsonObject);
694   Вызывает CaptureObject->SerializeJson(*AdditionalJson)
695   Вызывает RootObject->SetField(TEXT("AdditionalData"), MakeShareable(new FJsonValueObject(AdditionalJson)))
697   Объявляет — FString Json;
698   Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&Json, 0);
699   Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
701     Вызывает FFileHelper::SaveStringToFile(Json, *Filename)
704 Иначе
706   Завершает вызов без значения
709 Объявляет — FString EditorCommandLine = FString::Printf(TEXT("%s -MovieSceneCaptureManifest=\"%s\" -game -NoLoadingScreen -ForceRes -Windowed"), *MapNameToLoad, *Filename);
712 Если (!CaptureObject->AdditionalCommandLineArguments.IsEmpty())
714   Вызывает EditorCommandLine.AppendChar(' ')
715   Вызывает EditorCommandLine.Append(CaptureObject->AdditionalCommandLineArguments)
719 Если (!CaptureObject->InheritedCommandLineArguments.IsEmpty())
721   Вызывает EditorCommandLine.AppendChar(' ')
722   Вызывает EditorCommandLine.Append(CaptureObject->InheritedCommandLineArguments)
726 Если (!CaptureObject->Settings.bEnableTextureStreaming)
728   Вызывает EditorCommandLine.Append(TEXT(" -NoTextureStreaming"))
732 Обновляет EditorCommandLine операцией += с FString::Printf(TEXT(" -ResX=%d -ResY=%d -Windowed"), CaptureObject->Settings.Resolution.ResX, CaptureObject->Settings.Resolution.ResY)
735 Обновляет EditorCommandLine операцией += с FString::Printf(TEXT(" -messaging -SessionName=\"%s\""), MovieCaptureSessionName)
737 Объявляет — TStringBuilder<64> SubprocessCommandLine;
738 Вызывает FCommandLine::BuildSubprocessCommandLine(ECommandLineArgumentFlags::GameContexts, false /*bOnlyInherited*/, SubprocessCommandLine)
739 Объявляет — FString Params;
740 Если (FPaths::IsProjectFilePathSet())
742   Записывает в Params значение FString::Printf(TEXT("\"%s\" %s %s"), *FPaths::GetProjectFilePath(), *EditorCommandLine, *SubprocessCommandLine)
744 Иначе
746   Записывает в Params значение FString::Printf(TEXT("%s %s %s"), FApp::GetProjectName(), *EditorCommandLine, *SubprocessCommandLine)
749 Объявляет — FString GamePath = FPlatformProcess::GenerateApplicationPath(FApp::GetName(), FApp::GetBuildConfiguration());
750 Объявляет — FProcHandle ProcessHandle = FPlatformProcess::CreateProc(*GamePath, *Params, true, false, false, nullptr, 0, nullptr, nullptr);
752 Если (ProcessHandle.IsValid())
754   Если (CaptureObject->bCloseEditorWhenCaptureStarts)
756     Вызывает FPlatformMisc::RequestExit(false)
757     Завершает вызов без значения
760   Записывает в SharedProcHandle значение MakeShareable(new FProcHandle(ProcessHandle))
762   Вызывает OnCaptureStarted()
764 Иначе
766   Вызывает OnCaptureFinished(false)
```

<a id="sym-1061259"></a>

## FNewProcessCapture::Cancel

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 770 · function

```
void FNewProcessCapture::Cancel()
```

AST · строки 770–804

```
773 Объявляет — bool bFoundInstance = false;
776 Объявляет — ISessionServicesModule& SessionServices = FModuleManager::Get().LoadModuleChecked<ISessionServicesModule>("SessionServices");
777 Объявляет — TSharedPtr<ISessionManager> SessionManager = SessionServices.GetSessionManager();
779 Объявляет — TArray<TSharedPtr<ISessionInfo>> Sessions;
780 Если (SessionManager.IsValid())
782   Вызывает SessionManager->GetSessions(Sessions)
785 Перебор — for (const TSharedPtr<ISessionInfo>& Session : Sessions)
787   Если (Session->GetSessionName() == MovieCaptureSessionName)
789     Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> Instances;
790     Вызывает Session->GetInstances(Instances)
792     Перебор — for (const TSharedPtr<ISessionInstanceInfo>& Instance : Instances)
794       Вызывает Instance->ExecuteCommand("exit")
795       Записывает в bFoundInstance значение true
800 Если (!bFoundInstance)
802   Вызывает FPlatformProcess::TerminateProc(*SharedProcHandle)
```

<a id="sym-1061260"></a>

## FNewProcessCapture::OnCaptureStarted

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 806 · function

```
void FNewProcessCapture::OnCaptureStarted()
```

AST · строки 806–821

```
808 Объявляет — FNotificationInfo Info ( SNew(SCaptureMovieNotification) .CaptureState_Raw(this, &FNewProcessCapture::GetCaptureState) .CapturePath(CaptureObject->Settings.OutputDirectory.Path) .OnCaptureFinished_Raw(this, &FNewProcessCapture::OnCaptureFinished) .OnCancel_Raw(this, &FNewProcessCapture::Cancel) );
817 Записывает в Info.bFireAndForget значение false
818 Записывает в Info.ExpireDuration значение 5.f
819 Записывает в InProgressCaptureNotification значение FSlateNotificationManager::Get().AddNotification(Info)
820 Вызывает InProgressCaptureNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1061261"></a>

## FNewProcessCapture::GetCaptureState

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 823 · function

```
FCaptureState FNewProcessCapture::GetCaptureState() const
```

AST · строки 823–835

```
825 Если (!FPlatformProcess::IsProcRunning(*SharedProcHandle))
827   Объявляет — int32 RetCode = 0;
828   Вызывает FPlatformProcess::GetProcReturnCode(*SharedProcHandle, &RetCode)
829   Возвращает FCaptureState(RetCode)
831 Иначе
833   Возвращает FCaptureState(ECaptureStatus::Pending)
```

<a id="sym-1061262"></a>

## FMovieSceneCaptureDialogModule::GetCurrentlyRecordingWorld

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 839 · function

```
UWorld * FMovieSceneCaptureDialogModule::GetCurrentlyRecordingWorld()
```

AST · строки 839–842

```
841 Возвращает CurrentCapture.IsValid() ? CurrentCapture->GetWorld() : nullptr
```

<a id="sym-1061263"></a>

## FMovieSceneCaptureDialogModule::GetCurrentCapture

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 844 · function

```
TSharedPtr<FMovieSceneCaptureBase> FMovieSceneCaptureDialogModule::GetCurrentCapture() const
```

AST · строки 844–847

```
846 Возвращает CurrentCapture
```

<a id="sym-1061264"></a>

## FMovieSceneCaptureDialogModule::StartCapture

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 849 · function

```
void FMovieSceneCaptureDialogModule::StartCapture(UMovieSceneCapture * InCaptureSettings)
```

AST · строки 849–885

```
852 Объявляет — auto OnCaptureFinished = [this](bool bSuccess) { UE_LOGF(LogTemp, Log, "Movie Capture finished. Success: %d", bSuccess); // CurrentCapture has to be null so that StartRecording can be called again which means we can't
			// broadcast this until after we've nulled out Current Capture. Thus we store the delegate FMovieSceneCaptureBase::FCaptureStateStopped Delegate = CurrentCapture->CaptureStoppedDelegate; CurrentCapture = nullptr; Delegate.Broadcast(bSuccess); };
864 Если (InCaptureSettings->bUseSeparateProcess)
866   Объявляет — const FString WorldPackageName = GWorld->GetOutermost()->GetName();
867   Объявляет — FString MapNameToLoad = WorldPackageName;
870   Если (InCaptureSettings->Settings.GameModeOverride != nullptr)
872     Объявляет — const FString GameModeName = InCaptureSettings->Settings.GameModeOverride->GetPathName();
873     Обновляет MapNameToLoad операцией += с FString::Printf(TEXT("?game=%s"), *GameModeName)
876   Записывает в CurrentCapture значение MakeShared<FNewProcessCapture>(InCaptureSettings, MapNameToLoad, OnCaptureFinished)
878 Иначе
880   Записывает в CurrentCapture значение MakeShared<FInEditorCapture>(InCaptureSettings, OnCaptureFinished)
883 Вызывает UE_LOGF(LogTemp, Log, "Starting movie scene capture...")
884 Вызывает CurrentCapture->Start()
```

<a id="sym-1061265"></a>

## FMovieSceneCaptureDialogModule::StartCapture::__anon450f16af0202

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 853 · function

```
FMovieSceneCaptureDialogModule::StartCapture::__anon450f16af0202(bool bSuccess)
```

Лямбда AST · строки 853–862

```
852 Захват лямбды — [this]
854 Вызывает UE_LOGF(LogTemp, Log, "Movie Capture finished. Success: %d", bSuccess)
858 Объявляет — FMovieSceneCaptureBase::FCaptureStateStopped Delegate = CurrentCapture->CaptureStoppedDelegate;
860 Записывает в CurrentCapture значение nullptr
861 Вызывает Delegate.Broadcast(bSuccess)
```

<a id="sym-1061266"></a>

## FMovieSceneCaptureDialogModule::OpenDialog

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 887 · function

```
void FMovieSceneCaptureDialogModule::OpenDialog(const TSharedRef<FTabManager> & TabManager,UMovieSceneCapture * CaptureObject,TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface)
```

AST · строки 887–926

```
890 Вызывает FModuleManager::Get().LoadModuleChecked<ISessionServicesModule>("SessionServices").GetSessionManager()
892 Объявляет — TSharedPtr<SWindow> ExistingWindow = CaptureSettingsWindow.Pin();
893 Если (ExistingWindow.IsValid())
895   Вызывает ExistingWindow->BringToFront()
897 Иначе
899   Записывает в ExistingWindow значение SNew(SWindow) .Title( LOCTEXT("RenderMovieSettingsTitle", "Render Movie Settings") ) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(500, 700))
906   Объявляет — TSharedPtr<SDockTab> OwnerTab = TabManager->GetOwnerTab();
907   Объявляет — TSharedPtr<SWindow> RootWindow = OwnerTab.IsValid() ? OwnerTab->GetParentWindow() : TSharedPtr<SWindow>();
908   Если (RootWindow.IsValid())
910     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExistingWindow.ToSharedRef(), RootWindow.ToSharedRef())
912   Иначе
914     Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
918 Вызывает ExistingWindow->SetContent( SNew(SRenderMovieSceneSettings) .InitialObject(CaptureObject) .NumericTypeInterface(InNumericTypeInterface) .OnStartCapture_Raw(this, &FMovieSceneCaptureDialogModule::OnUserRequestStartCapture) )
925 Записывает в CaptureSettingsWindow значение ExistingWindow
```

<a id="sym-1061267"></a>

## FMovieSceneCaptureDialogModule::OnUserRequestStartCapture

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 928 · function

```
FText FMovieSceneCaptureDialogModule::OnUserRequestStartCapture(UMovieSceneCapture * CaptureObject)
```

AST · строки 928–969

```
930 Если (CurrentCapture.IsValid())
932   Возвращает LOCTEXT("AlreadyCapturing", "There is already a movie scene capture process open. Please close it and try again.")
935 Объявляет — FString OutputDirectory = CaptureObject->Settings.OutputDirectory.Path;
936 Вызывает FPaths::NormalizeFilename(OutputDirectory)
939 Если (!OutputDirectory.Contains(TEXT("{")))
941   Если (!IFileManager::Get().DirectoryExists(*OutputDirectory))
943     Если (!IFileManager::Get().MakeDirectory(*OutputDirectory))
945       Возвращает FText::Format(LOCTEXT( "InvalidDirectory", "Invalid output directory: {0}"), FText::FromString(OutputDirectory) )
948   Иначе
948     Если (IFileManager::Get().IsReadOnly(*OutputDirectory))
950       Возвращает FText::Format(LOCTEXT( "ReadOnlyDirectory", "Read only output directory: {0}"), FText::FromString(OutputDirectory) )
955 Объявляет — bool bPromptUserToSave = true;
956 Объявляет — bool bSaveMapPackages = true;
957 Объявляет — bool bSaveContentPackages = true;
958 Если ( !FEditorFileUtils::SaveDirtyPackages( bPromptUserToSave, bSaveMapPackages, bSaveContentPackages ) )
960   Возвращает LOCTEXT( "UserCancelled", "Capturing was cancelled from the save dialog." )
963 Вызывает CaptureObject->SaveToConfig()
965 Вызывает StartCapture(CaptureObject)
968 Возвращает FText()
```

<a id="sym-1061268"></a>

## FCaptureState::GetDetailText

Source/Editor/MovieSceneCaptureDialog/Private/MovieSceneCaptureDialogModule.cpp, строка 975 · function

```
FText FCaptureState::GetDetailText() const
```

AST · строки 975–988

```
977 Выбор ветви — switch (uint32(Code))
979   Ветка uint32(EMovieSceneCaptureExitCode::WorldNotFound)
981     Возвращает LOCTEXT("WorldNotFound", "Specified world does not exist. Did you forget to save it?")
983   Ветка default
985     Возвращает FText()
```

<a id="sym-1061269"></a>

## IMovieSceneCaptureDialogModule::Get

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 29 · function

```
IMovieSceneCaptureDialogModule & IMovieSceneCaptureDialogModule::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FName ModuleName(TEXT("MovieSceneCaptureDialog"));
32 Возвращает FModuleManager::LoadModuleChecked<IMovieSceneCaptureDialogModule>(ModuleName)
```

<a id="sym-1061270"></a>

## IMovieSceneCaptureDialogModule::OpenDialog

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 34 · prototype

```
void IMovieSceneCaptureDialogModule::OpenDialog(const TSharedRef<class FTabManager> & TabManager,UMovieSceneCapture * CaptureObject,TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061271"></a>

## IMovieSceneCaptureDialogModule::GetCurrentlyRecordingWorld

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 37 · prototype

```
UWorld * IMovieSceneCaptureDialogModule::GetCurrentlyRecordingWorld()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061272"></a>

## IMovieSceneCaptureDialogModule::GetCurrentCapture

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 39 · prototype

```
TSharedPtr<FMovieSceneCaptureBase> IMovieSceneCaptureDialogModule::GetCurrentCapture() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061273"></a>

## IMovieSceneCaptureDialogModule::StartCapture

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 40 · prototype

```
void IMovieSceneCaptureDialogModule::StartCapture(UMovieSceneCapture * InCaptureSettings)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061274"></a>

## FCaptureState::FCaptureState

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 47 · function

```
FCaptureState::FCaptureState(ECaptureStatus InState=ECaptureStatus::Unknown)
```

AST · строки 47–49

```
48 Инициализирует — : Status(InState) , Code(0)
49 Пустое тело функции.
```

<a id="sym-1061275"></a>

## FCaptureState::FCaptureState

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 51 · function

```
FCaptureState::FCaptureState(int32 InCode)
```

AST · строки 51–53

```
52 Инициализирует — : Status(InCode == 0 ? ECaptureStatus::Success : ECaptureStatus::Failure) , Code(InCode)
53 Пустое тело функции.
```

<a id="sym-1061276"></a>

## FCaptureState::GetDetailText

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 56 · prototype

```
FText FCaptureState::GetDetailText() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061268)

Комментарий исходника

```
Get any additional detailed text
```

<a id="sym-1061277"></a>

## FMovieSceneCaptureBase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 65 · prototype

```
FMovieSceneCaptureBase::DECLARE_MULTICAST_DELEGATE_OneParam(FCaptureStateStopped,bool)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FCaptureStateStopped,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1061278"></a>

## FMovieSceneCaptureBase::~FMovieSceneCaptureBase

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 67 · prototype

```
FMovieSceneCaptureBase::~FMovieSceneCaptureBase()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1061279"></a>

## FMovieSceneCaptureBase::OnCaptureStarted

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 68 · function

```
void FMovieSceneCaptureBase::OnCaptureStarted()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1061280"></a>

## FMovieSceneCaptureBase::OnCaptureFinished

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 69 · prototype

```
UE_API void FMovieSceneCaptureBase::OnCaptureFinished(bool bSuccess)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061257)

<a id="sym-1061281"></a>

## FMovieSceneCaptureBase::GetWorld

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 70 · function

```
UWorld * FMovieSceneCaptureBase::GetWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-1061282"></a>

## FMovieSceneCaptureBase::Start

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 71 · function

```
void FMovieSceneCaptureBase::Start()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1061283"></a>

## FMovieSceneCaptureBase::Cancel

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 72 · function

```
void FMovieSceneCaptureBase::Cancel()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1061284"></a>

## FMovieSceneCaptureBase::GetCaptureState

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 73 · function

```
FCaptureState FMovieSceneCaptureBase::GetCaptureState() const
```

Возвращает результат FCaptureState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FCaptureState()
```

<a id="sym-1061285"></a>

## FInEditorCapture::FInEditorCapture

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 95 · function

```
FInEditorCapture::FInEditorCapture(UMovieSceneCapture * InCaptureObject,const TFunction<void (bool)> & InOnFinishedCallback)
```

AST · строки 95–100

```
97 Записывает в CapturingFromWorld значение nullptr
98 Записывает в CaptureObject значение InCaptureObject
99 Записывает в OnFinishedCallback значение InOnFinishedCallback
```

<a id="sym-1061286"></a>

## FInEditorCapture::GetWorld

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 103 · function

```
UWorld * FInEditorCapture::GetWorld() const
```

AST · строки 103–107

```
106 Возвращает CapturingFromWorld
```

<a id="sym-1061287"></a>

## FInEditorCapture::OnCaptureStarted

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 108 · prototype

```
UE_API void FInEditorCapture::OnCaptureStarted()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061255)

<a id="sym-1061288"></a>

## FInEditorCapture::Start

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 109 · prototype

```
UE_API void FInEditorCapture::Start()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061248)

<a id="sym-1061289"></a>

## FInEditorCapture::Cancel

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 110 · prototype

```
UE_API void FInEditorCapture::Cancel()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061249)

<a id="sym-1061290"></a>

## FInEditorCapture::GetCaptureState

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 111 · prototype

```
UE_API FCaptureState FInEditorCapture::GetCaptureState() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061256)

<a id="sym-1061291"></a>

## FInEditorCapture::OverridePlaySettings

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 116 · prototype

```
UE_API void FInEditorCapture::OverridePlaySettings(class ULevelEditorPlaySettings * PlayInEditorSettings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061250)

Комментарий исходника

```
Overrides the Level Editor Play settings to specifically disable some things (such as audio playback)
```

<a id="sym-1061292"></a>

## FInEditorCapture::OnPIEViewportStarted

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 118 · prototype

```
UE_API void FInEditorCapture::OnPIEViewportStarted()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061251)

Комментарий исходника

```
Called when the PIE Viewport is created.
```

<a id="sym-1061293"></a>

## FInEditorCapture::Shutdown

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 120 · prototype

```
UE_API void FInEditorCapture::Shutdown()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061252)

Комментарий исходника

```
Shuts down the capture setup , called when PIE is closed by the user or the sequence finishes playing.
```

<a id="sym-1061294"></a>

## FInEditorCapture::OnEndPIE

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 122 · prototype

```
UE_API void FInEditorCapture::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061253)

Комментарий исходника

```
Called when the user closes the PIE instance window.
```

<a id="sym-1061295"></a>

## FInEditorCapture::OnLevelSequenceFinished

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 124 · prototype

```
UE_API void FInEditorCapture::OnLevelSequenceFinished()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061254)

Комментарий исходника

```
Called when the Sequence finishes playing to the end.
```

<a id="sym-1061296"></a>

## FNewProcessCapture::FNewProcessCapture

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 144 · function

```
FNewProcessCapture::FNewProcessCapture(UMovieSceneCapture * InCaptureObject,const FString & InMapNameToLoad,const TFunction<void (bool)> & InOnFinishedCallback)
```

AST · строки 144–151

```
146 Записывает в CaptureObject значение InCaptureObject
147 Записывает в MapNameToLoad значение InMapNameToLoad
148 Записывает в OnFinishedCallback значение InOnFinishedCallback
150 Записывает в SharedProcHandle значение nullptr
```

<a id="sym-1061297"></a>

## FNewProcessCapture::Start

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 154 · prototype

```
UE_API void FNewProcessCapture::Start()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061258)

Комментарий исходника

```
FMovieSceneCaptureBase
```

<a id="sym-1061298"></a>

## FNewProcessCapture::Cancel

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 155 · prototype

```
UE_API void FNewProcessCapture::Cancel()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061259)

<a id="sym-1061299"></a>

## FNewProcessCapture::OnCaptureStarted

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 156 · prototype

```
UE_API void FNewProcessCapture::OnCaptureStarted()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061260)

<a id="sym-1061300"></a>

## FNewProcessCapture::GetCaptureState

Source/Editor/MovieSceneCaptureDialog/Public/MovieSceneCaptureDialogModule.h, строка 157 · prototype

```
UE_API FCaptureState FNewProcessCapture::GetCaptureState() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061261)

<a id="sym-1061301"></a>

## FMovieSceneTimeController_FrameStep::FMovieSceneTimeController_FrameStep

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 36 · function

```
FMovieSceneTimeController_FrameStep::FMovieSceneTimeController_FrameStep()
```

AST · строки 36–38

```
37 Инициализирует — : StartTimeOffset(0)
38 Пустое тело функции.
```

<a id="sym-1061302"></a>

## FMovieSceneTimeController_FrameStep::OnTick

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 40 · function

```
void FMovieSceneTimeController_FrameStep::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-1061303"></a>

## FMovieSceneTimeController_FrameStep::OnStartPlaying

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 43 · function

```
void FMovieSceneTimeController_FrameStep::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 43–47

```
45 Записывает в DeltaTime значение FFrameTime(0)
46 Записывает в StartTimeOffset значение FFrameTime(0)
```

<a id="sym-1061304"></a>

## FMovieSceneTimeController_FrameStep::OnRequestCurrentTime

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 49 · function

```
FFrameTime FMovieSceneTimeController_FrameStep::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 49–75

```
51 Объявляет — TOptional<FQualifiedFrameTime> StartTimeIfPlaying = GetPlaybackStartTime();
52 Если (!StartTimeIfPlaying.IsSet())
54   Вызывает UE_LOGF(LogMovieSceneCapture, VeryVerbose, "FMovieSceneTimeController_FrameStep::OnRequestCurrentTime = Paused at frame %d subframe %f", InCurrentTime.Time.FrameNumber.Value, InCurrentTime.Time.GetSubFrame())
55   Возвращает InCurrentTime.Time
57 Иначе
60   Если (InPlayRate == 1.f)
62     Обновляет StartTimeOffset операцией += с DeltaTime
64   Иначе
66     Обновляет StartTimeOffset операцией += с DeltaTime * InPlayRate
69   Записывает в DeltaTime значение FFrameTime(0)
71   Объявляет — FFrameTime NewTime = StartTimeIfPlaying->ConvertTo(InCurrentTime.Rate) + StartTimeOffset;
72   Вызывает UE_LOGF(LogMovieSceneCapture, VeryVerbose, "FMovieSceneTimeController_FrameStep::OnRequestCurrentTime = Playing at frame %d subframe %f", NewTime.FrameNumber.Value, NewTime.GetSubFrame())
73   Возвращает NewTime
```

<a id="sym-1061305"></a>

## GetMovieScene

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 81 · function

```
UMovieScene * GetMovieScene(TWeakObjectPtr<ALevelSequenceActor> LevelSequenceActor)
```

AST · строки 81–96

```
83 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
84 Если (!Actor)
86   Возвращает nullptr
89 Объявляет — ULevelSequence* LevelSequence = Actor->GetSequence();
90 Если (!LevelSequence)
92   Возвращает nullptr
95 Возвращает LevelSequence->GetMovieScene()
```

<a id="sym-1061306"></a>

## GetCinematicShotTrack

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 98 · function

```
UMovieSceneCinematicShotTrack * GetCinematicShotTrack(TWeakObjectPtr<ALevelSequenceActor> LevelSequenceActor)
```

AST · строки 98–107

```
100 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
101 Если (!MovieScene)
103   Возвращает nullptr
106 Возвращает MovieScene->FindTrack<UMovieSceneCinematicShotTrack>()
```

<a id="sym-1061307"></a>

## FindMotionVectorSimulation

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 109 · function

```
UMovieSceneMotionVectorSimulationSystem * FindMotionVectorSimulation(ALevelSequenceActor * LevelSequenceActor)
```

AST · строки 109–112

```
111 Возвращает static_cast<IMovieScenePlayer*>(LevelSequenceActor->GetSequencePlayer())->GetEvaluationTemplate().GetEntitySystemLinker()->FindSystem<UMovieSceneMotionVectorSimulationSystem>()
```

<a id="sym-1061308"></a>

## UAutomatedLevelSequenceCapture::UAutomatedLevelSequenceCapture

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 114 · function

```
UAutomatedLevelSequenceCapture::UAutomatedLevelSequenceCapture(const FObjectInitializer & Init)
```

AST · строки 114–141

```
115 Инициализирует — : Super(Init)
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA == 0
118   Если (!HasAnyFlags(RF_ClassDefaultObject))
120     Вызывает checkf(false, TEXT("Automated level sequence captures can only be used in editor builds."))
122   Ветка препроцессора — #else
123     Записывает в bUseCustomStartFrame значение false
124     Записывает в CustomStartFrame значение 0
125     Записывает в bUseCustomEndFrame значение false
126     Записывает в CustomEndFrame значение 1
127     Записывает в WarmUpFrameCount значение 0
128     Записывает в DelayBeforeWarmUp значение 0.0f
129     Записывает в DelayBeforeShotWarmUp значение 0.0f
130     Записывает в DelayEveryFrame значение 0.0f
131     Записывает в bWriteEditDecisionList значение true
132     Записывает в bWriteFinalCutProXML значение true
134     Записывает в RemainingWarmUpFrames значение 0
136     Записывает в NumShots значение 0
137     Записывает в ShotIndex значение -1
139     Записывает в BurnInOptions значение Init.CreateDefaultSubobject<ULevelSequenceBurnInOptions>(this, MovieSceneCaptureUIName)
```

<a id="sym-1061309"></a>

## UAutomatedLevelSequenceCapture::AddFormatMappings

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 144 · function

```
void UAutomatedLevelSequenceCapture::AddFormatMappings(TMap<FString,FStringFormatArg> & OutFormatMappings,const FFrameMetrics & FrameMetrics) const
```

AST · строки 144–159

```
146 Вызывает OutFormatMappings.Add(TEXT("sequence"), CachedState.RootName)
148 Вызывает OutFormatMappings.Add(TEXT("shot"), CachedState.CurrentShotName)
149 Вызывает OutFormatMappings.Add(TEXT("shot_frame"), FString::Printf(TEXT("%0*d"), Settings.ZeroPadFrameNumbers, CachedState.CurrentShotLocalTime.Time.FrameNumber.Value))
151 Если (CachedState.CameraComponent.IsValid())
153   Объявляет — AActor* OuterActor = Cast<AActor>(CachedState.CameraComponent.Get()->GetOuter());
154   Если (OuterActor)
156     Вызывает OutFormatMappings.Add(TEXT("camera"), OuterActor->GetActorLabel())
```

<a id="sym-1061310"></a>

## UAutomatedLevelSequenceCapture::Initialize

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 161 · function

```
void UAutomatedLevelSequenceCapture::Initialize(TSharedPtr<FSceneViewport> InViewport,int32 PIEInstance)
```

AST · строки 161–385

```
163 Записывает в TimeController значение MakeShared<FMovieSceneTimeController_FrameStep>()
164 Записывает в Viewport значение InViewport
167 Вызывает Super::Initialize(InViewport)
171 Объявляет — FString LevelSequenceAssetPath;
172 Если (FParse::Value(FCommandLine::Get(), TEXT("-LevelSequence="), LevelSequenceAssetPath))
174   Вызывает LevelSequenceAsset.SetPath(LevelSequenceAssetPath)
177 Объявляет — FString ShotNameOverride;
178 Если (FParse::Value(FCommandLine::Get(), TEXT("-Shot="), ShotNameOverride))
180   Записывает в ShotName значение ShotNameOverride
183 Объявляет — int32 StartFrameOverride;
184 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieStartFrame=" ), StartFrameOverride ) )
186   Записывает в bUseCustomStartFrame значение true
187   Записывает в CustomStartFrame значение StartFrameOverride
190 Объявляет — int32 EndFrameOverride;
191 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieEndFrame=" ), EndFrameOverride ) )
193   Записывает в bUseCustomEndFrame значение true
194   Записывает в CustomEndFrame значение EndFrameOverride
197 Объявляет — int32 WarmUpFrameCountOverride;
198 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieWarmUpFrames=" ), WarmUpFrameCountOverride ) )
200   Записывает в WarmUpFrameCount значение WarmUpFrameCountOverride
203 Объявляет — float DelayBeforeWarmUpOverride;
204 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieDelayBeforeWarmUp=" ), DelayBeforeWarmUpOverride ) )
206   Записывает в DelayBeforeWarmUp значение DelayBeforeWarmUpOverride
209 Объявляет — float DelayBeforeShotWarmUpOverride;
210 Если ( FParse::Value( FCommandLine::Get(), TEXT( "-MovieDelayBeforeShotWarmUp=" ), DelayBeforeShotWarmUpOverride ) )
212   Записывает в DelayBeforeShotWarmUp значение DelayBeforeShotWarmUpOverride
215 Объявляет — float DelayEveryFrameOverride;
216 Если (FParse::Value(FCommandLine::Get(), TEXT("-MovieDelayEveryFrame="), DelayEveryFrameOverride))
218   Записывает в DelayEveryFrame значение DelayEveryFrameOverride
221 Объявляет — bool bWriteEditDecisionListOverride;
222 Если (FParse::Bool(FCommandLine::Get(), TEXT("-WriteEditDecisionList="), bWriteEditDecisionListOverride))
224   Записывает в bWriteEditDecisionList значение bWriteEditDecisionListOverride
227 Объявляет — bool bWriteFinalCutProXMLOverride;
228 Если (FParse::Bool(FCommandLine::Get(), TEXT("-WriteFinalCutProXML="), bWriteFinalCutProXMLOverride))
230   Записывает в bWriteFinalCutProXML значение bWriteFinalCutProXMLOverride
234 Если (Settings.bUsePathTracer)
236   Объявляет — float PathTracerSamplePerPixel = float(Settings.FrameRate.AsSeconds(Settings.PathTracerSamplePerPixel));
238   Если (DelayEveryFrame != PathTracerSamplePerPixel)
240     Вызывает UE_LOGF(LogMovieSceneCapture, Log, "Delay every frame overridden by path tracer sample per pixel: %f", PathTracerSamplePerPixel)
242     Записывает в DelayEveryFrame значение PathTracerSamplePerPixel
246 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
249 Если ( Actor == nullptr )
251   Если ( LevelSequenceAsset.IsValid() )
253     Объявляет — ULevelSequence* Asset = Cast<ULevelSequence>( LevelSequenceAsset.TryLoad() );
254     Если ( Asset != nullptr )
256       Цикл — for( auto It = TActorIterator<ALevelSequenceActor>( InViewport->GetClient()->GetWorld() ); It; ++It )
258         Если ( It->GetSequence() == Asset )
261           Записывает в Actor значение *It
262           Записывает в this->LevelSequenceActor значение Actor
264           Выходит из ближайшего цикла или switch — break;
271 Если (!Actor)
273   Объявляет — ULevelSequence* Asset = Cast<ULevelSequence>(LevelSequenceAsset.TryLoad());
274   Если (Asset)
277     Записывает в Actor значение InViewport->GetClient()->GetWorld()->SpawnActor<ALevelSequenceActor>()
278     Вызывает Actor->SetSequence(Asset)
280     Записывает в LevelSequenceActor значение Actor
282   Иначе
288 Если (Actor && !ShotName.IsEmpty())
290   Объявляет — UMovieScene* MovieScene = GetMovieScene(Actor);
292   Объявляет — UMovieSceneCinematicShotTrack* CinematicShotTrack = GetCinematicShotTrack(Actor);
294   Если (CinematicShotTrack && MovieScene)
296     Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
297     Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
299     Объявляет — UMovieSceneCinematicShotSection* CinematicShotSection = nullptr;
300     Перебор — for (UMovieSceneSection* Section : CinematicShotTrack->GetAllSections())
302       Если (UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(Section))
304         Если (ShotSection->GetShotDisplayName() == ShotName)
306           Записывает в CinematicShotSection значение ShotSection
307           Выходит из ближайшего цикла или switch — break;
312     Если (CinematicShotSection)
314       Записывает в bUseCustomStartFrame значение true
315       Записывает в bUseCustomEndFrame значение true
317       Объявляет — FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(CinematicShotSection->GetRange());
318       Объявляет — FFrameNumber EndFrame = UE::MovieScene::DiscreteExclusiveUpper(CinematicShotSection->GetRange());
320       Записывает в CustomStartFrame значение FFrameRate::TransformTime(StartFrame, TickResolution, DisplayRate).CeilToFrame()
321       Записывает в CustomEndFrame значение FFrameRate::TransformTime(EndFrame, TickResolution, DisplayRate).CeilToFrame()
323       Вызывает UE_LOGF(LogMovieSceneCapture, Log, "Found shot '%ls' to capture. Setting custom start and end frames to %d and %d.", *ShotName, CustomStartFrame.Value, CustomEndFrame.Value)
325     Иначе
327       Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Could not find named shot '%ls' to capture", *ShotName)
332 Вызывает ExportEDL()
333 Вызывает ExportFCPXML()
335 Если (Actor)
338   Записывает в Actor->PlaybackSettings.LoopCount.Value значение 0
339   Вызывает Actor->GetSequencePlayer()->SetTimeController(TimeController)
340   Записывает в Actor->PlaybackSettings.bPauseAtEnd значение true
341   Записывает в Actor->PlaybackSettings.bAutoPlay значение false
343   Если (BurnInOptions)
345     Записывает в Actor->BurnInOptions значение BurnInOptions
347     Объявляет — bool bUseBurnIn = false;
348     Если ( FParse::Bool( FCommandLine::Get(), TEXT( "-UseBurnIn=" ), bUseBurnIn ) )
350       Записывает в Actor->BurnInOptions->bUseBurnIn значение bUseBurnIn
355   Если ( Actor->GetSequencePlayer() != nullptr )
357     Если (Actor->GetSequencePlayer()->IsPlaying())
359       Вызывает Actor->GetSequencePlayer()->Stop()
361     Вызывает Actor->InitializePlayer()
364   Если (InitializeShots())
366     Объявляет — FFrameNumber StartTime, EndTime;
367     Вызывает SetupShot(StartTime, EndTime)
369   Вызывает Actor->RefreshBurnIn()
371 Иначе
373   Вызывает UE_LOGF(LogMovieSceneCapture, Error, "Could not find or create a Level Sequence Actor for this capture. Capturing will fail.")
376 Записывает в CaptureState значение ELevelSequenceCaptureState::Setup
377 Записывает в CaptureStrategy значение MakeShareable(new FFixedTimeStepCaptureStrategy(Settings.GetFrameRate()))
378 Вызывает CaptureStrategy->OnInitialize()
382 Записывает в CachedWarmUpFrameCount значение WarmUpFrameCount
383 Записывает в CachedDelayBeforeWarmUp значение DelayBeforeWarmUp
384 Записывает в CachedDelayBeforeShotWarmUp значение DelayBeforeShotWarmUp
```

<a id="sym-1061311"></a>

## UAutomatedLevelSequenceCapture::InitializeShots

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 387 · function

```
bool UAutomatedLevelSequenceCapture::InitializeShots()
```

AST · строки 387–446

```
389 Записывает в NumShots значение 0
390 Записывает в ShotIndex значение -1
391 Вызывает CachedShotStates.Empty()
393 Если (Settings.HandleFrames <= 0)
395   Возвращает false
398 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
399 Если (!MovieScene)
401   Возвращает false
404 Объявляет — UMovieSceneCinematicShotTrack* CinematicShotTrack = GetCinematicShotTrack(LevelSequenceActor);
405 Если (!CinematicShotTrack)
407   Возвращает false
410 Записывает в NumShots значение CinematicShotTrack->GetAllSections().Num()
411 Записывает в ShotIndex значение 0
412 Записывает в CachedPlaybackRange значение MovieScene->GetPlaybackRange()
415 Объявляет — FFrameNumber HandleFramesResolutionSpace = ConvertFrameTime(Settings.HandleFrames, Settings.GetFrameRate(), MovieScene->GetTickResolution()).FloorToFrame();
417 Вызывает CinematicShotTrack->SortSections()
419 Цикл — for (int32 SectionIndex = 0; SectionIndex < CinematicShotTrack->GetAllSections().Num(); ++SectionIndex)
421   Объявляет — UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(CinematicShotTrack->GetAllSections()[SectionIndex]);
422   Объявляет — UMovieScene* ShotMovieScene = ShotSection->GetSequence() ? ShotSection->GetSequence()->GetMovieScene() : nullptr;
424   Если (ShotMovieScene != nullptr)
427     Объявляет — const float OuterToInnerRateDilation = (MovieScene->GetTickResolution() == ShotMovieScene->GetTickResolution()) ? 1.f : (ShotMovieScene->GetTickResolution() / MovieScene->GetTickResolution()).AsDecimal();
429     Объявляет — const float OuterToInnerScale = OuterToInnerRateDilation;
431     Вызывает CachedShotStates.Add(FCinematicShotCache(ShotSection->IsActive(), ShotSection->IsLocked(), ShotSection->GetRange(), ShotMovieScene ? ShotMovieScene->GetPlaybackRange() : TRange<FFrameNumber>::Empty()))
433     Если (ShotMovieScene)
435       Объявляет — TRange<FFrameNumber> NewPlaybackRange = UE::MovieScene::ExpandRange(ShotMovieScene->GetPlaybackRange(), FFrameNumber(FMath::FloorToInt(HandleFramesResolutionSpace.Value * OuterToInnerScale)));
436       Вызывает ShotMovieScene->SetPlaybackRange(NewPlaybackRange, false)
439     Вызывает ShotSection->SetIsLocked(false)
440     Вызывает ShotSection->SetIsActive(false)
442     Вызывает ShotSection->SetRange(UE::MovieScene::ExpandRange(ShotSection->GetRange(), HandleFramesResolutionSpace))
445 Возвращает NumShots > 0
```

<a id="sym-1061312"></a>

## UAutomatedLevelSequenceCapture::RestoreShots

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 448 · function

```
void UAutomatedLevelSequenceCapture::RestoreShots()
```

AST · строки 448–481

```
450 Если (Settings.HandleFrames <= 0)
452   Завершает вызов без значения
455 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
456 Если (!MovieScene)
458   Завершает вызов без значения
461 Объявляет — UMovieSceneCinematicShotTrack* CinematicShotTrack = GetCinematicShotTrack(LevelSequenceActor);
462 Если (!CinematicShotTrack)
464   Завершает вызов без значения
467 Вызывает MovieScene->SetPlaybackRange(CachedPlaybackRange, false)
469 Цикл — for (int32 SectionIndex = 0; SectionIndex < CinematicShotTrack->GetAllSections().Num(); ++SectionIndex)
471   Объявляет — UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(CinematicShotTrack->GetAllSections()[SectionIndex]);
472   Объявляет — UMovieScene* ShotMovieScene = ShotSection->GetSequence() ? ShotSection->GetSequence()->GetMovieScene() : nullptr;
473   Если (ShotMovieScene)
475     Вызывает ShotMovieScene->SetPlaybackRange(CachedShotStates[SectionIndex].MovieSceneRange, false)
477   Вызывает ShotSection->SetIsActive(CachedShotStates[SectionIndex].bActive)
478   Вызывает ShotSection->SetRange(CachedShotStates[SectionIndex].ShotRange)
479   Вызывает ShotSection->SetIsLocked(CachedShotStates[SectionIndex].bLocked)
```

<a id="sym-1061313"></a>

## UAutomatedLevelSequenceCapture::SetupShot

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 483 · function

```
bool UAutomatedLevelSequenceCapture::SetupShot(FFrameNumber & StartTime,FFrameNumber & EndTime)
```

AST · строки 483–545

```
485 Если (Settings.HandleFrames <= 0)
487   Возвращает false
490 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
491 Если (!MovieScene)
493   Возвращает false
496 Объявляет — UMovieSceneCinematicShotTrack* CinematicShotTrack = GetCinematicShotTrack(LevelSequenceActor);
497 Если (!CinematicShotTrack)
499   Возвращает false
502 Если (ShotIndex > CinematicShotTrack->GetAllSections().Num()-1)
504   Возвращает false
508 Цикл — for (; ShotIndex < CinematicShotTrack->GetAllSections().Num(); )
510   Если (CachedShotStates[ShotIndex].bActive)
512     Выходит из ближайшего цикла или switch — break;
515   Операция — ++ShotIndex
519 Цикл — for (int32 SectionIndex = 0; SectionIndex < CinematicShotTrack->GetAllSections().Num(); ++SectionIndex)
521   Объявляет — UMovieSceneSection* ShotSection = CinematicShotTrack->GetAllSections()[SectionIndex];
523   Вызывает ShotSection->SetIsActive(SectionIndex == ShotIndex)
524   Вызывает ShotSection->MarkAsChanged()
526   Если (SectionIndex == ShotIndex)
531     Объявляет — FFrameNumber HandleFramesResolutionSpace = ConvertFrameTime(Settings.HandleFrames, Settings.GetFrameRate(), MovieScene->GetTickResolution()).FloorToFrame();
532     Объявляет — TRange<FFrameNumber> ExtendedCachedPlaybackRange = UE::MovieScene::ExpandRange(CachedPlaybackRange, HandleFramesResolutionSpace);
534     Объявляет — TRange<FFrameNumber> TotalRange = TRange<FFrameNumber>::Intersection(ShotSection->GetRange(), ExtendedCachedPlaybackRange);
536     Записывает в StartTime значение TotalRange.IsEmpty() ? FFrameNumber(0) : UE::MovieScene::DiscreteInclusiveLower(TotalRange)
537     Записывает в EndTime значение TotalRange.IsEmpty() ? FFrameNumber(0) : UE::MovieScene::DiscreteExclusiveUpper(TotalRange)
539     Вызывает MovieScene->SetPlaybackRange(StartTime, (EndTime - StartTime).Value, false)
540     Вызывает MovieScene->MarkAsChanged()
544 Возвращает true
```

<a id="sym-1061314"></a>

## UAutomatedLevelSequenceCapture::SetupFrameRange

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 547 · function

```
void UAutomatedLevelSequenceCapture::SetupFrameRange()
```

AST · строки 547–618

```
549 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
550 Если ( Actor )
552   Объявляет — ULevelSequence* LevelSequence = Actor->GetSequence();
553   Если ( LevelSequence != nullptr )
555     Объявляет — UMovieScene* MovieScene = LevelSequence->GetMovieScene();
556     Если ( MovieScene != nullptr )
558       Объявляет — FFrameRate SourceFrameRate = MovieScene->GetTickResolution();
559       Объявляет — TRange<FFrameNumber> SequenceRange = MovieScene->GetPlaybackRange();
561       Объявляет — FFrameNumber PlaybackStartFrame = ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(SequenceRange), SourceFrameRate, Settings.GetFrameRate()).CeilToFrame();
562       Объявляет — FFrameNumber PlaybackEndFrame = ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(SequenceRange), SourceFrameRate, Settings.GetFrameRate()).CeilToFrame();
564       Если ( bUseCustomStartFrame )
566         Записывает в PlaybackStartFrame значение CustomStartFrame
569       Если ( !Settings.bUseRelativeFrameNumbers )
574         Записывает в this->FrameNumberOffset значение PlaybackStartFrame.Value
577       Если ( bUseCustomEndFrame )
579         Записывает в PlaybackEndFrame значение CustomEndFrame
590       Если (bIsAudioCapturePass)
592         Записывает в WarmUpFrameCount значение 0
593         Записывает в DelayBeforeWarmUp значение 0.f
594         Записывает в DelayBeforeShotWarmUp значение 0.f
597       Записывает в RemainingWarmUpFrames значение FMath::Max( WarmUpFrameCount, 0 )
598       Если ( RemainingWarmUpFrames > 0 )
601         Обновляет PlaybackStartFrame операцией -= с RemainingWarmUpFrames
604       Если (UMovieSceneMotionVectorSimulationSystem* MotionVectorSim = FindMotionVectorSimulation(Actor))
606         Вызывает MotionVectorSim->PreserveSimulatedMotion(true)
610       Вызывает Actor->GetSequencePlayer()->SetFrameRate(Settings.GetFrameRate())
611       Вызывает Actor->GetSequencePlayer()->SetFrameRange(PlaybackStartFrame.Value, (PlaybackEndFrame - PlaybackStartFrame).Value)
612       Вызывает Actor->GetSequencePlayer()->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(FFrameTime(PlaybackStartFrame), EUpdatePositionMethod::Jump))
614       Вызывает Actor->GetSequencePlayer()->SetSnapshotOffsetFrames(WarmUpFrameCount)
```

<a id="sym-1061315"></a>

## UAutomatedLevelSequenceCapture::EnableCinematicMode

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 620 · function

```
void UAutomatedLevelSequenceCapture::EnableCinematicMode()
```

AST · строки 620–645

```
622 Если (!GetSettings().bCinematicMode)
624   Завершает вызов без значения
628 Объявляет — bool bNeedsCinematicMode = !GetSettings().bAllowMovement || !GetSettings().bAllowTurning || !GetSettings().bShowPlayer || !GetSettings().bShowHUD;
629 Если (!bNeedsCinematicMode)
631   Завершает вызов без значения
634 Если (Viewport.IsValid())
636   Цикл — for (FConstPlayerControllerIterator Iterator = Viewport.Pin()->GetClient()->GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
638     Объявляет — APlayerController* PC = Iterator->Get();
639     Если (PC && PC->IsLocalController())
641       Вызывает PC->SetCinematicMode(true, !GetSettings().bShowPlayer, !GetSettings().bShowHUD, !GetSettings().bAllowMovement, !GetSettings().bAllowTurning)
```

<a id="sym-1061316"></a>

## UAutomatedLevelSequenceCapture::OnTick

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 647 · function

```
void UAutomatedLevelSequenceCapture::OnTick(float DeltaSeconds)
```

AST · строки 647–799

```
649 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
651 Если (!Actor || !Actor->GetSequencePlayer())
653   Завершает вызов без значения
659 Если (Actor->GetWorld())
661   Вызывает Actor->GetWorld()->BlockTillLevelStreamingCompleted()
664 Если (GShaderCompilingManager && GShaderCompilingManager->GetNumRemainingJobs() > 0)
666   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Waiting for %d shaders to finish compiling...", GFrameCounter, GShaderCompilingManager->GetNumRemainingJobs())
667   Вызывает GShaderCompilingManager->FinishAllCompilation()
668   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Done waiting for shaders to finish.", GFrameCounter)
671 Если (GDistanceFieldAsyncQueue && GDistanceFieldAsyncQueue->GetNumOutstandingTasks() > 0)
673   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Waiting for %d Mesh Distance Fields to finish building...", GFrameCounter, GDistanceFieldAsyncQueue->GetNumOutstandingTasks())
674   Вызывает GDistanceFieldAsyncQueue->BlockUntilAllBuildsComplete()
675   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Done waiting for Mesh Distance Fields to build.", GFrameCounter)
678 Если (GCardRepresentationAsyncQueue && GCardRepresentationAsyncQueue->GetNumOutstandingTasks() > 0)
680   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Waiting for %d Mesh Cards to finish building...", GFrameCounter, GCardRepresentationAsyncQueue->GetNumOutstandingTasks())
681   Вызывает GCardRepresentationAsyncQueue->BlockUntilAllBuildsComplete()
682   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "[%lld] Done waiting for Mesh Cards to build.", GFrameCounter)
686 Если (CaptureState == ELevelSequenceCaptureState::Setup)
688   Вызывает SetupFrameRange()
690   Вызывает EnableCinematicMode()
693   Если (!bIsAudioCapturePass)
695     Записывает в OnPlayerUpdatedBinding значение Actor->GetSequencePlayer()->OnSequenceUpdated().AddUObject( this, &UAutomatedLevelSequenceCapture::SequenceUpdated )
698   Вызывает StartWarmup()
700   Если (DelayBeforeWarmUp + DelayBeforeShotWarmUp + DelayEveryFrame > 0)
702     Записывает в CaptureState значение ELevelSequenceCaptureState::DelayBeforeWarmUp
704     Вызывает Actor->GetWorld()->GetTimerManager().SetTimer(DelayTimer, FTimerDelegate::CreateUObject(this, &UAutomatedLevelSequenceCapture::DelayBeforeWarmupFinished), DelayBeforeWarmUp + DelayBeforeShotWarmUp + DelayEveryFrame, false)
706   Иначе
708     Вызывает DelayBeforeWarmupFinished()
714 Если ( CaptureState == ELevelSequenceCaptureState::DelayBeforeWarmUp )
718 Иначе
718   Если ( CaptureState == ELevelSequenceCaptureState::ReadyToWarmUp )
720     Вызывает Actor->GetSequencePlayer()->Play()
722     Записывает в CaptureState значение ELevelSequenceCaptureState::WarmingUp
726 Если ( CaptureState == ELevelSequenceCaptureState::WarmingUp)
730   Если (RemainingWarmUpFrames-- == 0)
733     Записывает в CaptureState значение ELevelSequenceCaptureState::FinishedWarmUp
734     Вызывает UpdateFrameState()
735     Вызывает StartCapture()
737   Иначе
740     Записывает в TimeController->DeltaTime значение FFrameTime(1)
744 Если ( bCapturing && !Actor->GetSequencePlayer()->IsPlaying() && CaptureState != ELevelSequenceCaptureState::Paused )
746   Операция — ++ShotIndex
748   Объявляет — FFrameNumber StartTime, EndTime;
749   Если (SetupShot(StartTime, EndTime))
751     Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
753     Объявляет — FFrameNumber StartTimePlayRateSpace = ConvertFrameTime(StartTime, MovieScene->GetTickResolution(), Settings.GetFrameRate()).CeilToFrame();
754     Объявляет — FFrameNumber EndTimePlayRateSpace = ConvertFrameTime(EndTime, MovieScene->GetTickResolution(), Settings.GetFrameRate()).CeilToFrame();
756     Вызывает Actor->GetSequencePlayer()->SetFrameRange(StartTimePlayRateSpace.Value, (EndTimePlayRateSpace - StartTimePlayRateSpace).Value)
757     Вызывает Actor->GetSequencePlayer()->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(FFrameTime(StartTimePlayRateSpace), EUpdatePositionMethod::Jump))
758     Вызывает Actor->GetSequencePlayer()->Play()
763     Записывает в OnPlayerUpdatedBinding значение Actor->GetSequencePlayer()->OnSequenceUpdated().AddUObject(this, &UAutomatedLevelSequenceCapture::SequenceUpdated)
765     Записывает в CaptureState значение ELevelSequenceCaptureState::FinishedWarmUp
766     Вызывает UpdateFrameState()
768   Иначе
773     Если (IsAudioPassIfNeeded() && CaptureState != ELevelSequenceCaptureState::Setup)
776       Вызывает Actor->GetSequencePlayer()->OnSequenceUpdated().Remove( OnPlayerUpdatedBinding )
777       Вызывает FinalizeWhenReady()
780       Записывает в WarmUpFrameCount значение CachedWarmUpFrameCount
781       Записывает в DelayBeforeWarmUp значение CachedDelayBeforeWarmUp
782       Записывает в DelayBeforeShotWarmUp значение CachedDelayBeforeShotWarmUp
784     Иначе
788       Вызывает Actor->GetSequencePlayer()->SetTimeController(MakeShared<FMovieSceneTimeController_PlatformClock>())
789       Записывает в CaptureState значение ELevelSequenceCaptureState::Setup
794       Записывает в bIsAudioCapturePass значение true
795       Записывает в bCapturing значение false
```

<a id="sym-1061317"></a>

## UAutomatedLevelSequenceCapture::DelayBeforeWarmupFinished

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 801 · function

```
void UAutomatedLevelSequenceCapture::DelayBeforeWarmupFinished()
```

Выполняет присваивание CaptureState из ELevelSequenceCaptureState::ReadyToWarmUp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 801–806

```
805 Записывает в CaptureState значение ELevelSequenceCaptureState::ReadyToWarmUp
```

<a id="sym-1061318"></a>

## UAutomatedLevelSequenceCapture::PauseFinished

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 808 · function

```
void UAutomatedLevelSequenceCapture::PauseFinished()
```

AST · строки 808–823

```
810 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
811 Вызывает Actor->GetSequencePlayer()->Play()
813 Записывает в CaptureState значение ELevelSequenceCaptureState::FinishedWarmUp
815 Если (bIsAudioCapturePass)
817   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "WarmUp pause finished. Resuming the capture of audio.")
819 Иначе
821   Вызывает UE_LOGF(LogMovieSceneCapture, Log, "WarmUp pause finished. Resuming the capture of images.")
```

<a id="sym-1061319"></a>

## UAutomatedLevelSequenceCapture::SequenceUpdated

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 825 · function

```
void UAutomatedLevelSequenceCapture::SequenceUpdated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

AST · строки 825–927

```
827 Если (bCapturing)
829   Объявляет — FLevelSequencePlayerSnapshot PreviousState = CachedState;
831   Вызывает UpdateFrameState()
833   Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
834   Если (Actor && Actor->GetSequencePlayer())
837     Объявляет — const bool bHasMultipleShots = PreviousState.CurrentShotName != PreviousState.RootName;
838     Объявляет — const bool bNewShot = bHasMultipleShots && PreviousState.ShotID != CachedState.ShotID;
839     Объявляет — const bool bNewFrame = PreviousTime != CurrentTime;
841     Объявляет — const bool bDelayingBeforeShotWarmUp = (bNewShot && DelayBeforeShotWarmUp > 0);
842     Объявляет — const bool bDelayingEveryFrame = (bNewFrame && DelayEveryFrame > 0);
844     Если (Actor->GetSequencePlayer()->IsPlaying() && ( bDelayingBeforeShotWarmUp || bDelayingEveryFrame ))
846       Если (bIsAudioCapturePass)
848         Вызывает UE_LOGF(LogMovieSceneCapture, Log, "Entering WarmUp pause, pausing audio capture.")
849         Если (AudioCaptureProtocol)
851           Вызывает AudioCaptureProtocol->WarmUp()
854       Иначе
856         Вызывает UE_LOGF(LogMovieSceneCapture, Log, "Entering WarmUp pause, pausing image capture.")
857         Если (ImageCaptureProtocol)
859           Вызывает ImageCaptureProtocol->WarmUp()
863       Записывает в CaptureState значение ELevelSequenceCaptureState::Paused
865       Если (UMovieSceneMotionVectorSimulationSystem* MotionVectorSim = FindMotionVectorSimulation(Actor))
867         Вызывает MotionVectorSim->PreserveSimulatedMotion(true)
870       Вызывает Actor->GetWorld()->GetTimerManager().SetTimer(DelayTimer, FTimerDelegate::CreateUObject(this, &UAutomatedLevelSequenceCapture::PauseFinished), DelayBeforeShotWarmUp + DelayEveryFrame, false)
871       Вызывает Actor->GetSequencePlayer()->Pause()
873     Иначе
873       Если (CaptureState == ELevelSequenceCaptureState::FinishedWarmUp)
876         Если (UMovieSceneMotionVectorSimulationSystem* MotionVectorSim = FindMotionVectorSimulation(Actor))
878           Вызывает MotionVectorSim->PreserveSimulatedMotion(false)
884         Если (bIsAudioCapturePass)
886           Если (AudioCaptureProtocol)
888             Вызывает AudioCaptureProtocol->StartCapture()
891         Иначе
893           Если (ImageCaptureProtocol)
895             Вызывает ImageCaptureProtocol->StartCapture()
899         Объявляет — bool bOnLastFrame = (CurrentTime.FrameNumber >= Actor->GetSequencePlayer()->GetStartTime().Time.FrameNumber + Actor->GetSequencePlayer()->GetFrameDuration() - 1);
900         Объявляет — bool bLastShot = NumShots == 0 ? true : ShotIndex == NumShots - 1;
902         Вызывает CaptureThisFrame((CurrentTime - PreviousTime) / Settings.GetFrameRate())
903         Записывает в CachedMetrics.PreviousFrame значение CurrentTime.FrameNumber.Value
912         Если (bOnLastFrame)
914           Если (bLastShot && IsAudioPassIfNeeded())
916             Вызывает FinalizeWhenReady()
918           Вызывает Actor->GetSequencePlayer()->OnSequenceUpdated().Remove(OnPlayerUpdatedBinding)
923         Записывает в TimeController->DeltaTime значение FFrameTime(1)
```

<a id="sym-1061320"></a>

## UAutomatedLevelSequenceCapture::UpdateFrameState

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 929 · function

```
void UAutomatedLevelSequenceCapture::UpdateFrameState()
```

AST · строки 929–937

```
931 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
933 Если (Actor && Actor->GetSequencePlayer())
935   Вызывает Actor->GetSequencePlayer()->TakeFrameSnapshot(CachedState)
```

<a id="sym-1061321"></a>

## UAutomatedLevelSequenceCapture::LoadFromConfig

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 939 · function

```
void UAutomatedLevelSequenceCapture::LoadFromConfig()
```

AST · строки 939–949

```
941 Вызывает UMovieSceneCapture::LoadFromConfig()
943 Вызывает BurnInOptions->LoadConfig()
944 Вызывает BurnInOptions->ResetSettings()
945 Если (BurnInOptions->Settings)
947   Вызывает BurnInOptions->Settings->LoadConfig()
```

<a id="sym-1061322"></a>

## UAutomatedLevelSequenceCapture::SaveToConfig

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 951 · function

```
void UAutomatedLevelSequenceCapture::SaveToConfig()
```

AST · строки 951–969

```
953 Объявляет — FFrameNumber CurrentStartFrame = CustomStartFrame;
954 Объявляет — FFrameNumber CurrentEndFrame = CustomEndFrame;
955 Объявляет — bool bRestoreFrameOverrides = RestoreFrameOverrides();
957 Вызывает BurnInOptions->SaveConfig()
958 Если (BurnInOptions->Settings)
960   Вызывает BurnInOptions->Settings->SaveConfig()
963 Вызывает UMovieSceneCapture::SaveToConfig()
965 Если (bRestoreFrameOverrides)
967   Вызывает SetFrameOverrides(CurrentStartFrame, CurrentEndFrame)
```

<a id="sym-1061323"></a>

## UAutomatedLevelSequenceCapture::Close

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 971 · function

```
void UAutomatedLevelSequenceCapture::Close()
```

AST · строки 971–976

```
973 Вызывает Super::Close()
974 Записывает в CachedState значение FLevelSequencePlayerSnapshot()
975 Вызывает RestoreShots()
```

<a id="sym-1061324"></a>

## UAutomatedLevelSequenceCapture::RestoreFrameOverrides

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 978 · function

```
bool UAutomatedLevelSequenceCapture::RestoreFrameOverrides()
```

AST · строки 978–1006

```
980 Объявляет — bool bAnySet = CachedStartFrame.IsSet() || CachedEndFrame.IsSet() || bCachedUseCustomStartFrame.IsSet() || bCachedUseCustomEndFrame.IsSet();
981 Если (CachedStartFrame.IsSet())
983   Записывает в CustomStartFrame значение CachedStartFrame.GetValue()
984   Вызывает CachedStartFrame.Reset()
987 Если (CachedEndFrame.IsSet())
989   Записывает в CustomEndFrame значение CachedEndFrame.GetValue()
990   Вызывает CachedEndFrame.Reset()
993 Если (bCachedUseCustomStartFrame.IsSet())
995   Записывает в bUseCustomStartFrame значение bCachedUseCustomStartFrame.GetValue()
996   Вызывает bCachedUseCustomStartFrame.Reset()
999 Если (bCachedUseCustomEndFrame.IsSet())
1001   Записывает в bUseCustomEndFrame значение bCachedUseCustomEndFrame.GetValue()
1002   Вызывает bCachedUseCustomEndFrame.Reset()
1005 Возвращает bAnySet
```

<a id="sym-1061325"></a>

## UAutomatedLevelSequenceCapture::SetFrameOverrides

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1008 · function

```
void UAutomatedLevelSequenceCapture::SetFrameOverrides(FFrameNumber InStartFrame,FFrameNumber InEndFrame)
```

AST · строки 1008–1019

```
1010 Записывает в CachedStartFrame значение CustomStartFrame
1011 Записывает в CachedEndFrame значение CustomEndFrame
1012 Записывает в bCachedUseCustomStartFrame значение bUseCustomStartFrame
1013 Записывает в bCachedUseCustomEndFrame значение bUseCustomEndFrame
1015 Записывает в CustomStartFrame значение InStartFrame
1016 Записывает в CustomEndFrame значение InEndFrame
1017 Записывает в bUseCustomStartFrame значение true
1018 Записывает в bUseCustomEndFrame значение true
```

<a id="sym-1061326"></a>

## UAutomatedLevelSequenceCapture::SerializeAdditionalJson

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1021 · function

```
void UAutomatedLevelSequenceCapture::SerializeAdditionalJson(FJsonObject & Object)
```

AST · строки 1021–1037

```
1023 Объявляет — TSharedRef<FJsonObject> OptionsContainer = MakeShareable(new FJsonObject);
1024 Если (FJsonObjectConverter::UStructToJsonObject(BurnInOptions->GetClass(), BurnInOptions, OptionsContainer, 0, 0))
1026   Вызывает Object.SetField(TEXT("BurnInOptions"), MakeShareable(new FJsonValueObject(OptionsContainer)))
1029 Если (BurnInOptions->Settings)
1031   Объявляет — TSharedRef<FJsonObject> SettingsDataObject = MakeShareable(new FJsonObject);
1032   Если (FJsonObjectConverter::UStructToJsonObject(BurnInOptions->Settings->GetClass(), BurnInOptions->Settings, SettingsDataObject, 0, 0))
1034     Вызывает Object.SetField(TEXT("BurnInOptionsInitSettings"), MakeShareable(new FJsonValueObject(SettingsDataObject)))
```

<a id="sym-1061327"></a>

## UAutomatedLevelSequenceCapture::DeserializeAdditionalJson

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1039 · function

```
void UAutomatedLevelSequenceCapture::DeserializeAdditionalJson(const FJsonObject & Object)
```

AST · строки 1039–1061

```
1041 Если (!BurnInOptions)
1043   Записывает в BurnInOptions значение NewObject<ULevelSequenceBurnInOptions>(this, "BurnInOptions")
1046 Объявляет — TSharedPtr<FJsonValue> OptionsContainer = Object.TryGetField(TEXT("BurnInOptions"));
1047 Если (OptionsContainer.IsValid())
1049   Вызывает FJsonObjectConverter::JsonAttributesToUStruct(OptionsContainer->AsObject()->Values, BurnInOptions->GetClass(), BurnInOptions, 0, 0)
1052 Вызывает BurnInOptions->ResetSettings()
1053 Если (BurnInOptions->Settings)
1055   Объявляет — TSharedPtr<FJsonValue> SettingsDataObject = Object.TryGetField(TEXT("BurnInOptionsInitSettings"));
1056   Если (SettingsDataObject.IsValid())
1058     Вызывает FJsonObjectConverter::JsonAttributesToUStruct(SettingsDataObject->AsObject()->Values, BurnInOptions->Settings->GetClass(), BurnInOptions->Settings, 0, 0)
```

<a id="sym-1061328"></a>

## UAutomatedLevelSequenceCapture::ExportEDL

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1063 · function

```
void UAutomatedLevelSequenceCapture::ExportEDL()
```

AST · строки 1063–1087

```
1065 Если (!bWriteEditDecisionList)
1067   Завершает вызов без значения
1070 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
1071 Если (!MovieScene)
1073   Завершает вызов без значения
1076 Объявляет — UMovieSceneCinematicShotTrack* ShotTrack = MovieScene->FindTrack<UMovieSceneCinematicShotTrack>();
1077 Если (!ShotTrack)
1079   Завершает вызов без значения
1082 Объявляет — FString SaveFilename = Settings.OutputDirectory.Path / MovieScene->GetOuter()->GetName();
1083 Объявляет — int32 HandleFrames = Settings.HandleFrames;
1084 Объявляет — FString MovieExtension = Settings.MovieExtension;
1086 Вызывает MovieSceneTranslatorEDL::ExportEDL(MovieScene, Settings.GetFrameRate(), SaveFilename, HandleFrames, MovieExtension)
```

<a id="sym-1061329"></a>

## UAutomatedLevelSequenceCapture::GetEstimatedCaptureDurationSeconds

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1089 · function

```
double UAutomatedLevelSequenceCapture::GetEstimatedCaptureDurationSeconds() const
```

AST · строки 1089–1102

```
1091 Объявляет — ALevelSequenceActor* Actor = LevelSequenceActor.Get();
1093 Если (Actor)
1095   Объявляет — TRange<FFrameNumber> PlaybackRange = Actor->GetSequence()->GetMovieScene()->GetPlaybackRange();
1096   Объявляет — int32 MovieSceneDurationFrameCount = UE::MovieScene::DiscreteSize(PlaybackRange);
1098   Возвращает Actor->GetSequence()->GetMovieScene()->GetTickResolution().AsSeconds(FFrameTime(FFrameNumber(MovieSceneDurationFrameCount)))
1101 Возвращает 0.0
```

<a id="sym-1061330"></a>

## UAutomatedLevelSequenceCapture::ExportFCPXML

Source/Editor/MovieSceneTools/Private/AutomatedLevelSequenceCapture.cpp, строка 1104 · function

```
void UAutomatedLevelSequenceCapture::ExportFCPXML()
```

AST · строки 1104–1142

```
1106 Если (!bWriteFinalCutProXML)
1108   Завершает вызов без значения
1111 Объявляет — UMovieScene* MovieScene = GetMovieScene(LevelSequenceActor);
1112 Если (!MovieScene)
1114   Завершает вызов без значения
1117 Объявляет — UMovieSceneCinematicShotTrack* ShotTrack = MovieScene->FindTrack<UMovieSceneCinematicShotTrack>();
1118 Если (!ShotTrack)
1120   Завершает вызов без значения
1123 Объявляет — FString SaveFilename = Settings.OutputDirectory.Path / MovieScene->GetOuter()->GetName() + TEXT(".xml");
1124 Объявляет — FString FilenameFormat = Settings.OutputFormat;
1125 Объявляет — int32 HandleFrames = Settings.HandleFrames;
1126 Объявляет — FFrameRate FrameRate = Settings.GetFrameRate();
1127 Объявляет — uint32 ResX = Settings.Resolution.ResX;
1128 Объявляет — uint32 ResY = Settings.Resolution.ResY;
1129 Объявляет — FString MovieExtension = Settings.MovieExtension;
1131 Объявляет — FFCPXMLExporter *Exporter = new FFCPXMLExporter;
1133 Объявляет — TSharedRef<FMovieSceneTranslatorContext> ExportContext(new FMovieSceneTranslatorContext);
1134 Вызывает ExportContext->Init()
1136 Объявляет — bool bSuccess = Exporter->Export(MovieScene, FilenameFormat, FrameRate, ResX, ResY, HandleFrames, SaveFilename, ExportContext, MovieExtension);
1139 Вызывает MovieSceneToolHelpers::MovieSceneTranslatorLogMessages(Exporter, ExportContext, false)
1141 Операция — delete Exporter
```

<a id="sym-1061331"></a>

## UE::AIE::FBakeTimeRange::CalculateIndex

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 18 · function

```
int32 UE::AIE::FBakeTimeRange::CalculateIndex(const FFrameNumber & InCurrentFrame) const
```

Границы Ctags · строки 18–33

```
20 Если (InCurrentFrame > StartFrame && InCurrentFrame <= EndFrame)
22   Возвращает ((InCurrentFrame.Value - StartFrame.Value) / (FrameStep.Value))
24 Иначе
24   Если (InCurrentFrame <= StartFrame)
26     Возвращает 0
28   Иначе
28     Если (InCurrentFrame > EndFrame)
30       Возвращает NumFrames - 1
32 Возвращает INDEX_NONE
```

<a id="sym-1061332"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 39 · function

```
TSharedPtr<ISequencerBakeRecorder> UE::Sequencer::FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker(TSharedPtr<FSequencerBaker> & InBaker,FGuid InBindingID,UAnimSequence * InAnimSequence,FLevelSequenceAnimSequenceLinkItem & InItem)
```

AST · строки 39–51

```
43 Объявляет — TSharedPtr<ISequencerBakeRecorder> Recorder = MakeShared<UE::Sequencer::FAnimSequenceBakeRecorder>(InBaker, InBindingID, InAnimSequence, InItem);
45 Объявляет — UE::AIE::ISequencerBaker::FRecorderOptions RecorderOptions;
46 Записывает в RecorderOptions.WarmupFrames значение InItem.WarmUpFrames
47 Записывает в RecorderOptions.DelayBeforeStart значение InItem.DelayBeforeStart
49 Вызывает InBaker->AddRecorder(Recorder, RecorderOptions)
50 Возвращает Recorder
```

<a id="sym-1061333"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::GetHash

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 53 · function

```
uint32 UE::Sequencer::FAnimSequenceBakeRecorder::GetHash()
```

AST · строки 53–56

```
55 Возвращает GetTypeHash(BindingID) + GetTypeHash(WeakAnimSequence)
```

<a id="sym-1061334"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeStarted

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 58 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeStarted(const UE::AIE::FBakeTimeRange & InRange)
```

AST · строки 58–134

```
60 Записывает в bProviderHandledBake значение false
62 Если (TSharedPtr<FSequencerBaker> Baker = WeakBaker.Pin())
66   Если (UAnimSequence* AnimSequence = WeakAnimSequence.Get())
68     Если (IMovieSceneLinkedAnimTrackProvider* Provider = FCommonAnimationTrackEditor::FindProviderForBinding(Baker->GetWeakSequencer(), BindingID))
70       Если (Provider->TryBakeLinkedAnimSequence(Baker->GetWeakSequencer(), BindingID, AnimSequence, LinkItem))
72         Записывает в bProviderHandledBake значение true
77   Если (bProviderHandledBake)
79     Завершает вызов без значения
82   Если (LinkItem.bUseCustomTimeRange)
84     Если (ISequencer* Sequencer = Baker->GetWeakSequencer().Pin().Get())
86       Объявляет — TRange<FFrameNumber> NewRange{ 0 };
88       Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
89       Объявляет — const FFrameRate DisplayResolution = Sequencer->GetFocusedDisplayRate();
90       Объявляет — const FFrameNumber StartFrameInTick = FFrameRate::TransformTime(FFrameTime(LinkItem.CustomStartFrame), DisplayResolution, TickResolution).FloorToFrame();
91       Объявляет — FFrameNumber EndFrameInTick = FFrameRate::TransformTime(FFrameTime(LinkItem.CustomEndFrame), DisplayResolution, TickResolution).CeilToFrame();
92       Если (EndFrameInTick < StartFrameInTick)
94         Записывает в EndFrameInTick значение StartFrameInTick
96       Записывает в StartIndex значение InRange.CalculateIndex(StartFrameInTick)
97       Записывает в EndIndex значение InRange.CalculateIndex(EndFrameInTick)
99     Иначе
101       Записывает в StartIndex значение 0
102       Записывает в EndIndex значение InRange.CalculateIndex(InRange.EndFrame)
105   Иначе
107     Записывает в StartIndex значение 0
108     Записывает в EndIndex значение InRange.CalculateIndex(InRange.EndFrame)
111   Вызывает InitRecorder(InRange)
113   Если (ISequencer* Sequencer = Baker->GetWeakSequencer().Pin().Get())
115     Если (USkeletalMeshComponent* SkelMeshComp = WeakComponent.Get())
117       Объявляет — TArray< USkeletalMeshComponent*> SkelMeshComps;
118       Если (LinkItem.bEvaluateAllSkeletalMeshComponents)
120         Объявляет — AActor* Actor = SkelMeshComp->GetTypedOuter<AActor>();
121         Если (Actor)
123           Вызывает Actor->GetComponents(SkelMeshComps, false)
126       Иначе
128         Вызывает SkelMeshComps.Add(SkelMeshComp)
130       Вызывает Baker->AddSkelMeshCompsToTick(SkelMeshComps)
```

<a id="sym-1061335"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::InitRecorder

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 136 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::InitRecorder(const UE::AIE::FBakeTimeRange & InRange)
```

AST · строки 136–176

```
138 Если (BindingID.IsValid() && WeakAnimSequence.Get() && WeakBaker.IsValid())
140   Записывает в WeakComponent значение FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(BindingID, WeakBaker.Pin()->GetWeakSequencer().Pin())
141   Если (WeakComponent.IsValid())
144     Объявляет — FAnimationRecordingSettings RecordingSettings;
145     Записывает в RecordingSettings.SampleFrameRate значение InRange.DisplayRate
146     Записывает в RecordingSettings.Interpolation значение LinkItem.Interpolation
147     Записывает в RecordingSettings.InterpMode значение LinkItem.CurveInterpolation
148     Если (LinkItem.CurveInterpolation == ERichCurveInterpMode::RCIM_Constant || LinkItem.CurveInterpolation == ERichCurveInterpMode::RCIM_None)
151       Записывает в RecordingSettings.TangentMode значение ERichCurveTangentMode::RCTM_None
153     Иначе
155       Записывает в RecordingSettings.TangentMode значение ERichCurveTangentMode::RCTM_Auto
157     Записывает в RecordingSettings.Length значение 0
158     Записывает в RecordingSettings.bRemoveRootAnimation значение false
159     Записывает в RecordingSettings.bCheckDeltaTimeAtBeginning значение false
160     Записывает в RecordingSettings.bRecordInWorldSpace значение false
161     Записывает в RecordingSettings.bTransactRecording значение false
162     Записывает в RecordingSettings.bSetRetargetSourceAsset значение LinkItem.bSetRetargetSourceAsset
163     Записывает в RecordingSettings.bRecordTransforms значение LinkItem.bExportTransforms
164     Записывает в RecordingSettings.bRecordMorphTargets значение LinkItem.bExportMorphTargets
165     Записывает в RecordingSettings.bRecordAttributeCurves значение LinkItem.bExportAttributeCurves
166     Записывает в RecordingSettings.bRecordMaterialCurves значение LinkItem.bExportMaterialCurves
167     Записывает в RecordingSettings.bSkipCurvesWithZeroValue значение LinkItem.bSkipCurvesWithZeroValue
168     Записывает в RecordingSettings.IncludeAnimationNames значение LinkItem.IncludeAnimationNames
169     Записывает в RecordingSettings.ExcludeAnimationNames значение LinkItem.ExcludeAnimationNames
170     Записывает в RecordingSettings.bRemoveExcludedCurves значение LinkItem.bRemoveExcludedCurves
171     Объявляет — USkeletalMeshComponent* SkelMeshComp = WeakComponent.Get();
172     Объявляет — UAnimSequence* AnimSequence = WeakAnimSequence.Get();
173     Вызывает AnimationRecorder.Init(SkelMeshComp, AnimSequence, nullptr, RecordingSettings)
```

<a id="sym-1061336"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeFrame

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 178 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeFrame(const UE::AIE::FBakeTimeIndex & InIndex)
```

AST · строки 178–196

```
180 Если (bProviderHandledBake)
182   Завершает вызов без значения
185 Если (InIndex.Index >= StartIndex && InIndex.Index <= EndIndex)
187   Если (InIndex.Index == StartIndex)
189     Вызывает AnimationRecorder.BeginRecording()
191   Иначе
193     Вызывает AnimationRecorder.Update(InIndex.DeltaTime)
```

<a id="sym-1061337"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeCancelled

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 198 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeCancelled()
```

AST · строки 198–205

```
200 Если (bProviderHandledBake)
202   Завершает вызов без значения
204 Вызывает AnimationRecorder.FinishRecording()
```

<a id="sym-1061338"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeFinished

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 207 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeFinished()
```

AST · строки 207–221

```
209 Если (!bProviderHandledBake)
211   Вызывает AnimationRecorder.FinishRecording(true)
214 Если (TSharedPtr<FSequencerBaker> Baker = WeakBaker.Pin())
216   Если (TSharedPtr<ISequencer> SequencerPtr = Baker->GetWeakSequencer().Pin())
218     Вызывает FCommonAnimationTrackEditor::UpdateLinkedAnimSectionRange(SequencerPtr, BindingID)
```

<a id="sym-1061339"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::HasSequencerBinding

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 223 · function

```
bool UE::Sequencer::FAnimSequenceBakeRecorder::HasSequencerBinding(FGuid InGuid)
```

AST · строки 223–226

```
225 Возвращает (InGuid == BindingID)
```

<a id="sym-1061340"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::IsolateBakeResult

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 228 · function

```
bool UE::Sequencer::FAnimSequenceBakeRecorder::IsolateBakeResult(bool bIsolate)
```

AST · строки 228–248

```
230 Объявляет — bool bWasChanged = false;
231 Если (TSharedPtr<FSequencerBaker> Baker = WeakBaker.Pin())
233   Если (TSharedPtr<ISequencer> SequencerPtr = Baker->GetWeakSequencer().Pin())
235     Если (UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
237       Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingID))
239         Если (FCommonAnimationTrackEditor::IsolateLinkedAnimTrack(SequencerPtr, BindingID, bIsolate))
241           Записывает в bWasChanged значение true
247 Возвращает bWasChanged
```

<a id="sym-1061341"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::SetRecordingEnabled

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 250 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::SetRecordingEnabled(bool bInEnabled)
```

Выполняет присваивание bRecordingEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в bRecordingEnabled значение bInEnabled
```

<a id="sym-1061342"></a>

## UE::Sequencer::GetBindingFromTrack

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 254 · function

```
FMovieSceneBinding UE::Sequencer::GetBindingFromTrack(UMovieScene * InMovieScene,UMovieSceneTrack * Track)
```

AST · строки 254–269

```
256 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)InMovieScene)->GetBindings();
257 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
259   Перебор — for (UMovieSceneTrack* PossibleTrack : Binding.GetTracks())
261     Если (PossibleTrack == Track)
263       Возвращает Binding
267 Объявляет — FMovieSceneBinding EmptyBinding;
268 Возвращает EmptyBinding
```

<a id="sym-1061343"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::AddDependencies

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 271 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::AddDependencies(UMovieSceneTrack * InTrack,const TSharedPtr<ISequencer> & SequencerPtr)
```

AST · строки 271–314

```
273 Если (Dependencies.Contains(InTrack) == false)
275   Вызывает Dependencies.Add(InTrack)
276   Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
278     Если (IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(Section))
280       Перебор — for (FConstraintAndActiveChannel& ConstraintChannel : ConstrainedSection->GetConstraintsChannels())
282         Если (UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(ConstraintChannel.GetConstraint()))
284           Объявляет — const FConstraintChannelInterfaceRegistry& InterfaceRegistry = FConstraintChannelInterfaceRegistry::Get();
285           Объявляет — ITransformConstraintChannelInterface* ParentInterface = InterfaceRegistry.FindConstraintChannelInterface(TransformConstraint->ParentTRSHandle->GetClass());
286           Если (ParentInterface)
288             Если (UMovieSceneSection* ParentSection = ParentInterface->GetHandleSection(TransformConstraint->ParentTRSHandle, SequencerPtr->AsShared()))
290               Если (UMovieSceneTrack* ParentTrack = ParentSection->GetTypedOuter<UMovieSceneTrack>())
292                 Если (UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
294                   Объявляет — FMovieSceneBinding Binding = GetBindingFromTrack(MovieScene, ParentTrack);
295                   Если (Binding.GetObjectGuid().IsValid())
297                     Перебор — for (UMovieSceneTrack* PossibleTrack : Binding.GetTracks())
299                       Если (PossibleTrack)
301                         Вызывает AddDependencies(PossibleTrack, SequencerPtr)
```

<a id="sym-1061344"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::ReadyToBake

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 316 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::ReadyToBake()
```

AST · строки 316–340

```
318 Если (TSharedPtr<FSequencerBaker> Baker = WeakBaker.Pin())
320   Если (TSharedPtr<ISequencer> SequencerPtr = Baker->GetWeakSequencer().Pin())
322     Если (UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
324       Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingID))
326         Перебор — for (UMovieSceneTrack* PossibleTrack : Binding->GetTracks())
328           Если (PossibleTrack)
330             Вызывает AddDependencies(PossibleTrack, SequencerPtr)
336   Объявляет — TSharedPtr<ISequencerBakeRecorder> Shared = SharedThis(this);
337   Объявляет — TArray<TWeakObjectPtr<UMovieSceneSignedObject>> DependenciesArray = Dependencies.Array();
338   Вызывает Baker->AddSignedObjectsToTrack(DependenciesArray, Shared)
```

<a id="sym-1061345"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::RemovedFromBake

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.cpp, строка 342 · function

```
void UE::Sequencer::FAnimSequenceBakeRecorder::RemovedFromBake()
```

AST · строки 342–350

```
344 Если (TSharedPtr<FSequencerBaker> Baker = WeakBaker.Pin())
346   Объявляет — TSharedPtr<ISequencerBakeRecorder> Shared = SharedThis(this);
347   Объявляет — TArray<TWeakObjectPtr<UMovieSceneSignedObject>> DependenciesArray = Dependencies.Array();
348   Вызывает Baker->RemoveSignedObjectsFromTrack(DependenciesArray, Shared)
```

<a id="sym-1061346"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::FAnimSequenceBakeRecorder

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 26 · function

```
UE::Sequencer::FAnimSequenceBakeRecorder::FAnimSequenceBakeRecorder()
```

AST · строки 26–30

```
27 Инициализирует — : WeakBaker(nullptr) , WeakComponent(nullptr) , WeakAnimSequence(nullptr)
30 Пустое тело функции.
```

<a id="sym-1061347"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::FAnimSequenceBakeRecorder

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 31 · function

```
UE::Sequencer::FAnimSequenceBakeRecorder::FAnimSequenceBakeRecorder(TSharedPtr<FSequencerBaker> & InBaker,FGuid InBindingID,UAnimSequence * InAnimSequencer,FLevelSequenceAnimSequenceLinkItem & InItem)
```

AST · строки 31–38

```
33 Инициализирует — : WeakBaker(InBaker) , BindingID(InBindingID) , WeakComponent(nullptr) , WeakAnimSequence(InAnimSequencer) , LinkItem(InItem)
38 Пустое тело функции.
```

<a id="sym-1061348"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::~FAnimSequenceBakeRecorder

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 39 · function

```
UE::Sequencer::FAnimSequenceBakeRecorder::~FAnimSequenceBakeRecorder()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1061349"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeStarted

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 42 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeStarted(const UE::AIE::FBakeTimeRange & InRange)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061334)

Комментарий исходника

```
ISequencerBakeRecorder
```

<a id="sym-1061350"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeFrame

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 43 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeFrame(const UE::AIE::FBakeTimeIndex & InIndex)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061336)

<a id="sym-1061351"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeCancelled

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 44 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeCancelled()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061337)

<a id="sym-1061352"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::BakeFinished

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 45 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::BakeFinished()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061338)

<a id="sym-1061353"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::HasSequencerBinding

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 46 · prototype

```
bool UE::Sequencer::FAnimSequenceBakeRecorder::HasSequencerBinding(FGuid InGuid)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061339)

<a id="sym-1061354"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::IsolateBakeResult

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 47 · prototype

```
bool UE::Sequencer::FAnimSequenceBakeRecorder::IsolateBakeResult(bool bIsolate)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061340)

<a id="sym-1061355"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::SetRecordingEnabled

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 48 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::SetRecordingEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061341)

<a id="sym-1061356"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::GetRecordingEnabled

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 49 · function

```
bool UE::Sequencer::FAnimSequenceBakeRecorder::GetRecordingEnabled()
```

AST · строки 49–52

```
51 Возвращает bRecordingEnabled
```

<a id="sym-1061357"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::GetHash

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 53 · prototype

```
uint32 UE::Sequencer::FAnimSequenceBakeRecorder::GetHash()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061333)

<a id="sym-1061358"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::ReadyToBake

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 54 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::ReadyToBake()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061344)

<a id="sym-1061359"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::RemovedFromBake

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 55 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::RemovedFromBake()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061345)

<a id="sym-1061360"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 57 · prototype

```
UE_API TSharedPtr<ISequencerBakeRecorder> UE::Sequencer::FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker(TSharedPtr<FSequencerBaker> & InBaker,FGuid InBindingID,UAnimSequence * InAnimSequence,FLevelSequenceAnimSequenceLinkItem & InItem)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061332)

<a id="sym-1061361"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::InitRecorder

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 87 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::InitRecorder(const UE::AIE::FBakeTimeRange & InRange)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061335)

<a id="sym-1061362"></a>

## UE::Sequencer::FAnimSequenceBakeRecorder::AddDependencies

Source/Editor/MovieSceneTools/Private/Baker/AnimSequenceBaker.h, строка 89 · prototype

```
void UE::Sequencer::FAnimSequenceBakeRecorder::AddDependencies(UMovieSceneTrack * InTrack,const TSharedPtr<ISequencer> & SequencerPtr)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061343)

Комментарий исходника

```
add dependencies recursively
```

<a id="sym-1061363"></a>

## UE::AIE::FBakeTimeRange::UpdateIfNeeded

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 19 · function

```
bool UE::AIE::FBakeTimeRange::UpdateIfNeeded(const TRange<FFrameNumber> & InRange,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

Границы Ctags · строки 19–58

```
21 Если (InRange != IncomingRange || InDisplayRate != DisplayRate || InTickResolution != TickResolution)
23   Записывает в IncomingRange значение InRange
24   Записывает в TickResolution значение InTickResolution
25   Записывает в DisplayRate значение InDisplayRate
26   Записывает в FrameStep значение FFrameRate::TransformTime(FFrameNumber(1), InDisplayRate, InTickResolution).RoundToFrame()
28   Если (FrameStep.Value <= 0)
30     Записывает в FrameStep.Value значение 1
33   Если (InRange.HasLowerBound() == false || InRange.HasUpperBound() == false)
35     Вызывает UE_LOG(LogMovieScene, Warning, TEXT("Sequencer Baker: the sequence range is unbounded, nothing will be baked."))
36     Записывает в StartFrame значение FFrameNumber(0)
37     Записывает в EndFrame значение FFrameNumber(0)
38     Записывает в NumFrames значение 0
39     Возвращает false
41   Записывает в StartFrame значение InRange.GetLowerBoundValue()
42   Записывает в EndFrame значение InRange.GetUpperBoundValue()
44   Записывает в NumFrames значение (EndFrame.Value - StartFrame.Value) / (FrameStep.Value) + 1
46   Если (NumFrames < 0)
48     Вызывает UE_LOG(LogMovieScene, Warning, TEXT("Sequencer Baker: frame %d to frame %d at %s is not a range that can be baked, nothing will be baked."), StartFrame.Value, EndFrame.Value, *InDisplayRate.ToPrettyText().ToString())
50     Записывает в EndFrame значение StartFrame
51     Записывает в NumFrames значение 0
52     Возвращает false
54   Записывает в EndFrame.Value значение StartFrame.Value + (NumFrames * FrameStep.Value) - 1
55   Возвращает true
57 Возвращает false
```

<a id="sym-1061364"></a>

## UE::Sequencer::FSequencerBaker::FSequencerBaker

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 63 · function

```
UE::Sequencer::FSequencerBaker::FSequencerBaker()
```

AST · строки 63–67

```
64 Инициализирует — : bNeedsBaking(false) , bIsBaking(false)
66 Пустое тело функции.
```

<a id="sym-1061365"></a>

## UE::Sequencer::FSequencerBaker::GetTimeRange

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 69 · function

```
UE::AIE::FBakeTimeRange UE::Sequencer::FSequencerBaker::GetTimeRange()
```

AST · строки 69–72

```
71 Возвращает BakeInterval.TimeRange
```

<a id="sym-1061366"></a>

## UE::Sequencer::FSequencerBaker::IsBakeRunning

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 74 · function

```
bool UE::Sequencer::FSequencerBaker::IsBakeRunning(TOptional<float> & OutPercentageDone)
```

AST · строки 74–77

```
76 Возвращает bIsBaking && !BakeInterval.IsDoneCalculating()
```

<a id="sym-1061367"></a>

## UE::Sequencer::FSequencerBaker::CancelBake

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 79 · function

```
void UE::Sequencer::FSequencerBaker::CancelBake()
```

Передаёт управление BakeCancelled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает BakeCancelled()
```

<a id="sym-1061368"></a>

## UE::Sequencer::FSequencerBaker::Initialize

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 84 · function

```
void UE::Sequencer::FSequencerBaker::Initialize(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 84–98

```
86 Вызывает Release()
87 Если (InSequencer)
89   Записывает в WeakSequencer значение InSequencer
90   Записывает в OnPreNavigateToSequenceChangedHandle значение InSequencer->OnPreNavigateToSequence().AddRaw(this, &FSequencerBaker::OnPreNavigateToSequenceChanged)
91   Записывает в OnActivateSequenceChangedHandle значение InSequencer->OnActivateSequence().AddRaw(this, &FSequencerBaker::OnActivateSequenceChanged)
92   Записывает в OnMovieSceneBindingsChangedHandle значение InSequencer->OnMovieSceneBindingsChanged().AddRaw(this, &FSequencerBaker::OnMovieSceneBindingsChanged)
93   Записывает в BakeInterval.TimeRange значение UE::AIE::FBakeTimeRange()
94   Вызывает BakeInterval.SetFromSequencer(InSequencer.Get())
95   Записывает в bNeedsBaking значение true
96   Вызывает OnActivateSequenceChanged(InSequencer->GetFocusedTemplateID())
```

<a id="sym-1061369"></a>

## UE::Sequencer::FSequencerBaker::Release

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 100 · function

```
void UE::Sequencer::FSequencerBaker::Release()
```

AST · строки 100–130

```
102 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
104   Вызывает BakeCancelled()
105   Если (OnPreNavigateToSequenceChangedHandle.IsValid())
107     Вызывает Sequencer->OnPreNavigateToSequence().Remove(OnPreNavigateToSequenceChangedHandle)
108     Вызывает OnPreNavigateToSequenceChangedHandle.Reset()
110   Если (OnActivateSequenceChangedHandle.IsValid())
112     Вызывает Sequencer->OnActivateSequence().Remove(OnActivateSequenceChangedHandle)
113     Вызывает OnActivateSequenceChangedHandle.Reset()
115   Если (OnMovieSceneBindingsChangedHandle.IsValid())
117     Вызывает Sequencer->OnMovieSceneBindingsChanged().Remove(OnMovieSceneBindingsChangedHandle)
118     Вызывает OnMovieSceneBindingsChangedHandle.Reset()
120   Перебор — for (TPair<uint32, TSharedPtr < ISequencerBakeRecorder>>& Pair : Recorders)
122     Если (Pair.Value.IsValid())
124       Вызывает Pair.Value.Reset()
127   Вызывает Recorders.Reset()
129 Вызывает WeakSequencer.Reset()
```

<a id="sym-1061370"></a>

## UE::Sequencer::FSequencerBaker::OnMovieSceneBindingsChanged

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 132 · function

```
void UE::Sequencer::FSequencerBaker::OnMovieSceneBindingsChanged()
```

AST · строки 132–135

```
133 Пустое тело функции.
```

<a id="sym-1061371"></a>

## UE::Sequencer::FSequencerBaker::OnPreNavigateToSequenceChanged

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 137 · function

```
void UE::Sequencer::FSequencerBaker::OnPreNavigateToSequenceChanged()
```

AST · строки 137–149

```
139 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
141   Если (bIsBaking)
143     Вызывает BakeFramesTillDone()
145   Объявляет — TArray<TSharedPtr<ISequencerBakeRecorder>> RecordersAsArray;
146   Вызывает Recorders.GenerateValueArray(RecordersAsArray)
147   Вызывает IsolateBakedTracks(RecordersAsArray, true)
```

<a id="sym-1061372"></a>

## UE::Sequencer::FSequencerBaker::SetUpBakeRecorders

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 151 · function

```
void UE::Sequencer::FSequencerBaker::SetUpBakeRecorders()
```

AST · строки 151–185

```
153 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
154 Если (!SequencerPtr.IsValid())
156   Завершает вызов без значения
158 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
159 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
161   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
163     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
164     Если (LevelAnimLink && LevelAnimLink->AnimSequenceLinks.Num() > 0)
166       Цикл — for (int32 Index = LevelAnimLink->AnimSequenceLinks.Num() - 1; Index >= 0; --Index)
168         Объявляет — FLevelSequenceAnimSequenceLinkItem& Item = LevelAnimLink->AnimSequenceLinks[Index];
169         Если (Item.bAutoBake)
171           Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
172           Если (AnimSequence == nullptr)
174             Вызывает LevelAnimLink->AnimSequenceLinks.RemoveAt(Index)
175             Переходит к следующей итерации — continue;
178           Объявляет — TSharedPtr<FSequencerBaker> Shared = SharedThis(this);
179           Вызывает FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker(Shared, Item.SkelTrackGuid, AnimSequence, Item)
```

<a id="sym-1061373"></a>

## UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 187 · function

```
void UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

AST · строки 187–209

```
189 Если (!GIsTransacting)
191   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
193     Записывает в BakeInterval.TimeRange значение UE::AIE::FBakeTimeRange()
194     Вызывает BakeInterval.SetFromSequencer(Sequencer.Get())
195     Вызывает BakeCancelled()
196     Вызывает BakingRecorders.Reset()
197     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this, WeakThis = this->AsWeak()]() { if (WeakThis.IsValid()) { if (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { SetUpBakeRecorders(); } } })
```

<a id="sym-1061374"></a>

## UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged::__anon7098f0280102

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 198 · function

```
UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged::__anon7098f0280102()
```

Лямбда AST · строки 198–206

```
197 Захват лямбды — [this, WeakThis = this->AsWeak()]
199 Если (WeakThis.IsValid())
201   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
203     Вызывает SetUpBakeRecorders()
```

<a id="sym-1061375"></a>

## UE::Sequencer::FSequencerBaker::CheckForChanges

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 211 · function

```
bool UE::Sequencer::FSequencerBaker::CheckForChanges()
```

AST · строки 211–223

```
213 Объявляет — bool bHasChange = false;
214 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
216   Если (Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
218     Записывает в bHasChange значение LastValidMovieSceneGuid != Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature()
219     Записывает в LastValidMovieSceneGuid значение Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature()
222 Возвращает bHasChange
```

<a id="sym-1061376"></a>

## UE::Sequencer::FSequencerBaker::Tick

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 225 · function

```
void UE::Sequencer::FSequencerBaker::Tick(float DeltaTime)
```

AST · строки 225–253

```
227 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
229   Если (BakeInterval.SetFromSequencer(Sequencer.Get()))
231     Записывает в bNeedsBaking значение true
232     Вызывает AddAllRecordersToBake()
233     Завершает вызов без значения
237 Если (CheckForChanges())
239   Перебор — for (TPair<uint32, TSharedPtr < ISequencerBakeRecorder>>& Pair : Recorders)
241     Если (Pair.Value.IsValid())
243       Вызывает Pair.Value->ReadyToBake()
246   Объявляет — TArray<TSharedPtr<ISequencerBakeRecorder>> ChangedRecorders = SignedObjectsToTrack.UpdateSignatures();
247   Если (ChangedRecorders.Num() > 0)
249     Вызывает BakingRecorders.Append(ChangedRecorders)
250     Записывает в bNeedsBaking значение true
```

<a id="sym-1061377"></a>

## UE::Sequencer::FSequencerBaker::BakeStarted

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 255 · function

```
void UE::Sequencer::FSequencerBaker::BakeStarted()
```

AST · строки 255–320

```
257 Если (TSharedPtr<ISequencer> SequencePtr = WeakSequencer.Pin())
259   Вызывает BakeInterval.SetFromSequencer(SequencePtr.Get())
262   Вызывает SkeletalMeshCompsTick.Reset()
263   Вызывает LastBakedRecorders.Reset()
265   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = SequencePtr->GetFocusedMovieSceneSequenceTransform();
266   Записывает в LocalToRootTransform значение RootToLocalTransform.Inverse()
267   Записывает в World значение GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr
269   Если (bIsBaking)
271     Вызывает BakeCancelled()
274   Если (BakingRecorders.Num() > 0)
276     Записывает в bNeedsBaking значение false
277     Записывает в bIsBaking значение true
278     Если (SequencePtr->GetFocusedMovieSceneSequence() && SequencePtr->GetFocusedMovieSceneSequence()->GetMovieScene())
280       Объявляет — UMovieScene* MovieScene = SequencePtr->GetFocusedMovieSceneSequence()->GetMovieScene();
281       Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : BakingRecorders)
283         Если (Recorder.IsValid())
285           Вызывает Recorder->BakeStarted(BakeInterval.TimeRange)
288       Перебор — for (IMovieSceneToolsAnimationBakeHelper* BakeHelper : BakeHelpers)
290         Если (BakeHelper)
292           Вызывает BakeHelper->StartBaking(MovieScene)
296     Объявляет — const float DeltaTime = 1.0 / BakeInterval.TimeRange.DisplayRate.AsDecimal();
296     Операция — ;
298     Если (BakeInterval.WarmupFrames > 0)
300       Цикл — for (int32 Index = BakeInterval.WarmupFrames.Value; Index > 0; --Index)
302         Объявляет — FFrameNumber FrameNumber = BakeInterval.TimeRange.StartFrame - FFrameNumber(Index);
303         Вызывает TickFrameInternal(FrameNumber, DeltaTime)
307     Если (BakeInterval.DelayBeforeStart > 0)
309       Цикл — for (int32 Index = 0; Index < BakeInterval.DelayBeforeStart.Value; ++Index)
311         Вызывает TickFrameInternal(BakeInterval.TimeRange.StartFrame, DeltaTime)
316 Иначе
318   Вызывает BakeCancelled()
```

<a id="sym-1061378"></a>

## UE::Sequencer::FSequencerBaker::AddAllRecordersToBake

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 322 · function

```
void UE::Sequencer::FSequencerBaker::AddAllRecordersToBake()
```

AST · строки 322–331

```
324 Перебор — for (TPair<uint32, TSharedPtr < ISequencerBakeRecorder>>& Pair : Recorders)
326   Если (Pair.Value.IsValid())
328     Вызывает BakingRecorders.Add(Pair.Value)
```

<a id="sym-1061379"></a>

## UE::Sequencer::FSequencerBaker::BakeFramesTillDone

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 333 · function

```
void UE::Sequencer::FSequencerBaker::BakeFramesTillDone()
```

AST · строки 333–359

```
335 Цикл с условием — while (bIsBaking && BakingRecorders.Num() > 0)
337   Объявляет — int32 NextFrame = BakeInterval.NextFrameToCalculate();
338   Если (NextFrame != INDEX_NONE)
340     Объявляет — UE::AIE::FBakeTimeIndex BakeTimeIndex;
341     Записывает в BakeTimeIndex.Index значение NextFrame
342     Записывает в BakeTimeIndex.FrameNumber значение BakeInterval.TimeRange.StartFrame + (BakeInterval.TimeRange.FrameStep * BakeTimeIndex.Index)
343     Записывает в BakeTimeIndex.DeltaTime значение 1.0 / BakeInterval.TimeRange.DisplayRate.AsDecimal()
344     Вызывает TickFrameInternal(BakeTimeIndex.FrameNumber, BakeTimeIndex.DeltaTime)
345     Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : BakingRecorders)
347       Если (Recorder.IsValid())
349         Вызывает Recorder->BakeFrame(BakeTimeIndex)
352     Вызывает BakeInterval.SetFrameCalculated(NextFrame)
354   Иначе
356     Вызывает BakeFinished()
```

<a id="sym-1061380"></a>

## UE::Sequencer::FSequencerBaker::BakeFullRange

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 361 · function

```
void UE::Sequencer::FSequencerBaker::BakeFullRange()
```

AST · строки 361–381

```
363 Если (TSharedPtr<ISequencer> SequencePtr = WeakSequencer.Pin())
365   Если (bIsBaking)
367     Вызывает CancelBake()
370   Если (BakingRecorders.Num() == 0)
372     Завершает вызов без значения
375   Вызывает BakeStarted()
376   Вызывает BakeFramesTillDone()
378   Вызывает BakingRecorders.Reset()
379   Вызывает SequencePtr->ForceEvaluate()
```

<a id="sym-1061381"></a>

## UE::Sequencer::FSequencerBaker::TickFrameInternal

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 383 · function

```
bool UE::Sequencer::FSequencerBaker::TickFrameInternal(const FFrameNumber & FrameNumber,float DeltaTime)
```

AST · строки 383–441

```
385 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
386 Если (Sequencer && Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
389   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
391   Перебор — for (IMovieSceneToolsAnimationBakeHelper* BakeHelper : BakeHelpers)
393     Если (BakeHelper)
395       Вызывает BakeHelper->PreEvaluation(MovieScene, FrameNumber)
398   Объявляет — FFrameTime GlobalTime(FrameNumber);
399   Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
401   Объявляет — FMovieSceneContext MovieSceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, BakeInterval.TimeRange.TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
402   Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(MovieSceneContext)
404   Если (World)
406     Объявляет — const UE::Anim::FEvaluationForCachingScope CachingScope(DeltaTime);
407     Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
408     Вызывает Controller.EvaluateAllConstraints()
411   Перебор — for (IMovieSceneToolsAnimationBakeHelper* BakeHelper : BakeHelpers)
413     Если (BakeHelper)
415       Вызывает BakeHelper->PostEvaluation(MovieScene, FrameNumber)
421   Перебор — for (TWeakObjectPtr<USkeletalMeshComponent>& SkelMeshComp : SkeletalMeshCompsTick)
423     Если (SkelMeshComp.IsValid())
427       Вызывает SkelMeshComp->SetForcedLOD(1)
428       Вызывает SkelMeshComp->TickAnimation(DeltaTime, false)
430       Вызывает SkelMeshComp->RefreshBoneTransforms()
431       Вызывает SkelMeshComp->RefreshFollowerComponents()
432       Вызывает SkelMeshComp->UpdateComponentToWorld()
433       Вызывает SkelMeshComp->FinalizeBoneTransform()
434       Вызывает SkelMeshComp->MarkRenderTransformDirty()
435       Вызывает SkelMeshComp->MarkRenderDynamicDataDirty()
438   Возвращает true
440 Возвращает false
```

<a id="sym-1061382"></a>

## UE::Sequencer::FSequencerBaker::BakeFrame

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 443 · function

```
void UE::Sequencer::FSequencerBaker::BakeFrame()
```

AST · строки 443–476

```
445 Если (bIsBaking && BakingRecorders.Num() > 0)
447   Объявляет — int32 NextFrame = BakeInterval.NextFrameToCalculate();
448   Если (NextFrame != INDEX_NONE)
450     Объявляет — UE::AIE::FBakeTimeIndex BakeTimeIndex;
451     Записывает в BakeTimeIndex.Index значение NextFrame
452     Записывает в BakeTimeIndex.FrameNumber значение BakeInterval.TimeRange.StartFrame + (BakeInterval.TimeRange.FrameStep * BakeTimeIndex.Index)
453     Записывает в BakeTimeIndex.DeltaTime значение 1.0 / BakeInterval.TimeRange.DisplayRate.AsDecimal()
454     Вызывает TickFrameInternal(BakeTimeIndex.FrameNumber, BakeTimeIndex.DeltaTime)
455     Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : BakingRecorders)
457       Если (Recorder.IsValid())
459         Вызывает Recorder->BakeFrame(BakeTimeIndex)
462     Вызывает BakeInterval.SetFrameCalculated(NextFrame)
464   Иначе
466     Вызывает BakeFinished()
469 Иначе
471   Если (bIsBaking)
473     Вызывает BakeCancelled()
```

<a id="sym-1061383"></a>

## UE::Sequencer::FSequencerBaker::BakeCancelled

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 478 · function

```
void UE::Sequencer::FSequencerBaker::BakeCancelled()
```

AST · строки 478–493

```
480 Если (bIsBaking)
482   Записывает в bIsBaking значение false
483   Вызывает BakeInterval.Clear()
484   Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : BakingRecorders)
486     Если (Recorder.IsValid())
488       Вызывает Recorder->BakeCancelled()
491   Вызывает SkeletalMeshCompsTick.Reset()
```

<a id="sym-1061384"></a>

## UE::Sequencer::FSequencerBaker::BakeFinished

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 495 · function

```
void UE::Sequencer::FSequencerBaker::BakeFinished()
```

AST · строки 495–514

```
498 Если (bIsBaking)
500   Записывает в bIsBaking значение false
501   Записывает в bNeedsBaking значение false
502   Вызывает BakeInterval.Clear()
503   Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : BakingRecorders)
505     Если (Recorder.IsValid())
507       Вызывает Recorder->BakeFinished()
508       Вызывает LastBakedRecorders.Add(Recorder)
511   Вызывает BakingRecorders.Reset()
512   Вызывает SkeletalMeshCompsTick.Reset()
```

<a id="sym-1061385"></a>

## UE::Sequencer::FSequencerBaker::IsolateBakedTracks

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 516 · function

```
void UE::Sequencer::FSequencerBaker::IsolateBakedTracks(TArray<TSharedPtr<ISequencerBakeRecorder>> & InRecorders,bool bIsolate)
```

AST · строки 516–525

```
518 Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Recorder : InRecorders)
520   Если (Recorder.IsValid())
522     Вызывает Recorder->IsolateBakeResult(bIsolate)
```

<a id="sym-1061386"></a>

## UE::Sequencer::FSequencerBaker::AddSkelMeshCompsToTick

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 527 · function

```
void UE::Sequencer::FSequencerBaker::AddSkelMeshCompsToTick(TArray<USkeletalMeshComponent * > & InSkelMeshCompArray)
```

AST · строки 527–536

```
529 Перебор — for (USkeletalMeshComponent* SkelmeshComp : InSkelMeshCompArray)
531   Если (SkelmeshComp)
533     Вызывает SkeletalMeshCompsTick.Add(SkelmeshComp)
```

<a id="sym-1061387"></a>

## UE::Sequencer::FSequencerBaker::IgnoreLastChange

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 538 · function

```
void UE::Sequencer::FSequencerBaker::IgnoreLastChange()
```

Передаёт управление SignedObjectsToTrack.UpdateSignatures без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает SignedObjectsToTrack.UpdateSignatures()
```

<a id="sym-1061388"></a>

## UE::Sequencer::FSequencerBaker::AddSignedObjectsToTrack

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 543 · function

```
void UE::Sequencer::FSequencerBaker::AddSignedObjectsToTrack(TArray<TWeakObjectPtr<UMovieSceneSignedObject>> & InSignedObjects,TSharedPtr<ISequencerBakeRecorder> & InOwner)
```

AST · строки 543–555

```
545 Если (InOwner.IsValid())
547   Перебор — for (TWeakObjectPtr< UMovieSceneSignedObject>& SignedObject : InSignedObjects)
549     Если (SignedObject.IsValid())
551       Вызывает SignedObjectsToTrack.AddObject(SignedObject.Get(), InOwner)
```

<a id="sym-1061389"></a>

## UE::Sequencer::FSequencerBaker::RemoveSignedObjectsFromTrack

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 557 · function

```
void UE::Sequencer::FSequencerBaker::RemoveSignedObjectsFromTrack(TArray<TWeakObjectPtr<UMovieSceneSignedObject>> & InSignedObjects,TSharedPtr<ISequencerBakeRecorder> & InOwner)
```

AST · строки 557–569

```
559 Если (InOwner.IsValid())
561   Перебор — for (TWeakObjectPtr< UMovieSceneSignedObject>& SignedObject : InSignedObjects)
563     Если (SignedObject.IsValid())
565       Вызывает SignedObjectsToTrack.RemoveObject(SignedObject.Get(), InOwner)
```

<a id="sym-1061390"></a>

## UE::Sequencer::FSequencerBaker::AddExtraRecordersToBake

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 571 · function

```
void UE::Sequencer::FSequencerBaker::AddExtraRecordersToBake(const TArray<TSharedPtr<ISequencerBakeRecorder>> & InExtraRecorders)
```

AST · строки 571–581

```
573 Перебор — for (const TSharedPtr< ISequencerBakeRecorder>& Extra : InExtraRecorders)
575   Если (Extra.IsValid())
577     Вызывает BakingRecorders.Add(Extra)
578     Записывает в bNeedsBaking значение true
```

<a id="sym-1061391"></a>

## UE::Sequencer::FSequencerBaker::AddRecorderToBake

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 583 · function

```
bool UE::Sequencer::FSequencerBaker::AddRecorderToBake(TSharedPtr<ISequencerBakeRecorder> & InRecorder)
```

AST · строки 583–592

```
585 Если (Recorders.Contains(InRecorder->GetHash()) && BakingRecorders.Contains(InRecorder) == false)
587   Вызывает BakingRecorders.Add(InRecorder)
588   Записывает в bNeedsBaking значение true
589   Возвращает true
591 Возвращает false
```

<a id="sym-1061392"></a>

## UE::Sequencer::FSequencerBaker::AddRecorder

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 594 · function

```
void UE::Sequencer::FSequencerBaker::AddRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder,const UE::AIE::ISequencerBaker::FRecorderOptions & Options)
```

AST · строки 594–611

```
596 Если (InRecorder.IsValid())
598   Вызывает Recorders.Add(InRecorder->GetHash(),InRecorder)
599   Вызывает InRecorder->ReadyToBake()
601   Если (Options.DelayBeforeStart > BakeInterval.DelayBeforeStart)
603     Записывает в BakeInterval.DelayBeforeStart значение Options.DelayBeforeStart
605   Если (Options.WarmupFrames > BakeInterval.WarmupFrames)
607     Записывает в BakeInterval.WarmupFrames значение Options.WarmupFrames
609   Вызывает OnAddBakeRecorder.Broadcast(InRecorder.Get())
```

<a id="sym-1061393"></a>

## UE::Sequencer::FSequencerBaker::RemoveRecorder

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 613 · function

```
void UE::Sequencer::FSequencerBaker::RemoveRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder)
```

AST · строки 613–633

```
615 Если (InRecorder.IsValid())
617   Вызывает Recorders.Remove(InRecorder->GetHash())
618   Вызывает OnRemoveBakeRecorder.Broadcast(InRecorder.Get())
620 Если (BakingRecorders.Contains(InRecorder))
622   Если (InRecorder.IsValid())
624     Вызывает InRecorder->BakeCancelled()
625     Вызывает InRecorder->RemovedFromBake()
627   Вызывает BakingRecorders.Remove(InRecorder)
628   Если (BakingRecorders.Num() == 0)
630     Вызывает CancelBake()
```

<a id="sym-1061394"></a>

## UE::Sequencer::FSequencerBaker::IsolateRecorderWithGuid

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 635 · function

```
void UE::Sequencer::FSequencerBaker::IsolateRecorderWithGuid(FGuid InGuid,bool bIsolate)
```

AST · строки 635–647

```
637 Перебор — for (TPair<uint32, TSharedPtr < ISequencerBakeRecorder>>& Pair : Recorders)
639   Если (Pair.Value.IsValid())
641     Если (Pair.Value->HasSequencerBinding(InGuid))
643       Вызывает Pair.Value->IsolateBakeResult(bIsolate)
```

<a id="sym-1061395"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::SetFromSequencer

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 649 · function

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::SetFromSequencer(ISequencer * InSequencer)
```

Границы Ctags · строки 649–665

```
651 Если (InSequencer && InSequencer->GetFocusedMovieSceneSequence() && InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
653   Объявляет — FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
654   Объявляет — FFrameRate DisplayRate = InSequencer->GetFocusedDisplayRate();
655   Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = InSequencer->GetSubSequenceRange();
656   Объявляет — TRange<FFrameNumber> Range = OptionalRange.IsSet() ? OptionalRange.GetValue() : InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
657   Если (TimeRange.UpdateIfNeeded(Range, DisplayRate, TickResolution))
659     Вызывает CalculatedFrames.Reset()
660     Вызывает CalculatedFrames.Init(false, TimeRange.NumFrames)
661     Возвращает true
664 Возвращает false
```

<a id="sym-1061396"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::Clear

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 667 · function

```
void UE::Sequencer::FSequencerBaker::FBakeInterval::Clear()
```

Передаёт управление CalculatedFrames.Init с аргументами false, TimeRange.NumFrames. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 667–670

```
669 Вызывает CalculatedFrames.Init(false, TimeRange.NumFrames)
```

<a id="sym-1061397"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::IsFrameCalcuated

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 672 · function

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::IsFrameCalcuated(int32 Index)
```

Границы Ctags · строки 672–679

```
674 Если (Index >= 0 && Index < TimeRange.NumFrames)
676   Возвращает CalculatedFrames[Index]
678 Возвращает false
```

<a id="sym-1061398"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::SetFrameCalculated

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 681 · function

```
void UE::Sequencer::FSequencerBaker::FBakeInterval::SetFrameCalculated(int32 Index)
```

Границы Ctags · строки 681–687

```
683 Если (Index >= 0 && Index < TimeRange.NumFrames)
685   Записывает в CalculatedFrames[Index] значение true
```

<a id="sym-1061399"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::NextFrameToCalculate

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 689 · function

```
int32 UE::Sequencer::FSequencerBaker::FBakeInterval::NextFrameToCalculate()
```

Возвращает результат CalculatedFrames.Find с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 689–692

```
691 Возвращает CalculatedFrames.Find(false)
```

<a id="sym-1061400"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::IsDoneCalculating

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 694 · function

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::IsDoneCalculating() const
```

Границы Ctags · строки 694–698

```
696 Возвращает (TimeRange.NumFrames > 0 && CalculatedFrames.IsEmpty() == false && CalculatedFrames.Find(false) == INDEX_NONE)
```

<a id="sym-1061401"></a>

## UE::Sequencer::GetDisabledArray

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 700 · function

```
TArray<bool> UE::Sequencer::GetDisabledArray(UMovieSceneTrack * Track)
```

AST · строки 700–718

```
702 Объявляет — TArray<bool> IsDisabled;
703 Если (Track)
705   Если (Track->GetMaxRowIndex() == 0)
707     Вызывает IsDisabled.Add(Track->IsEvalDisabled())
709   Иначе
711     Цикл — for (int32 RowIndex = 0; RowIndex <= Track->GetMaxRowIndex(); ++RowIndex)
713       Вызывает IsDisabled.Add(Track->IsRowEvalDisabled(RowIndex))
717 Возвращает IsDisabled
```

<a id="sym-1061402"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddObject

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 720 · function

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddObject(UMovieSceneSignedObject * InObject,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

Границы Ctags · строки 720–748

```
722 Если (InObject)
724   Объявляет — FGuid Signature = InObject->GetSignature();
725   Объявляет — TArray<bool> DisabledArray;
726   Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(InObject))
728     Записывает в DisabledArray значение GetDisabledArray(Track)
730   Если (FSignedObjectState* AlreadyHere = ObjectSignatures.Find(InObject))
733     Если (AlreadyHere->Owners.Contains(Owner) == false)
735       Вызывает AlreadyHere->Guid.Invalidate()
736       Вызывает AlreadyHere->Owners.Add(Owner)
739   Иначе
741     Объявляет — FSignedObjectState State;
742     Вызывает State.Guid.Invalidate()
743     Записывает в State.DisabledArray значение DisabledArray
744     Вызывает State.Owners.Add(Owner)
745     Вызывает ObjectSignatures.Add(InObject, State)
```

<a id="sym-1061403"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveObject

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 750 · function

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveObject(UMovieSceneSignedObject * InObject,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

Границы Ctags · строки 750–763

```
752 Если (InObject)
754   Если (FSignedObjectState* AlreadyHere = ObjectSignatures.Find(InObject))
756     Вызывает AlreadyHere->Owners.Remove(Owner)
757     Если (AlreadyHere->Owners.Num() == 0)
759       Вызывает ObjectSignatures.Remove(InObject)
```

<a id="sym-1061404"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::UpdateSignatures

Source/Editor/MovieSceneTools/Private/Baker/SequencerBaker.cpp, строка 765 · function

```
TArray<TSharedPtr<ISequencerBakeRecorder>> UE::Sequencer::FSequencerBaker::FSignedObjectChanges::UpdateSignatures()
```

Границы Ctags · строки 765–801

```
767 Объявляет — TArray<TSharedPtr<ISequencerBakeRecorder>> ChangedRecorders;
768 Перебор — for (TPair<TWeakObjectPtr<UMovieSceneSignedObject>, FSignedObjectState>& Pair : ObjectSignatures)
770   Если (Pair.Key.IsValid())
772     Объявляет — FGuid Signature = Pair.Key->GetSignature();
774     Если (Signature != Pair.Value.Guid)
776       Объявляет — TArray<bool> DisabledArray;
777       Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(Pair.Key.Get()))
779         Записывает в DisabledArray значение GetDisabledArray(Track)
781       Если (IgnoredObjects.Contains(Pair.Key) == false)
783         Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(Pair.Key.Get()))
785           Записывает в DisabledArray значение GetDisabledArray(Track)
787         Если (DisabledArray.Num() == 0 || DisabledArray == Pair.Value.DisabledArray)
789           Перебор — for (TSharedPtr < ISequencerBakeRecorder>& Owner : Pair.Value.Owners)
791             Вызывает ChangedRecorders.Add(Owner)
795       Записывает в ObjectSignatures[Pair.Key].DisabledArray значение DisabledArray
796       Записывает в ObjectSignatures[Pair.Key].Guid значение Signature
800 Возвращает ChangedRecorders
```

<a id="sym-1061405"></a>

## USequencerBakeSubsystem::Initialize

Source/Editor/MovieSceneTools/Private/Baker/SequencerBakerSubsystem.cpp, строка 17 · function

```
void USequencerBakeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 17–24

```
19 Вызывает Super::Initialize(Collection)
20 Вызывает UE_LOGF(LogMovieScene, Log, "USequencerBakeSubsystem subsystem initialized.")
22 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
23 Записывает в OnSequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated(FOnSequencerCreated::FDelegate::CreateUObject(this, &USequencerBakeSubsystem::OnSequencerCreated))
```

<a id="sym-1061406"></a>

## USequencerBakeSubsystem::Deinitialize

Source/Editor/MovieSceneTools/Private/Baker/SequencerBakerSubsystem.cpp, строка 26 · function

```
void USequencerBakeSubsystem::Deinitialize()
```

AST · строки 26–48

```
28 Перебор — for (TPair<TWeakPtr<ISequencer>, TSharedPtr<UE::Sequencer::FSequencerBaker>>& Pair: Sequencers)
30   Если (Pair.Value.IsValid())
32     Вызывает Pair.Value->Release()
37 Вызывает Sequencers.Reset()
39 Вызывает Super::Deinitialize()
41 Вызывает UE_LOGF(LogMovieScene, Log, "USequencerBakeSubsystem subsystem deinitialized.")
43 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
44 Если (SequencerModulePtr)
46   Вызывает SequencerModulePtr->UnregisterOnSequencerCreated(OnSequencerCreatedHandle)
```

<a id="sym-1061407"></a>

## USequencerBakeSubsystem::OnSequencerCreated

Source/Editor/MovieSceneTools/Private/Baker/SequencerBakerSubsystem.cpp, строка 50 · function

```
void USequencerBakeSubsystem::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

AST · строки 50–60

```
52 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "ULevelSequenceEditorSubsystem::OnSequencerCreated")
54 Объявляет — TSharedPtr<UE::Sequencer::FSequencerBaker> BakerPtr = MakeShared<UE::Sequencer::FSequencerBaker>();
55 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.ToSharedPtr();
56 Вызывает BakerPtr->Initialize(SequencerPtr)
57 Вызывает Sequencers.Add(TWeakPtr<ISequencer>(InSequencer), BakerPtr)
59 Вызывает InSequencer->OnCloseEvent().AddUObject(this, &USequencerBakeSubsystem::OnSequencerClosed)
```

<a id="sym-1061408"></a>

## USequencerBakeSubsystem::OnSequencerClosed

Source/Editor/MovieSceneTools/Private/Baker/SequencerBakerSubsystem.cpp, строка 62 · function

```
void USequencerBakeSubsystem::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 62–73

```
64 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "ULevelSequenceEditorSubsystem::OnSequencerClosed")
66 Вызывает InSequencer.Get().OnCloseEvent().RemoveAll(this)
68 Если (TSharedPtr<UE::Sequencer::FSequencerBaker>* BakerPtr = Sequencers.Find(TWeakPtr<ISequencer>(InSequencer)))
70   Вызывает (*BakerPtr)->Release()
71   Вызывает Sequencers.Remove(TWeakPtr<ISequencer>(InSequencer))
```

<a id="sym-1061409"></a>

## USequencerBakeSubsystem::GetSequencerBaker

Source/Editor/MovieSceneTools/Private/Baker/SequencerBakerSubsystem.cpp, строка 75 · function

```
TSharedPtr<UE::Sequencer::FSequencerBaker> USequencerBakeSubsystem::GetSequencerBaker(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 75–83

```
77 Объявляет — TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerPtr = nullptr;
78 Если (TSharedPtr<UE::Sequencer::FSequencerBaker>* SequencerPtrPtr = Sequencers.Find(TWeakPtr<ISequencer>(InSequencer)))
80   Записывает в SequencerPtr значение *SequencerPtrPtr
82 Возвращает SequencerPtr
```

<a id="sym-1061410"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableActorBindingCustomization.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FMovieSceneSpawnableActorBindingBaseCustomization::MakeInstance(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid)
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FMovieSceneSpawnableActorBindingBaseCustomization(InSequencer, InMovieScene, InBindingGuid))
```

<a id="sym-1061411"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableActorBindingCustomization.cpp, строка 22 · function

```
void FMovieSceneSpawnableActorBindingBaseCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–53

```
24 Вызывает FMovieSceneSpawnableBindingCustomization::CustomizeDetails(DetailBuilder)
26 Записывает в SpawnLevelProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneSpawnableActorBindingBase, LevelName), UMovieSceneSpawnableActorBindingBase::StaticClass())
27 Вызывает SpawnLevelProperty->MarkHiddenByCustomization()
30 Вызывает RefreshComboList()
32 Объявляет — const int32 FoundIndex = LevelNameList.Find(LevelNameComboSelectedName);
33 Объявляет — const TSharedPtr<FString> ComboBoxSelectedItem = LevelNameComboListItems.IsValidIndex(FoundIndex) ? LevelNameComboListItems[FoundIndex] : nullptr;
36 Объявляет — IDetailCategoryBuilder& SectionCategory = DetailBuilder.EditCategory("Actor");
37 Операция — SectionCategory.AddCustomRow(FText()) .NameContent() [ SpawnLevelProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) [ SAssignNew(LevelNameComboBox, STextComboBox) .OptionsSource(&LevelNameComboListItems) .OnSelectionChanged(this, &FMovieSceneSpawnableActorBindingBaseCustomization::OnLevelNameChanged) .InitiallySelectedItem(ComboBoxSelectedItem) .ContentPadding(2.f) ] ]
```

<a id="sym-1061412"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::RefreshComboList

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableActorBindingCustomization.cpp, строка 56 · function

```
void FMovieSceneSpawnableActorBindingBaseCustomization::RefreshComboList()
```

AST · строки 56–108

```
58 Вызывает SpawnLevelProperty->GetValue(LevelNameComboSelectedName)
62 Объявляет — TArray< TSharedPtr< FString > > NewLevelNameComboListItems;
63 Объявляет — TArray< FName > NewLevelNameList;
66 Вызывает NewLevelNameList.Add(FName(NAME_None))
67 Объявляет — FString PersistentLevelString = FText(LOCTEXT("UnrealEd", "Persistent Level")).ToString();
68 Вызывает NewLevelNameComboListItems.Add(MakeShareable(new FString(PersistentLevelString)))
70 Если (SequencerPtr.IsValid())
72   Объявляет — UObject* PlaybackContext = SequencerPtr.Pin()->GetPlaybackContext();
73   Если (!PlaybackContext)
75     Завершает вызов без значения
78   Объявляет — UWorld* World = PlaybackContext->GetWorld();
79   Если (!World)
81     Завершает вызов без значения
84   Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
86     Если (LevelStreaming)
88       Объявляет — FName StreamingLevelName = FPackageName::GetShortFName(LevelStreaming->GetWorldAssetPackageFName());
89       Вызывает NewLevelNameList.Add(StreamingLevelName)
90       Вызывает NewLevelNameComboListItems.Add(MakeShareable(new FString(StreamingLevelName.ToString())))
94   Записывает в LevelNameComboListItems значение NewLevelNameComboListItems
95   Записывает в LevelNameList значение NewLevelNameList
97   Если (LevelNameComboBox.IsValid())
99     Объявляет — int32 FoundIndex = LevelNameList.Find(LevelNameComboSelectedName);
100     Объявляет — TSharedPtr<FString> ComboItem = LevelNameComboListItems[FoundIndex];
102     Вызывает LevelNameComboBox->SetSelectedItem(ComboItem)
103     Вызывает LevelNameComboBox->SetToolTipText(FText::FromString(*ComboItem))
104     Вызывает LevelNameComboBox->RefreshOptions()
```

<a id="sym-1061413"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::OnLevelNameChanged

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableActorBindingCustomization.cpp, строка 110 · function

```
void FMovieSceneSpawnableActorBindingBaseCustomization::OnLevelNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 110–127

```
113 Если (SelectInfo != ESelectInfo::Direct)
115   Объявляет — int32 ItemIndex = LevelNameComboListItems.Find(NewSelection);
116   Если (ItemIndex != INDEX_NONE)
118     Записывает в LevelNameComboSelectedName значение LevelNameList[ItemIndex]
119     Если (LevelNameComboBox.IsValid())
121       Вызывает LevelNameComboBox->SetToolTipText(FText::FromString(*NewSelection))
124     Вызывает ensure(SpawnLevelProperty->SetValue(LevelNameComboSelectedName.ToString()) == FPropertyAccess::Result::Success)
```

<a id="sym-1061414"></a>

## FMovieSceneSpawnableBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableBindingCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FMovieSceneSpawnableBindingCustomization::MakeInstance(UMovieScene * InMovieScene,FGuid InBindingGuid)
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FMovieSceneSpawnableBindingCustomization(InMovieScene, InBindingGuid))
```

<a id="sym-1061415"></a>

## FMovieSceneSpawnableBindingCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableBindingCustomization.cpp, строка 27 · function

```
void FMovieSceneSpawnableBindingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–31

```
29 Записывает в SpawnOwnershipProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneSpawnableBindingBase, SpawnOwnership), UMovieSceneSpawnableBindingBase::StaticClass())
30 Вызывает SpawnOwnershipProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FMovieSceneSpawnableBindingCustomization::OnSpawnOwnershipChanged))
```

<a id="sym-1061416"></a>

## FMovieSceneSpawnableBindingCustomization::OnSpawnOwnershipChanged

Source/Editor/MovieSceneTools/Private/Bindings/MovieSceneSpawnableBindingCustomization.cpp, строка 33 · function

```
void FMovieSceneSpawnableBindingCustomization::OnSpawnOwnershipChanged()
```

AST · строки 33–71

```
35 Объявляет — ESpawnOwnership* SpawnOwnership = nullptr;
36 Объявляет — TArray<void*> RawData;
37 Если (MovieScene && BindingGuid.IsValid() && SpawnOwnershipProperty.IsValid())
39   Вызывает SpawnOwnershipProperty->AccessRawData(RawData)
40   Если (RawData.Num() > 0)
42     Записывает в SpawnOwnership значение (ESpawnOwnership*)(RawData[0])
44     Вызывает MovieScene->Modify()
47     Объявляет — EMovieSceneCompletionMode NewCompletionMode = *SpawnOwnership == ESpawnOwnership::InnerSequence ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::KeepState;
50     Объявляет — UMovieSceneBindingLifetimeTrack* BindingLifetimeTrack = MovieScene->FindTrack<UMovieSceneBindingLifetimeTrack>(BindingGuid);
51     Если (BindingLifetimeTrack)
53       Перебор — for (UMovieSceneSection* Section : BindingLifetimeTrack->GetAllSections())
55         Вызывает Section->Modify()
56         Записывает в Section->EvalOptions.CompletionMode значение NewCompletionMode
60     Объявляет — UMovieSceneSpawnTrack* SpawnTrack = MovieScene->FindTrack<UMovieSceneSpawnTrack>(BindingGuid);
61     Если (SpawnTrack)
63       Перебор — for (UMovieSceneSection* Section : SpawnTrack->GetAllSections())
65         Вызывает Section->Modify()
66         Записывает в Section->EvalOptions.CompletionMode значение NewCompletionMode
```

<a id="sym-1061417"></a>

## UE::MovieSceneTools::ENUM_CLASS_FLAGS

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 31 · prototype

```
UE::MovieSceneTools::ENUM_CLASS_FLAGS(EMovieSceneCurveCacheChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1061418"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::FMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 43 · prototype

```
UE::MovieSceneTools::FMovieSceneCachedCurve::FMovieSceneCachedCurve(const FCurveModelID & InCurveModelID)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061453)

<a id="sym-1061419"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::~FMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 44 · prototype

```
UE::MovieSceneTools::FMovieSceneCachedCurve::~FMovieSceneCachedCurve()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061454)

<a id="sym-1061420"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::Initialize

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 47 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::Initialize(TWeakPtr<const FCurveEditor> WeakCurveEditor)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061455)

Комментарий исходника

```
Initializes the cached curve
```

<a id="sym-1061421"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::HasChanged

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 50 · function

```
bool UE::MovieSceneTools::FMovieSceneCachedCurve::HasChanged() const
```

Результат определяет оператор != для левого операнда Flags и правого операнда EMovieSceneCurveCacheChangeFlags::None.

AST · строки 50–50

```
50 Возвращает Flags != EMovieSceneCurveCacheChangeFlags::None
```

<a id="sym-1061422"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 53 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCachedCurve(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061456)

Комментарий исходника

```
Updates the cached curve data. Doesn't draw the curve
```

<a id="sym-1061423"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 56 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawCachedCurve()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061457)

Комментарий исходника

```
Draws the cached curve to the actual draw params
```

<a id="sym-1061424"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetID

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 59 · function

```
const FCurveModelID & UE::MovieSceneTools::FMovieSceneCachedCurve::GetID() const
```

Границы Ctags · строки 59–59

```
59 Возвращает CurveModelID
```

<a id="sym-1061425"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetScreenSpace

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 62 · function

```
const FCurveEditorScreenSpace & UE::MovieSceneTools::FMovieSceneCachedCurve::GetScreenSpace() const
```

Границы Ctags · строки 62–62

```
62 Возвращает ScreenSpace
```

<a id="sym-1061426"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetTickResolution

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 65 · function

```
const FFrameRate & UE::MovieSceneTools::FMovieSceneCachedCurve::GetTickResolution() const
```

Границы Ctags · строки 65–65

```
65 Возвращает TickResolution
```

<a id="sym-1061427"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetStartingIndex

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 68 · function

```
int32 UE::MovieSceneTools::FMovieSceneCachedCurve::GetStartingIndex() const
```

AST · строки 68–68

```
68 Возвращает StartingIndex
```

<a id="sym-1061428"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetEndingIndex

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 71 · function

```
int32 UE::MovieSceneTools::FMovieSceneCachedCurve::GetEndingIndex() const
```

AST · строки 71–71

```
71 Возвращает EndingIndex
```

<a id="sym-1061429"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetTimes

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 74 · function

```
TArray<const FFrameNumber> UE::MovieSceneTools::FMovieSceneCachedCurve::GetTimes() const
```

AST · строки 74–74

```
74 Возвращает Times
```

<a id="sym-1061430"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetValues

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 77 · function

```
TArray<const ChannelValueType> UE::MovieSceneTools::FMovieSceneCachedCurve::GetValues() const
```

AST · строки 77–77

```
77 Возвращает Values
```

<a id="sym-1061431"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetTimeThreshold

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 80 · function

```
double UE::MovieSceneTools::FMovieSceneCachedCurve::GetTimeThreshold() const
```

AST · строки 80–80

```
80 Возвращает FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerInput())
```

<a id="sym-1061432"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetValueThreshold

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 83 · function

```
double UE::MovieSceneTools::FMovieSceneCachedCurve::GetValueThreshold() const
```

AST · строки 83–83

```
83 Возвращает FMath::Max(0.0001, 1.0 / ScreenSpace.PixelsPerOutput())
```

<a id="sym-1061433"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetPiecewiseCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 86 · function

```
const TSharedPtr<UE::MovieScene::FPiecewiseCurve> & UE::MovieSceneTools::FMovieSceneCachedCurve::GetPiecewiseCurve() const
```

Границы Ctags · строки 86–86

```
86 Возвращает PiecewiseCurve
```

<a id="sym-1061434"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetInterpolatingPointsHash

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 89 · prototype

```
uint32 UE::MovieSceneTools::FMovieSceneCachedCurve::GetInterpolatingPointsHash() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061458)

Комментарий исходника

```
IMovieSceneCachedCurve interface
```

<a id="sym-1061435"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetDrawParamsHandle

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 90 · prototype

```
const UE::CurveEditor::FCurveDrawParamsHandle & UE::MovieSceneTools::FMovieSceneCachedCurve::GetDrawParamsHandle() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061459)

<a id="sym-1061436"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateScreenSpace

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 98 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateScreenSpace(const FCurveEditorScreenSpace & NewScreenSpace)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061460)

Комментарий исходника

```
Updates the cached screen space
```

<a id="sym-1061437"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTickResolution

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 101 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTickResolution(const FFrameRate & NewTickResolution)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061461)

Комментарий исходника

```
Updates the cached tick resolution
```

<a id="sym-1061438"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateInputDisplayOffset

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 104 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateInputDisplayOffset(const double NewInputDisplayOffset)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061462)

Комментарий исходника

```
Updates the cached input display offset
```

<a id="sym-1061439"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateSelection

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 107 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateSelection(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061463)

Комментарий исходника

```
Updates the cached selection
```

<a id="sym-1061440"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTangentVisibility

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 110 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTangentVisibility(const ECurveEditorTangentVisibility NewTangentVisibility)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061464)

Комментарий исходника

```
Updates the tangent visiblity
```

<a id="sym-1061441"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 113 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061465)

Комментарий исходника

```
Updates cached curve data such as keys, values, key handles and key attributes
```

<a id="sym-1061442"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdatePrePostInfinityExtrapolation

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 116 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdatePrePostInfinityExtrapolation(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061467)

Комментарий исходника

```
Updates the cached pre and post inifinity extrapolation
```

<a id="sym-1061443"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdateKeyDrawInfos

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 119 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdateKeyDrawInfos(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061468)

Комментарий исходника

```
Updates key draw info depending on flags
```

<a id="sym-1061444"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdatePiecewiseCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 122 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdatePiecewiseCurve(const FMovieSceneUpdateCachedCurveData<ChannelType> & Data)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061469)

Комментарий исходника

```
Updates the piecewise cuve depending on flags
```

<a id="sym-1061445"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 128 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve(const ChannelType & Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061470)

Комментарий исходника

```
When the curve is being edited interactively, paints the visible part synchronous. 
When curve data changed in any way, paints the whole range of the curve async.
```

<a id="sym-1061446"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawInterpolatingPointsFromFullRange

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 131 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawInterpolatingPointsFromFullRange()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061472)

Комментарий исходника

```
Draws the interpolating points from the currently cached full range interpolating points
```

<a id="sym-1061447"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPreInfinityInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 134 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPreInfinityInterpolatingPoints()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061473)

Комментарий исходника

```
Draws the pre-infinity interpolating points
```

<a id="sym-1061448"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPostInfinityInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 137 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPostInfinityInterpolatingPoints()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061474)

Комментарий исходника

```
Draws the post-infinity interpolating points
```

<a id="sym-1061449"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPreInfinityExtentFast

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 140 · prototype

```
bool UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPreInfinityExtentFast()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061475)

Комментарий исходника

```
Tries to draw a single pre-infinity interpolating point fast
```

<a id="sym-1061450"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPostInfinityExtentFast

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 143 · prototype

```
bool UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPostInfinityExtentFast()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061476)

Комментарий исходника

```
Tries to draw a single post-infinity interpolating point fast
```

<a id="sym-1061451"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawKeys

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 146 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawKeys()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061477)

Комментарий исходника

```
Draws the keys of the curve
```

<a id="sym-1061452"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ApplyDrawParams

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 149 · prototype

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ApplyDrawParams()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061478)

Комментарий исходника

```
Applies the cached draw params to the actual draw params
```

<a id="sym-1061453"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::FMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 233 · function

```
UE::MovieSceneTools::FMovieSceneCachedCurve::FMovieSceneCachedCurve(const FCurveModelID & InCurveModelID)
```

AST · строки 233–237

```
234 Инициализирует — : CurveModelID(InCurveModelID) , ScreenSpace(FVector2D::ZeroVector, 0.0, 1.0, 0.0, 1.0) , CachedDrawParams(InCurveModelID)
237 Пустое тело функции.
```

<a id="sym-1061454"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::~FMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 240 · function

```
UE::MovieSceneTools::FMovieSceneCachedCurve::~FMovieSceneCachedCurve()
```

AST · строки 240–243

```
242 Вызывает FMovieSceneCurveCachePool::Get().Leave(*this)
```

<a id="sym-1061455"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::Initialize

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 246 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::Initialize(TWeakPtr<const FCurveEditor> WeakCurveEditor)
```

AST · строки 246–249

```
248 Вызывает FMovieSceneCurveCachePool::Get().Join(WeakCurveEditor, AsShared())
```

<a id="sym-1061456"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 252 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCachedCurve(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle)
```

AST · строки 252–278

```
254 Записывает в DrawParamsHandle значение CurveDrawParamsHandle
255 Записывает в bInvertInterpolatingPointsY значение UpdateData.bInvertInterpolatingPointsY
257 Записывает в CachedDrawParams.Color значение UpdateData.CurveModel.GetColor()
258 Записывает в CachedDrawParams.Thickness значение UpdateData.CurveModel.GetThickness()
259 Записывает в CachedDrawParams.DashLengthPx значение UpdateData.CurveModel.GetDashLength()
260 Записывает в CachedDrawParams.bKeyDrawEnabled значение UpdateData.CurveModel.IsKeyDrawEnabled()
263 Объявляет — const FFrameNumber StartFrame = (UpdateData.ScreenSpace.GetInputMin() * UpdateData.TickResolution).FloorToFrame();
264 Объявляет — const FFrameNumber EndFrame = (UpdateData.ScreenSpace.GetInputMax() * UpdateData.TickResolution).CeilToFrame();
266 Вызывает UpdateScreenSpace(UpdateData.ScreenSpace)
267 Вызывает UpdateTickResolution(UpdateData.TickResolution)
268 Вызывает UpdateTangentVisibility(UpdateData.CurveEditor.GetSettings()->GetTangentVisibility())
269 Вызывает UpdateInputDisplayOffset(UpdateData.CurveModel.GetInputDisplayOffset())
270 Вызывает UpdateSelection(UpdateData)
271 Вызывает UpdateCurveData(UpdateData, StartFrame, EndFrame)
272 Вызывает UpdatePrePostInfinityExtrapolation(UpdateData, StartFrame, EndFrame)
275 Вызывает ConditionallyUpdateKeyDrawInfos(UpdateData)
276 Вызывает ConditionallyUpdatePiecewiseCurve(UpdateData)
277 Вызывает ConditionallyPaintCurve(UpdateData.Channel)
```

<a id="sym-1061457"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 281 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawCachedCurve()
```

AST · строки 281–297

```
283 Если (Flags == EMovieSceneCurveCacheChangeFlags::None)
286   Вызывает ApplyDrawParams()
288 Иначе
290   Вызывает DrawKeys()
291   Вызывает DrawInterpolatingPointsFromFullRange()
293   Вызывает ApplyDrawParams()
295   Записывает в Flags значение EMovieSceneCurveCacheChangeFlags::None
```

<a id="sym-1061458"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetInterpolatingPointsHash

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 300 · function

```
uint32 UE::MovieSceneTools::FMovieSceneCachedCurve::GetInterpolatingPointsHash() const
```

Возвращает результат FullRangeInterpolation.Hash.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает FullRangeInterpolation.Hash.load()
```

<a id="sym-1061459"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::GetDrawParamsHandle

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 306 · function

```
const UE::CurveEditor::FCurveDrawParamsHandle & UE::MovieSceneTools::FMovieSceneCachedCurve::GetDrawParamsHandle() const
```

Границы Ctags · строки 306–310

```
308 Вызывает check(IsInGameThread())
309 Возвращает DrawParamsHandle
```

<a id="sym-1061460"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateScreenSpace

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 313 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateScreenSpace(const FCurveEditorScreenSpace & NewScreenSpace)
```

AST · строки 313–334

```
315 Объявляет — const bool bScreenPositionChanged = !FMath::IsNearlyEqual(ScreenSpace.GetInputMin(), NewScreenSpace.GetInputMin()) || !FMath::IsNearlyEqual(ScreenSpace.GetInputMax(), NewScreenSpace.GetInputMax()) || !FMath::IsNearlyEqual(ScreenSpace.GetOutputMin(), NewScreenSpace.GetOutputMin()) || !FMath::IsNearlyEqual(ScreenSpace.GetOutputMax(), NewScreenSpace.GetOutputMax());
321 Объявляет — const EMovieSceneCurveCacheChangeFlags ScreenPositionChangedFlag = bScreenPositionChanged ? EMovieSceneCurveCacheChangeFlags::ChangedPosition : EMovieSceneCurveCacheChangeFlags::None;
323 Объявляет — const bool bScreenSizeChanged = !FMath::IsNearlyEqual(ScreenSpace.PixelsPerInput(), NewScreenSpace.PixelsPerInput()) || !FMath::IsNearlyEqual(ScreenSpace.PixelsPerOutput(), NewScreenSpace.PixelsPerOutput());
327 Объявляет — const EMovieSceneCurveCacheChangeFlags ScreenSizeChangedFlag = bScreenSizeChanged ? EMovieSceneCurveCacheChangeFlags::ChangedSize : EMovieSceneCurveCacheChangeFlags::None;
329 Если (bScreenPositionChanged || bScreenSizeChanged)
331   Записывает в ScreenSpace значение NewScreenSpace
332   Вызывает Flags.store(Flags.load() | ScreenPositionChangedFlag | ScreenSizeChangedFlag)
```

<a id="sym-1061461"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTickResolution

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 337 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTickResolution(const FFrameRate & NewTickResolution)
```

AST · строки 337–344

```
339 Если (TickResolution != NewTickResolution)
341   Записывает в TickResolution значение NewTickResolution
342   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedPosition | EMovieSceneCurveCacheChangeFlags::ChangedSize)
```

<a id="sym-1061462"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateInputDisplayOffset

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 347 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateInputDisplayOffset(const double NewInputDisplayOffset)
```

AST · строки 347–354

```
349 Если (InputDisplayOffset != NewInputDisplayOffset)
351   Записывает в InputDisplayOffset значение NewInputDisplayOffset
352   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedPosition)
```

<a id="sym-1061463"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateSelection

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 357 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateSelection(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData)
```

AST · строки 357–370

```
359 Объявляет — const FKeyHandleSet* SelectionPtr = UpdateData.CurveEditor.GetSelection().FindForCurve(CurveModelID);
360 Объявляет — const FKeyHandleSet NewSelection = SelectionPtr ? *SelectionPtr : FKeyHandleSet();
362 Объявляет — const TArrayView<const FKeyHandle> SelectedKeyHandles = Selection.AsArray();
363 Объявляет — const TArrayView<const FKeyHandle> NewSelectedKeyHandles = NewSelection.AsArray();
364 Если (SelectedKeyHandles.Num() != NewSelectedKeyHandles.Num() || FMemory::Memcmp(SelectedKeyHandles.GetData(), NewSelectedKeyHandles.GetData(), SelectedKeyHandles.Num()) != 0)
367   Записывает в Selection значение NewSelection
368   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedSelection)
```

<a id="sym-1061464"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTangentVisibility

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 373 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateTangentVisibility(const ECurveEditorTangentVisibility NewTangentVisibility)
```

AST · строки 373–381

```
375 Если (!TangentVisibility.IsSet() || TangentVisibility.GetValue() != NewTangentVisibility)
377   Записывает в TangentVisibility значение NewTangentVisibility
379   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedTangentVisibility)
```

<a id="sym-1061465"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 384 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame)
```

AST · строки 384–454

```
387 Объявляет — const double NewDefaultValue = UpdateData.Channel.GetDefault().IsSet() ? UpdateData.Channel.GetDefault().GetValue() : 0.0;
388 Если (DefaultValue != NewDefaultValue)
390   Записывает в DefaultValue значение NewDefaultValue
392   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
396 Если (Times != UpdateData.Times)
398   Записывает в Times значение UpdateData.Times
400   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
404 Если (Values != UpdateData.Values)
406   Записывает в Values значение UpdateData.Values
408   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
412 Объявляет — TArray<FKeyHandle> NewKeyHandles = UpdateData.CurveModel.GetAllKeys();
413 Если (KeyHandles != NewKeyHandles)
415   Записывает в KeyHandles значение NewKeyHandles
417   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
421 Объявляет — TArray<FKeyAttributes> NewKeyAttributes;
422 Вызывает NewKeyAttributes.SetNum(KeyHandles.Num())
424 Вызывает UpdateData.CurveModel.GetKeyAttributes(KeyHandles, NewKeyAttributes)
426 Если (KeyAttributes != NewKeyAttributes)
428   Записывает в KeyAttributes значение NewKeyAttributes
430   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
434 Объявляет — const int32 NewStartingIndex = UpdateData.Times.IsEmpty() ? INDEX_NONE : Algo::LowerBound(UpdateData.Times, StartFrame);
435 Объявляет — const int32 NewEndingIndex = [&UpdateData, &EndFrame, this]() { int32 UpperBoundIndex = UpdateData.Times.IsEmpty() ? INDEX_NONE : Algo::UpperBound(UpdateData.Times, EndFrame) - 1; UpperBoundIndex = FMath::Min(UpperBoundIndex, Times.Num() - 1); UpperBoundIndex = FMath::Min(UpperBoundIndex, Values.Num() - 1); UpperBoundIndex = FMath::Min(UpperBoundIndex, KeyHandles.Num() - 1); UpperBoundIndex = FMath::Min(UpperBoundIndex, KeyAttributes.Num() - 1); return UpperBoundIndex; }();
446 Если (StartingIndex != NewStartingIndex || EndingIndex != NewEndingIndex)
449   Записывает в StartingIndex значение NewStartingIndex
450   Записывает в EndingIndex значение NewEndingIndex
452   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedKeyIndices)
```

<a id="sym-1061466"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData::__anon1fe989f70102

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 436 · function

```
UE::MovieSceneTools::FMovieSceneCachedCurve::UpdateCurveData::__anon1fe989f70102()
```

Лямбда AST · строки 436–444

```
435 Захват лямбды — [&UpdateData, &EndFrame, this]
437 Объявляет — int32 UpperBoundIndex = UpdateData.Times.IsEmpty() ? INDEX_NONE : Algo::UpperBound(UpdateData.Times, EndFrame) - 1;
438 Записывает в UpperBoundIndex значение FMath::Min(UpperBoundIndex, Times.Num() - 1)
439 Записывает в UpperBoundIndex значение FMath::Min(UpperBoundIndex, Values.Num() - 1)
440 Записывает в UpperBoundIndex значение FMath::Min(UpperBoundIndex, KeyHandles.Num() - 1)
441 Записывает в UpperBoundIndex значение FMath::Min(UpperBoundIndex, KeyAttributes.Num() - 1)
443 Возвращает UpperBoundIndex
```

<a id="sym-1061467"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::UpdatePrePostInfinityExtrapolation

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 457 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::UpdatePrePostInfinityExtrapolation(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame)
```

AST · строки 457–470

```
459 Объявляет — const ERichCurveExtrapolation NewPreInfinityExtrapolation = UpdateData.Channel.PreInfinityExtrap;
460 Объявляет — const ERichCurveExtrapolation NewPostInfinityExtrapolation = UpdateData.Channel.PostInfinityExtrap;
462 Если (FullRangeInterpolation.PreInfinityExtrapolation != NewPreInfinityExtrapolation || FullRangeInterpolation.PostInfinityExtrapolation != NewPostInfinityExtrapolation)
465   Записывает в FullRangeInterpolation.PreInfinityExtrapolation значение NewPreInfinityExtrapolation
466   Записывает в FullRangeInterpolation.PostInfinityExtrapolation значение NewPostInfinityExtrapolation
468   Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedCurveData)
```

<a id="sym-1061468"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdateKeyDrawInfos

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 473 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdateKeyDrawInfos(const FMovieSceneUpdateCachedCurveData<ChannelType> & UpdateData)
```

AST · строки 473–531

```
475 Объявляет — const bool bNeedsUpdate = EnumHasAnyFlags(Flags.load(), EMovieSceneCurveCacheChangeFlags::ChangedCurveData | EMovieSceneCurveCacheChangeFlags::ChangedSelection | EMovieSceneCurveCacheChangeFlags::ChangedTangentVisibility);
480 Если (bNeedsUpdate)
482   Вызывает UpdateData.CurveModel.GetKeyDrawInfo(ECurvePointType::ArriveTangent, FKeyHandle::Invalid(), CachedDrawParams.ArriveTangentDrawInfo)
483   Вызывает UpdateData.CurveModel.GetKeyDrawInfo(ECurvePointType::LeaveTangent, FKeyHandle::Invalid(), CachedDrawParams.LeaveTangentDrawInfo)
485   Вызывает KeyDrawInfos.Reset(KeyHandles.Num())
486   Цикл — for (int32 DataIndex = 0; DataIndex < KeyHandles.Num(); DataIndex++)
488     Объявляет — const FKeyHandle& KeyHandle = KeyHandles[DataIndex];
491     Объявляет — FKeyDrawInfo KeyDrawInfo;
492     Вызывает UpdateData.CurveModel.GetKeyDrawInfo(ECurvePointType::Key, KeyHandle, KeyDrawInfo)
495     Объявляет — const FKeyAttributes* KeyAttributesPtr = nullptr;
496     Если (KeyAttributes.IsValidIndex(DataIndex))
498       Операция — static_assert(static_cast<int32>(ECurveEditorTangentVisibility::Num) == 4, "Update drawing algorithm");
499       Объявляет — const bool bSelectedKeys = TangentVisibility == ECurveEditorTangentVisibility::SelectedKeys && Selection.Contains(KeyHandle, ECurvePointType::Any);
501       Объявляет — const bool bUserTangents = TangentVisibility == ECurveEditorTangentVisibility::UserTangents && KeyAttributes[DataIndex].HasTangentMode() && (KeyAttributes[DataIndex].GetTangentMode() == RCTM_User || KeyAttributes[DataIndex].GetTangentMode() == RCTM_Break);
504       Объявляет — const bool bAllTangents = TangentVisibility == ECurveEditorTangentVisibility::AllTangents;
506       Если (bSelectedKeys || bUserTangents || bAllTangents)
508         Записывает в KeyAttributesPtr значение &KeyAttributes[DataIndex]
512     Объявляет — TOptional<FKeyDrawInfo> ArriveTangentDrawInfo;
513     Если (KeyAttributesPtr && KeyAttributesPtr->HasArriveTangent())
515       Объявляет — FKeyDrawInfo NewArriveTangentDrawInfo;
516       Вызывает UpdateData.CurveModel.GetKeyDrawInfo(ECurvePointType::ArriveTangent, KeyHandle, NewArriveTangentDrawInfo)
517       Записывает в ArriveTangentDrawInfo значение NewArriveTangentDrawInfo
520     Объявляет — TOptional<FKeyDrawInfo> LeaveTangentDrawInfo;
521     Если (KeyAttributesPtr && KeyAttributesPtr->HasLeaveTangent())
523       Объявляет — FKeyDrawInfo NewLeaveTangentDrawInfo;
524       Вызывает UpdateData.CurveModel.GetKeyDrawInfo(ECurvePointType::ArriveTangent, KeyHandle, NewLeaveTangentDrawInfo)
525       Записывает в LeaveTangentDrawInfo значение NewLeaveTangentDrawInfo
528     Вызывает KeyDrawInfos.Emplace(KeyDrawInfo, ArriveTangentDrawInfo, LeaveTangentDrawInfo)
```

<a id="sym-1061469"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdatePiecewiseCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 534 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyUpdatePiecewiseCurve(const FMovieSceneUpdateCachedCurveData<ChannelType> & Data)
```

AST · строки 534–541

```
536 Если (EnumHasAnyFlags(Flags.load(), EMovieSceneCurveCacheChangeFlags::ChangedCurveData))
538   Объявляет — constexpr bool bWithPreAndPostInfinityExtrap = false;
539   Записывает в PiecewiseCurve значение MakeShared<UE::MovieScene::FPiecewiseCurve>(Data.Channel.AsPiecewiseCurve(bWithPreAndPostInfinityExtrap))
```

<a id="sym-1061470"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 544 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve(const ChannelType & Channel)
```

AST · строки 544–639

```
547 Объявляет — const bool bCurveIsBeingEdited = EnumHasAnyFlags(Flags.load(), EMovieSceneCurveCacheChangeFlags::ChangedCurveData);
548 Объявляет — const bool bZooming = EnumHasAnyFlags(Flags.load(), EMovieSceneCurveCacheChangeFlags::ChangedSize);
549 Объявляет — const bool bInteractive = bCurveIsBeingEdited || bZooming;
550 Если (!bInteractive)
552   Завершает вызов без значения
558 Если (Times.IsEmpty() || Values.IsEmpty())
560   Вызывает FullRangeInterpolation.KeyOffsets.Reset()
561   Вызывает FullRangeInterpolation.Points.Reset()
562   Записывает в FullRangeInterpolation.Hash значение 0
564   Завершает вызов без значения
566 Иначе
566   Если (Times.Num() == 1 || Values.Num() == 1)
568     Объявляет — const double Sign = bInvertInterpolatingPointsY ? -1.0 : 1.0;
570     Записывает в FullRangeInterpolation.KeyOffsets значение { 0 }
572     Вызывает FullRangeInterpolation.Points.Reset()
573     Вызывает FullRangeInterpolation.Points.Emplace(Times[0].Value, Sign * Values[0].Value)
575     Объявляет — const int32 X = Times[0].Value;
576     Объявляет — const int32 Y = FMath::RoundToInt32(Sign * Values[0].Value);
577     Записывает в FullRangeInterpolation.Hash значение HashCombine(X, Y)
579     Завершает вызов без значения
583 Объявляет — const double StartTimeSeconds = ScreenSpace.GetInputMin();
584 Объявляет — const double EndTimeSeconds = ScreenSpace.GetInputMax();
585 Объявляет — const double TimeThreshold = GetTimeThreshold();
586 Объявляет — const double ValueThreshold = GetValueThreshold();
588 Объявляет — TArray<TTuple<double, double>> InteractiveInterpolatingPoints;
589 Вызывает Channel.PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, TickResolution, InteractiveInterpolatingPoints)
591 Вызывает CachedDrawParams.InterpolatingPoints.Reset()
592 Вызывает CachedDrawParams.InterpolatingPoints.Reserve(InteractiveInterpolatingPoints.Num())
595 Объявляет — const double Sign = bInvertInterpolatingPointsY ? -1.0 : 1.0;
596 Перебор — for (const TTuple<double, double>& Point : InteractiveInterpolatingPoints)
598   Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(Point.Get<0>() + InputDisplayOffset), ScreenSpace.ValueToScreen(Sign * Point.Get<1>()) )
605 Вызывает DrawKeys()
606 Вызывает ApplyDrawParams()
608 Записывает в Flags значение EMovieSceneCurveCacheChangeFlags::None
611 Объявляет — const TSharedRef<FMovieSceneInterpolatingPointsDrawTask<ChannelType>> Task = MakeShared<FMovieSceneInterpolatingPointsDrawTask<ChannelType>>( SharedThis(this), bInvertInterpolatingPointsY, [WeakThis = AsWeak(), this](TArray<FVector2D> NewInterpolatingPoints, TArray<int32> NewKeyOffsets) { if (!WeakThis.IsValid()) { return; } const FScopeLock Lock(&LockInterpolatingPoints); FullRangeInterpolation.Points = NewInterpolatingPoints; FullRangeInterpolation.KeyOffsets = NewKeyOffsets; uint32 Hash = 0; for (FVector2D& InterpolatingPoint : FullRangeInterpolation.Points) { const int32 X = FMath::RoundToInt32(InterpolatingPoint.X); const int32 Y = FMath::RoundToInt32(InterpolatingPoint.Y); Hash = HashCombine(FullRangeInterpolation.Hash, HashCombine(X, Y)); } FullRangeInterpolation.Hash.store(Hash); Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedInterpolatingPoints); });
638 Вызывает FMovieSceneCurveCachePool::Get().AddTask(SharedThis(this), Task)
```

<a id="sym-1061471"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve::__anon1fe989f70202

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 615 · function

```
UE::MovieSceneTools::FMovieSceneCachedCurve::ConditionallyPaintCurve::__anon1fe989f70202(TArray<FVector2D> NewInterpolatingPoints, TArray<int32> NewKeyOffsets)
```

Лямбда AST · строки 615–636

```
614 Захват лямбды — [WeakThis = AsWeak(), this]
616 Если (!WeakThis.IsValid())
618   Завершает вызов без значения
621 Объявляет — const FScopeLock Lock(&LockInterpolatingPoints);
623 Записывает в FullRangeInterpolation.Points значение NewInterpolatingPoints
624 Записывает в FullRangeInterpolation.KeyOffsets значение NewKeyOffsets
626 Объявляет — uint32 Hash = 0;
627 Перебор — for (FVector2D& InterpolatingPoint : FullRangeInterpolation.Points)
629   Объявляет — const int32 X = FMath::RoundToInt32(InterpolatingPoint.X);
630   Объявляет — const int32 Y = FMath::RoundToInt32(InterpolatingPoint.Y);
631   Записывает в Hash значение HashCombine(FullRangeInterpolation.Hash, HashCombine(X, Y))
633 Вызывает FullRangeInterpolation.Hash.store(Hash)
635 Вызывает Flags.store(Flags.load() | EMovieSceneCurveCacheChangeFlags::ChangedInterpolatingPoints)
```

<a id="sym-1061472"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawInterpolatingPointsFromFullRange

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 642 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawInterpolatingPointsFromFullRange()
```

AST · строки 642–711

```
644 Объявляет — const FScopeLock Lock(&LockInterpolatingPoints);
646 Вызывает CachedDrawParams.InterpolatingPoints.Reset(FullRangeInterpolation.Points.Num() + 2)
648 Если (FullRangeInterpolation.Points.Num() < 2)
650   Вызывает DrawPreInfinityInterpolatingPoints()
651   Вызывает DrawPostInfinityInterpolatingPoints()
653 Иначе
653   Если (!FullRangeInterpolation.KeyOffsets.IsValidIndex(StartingIndex) && !FullRangeInterpolation.KeyOffsets.IsValidIndex(EndingIndex))
656     Объявляет — const bool bHasKeyBefore = FullRangeInterpolation.KeyOffsets.IsValidIndex(StartingIndex - 1);
657     Если (!bHasKeyBefore)
659       Вызывает DrawPreInfinityInterpolatingPoints()
662     Объявляет — const bool bHasKeyAfter = FullRangeInterpolation.KeyOffsets.IsValidIndex(EndingIndex + 1);
664     Если (!bHasKeyAfter)
666       Вызывает DrawPostInfinityInterpolatingPoints()
669   Иначе
671     Объявляет — const bool bHasKeyBefore = FullRangeInterpolation.KeyOffsets.IsValidIndex(StartingIndex - 1);
672     Объявляет — const bool bHasKeyAfter = FullRangeInterpolation.KeyOffsets.IsValidIndex(EndingIndex + 1);
675     Если (!bHasKeyBefore)
677       Вызывает DrawPreInfinityInterpolatingPoints()
680     Если (FullRangeInterpolation.KeyOffsets.IsValidIndex(StartingIndex) && FullRangeInterpolation.KeyOffsets.IsValidIndex(EndingIndex))
684       Объявляет — const int32 DataIndex = bHasKeyBefore ? FullRangeInterpolation.KeyOffsets[StartingIndex - 1] : FullRangeInterpolation.KeyOffsets[StartingIndex];
689       Объявляет — const int32 InterpolatingPointsDataSize = bHasKeyAfter ? FullRangeInterpolation.KeyOffsets[EndingIndex + 1] - DataIndex + 1 : FullRangeInterpolation.KeyOffsets[EndingIndex] - DataIndex + 1;
694       Вызывает check(FullRangeInterpolation.Points.IsValidIndex(DataIndex) && FullRangeInterpolation.Points.Num() >= DataIndex + InterpolatingPointsDataSize)
696       Объявляет — const TArrayView<FVector2D> InterpolatingPointsView(FullRangeInterpolation.Points.GetData() + DataIndex, InterpolatingPointsDataSize);
697       Перебор — for (const FVector2D& InterpolatingPoint : InterpolatingPointsView)
699         Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(InterpolatingPoint.X + InputDisplayOffset), ScreenSpace.ValueToScreen(InterpolatingPoint.Y))
706     Если (!bHasKeyAfter)
708       Вызывает DrawPostInfinityInterpolatingPoints()
```

<a id="sym-1061473"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPreInfinityInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 714 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPreInfinityInterpolatingPoints()
```

AST · строки 714–790

```
716 Если (TryDrawPreInfinityExtentFast())
718   Завершает вызов без значения
721 Объявляет — const FScopeLock Lock(&LockInterpolatingPoints);
723 Если (FullRangeInterpolation.Points.IsEmpty())
725   Завершает вызов без значения
728 Если (FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate)
732   Объявляет — const double InfinityOffset = FullRangeInterpolation.Points[0].X + InputDisplayOffset - ScreenSpace.GetInputMin();
733   Если (InfinityOffset < 0.0)
736     Завершает вызов без значения
739   Объявляет — const double Duration = FullRangeInterpolation.Points.Last().X - FullRangeInterpolation.Points[0].X;
740   Если (FMath::IsNearlyEqual(Duration, 0.0))
743     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMin()), ScreenSpace.ValueToScreen(FullRangeInterpolation.Points[0].Y))
747     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(FullRangeInterpolation.Points[0].X), ScreenSpace.ValueToScreen(FullRangeInterpolation.Points[0].Y))
751   Иначе
754     Объявляет — const double StartTime = FullRangeInterpolation.Points[0].X;
755     Объявляет — const double ValueOffset = FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset ? FullRangeInterpolation.Points.Last().Y - FullRangeInterpolation.Points[0].Y : 0.0;
759     Объявляет — const int32 NumIterations = static_cast<int32>(InfinityOffset / Duration) + 1;
760     Цикл — for (int32 Iteration = NumIterations; Iteration > 0; Iteration--)
762       Объявляет — const bool bReverse = FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate && Iteration % 2 != 0;
764       Если (bReverse)
766         Цикл — for (int32 PointIndex = FullRangeInterpolation.Points.Num() - 1; PointIndex >= 0; PointIndex--)
768           Объявляет — const FVector2D& Point = FullRangeInterpolation.Points[PointIndex];
771           Объявляет — const double Time = 2 * StartTime + Duration - Point.X - Duration * Iteration + InputDisplayOffset;
772           Объявляет — const double Value = Point.Y - ValueOffset * Iteration;
774           Вызывает CachedDrawParams.InterpolatingPoints.Emplace(ScreenSpace.SecondsToScreen(Time), ScreenSpace.ValueToScreen(Value))
777       Иначе
779         Перебор — for (const FVector2D& Point : FullRangeInterpolation.Points)
781           Объявляет — const double Time = Point.X - Duration * Iteration + InputDisplayOffset;
782           Объявляет — const double Value = Point.Y - ValueOffset * Iteration;
784           Вызывает CachedDrawParams.InterpolatingPoints.Emplace(ScreenSpace.SecondsToScreen(Time), ScreenSpace.ValueToScreen(Value))
```

<a id="sym-1061474"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPostInfinityInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 793 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawPostInfinityInterpolatingPoints()
```

AST · строки 793–870

```
795 Если (TryDrawPostInfinityExtentFast())
797   Завершает вызов без значения
800 Объявляет — const FScopeLock Lock(&LockInterpolatingPoints);
802 Если (FullRangeInterpolation.Points.IsEmpty())
804   Завершает вызов без значения
807 Если (FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate)
811   Объявляет — const double InfinityOffset = ScreenSpace.GetInputMax() + InputDisplayOffset - FullRangeInterpolation.Points.Last().X;
813   Если (InfinityOffset < 0.0)
816     Завершает вызов без значения
819   Объявляет — const double Duration = FullRangeInterpolation.Points.Last().X - FullRangeInterpolation.Points[0].X;
820   Если (FMath::IsNearlyEqual(Duration, 0.0))
823     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(FullRangeInterpolation.Points.Last().X), ScreenSpace.ValueToScreen(FullRangeInterpolation.Points.Last().Y))
827     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMax()), ScreenSpace.ValueToScreen(FullRangeInterpolation.Points.Last().Y))
831   Иначе
834     Объявляет — const double StartTime = FullRangeInterpolation.Points[0].X;
835     Объявляет — const double ValueOffset = FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset ? FullRangeInterpolation.Points.Last().Y - FullRangeInterpolation.Points[0].Y : 0.0;
839     Объявляет — const int32 NumIterations = InfinityOffset / Duration + 1;
840     Цикл — for (int32 Iteration = 1; Iteration <= NumIterations; Iteration++)
842       Объявляет — const bool bReverse = FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate && Iteration % 2 != 0;
844       Если (bReverse)
846         Цикл — for (int32 PointIndex = FullRangeInterpolation.Points.Num() - 1; PointIndex >= 0; PointIndex--)
848           Объявляет — const FVector2D& Point = FullRangeInterpolation.Points[PointIndex];
851           Объявляет — const double Time = 2 * StartTime + Duration - Point.X + Duration * Iteration + InputDisplayOffset;
852           Объявляет — const double Value = Point.Y - ValueOffset * Iteration;
854           Вызывает CachedDrawParams.InterpolatingPoints.Emplace(ScreenSpace.SecondsToScreen(Time), ScreenSpace.ValueToScreen(Value))
857       Иначе
859         Перебор — for (const FVector2D& Point : FullRangeInterpolation.Points)
861           Объявляет — const double Time = Point.X + Duration * Iteration + InputDisplayOffset;
862           Объявляет — const double Value = Point.Y + ValueOffset * Iteration;
864           Вызывает CachedDrawParams.InterpolatingPoints.Emplace(ScreenSpace.SecondsToScreen(Time), ScreenSpace.ValueToScreen(Value))
```

<a id="sym-1061475"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPreInfinityExtentFast

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 873 · function

```
bool UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPreInfinityExtentFast()
```

AST · строки 873–976

```
875 Объявляет — const double Sign = bInvertInterpolatingPointsY ? -1.0 : 1.0;
877 Если (Times.IsEmpty() || Values.IsEmpty())
879   Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMin()), ScreenSpace.ValueToScreen(DefaultValue))
883   Возвращает true
885 Иначе
885   Если (Times.Num() == 1 || Values.Num() == 1)
887     Объявляет — const double SingleValue = Sign * Values[0].Value;
888     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMin()), ScreenSpace.ValueToScreen(SingleValue))
892     Возвращает true
894   Иначе
896     Объявляет — const double FirstKeyTime = Times[0] / TickResolution;
897     Объявляет — const bool bPreinfinityVisible = FirstKeyTime > ScreenSpace.GetInputMin();
898     Если (!bPreinfinityVisible)
900       Возвращает true
903     Объявляет — const bool bOnlyPreInfinityVisible = FirstKeyTime > ScreenSpace.GetInputMax();
904     Если (bOnlyPreInfinityVisible)
908       Объявляет — const double FirstKeyValue = Sign * Values[0].Value;
909       Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(FirstKeyTime), ScreenSpace.ValueToScreen(FirstKeyValue))
914     Объявляет — const bool bFirstKeyCanUseLinearInterpMode = !KeyAttributes.IsEmpty() && KeyAttributes[0].HasInterpMode() && KeyAttributes[0].GetInterpMode() != ERichCurveInterpMode::RCIM_Constant && KeyAttributes[0].GetInterpMode() != ERichCurveInterpMode::RCIM_None;
920     Если ((FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_None || FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Constant || !bFirstKeyCanUseLinearInterpMode))
924       Объявляет — const double ExtentValue = Sign * Values[0].Value;
925       Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMin()), ScreenSpace.ValueToScreen(ExtentValue))
929       Возвращает true
931     Иначе
931       Если (FullRangeInterpolation.PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Linear)
933         Объявляет — const double MinTime = ScreenSpace.GetInputMin();
935         Если (KeyAttributes[0].HasInterpMode() && KeyAttributes[0].GetInterpMode() == ERichCurveInterpMode::RCIM_Linear)
939           Объявляет — const double X1 = Times[1] / TickResolution;
940           Объявляет — const double Y1 = Values[1].Value;
942           Объявляет — const double X2 = Times[0] / TickResolution;
943           Объявляет — const double Y2 = Values[0].Value;
945           Если (X2 == X1)
947             Объявляет — const double ExtentValue = Y1 > Y2 ? ScreenSpace.GetOutputMin() : ScreenSpace.GetOutputMax();
949             Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(X2), ScreenSpace.ValueToScreen(ExtentValue))
953           Иначе
955             Объявляет — const double ExtentValue = Y1 + (Y2 - Y1) * (MinTime - X1) / (X2 - X1);
957             Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(MinTime), ScreenSpace.ValueToScreen(ExtentValue))
962         Иначе
965           Объявляет — const double ExtentValue = Sign * Values[0].Value + KeyAttributes[0].GetArriveTangent() * (MinTime - Times[0] / TickResolution);
966           Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(MinTime), ScreenSpace.ValueToScreen(ExtentValue))
971         Возвращает true
975 Возвращает false
```

<a id="sym-1061476"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPostInfinityExtentFast

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 979 · function

```
bool UE::MovieSceneTools::FMovieSceneCachedCurve::TryDrawPostInfinityExtentFast()
```

AST · строки 979–1084

```
981 Объявляет — const double Sign = bInvertInterpolatingPointsY ? -1.0 : 1.0;
983 Если (Times.IsEmpty() || Values.IsEmpty())
985   Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMax()), ScreenSpace.ValueToScreen(DefaultValue))
989   Возвращает true
991 Иначе
991   Если (Times.Num() == 1 || Values.Num() == 1)
993     Объявляет — const double SingleValue = Sign * Values[0].Value;
994     Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMax()), ScreenSpace.ValueToScreen(SingleValue))
998     Возвращает true
1000   Иначе
1002     Объявляет — const double LastKeyTime = Times.Last() / TickResolution;
1003     Объявляет — const bool bPostinfinityVisible = LastKeyTime < ScreenSpace.GetInputMax();
1004     Если (!bPostinfinityVisible)
1006       Возвращает true
1009     Объявляет — const bool bOnlyPostInfinityVisible = LastKeyTime < ScreenSpace.GetInputMin();
1010     Если (bOnlyPostInfinityVisible)
1014       Объявляет — const double LastKeyValue = Sign * Values.Last().Value;
1015       Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(LastKeyTime), ScreenSpace.ValueToScreen(LastKeyValue))
1020     Объявляет — const bool bLastKeyCanUseLinearInterpMode = !KeyAttributes.IsEmpty() && KeyAttributes[0].HasInterpMode() && KeyAttributes.Last().GetInterpMode() != ERichCurveInterpMode::RCIM_Constant && KeyAttributes.Last().GetInterpMode() != ERichCurveInterpMode::RCIM_None;
1026     Если (FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_None || FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Constant || !bLastKeyCanUseLinearInterpMode)
1030       Объявляет — const double ExtentValue = Sign * Values.Last().Value;
1031       Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(ScreenSpace.GetInputMax()), ScreenSpace.ValueToScreen(ExtentValue))
1035       Возвращает true
1037     Иначе
1037       Если (FullRangeInterpolation.PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Linear)
1039         Объявляет — const double MaxTime = ScreenSpace.GetInputMax();
1041         Если (KeyAttributes.Last().HasInterpMode() && KeyAttributes.Last().GetInterpMode() == ERichCurveInterpMode::RCIM_Linear)
1045           Объявляет — const int32 NumKeys = Times.Num();
1047           Объявляет — const double X1 = Times[NumKeys - 2] / TickResolution;
1048           Объявляет — const double Y1 = Values[NumKeys - 2].Value;
1050           Объявляет — const double X2 = Times[NumKeys - 1] / TickResolution;
1051           Объявляет — const double Y2 = Values[NumKeys - 1].Value;
1053           Если (X2 == X1)
1055             Объявляет — const double ExtentValue = Y1 > Y2 ? ScreenSpace.GetOutputMin() : ScreenSpace.GetOutputMax();
1057             Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(X2), ScreenSpace.ValueToScreen(ExtentValue))
1061           Иначе
1063             Объявляет — const double ExtentValue = Y1 + (Y2 - Y1) * (MaxTime - X1) / (X2 - X1);
1065             Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(MaxTime), ScreenSpace.ValueToScreen(ExtentValue))
1070         Иначе
1073           Объявляет — const double ExtentValue = Sign * Values.Last().Value + KeyAttributes.Last().GetLeaveTangent() * (ScreenSpace.GetInputMax() - Times.Last() / TickResolution);
1074           Вызывает CachedDrawParams.InterpolatingPoints.Emplace( ScreenSpace.SecondsToScreen(MaxTime), ScreenSpace.ValueToScreen(ExtentValue))
1079         Возвращает true
1083 Возвращает false
```

<a id="sym-1061477"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::DrawKeys

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 1087 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::DrawKeys()
```

AST · строки 1087–1198

```
1089 Если (!Times.IsValidIndex(StartingIndex) || !Times.IsValidIndex(EndingIndex) || !Values.IsValidIndex(StartingIndex) || !Values.IsValidIndex(EndingIndex) || !KeyHandles.IsValidIndex(StartingIndex) || !KeyHandles.IsValidIndex(EndingIndex) || !KeyAttributes.IsValidIndex(StartingIndex) || !KeyAttributes.IsValidIndex(EndingIndex) || !KeyDrawInfos.IsValidIndex(StartingIndex) || !KeyDrawInfos.IsValidIndex(EndingIndex))
1100   Вызывает CachedDrawParams.Points.Reset()
1101   Завершает вызов без значения
1104 Объявляет — const int32 DataSize = EndingIndex - StartingIndex + 1;
1105 Вызывает CachedDrawParams.Points.Reset(DataSize)
1107 Объявляет — const double Sign = bInvertInterpolatingPointsY ? -1.0 : 1.0;
1109 Цикл — for (int32 DataIndex = StartingIndex; DataIndex <= EndingIndex; DataIndex++)
1111   Объявляет — const FKeyHandle& KeyHandle = KeyHandles[DataIndex];
1112   Объявляет — const FKeyAttributes& KeyAttribute = KeyAttributes[DataIndex];
1115   Объявляет — FCurvePointInfo CurvePointInfo(KeyHandles[DataIndex]);
1117   Записывает в CurvePointInfo.Type значение ECurvePointType::Key
1118   Записывает в CurvePointInfo.LayerBias значение 2
1120   Записывает в CurvePointInfo.ScreenPosition.X значение ScreenSpace.SecondsToScreen(Times[DataIndex] / TickResolution + InputDisplayOffset)
1121   Записывает в CurvePointInfo.ScreenPosition.Y значение ScreenSpace.ValueToScreen(Sign * Values[DataIndex].Value)
1122   Записывает в CurvePointInfo.DrawInfo значение KeyDrawInfos[DataIndex].template Get<0>()
1123   Записывает в CurvePointInfo.LineDelta значение FVector2D::ZeroVector
1125   Вызывает CachedDrawParams.Points.Add(CurvePointInfo)
1129   Если (KeyAttribute.HasArriveTangent() && KeyDrawInfos[DataIndex].template Get<1>().IsSet())
1132     Объявляет — FCurvePointInfo ArriveTangentInfo(KeyHandle);
1134     Записывает в ArriveTangentInfo.Type значение ECurvePointType::ArriveTangent
1135     Записывает в ArriveTangentInfo.LayerBias значение 1
1137     Объявляет — const float ArriveTangent = KeyAttribute.GetArriveTangent();
1139     Если (KeyAttribute.HasTangentWeightMode() && KeyAttribute.HasArriveTangentWeight() && (KeyAttribute.GetTangentWeightMode() == RCTWM_WeightedBoth || KeyAttribute.GetTangentWeightMode() == RCTWM_WeightedArrive))
1142       Объявляет — FVector2D TangentOffset = ::CurveEditor::ComputeScreenSpaceTangentOffset(ScreenSpace, ArriveTangent, -KeyAttribute.GetArriveTangentWeight());
1143       Записывает в ArriveTangentInfo.ScreenPosition значение CurvePointInfo.ScreenPosition + TangentOffset
1145     Иначе
1147       Объявляет — const double DisplayRatio = (ScreenSpace.PixelsPerOutput() / ScreenSpace.PixelsPerInput());
1149       Объявляет — float PixelLength = 60.0f;
1150       Записывает в ArriveTangentInfo.ScreenPosition значение CurvePointInfo.ScreenPosition + ::CurveEditor::GetVectorFromSlopeAndLength(ArriveTangent * -DisplayRatio, -PixelLength)
1153     Записывает в ArriveTangentInfo.DrawInfo значение KeyDrawInfos[DataIndex].template Get<1>().GetValue()
1154     Записывает в ArriveTangentInfo.LineDelta значение CurvePointInfo.ScreenPosition - ArriveTangentInfo.ScreenPosition
1156     Вызывает CachedDrawParams.Points.Add(ArriveTangentInfo)
1162   Если (KeyAttribute.HasLeaveTangent() && KeyDrawInfos[DataIndex].template Get<2>().IsSet())
1165     Объявляет — FCurvePointInfo LeaveTangentInfo(KeyHandle);
1167     Записывает в LeaveTangentInfo.Type значение ECurvePointType::LeaveTangent
1168     Записывает в LeaveTangentInfo.LayerBias значение 1
1170     Объявляет — const float LeaveTangent = KeyAttribute.GetLeaveTangent();
1172     Если (KeyAttribute.HasTangentWeightMode() && KeyAttribute.HasLeaveTangentWeight() && (KeyAttribute.GetTangentWeightMode() == RCTWM_WeightedBoth || KeyAttribute.GetTangentWeightMode() == RCTWM_WeightedLeave))
1175       Объявляет — FVector2D TangentOffset = ::CurveEditor::ComputeScreenSpaceTangentOffset(ScreenSpace, LeaveTangent, KeyAttribute.GetLeaveTangentWeight());
1176       Записывает в LeaveTangentInfo.ScreenPosition значение CurvePointInfo.ScreenPosition + TangentOffset
1178     Иначе
1180       Объявляет — const double DisplayRatio = (ScreenSpace.PixelsPerOutput() / ScreenSpace.PixelsPerInput());
1182       Объявляет — float PixelLength = 60.0f;
1183       Записывает в LeaveTangentInfo.ScreenPosition значение CurvePointInfo.ScreenPosition + ::CurveEditor::GetVectorFromSlopeAndLength(LeaveTangent * -DisplayRatio, PixelLength)
1186     Записывает в LeaveTangentInfo.DrawInfo значение KeyDrawInfos[DataIndex].template Get<2>().GetValue()
1187     Записывает в LeaveTangentInfo.LineDelta значение CurvePointInfo.ScreenPosition - LeaveTangentInfo.ScreenPosition
1189     Вызывает CachedDrawParams.Points.Add(LeaveTangentInfo)
1193   Если (DataIndex == EndingIndex)
1195     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1061478"></a>

## UE::MovieSceneTools::FMovieSceneCachedCurve::ApplyDrawParams

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCachedCurve.h, строка 1201 · function

```
void UE::MovieSceneTools::FMovieSceneCachedCurve::ApplyDrawParams()
```

AST · строки 1201–1207

```
1203 Если (FCurveDrawParams* CurveDrawParamsPtr = DrawParamsHandle.Get())
1205   Записывает в *CurveDrawParamsPtr значение CachedDrawParams
```

<a id="sym-1061479"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Get

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 20 · function

```
FMovieSceneCurveCachePool & UE::MovieSceneTools::FMovieSceneCurveCachePool::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static TSharedRef<FMovieSceneCurveCachePool> Instance = MakeShared<FMovieSceneCurveCachePool>();
23 Возвращает *Instance
```

<a id="sym-1061480"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 26 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves(TWeakPtr<const FCurveEditor> WeakCurveEditor)
```

AST · строки 26–34

```
28 Объявляет — const TArray<TWeakPtr<IMovieSceneCachedCurve>>* CachedCurvesPtr = CurveEditorToCachedCurvesMap.Find(WeakCurveEditor);
29 Если (CachedCurvesPtr)
31   Вызывает DrawCachedCurves(*CachedCurvesPtr)
32   Вызывает CullCachedCurves(*CachedCurvesPtr)
```

<a id="sym-1061481"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Join

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 36 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::Join(TWeakPtr<const FCurveEditor> WeakCurveEditor,const TSharedRef<IMovieSceneCachedCurve> & CachedCurve)
```

AST · строки 36–39

```
38 Вызывает CurveEditorToCachedCurvesMap.FindOrAdd(WeakCurveEditor).AddUnique(CachedCurve)
```

<a id="sym-1061482"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 41 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave(const IMovieSceneCachedCurve & CachedCurve)
```

AST · строки 41–85

```
44 Объявляет — TTuple<TWeakPtr<const FCurveEditor>, TArray<TWeakPtr<IMovieSceneCachedCurve>>>* CurveEditorToCachedCurvesPairPtr = Algo::FindByPredicate(CurveEditorToCachedCurvesMap, [&CachedCurve](const TTuple<TWeakPtr<const FCurveEditor>, TArray<TWeakPtr<IMovieSceneCachedCurve>>>& CurveEditorToCachedCurvesPair) { return Algo::FindByPredicate(CurveEditorToCachedCurvesPair.Value, [&CachedCurve](const TWeakPtr<IMovieSceneCachedCurve>& OtherCachedCurve) { return !OtherCachedCurve.IsValid() || OtherCachedCurve.Pin().Get() == &CachedCurve; }) != nullptr; });
57 Если (CurveEditorToCachedCurvesPairPtr)
59   Цикл — for (auto MapIt = CurveEditorToCachedCurvesMap.CreateIterator(); MapIt; ++MapIt)
62     Объявляет — const int32 OldSize = (*CurveEditorToCachedCurvesPairPtr).Value.Num();
63     Объявляет — const int32 NewSize = Algo::RemoveIf((*CurveEditorToCachedCurvesPairPtr).Value, [&CachedCurve](const TWeakPtr<IMovieSceneCachedCurve>& OtherCachedCurve) { return !OtherCachedCurve.IsValid() || OtherCachedCurve.Pin().Get() == &CachedCurve; });
71     Если (OldSize != NewSize)
73       Вызывает (*CurveEditorToCachedCurvesPairPtr).Value.SetNum(NewSize)
76       Если ((*CurveEditorToCachedCurvesPairPtr).Value.IsEmpty())
78         Вызывает MapIt.RemoveCurrent()
81       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1061483"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80102

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 47 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80102(const TTuple<TWeakPtr<const FCurveEditor>, TArray<TWeakPtr<IMovieSceneCachedCurve>>>& CurveEditorToCachedCurvesPair)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [&CachedCurve]
48 Возвращает Algo::FindByPredicate(CurveEditorToCachedCurvesPair.Value, [&CachedCurve](const TWeakPtr<IMovieSceneCachedCurve>& OtherCachedCurve) { return !OtherCachedCurve.IsValid() || OtherCachedCurve.Pin().Get() == &CachedCurve; }) != nullptr
```

<a id="sym-1061484"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80102::__anone8c360c80202

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 50 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80102::__anone8c360c80202(const TWeakPtr<IMovieSceneCachedCurve>& OtherCachedCurve)
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [&CachedCurve]
51 Возвращает !OtherCachedCurve.IsValid() || OtherCachedCurve.Pin().Get() == &CachedCurve
```

<a id="sym-1061485"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80302

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 65 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave::__anone8c360c80302(const TWeakPtr<IMovieSceneCachedCurve>& OtherCachedCurve)
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [&CachedCurve]
66 Возвращает !OtherCachedCurve.IsValid() || OtherCachedCurve.Pin().Get() == &CachedCurve
```

<a id="sym-1061486"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::AddTask

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 87 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::AddTask(const TSharedRef<IMovieSceneCachedCurve> & CachedCurve,const TSharedRef<IMovieSceneInterpolatingPointsDrawTask> & Task)
```

AST · строки 87–111

```
89 Вызывает check(IsInGameThread())
91 Если (CachedCurveToTaskMap.IsEmpty() && !FCoreDelegates::OnEndFrame.IsBoundToObject(this))
95   Вызывает FCoreDelegates::OnEndFrame.AddSP(this, &FMovieSceneCurveCachePool::OnEndFrame)
98 Объявляет — TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>* RunningTaskPtr = CachedCurveToTaskMap.Find(CachedCurve);
99 Если (RunningTaskPtr && (*RunningTaskPtr).IsValid())
102   Вызывает (*RunningTaskPtr)->SetFlags(ECurvePainterTaskStateFlags::Void)
104   Записывает в (*RunningTaskPtr) значение Task
106 Иначе
109   Вызывает CachedCurveToTaskMap.Add(CachedCurve, Task)
```

<a id="sym-1061487"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 113 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves(const TArray<TWeakPtr<IMovieSceneCachedCurve>> & CachedCurves) const
```

AST · строки 113–124

```
115 Вызывает ParallelFor(CachedCurves.Num(), [CachedCurves](int32 Index) { if (const TSharedPtr<IMovieSceneCachedCurve>& CachedCurve = CachedCurves[Index].Pin()) { CachedCurve->DrawCachedCurve(); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-1061488"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves::__anone8c360c80402

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 117 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves::__anone8c360c80402(int32 Index)
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [CachedCurves]
118 Если (const TSharedPtr<IMovieSceneCachedCurve>& CachedCurve = CachedCurves[Index].Pin())
120   Вызывает CachedCurve->DrawCachedCurve()
```

<a id="sym-1061489"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::CullCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 126 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::CullCachedCurves(const TArray<TWeakPtr<IMovieSceneCachedCurve>> & CachedCurves) const
```

AST · строки 126–203

```
128 Если (GCullCachedCurves <= 0)
130   Завершает вызов без значения
133 Объявляет — TMap<uint32, const FCurvePointInfo*> HashToKeyMap;
134 Объявляет — TMap<uint32, const FCurveDrawParams*> InterpolatingPointsHashToDrawParamsMap;
137 Объявляет — TArray<TWeakPtr<IMovieSceneCachedCurve>> InverseCachedCurves = CachedCurves;
138 Вызывает Algo::Reverse(InverseCachedCurves)
140 Перебор — for (const TWeakPtr<IMovieSceneCachedCurve>& WeakCachedCurve : InverseCachedCurves)
142   Если (!WeakCachedCurve.IsValid())
144     Переходит к следующей итерации — continue;
146   Объявляет — const TSharedRef<IMovieSceneCachedCurve> CachedCurve = WeakCachedCurve.Pin().ToSharedRef();
148   Объявляет — FCurveDrawParams* DrawParamsPtr = CachedCurve->GetDrawParamsHandle().Get();
149   Если (!DrawParamsPtr)
151     Переходит к следующей итерации — continue;
154   Перебор — for (FCurvePointInfo& Point : (*DrawParamsPtr).Points)
156     Объявляет — const uint32 PointHash = HashCombine(FMath::RoundToInt32(Point.ScreenPosition.X), FMath::RoundToInt32(Point.ScreenPosition.Y));
159     Если (Point.Type == ECurvePointType::Key)
161       Объявляет — const FCurvePointInfo* const* OtherKeyPtr = HashToKeyMap.Find(PointHash);
162       Если (OtherKeyPtr && (*OtherKeyPtr)->LayerBias <= Point.LayerBias)
164         Записывает в Point.bDraw значение false
166       Иначе
168         Вызывает HashToKeyMap.Add(PointHash, &Point)
173   Объявляет — const uint32 InterpolatingPointsHash = CachedCurve->GetInterpolatingPointsHash();
174   Объявляет — const FCurveDrawParams** OtherDrawParamsPtrPtr = InterpolatingPointsHashToDrawParamsMap.Find(InterpolatingPointsHash);
176   Объявляет — bool bCull = false;
177   Если (OtherDrawParamsPtrPtr && (*OtherDrawParamsPtrPtr)->InterpolatingPoints.Num() == (*DrawParamsPtr).InterpolatingPoints.Num())
179     Записывает в bCull значение true
182     Цикл — for (int32 PointIndex = 0; PointIndex < (*DrawParamsPtr).InterpolatingPoints.Num(); PointIndex++)
184       Если (FMath::RoundToInt((*OtherDrawParamsPtrPtr)->InterpolatingPoints[PointIndex].X) != FMath::RoundToInt((*DrawParamsPtr).InterpolatingPoints[PointIndex].X) || FMath::RoundToInt((*OtherDrawParamsPtrPtr)->InterpolatingPoints[PointIndex].Y) != FMath::RoundToInt((*DrawParamsPtr).InterpolatingPoints[PointIndex].Y))
187         Записывает в bCull значение false
188         Выходит из ближайшего цикла или switch — break;
193   Если (bCull)
195     Записывает в (*DrawParamsPtr).bDrawInterpolatingPoints значение false
197   Иначе
199     Вызывает InterpolatingPointsHashToDrawParamsMap.Add(InterpolatingPointsHash, DrawParamsPtr)
200     Записывает в (*DrawParamsPtr).bDrawInterpolatingPoints значение true
```

<a id="sym-1061490"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 205 · function

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame()
```

AST с фрагментами · строки 205–253

```
207 Вызывает check(IsInGameThread())
210 Если (bWorking)
212   Завершает вызов без значения
216 Цикл — for (TMap<TWeakPtr<IMovieSceneCachedCurve>, TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>>::TIterator It(CachedCurveToTaskMap); It; ++It)
218   Если ((*It).Value->HasAnyFlags(ECurvePainterTaskStateFlags::Completed | ECurvePainterTaskStateFlags::Void))
220     Вызывает It.RemoveCurrent()
223 Если (CachedCurveToTaskMap.IsEmpty())
226   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
227   Завершает вызов без значения
230 Объявляет — TArray<TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>> Tasks;
231 Вызывает CachedCurveToTaskMap.GenerateValueArray(Tasks)
233 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [Tasks, this]() { TRACE_CPUPROFILER_EVENT_SCOPE(FMovieSceneAsyncCurvePainter DrawInterpolatiedPointsAsync); bWorking = true; ParallelFor(Tasks.Num(), [&Tasks](int32 TaskIndex) { const TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>& Task = Tasks[TaskIndex]; if (!Task->HasAnyFlags(ECurvePainterTaskStateFlags::Void)) { Task->RefineFullRangeInterpolatingPoints(); } }); bWorking = false; }, LowLevelTasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-1061491"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame::__anone8c360c80502

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 235 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame::__anone8c360c80502()
```

Лямбда AST с фрагментами · строки 235–252

```
234 Захват лямбды — [Tasks, this]
236 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FMovieSceneAsyncCurvePainter DrawInterpolatiedPointsAsync)
236 Операция — ;
238 Записывает в bWorking значение true
240 Вызывает ParallelFor(Tasks.Num(), [&Tasks](int32 TaskIndex) { const TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>& Task = Tasks[TaskIndex]; if (!Task->HasAnyFlags(ECurvePainterTaskStateFlags::Void)) { Task->RefineFullRangeInterpolatingPoints(); } })
251 Записывает в bWorking значение false
```

<a id="sym-1061492"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame::__anone8c360c80502::__anone8c360c80602

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.cpp, строка 242 · function

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame::__anone8c360c80502::__anone8c360c80602(int32 TaskIndex)
```

Лямбда AST · строки 242–248

```
241 Захват лямбды — [&Tasks]
243 Объявляет — const TSharedPtr<IMovieSceneInterpolatingPointsDrawTask>& Task = Tasks[TaskIndex];
244 Если (!Task->HasAnyFlags(ECurvePainterTaskStateFlags::Void))
246   Вызывает Task->RefineFullRangeInterpolatingPoints()
```

<a id="sym-1061493"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::IMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 17 · prototype

```
UE::MovieSceneTools::IMovieSceneCachedCurve::IMovieSceneCachedCurve()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1061494"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::~IMovieSceneCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 18 · prototype

```
UE::MovieSceneTools::IMovieSceneCachedCurve::~IMovieSceneCachedCurve()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1061495"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::GetID

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 21 · prototype

```
const FCurveModelID & UE::MovieSceneTools::IMovieSceneCachedCurve::GetID() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061496"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::DrawCachedCurve

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 24 · prototype

```
void UE::MovieSceneTools::IMovieSceneCachedCurve::DrawCachedCurve()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061497"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::GetInterpolatingPointsHash

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 27 · prototype

```
uint32 UE::MovieSceneTools::IMovieSceneCachedCurve::GetInterpolatingPointsHash() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061498"></a>

## UE::MovieSceneTools::IMovieSceneCachedCurve::GetDrawParamsHandle

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 30 · prototype

```
const UE::CurveEditor::FCurveDrawParamsHandle & UE::MovieSceneTools::IMovieSceneCachedCurve::GetDrawParamsHandle() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061499"></a>

## UE::MovieSceneTools::ENUM_CLASS_FLAGS

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 47 · prototype

```
UE::MovieSceneTools::ENUM_CLASS_FLAGS(ECurvePainterTaskStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1061500"></a>

## UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::~IMovieSceneInterpolatingPointsDrawTask

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 54 · prototype

```
UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::~IMovieSceneInterpolatingPointsDrawTask()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1061501"></a>

## UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::SetFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 57 · prototype

```
void UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::SetFlags(ECurvePainterTaskStateFlags NewFlags)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061502"></a>

## UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::HasAnyFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 60 · prototype

```
bool UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::HasAnyFlags(ECurvePainterTaskStateFlags Flags) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061503"></a>

## UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 63 · prototype

```
void UE::MovieSceneTools::IMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1061504"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::~FMovieSceneCurveCachePool

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 72 · prototype

```
UE::MovieSceneTools::FMovieSceneCurveCachePool::~FMovieSceneCurveCachePool()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1061505"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Get

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 74 · prototype

```
FMovieSceneCurveCachePool & UE::MovieSceneTools::FMovieSceneCurveCachePool::Get()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061479)

<a id="sym-1061506"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 77 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves(TWeakPtr<const FCurveEditor> WeakCurveEditor)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061480)

Комментарий исходника

```
ICurveEditorCurveCachePool Interface
```

<a id="sym-1061507"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Join

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 81 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::Join(TWeakPtr<const FCurveEditor> WeakCurveEditor,const TSharedRef<IMovieSceneCachedCurve> & CachedCurve)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061481)

Комментарий исходника

```
Lets a cached curve join the cache pool. Curves that joined should also leave
```

<a id="sym-1061508"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 84 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::Leave(const IMovieSceneCachedCurve & CachedCurve)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061482)

Комментарий исходника

```
Lets a cached curve leave the cache pool
```

<a id="sym-1061509"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::AddTask

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 87 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::AddTask(const TSharedRef<IMovieSceneCachedCurve> & CachedCurve,const TSharedRef<IMovieSceneInterpolatingPointsDrawTask> & Task)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061486)

Комментарий исходника

```
Adds a task to the curve cache pool
```

<a id="sym-1061510"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 91 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::DrawCachedCurves(const TArray<TWeakPtr<IMovieSceneCachedCurve>> & CachedCurves) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061487)

Комментарий исходника

```
Lets cached curves draw to their draw params
```

<a id="sym-1061511"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::CullCachedCurves

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 94 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::CullCachedCurves(const TArray<TWeakPtr<IMovieSceneCachedCurve>> & CachedCurves) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061489)

Комментарий исходника

```
Culls cached curves
```

<a id="sym-1061512"></a>

## UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneCurveCachePool.h, строка 97 · prototype

```
void UE::MovieSceneTools::FMovieSceneCurveCachePool::OnEndFrame()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061490)

Комментарий исходника

```
Called on end frame. Updates work on tick
```

<a id="sym-1061513"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::FMovieSceneInterpolatingPointsDrawTask

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 13 · function

```
UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::FMovieSceneInterpolatingPointsDrawTask(const TSharedRef<FMovieSceneCachedCurve<ChannelType>> & InCachedCurve,const bool bInInvertInterpolatingPointsY,const TFunction<void (TArray<FVector2D>,TArray<int32>)> & InCallback)
```

AST · строки 13–42

```
17 Инициализирует — : Callback(InCallback) , ScreenSpace(InCachedCurve->GetScreenSpace()) , TickResolution(InCachedCurve->GetTickResolution()) , TimeThreshold(InCachedCurve->GetTimeThreshold()) , ValueThreshold(InCachedCurve->GetValueThreshold()) , PiecewiseCurve(InCachedCurve->GetPiecewiseCurve()) , bInvertInterpolatingPointsY(bInInvertInterpolatingPointsY)
25 Объявляет — const TArray<const FFrameNumber>& Times = InCachedCurve->GetTimes();
26 Объявляет — const TArray<const ChannelValueType>& Values = InCachedCurve->GetValues();
27 Если (!ensureMsgf(Times.Num() > 1, TEXT("Curve paint tasks should only be created for curves with more than one key")))
29   Вызывает SetFlags(ECurvePainterTaskStateFlags::Completed)
30   Завершает вызов без значения
34 Вызывает KeyPoints.Reserve(Times.Num())
35 Объявляет — const double Sign = bInInvertInterpolatingPointsY ? -1.0 : 1.0;
36 Цикл — for (int32 DataIndex = 0; DataIndex < Times.Num(); DataIndex++)
38   Вызывает KeyPoints.Emplace(Times[DataIndex] / TickResolution, Sign * double(Values[DataIndex].Value))
41 Записывает в InterpolatingPoints значение KeyPoints
```

<a id="sym-1061514"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 45 · function

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints()
```

AST · строки 45–64

```
48 Если (!AccessCurvePointsMutex.TryLock())
50   Завершает вызов без значения
53 Объявляет — const int32 OldSize = InterpolatingPoints.Num();
54 Вызывает RefineFullRangeInterpolatingPointsInternal()
56 Объявляет — const int32 NewSize = InterpolatingPoints.Num();
57 Если (OldSize == NewSize)
59   Вызывает InvokeCallback()
60   Вызывает SetFlags(ECurvePainterTaskStateFlags::Completed)
63 Вызывает AccessCurvePointsMutex.Unlock()
```

<a id="sym-1061515"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::SetFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 67 · function

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::SetFlags(ECurvePainterTaskStateFlags NewFlags)
```

Передаёт управление StateFlags.store с аргументами NewFlags. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает StateFlags.store(NewFlags)
```

<a id="sym-1061516"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::HasAnyFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 73 · function

```
bool UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::HasAnyFlags(ECurvePainterTaskStateFlags Flags) const
```

AST · строки 73–76

```
75 Возвращает EnumHasAnyFlags(StateFlags.load(), Flags)
```

<a id="sym-1061517"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPointsInternal

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 79 · function

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPointsInternal()
```

AST · строки 79–122

```
81 Объявляет — constexpr float InterpTimes[] = { 0.25f, 0.5f, 0.6f };
82 Цикл — for (int32 Index = 0; Index < InterpolatingPoints.Num() - 1; Index++)
84   Объявляет — const FVector2D& Lower = InterpolatingPoints[Index];
85   Объявляет — const FVector2D& Upper = InterpolatingPoints[Index + 1];
87   Если ((Upper.X - Lower.X) >= TimeThreshold)
89     Объявляет — bool bSegmentIsLinear = true;
91     Объявляет — FVector2D Evaluated[UE_ARRAY_COUNT(InterpTimes)] = { FVector2D::ZeroVector };
92     Цикл — for (int32 InterpIndex = 0; InterpIndex < UE_ARRAY_COUNT(InterpTimes); ++InterpIndex)
94       Объявляет — double& EvalTime = Evaluated[InterpIndex].X;
95       Записывает в EvalTime значение FMath::Lerp(Lower.X, Upper.X, InterpTimes[InterpIndex])
96       Объявляет — double Value = 0.0;
98       Вызывает PiecewiseCurve->Evaluate(EvalTime * TickResolution, Value)
100       Если (bInvertInterpolatingPointsY)
102         Записывает в Value значение -Value
105       Объявляет — const double LinearValue = FMath::Lerp(Lower.Y, Upper.Y, InterpTimes[InterpIndex]);
106       Если (bSegmentIsLinear)
108         Записывает в bSegmentIsLinear значение FMath::IsNearlyEqual(Value, LinearValue, ValueThreshold)
111       Записывает в Evaluated[InterpIndex].Y значение Value
114     Если (!bSegmentIsLinear)
117       Вызывает InterpolatingPoints.Insert(Evaluated, UE_ARRAY_COUNT(Evaluated), Index + 1)
118       Операция — --Index
```

<a id="sym-1061518"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::InvokeCallback

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.cpp, строка 125 · function

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::InvokeCallback()
```

AST · строки 125–145

```
127 Объявляет — TArray<int32> KeyOffsets;
129 Объявляет — int32 Offset = 0;
130 Цикл — for (int32 InterpPointIndex = 0; InterpPointIndex < InterpolatingPoints.Num(); InterpPointIndex++)
132   Если (KeyPoints.Num() <= Offset)
134     Вызывает KeyOffsets.Add(InterpPointIndex)
135     Выходит из ближайшего цикла или switch — break;
137   Иначе
137     Если (InterpolatingPoints[InterpPointIndex].X >= KeyPoints[Offset].X)
139       Вызывает KeyOffsets.Add(InterpPointIndex)
140       Операция — Offset++
144 Вызывает Callback(InterpolatingPoints, KeyOffsets)
```

<a id="sym-1061519"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::FMovieSceneInterpolatingPointsDrawTask

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 31 · prototype

```
UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::FMovieSceneInterpolatingPointsDrawTask(const TSharedRef<FMovieSceneCachedCurve<ChannelType>> & InCachedCurve,const bool bInInvertInterpolatingPointsY,const TFunction<void (TArray<FVector2D>,TArray<int32>)> & InCallback)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061513)

<a id="sym-1061520"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::SetFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 37 · prototype

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::SetFlags(ECurvePainterTaskStateFlags NewFlags)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061515)

Комментарий исходника

```
~ Begin IMovieSceneInterpolatingPointsDrawTask interface
```

<a id="sym-1061521"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::HasAnyFlags

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 38 · prototype

```
bool UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::HasAnyFlags(ECurvePainterTaskStateFlags Flags) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061516)

<a id="sym-1061522"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 39 · prototype

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPoints()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061514)

<a id="sym-1061523"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPointsInternal

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 44 · prototype

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::RefineFullRangeInterpolatingPointsInternal()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061517)

Комментарий исходника

```
Refines the full range of the interpolating points.
```

<a id="sym-1061524"></a>

## UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::InvokeCallback

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneInterpolatingPointsDrawTask.h, строка 47 · prototype

```
void UE::MovieSceneTools::FMovieSceneInterpolatingPointsDrawTask::InvokeCallback()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061518)

Комментарий исходника

```
Calls back to the cached curve, forwarding interpolated points
```

<a id="sym-1061525"></a>

## UE::MovieSceneTools::FMovieSceneUpdateCachedCurveData::FMovieSceneUpdateCachedCurveData

Source/Editor/MovieSceneTools/Private/Cache/MovieSceneUpdateCachedCurveData.h, строка 24 · function

```
UE::MovieSceneTools::FMovieSceneUpdateCachedCurveData::FMovieSceneUpdateCachedCurveData(const FCurveEditor & InCurveEditor,const FCurveModel & InCurveModel,const ChannelType & InChannel,const FCurveEditorScreenSpace & InScreenSpace,const FFrameRate & InTickResolution,const bool bInInvertInterpolatingPointsY)
```

AST · строки 24–39

```
31 Инициализирует — : CurveEditor(InCurveEditor) , CurveModel(InCurveModel) , Channel(InChannel) , ScreenSpace(InScreenSpace) , TickResolution(InTickResolution) , Times(InChannel.GetTimes()) , Values(InChannel.GetValues()) , bInvertInterpolatingPointsY(bInInvertInterpolatingPointsY)
39 Пустое тело функции.
```

<a id="sym-1061526"></a>

## FBezierChannelBufferedCurveModel::FBezierChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 36 · function

```
FBezierChannelBufferedCurveModel::FBezierChannelBufferedCurveModel(const ChannelType * InChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 36–42

```
39 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InChannel) , WeakSection(InWeakSection)
42 Пустое тело функции.
```

<a id="sym-1061527"></a>

## FBezierChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 45 · function

```
void FBezierChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 45–61

```
47 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
48 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
50 Если (Section && MovieScene)
52   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
54   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
55   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
56   Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerInput());
57   Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerOutput());
59   Вызывает Channel.PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, TickResolution, OutInterpolatingPoints)
```

<a id="sym-1061528"></a>

## FBezierChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 64 · function

```
bool FBezierChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061529"></a>

## FBezierChannelCurveModel::FBezierChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 73 · function

```
FBezierChannelCurveModel::FBezierChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 73–82

```
74 Инициализирует — : FChannelCurveModel<ChannelType, ChannelValue, KeyType>(InChannel, OwningSection, InWeakSequencer)
76 Объявляет — ChannelType* Channel = InChannel.Get();
78 Если (Channel && OwningSection && OwningSection->GetTypedOuter<UMovieScene>())
80   Вызывает Channel->SetTickResolution(OwningSection->GetTypedOuter<UMovieScene>()->GetTickResolution())
```

<a id="sym-1061530"></a>

## FBezierChannelCurveModel::FBezierChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 85 · function

```
FBezierChannelCurveModel::FBezierChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * OwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 85–94

```
86 Инициализирует — : FChannelCurveModel<ChannelType, ChannelValue, KeyType>(InChannel, OwningSection, InOwningObject, InWeakSequencer)
88 Объявляет — ChannelType* Channel = InChannel.Get();
90 Если (Channel && OwningSection && OwningSection->GetTypedOuter<UMovieScene>())
92   Вызывает Channel->SetTickResolution(OwningSection->GetTypedOuter<UMovieScene>()->GetTickResolution())
```

<a id="sym-1061531"></a>

## FBezierChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 97 · function

```
void FBezierChannelCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 97–114

```
99 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
100 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
101 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
103 Если (Channel && Section && MovieScene)
105   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
107   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
108   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
109   Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerInput());
110   Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerOutput());
112   Вызывает Channel->PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, TickResolution, OutInterpolatingPoints)
```

<a id="sym-1061532"></a>

## FBezierChannelCurveModel::DrawCurveToCachePool

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 117 · function

```
UE::CurveEditor::ICurveEditorCurveCachePool * FBezierChannelCurveModel::DrawCurveToCachePool(const TSharedRef<FCurveEditor> & CurveEditor,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle,const FCurveEditorScreenSpace & ScreenSpace)
```

AST · строки 117–151

```
122 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
123 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
124 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
126 Если (!CachedCurve.IsValid())
128   Записывает в CachedCurve значение MakeShared<UE::MovieSceneTools::FMovieSceneCachedCurve<ChannelType>>(CurveDrawParamsHandle.GetID())
129   Вызывает CachedCurve->Initialize(CurveEditor)
132 Если (Channel && Section && MovieScene)
134   Объявляет — const FMovieSceneChannelMetaData* MetaData = this->GetChannelHandle().GetMetaData();
135   Объявляет — const bool bInvertInterpolatingPointsY = MetaData ? MetaData->bInvertValue : false;
137   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
139   Объявляет — UE::MovieSceneTools::FMovieSceneUpdateCachedCurveData<ChannelType> UpdateData( *CurveEditor, *this, *Channel, ScreenSpace, TickResolution, bInvertInterpolatingPointsY);
147   Вызывает CachedCurve->UpdateCachedCurve(UpdateData, CurveDrawParamsHandle)
150 Возвращает &UE::MovieSceneTools::FMovieSceneCurveCachePool::Get()
```

<a id="sym-1061533"></a>

## FBezierChannelCurveModel::HasChangedAndResetTest

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 154 · function

```
bool FBezierChannelCurveModel::HasChangedAndResetTest()
```

AST · строки 154–162

```
156 Если (CachedCurve.IsValid())
158   Возвращает CachedCurve->HasChanged() || Super::HasChangedAndResetTest()
161 Возвращает Super::HasChangedAndResetTest()
```

<a id="sym-1061534"></a>

## FBezierChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 165 · function

```
void FBezierChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 165–222

```
167 Если (PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent)
169   Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.TangentHandle")
170   Записывает в OutDrawInfo.ScreenSize значение FVector2D(8, 8)
172 Иначе
175   Записывает в OutDrawInfo.ScreenSize значение FVector2D(11, 11)
177   Объявляет — ERichCurveInterpMode KeyInterpType = RCIM_None;
178   Объявляет — ERichCurveTangentWeightMode KeyTWType = RCTWM_WeightedNone;
181   Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
182   Если (Channel && InKeyHandle != FKeyHandle::Invalid())
184     Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
185     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeyHandle);
186     Если (KeyIndex != INDEX_NONE)
188       Записывает в KeyInterpType значение ChannelData.GetValues()[KeyIndex].InterpMode
189       Записывает в KeyTWType значение ChannelData.GetValues()[KeyIndex].Tangent.TangentWeightMode
193   Выбор ветви — switch (KeyInterpType)
195     Ветка ERichCurveInterpMode::RCIM_Constant
196       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.ConstantKey")
197       Выходит из ближайшего цикла или switch — break;
198     Ветка ERichCurveInterpMode::RCIM_Linear
199       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.LinearKey")
200       Выходит из ближайшего цикла или switch — break;
201     Ветка ERichCurveInterpMode::RCIM_Cubic
202       Если (KeyTWType == ERichCurveTangentWeightMode::RCTWM_WeightedBoth)
204         Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.WeightedTangentCubicKey")
206       Иначе
208         Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.CubicKey")
211       Выходит из ближайшего цикла или switch — break;
212     Ветка default
213       Записывает в OutDrawInfo.Brush значение FAppStyle::GetBrush("GenericCurveEditor.Key")
214       Выходит из ближайшего цикла или switch — break;
217   Если (this->IsReadOnly())
219     Записывает в OutDrawInfo.Tint значение OutDrawInfo.Tint.IsSet() ? OutDrawInfo.Tint.GetValue() * 0.5f : FLinearColor(0.5f, 0.5f, 0.5f)
```

<a id="sym-1061535"></a>

## FBezierChannelCurveModel::GetInterpolationMode

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 225 · function

```
TPair<ERichCurveInterpMode,ERichCurveTangentMode> FBezierChannelCurveModel::GetInterpolationMode(const double & InTime,ERichCurveInterpMode DefaultInterpolationMode,ERichCurveTangentMode DefaultTangentMode) const
```

AST · строки 225–266

```
227 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
228 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
229 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
231 Если (Channel && Section && MovieScene)
233   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
235   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
236   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
237   Объявляет — TArrayView<const ChannelValue> Values = ChannelData.GetValues();
239   Объявляет — const FFrameNumber InFrame = (InTime * TickResolution).RoundToFrame();
241   Если (Times.Num() > 0)
243     Объявляет — int32 InterpolationIndex = Algo::LowerBound(Times, InFrame) - 1;
244     Если (InterpolationIndex < 0)
246       Записывает в InterpolationIndex значение 0
248     Объявляет — const FKeyHandle KeyHandle = ChannelData.GetHandle(InterpolationIndex);
249     Объявляет — TArrayView<const FKeyHandle> InKey(&KeyHandle, 1);
250     Объявляет — TArray<FKeyAttributes> KeyAttributes;
251     Вызывает KeyAttributes.SetNum(1)
252     Вызывает GetKeyAttributes(InKey, KeyAttributes)
253     Объявляет — ERichCurveInterpMode InterpMode = KeyAttributes[0].GetInterpMode();
254     Объявляет — ERichCurveTangentMode TangentMode = KeyAttributes[0].HasTangentMode() ? KeyAttributes[0].GetTangentMode() : DefaultTangentMode;
256     Если (InterpMode == ERichCurveInterpMode::RCIM_Cubic && (TangentMode != ERichCurveTangentMode::RCTM_Auto && TangentMode != ERichCurveTangentMode::RCTM_SmartAuto))
259       Записывает в TangentMode значение DefaultTangentMode
261     Возвращает TPair<ERichCurveInterpMode, ERichCurveTangentMode>(InterpMode, TangentMode)
265 Возвращает TPair<ERichCurveInterpMode, ERichCurveTangentMode>(DefaultInterpolationMode, DefaultTangentMode)
```

<a id="sym-1061536"></a>

## IsAuto

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 268 · function

```
bool IsAuto(ERichCurveTangentMode TangentMode)
```

AST · строки 268–271

```
270 Возвращает (TangentMode == RCTM_Auto || TangentMode == RCTM_SmartAuto)
```

<a id="sym-1061537"></a>

## GetKeyAttributesDetail

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 286 · function

```
void GetKeyAttributesDetail(ChannelType * InChannel,UMovieSceneSection * InSection,UMovieScene * InMovieScene,TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes)
```

AST · строки 286–345

```
292 Если (!InChannel || !InSection || !InMovieScene)
294   Завершает вызов без значения
297 Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = InChannel->GetData();
298 Объявляет — TArrayView<ChannelValue> Values = ChannelData.GetValues();
300 Объявляет — const float TimeInterval = InMovieScene->GetTickResolution().AsInterval();
301 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
303   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
304   Если (KeyIndex != INDEX_NONE)
306     Объявляет — const ChannelValue& KeyValue = Values[KeyIndex];
307     Объявляет — FKeyAttributes& Attributes = OutAttributes[Index];
309     Вызывает Attributes.SetInterpMode(KeyValue.InterpMode)
312     Объявляет — const int32 PreviousKeyIndex = KeyIndex - 1;
313     Объявляет — const bool bGetArriveTangent = Values.IsValidIndex(PreviousKeyIndex) && Values[PreviousKeyIndex].InterpMode == RCIM_Cubic;
314     Если (bAllAttributes && bGetArriveTangent)
316       Вызывает Attributes.SetArriveTangent(KeyValue.Tangent.ArriveTangent / TimeInterval)
319     Если ((KeyValue.InterpMode != RCIM_Constant && KeyValue.InterpMode != RCIM_Linear))
321       Вызывает Attributes.SetTangentMode(KeyValue.TangentMode)
325       Если (!bAllAttributes && IsAuto(KeyValue.TangentMode))
327         Переходит к следующей итерации — continue;
330       Вызывает Attributes.SetArriveTangent(KeyValue.Tangent.ArriveTangent / TimeInterval)
331       Вызывает Attributes.SetLeaveTangent(KeyValue.Tangent.LeaveTangent / TimeInterval)
333       Если (KeyValue.InterpMode == RCIM_Cubic)
335         Вызывает Attributes.SetTangentWeightMode(KeyValue.Tangent.TangentWeightMode)
336         Если (KeyValue.Tangent.TangentWeightMode != RCTWM_WeightedNone)
338           Вызывает Attributes.SetArriveTangentWeight(KeyValue.Tangent.ArriveTangentWeight)
339           Вызывает Attributes.SetLeaveTangentWeight(KeyValue.Tangent.LeaveTangentWeight)
```

<a id="sym-1061538"></a>

## FBezierChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 348 · function

```
void FBezierChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 348–355

```
350 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
351 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
352 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
354 Вызывает GetKeyAttributesDetail<true, ChannelType, ChannelValue, KeyType>(Channel, Section, MovieScene, InKeys, OutAttributes)
```

<a id="sym-1061539"></a>

## FBezierChannelCurveModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 358 · function

```
void FBezierChannelCurveModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 358–366

```
361 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
362 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
363 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
365 Вызывает GetKeyAttributesDetail<false, ChannelType, ChannelValue, KeyType>(Channel, Section, MovieScene, InKeys, OutAttributes)
```

<a id="sym-1061540"></a>

## FBezierChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 369 · function

```
void FBezierChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST с фрагментами · строки 369–515

```
371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::SetKeyAttributes)
372 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer Defer(false /*do not force upate*/);
374 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
375 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
376 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
380 Объявляет — const auto ResetModeAndWeightForAuto = [](ChannelValue& KeyValue) { if (IsAuto(KeyValue.TangentMode)) { KeyValue.TangentMode = RCTM_User; KeyValue.Tangent.TangentWeightMode = RCTWM_WeightedNone; } };
389 Если (Channel && MovieScene && !this->IsReadOnly())
391   Объявляет — bool bAutoSetTangents = false;
393   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
394   Объявляет — TArrayView<ChannelValue> Values = ChannelData.GetValues();
396   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
397   Объявляет — float TimeInterval = TickResolution.AsInterval();
399   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
401     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
402     Если (KeyIndex != INDEX_NONE)
404       Объявляет — const FKeyAttributes& Attributes = InAttributes[Index];
405       Объявляет — ChannelValue& KeyValue = Values[KeyIndex];
406       Если (Attributes.HasInterpMode())
406         Записывает в KeyValue.InterpMode значение Attributes.GetInterpMode()
406         Записывает в bAutoSetTangents значение true
407       Если (Attributes.HasTangentMode())
409         Записывает в KeyValue.TangentMode значение Attributes.GetTangentMode()
410         Если (IsAuto(KeyValue.TangentMode))
412           Записывает в KeyValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
414         Записывает в bAutoSetTangents значение true
416       Если (Attributes.HasTangentWeightMode())
418         Если (KeyValue.Tangent.TangentWeightMode == RCTWM_WeightedNone)
420           Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetTimes();
421           Объявляет — const float OneThird = 1.0f / 3.0f;
425           Если (KeyIndex > 0 )
427             Объявляет — const float X = TickResolution.AsSeconds(Times[KeyIndex].Value - Times[KeyIndex - 1].Value);
428             Объявляет — const float ArriveTangentNormal = KeyValue.Tangent.ArriveTangent / (TimeInterval);
429             Объявляет — const float Y = ArriveTangentNormal * X;
430             Записывает в KeyValue.Tangent.ArriveTangentWeight значение FMath::Sqrt(X*X + Y * Y) * OneThird
433           Если (KeyIndex < ( Times.Num() - 1))
435             Объявляет — const float X = TickResolution.AsSeconds(Times[KeyIndex].Value - Times[KeyIndex + 1].Value);
436             Объявляет — const float LeaveTangentNormal = KeyValue.Tangent.LeaveTangent / (TimeInterval);
437             Объявляет — const float Y = LeaveTangentNormal * X;
438             Записывает в KeyValue.Tangent.LeaveTangentWeight значение FMath::Sqrt(X*X + Y*Y) * OneThird
441         Записывает в KeyValue.Tangent.TangentWeightMode значение Attributes.GetTangentWeightMode()
443         Если ( KeyValue.Tangent.TangentWeightMode != RCTWM_WeightedNone )
445           Если (KeyValue.TangentMode != RCTM_User && KeyValue.TangentMode != RCTM_Break)
448             Записывает в KeyValue.TangentMode значение RCTM_User
451         Записывает в bAutoSetTangents значение true
454       Если (Attributes.HasArriveTangent())
457         Вызывает ResetModeAndWeightForAuto(KeyValue)
459         Записывает в KeyValue.Tangent.ArriveTangent значение Attributes.GetArriveTangent() * TimeInterval
460         Если (KeyValue.InterpMode == RCIM_Cubic && KeyValue.TangentMode != RCTM_Break)
462           Записывает в KeyValue.Tangent.LeaveTangent значение KeyValue.Tangent.ArriveTangent
464         Записывает в bAutoSetTangents значение true
467       Если (Attributes.HasLeaveTangent())
470         Вызывает ResetModeAndWeightForAuto(KeyValue)
472         Записывает в KeyValue.Tangent.LeaveTangent значение Attributes.GetLeaveTangent() * TimeInterval
473         Если (KeyValue.InterpMode == RCIM_Cubic && KeyValue.TangentMode != RCTM_Break)
475           Записывает в KeyValue.Tangent.ArriveTangent значение KeyValue.Tangent.LeaveTangent
477         Записывает в bAutoSetTangents значение true
480       Если (Attributes.HasArriveTangentWeight())
483         Вызывает ResetModeAndWeightForAuto(KeyValue)
485         Записывает в KeyValue.Tangent.ArriveTangentWeight значение Attributes.GetArriveTangentWeight()
486         Если (KeyValue.InterpMode == RCIM_Cubic && KeyValue.TangentMode != RCTM_Break)
488           Записывает в KeyValue.Tangent.LeaveTangentWeight значение KeyValue.Tangent.ArriveTangentWeight
490         Записывает в bAutoSetTangents значение true
493       Если (Attributes.HasLeaveTangentWeight())
496         Вызывает ResetModeAndWeightForAuto(KeyValue)
498         Записывает в KeyValue.Tangent.LeaveTangentWeight значение Attributes.GetLeaveTangentWeight()
499         Если (KeyValue.InterpMode == RCIM_Cubic && KeyValue.TangentMode != RCTM_Break)
501           Записывает в KeyValue.Tangent.ArriveTangentWeight значение KeyValue.Tangent.LeaveTangentWeight
503         Записывает в bAutoSetTangents значение true
508   Если (bAutoSetTangents)
510     Вызывает Channel->AutoSetTangents()
513   Вызывает OnPostOwnerChanged(Section)
```

<a id="sym-1061541"></a>

## FBezierChannelCurveModel::SetKeyAttributes::__anon51e75a4f0102

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 381 · function

```
FBezierChannelCurveModel::SetKeyAttributes::__anon51e75a4f0102(ChannelValue& KeyValue)
```

Лямбда AST · строки 381–387

```
380 Захват лямбды — []
382 Если (IsAuto(KeyValue.TangentMode))
384   Записывает в KeyValue.TangentMode значение RCTM_User
385   Записывает в KeyValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
```

<a id="sym-1061542"></a>

## FBezierChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 518 · function

```
void FBezierChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 518–526

```
520 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
521 Если (Channel)
523   Вызывает OutCurveAttributes.SetPreExtrapolation(Channel->PreInfinityExtrap)
524   Вызывает OutCurveAttributes.SetPostExtrapolation(Channel->PostInfinityExtrap)
```

<a id="sym-1061543"></a>

## FBezierChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 529 · function

```
void FBezierChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 529–548

```
531 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
532 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
534 Если (Channel && Section && !this->IsReadOnly())
536   Если (InCurveAttributes.HasPreExtrapolation())
538     Записывает в Channel->PreInfinityExtrap значение InCurveAttributes.GetPreExtrapolation()
541   Если (InCurveAttributes.HasPostExtrapolation())
543     Записывает в Channel->PostInfinityExtrap значение InCurveAttributes.GetPostExtrapolation()
546   Вызывает OnPostOwnerChanged(Section)
```

<a id="sym-1061544"></a>

## FBezierChannelCurveModel::OnPostOwnerChanged

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 551 · function

```
void FBezierChannelCurveModel::OnPostOwnerChanged(TNotNull<UMovieSceneSignedObject * > InSignedOwner)
```

AST · строки 551–566

```
553 Вызывает this->LastSignature.Invalidate()
555 Вызывает InSignedOwner->MarkAsChanged()
556 Вызывает InSignedOwner->MarkPackageDirty()
558 Если (UMovieSceneSignedObject* SignedOwner = Cast<UMovieSceneSignedObject>(this->WeakOwningObject.Get()); SignedOwner && SignedOwner != InSignedOwner)
561   Вызывает SignedOwner->MarkAsChanged()
562   Вызывает SignedOwner->MarkPackageDirty()
565 Вызывает this->CurveModifiedDelegate.Broadcast()
```

<a id="sym-1061545"></a>

## FBezierChannelCurveModel::FeaturePointMethod

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 573 · function

```
void FBezierChannelCurveModel::FeaturePointMethod(double StartTime,double EndTime,double StartValue,double Mu,int Depth,int MaxDepth,double & MaxV,double & MinVal) const
```

AST · строки 573–603

```
575 Если (Depth >= MaxDepth)
577   Завершает вызов без значения
579 Объявляет — double PrevValue = StartValue;
580 Объявляет — double EvalValue;
581 Вызывает this->Evaluate(StartTime - Mu, EvalValue)
582 Объявляет — double PrevTangent = StartValue - EvalValue;
583 Обновляет EndTime операцией += с Mu
584 Цикл — for (double f = StartTime + Mu; f < EndTime; f += Mu)
586   Объявляет — double Value;
587   Вызывает this->Evaluate(f, Value)
589   Записывает в MaxV значение FMath::Max(Value, MaxV)
590   Записывает в MinVal значение FMath::Min(Value, MinVal)
591   Объявляет — double CurTangent = Value - PrevValue;
592   Если (FMath::Sign(CurTangent) != FMath::Sign(PrevTangent))
595     Объявляет — double FeaturePointTime = f - Mu * 2.0f;
596     Объявляет — double NewVal;
597     Вызывает this->Evaluate(FeaturePointTime, NewVal)
598     Вызывает FeaturePointMethod(FeaturePointTime, f,NewVal, Mu*0.4f, Depth + 1, MaxDepth, MaxV, MinVal)
600   Записывает в PrevTangent значение CurTangent
601   Записывает в PrevValue значение Value
```

<a id="sym-1061546"></a>

## FBezierChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 606 · function

```
void FBezierChannelCurveModel::GetValueRange(double InMinTime,double InMaxTime,double & MinValue,double & MaxValue) const
```

AST · строки 606–678

```
608 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
609 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
610 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
612 Если (Channel && MovieScene && !this->IsReadOnly())
614   Объявляет — const TConstArrayView<FFrameNumber> Times = Channel->GetData().GetTimes();
615   Объявляет — const TConstArrayView<ChannelValue> Values = Channel->GetData().GetValues();
617   Если (Times.Num() == 0)
620     Записывает в MinValue значение MaxValue = Channel->GetDefault().Get(0.f)
622   Иначе
624     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
625     Объявляет — const double ToTime = TickResolution.AsInterval();
626     Объявляет — const int32 LastKeyIndex = Values.Num() - 1;
627     Записывает в MinValue значение TNumericLimits<double>::Max()
628     Записывает в MaxValue значение TNumericLimits<double>::Lowest()
630     Цикл — for (int32 i = 0; i < Values.Num(); i++)
632       Объявляет — const double KeyTime = static_cast<double>(Times[i].Value) * ToTime;
633       Если (KeyTime < InMinTime)
635         Переходит к следующей итерации — continue;
637       Если (KeyTime > InMaxTime)
639         Выходит из ближайшего цикла или switch — break;
642       Объявляет — const ChannelValue& Key = Values[i];
643       Записывает в MinValue значение FMath::Min(MinValue, static_cast<double>(Key.Value))
644       Записывает в MaxValue значение FMath::Max(MaxValue, static_cast<double>(Key.Value))
646       Объявляет — const bool bNeedsCubicEstimation = Key.InterpMode == RCIM_Cubic && i != LastKeyIndex;
647       Объявляет — const bool bIsWeighted = Key.Tangent.TangentWeightMode != RCTWM_WeightedNone;
648       Если (bNeedsCubicEstimation && !bIsWeighted)
654         Объявляет — const UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel->ComputeExtents(Times[i].Value, Times[i + 1].Value);
655         Записывает в MinValue значение FMath::Min(MinValue, Extents.MinValue)
656         Записывает в MaxValue значение FMath::Max(MaxValue, Extents.MaxValue)
658       Иначе
658         Если (bNeedsCubicEstimation && bIsWeighted)
662           Объявляет — const double NextTime = static_cast<double>(Times[i + 1].Value) * ToTime;
663           Объявляет — const double TimeStep = (NextTime - KeyTime) * 0.2f;
664           Вызывает FeaturePointMethod(KeyTime, NextTime, Key.Value, TimeStep, 0, 3, MaxValue, MinValue)
670 Если (MinValue == TNumericLimits<double>::Max())
672   Записывает в MinValue значение 0.0
674 Если (MaxValue == TNumericLimits<double>::Lowest())
676   Записывает в MaxValue значение 0.0
```

<a id="sym-1061547"></a>

## FBezierChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 682 · function

```
void FBezierChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 682–687

```
684 Объявляет — const double InMinTime = TNumericLimits<double>::Lowest();
685 Объявляет — const double InMaxTime = TNumericLimits<double>::Max();
686 Вызывает GetValueRange(InMinTime, InMaxTime, MinValue, MaxValue)
```

<a id="sym-1061548"></a>

## FBezierChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 690 · function

```
double FBezierChannelCurveModel::GetKeyValue(TArrayView<const ChannelValue> Values,int32 Index) const
```

AST · строки 690–693

```
692 Возвращает Values[Index].Value
```

<a id="sym-1061549"></a>

## FBezierChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 696 · function

```
void FBezierChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

AST · строки 696–705

```
698 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
700 Если (Channel)
702   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
703   Записывает в ChannelData.GetValues()[Index].Value значение KeyValue
```

<a id="sym-1061550"></a>

## FBezierChannelCurveModel::HasDefaultValue

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 708 · function

```
bool FBezierChannelCurveModel::HasDefaultValue() const
```

AST · строки 708–715

```
710 Если (const ChannelType* Channel = this->GetChannelHandle().Get())
712   Возвращает Channel->GetDefault().IsSet()
714 Возвращает false
```

<a id="sym-1061551"></a>

## FBezierChannelCurveModel::GetDefaultValue

Source/Editor/MovieSceneTools/Private/Channels/BezierChannelCurveModel.cpp, строка 718 · function

```
double FBezierChannelCurveModel::GetDefaultValue() const
```

AST · строки 718–728

```
720 Если (const ChannelType* Channel = this->GetChannelHandle().Get())
722   Если (HasDefaultValue())
724     Возвращает static_cast<double>(Channel->GetDefault().GetValue())
727 Возвращает 0.0
```

<a id="sym-1061552"></a>

## FBoolChannelBufferedCurveModel::FBoolChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 44 · function

```
FBoolChannelBufferedCurveModel::FBoolChannelBufferedCurveModel(const FMovieSceneBoolChannel * InMovieSceneBoolChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 44–49

```
46 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InMovieSceneBoolChannel) , WeakSection(InWeakSection)
49 Пустое тело функции.
```

<a id="sym-1061553"></a>

## FBoolChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 51 · function

```
void FBoolChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 51–77

```
53 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
55 Если (Section)
57   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
59   Объявляет — TMovieSceneChannelData<const bool> ChannelData = Channel.GetData();
60   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
61   Объявляет — TArrayView<const bool> Values = ChannelData.GetValues();
63   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
64   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
66   Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * TickResolution).FloorToFrame();
67   Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * TickResolution).CeilToFrame();
69   Объявляет — const int32 StartingIndex = Algo::UpperBound(Times, StartFrame);
70   Объявляет — const int32 EndingIndex = Algo::LowerBound(Times, EndFrame);
72   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
74     Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, double(Values[KeyIndex])))
```

<a id="sym-1061554"></a>

## FBoolChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 79 · function

```
bool FBoolChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061555"></a>

## FBoolChannelCurveModel::FBoolChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 89 · function

```
FBoolChannelCurveModel::FBoolChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneBoolChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 89–92

```
90 Инициализирует — : FChannelCurveModel<FMovieSceneBoolChannel, bool, bool>(InChannel, OwningSection, InWeakSequencer)
91 Пустое тело функции.
```

<a id="sym-1061556"></a>

## FBoolChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 94 · function

```
void FBoolChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 94–103

```
96 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
98   Объявляет — UBoolChannelKeyProxy* NewProxy = NewObject<UBoolChannelKeyProxy>(GetTransientPackage(), NAME_None);
100   Вызывает NewProxy->Initialize(InKeyHandles[Index], GetChannelHandle(), this->GetOwningObjectOrOuter<UMovieSceneSection>())
101   Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1061557"></a>

## FBoolChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 105 · function

```
TUniquePtr<IBufferedCurveModel> FBoolChannelCurveModel::CreateBufferedCurveCopy() const
```

AST · строки 105–129

```
107 Объявляет — FMovieSceneBoolChannel* Channel = GetChannelHandle().Get();
108 Если (Channel)
110   Объявляет — TArray<FKeyHandle> TargetKeyHandles;
111   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
113   Объявляет — TRange<FFrameNumber> TotalRange = ChannelData.GetTotalRange();
114   Вызывает ChannelData.GetKeys(TotalRange, nullptr, &TargetKeyHandles)
116   Объявляет — TArray<FKeyPosition> KeyPositions;
117   Вызывает KeyPositions.SetNumUninitialized(GetNumKeys())
118   Объявляет — TArray<FKeyAttributes> KeyAttributes;
119   Вызывает KeyAttributes.SetNumUninitialized(GetNumKeys())
120   Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
121   Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
123   Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
124   Вызывает GetValueRange(ValueMin, ValueMax)
126   Возвращает MakeUnique<FBoolChannelBufferedCurveModel>(Channel, this->GetOwningObjectOrOuter<UMovieSceneSection>(), MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
128 Возвращает nullptr
```

<a id="sym-1061558"></a>

## FBoolChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 131 · function

```
void FBoolChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 131–139

```
133 Объявляет — FMovieSceneBoolChannel* Channel = GetChannelHandle().Get();
134 Если (Channel)
136   Вызывает OutCurveAttributes.SetPreExtrapolation(Channel->PreInfinityExtrap)
137   Вызывает OutCurveAttributes.SetPostExtrapolation(Channel->PostInfinityExtrap)
```

<a id="sym-1061559"></a>

## FBoolChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 141 · function

```
void FBoolChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 141–161

```
143 Объявляет — FMovieSceneBoolChannel* Channel = GetChannelHandle().Get();
144 Объявляет — UMovieSceneSection* Section = this->GetOwningObjectOrOuter<UMovieSceneSection>();
145 Если (Channel && Section && !IsReadOnly())
147   Вызывает Section->MarkAsChanged()
149   Если (InCurveAttributes.HasPreExtrapolation())
151     Записывает в Channel->PreInfinityExtrap значение InCurveAttributes.GetPreExtrapolation()
154   Если (InCurveAttributes.HasPostExtrapolation())
156     Записывает в Channel->PostInfinityExtrap значение InCurveAttributes.GetPostExtrapolation()
159   Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1061560"></a>

## FBoolChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 163 · function

```
double FBoolChannelCurveModel::GetKeyValue(TArrayView<const bool> Values,int32 Index) const
```

AST · строки 163–166

```
165 Возвращает (double)Values[Index]
```

<a id="sym-1061561"></a>

## FBoolChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelCurveModel.cpp, строка 168 · function

```
void FBoolChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

AST · строки 168–177

```
170 Объявляет — FMovieSceneBoolChannel* Channel = GetChannelHandle().Get();
172 Если (Channel)
174   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
175   Записывает в ChannelData.GetValues()[Index] значение KeyValue > 0 ? true : false
```

<a id="sym-1061562"></a>

## UBoolChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.cpp, строка 14 · function

```
void UBoolChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneBoolChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

AST · строки 14–19

```
16 Записывает в KeyHandle значение InKeyHandle
17 Записывает в ChannelHandle значение InChannelHandle
18 Записывает в WeakSection значение InWeakSection
```

<a id="sym-1061563"></a>

## UBoolChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.cpp, строка 21 · function

```
void UBoolChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–33

```
23 Объявляет — bool bNewValue = bValue;
25 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
27   Записывает в bNewValue значение !bNewValue
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
32 Вызывает OnProxyValueChanged(ChannelHandle, WeakSection.Get(), KeyHandle, bNewValue, Time)
```

<a id="sym-1061564"></a>

## UBoolChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.cpp, строка 35 · function

```
void UBoolChannelKeyProxy::UpdateValuesFromRawData()
```

AST · строки 35–43

```
37 Вызывает RefreshCurrentValue(ChannelHandle, KeyHandle, bValue, Time)
39 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
41   Записывает в bValue значение !bValue
```

<a id="sym-1061565"></a>

## UBoolChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.h, строка 29 · prototype

```
void UBoolChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneBoolChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061562)

Комментарий исходника

```
Initialize this key proxy object by caching the underlying key object, and retrieving the time/value each tick
```

<a id="sym-1061566"></a>

## UBoolChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.h, строка 34 · prototype

```
void UBoolChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061563)

Комментарий исходника

```
Apply this class's properties to the underlying key
```

<a id="sym-1061567"></a>

## UBoolChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/BoolChannelKeyProxy.h, строка 37 · prototype

```
void UBoolChannelKeyProxy::UpdateValuesFromRawData()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061564)

Комментарий исходника

```
Update this class's properties from the underlying key
```

<a id="sym-1061568"></a>

## AddOrUpdateKeyImpl

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 75 · function

```
FKeyHandle AddOrUpdateKeyImpl(ChannelType * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<ValueType> & ExternalValue,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 75–218

```
77 Объявляет — using namespace UE::MovieScene;
79 Объявляет — const FMovieSceneSequenceID SequenceID = Sequencer.GetFocusedTemplateID();
82 Объявляет — UObject* FirstBoundObject = nullptr;
83 Объявляет — TOptional<ValueType> CurrentBoundObjectValue;
84 Если (InObjectBindingID.IsValid())
86   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(InObjectBindingID, SequenceID))
88     Если (UObject* Object = WeakObject.Get())
90       Записывает в FirstBoundObject значение Object
92       Если (ExternalValue.OnGetExternalValue)
94         Записывает в CurrentBoundObjectValue значение ExternalValue.OnGetExternalValue(*Object, PropertyBindings)
97       Выходит из ближайшего цикла или switch — break;
106 Объявляет — ValueType NewValue = Channel->GetDefault().Get(0.f);
108 Объявляет — const bool bWasEvaluated = Channel->Evaluate(InTime, NewValue);
110 Если (CurrentBoundObjectValue.IsSet() && SectionToKey)
112   Если (ExternalValue.OnGetCurrentValueAndWeight)
115     Объявляет — ValueType CurrentValue = CurrentBoundObjectValue.Get(0.0f);
116     Объявляет — float CurrentWeight = 1.0f;
117     Объявляет — FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer.GetEvaluationTemplate();
118     Вызывает ExternalValue.OnGetCurrentValueAndWeight(FirstBoundObject, SectionToKey, InTime, Sequencer.GetFocusedTickResolution(), EvaluationTemplate, CurrentValue, CurrentWeight)
120     Если (CurrentBoundObjectValue.IsSet())
122       Если (bWasEvaluated)
124         Объявляет — ValueType CurrentGlobalValue = CurrentBoundObjectValue.GetValue();
125         Записывает в NewValue значение (CurrentBoundObjectValue.Get(0.0f) - CurrentValue) * CurrentWeight + NewValue
127       Иначе
129         Записывает в NewValue значение CurrentBoundObjectValue.Get(0.0f)
133   Иначе
136     Объявляет — FSystemInterrogator Interrogator;
137     Вызывает Interrogator.TrackImportedEntities(true)
139     Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &Interrogator.GetLinker()->EntityManager);
141     Объявляет — UMovieSceneTrack* TrackToKey = SectionToKey->GetTypedOuter<UMovieSceneTrack>();
146     Объявляет — FInterrogationKey InterrogationKey(FInterrogationKey::Default());
147     Объявляет — UMovieScenePropertyTrack* PropertyTrackToKey = Cast<UMovieScenePropertyTrack>(TrackToKey);
148     Если (PropertyTrackToKey != nullptr)
150       Объявляет — const FInterrogationChannel InterrogationChannel = Interrogator.AllocateChannel(FirstBoundObject, PropertyTrackToKey->GetPropertyBinding());
151       Записывает в InterrogationKey.Channel значение InterrogationChannel
152       Вызывает Interrogator.ImportTrack(TrackToKey, InterrogationChannel)
154     Иначе
156       Вызывает Interrogator.ImportTrack(TrackToKey, FInterrogationChannel::Default())
160     Вызывает Interrogator.AddInterrogation(InTime)
161     Вызывает Interrogator.Update()
163     Объявляет — const FMovieSceneEntityID EntityID = Interrogator.FindEntityFromOwner(InterrogationKey, SectionToKey, 0);
165     Объявляет — UMovieSceneInterrogatedPropertyInstantiatorSystem* System = Interrogator.GetLinker()->FindSystem<UMovieSceneInterrogatedPropertyInstantiatorSystem>();
167     Если (ensure(System) && EntityID)
169       Объявляет — const FMovieSceneChannelProxy& SectionChannelProxy = SectionToKey->GetChannelProxy();
170       Объявляет — const FName ChannelTypeName = Channel->StaticStruct()->GetFName();
171       Объявляет — int32 ChannelIndex = SectionChannelProxy.FindIndex(ChannelTypeName, Channel);
173       Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
176       Объявляет — int32 BoundPropertyDefinitionIndex = INDEX_NONE;
177       Объявляет — TArrayView<const FPropertyDefinition> PropertyDefinitions = BuiltInComponents->PropertyRegistry.GetProperties();
178       Цикл — for (int32 Index = 0; Index < PropertyDefinitions.Num(); ++Index)
180         Объявляет — const FPropertyDefinition& PropertyDefinition = PropertyDefinitions[Index];
181         Если (Interrogator.GetLinker()->EntityManager.HasComponent(EntityID, PropertyDefinition.PropertyType))
183           Записывает в BoundPropertyDefinitionIndex значение Index
184           Выходит из ближайшего цикла или switch — break;
188       Если (ensure(ChannelIndex != INDEX_NONE && BoundPropertyDefinitionIndex != INDEX_NONE))
190         Объявляет — const FPropertyDefinition& BoundPropertyDefinition = PropertyDefinitions[BoundPropertyDefinitionIndex];
192         Вызывает check(FirstBoundObject != nullptr)
193         Объявляет — TComponentLock<TReadOptional<FBoundObjectResolver>> Resolver = Interrogator.GetLinker()->EntityManager.ReadComponent(EntityID, BuiltInComponents->BoundObjectResolver);
195         Если (Resolver)
197           Записывает в FirstBoundObject значение (*Resolver)(FirstBoundObject)
198           Вызывает check(FirstBoundObject != nullptr)
201         Объявляет — FDecompositionQuery Query;
202         Записывает в Query.Entities значение MakeArrayView(&EntityID, 1)
203         Записывает в Query.bConvertFromSourceEntityIDs значение false
204         Записывает в Query.Object значение FirstBoundObject
206         Объявляет — FIntermediate3DTransform InTransformData;
208         Объявляет — TRecompositionResult<double> RecomposeResult = System->RecomposeBlendChannel(BoundPropertyDefinition, ChannelIndex, Query, (double)CurrentBoundObjectValue.Get(0.f));
210         Записывает в NewValue значение (ValueType)RecomposeResult.Values[0]
215 Объявляет — using namespace UE::MovieScene;
216 Объявляет — EMovieSceneKeyInterpolation KeyInterpolation = GetInterpolationMode(Channel,InTime,Sequencer.GetKeyInterpolation());
217 Возвращает AddKeyToChannel(Channel, InTime, NewValue, KeyInterpolation)
```

<a id="sym-1061569"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 220 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneFloatChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<float> & ExternalValue,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 220–223

```
222 Возвращает AddOrUpdateKeyImpl<FMovieSceneFloatChannel, float>(Channel, SectionToKey, ExternalValue, InTime, Sequencer, InObjectBindingID, PropertyBindings)
```

<a id="sym-1061570"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 225 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneDoubleChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<double> & ExternalValue,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 225–228

```
227 Возвращает AddOrUpdateKeyImpl<FMovieSceneDoubleChannel, double>(Channel, SectionToKey, ExternalValue, InTime, Sequencer, InObjectBindingID, PropertyBindings)
```

<a id="sym-1061571"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 230 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneTimeWarpChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 230–234

```
232 Объявляет — TMovieSceneExternalValue<double> ExternalValue;
233 Возвращает AddOrUpdateKey(Channel, SectionToKey, ExternalValue, InTime, Sequencer, InObjectBindingID, PropertyBindings)
```

<a id="sym-1061572"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 236 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneActorReferenceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 236–275

```
238 Если (PropertyBindings && InObjectBindingID.IsValid())
240   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(InObjectBindingID, Sequencer.GetFocusedTemplateID()))
242     Если (UObject* Object = WeakObject.Get())
245       Объявляет — AActor* CurrentActor = Cast<AActor>(PropertyBindings->GetCurrentValue<UObject*>(*Object));
246       Если (CurrentActor)
248         Объявляет — FMovieSceneObjectBindingID Binding;
250         Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(CurrentActor);
251         Если (Spawnable.IsSet())
254           Записывает в Binding значение UE::MovieScene::FRelativeObjectBindingID(Sequencer.GetFocusedTemplateID(), Spawnable->SequenceID, Spawnable->ObjectBindingID, Sequencer)
256         Иначе
258           Объявляет — FGuid ThisGuid = Sequencer.GetHandleToObject(CurrentActor);
259           Записывает в Binding значение UE::MovieScene::FRelativeObjectBindingID(ThisGuid)
262         Объявляет — int32 NewIndex = Channel->GetData().AddKey(InTime, Binding);
264         Возвращает Channel->GetData().GetHandle(NewIndex)
270 Объявляет — FMovieSceneActorReferenceKey NewValue;
272 Вызывает Channel->Evaluate(InTime, NewValue)
274 Возвращает Channel->GetData().UpdateOrAddKey(InTime, NewValue)
```

<a id="sym-1061573"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 277 · function

```
bool CanCreateKeyEditor(const FMovieSceneBoolChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 277–280

```
279 Возвращает true
```

<a id="sym-1061574"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 281 · function

```
bool CanCreateKeyEditor(const FMovieSceneByteChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–284

```
283 Возвращает true
```

<a id="sym-1061575"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 285 · function

```
bool CanCreateKeyEditor(const FMovieSceneIntegerChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–288

```
287 Возвращает true
```

<a id="sym-1061576"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 289 · function

```
bool CanCreateKeyEditor(const FMovieSceneFloatChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-1061577"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 293 · function

```
bool CanCreateKeyEditor(const FMovieSceneDoubleChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–296

```
295 Возвращает true
```

<a id="sym-1061578"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 297 · function

```
bool CanCreateKeyEditor(const FMovieSceneStringChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–300

```
299 Возвращает true
```

<a id="sym-1061579"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 301 · function

```
bool CanCreateKeyEditor(const FMovieSceneTextChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–304

```
303 Возвращает true
```

<a id="sym-1061580"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 305 · function

```
bool CanCreateKeyEditor(const FMovieSceneObjectPathChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–308

```
307 Возвращает true
```

<a id="sym-1061581"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 310 · function

```
bool CanCreateKeyEditor(const FMovieSceneActorReferenceChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 310–313

```
312 Возвращает true
```

<a id="sym-1061582"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 315 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneBoolChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 315–329

```
317 Объявляет — const TMovieSceneExternalValue<bool>* ExternalValue = Channel.GetExtendedEditorData();
318 Если (!ExternalValue)
320   Возвращает SNullWidget::NullWidget
323 Объявляет — TSequencerKeyEditor<FMovieSceneBoolChannel, bool> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
327 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
328 Возвращает SNew(SBoolCurveKeyEditor, KeyEditor)
```

<a id="sym-1061583"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 332 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneIntegerChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 332–348

```
334 Объявляет — const TMovieSceneExternalValue<int32>* ExternalValue = Channel.GetExtendedEditorData();
335 Если (!ExternalValue)
337   Возвращает SNullWidget::NullWidget
340 Объявляет — TSequencerKeyEditor<FMovieSceneIntegerChannel, int32> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
344 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
346 Операция — typedef SNumericKeyEditor<FMovieSceneIntegerChannel, int32> KeyEditorType;
347 Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1061584"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 351 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneFloatChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 351–367

```
353 Объявляет — const TMovieSceneExternalValue<float>* ExternalValue = Channel.GetExtendedEditorData();
354 Если (!ExternalValue)
356   Возвращает SNullWidget::NullWidget
359 Объявляет — TSequencerKeyEditor<FMovieSceneFloatChannel, float> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
363 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
365 Операция — typedef SNumericKeyEditor<FMovieSceneFloatChannel, float> KeyEditorType;
366 Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1061585"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 370 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 370–386

```
372 Объявляет — TFunction<TOptional<double>(UObject&, FTrackInstancePropertyBindings*)> ExternalValue;
373 Если (const TMovieSceneExternalValue<double>* ExternalValuePtr = Channel.GetExtendedEditorData())
375   Записывает в ExternalValue значение ExternalValuePtr->OnGetExternalValue
378 Объявляет — TSequencerKeyEditor<FMovieSceneDoubleChannel, double> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue );
382 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
384 Операция — typedef SNumericKeyEditor<FMovieSceneDoubleChannel, double> KeyEditorType;
385 Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1061586"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 389 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneStringChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 389–404

```
391 Объявляет — const TMovieSceneExternalValue<FString>* ExternalValue = Channel.GetExtendedEditorData();
392 Если (!ExternalValue)
394   Возвращает SNullWidget::NullWidget
397 Объявляет — TSequencerKeyEditor<FMovieSceneStringChannel, FString> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
401 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
403 Возвращает SNew(SStringCurveKeyEditor, KeyEditor)
```

<a id="sym-1061587"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 406 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneTextChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 406–421

```
408 Объявляет — const TMovieSceneExternalValue<FText>* ExternalValue = Channel.GetExtendedEditorData();
409 Если (!ExternalValue)
411   Возвращает SNullWidget::NullWidget
414 Объявляет — TSequencerKeyEditor<FMovieSceneTextChannel, FText> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
418 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
420 Возвращает SNew(STextCurveKeyEditor, KeyEditor)
```

<a id="sym-1061588"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 423 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneByteChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 423–447

```
425 Объявляет — const TMovieSceneExternalValue<uint8>* ExternalValue = Channel.GetExtendedEditorData();
426 Объявляет — const FMovieSceneByteChannel* RawChannel = Channel.Get();
427 Если (!ExternalValue || !RawChannel)
429   Возвращает SNullWidget::NullWidget
432 Объявляет — TSequencerKeyEditor<FMovieSceneByteChannel, uint8> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
436 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
438 Если (UEnum* Enum = RawChannel->GetEnum())
440   Возвращает SNew(SEnumCurveKeyEditor, KeyEditor, Enum)
442 Иначе
444   Операция — typedef SNumericKeyEditor<FMovieSceneByteChannel, uint8> KeyEditorType;
445   Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1061589"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 449 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneObjectPathChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 449–544

```
451 Объявляет — const TMovieSceneExternalValue<UObject*>* ExternalValue = Channel.GetExtendedEditorData();
452 Объявляет — const FMovieSceneObjectPathChannel* RawChannel = Channel.Get();
453 Объявляет — UMovieSceneObjectPropertyTrack* ObjectPathTrack = Cast<UMovieSceneObjectPropertyTrack>(Params.OwningSection->GetOuter());
455 Если (ExternalValue && RawChannel)
457   Объявляет — TSequencerKeyEditor<FMovieSceneObjectPathChannel, UObject*> KeyEditor(Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue);
458   Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
460   Объявляет — UClass* PropertyClass = ObjectPathTrack ? ObjectPathTrack->PropertyClass.Get() : nullptr;
461   Объявляет — const bool bClassPicker = ObjectPathTrack ? ObjectPathTrack->bClassProperty : false;
462   Если (bClassPicker)
464     Объявляет — auto OnSetClassLambda = [KeyEditor](const UClass* Class) mutable { FScopedTransaction Transaction(LOCTEXT("SetObjectPathKey", "Set Object Path Key Value")); KeyEditor.SetValueWithNotify(const_cast<UClass*>(Class), EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); };
470     Объявляет — auto GetSelectedClassLambda = [KeyEditor]() -> const UClass* { return Cast<UClass>(KeyEditor.GetCurrentValue()); };
475     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(100.f) [ SNew(SClassPropertyEntryBox) .MetaClass(PropertyClass) .SelectedClass_Lambda(GetSelectedClassLambda) .OnSetClass_Lambda(OnSetClassLambda) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ SNew(SSpacer) ]
497   Иначе
499     Объявляет — auto OnSetObjectLambda = [KeyEditor](const FAssetData& Asset) mutable { FScopedTransaction Transaction(LOCTEXT("SetObjectPathKey", "Set Object Path Key Value")); KeyEditor.SetValueWithNotify(Asset.GetAsset(), EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); };
505     Объявляет — auto GetObjectPathLambda = [KeyEditor]() -> FString { UObject* Obj = KeyEditor.GetCurrentValue(); return Obj ? Obj->GetPathName() : FString(); };
511     Объявляет — TArray<FAssetData> AssetDataArray;
513     Объявляет — UMovieSceneSequence* Sequence = Params.Sequencer->GetFocusedMovieSceneSequence();
514     Вызывает AssetDataArray.Add((FAssetData)Sequence)
516     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(100.f) [ SNew(SObjectPropertyEntryBox) .DisplayBrowse(true) .DisplayUseSelected(false) .ObjectPath_Lambda(GetObjectPathLambda) .AllowedClass(RawChannel->GetPropertyClass()) .OnObjectChanged_Lambda(OnSetObjectLambda) .OwnerAssetDataArray(AssetDataArray) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ SNew(SSpacer) ]
543 Возвращает SNullWidget::NullWidget
```

<a id="sym-1061590"></a>

## CreateKeyEditor::__anon261a63e90102

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 465 · function

```
CreateKeyEditor::__anon261a63e90102(const UClass* Class)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — [KeyEditor]
466 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetObjectPathKey", "Set Object Path Key Value"));
467 Вызывает KeyEditor.SetValueWithNotify(const_cast<UClass*>(Class), EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1061591"></a>

## CreateKeyEditor::__anon261a63e90202

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 471 · function

```
const UClass * CreateKeyEditor::__anon261a63e90202()
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [KeyEditor]
472 Возвращает Cast<UClass>(KeyEditor.GetCurrentValue())
```

<a id="sym-1061592"></a>

## CreateKeyEditor::__anon261a63e90302

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 500 · function

```
CreateKeyEditor::__anon261a63e90302(const FAssetData& Asset)
```

Лямбда AST · строки 500–503

```
499 Захват лямбды — [KeyEditor]
501 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetObjectPathKey", "Set Object Path Key Value"));
502 Вызывает KeyEditor.SetValueWithNotify(Asset.GetAsset(), EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1061593"></a>

## CreateKeyEditor::__anon261a63e90402

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 506 · function

```
FString CreateKeyEditor::__anon261a63e90402()
```

Лямбда AST · строки 506–509

```
505 Захват лямбды — [KeyEditor]
507 Объявляет — UObject* Obj = KeyEditor.GetCurrentValue();
508 Возвращает Obj ? Obj->GetPathName() : FString()
```

<a id="sym-1061594"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 546 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 546–567

```
548 Объявляет — TFunction<TOptional<double>(UObject&, FTrackInstancePropertyBindings*)> ExternalValue;
550 Объявляет — TSequencerKeyEditor<FMovieSceneTimeWarpChannel, double> KeyEditor( Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue );
555 Вызывает KeyEditor.SetApplyInUnwarpedLocalSpace(true)
556 Вызывает KeyEditor.SetOwningObject(Cast<UMovieSceneSignedObject>(Params.OwningObject))
558 Объявляет — const FMovieSceneTimeWarpChannel* ChannelPtr = Channel.Get();
559 Если (ChannelPtr && ChannelPtr->Domain == UE::MovieScene::ETimeWarpChannelDomain::Time)
562   Вызывает KeyEditor.SetNumericTypeInterface(Params.Sequencer->GetNumericTypeInterface())
565 Операция — typedef SNumericKeyEditor<FMovieSceneTimeWarpChannel, double> KeyEditorType;
566 Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1061595"></a>

## GetTypedChannels

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 570 · function

```
void GetTypedChannels(ISequencer * Sequencer,const TSet<TWeakObjectPtr<UMovieSceneSection>> & WeakSections,TArray<ChannelType * > & Channels)
```

AST · строки 570–600

```
573 Объявляет — TArray<const IKeyArea*> KeyAreas;
574 Вызывает Sequencer->GetSelectedKeyAreas(KeyAreas)
575 Перебор — for (const IKeyArea* KeyArea : KeyAreas)
577   Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
578   Если (Handle.GetChannelTypeName() == ChannelType::StaticStruct()->GetFName())
580     Объявляет — ChannelType* Channel = static_cast<ChannelType*>(Handle.Get());
581     Вызывает Channels.Add(Channel)
586 Если (Channels.Num() == 0)
588   Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
590     Если (UMovieSceneSection* Section = WeakSection.Get())
592       Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
593       Перебор — for (ChannelType* Channel : ChannelProxy.GetChannels<ChannelType>())
595         Вызывает Channels.Add(Channel)
```

<a id="sym-1061596"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 603 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetActorReferenceKey,FMovieSceneActorReferenceKey)
```

Явное объявление · строки 603–603

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetActorReferenceKey,FMovieSceneActorReferenceKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1061597"></a>

## SActorReferenceBox::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 608 · function

```
SActorReferenceBox::SLATE_BEGIN_ARGS(SActorReferenceBox)
```

AST · строки 608–609

```
609 Пустое тело функции.
```

<a id="sym-1061598"></a>

## SActorReferenceBox::SLATE_ATTRIBUTE

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 610 · function

```
SActorReferenceBox::SLATE_ATTRIBUTE(FMovieSceneActorReferenceKey,ActorReferenceKey)
```

Границы Ctags · строки 610–661

```
617 Записывает в WeakSequencer значение InSequencer
618 Записывает в LocalSequenceID значение InSequencer.Pin()->GetFocusedTemplateID()
620 Записывает в Key значение InArgs._ActorReferenceKey
621 Записывает в SetKey значение InArgs._OnSetActorReferenceKey
623 Записывает в OnGlobalTimeChangedHandle значение WeakSequencer.Pin()->OnGlobalTimeChanged().AddRaw(this, &SActorReferenceBox::GlobalTimeChanged)
624 Записывает в OnMovieSceneDataChangedHandle значение WeakSequencer.Pin()->OnMovieSceneDataChanged().AddRaw(this, &SActorReferenceBox::MovieSceneDataChanged)
626 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(100.f) [ SNew(SComboButton) .OnGetMenuContent(this, &SActorReferenceBox::GetPickerMenu) .ContentPadding(FMargin(0.0, 0.0)) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ GetCurrentItemWidget( SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ GetWarningWidget() ] ]
660 Вызывает Update()
```

<a id="sym-1061599"></a>

## SActorReferenceBox::~SActorReferenceBox

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 663 · function

```
SActorReferenceBox::~SActorReferenceBox()
```

AST · строки 663–670

```
665 Если (WeakSequencer.IsValid())
667   Вызывает WeakSequencer.Pin()->OnGlobalTimeChanged().Remove(OnGlobalTimeChangedHandle)
668   Вызывает WeakSequencer.Pin()->OnMovieSceneDataChanged().Remove(OnMovieSceneDataChangedHandle)
```

<a id="sym-1061600"></a>

## SActorReferenceBox::GetSequence

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 672 · function

```
UMovieSceneSequence * SActorReferenceBox::GetSequence() const
```

AST · строки 672–675

```
674 Возвращает WeakSequencer.Pin()->GetFocusedMovieSceneSequence()
```

<a id="sym-1061601"></a>

## SActorReferenceBox::SetCurrentValue

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 678 · function

```
void SActorReferenceBox::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

AST · строки 678–681

```
680 Вызывает SetKey.Execute(FMovieSceneActorReferenceKey(InBindingId))
```

<a id="sym-1061602"></a>

## SActorReferenceBox::GetCurrentValue

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 684 · function

```
FMovieSceneObjectBindingID SActorReferenceBox::GetCurrentValue() const
```

AST · строки 684–687

```
686 Возвращает Key.Get().Object
```

<a id="sym-1061603"></a>

## SActorReferenceBox::GlobalTimeChanged

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 689 · function

```
void SActorReferenceBox::GlobalTimeChanged()
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает Update()
```

<a id="sym-1061604"></a>

## SActorReferenceBox::MovieSceneDataChanged

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 694 · function

```
void SActorReferenceBox::MovieSceneDataChanged(EMovieSceneDataChangeType)
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает Update()
```

<a id="sym-1061605"></a>

## SActorReferenceBox::Update

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 699 · function

```
void SActorReferenceBox::Update()
```

AST · строки 699–709

```
701 Если (IsEmpty())
703   Вызывает Initialize()
705 Иначе
707   Вызывает UpdateCachedData()
```

<a id="sym-1061606"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 721 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneActorReferenceChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 721–837

```
723 Объявляет — const FMovieSceneActorReferenceChannel* RawChannel = Channel.Get();
724 Если (!RawChannel)
726   Возвращает SNullWidget::NullWidget
729 Объявляет — TFunction<TOptional<FMovieSceneActorReferenceKey>(UObject&, FTrackInstancePropertyBindings*)> Func;
731 Объявляет — TSequencerKeyEditor<FMovieSceneActorReferenceChannel, FMovieSceneActorReferenceKey> KeyEditor(Params.ObjectBindingID, Channel, Params.OwningSection, Params.Sequencer, Params.PropertyBindings, Func);
733 Объявляет — auto OnSetCurrentValueLambda = [KeyEditor](const FMovieSceneActorReferenceKey& ActorKey) mutable { FScopedTransaction Transaction(LOCTEXT("SetActorReferenceKey", "Set Actor Reference Key Value")); KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); // Look for components to choose ISequencer* Sequencer = KeyEditor.GetSequencer(); TArray<USceneComponent*> ComponentsWithSockets; AActor* Actor = nullptr; for (TWeakObjectPtr<> WeakObject : ActorKey.Object.ResolveBoundObjects(Sequencer->GetFocusedTemplateID(), *Sequencer)) { Actor = Cast<AActor>(WeakObject.Get()); if (Actor) { TInlineComponentArray<USceneComponent*> Components(Actor); for (USceneComponent* Component : Components) { if (Component && Component->HasAnySockets()) { ComponentsWithSockets.Add(Component); } } break; } } if (ComponentsWithSockets.Num() == 0 || !Actor) { return; } // Pop up a component chooser FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); TSharedPtr<SWidget> ComponentMenuWidget = SNew(SComponentChooserPopup) .Actor(Actor) .OnComponentChosen_Lambda([Actor, LevelEditor, KeyEditor, ActorKey = ActorKey](FName InComponentName) mutable { // ActorKey is self-captured so that the lambda can mutate its copy. ActorKey.ComponentName = InComponentName; KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); // Look for sockets to choose USceneComponent* ComponentWithSockets = nullptr; TInlineComponentArray<USceneComponent*> Components(Actor); for (USceneComponent* Component : Components) { if (Component && Component->GetFName() == InComponentName) { ComponentWithSockets = Component; break; } } if (!ComponentWithSockets) { return; } // Pop up a socket chooser TSharedPtr<SWidget> SocketMenuWidget = SNew(SSocketChooserPopup) .SceneComponent(ComponentWithSockets) .OnSocketChosen_Lambda([=](FName InSocketName) mutable { ActorKey.SocketName = InSocketName; KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); } ); // Create as context menu FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), SocketMenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } ); // Create as context menu FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), ComponentMenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); };
829 Объявляет — auto GetCurrentValueLambda = [KeyEditor]() -> FMovieSceneActorReferenceKey { return KeyEditor.GetCurrentValue(); };
834 Возвращает SNew(SActorReferenceBox, Params.Sequencer) .ActorReferenceKey_Lambda(GetCurrentValueLambda) .OnSetActorReferenceKey_Lambda(OnSetCurrentValueLambda)
```

<a id="sym-1061607"></a>

## CreateKeyEditor::__anon261a63e90502

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 734 · function

```
CreateKeyEditor::__anon261a63e90502(const FMovieSceneActorReferenceKey& ActorKey)
```

Лямбда AST · строки 734–827

```
733 Захват лямбды — [KeyEditor]
735 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetActorReferenceKey", "Set Actor Reference Key Value"));
736 Вызывает KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
739 Объявляет — ISequencer* Sequencer = KeyEditor.GetSequencer();
740 Объявляет — TArray<USceneComponent*> ComponentsWithSockets;
741 Объявляет — AActor* Actor = nullptr;
742 Перебор — for (TWeakObjectPtr<> WeakObject : ActorKey.Object.ResolveBoundObjects(Sequencer->GetFocusedTemplateID(), *Sequencer))
744   Записывает в Actor значение Cast<AActor>(WeakObject.Get())
745   Если (Actor)
747     Объявляет — TInlineComponentArray<USceneComponent*> Components(Actor);
749     Перебор — for (USceneComponent* Component : Components)
751       Если (Component && Component->HasAnySockets())
753         Вызывает ComponentsWithSockets.Add(Component)
756     Выходит из ближайшего цикла или switch — break;
760 Если (ComponentsWithSockets.Num() == 0 || !Actor)
762   Завершает вызов без значения
766 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
767 Объявляет — TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
769 Объявляет — TSharedPtr<SWidget> ComponentMenuWidget = SNew(SComponentChooserPopup) .Actor(Actor) .OnComponentChosen_Lambda([Actor, LevelEditor, KeyEditor, ActorKey = ActorKey](FName InComponentName) mutable { // ActorKey is self-captured so that the lambda can mutate its copy. ActorKey.ComponentName = InComponentName; KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); // Look for sockets to choose USceneComponent* ComponentWithSockets = nullptr; TInlineComponentArray<USceneComponent*> Components(Actor); for (USceneComponent* Component : Components) { if (Component && Component->GetFName() == InComponentName) { ComponentWithSockets = Component; break; } } if (!ComponentWithSockets) { return; } // Pop up a socket chooser TSharedPtr<SWidget> SocketMenuWidget = SNew(SSocketChooserPopup) .SceneComponent(ComponentWithSockets) .OnSocketChosen_Lambda([=](FName InSocketName) mutable { ActorKey.SocketName = InSocketName; KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); } ); // Create as context menu FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), SocketMenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } );
820 Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), ComponentMenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1061608"></a>

## CreateKeyEditor::__anon261a63e90502::__anon261a63e90602

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 773 · function

```
CreateKeyEditor::__anon261a63e90502::__anon261a63e90602(FName InComponentName)
```

Лямбда AST · строки 773–816

```
772 Захват лямбды — [Actor, LevelEditor, KeyEditor, ActorKey = ActorKey]
776 Записывает в ActorKey.ComponentName значение InComponentName
777 Вызывает KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
780 Объявляет — USceneComponent* ComponentWithSockets = nullptr;
781 Объявляет — TInlineComponentArray<USceneComponent*> Components(Actor);
783 Перебор — for (USceneComponent* Component : Components)
785   Если (Component && Component->GetFName() == InComponentName)
787     Записывает в ComponentWithSockets значение Component
788     Выходит из ближайшего цикла или switch — break;
792 Если (!ComponentWithSockets)
794   Завершает вызов без значения
798 Объявляет — TSharedPtr<SWidget> SocketMenuWidget = SNew(SSocketChooserPopup) .SceneComponent(ComponentWithSockets) .OnSocketChosen_Lambda([=](FName InSocketName) mutable { ActorKey.SocketName = InSocketName; KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately); } );
809 Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), SocketMenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1061609"></a>

## CreateKeyEditor::__anon261a63e90502::__anon261a63e90602::__anon261a63e90702

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 802 · function

```
CreateKeyEditor::__anon261a63e90502::__anon261a63e90602::__anon261a63e90702(FName InSocketName)
```

Лямбда AST · строки 802–805

```
801 Захват лямбды — [=]
803 Записывает в ActorKey.SocketName значение InSocketName
804 Вызывает KeyEditor.SetValueWithNotify(ActorKey, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1061610"></a>

## CreateKeyEditor::__anon261a63e90802

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 830 · function

```
FMovieSceneActorReferenceKey CreateKeyEditor::__anon261a63e90802()
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [KeyEditor]
831 Возвращает KeyEditor.GetCurrentValue()
```

<a id="sym-1061611"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 839 · function

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneByteChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

AST · строки 839–875

```
841 Объявляет — UEnum* ByteEnum = Channel->GetEnum();
842 Если (!ByteEnum)
845   Возвращает Generator->DefaultInstanceGeneratedStruct(FMovieSceneByteChannel::StaticStruct())
848 Объявляет — FName GeneratedTypeName = *FString::Printf(TEXT("MovieSceneByteChannel_%s"), *ByteEnum->GetName());
850 Объявляет — UMovieSceneKeyStructType* Existing = Generator->FindGeneratedStruct(GeneratedTypeName);
851 Если (Existing)
853   Возвращает Existing
856 Объявляет — UMovieSceneKeyStructType* NewStruct = FSequencerKeyStructGenerator::AllocateNewKeyStruct(FMovieSceneByteChannel::StaticStruct());
857 Если (!NewStruct)
859   Возвращает nullptr
862 Объявляет — FByteProperty* NewValueProperty = new FByteProperty(NewStruct, "Value");
863 Вызывает NewValueProperty->SetPropertyFlags(CPF_Edit)
864 Вызывает NewValueProperty->SetMetaData("Category", TEXT("Key"))
865 Записывает в NewValueProperty->ArrayDim значение 1
866 Записывает в NewValueProperty->Enum значение ByteEnum
868 Вызывает NewStruct->AddCppProperty(NewValueProperty)
869 Записывает в NewStruct->DestValueProperty значение NewValueProperty
871 Вызывает FSequencerKeyStructGenerator::FinalizeNewKeyStruct(NewStruct)
873 Вызывает Generator->AddGeneratedStruct(GeneratedTypeName, NewStruct)
874 Возвращает NewStruct
```

<a id="sym-1061612"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 877 · function

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneTimeWarpChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

AST · строки 877–905

```
879 Объявляет — FName GeneratedTypeName("FMovieSceneTimeWarpChannelGeneratedStruct");
881 Объявляет — UMovieSceneKeyStructType* Existing = Generator->FindGeneratedStruct(GeneratedTypeName);
882 Если (Existing)
884   Возвращает Existing
887 Объявляет — UMovieSceneKeyStructType* NewStruct = FSequencerKeyStructGenerator::AllocateNewKeyStruct(FMovieSceneTimeWarpChannel::StaticStruct());
888 Если (!NewStruct)
890   Возвращает nullptr
893 Объявляет — FStructProperty* NewValueProperty = new FStructProperty(NewStruct, "Value");
894 Вызывает NewValueProperty->SetPropertyFlags(CPF_Edit)
895 Вызывает NewValueProperty->SetMetaData("Category", TEXT("Key"))
896 Записывает в NewValueProperty->Struct значение TBaseStructure<FFrameNumber>::Get()
898 Вызывает NewStruct->AddCppProperty(NewValueProperty)
899 Записывает в NewStruct->DestValueProperty значение NewValueProperty
901 Вызывает FSequencerKeyStructGenerator::FinalizeNewKeyStruct(NewStruct)
903 Вызывает Generator->AddGeneratedStruct(GeneratedTypeName, NewStruct)
904 Возвращает NewStruct
```

<a id="sym-1061613"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 907 · function

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneTextChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

AST · строки 907–957

```
909 Объявляет — UScriptStruct* ChannelType = FMovieSceneTextChannel::StaticStruct();
910 Вызывает check(ChannelType)
912 Объявляет — UPackage* const Package = Channel->GetPackage();
913 Если (!ensureMsgf(Package, TEXT("No valid package could be found for Text Channel")))
915   Возвращает nullptr
919 Объявляет — const FName InstanceStructName = *(ChannelType->GetName() + Package->GetPersistentGuid().ToString());
921 Объявляет — UMovieSceneKeyStructType* Existing = Generator->FindGeneratedStruct(InstanceStructName);
922 Если (Existing)
924   Возвращает Existing
927 Объявляет — static const FName TimesMetaDataTag("KeyTimes");
928 Объявляет — static const FName ValuesMetaDataTag("KeyValues");
930 Объявляет — FArrayProperty* SourceTimes = FSequencerKeyStructGenerator::FindArrayPropertyWithTag(ChannelType, TimesMetaDataTag);
931 Объявляет — FArrayProperty* SourceValues = FSequencerKeyStructGenerator::FindArrayPropertyWithTag(ChannelType, ValuesMetaDataTag);
933 Если (!ensureAlwaysMsgf(SourceTimes && SourceValues , TEXT("FMovieSceneTextChannel does not have KeyTimes & KeyValues meta data tags in their respective array properties. Did something change ?")))
936   Возвращает nullptr
939 Объявляет — constexpr EObjectFlags ObjectFlags = RF_Public | RF_Standalone | RF_Transient;
941 Объявляет — UMovieSceneTextKeyStruct* NewStruct = NewObject<UMovieSceneTextKeyStruct>(Package, NAME_None, ObjectFlags);
942 Записывает в NewStruct->SourceTimesProperty значение SourceTimes
943 Записывает в NewStruct->SourceValuesProperty значение SourceValues
945 Объявляет — FTextProperty* NewValueProperty = new FTextProperty(NewStruct, "Value");
946 Вызывает NewValueProperty->SetPropertyFlags(CPF_Edit)
947 Вызывает NewValueProperty->SetMetaData("Category", TEXT("Key"))
948 Записывает в NewValueProperty->ArrayDim значение 1
950 Вызывает NewStruct->AddCppProperty(NewValueProperty)
951 Записывает в NewStruct->DestValueProperty значение NewValueProperty
953 Вызывает FSequencerKeyStructGenerator::FinalizeNewKeyStruct(NewStruct)
955 Вызывает Generator->AddGeneratedStruct(InstanceStructName, NewStruct)
956 Возвращает NewStruct
```

<a id="sym-1061614"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 959 · function

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

AST · строки 959–1002

```
961 Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<const UMovieSceneKeyStructType>(Struct->GetStruct());
963 Объявляет — uint8* StructMemory = Struct->GetStructMemory();
965 Объявляет — FStructProperty* ValueProperty = CastFieldChecked<FStructProperty>(GeneratedStructType->DestValueProperty.Get());
966 Объявляет — FStructProperty* TimeProperty = CastFieldChecked<FStructProperty>(GeneratedStructType->DestTimeProperty.Get());
968 Объявляет — const FFrameNumber* TimeAddress = TimeProperty->ContainerPtrToValuePtr<FFrameNumber>(StructMemory);
969 Объявляет — FFrameNumber* ValueAddress = ValueProperty->ContainerPtrToValuePtr<FFrameNumber>(StructMemory);
972 Объявляет — auto CopyInstanceToKeyLambda = [ChannelHandle, InHandle, GeneratedStructType, ValueProperty, ValueAddress, TimeAddress](const FPropertyChangedEvent&) { if (FMovieSceneTimeWarpChannel* DestinationChannel = ChannelHandle.Get()) { const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle); if (KeyIndex != INDEX_NONE) { DestinationChannel->GetData().GetValues()[KeyIndex].Value = ValueAddress->Value; // Set the new key time DestinationChannel->SetKeyTime(InHandle, *TimeAddress); } } };
987 Объявляет — FGeneratedMovieSceneKeyStruct* KeyStruct = reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(Struct->GetStructMemory());
988 Записывает в KeyStruct->OnPropertyChangedEvent значение CopyInstanceToKeyLambda
991 Объявляет — FMovieSceneTimeWarpChannel* Channel = ChannelHandle.Get();
992 Если (Channel)
995   Объявляет — const int32 KeyIndex = Channel->GetData().GetIndex(InHandle);
996   Если (KeyIndex != INDEX_NONE)
998     Объявляет — double InitialTime = Channel->GetData().GetValues()[KeyIndex].Value;
999     Записывает в *ValueAddress значение FFrameTime::FromDecimal(InitialTime).FloorToFrame()
```

<a id="sym-1061615"></a>

## PostConstructKeyInstance::__anon261a63e90902

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 973 · function

```
PostConstructKeyInstance::__anon261a63e90902(const FPropertyChangedEvent&)
```

Лямбда AST · строки 973–985

```
972 Захват лямбды — [ChannelHandle, InHandle, GeneratedStructType, ValueProperty, ValueAddress, TimeAddress]
974 Если (FMovieSceneTimeWarpChannel* DestinationChannel = ChannelHandle.Get())
976   Объявляет — const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle);
977   Если (KeyIndex != INDEX_NONE)
979     Записывает в DestinationChannel->GetData().GetValues()[KeyIndex].Value значение ValueAddress->Value
982     Вызывает DestinationChannel->SetKeyTime(InHandle, *TimeAddress)
```

<a id="sym-1061616"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1004 · function

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneObjectPathChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

AST · строки 1004–1040

```
1006 Объявляет — UClass* PropertyClass = Channel->GetPropertyClass();
1007 Если (!PropertyClass)
1010   Возвращает Generator->DefaultInstanceGeneratedStruct(FMovieSceneObjectPathChannel::StaticStruct())
1013 Объявляет — FName GeneratedTypeName = *FString::Printf(TEXT("MovieSceneObjectPathChannel_%s"), *PropertyClass->GetName());
1015 Объявляет — UMovieSceneKeyStructType* Existing = Generator->FindGeneratedStruct(GeneratedTypeName);
1016 Если (Existing)
1018   Возвращает Existing
1021 Объявляет — UMovieSceneKeyStructType* NewStruct = FSequencerKeyStructGenerator::AllocateNewKeyStruct(FMovieSceneObjectPathChannel::StaticStruct());
1022 Если (!NewStruct)
1024   Возвращает nullptr
1027 Объявляет — FObjectProperty* NewValueProperty = new FObjectProperty(NewStruct, "Value");
1028 Вызывает NewValueProperty->SetPropertyFlags(CPF_Edit | CPF_TObjectPtrWrapper)
1029 Вызывает NewValueProperty->SetMetaData("Category", TEXT("Key"))
1030 Записывает в NewValueProperty->PropertyClass значение PropertyClass
1031 Записывает в NewValueProperty->ArrayDim значение 1
1033 Вызывает NewStruct->AddCppProperty(NewValueProperty)
1034 Записывает в NewStruct->DestValueProperty значение NewValueProperty
1036 Вызывает FSequencerKeyStructGenerator::FinalizeNewKeyStruct(NewStruct)
1038 Вызывает Generator->AddGeneratedStruct(GeneratedTypeName, NewStruct)
1039 Возвращает NewStruct
```

<a id="sym-1061617"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1043 · function

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneObjectPathChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

AST · строки 1043–1087

```
1045 Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<const UMovieSceneKeyStructType>(Struct->GetStruct());
1047 Объявляет — uint8* StructMemory = Struct->GetStructMemory();
1049 Объявляет — FObjectProperty* ValueProperty = CastFieldChecked<FObjectProperty>(GeneratedStructType->DestValueProperty.Get());
1050 Объявляет — FStructProperty* TimeProperty = CastFieldChecked<FStructProperty>(GeneratedStructType->DestTimeProperty.Get());
1052 Объявляет — const FFrameNumber* TimeAddress = TimeProperty->ContainerPtrToValuePtr<FFrameNumber>(StructMemory);
1053 Объявляет — void* ValueAddress = ValueProperty->ContainerPtrToValuePtr<uint8>(StructMemory);
1056 Объявляет — auto CopyInstanceToKeyLambda = [ChannelHandle, InHandle, GeneratedStructType, ValueProperty, ValueAddress, TimeAddress](const FPropertyChangedEvent&) { if (FMovieSceneObjectPathChannel* DestinationChannel = ChannelHandle.Get()) { const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle); if (KeyIndex != INDEX_NONE) { UObject* ObjectPropertyValue = ValueProperty->GetObjectPropertyValue(ValueAddress); DestinationChannel->GetData().GetValues()[KeyIndex] = ObjectPropertyValue; // Set the new key time DestinationChannel->SetKeyTime(InHandle, *TimeAddress); } } };
1072 Объявляет — FGeneratedMovieSceneKeyStruct* KeyStruct = reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(Struct->GetStructMemory());
1073 Записывает в KeyStruct->OnPropertyChangedEvent значение CopyInstanceToKeyLambda
1076 Объявляет — FMovieSceneObjectPathChannel* Channel = ChannelHandle.Get();
1077 Если (Channel)
1080   Объявляет — const int32 KeyIndex = Channel->GetData().GetIndex(InHandle);
1081   Если (KeyIndex != INDEX_NONE)
1083     Объявляет — UObject* InitialObject = Channel->GetData().GetValues()[KeyIndex].Get();
1084     Вызывает ValueProperty->SetObjectPropertyValue(ValueAddress, InitialObject)
```

<a id="sym-1061618"></a>

## PostConstructKeyInstance::__anon261a63e90a02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1057 · function

```
PostConstructKeyInstance::__anon261a63e90a02(const FPropertyChangedEvent&)
```

Лямбда AST · строки 1057–1070

```
1056 Захват лямбды — [ChannelHandle, InHandle, GeneratedStructType, ValueProperty, ValueAddress, TimeAddress]
1058 Если (FMovieSceneObjectPathChannel* DestinationChannel = ChannelHandle.Get())
1060   Объявляет — const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle);
1061   Если (KeyIndex != INDEX_NONE)
1063     Объявляет — UObject* ObjectPropertyValue = ValueProperty->GetObjectPropertyValue(ValueAddress);
1064     Записывает в DestinationChannel->GetData().GetValues()[KeyIndex] значение ObjectPropertyValue
1067     Вызывает DestinationChannel->SetKeyTime(InHandle, *TimeAddress)
```

<a id="sym-1061619"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1089 · function

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

AST · строки 1089–1136

```
1091 Объявляет — bool bInvertValue = false;
1092 Объявляет — FGeneratedMovieSceneKeyStruct* KeyStruct = reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(Struct->GetStructMemory());
1093 Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<const UMovieSceneKeyStructType>(Struct->GetStruct());
1094 Объявляет — void* StructMemory = Struct->GetStructMemory();
1095 Объявляет — FStructProperty* ValueProperty = CastFieldChecked<FStructProperty>(GeneratedStructType->DestValueProperty.Get());
1096 Объявляет — FStructProperty* TimeProperty = CastFieldChecked<FStructProperty>(GeneratedStructType->DestTimeProperty.Get());
1098 Объявляет — const FFrameNumber* TimeAddress = TimeProperty->ContainerPtrToValuePtr<FFrameNumber>(StructMemory);
1100 Объявляет — FMovieSceneDoubleChannel* Channel = ChannelHandle.Get();
1101 Если (Channel)
1103   Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
1105     Записывает в bInvertValue значение MetaData->bInvertValue
1108   Объявляет — const int32 KeyIndex = Channel->GetData().GetIndex(InHandle);
1111   Если (KeyIndex != INDEX_NONE)
1113     Объявляет — double InitialValue = Channel->GetData().GetValues()[KeyIndex].Value;
1114     Записывает в *ValueProperty->ContainerPtrToValuePtr<double>(StructMemory) значение bInvertValue ? -InitialValue : InitialValue
1119 Объявляет — auto CopyInstanceToKeyLambda = [ChannelHandle, InHandle, StructMemory, ValueProperty, bInvertValue, TimeAddress](const FPropertyChangedEvent&) { if (FMovieSceneDoubleChannel* DestinationChannel = ChannelHandle.Get()) { const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle); if (KeyIndex != INDEX_NONE) { double Value = *ValueProperty->ContainerPtrToValuePtr<double>(StructMemory); DestinationChannel->GetData().GetValues()[KeyIndex].Value = bInvertValue ? -Value : Value; // Set the new key time DestinationChannel->SetKeyTime(InHandle, *TimeAddress); } } };
1135 Записывает в KeyStruct->OnPropertyChangedEvent значение CopyInstanceToKeyLambda
```

<a id="sym-1061620"></a>

## PostConstructKeyInstance::__anon261a63e90b02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1120 · function

```
PostConstructKeyInstance::__anon261a63e90b02(const FPropertyChangedEvent&)
```

Лямбда AST · строки 1120–1133

```
1119 Захват лямбды — [ChannelHandle, InHandle, StructMemory, ValueProperty, bInvertValue, TimeAddress]
1121 Если (FMovieSceneDoubleChannel* DestinationChannel = ChannelHandle.Get())
1123   Объявляет — const int32 KeyIndex = DestinationChannel->GetData().GetIndex(InHandle);
1124   Если (KeyIndex != INDEX_NONE)
1126     Объявляет — double Value = *ValueProperty->ContainerPtrToValuePtr<double>(StructMemory);
1127     Записывает в DestinationChannel->GetData().GetValues()[KeyIndex].Value значение bInvertValue ? -Value : Value
1130     Вызывает DestinationChannel->SetKeyTime(InHandle, *TimeAddress)
```

<a id="sym-1061621"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1138 · function

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneTextChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

AST · строки 1138–1162

```
1140 Объявляет — FMovieSceneTextChannel* Channel = ChannelHandle.Get();
1141 Если (!Channel)
1143   Завершает вызов без значения
1147 Вызывает Struct->SetPackage(ChannelHandle.Get()->GetPackage())
1149 Объявляет — const UMovieSceneKeyStructType* GeneratedStructType = CastChecked<const UMovieSceneKeyStructType>(Struct->GetStruct());
1151 Объявляет — const int32 InitialKeyIndex = Channel->GetData().GetIndex(InHandle);
1154 Если (InitialKeyIndex != INDEX_NONE)
1156   Объявляет — const uint8* SrcValueData = GeneratedStructType->SourceValuesProperty->ContainerPtrToValuePtr<uint8>(Channel);
1157   Объявляет — uint8* DestValueData = GeneratedStructType->DestValueProperty->ContainerPtrToValuePtr<uint8>(Struct->GetStructMemory());
1159   Объявляет — FScriptArrayHelper SourceValuesArray(GeneratedStructType->SourceValuesProperty.Get(), SrcValueData);
1160   Вызывает GeneratedStructType->SourceValuesProperty->Inner->CopyCompleteValue(DestValueData, SourceValuesArray.GetRawPtr(InitialKeyIndex))
```

<a id="sym-1061622"></a>

## DrawKeysImpl

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1165 · function

```
void DrawKeysImpl(ChannelType * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 1165–1233

```
1167 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
1169 Объявляет — static const FName CircleKeyBrushName("Sequencer.KeyCircle");
1170 Объявляет — static const FName DiamondKeyBrushName("Sequencer.KeyDiamond");
1171 Объявляет — static const FName SquareKeyBrushName("Sequencer.KeySquare");
1172 Объявляет — static const FName TriangleKeyBrushName("Sequencer.KeyTriangle");
1174 Объявляет — const FSlateBrush* CircleKeyBrush = FAppStyle::GetBrush(CircleKeyBrushName);
1175 Объявляет — const FSlateBrush* DiamondKeyBrush = FAppStyle::GetBrush(DiamondKeyBrushName);
1176 Объявляет — const FSlateBrush* SquareKeyBrush = FAppStyle::GetBrush(SquareKeyBrushName);
1177 Объявляет — const FSlateBrush* TriangleKeyBrush = FAppStyle::GetBrush(TriangleKeyBrushName);
1179 Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = Channel->GetData();
1180 Объявляет — TArrayView<const ChannelValueType> Values = ChannelData.GetValues();
1182 Объявляет — FKeyDrawParams TempParams;
1183 Записывает в TempParams.BorderBrush значение TempParams.FillBrush = DiamondKeyBrush
1184 Записывает в TempParams.ConnectionStyle значение EKeyConnectionStyle::Solid
1186 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
1188   Объявляет — FKeyHandle Handle = InKeyHandles[Index];
1190   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
1192   Объявляет — ERichCurveInterpMode InterpMode = KeyIndex == INDEX_NONE ? RCIM_None : Values[KeyIndex].InterpMode.GetValue();
1193   Объявляет — ERichCurveTangentMode TangentMode = KeyIndex == INDEX_NONE ? RCTM_None : Values[KeyIndex].TangentMode.GetValue();
1195   Записывает в TempParams.FillOffset значение FVector2D(0.f, 0.f)
1196   Записывает в TempParams.ConnectionStyle значение EKeyConnectionStyle::Solid
1198   Выбор ветви — switch (InterpMode)
1200     Ветка RCIM_Linear
1201       Записывает в TempParams.BorderBrush значение TempParams.FillBrush = TriangleKeyBrush
1202       Записывает в TempParams.FillTint значение FLinearColor(0.0f, 0.617f, 0.449f, 1.0f)
1203       Записывает в TempParams.FillOffset значение FVector2D(0.0f, 1.0f)
1204       Выходит из ближайшего цикла или switch — break;
1206     Ветка RCIM_Constant
1207       Записывает в TempParams.BorderBrush значение TempParams.FillBrush = SquareKeyBrush
1208       Записывает в TempParams.FillTint значение FLinearColor(0.0f, 0.445f, 0.695f, 1.0f)
1209       Записывает в TempParams.ConnectionStyle значение EKeyConnectionStyle::Dashed
1210       Выходит из ближайшего цикла или switch — break;
1212     Ветка RCIM_Cubic
1213       Записывает в TempParams.BorderBrush значение TempParams.FillBrush = CircleKeyBrush
1215       Выбор ветви — switch (TangentMode)
1217         Ветка RCTM_SmartAuto
1217           Записывает в TempParams.FillTint значение FLinearColor(0.759f, 0.176f, 0.67f, 1.0f)
1217           Выходит из ближайшего цикла или switch — break;
1218         Ветка RCTM_Auto
1218           Записывает в TempParams.FillTint значение FLinearColor(0.972f, 0.2f, 0.2f, 1.0f)
1218           Выходит из ближайшего цикла или switch — break;
1219         Ветка RCTM_Break
1219           Записывает в TempParams.FillTint значение FLinearColor(0.336f, 0.703f, 0.5f, 0.91f)
1219           Выходит из ближайшего цикла или switch — break;
1220         Ветка RCTM_User
1220           Записывает в TempParams.FillTint значение FLinearColor(0.797f, 0.473f, 0.5f, 0.652f)
1220           Выходит из ближайшего цикла или switch — break;
1221         Ветка default
1221           Записывает в TempParams.FillTint значение FLinearColor(0.75f, 0.75f, 0.75f, 1.0f)
1221           Выходит из ближайшего цикла или switch — break;
1223       Выходит из ближайшего цикла или switch — break;
1225     Ветка default
1226       Записывает в TempParams.BorderBrush значение TempParams.FillBrush = DiamondKeyBrush
1227       Записывает в TempParams.FillTint значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
1228       Выходит из ближайшего цикла или switch — break;
1231   Записывает в OutKeyDrawParams[Index] значение TempParams
```

<a id="sym-1061623"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1235 · function

```
void DrawKeys(FMovieSceneFloatChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

Передаёт управление DrawKeysImpl с аргументами Channel, InKeyHandles, InOwner, OutKeyDrawParams. Сам вызов записан как отдельная инструкция.

AST · строки 1235–1238

```
1237 Вызывает DrawKeysImpl(Channel, InKeyHandles, InOwner, OutKeyDrawParams)
```

<a id="sym-1061624"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1240 · function

```
void DrawKeys(FMovieSceneDoubleChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

Передаёт управление DrawKeysImpl с аргументами Channel, InKeyHandles, InOwner, OutKeyDrawParams. Сам вызов записан как отдельная инструкция.

AST · строки 1240–1243

```
1242 Вызывает DrawKeysImpl(Channel, InKeyHandles, InOwner, OutKeyDrawParams)
```

<a id="sym-1061625"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1245 · function

```
void DrawKeys(FMovieSceneParticleChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 1245–1282

```
1247 Объявляет — static const FName KeyLeftBrushName("Sequencer.KeyLeft");
1248 Объявляет — static const FName KeyRightBrushName("Sequencer.KeyRight");
1249 Объявляет — static const FName KeyDiamondBrushName("Sequencer.KeyDiamond");
1251 Объявляет — const FSlateBrush* LeftKeyBrush = FAppStyle::GetBrush(KeyLeftBrushName);
1252 Объявляет — const FSlateBrush* RightKeyBrush = FAppStyle::GetBrush(KeyRightBrushName);
1253 Объявляет — const FSlateBrush* DiamondBrush = FAppStyle::GetBrush(KeyDiamondBrushName);
1255 Объявляет — TMovieSceneChannelData<uint8> ChannelData = Channel->GetData();
1257 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
1259   Объявляет — FKeyHandle Handle = InKeyHandles[Index];
1261   Объявляет — FKeyDrawParams Params;
1262   Записывает в Params.BorderBrush значение Params.FillBrush = DiamondBrush
1264   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
1265   Если ( KeyIndex != INDEX_NONE )
1267     Объявляет — const EParticleKey Value = (EParticleKey)ChannelData.GetValues()[KeyIndex];
1268     Если ( Value == EParticleKey::Activate )
1270       Записывает в Params.BorderBrush значение Params.FillBrush = LeftKeyBrush
1271       Записывает в Params.FillOffset значение FVector2D(-1.0f, 1.0f)
1273     Иначе
1273       Если ( Value == EParticleKey::Deactivate )
1275         Записывает в Params.BorderBrush значение Params.FillBrush = RightKeyBrush
1276         Записывает в Params.FillOffset значение FVector2D(1.0f, 1.0f)
1280   Записывает в OutKeyDrawParams[Index] значение Params
```

<a id="sym-1061626"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1284 · function

```
void DrawKeys(FMovieSceneEventChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 1284–1316

```
1286 Объявляет — UMovieSceneEventSectionBase* EventSection = CastChecked<UMovieSceneEventSectionBase>(const_cast<UMovieSceneSection*>(InOwner));
1288 Объявляет — FKeyDrawParams ValidEventParams, InvalidEventParams;
1290 Записывает в ValidEventParams.BorderBrush значение ValidEventParams.FillBrush = FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
1292 Записывает в InvalidEventParams.FillBrush значение FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
1293 Записывает в InvalidEventParams.BorderBrush значение FAppStyle::Get().GetBrush("Sequencer.KeyDiamondBorder")
1294 Записывает в InvalidEventParams.FillTint значение FLinearColor(1.f,1.f,1.f,.2f)
1296 Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
1297 Объявляет — TArrayView<FMovieSceneEvent> Events = ChannelData.GetValues();
1299 Объявляет — UMovieSceneSequence* Sequence = InOwner->GetTypedOuter<UMovieSceneSequence>();
1300 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = Sequence ? FMovieSceneSequenceEditor::Find(Sequence) : nullptr;
1301 Объявляет — UBlueprint* SequenceDirectorBP = SequenceEditor ? SequenceEditor->FindDirectorBlueprint(Sequence) : nullptr;
1303 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
1305   Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeyHandles[Index]);
1307   Если (KeyIndex != INDEX_NONE && SequenceDirectorBP && FMovieSceneEventUtils::FindEndpoint(&Events[KeyIndex], EventSection, SequenceDirectorBP))
1309     Записывает в OutKeyDrawParams[Index] значение ValidEventParams
1311   Иначе
1313     Записывает в OutKeyDrawParams[Index] значение InvalidEventParams
```

<a id="sym-1061627"></a>

## TCurveChannelKeyMenuExtension::TCurveChannelKeyMenuExtension

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1323 · function

```
TCurveChannelKeyMenuExtension::TCurveChannelKeyMenuExtension(TWeakPtr<ISequencer> InSequencer,TArray<TExtendKeyMenuParams<ChannelType>> && InChannels)
```

AST · строки 1323–1326

```
1324 Инициализирует — : WeakSequencer(InSequencer) , ChannelAndHandles(MoveTemp(InChannels))
1326 Пустое тело функции.
```

<a id="sym-1061628"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1328 · function

```
void TCurveChannelKeyMenuExtension::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1328–1413

```
1330 Объявляет — ISequencer* SequencerPtr = WeakSequencer.Pin().Get();
1331 Если (!SequencerPtr)
1333   Завершает вызов без значения
1336 Объявляет — TSharedRef<TCurveChannelKeyMenuExtension<ChannelType>> SharedThis = this->AsShared();
1338 Вызывает MenuBuilder.BeginSection("SequencerInterpolation", LOCTEXT("KeyInterpolationMenu", "Key Interpolation"))
1340 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationSmartAuto", "Cubic (Smart Auto)"), LOCTEXT("SetKeyInterpolationSmartAutoTooltip", "Set key interpolation to smart auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeySmartAuto"), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_SmartAuto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis] { return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_SmartAuto); })), NAME_None, EUserInterfaceActionType::ToggleButton )
1352 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationAuto", "Cubic (Auto)"), LOCTEXT("SetKeyInterpolationAutoTooltip", "Set key interpolation to auto"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyAuto"), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis]{ return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Auto); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1364 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationUser", "Cubic (User)"), LOCTEXT("SetKeyInterpolationUserTooltip", "Set key interpolation to user"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyUser"), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_User); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis]{ return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_User); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1376 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationBreak", "Cubic (Break)"), LOCTEXT("SetKeyInterpolationBreakTooltip", "Set key interpolation to break"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyBreak"), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Break); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis]{ return SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Break); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1388 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationLinear", "Linear"), LOCTEXT("SetKeyInterpolationLinearTooltip", "Set key interpolation to linear"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyLinear"), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->SetInterpTangentMode(RCIM_Linear, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis]{ return SharedThis->IsInterpTangentModeSelected(RCIM_Linear, RCTM_Auto); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1400 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetKeyInterpolationConstant", "Constant"), LOCTEXT("SetKeyInterpolationConstantTooltip", "Set key interpolation to constant"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.IconKeyConstant"), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->SetInterpTangentMode(RCIM_Constant, RCTM_Auto); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis]{ return SharedThis->IsInterpTangentModeSelected(RCIM_Constant, RCTM_Auto); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1412 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1061629"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90c02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1345 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90c02
```

Лямбда AST · строки 1345–1345

```
1345 Захват лямбды — [SharedThis]
1345 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_SmartAuto)
```

<a id="sym-1061630"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90d02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1347 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90d02
```

Лямбда AST · строки 1347–1347

```
1347 Захват лямбды — [SharedThis]
1347 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_SmartAuto)
```

<a id="sym-1061631"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90e02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1357 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90e02
```

Лямбда AST · строки 1357–1357

```
1357 Захват лямбды — [SharedThis]
1357 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Auto)
```

<a id="sym-1061632"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90f02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1359 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e90f02
```

Лямбда AST · строки 1359–1359

```
1359 Захват лямбды — [SharedThis]
1359 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Auto)
```

<a id="sym-1061633"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91002

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1369 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91002
```

Лямбда AST · строки 1369–1369

```
1369 Захват лямбды — [SharedThis]
1369 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_User)
```

<a id="sym-1061634"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91102

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1371 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91102
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — [SharedThis]
1371 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_User)
```

<a id="sym-1061635"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91202

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1381 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91202
```

Лямбда AST · строки 1381–1381

```
1381 Захват лямбды — [SharedThis]
1381 Вызывает SharedThis->SetInterpTangentMode(RCIM_Cubic, RCTM_Break)
```

<a id="sym-1061636"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91302

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1383 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91302
```

Лямбда AST · строки 1383–1383

```
1383 Захват лямбды — [SharedThis]
1383 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Cubic, RCTM_Break)
```

<a id="sym-1061637"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91402

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1393 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91402
```

Лямбда AST · строки 1393–1393

```
1393 Захват лямбды — [SharedThis]
1393 Вызывает SharedThis->SetInterpTangentMode(RCIM_Linear, RCTM_Auto)
```

<a id="sym-1061638"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91502

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1395 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91502
```

Лямбда AST · строки 1395–1395

```
1395 Захват лямбды — [SharedThis]
1395 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Linear, RCTM_Auto)
```

<a id="sym-1061639"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91602

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1405 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91602
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — [SharedThis]
1405 Вызывает SharedThis->SetInterpTangentMode(RCIM_Constant, RCTM_Auto)
```

<a id="sym-1061640"></a>

## TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91702

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1407 · function

```
TCurveChannelKeyMenuExtension::ExtendMenu::__anon261a63e91702
```

Лямбда AST · строки 1407–1407

```
1407 Захват лямбды — [SharedThis]
1407 Возвращает SharedThis->IsInterpTangentModeSelected(RCIM_Constant, RCTM_Auto)
```

<a id="sym-1061641"></a>

## TCurveChannelKeyMenuExtension::SetInterpTangentMode

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1415 · function

```
void TCurveChannelKeyMenuExtension::SetInterpTangentMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

AST · строки 1415–1454

```
1417 Объявляет — FScopedTransaction SetInterpTangentModeTransaction(NSLOCTEXT("Sequencer", "SetInterpTangentMode_Transaction", "Set Interpolation and Tangent Mode"));
1418 Объявляет — bool bAnythingChanged = false;
1420 Перебор — for (const TExtendKeyMenuParams<ChannelType>& Channel : ChannelAndHandles)
1422   Если (UMovieSceneSignedObject* OwningObject = Cast<UMovieSceneSignedObject>(Channel.WeakOwner.Get()))
1424     Вызывает OwningObject->Modify()
1427   Если (ChannelType* ChannelPtr = Channel.Channel.Get())
1429     Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = ChannelPtr->GetData();
1430     Объявляет — TArrayView<ChannelValueType> Values = ChannelData.GetValues();
1432     Перебор — for (FKeyHandle Handle : Channel.Handles)
1434       Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
1435       Если (KeyIndex != INDEX_NONE)
1437         Записывает в Values[KeyIndex].InterpMode значение InterpMode
1438         Записывает в Values[KeyIndex].TangentMode значение TangentMode
1439         Записывает в bAnythingChanged значение true
1443     Вызывает ChannelPtr->AutoSetTangents()
1447 Если (bAnythingChanged)
1449   Если (ISequencer* Sequencer = WeakSequencer.Pin().Get())
1451     Вызывает Sequencer->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1061642"></a>

## TCurveChannelKeyMenuExtension::IsInterpTangentModeSelected

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1456 · function

```
bool TCurveChannelKeyMenuExtension::IsInterpTangentModeSelected(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode) const
```

AST · строки 1456–1477

```
1458 Перебор — for (const TExtendKeyMenuParams<ChannelType>& Channel : ChannelAndHandles)
1460   Объявляет — ChannelType* ChannelPtr = Channel.Channel.Get();
1461   Если (ChannelPtr)
1463     Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = ChannelPtr->GetData();
1464     Объявляет — TArrayView<ChannelValueType> Values = ChannelData.GetValues();
1466     Перебор — for (FKeyHandle Handle : Channel.Handles)
1468       Объявляет — int32 KeyIndex = ChannelData.GetIndex(Handle);
1469       Если (KeyIndex == INDEX_NONE || Values[KeyIndex].InterpMode != InterpMode || Values[KeyIndex].TangentMode != TangentMode)
1471         Возвращает false
1476 Возвращает true
```

<a id="sym-1061643"></a>

## FCurveChannelSectionMenuExtension::GetOrCreate

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1490 · function

```
TSharedRef<FCurveChannelSectionMenuExtension> FCurveChannelSectionMenuExtension::GetOrCreate(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 1490–1504

```
1492 Объявляет — TSharedPtr<FCurveChannelSectionMenuExtension> CurrentExtension = WeakCurrentExtension.Pin();
1493 Если (!CurrentExtension)
1495   Записывает в CurrentExtension значение MakeShared<FCurveChannelSectionMenuExtension>(InSequencer)
1496   Записывает в WeakCurrentExtension значение CurrentExtension
1498 Иначе
1500   Вызывает ensure(CurrentExtension->NumCurveChannelTypes > 0)
1501   Вызывает ensure(CurrentExtension->WeakSequencer == InSequencer)
1503 Возвращает CurrentExtension.ToSharedRef()
```

<a id="sym-1061644"></a>

## FCurveChannelSectionMenuExtension::FCurveChannelSectionMenuExtension

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1506 · function

```
FCurveChannelSectionMenuExtension::FCurveChannelSectionMenuExtension(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 1506–1511

```
1507 Инициализирует — : WeakSequencer(InSequencer) , NumCurveChannelTypes(0) , bMenusAdded(false)
1510 Пустое тело функции.
```

<a id="sym-1061645"></a>

## FCurveChannelSectionMenuExtension::~FCurveChannelSectionMenuExtension

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1512 · function

```
FCurveChannelSectionMenuExtension::~FCurveChannelSectionMenuExtension()
```

AST · строки 1512–1512

```
1512 Пустое тело функции.
```

<a id="sym-1061646"></a>

## FCurveChannelSectionMenuExtension::AddSections

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1514 · function

```
void FCurveChannelSectionMenuExtension::AddSections(const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

AST · строки 1514–1519

```
1516 Записывает в WeakSections значение TSet(InWeakSections)
1518 Операция — ++NumCurveChannelTypes
```

<a id="sym-1061647"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1521 · function

```
TSharedPtr<ISidebarChannelExtension> FCurveChannelSectionMenuExtension::ExtendMenu(FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

AST · строки 1521–1582

```
1523 Операция — --NumCurveChannelTypes
1525 Если (bMenusAdded)
1528   Возвращает nullptr
1531 Записывает в bMenusAdded значение true
1533 Объявляет — ISequencer* SequencerPtr = WeakSequencer.Pin().Get();
1534 Если (!SequencerPtr)
1536   Возвращает nullptr
1539 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> SharedThis = this->AsShared();
1541 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CurveChannelsMenuLabel", "Curve Channels"), LOCTEXT("CurveChannelsMenuToolTip", "Edit parameters for curve channels"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddSubMenu( LOCTEXT("SetPreInfinityExtrap", "Pre-Infinity"), LOCTEXT("SetPreInfinityExtrapTooltip", "Set pre-infinity extrapolation"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddExtrapolationMenu(SubMenuBuilder, true); }) ); SubMenuBuilder.AddSubMenu( LOCTEXT("SetPostInfinityExtrap", "Post-Infinity"), LOCTEXT("SetPostInfinityExtrapTooltip", "Set post-infinity extrapolation"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddExtrapolationMenu(SubMenuBuilder, false); }) ); SubMenuBuilder.AddSubMenu( LOCTEXT("DisplayOpyions", "Display"), LOCTEXT("DisplayOptionsTooltip", "Display options"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddDisplayOptionsMenu(SubMenuBuilder); }) ); if (SharedThis->CanInterpolateLinearKeys()) { SubMenuBuilder.AddMenuEntry( LOCTEXT("InterpolateLinearKeys", "Interpolate Linear Keys"), LOCTEXT("InterpolateLinearKeysTooltip", "Interpolate linear keys"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->ToggleInterpolateLinearKeys(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([SharedThis] { return SharedThis->IsInterpolateLinearKeys(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); } }))
1581 Возвращает SharedThis
```

<a id="sym-1061648"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1545 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1545–1579

```
1544 Захват лямбды — [SharedThis]
1546 Вызывает SubMenuBuilder.AddSubMenu( LOCTEXT("SetPreInfinityExtrap", "Pre-Infinity"), LOCTEXT("SetPreInfinityExtrapTooltip", "Set pre-infinity extrapolation"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddExtrapolationMenu(SubMenuBuilder, true); }) )
1552 Вызывает SubMenuBuilder.AddSubMenu( LOCTEXT("SetPostInfinityExtrap", "Post-Infinity"), LOCTEXT("SetPostInfinityExtrapTooltip", "Set post-infinity extrapolation"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddExtrapolationMenu(SubMenuBuilder, false); }) )
1558 Вызывает SubMenuBuilder.AddSubMenu( LOCTEXT("DisplayOpyions", "Display"), LOCTEXT("DisplayOptionsTooltip", "Display options"), FNewMenuDelegate::CreateLambda([SharedThis](FMenuBuilder& SubMenuBuilder){ SharedThis->AddDisplayOptionsMenu(SubMenuBuilder); }) )
1564 Если (SharedThis->CanInterpolateLinearKeys())
1566   Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("InterpolateLinearKeys", "Interpolate Linear Keys"), LOCTEXT("InterpolateLinearKeysTooltip", "Interpolate linear keys"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis] { SharedThis->ToggleInterpolateLinearKeys(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([SharedThis] { return SharedThis->IsInterpolateLinearKeys(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1061649"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91902

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1549 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91902(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1549–1549

```
1549 Захват лямбды — [SharedThis]
1549 Вызывает SharedThis->AddExtrapolationMenu(SubMenuBuilder, true)
```

<a id="sym-1061650"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91a02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1555 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1555–1555

```
1555 Захват лямбды — [SharedThis]
1555 Вызывает SharedThis->AddExtrapolationMenu(SubMenuBuilder, false)
```

<a id="sym-1061651"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91b02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1561 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91b02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1561–1561

```
1561 Захват лямбды — [SharedThis]
1561 Вызывает SharedThis->AddDisplayOptionsMenu(SubMenuBuilder)
```

<a id="sym-1061652"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91c02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1571 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91c02
```

Лямбда AST · строки 1571–1571

```
1571 Захват лямбды — [SharedThis]
1571 Вызывает SharedThis->ToggleInterpolateLinearKeys()
```

<a id="sym-1061653"></a>

## FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91d02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1573 · function

```
FCurveChannelSectionMenuExtension::ExtendMenu::__anon261a63e91802::__anon261a63e91d02
```

Лямбда AST · строки 1573–1573

```
1573 Захват лямбды — [SharedThis]
1573 Возвращает SharedThis->IsInterpolateLinearKeys()
```

<a id="sym-1061654"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1584 · function

```
void FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1584–1722

```
1586 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> SharedThis = this->AsShared();
1588 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
1589 Если (!Sequencer)
1591   Завершает вызов без значения
1594 Объявляет — USequencerSettings* Settings = Sequencer->GetSequencerSettings();
1595 Если (!Settings)
1597   Завершает вызов без значения
1601 Объявляет — auto OnKeyAreaHeightChanged = [=](int32 NewValue) { Settings->SetKeyAreaHeightWithCurves((float)NewValue); };
1602 Объявляет — auto GetKeyAreaHeight = [=]() { return (int)Settings->GetKeyAreaHeightWithCurves(); };
1604 Объявляет — auto OnKeyAreaCurveNormalized = [=](FString KeyAreaName) { if (Settings->HasKeyAreaCurveExtents(KeyAreaName)) { Settings->RemoveKeyAreaCurveExtents(KeyAreaName); } else { // Initialize to some arbitrary value Settings->SetKeyAreaCurveExtents(KeyAreaName, 0.f, 6.f); } };
1616 Объявляет — auto GetKeyAreaCurveNormalized = [=](FString KeyAreaName) { return !Settings->HasKeyAreaCurveExtents(KeyAreaName); };
1618 Объявляет — auto OnKeyAreaCurveMinChanged = [=](double NewValue, FString KeyAreaName) { double CurveMin = 0.f; double CurveMax = 0.f; Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax); Settings->SetKeyAreaCurveExtents(KeyAreaName, NewValue, CurveMax); };
1619 Объявляет — auto GetKeyAreaCurveMin = [=](FString KeyAreaName) { double CurveMin = 0.f; double CurveMax = 0.f; Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax); return CurveMin; };
1621 Объявляет — auto OnKeyAreaCurveMaxChanged = [=](double NewValue, FString KeyAreaName) { double CurveMin = 0.f; double CurveMax = 0.f; Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax); Settings->SetKeyAreaCurveExtents(KeyAreaName, CurveMin, NewValue); };
1622 Объявляет — auto GetKeyAreaCurveMax = [=](FString KeyAreaName) { double CurveMin = 0.f; double CurveMax = 0.f; Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax); return CurveMax; };
1624 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleShowCurve", "Show Curve"), LOCTEXT("ToggleShowCurveTooltip", "Toggle showing the curve in the track area"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis]{ SharedThis->ToggleShowCurve(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([SharedThis]{ return SharedThis->IsShowCurve(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1637 Объявляет — FString KeyAreaName;
1638 Объявляет — TArray<const IKeyArea*> SelectedKeyAreas;
1639 Вызывает Sequencer->GetSelectedKeyAreas(SelectedKeyAreas)
1640 Перебор — for (const IKeyArea* KeyArea : SelectedKeyAreas)
1642   Если (KeyArea)
1644     Записывает в KeyAreaName значение KeyArea->GetName().ToString()
1645     Выходит из ближайшего цикла или switch — break;
1649 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleKeyAreaCurveNormalized", "Key Area Curve Normalized"), LOCTEXT("ToggleKeyAreaCurveNormalizedTooltip", "Toggle showing the curve in the track area as normalized"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=] { OnKeyAreaCurveNormalized(KeyAreaName); }), FCanExecuteAction(FCanExecuteAction::CreateLambda([SharedThis]{ return SharedThis->IsAnyShowCurve(); })), FIsActionChecked::CreateLambda([=] { return GetKeyAreaCurveNormalized(KeyAreaName); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1662 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) .IsEnabled_Lambda([=]() { return SharedThis->IsAnyShowCurve() && Settings->HasKeyAreaCurveExtents(KeyAreaName); }) [ SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](double NewValue, ETextCommit::Type CommitType) { OnKeyAreaCurveMinChanged(NewValue, KeyAreaName); }) .OnValueChanged_Lambda([=](double NewValue) { OnKeyAreaCurveMinChanged(NewValue, KeyAreaName); }) .Value_Lambda([=]() -> double { return GetKeyAreaCurveMin(KeyAreaName); }) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) .IsEnabled_Lambda([=]() { return SharedThis->IsAnyShowCurve() && Settings->HasKeyAreaCurveExtents(KeyAreaName); }) [ SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](double NewValue, ETextCommit::Type CommitType) { OnKeyAreaCurveMaxChanged(NewValue, KeyAreaName); }) .OnValueChanged_Lambda([=](double NewValue) { OnKeyAreaCurveMaxChanged(NewValue, KeyAreaName); }) .Value_Lambda([=]() -> double { return GetKeyAreaCurveMax(KeyAreaName); }) ] ], LOCTEXT("KeyAreaCurveRangeText", "Key Area Curve Range") )
1699 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<int32>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](int32 Value, ETextCommit::Type CommitType) { OnKeyAreaHeightChanged(Value); }) .OnValueChanged_Lambda(OnKeyAreaHeightChanged) .MinValue(15) .MaxValue(300) .Value_Lambda([=]() -> int32 { return GetKeyAreaHeight(); }) ] ], LOCTEXT("KeyAreaHeightText", "Key Area Height") )
```

<a id="sym-1061655"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e91e02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1601 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e91e02(int32 NewValue)
```

Лямбда AST · строки 1601–1601

```
1601 Захват лямбды — [=]
1601 Вызывает Settings->SetKeyAreaHeightWithCurves((float)NewValue)
```

<a id="sym-1061656"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e91f02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1602 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e91f02()
```

Лямбда AST · строки 1602–1602

```
1602 Захват лямбды — [=]
1602 Возвращает (int)Settings->GetKeyAreaHeightWithCurves()
```

<a id="sym-1061657"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92002

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1605 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92002(FString KeyAreaName)
```

Лямбда AST · строки 1605–1615

```
1604 Захват лямбды — [=]
1606 Если (Settings->HasKeyAreaCurveExtents(KeyAreaName))
1608   Вызывает Settings->RemoveKeyAreaCurveExtents(KeyAreaName)
1610 Иначе
1613   Вызывает Settings->SetKeyAreaCurveExtents(KeyAreaName, 0.f, 6.f)
```

<a id="sym-1061658"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92102

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1616 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92102(FString KeyAreaName)
```

Лямбда AST · строки 1616–1616

```
1616 Захват лямбды — [=]
1616 Возвращает !Settings->HasKeyAreaCurveExtents(KeyAreaName)
```

<a id="sym-1061659"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92202

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1618 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92202(double NewValue, FString KeyAreaName)
```

Лямбда AST · строки 1618–1618

```
1618 Захват лямбды — [=]
1618 Объявляет — double CurveMin = 0.f;
1618 Объявляет — double CurveMax = 0.f;
1618 Вызывает Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax)
1618 Вызывает Settings->SetKeyAreaCurveExtents(KeyAreaName, NewValue, CurveMax)
```

<a id="sym-1061660"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92302

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1619 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92302(FString KeyAreaName)
```

Лямбда AST · строки 1619–1619

```
1619 Захват лямбды — [=]
1619 Объявляет — double CurveMin = 0.f;
1619 Объявляет — double CurveMax = 0.f;
1619 Вызывает Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax)
1619 Возвращает CurveMin
```

<a id="sym-1061661"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92402

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1621 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92402(double NewValue, FString KeyAreaName)
```

Лямбда AST · строки 1621–1621

```
1621 Захват лямбды — [=]
1621 Объявляет — double CurveMin = 0.f;
1621 Объявляет — double CurveMax = 0.f;
1621 Вызывает Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax)
1621 Вызывает Settings->SetKeyAreaCurveExtents(KeyAreaName, CurveMin, NewValue)
```

<a id="sym-1061662"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92502

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1622 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92502(FString KeyAreaName)
```

Лямбда AST · строки 1622–1622

```
1622 Захват лямбды — [=]
1622 Объявляет — double CurveMin = 0.f;
1622 Объявляет — double CurveMax = 0.f;
1622 Вызывает Settings->GetKeyAreaCurveExtents(KeyAreaName, CurveMin, CurveMax)
1622 Возвращает CurveMax
```

<a id="sym-1061663"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92602

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1629 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92602
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — [SharedThis]
1629 Вызывает SharedThis->ToggleShowCurve()
```

<a id="sym-1061664"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92702

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1631 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92702
```

Лямбда AST · строки 1631–1631

```
1631 Захват лямбды — [SharedThis]
1631 Возвращает SharedThis->IsShowCurve()
```

<a id="sym-1061665"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92802

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1654 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92802
```

Лямбда AST · строки 1654–1654

```
1654 Захват лямбды — [=]
1654 Вызывает OnKeyAreaCurveNormalized(KeyAreaName)
```

<a id="sym-1061666"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92902

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1655 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92902
```

Лямбда AST · строки 1655–1655

```
1655 Захват лямбды — [SharedThis]
1655 Возвращает SharedThis->IsAnyShowCurve()
```

<a id="sym-1061667"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92a02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1656 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92a02
```

Лямбда AST · строки 1656–1656

```
1656 Захват лямбды — [=]
1656 Возвращает GetKeyAreaCurveNormalized(KeyAreaName)
```

<a id="sym-1061668"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92b02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1673 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92b02()
```

Лямбда AST · строки 1673–1673

```
1673 Захват лямбды — [=]
1673 Возвращает SharedThis->IsAnyShowCurve() && Settings->HasKeyAreaCurveExtents(KeyAreaName)
```

<a id="sym-1061669"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92c02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1677 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92c02(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1677–1677

```
1677 Захват лямбды — [=]
1677 Вызывает OnKeyAreaCurveMinChanged(NewValue, KeyAreaName)
```

<a id="sym-1061670"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92d02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1678 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92d02(double NewValue)
```

Лямбда AST · строки 1678–1678

```
1678 Захват лямбды — [=]
1678 Вызывает OnKeyAreaCurveMinChanged(NewValue, KeyAreaName)
```

<a id="sym-1061671"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92e02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1679 · function

```
double FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92e02()
```

Лямбда AST · строки 1679–1679

```
1679 Захват лямбды — [=]
1679 Возвращает GetKeyAreaCurveMin(KeyAreaName)
```

<a id="sym-1061672"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92f02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1687 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e92f02()
```

Лямбда AST · строки 1687–1687

```
1687 Захват лямбды — [=]
1687 Возвращает SharedThis->IsAnyShowCurve() && Settings->HasKeyAreaCurveExtents(KeyAreaName)
```

<a id="sym-1061673"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93002

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1691 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93002(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1691–1691

```
1691 Захват лямбды — [=]
1691 Вызывает OnKeyAreaCurveMaxChanged(NewValue, KeyAreaName)
```

<a id="sym-1061674"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93102

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1692 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93102(double NewValue)
```

Лямбда AST · строки 1692–1692

```
1692 Захват лямбды — [=]
1692 Вызывает OnKeyAreaCurveMaxChanged(NewValue, KeyAreaName)
```

<a id="sym-1061675"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93202

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1693 · function

```
double FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93202()
```

Лямбда AST · строки 1693–1693

```
1693 Захват лямбды — [=]
1693 Возвращает GetKeyAreaCurveMax(KeyAreaName)
```

<a id="sym-1061676"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93302

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1713 · function

```
FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93302(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1713–1713

```
1713 Захват лямбды — [=]
1713 Вызывает OnKeyAreaHeightChanged(Value)
```

<a id="sym-1061677"></a>

## FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93402

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1717 · function

```
int32 FCurveChannelSectionMenuExtension::AddDisplayOptionsMenu::__anon261a63e93402()
```

Лямбда AST · строки 1717–1717

```
1717 Захват лямбды — [=]
1717 Возвращает GetKeyAreaHeight()
```

<a id="sym-1061678"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1724 · function

```
void FCurveChannelSectionMenuExtension::AddExtrapolationMenu(FMenuBuilder & MenuBuilder,bool bPreInfinity)
```

AST · строки 1724–1792

```
1726 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> SharedThis = this->AsShared();
1728 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapCycle", "Cycle"), LOCTEXT("SetExtrapCycleTooltip", "Set extrapolation cycle"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis, bPreInfinity]{ SharedThis->SetExtrapolationMode(RCCE_Cycle, bPreInfinity); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis, bPreInfinity]{ return SharedThis->IsExtrapolationModeSelected(RCCE_Cycle, bPreInfinity); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1741 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapCycleWithOffset", "Cycle with Offset"), LOCTEXT("SetExtrapCycleWithOffsetTooltip", "Set extrapolation cycle with offset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis, bPreInfinity]{ SharedThis->SetExtrapolationMode(RCCE_CycleWithOffset, bPreInfinity); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis, bPreInfinity]{ return SharedThis->IsExtrapolationModeSelected(RCCE_CycleWithOffset, bPreInfinity); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1754 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapOscillate", "Oscillate"), LOCTEXT("SetExtrapOscillateTooltip", "Set extrapolation oscillate"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis, bPreInfinity]{ SharedThis->SetExtrapolationMode(RCCE_Oscillate, bPreInfinity); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis, bPreInfinity]{ return SharedThis->IsExtrapolationModeSelected(RCCE_Oscillate, bPreInfinity); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1767 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapLinear", "Linear"), LOCTEXT("SetExtrapLinearTooltip", "Set extrapolation linear"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis, bPreInfinity]{ SharedThis->SetExtrapolationMode(RCCE_Linear, bPreInfinity); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis, bPreInfinity]{ return SharedThis->IsExtrapolationModeSelected(RCCE_Linear, bPreInfinity); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1780 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetExtrapConstant", "Constant"), LOCTEXT("SetExtrapConstantTooltip", "Set extrapolation constant"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedThis, bPreInfinity]{ SharedThis->SetExtrapolationMode(RCCE_Constant, bPreInfinity); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SharedThis, bPreInfinity]{ return SharedThis->IsExtrapolationModeSelected(RCCE_Constant, bPreInfinity); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1061679"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93502

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1733 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93502
```

Лямбда AST · строки 1733–1733

```
1733 Захват лямбды — [SharedThis, bPreInfinity]
1733 Вызывает SharedThis->SetExtrapolationMode(RCCE_Cycle, bPreInfinity)
```

<a id="sym-1061680"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93602

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1735 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93602
```

Лямбда AST · строки 1735–1735

```
1735 Захват лямбды — [SharedThis, bPreInfinity]
1735 Возвращает SharedThis->IsExtrapolationModeSelected(RCCE_Cycle, bPreInfinity)
```

<a id="sym-1061681"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93702

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1746 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93702
```

Лямбда AST · строки 1746–1746

```
1746 Захват лямбды — [SharedThis, bPreInfinity]
1746 Вызывает SharedThis->SetExtrapolationMode(RCCE_CycleWithOffset, bPreInfinity)
```

<a id="sym-1061682"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93802

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1748 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93802
```

Лямбда AST · строки 1748–1748

```
1748 Захват лямбды — [SharedThis, bPreInfinity]
1748 Возвращает SharedThis->IsExtrapolationModeSelected(RCCE_CycleWithOffset, bPreInfinity)
```

<a id="sym-1061683"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93902

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1759 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93902
```

Лямбда AST · строки 1759–1759

```
1759 Захват лямбды — [SharedThis, bPreInfinity]
1759 Вызывает SharedThis->SetExtrapolationMode(RCCE_Oscillate, bPreInfinity)
```

<a id="sym-1061684"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93a02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1761 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93a02
```

Лямбда AST · строки 1761–1761

```
1761 Захват лямбды — [SharedThis, bPreInfinity]
1761 Возвращает SharedThis->IsExtrapolationModeSelected(RCCE_Oscillate, bPreInfinity)
```

<a id="sym-1061685"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93b02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1772 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93b02
```

Лямбда AST · строки 1772–1772

```
1772 Захват лямбды — [SharedThis, bPreInfinity]
1772 Вызывает SharedThis->SetExtrapolationMode(RCCE_Linear, bPreInfinity)
```

<a id="sym-1061686"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93c02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1774 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93c02
```

Лямбда AST · строки 1774–1774

```
1774 Захват лямбды — [SharedThis, bPreInfinity]
1774 Возвращает SharedThis->IsExtrapolationModeSelected(RCCE_Linear, bPreInfinity)
```

<a id="sym-1061687"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93d02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1785 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93d02
```

Лямбда AST · строки 1785–1785

```
1785 Захват лямбды — [SharedThis, bPreInfinity]
1785 Вызывает SharedThis->SetExtrapolationMode(RCCE_Constant, bPreInfinity)
```

<a id="sym-1061688"></a>

## FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93e02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1787 · function

```
FCurveChannelSectionMenuExtension::AddExtrapolationMenu::__anon261a63e93e02
```

Лямбда AST · строки 1787–1787

```
1787 Захват лямбды — [SharedThis, bPreInfinity]
1787 Возвращает SharedThis->IsExtrapolationModeSelected(RCCE_Constant, bPreInfinity)
```

<a id="sym-1061689"></a>

## FCurveChannelSectionMenuExtension::GetChannels

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1794 · function

```
void FCurveChannelSectionMenuExtension::GetChannels(TArray<FMovieSceneFloatChannel * > & FloatChannels,TArray<FMovieSceneDoubleChannel * > & DoubleChannels,TArray<FMovieSceneIntegerChannel * > & IntegerChannels,TArray<FMovieSceneBoolChannel * > & BoolChannels,TArray<FMovieSceneByteChannel * > & ByteChannels) const
```

AST · строки 1794–1868

```
1798 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
1799 Если (!Sequencer)
1801   Завершает вызов без значения
1805 Объявляет — TArray<const IKeyArea*> KeyAreas;
1806 Вызывает Sequencer->GetSelectedKeyAreas(KeyAreas)
1807 Перебор — for (const IKeyArea* KeyArea : KeyAreas)
1809   Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
1810   Если (Handle.GetChannelTypeName() == FMovieSceneFloatChannel::StaticStruct()->GetFName())
1812     Объявляет — FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(Handle.Get());
1813     Вызывает FloatChannels.Add(Channel)
1815   Иначе
1815     Если (Handle.GetChannelTypeName() == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
1817       Объявляет — FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(Handle.Get());
1818       Вызывает DoubleChannels.Add(Channel)
1820     Иначе
1820       Если (Handle.GetChannelTypeName() == FMovieSceneIntegerChannel::StaticStruct()->GetFName())
1822         Объявляет — FMovieSceneIntegerChannel* Channel = static_cast<FMovieSceneIntegerChannel*>(Handle.Get());
1823         Вызывает IntegerChannels.Add(Channel)
1825       Иначе
1825         Если (Handle.GetChannelTypeName() == FMovieSceneBoolChannel::StaticStruct()->GetFName())
1827           Объявляет — FMovieSceneBoolChannel* Channel = static_cast<FMovieSceneBoolChannel*>(Handle.Get());
1828           Вызывает BoolChannels.Add(Channel)
1830         Иначе
1830           Если (Handle.GetChannelTypeName() == FMovieSceneByteChannel::StaticStruct()->GetFName())
1832             Объявляет — FMovieSceneByteChannel* Channel = static_cast<FMovieSceneByteChannel*>(Handle.Get());
1833             Вызывает ByteChannels.Add(Channel)
1838 Если (FloatChannels.Num() + DoubleChannels.Num() + IntegerChannels.Num() + BoolChannels.Num() + ByteChannels.Num() == 0)
1840   Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
1842     Если (UMovieSceneSection* Section = WeakSection.Get())
1844       Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
1845       Перебор — for (FMovieSceneFloatChannel* Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
1847         Вызывает FloatChannels.Add(Channel)
1849       Перебор — for (FMovieSceneDoubleChannel* Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
1851         Вызывает DoubleChannels.Add(Channel)
1853       Перебор — for (FMovieSceneIntegerChannel* Channel : ChannelProxy.GetChannels<FMovieSceneIntegerChannel>())
1855         Вызывает IntegerChannels.Add(Channel)
1857       Перебор — for (FMovieSceneBoolChannel* Channel : ChannelProxy.GetChannels<FMovieSceneBoolChannel>())
1859         Вызывает BoolChannels.Add(Channel)
1861       Перебор — for (FMovieSceneByteChannel* Channel : ChannelProxy.GetChannels<FMovieSceneByteChannel>())
1863         Вызывает ByteChannels.Add(Channel)
```

<a id="sym-1061690"></a>

## FCurveChannelSectionMenuExtension::SetExtrapolationMode

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1870 · function

```
void FCurveChannelSectionMenuExtension::SetExtrapolationMode(ERichCurveExtrapolation ExtrapMode,bool bPreInfinity)
```

AST · строки 1870–1941

```
1872 Объявляет — TArray<FMovieSceneFloatChannel*> FloatChannels;
1873 Объявляет — TArray<FMovieSceneDoubleChannel*> DoubleChannels;
1874 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
1875 Объявляет — TArray<FMovieSceneBoolChannel*> BoolChannels;
1876 Объявляет — TArray<FMovieSceneByteChannel*> ByteChannels;
1878 Вызывает GetChannels(FloatChannels, DoubleChannels, IntegerChannels, BoolChannels, ByteChannels)
1880 Если (FloatChannels.Num() + DoubleChannels.Num() + IntegerChannels.Num() + BoolChannels.Num() + ByteChannels.Num() == 0)
1882   Завершает вызов без значения
1885 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetExtrapolationMode_Transaction", "Set Extrapolation Mode"));
1887 Объявляет — bool bAnythingChanged = false;
1890 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
1892   Если (UMovieSceneSection* Section = WeakSection.Get())
1894     Вызывает Section->Modify()
1899 Перебор — for (FMovieSceneFloatChannel* Channel : FloatChannels)
1901   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1902   Записывает в DestExtrap значение ExtrapMode
1903   Записывает в bAnythingChanged значение true
1905 Перебор — for (FMovieSceneDoubleChannel* Channel : DoubleChannels)
1907   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1908   Записывает в DestExtrap значение ExtrapMode
1909   Записывает в bAnythingChanged значение true
1911 Перебор — for (FMovieSceneIntegerChannel* Channel : IntegerChannels)
1913   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1914   Записывает в DestExtrap значение ExtrapMode
1915   Записывает в bAnythingChanged значение true
1917 Перебор — for (FMovieSceneBoolChannel* Channel : BoolChannels)
1919   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1920   Записывает в DestExtrap значение ExtrapMode
1921   Записывает в bAnythingChanged значение true
1923 Перебор — for (FMovieSceneByteChannel* Channel : ByteChannels)
1925   Объявляет — TEnumAsByte<ERichCurveExtrapolation>& DestExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1926   Записывает в DestExtrap значение ExtrapMode
1927   Записывает в bAnythingChanged значение true
1930 Если (bAnythingChanged)
1932   Если (ISequencer* Sequencer = WeakSequencer.Pin().Get())
1934     Вызывает Sequencer->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
1937 Иначе
1939   Вызывает Transaction.Cancel()
```

<a id="sym-1061691"></a>

## FCurveChannelSectionMenuExtension::IsExtrapolationModeSelected

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1943 · function

```
bool FCurveChannelSectionMenuExtension::IsExtrapolationModeSelected(ERichCurveExtrapolation ExtrapMode,bool bPreInfinity) const
```

AST · строки 1943–1995

```
1945 Объявляет — TArray<FMovieSceneFloatChannel*> FloatChannels;
1946 Объявляет — TArray<FMovieSceneDoubleChannel*> DoubleChannels;
1947 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
1948 Объявляет — TArray<FMovieSceneBoolChannel*> BoolChannels;
1949 Объявляет — TArray<FMovieSceneByteChannel*> ByteChannels;
1951 Вызывает GetChannels(FloatChannels, DoubleChannels, IntegerChannels, BoolChannels, ByteChannels)
1953 Перебор — for (FMovieSceneFloatChannel* Channel : FloatChannels)
1955   Объявляет — ERichCurveExtrapolation SourceExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1956   Если (SourceExtrap != ExtrapMode)
1958     Возвращает false
1961 Перебор — for (FMovieSceneDoubleChannel* Channel : DoubleChannels)
1963   Объявляет — ERichCurveExtrapolation SourceExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1964   Если (SourceExtrap != ExtrapMode)
1966     Возвращает false
1969 Перебор — for (FMovieSceneIntegerChannel* Channel : IntegerChannels)
1971   Объявляет — ERichCurveExtrapolation SourceExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1972   Если (SourceExtrap != ExtrapMode)
1974     Возвращает false
1977 Перебор — for (FMovieSceneBoolChannel* Channel : BoolChannels)
1979   Объявляет — ERichCurveExtrapolation SourceExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1980   Если (SourceExtrap != ExtrapMode)
1982     Возвращает false
1985 Перебор — for (FMovieSceneByteChannel* Channel : ByteChannels)
1987   Объявляет — ERichCurveExtrapolation SourceExtrap = bPreInfinity ? Channel->PreInfinityExtrap : Channel->PostInfinityExtrap;
1988   Если (SourceExtrap != ExtrapMode)
1990     Возвращает false
1994 Возвращает true
```

<a id="sym-1061692"></a>

## FCurveChannelSectionMenuExtension::CanInterpolateLinearKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 1997 · function

```
bool FCurveChannelSectionMenuExtension::CanInterpolateLinearKeys() const
```

AST · строки 1997–2009

```
1999 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
2000 Если (!Sequencer)
2002   Возвращает false
2005 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
2006 Вызывает GetTypedChannels<FMovieSceneIntegerChannel>(Sequencer, WeakSections, IntegerChannels)
2008 Возвращает IntegerChannels.Num() > 0
```

<a id="sym-1061693"></a>

## FCurveChannelSectionMenuExtension::ToggleInterpolateLinearKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2011 · function

```
void FCurveChannelSectionMenuExtension::ToggleInterpolateLinearKeys()
```

AST · строки 2011–2045

```
2013 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
2014 Если (!Sequencer)
2016   Завершает вызов без значения
2019 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
2020 Вызывает GetTypedChannels<FMovieSceneIntegerChannel>(Sequencer, WeakSections, IntegerChannels)
2022 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleInterpolateLinearKeys_Transaction", "Toggle Interpolate Linear Keys"));
2024 Объявляет — bool bAnythingChanged = false;
2027 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
2029   Если (UMovieSceneSection* Section = WeakSection.Get())
2031     Вызывает Section->Modify()
2035 Перебор — for (FMovieSceneIntegerChannel* Channel : IntegerChannels)
2037   Записывает в bAnythingChanged значение true
2038   Записывает в Channel->bInterpolateLinearKeys значение !Channel->bInterpolateLinearKeys
2041 Если (!bAnythingChanged)
2043   Вызывает Transaction.Cancel()
```

<a id="sym-1061694"></a>

## FCurveChannelSectionMenuExtension::IsInterpolateLinearKeys

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2047 · function

```
ECheckBoxState FCurveChannelSectionMenuExtension::IsInterpolateLinearKeys()
```

AST · строки 2047–2074

```
2049 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
2050 Если (!Sequencer)
2052   Возвращает ECheckBoxState::Undetermined
2055 Объявляет — TArray<FMovieSceneIntegerChannel*> IntegerChannels;
2056 Вызывает GetTypedChannels<FMovieSceneIntegerChannel>(Sequencer, WeakSections, IntegerChannels)
2058 Объявляет — int32 NumInterpolatedAndNotInterpolated[2] = { 0, 0 };
2060 Перебор — for (FMovieSceneIntegerChannel* Channel : IntegerChannels)
2062   Операция — NumInterpolatedAndNotInterpolated[Channel->bInterpolateLinearKeys ? 0 : 1]++
2065 Если (NumInterpolatedAndNotInterpolated[0] == 0 && NumInterpolatedAndNotInterpolated[1] > 0)
2067   Возвращает ECheckBoxState::Unchecked
2069 Иначе
2069   Если (NumInterpolatedAndNotInterpolated[0] > 0 && NumInterpolatedAndNotInterpolated[1] == 0)
2071     Возвращает ECheckBoxState::Checked
2073 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1061695"></a>

## FCurveChannelSectionMenuExtension::ToggleShowCurve

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2076 · function

```
void FCurveChannelSectionMenuExtension::ToggleShowCurve()
```

AST · строки 2076–2124

```
2078 Объявляет — const ECheckBoxState CurrentState = IsShowCurve();
2079 Объявляет — const bool bShowCurve = (CurrentState != ECheckBoxState::Checked);
2081 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleShowCurve_Transaction", "Toggle Show Curve"));
2083 Объявляет — bool bAnythingChanged = false;
2087 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
2089   Если (UMovieSceneSection* Section = WeakSection.Get())
2091     Вызывает Section->Modify()
2096 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
2098   Если (UMovieSceneSection* Section = WeakSection.Get())
2100     Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
2101     Перебор — for (FMovieSceneFloatChannel* Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
2103       Если (Channel)
2105         Вызывает Channel->SetShowCurve(bShowCurve)
2106         Записывает в bAnythingChanged значение true
2109     Перебор — for (FMovieSceneDoubleChannel* Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
2111       Если (Channel)
2113         Вызывает Channel->SetShowCurve(bShowCurve)
2114         Записывает в bAnythingChanged значение true
2120 Если (!bAnythingChanged)
2122   Вызывает Transaction.Cancel()
```

<a id="sym-1061696"></a>

## FCurveChannelSectionMenuExtension::IsShowCurve

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2126 · function

```
ECheckBoxState FCurveChannelSectionMenuExtension::IsShowCurve() const
```

AST · строки 2126–2160

```
2128 Объявляет — int32 NumShowedAndHidden[2] = { 0, 0 };
2129 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
2131   Если (UMovieSceneSection* Section = WeakSection.Get())
2133     Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
2134     Перебор — for (FMovieSceneFloatChannel* Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
2136       Если (Channel)
2138         Операция — NumShowedAndHidden[Channel->GetShowCurve() ? 0 : 1]++
2141     Перебор — for (FMovieSceneDoubleChannel* Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
2143       Если (Channel)
2145         Операция — NumShowedAndHidden[Channel->GetShowCurve() ? 0 : 1]++
2151 Если (NumShowedAndHidden[0] == 0 && NumShowedAndHidden[1] > 0)
2153   Возвращает ECheckBoxState::Unchecked
2155 Иначе
2155   Если (NumShowedAndHidden[0] > 0 && NumShowedAndHidden[1] == 0)
2157     Возвращает ECheckBoxState::Checked
2159 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1061697"></a>

## FCurveChannelSectionMenuExtension::IsAnyShowCurve

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2162 · function

```
bool FCurveChannelSectionMenuExtension::IsAnyShowCurve() const
```

AST · строки 2162–2186

```
2164 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : WeakSections)
2166   Если (UMovieSceneSection* Section = WeakSection.Get())
2168     Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
2169     Перебор — for (FMovieSceneFloatChannel* Channel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
2171       Если (Channel && Channel->GetShowCurve())
2173         Возвращает true
2176     Перебор — for (FMovieSceneDoubleChannel* Channel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
2178       Если (Channel && Channel->GetShowCurve())
2180         Возвращает true
2185 Возвращает false
```

<a id="sym-1061698"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2204 · function

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneFloatChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2204–2210

```
2206 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2207 Вызывает Extension->AddSections(InWeakSections)
2209 Вызывает MenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1061699"></a>

## ExtendSectionMenu::__anon261a63e93f02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2209 · function

```
ExtendSectionMenu::__anon261a63e93f02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2209–2209

```
2209 Захват лямбды — [Extension]
2209 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1061700"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2212 · function

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneDoubleChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2212–2218

```
2214 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2215 Вызывает Extension->AddSections(InWeakSections)
2217 Вызывает MenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1061701"></a>

## ExtendSectionMenu::__anon261a63e94002

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2217 · function

```
ExtendSectionMenu::__anon261a63e94002(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2217–2217

```
2217 Захват лямбды — [Extension]
2217 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1061702"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2220 · function

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneIntegerChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2220–2226

```
2222 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2223 Вызывает Extension->AddSections(InWeakSections)
2225 Вызывает MenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1061703"></a>

## ExtendSectionMenu::__anon261a63e94102

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2225 · function

```
ExtendSectionMenu::__anon261a63e94102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2225–2225

```
2225 Захват лямбды — [Extension]
2225 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1061704"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2228 · function

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneBoolChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2228–2234

```
2230 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2231 Вызывает Extension->AddSections(InWeakSections)
2233 Вызывает MenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1061705"></a>

## ExtendSectionMenu::__anon261a63e94202

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2233 · function

```
ExtendSectionMenu::__anon261a63e94202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2233–2233

```
2233 Захват лямбды — [Extension]
2233 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1061706"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2236 · function

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneByteChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2236–2242

```
2238 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2239 Вызывает Extension->AddSections(InWeakSections)
2241 Вызывает MenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1061707"></a>

## ExtendSectionMenu::__anon261a63e94302

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2241 · function

```
ExtendSectionMenu::__anon261a63e94302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2241–2241

```
2241 Захват лямбды — [Extension]
2241 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1061708"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2244 · function

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneFloatChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2244–2252

```
2246 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2247 Вызывает Extension->AddSections(InWeakSections)
2249 Вызывает InMenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, false); }))
2251 Возвращает Extension
```

<a id="sym-1061709"></a>

## ExtendSidebarMenu::__anon261a63e94402

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2249 · function

```
ExtendSidebarMenu::__anon261a63e94402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2249–2249

```
2249 Захват лямбды — [Extension]
2249 Вызывает Extension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1061710"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2254 · function

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneDoubleChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2254–2262

```
2256 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2257 Вызывает Extension->AddSections(InWeakSections)
2259 Вызывает InMenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, false); }))
2261 Возвращает Extension
```

<a id="sym-1061711"></a>

## ExtendSidebarMenu::__anon261a63e94502

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2259 · function

```
ExtendSidebarMenu::__anon261a63e94502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2259–2259

```
2259 Захват лямбды — [Extension]
2259 Вызывает Extension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1061712"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2264 · function

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneIntegerChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2264–2272

```
2266 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2267 Вызывает Extension->AddSections(InWeakSections)
2269 Вызывает InMenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, false); }))
2271 Возвращает Extension
```

<a id="sym-1061713"></a>

## ExtendSidebarMenu::__anon261a63e94602

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2269 · function

```
ExtendSidebarMenu::__anon261a63e94602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2269–2269

```
2269 Захват лямбды — [Extension]
2269 Вызывает Extension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1061714"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2274 · function

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneBoolChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2274–2282

```
2276 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2277 Вызывает Extension->AddSections(InWeakSections)
2279 Вызывает InMenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, false); }))
2281 Возвращает Extension
```

<a id="sym-1061715"></a>

## ExtendSidebarMenu::__anon261a63e94702

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2279 · function

```
ExtendSidebarMenu::__anon261a63e94702(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2279–2279

```
2279 Захват лямбды — [Extension]
2279 Вызывает Extension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1061716"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2284 · function

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneByteChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 2284–2292

```
2286 Объявляет — TSharedRef<FCurveChannelSectionMenuExtension> Extension = FCurveChannelSectionMenuExtension::GetOrCreate(InWeakSequencer);
2287 Вызывает Extension->AddSections(InWeakSections)
2289 Вызывает InMenuExtender->AddMenuExtension("SequencerChannels", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, false); }))
2291 Возвращает Extension
```

<a id="sym-1061717"></a>

## ExtendSidebarMenu::__anon261a63e94802

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2289 · function

```
ExtendSidebarMenu::__anon261a63e94802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2289–2289

```
2289 Захват лямбды — [Extension]
2289 Вызывает Extension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1061718"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2294 · function

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneFloatChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 2294–2300

```
2296 Операция — using ExtensionType = TCurveChannelKeyMenuExtension<FMovieSceneFloatChannel>;
2297 Объявляет — TSharedRef<ExtensionType> Extension = MakeShared<ExtensionType>(InSequencer, MoveTemp(Channels));
2299 Вызывает MenuExtender->AddMenuExtension("SequencerKeyEdit", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder); }))
```

<a id="sym-1061719"></a>

## ExtendKeyMenu::__anon261a63e94902

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2299 · function

```
ExtendKeyMenu::__anon261a63e94902(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2299–2299

```
2299 Захват лямбды — [Extension]
2299 Вызывает Extension->ExtendMenu(MenuBuilder)
```

<a id="sym-1061720"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2302 · function

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneDoubleChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 2302–2308

```
2304 Операция — using ExtensionType = TCurveChannelKeyMenuExtension<FMovieSceneDoubleChannel>;
2305 Объявляет — TSharedRef<ExtensionType> Extension = MakeShared<ExtensionType>(InSequencer, MoveTemp(Channels));
2307 Вызывает MenuExtender->AddMenuExtension("SequencerKeyEdit", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder); }))
```

<a id="sym-1061721"></a>

## ExtendKeyMenu::__anon261a63e94a02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2307 · function

```
ExtendKeyMenu::__anon261a63e94a02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2307–2307

```
2307 Захват лямбды — [Extension]
2307 Вызывает Extension->ExtendMenu(MenuBuilder)
```

<a id="sym-1061722"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2310 · function

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneTimeWarpChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 2310–2316

```
2312 Операция — using ExtensionType = TCurveChannelKeyMenuExtension<FMovieSceneTimeWarpChannel>;
2313 Объявляет — TSharedRef<ExtensionType> Extension = MakeShared<ExtensionType>(InSequencer, MoveTemp(Channels));
2315 Вызывает MenuExtender->AddMenuExtension("SequencerKeyEdit", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder); }))
```

<a id="sym-1061723"></a>

## ExtendKeyMenu::__anon261a63e94b02

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2315 · function

```
ExtendKeyMenu::__anon261a63e94b02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2315–2315

```
2315 Захват лямбды — [Extension]
2315 Вызывает Extension->ExtendMenu(MenuBuilder)
```

<a id="sym-1061724"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2318 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneFloatChannel> & FloatChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2318–2325

```
2320 Если (FloatChannel.GetMetaData() != nullptr && FloatChannel.GetMetaData()->bInvertValue)
2322   Возвращает MakeUnique<UE::MovieSceneTools::TInvertedBezierChannelCurveModel<FFloatChannelCurveModel>>(FloatChannel, Params.OwningSection, Params.Sequencer)
2324 Возвращает MakeUnique<FFloatChannelCurveModel>(FloatChannel, Params.OwningSection, Params.Sequencer)
```

<a id="sym-1061725"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2327 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & DoubleChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2327–2334

```
2329 Если (DoubleChannel.GetMetaData() != nullptr && DoubleChannel.GetMetaData()->bInvertValue)
2331   Возвращает MakeUnique<UE::MovieSceneTools::TInvertedBezierChannelCurveModel<FDoubleChannelCurveModel>>(DoubleChannel, Params.OwningSection, Params.Sequencer)
2333 Возвращает MakeUnique<FDoubleChannelCurveModel>(DoubleChannel, Params.OwningSection, Params.OwningObject, Params.Sequencer)
```

<a id="sym-1061726"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2336 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneIntegerChannel> & IntegerChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2336–2343

```
2338 Если (IntegerChannel.GetMetaData() != nullptr && IntegerChannel.GetMetaData()->bInvertValue)
2340   Возвращает MakeUnique<UE::CurveEditor::TInvertedCurveModel<FIntegerChannelCurveModel>>(IntegerChannel, Params.OwningSection, Params.Sequencer)
2342 Возвращает MakeUnique<FIntegerChannelCurveModel>(IntegerChannel, Params.OwningSection, Params.Sequencer)
```

<a id="sym-1061727"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2345 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneBoolChannel> & BoolChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2345–2352

```
2347 Если (BoolChannel.GetMetaData() != nullptr && BoolChannel.GetMetaData()->bInvertValue)
2349   Возвращает MakeUnique<UE::CurveEditor::TInvertedCurveModel<FBoolChannelCurveModel>>(BoolChannel, Params.OwningSection, Params.Sequencer)
2351 Возвращает MakeUnique<FBoolChannelCurveModel>(BoolChannel, Params.OwningSection, Params.Sequencer)
```

<a id="sym-1061728"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2354 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneByteChannel> & ByteChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2354–2361

```
2356 Если (ByteChannel.GetMetaData() != nullptr && ByteChannel.GetMetaData()->bInvertValue)
2358   Возвращает MakeUnique<UE::CurveEditor::TInvertedCurveModel<FByteChannelCurveModel>>(ByteChannel, Params.OwningSection, Params.Sequencer)
2360 Возвращает MakeUnique<FByteChannelCurveModel>(ByteChannel, Params.OwningSection, Params.Sequencer)
```

<a id="sym-1061729"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2363 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneEventChannel> & EventChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2363–2370

```
2365 Если (EventChannel.GetMetaData() != nullptr && EventChannel.GetMetaData()->bInvertValue)
2367   Возвращает MakeUnique<UE::CurveEditor::TInvertedCurveModel<FEventChannelCurveModel>>(EventChannel, Params.OwningSection, Params.Sequencer)
2369 Возвращает MakeUnique<FEventChannelCurveModel>(EventChannel, Params.OwningSection, Params.Sequencer)
```

<a id="sym-1061730"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2372 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & TimeWarpChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 2372–2379

```
2374 Если (TimeWarpChannel.GetMetaData() != nullptr && TimeWarpChannel.GetMetaData()->bInvertValue)
2376   Возвращает MakeUnique<UE::CurveEditor::TInvertedCurveModel<FTimeWarpChannelCurveModel>>(TimeWarpChannel, Params.OwningSection, Params.OwningObject, Params.Sequencer)
2378 Возвращает MakeUnique<FTimeWarpChannelCurveModel>(TimeWarpChannel, Params.OwningSection, Params.OwningObject, Params.Sequencer)
```

<a id="sym-1061731"></a>

## ShouldShowCurve

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2381 · function

```
bool ShouldShowCurve(const FMovieSceneFloatChannel * Channel,UMovieSceneSection * InSection)
```

Возвращает результат Channel->GetShowCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2381–2384

```
2383 Возвращает Channel->GetShowCurve()
```

<a id="sym-1061732"></a>

## ShouldShowCurve

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2385 · function

```
bool ShouldShowCurve(const FMovieSceneDoubleChannel * Channel,UMovieSceneSection * InSection)
```

Возвращает результат Channel->GetShowCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2385–2388

```
2387 Возвращает Channel->GetShowCurve()
```

<a id="sym-1061733"></a>

## CreateChannelModel

Source/Editor/MovieSceneTools/Private/Channels/BuiltInChannelEditors.cpp, строка 2390 · function

```
TSharedPtr<UE::Sequencer::FChannelModel> CreateChannelModel(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & InChannelHandle,const UE::Sequencer::FSectionModel & InSection,FName InChannelName)
```

AST · строки 2390–2393

```
2392 Возвращает MakeShared<UE::Sequencer::FTimeWarpChannelModel>(InChannelName, InSection.GetSectionInterface(), InChannelHandle)
```

<a id="sym-1061734"></a>

## FByteChannelBufferedCurveModel::FByteChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 44 · function

```
FByteChannelBufferedCurveModel::FByteChannelBufferedCurveModel(const FMovieSceneByteChannel * InMovieSceneByteChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 44–49

```
46 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InMovieSceneByteChannel) , WeakSection(InWeakSection)
49 Пустое тело функции.
```

<a id="sym-1061735"></a>

## FByteChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 51 · function

```
void FByteChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 51–77

```
53 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
55 Если (Section)
57   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
59   Объявляет — TMovieSceneChannelData<const uint8> ChannelData = Channel.GetData();
60   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
61   Объявляет — TArrayView<const uint8> Values = ChannelData.GetValues();
63   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
64   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
66   Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * TickResolution).FloorToFrame();
67   Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * TickResolution).CeilToFrame();
69   Объявляет — const int32 StartingIndex = Algo::UpperBound(Times, StartFrame);
70   Объявляет — const int32 EndingIndex = Algo::LowerBound(Times, EndFrame);
72   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
74     Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, double(Values[KeyIndex])))
```

<a id="sym-1061736"></a>

## FByteChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 79 · function

```
bool FByteChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061737"></a>

## FByteChannelCurveModel::FByteChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 89 · function

```
FByteChannelCurveModel::FByteChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneByteChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 89–92

```
90 Инициализирует — : FChannelCurveModel<FMovieSceneByteChannel, uint8, uint8>(InChannel, OwningSection, InWeakSequencer)
91 Пустое тело функции.
```

<a id="sym-1061738"></a>

## FByteChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 94 · function

```
void FByteChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 94–103

```
96 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
98   Объявляет — UByteChannelKeyProxy* NewProxy = NewObject<UByteChannelKeyProxy>(GetTransientPackage(), NAME_None);
100   Вызывает NewProxy->Initialize(InKeyHandles[Index], GetChannelHandle(), this->GetOwningObjectOrOuter<UMovieSceneSection>())
101   Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1061739"></a>

## FByteChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 105 · function

```
TUniquePtr<IBufferedCurveModel> FByteChannelCurveModel::CreateBufferedCurveCopy() const
```

AST · строки 105–129

```
107 Объявляет — FMovieSceneByteChannel* Channel = GetChannelHandle().Get();
108 Если (Channel)
110   Объявляет — TArray<FKeyHandle> TargetKeyHandles;
111   Объявляет — TMovieSceneChannelData<uint8> ChannelData = Channel->GetData();
113   Объявляет — TRange<FFrameNumber> TotalRange = ChannelData.GetTotalRange();
114   Вызывает ChannelData.GetKeys(TotalRange, nullptr, &TargetKeyHandles)
116   Объявляет — TArray<FKeyPosition> KeyPositions;
117   Вызывает KeyPositions.SetNumUninitialized(GetNumKeys())
118   Объявляет — TArray<FKeyAttributes> KeyAttributes;
119   Вызывает KeyAttributes.SetNumUninitialized(GetNumKeys())
120   Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
121   Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
123   Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
124   Вызывает GetValueRange(ValueMin, ValueMax)
126   Возвращает MakeUnique<FByteChannelBufferedCurveModel>(Channel, this->GetOwningObjectOrOuter<UMovieSceneSection>(), MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
128 Возвращает nullptr
```

<a id="sym-1061740"></a>

## FByteChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 131 · function

```
void FByteChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 131–139

```
133 Объявляет — FMovieSceneByteChannel* Channel = GetChannelHandle().Get();
134 Если (Channel)
136   Вызывает OutCurveAttributes.SetPreExtrapolation(Channel->PreInfinityExtrap)
137   Вызывает OutCurveAttributes.SetPostExtrapolation(Channel->PostInfinityExtrap)
```

<a id="sym-1061741"></a>

## FByteChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 141 · function

```
void FByteChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 141–161

```
143 Объявляет — FMovieSceneByteChannel* Channel = GetChannelHandle().Get();
144 Объявляет — UMovieSceneSection* Section = this->GetOwningObjectOrOuter<UMovieSceneSection>();
145 Если (Channel && Section && !IsReadOnly())
147   Вызывает Section->MarkAsChanged()
149   Если (InCurveAttributes.HasPreExtrapolation())
151     Записывает в Channel->PreInfinityExtrap значение InCurveAttributes.GetPreExtrapolation()
154   Если (InCurveAttributes.HasPostExtrapolation())
156     Записывает в Channel->PostInfinityExtrap значение InCurveAttributes.GetPostExtrapolation()
159   Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1061742"></a>

## FByteChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 163 · function

```
double FByteChannelCurveModel::GetKeyValue(TArrayView<const uint8> Values,int32 Index) const
```

AST · строки 163–166

```
165 Возвращает (double)Values[Index]
```

<a id="sym-1061743"></a>

## FByteChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelCurveModel.cpp, строка 168 · function

```
void FByteChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

AST · строки 168–177

```
170 Объявляет — FMovieSceneByteChannel* Channel = GetChannelHandle().Get();
172 Если (Channel)
174   Объявляет — TMovieSceneChannelData<uint8> ChannelData = Channel->GetData();
175   Записывает в ChannelData.GetValues()[Index] значение (uint8)KeyValue
```

<a id="sym-1061744"></a>

## UByteChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.cpp, строка 12 · function

```
void UByteChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneByteChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

AST · строки 12–17

```
14 Записывает в KeyHandle значение InKeyHandle
15 Записывает в ChannelHandle значение InChannelHandle
16 Записывает в WeakSection значение InWeakSection
```

<a id="sym-1061745"></a>

## UByteChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.cpp, строка 19 · function

```
void UByteChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–24

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Вызывает OnProxyValueChanged(ChannelHandle, WeakSection.Get(), KeyHandle, Value, Time)
```

<a id="sym-1061746"></a>

## UByteChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.cpp, строка 26 · function

```
void UByteChannelKeyProxy::UpdateValuesFromRawData()
```

Передаёт управление RefreshCurrentValue с аргументами ChannelHandle, KeyHandle, Value, Time. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает RefreshCurrentValue(ChannelHandle, KeyHandle, Value, Time)
```

<a id="sym-1061747"></a>

## UByteChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.h, строка 30 · prototype

```
void UByteChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneByteChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061744)

Комментарий исходника

```
Initialize this key proxy object by caching the underlying key object, and retrieving the time/value each tick
```

<a id="sym-1061748"></a>

## UByteChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.h, строка 35 · prototype

```
void UByteChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061745)

Комментарий исходника

```
Apply this class's properties to the underlying key
```

<a id="sym-1061749"></a>

## UByteChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/ByteChannelKeyProxy.h, строка 38 · prototype

```
void UByteChannelKeyProxy::UpdateValuesFromRawData()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061746)

Комментарий исходника

```
Update this class's properties from the underlying key
```

<a id="sym-1061750"></a>

## FChannelCurveModel::FChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 39 · function

```
FChannelCurveModel::FChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 39–52

```
41 Записывает в ChannelHandle значение InChannel
42 Записывает в WeakSection значение OwningSection
43 Записывает в WeakSequencer значение InWeakSequencer
44 Записывает в LastSignature значение OwningSection->GetSignature()
46 Если (FMovieSceneChannelProxy* ChannelProxy = InChannel.GetChannelProxy())
48   Записывает в OnDestroyHandle значение ChannelProxy->OnDestroy.AddRaw(this, &FChannelCurveModel<ChannelType, ChannelValue, KeyType>::FixupCurve)
51 Записывает в SupportedViews значение ECurveEditorViewID::Absolute | ECurveEditorViewID::Normalized | ECurveEditorViewID::Stacked
```

<a id="sym-1061751"></a>

## FChannelCurveModel::FChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 55 · function

```
FChannelCurveModel::FChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 55–59

```
56 Инициализирует — : FChannelCurveModel(InChannel, InOwningSection, InWeakSequencer)
58 Записывает в WeakOwningObject значение InOwningObject
```

<a id="sym-1061752"></a>

## FChannelCurveModel::~FChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 62 · function

```
FChannelCurveModel::~FChannelCurveModel()
```

AST · строки 62–68

```
64 Если (FMovieSceneChannelProxy* ChannelProxy = ChannelHandle.GetChannelProxy())
66   Вызывает ChannelProxy->OnDestroy.Remove(OnDestroyHandle)
```

<a id="sym-1061753"></a>

## FChannelCurveModel::GetCurveTransform

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 71 · function

```
FTransform2d FChannelCurveModel::GetCurveTransform() const
```

AST · строки 71–88

```
73 Объявляет — FTransform2d Transform;
75 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
76 Объявляет — const UMovieSceneSection* Section = WeakSection.Get();
78 Если (MetaData && Section)
80   Объявляет — FFrameNumber Offset = MetaData->GetOffsetTime(Section);
81   Если (Offset != 0)
83     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
84     Записывает в Transform значение Concatenate(Transform, FVector2d(-Offset / TickResolution, 0.0))
87 Возвращает Transform
```

<a id="sym-1061754"></a>

## FChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 92 · function

```
const void * FChannelCurveModel::GetCurve() const
```

Возвращает результат ChannelHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает ChannelHandle.Get()
```

<a id="sym-1061755"></a>

## FChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 98 · function

```
void FChannelCurveModel::Modify()
```

AST · строки 98–105

```
100 Если (UObject* Object = GetOwningObject())
102   Вызывает Object->Modify()
104 Вызывает LastSignature.Invalidate()
```

<a id="sym-1061756"></a>

## FChannelCurveModel::OnCloseRootChangeScope

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 108 · function

```
void FChannelCurveModel::OnCloseRootChangeScope()
```

AST · строки 108–115

```
111 Если (UMovieSceneSection* Section = WeakSection.Get())
113   Вызывает InvokePostChannelChangedEvents(Section)
```

<a id="sym-1061757"></a>

## FChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 119 · function

```
void FChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 119–204

```
121 Объявляет — ChannelType* Channel = ChannelHandle.Get();
122 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
124 Если (Channel && Section)
126   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
128   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
129   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
130   Объявляет — TArrayView<const ChannelValue> Values = ChannelData.GetValues();
132   Объявляет — const double DisplayOffset = GetInputDisplayOffset();
133   Объявляет — const double StartTimeSeconds = ScreenSpace.GetInputMin() - DisplayOffset;
134   Объявляет — const double EndTimeSeconds = ScreenSpace.GetInputMax() - DisplayOffset;
136   Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * TickResolution).FloorToFrame();
137   Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * TickResolution).CeilToFrame();
139   Объявляет — const int32 StartingIndex = [&Times, &StartFrame]() { const int32 StartingFrameIndex = Algo::LowerBound(Times, StartFrame); if (Times.IsValidIndex(StartingFrameIndex - 1)) { return StartingFrameIndex - 1; } return StartingFrameIndex; }();
150   Объявляет — const int32 EndingIndex = Algo::UpperBound(Times, EndFrame);
153   Объявляет — const bool bValidRange = StartingIndex < EndingIndex;
155   Объявляет — const bool PreNotConstant = (Channel->PreInfinityExtrap != RCCE_None && Channel->PreInfinityExtrap != RCCE_Constant);
156   Объявляет — const bool PostNotConstant = (Channel->PostInfinityExtrap != RCCE_None && Channel->PostInfinityExtrap != RCCE_Constant);
157   Если (bValidRange && (PreNotConstant || PostNotConstant))
159     Объявляет — const FFrameRate DisplayResolution = Section->GetTypedOuter<UMovieScene>()->GetDisplayRate();
160     Объявляет — const FFrameNumber StartTimeInDisplay = FFrameRate::TransformTime(FFrameTime(StartFrame), TickResolution, DisplayResolution).FloorToFrame();
161     Объявляет — const FFrameNumber EndTimeInDisplay = FFrameRate::TransformTime(FFrameTime(EndFrame), TickResolution, DisplayResolution).CeilToFrame();
163     Объявляет — double Value = 0.0;
164     Объявляет — TOptional<double> PreviousValue;
165     Цикл — for (FFrameNumber DisplayFrameNumber = StartTimeInDisplay; DisplayFrameNumber <= EndTimeInDisplay; ++DisplayFrameNumber)
167       Объявляет — FFrameNumber TickFrameNumber = FFrameRate::TransformTime(FFrameTime(DisplayFrameNumber), DisplayResolution, TickResolution).FrameNumber;
168       Вызывает Evaluate(TickFrameNumber / TickResolution, Value)
169       Если (PreviousValue.IsSet() && PreviousValue.GetValue() != Value)
171         Вызывает OutInterpolatingPoints.Add(MakeTuple(TickFrameNumber / TickResolution, PreviousValue.GetValue()))
173       Вызывает OutInterpolatingPoints.Add(MakeTuple(TickFrameNumber / TickResolution, Value))
174       Записывает в PreviousValue значение Value
177   Иначе
179     Если (bValidRange)
181       Вызывает OutInterpolatingPoints.Add(MakeTuple(StartFrame / TickResolution, GetKeyValue(Values, StartingIndex)))
184     Объявляет — TOptional<double> PreviousValue;
185     Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
187       Объявляет — double Value = GetKeyValue(Values, KeyIndex);
188       Если (PreviousValue.IsSet() && PreviousValue.GetValue() != Value)
190         Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, PreviousValue.GetValue()))
193       Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, Value))
194       Записывает в PreviousValue значение Value
198     Если (bValidRange)
200       Вызывает OutInterpolatingPoints.Add(MakeTuple(EndFrame / TickResolution, GetKeyValue(Values, EndingIndex - 1)))
```

<a id="sym-1061758"></a>

## FChannelCurveModel::DrawCurve::__anon7976066e0102

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 140 · function

```
FChannelCurveModel::DrawCurve::__anon7976066e0102()
```

Лямбда AST · строки 140–148

```
139 Захват лямбды — [&Times, &StartFrame]
141 Объявляет — const int32 StartingFrameIndex = Algo::LowerBound(Times, StartFrame);
142 Если (Times.IsValidIndex(StartingFrameIndex - 1))
144   Возвращает StartingFrameIndex - 1
147 Возвращает StartingFrameIndex
```

<a id="sym-1061759"></a>

## FChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 207 · function

```
void FChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 207–234

```
209 Объявляет — ChannelType* Channel = ChannelHandle.Get();
210 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
212 Если (Channel && Section)
214   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
216   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
217   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
218   Объявляет — TArrayView<const ChannelValue> Values = ChannelData.GetValues();
220   Объявляет — const FFrameNumber StartFrame = MinTime <= MIN_int32 ? MIN_int32 : (MinTime * TickResolution).CeilToFrame();
221   Объявляет — const FFrameNumber EndFrame = MaxTime >= MAX_int32 ? MAX_int32 : (MaxTime * TickResolution).FloorToFrame();
223   Объявляет — const int32 StartingIndex = Algo::LowerBound(Times, StartFrame);
224   Объявляет — const int32 EndingIndex = Algo::UpperBound(Times, EndFrame);
226   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
228     Если (GetKeyValue(Values, KeyIndex) >= MinValue && GetKeyValue(Values, KeyIndex) <= MaxValue)
230       Вызывает OutKeyHandles.Add(ChannelData.GetHandle(KeyIndex))
```

<a id="sym-1061760"></a>

## FChannelCurveModel::GetAllKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 237 · function

```
void FChannelCurveModel::GetAllKeys(TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 237–252

```
239 Объявляет — ChannelType* Channel = ChannelHandle.Get();
240 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
241 Если (!Channel || !Section)
243   Завершает вызов без значения
246 Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
247 Объявляет — const int32 Num = ChannelData.GetTimes().Num();
248 Цикл — for (int32 KeyIndex = 0; KeyIndex < Num; ++KeyIndex)
250   Вызывает OutKeyHandles.Add(ChannelData.GetHandle(KeyIndex))
```

<a id="sym-1061761"></a>

## FChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 255 · function

```
void FChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 255–259

```
257 Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
258 Записывает в OutDrawInfo.ScreenSize значение FVector2D(10, 10)
```

<a id="sym-1061762"></a>

## FChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 262 · function

```
void FChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 262–285

```
264 Объявляет — ChannelType* Channel = ChannelHandle.Get();
265 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
267 Если (Channel && Section)
269   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
271   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
272   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
273   Объявляет — TArrayView<const ChannelValue> Values = ChannelData.GetValues();
275   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
277     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
278     Если (KeyIndex != INDEX_NONE)
280       Записывает в OutKeyPositions[Index].InputValue значение Times[KeyIndex] / TickResolution
281       Записывает в OutKeyPositions[Index].OutputValue значение GetKeyValue(Values, KeyIndex)
```

<a id="sym-1061763"></a>

## UE::MovieSceneTools::Private::IndexOfKeyAfter

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 290 · function

```
int32 UE::MovieSceneTools::Private::IndexOfKeyAfter(const TConstArrayView<FKeyHandle> & InHandles,const FKeyHandle & InKeyHandle,int32 AfterIndex)
```

AST · строки 290–300

```
292 Цикл — for (int32 LaterIndex = AfterIndex + 1; LaterIndex < InHandles.Num(); ++LaterIndex)
294   Если (InHandles[LaterIndex] == InKeyHandle)
296     Возвращает LaterIndex
299 Возвращает INDEX_NONE
```

<a id="sym-1061764"></a>

## FChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 304 · function

```
void FChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 304–390

```
306 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer Defer;
308 Объявляет — ChannelType* Channel = ChannelHandle.Get();
309 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
310 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
312 Если (Channel && MetaData && Section && !IsReadOnly())
314   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
315   Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
316   Если (Times.IsEmpty())
318     Завершает вызов без значения
321   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
322   Объявляет — FFrameNumber KeyOffset = 0;
325   Если (InKeyPositions.Num() > 0)
327     Объявляет — double Min = TNumericLimits<double>::Max();
328     Объявляет — double Max = TNumericLimits<double>::Lowest();
330     Перебор — for (const FKeyPosition& Value : InKeyPositions)
332       Записывает в Min значение FMath::Min(Min, Value.InputValue)
333       Записывает в Max значение FMath::Max(Max, Value.InputValue)
336     Объявляет — FFrameNumber Offset = MetaData->GetOffsetTime(Section);
337     Объявляет — FFrameNumber MinTime = (Min * TickResolution).RoundToFrame() + Offset;
338     Объявляет — FFrameNumber MaxTime = (Max * TickResolution).RoundToFrame() + Offset;
340     Если (!Section->GetRange().Contains(MinTime))
343       Вызывает Section->ExpandToFrame(MinTime)
344       Обновляет KeyOffset операцией += с MetaData->GetOffsetTime(Section) - Offset
347     Если (Min != Max && !Section->GetRange().Contains(MaxTime))
350       Вызывает Section->ExpandToFrame(MaxTime)
354   Объявляет — const auto ComputeFrameTime = [&InKeyPositions, &TickResolution, &KeyOffset](int32 Index) { return (InKeyPositions[Index].InputValue * TickResolution).RoundToFrame() - KeyOffset; };
358   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
360     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
361     Если (KeyIndex != INDEX_NONE)
363       Объявляет — const FFrameNumber NewTime = ComputeFrameTime(Index);
365       Объявляет — const bool bRemoveDuplicates = ChangeType == EPropertyChangeType::ValueSet;
370       Объявляет — const auto CanRemoveDuplicateHandle = [Index, &InKeys, &ChannelData, &ComputeFrameTime](const FKeyHandle& DuplicateKeyHandle) { const int32 LaterKeyPositionIndex = UE::MovieSceneTools::Private::IndexOfKeyAfter(InKeys, DuplicateKeyHandle, Index); if (LaterKeyPositionIndex != INDEX_NONE) { const int32 InternalIndex = ChannelData.GetIndex(DuplicateKeyHandle); const FFrameNumber& CurrentTime = ChannelData.GetTimes()[InternalIndex]; const FFrameNumber NewTime = ComputeFrameTime(LaterKeyPositionIndex); return CurrentTime != NewTime; } return false; };
383       Записывает в KeyIndex значение ChannelData.MoveKey(KeyIndex, NewTime, bRemoveDuplicates, CanRemoveDuplicateHandle)
384       Вызывает SetKeyValue(KeyIndex, InKeyPositions[Index].OutputValue)
388   Вызывает PostProcessChanges(Channel, Section)
```

<a id="sym-1061765"></a>

## FChannelCurveModel::SetKeyPositions::__anon7976066e0202

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 355 · function

```
FChannelCurveModel::SetKeyPositions::__anon7976066e0202(int32 Index)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [&InKeyPositions, &TickResolution, &KeyOffset]
356 Возвращает (InKeyPositions[Index].InputValue * TickResolution).RoundToFrame() - KeyOffset
```

<a id="sym-1061766"></a>

## FChannelCurveModel::SetKeyPositions::__anon7976066e0302

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 371 · function

```
FChannelCurveModel::SetKeyPositions::__anon7976066e0302(const FKeyHandle& DuplicateKeyHandle)
```

Лямбда AST · строки 371–381

```
370 Захват лямбды — [Index, &InKeys, &ChannelData, &ComputeFrameTime]
372 Объявляет — const int32 LaterKeyPositionIndex = UE::MovieSceneTools::Private::IndexOfKeyAfter(InKeys, DuplicateKeyHandle, Index);
373 Если (LaterKeyPositionIndex != INDEX_NONE)
375   Объявляет — const int32 InternalIndex = ChannelData.GetIndex(DuplicateKeyHandle);
376   Объявляет — const FFrameNumber& CurrentTime = ChannelData.GetTimes()[InternalIndex];
377   Объявляет — const FFrameNumber NewTime = ComputeFrameTime(LaterKeyPositionIndex);
378   Возвращает CurrentTime != NewTime
380 Возвращает false
```

<a id="sym-1061767"></a>

## FChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 393 · function

```
void FChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 393–397

```
395 Вызывает OutCurveAttributes.SetPreExtrapolation(RCCE_None)
396 Вызывает OutCurveAttributes.SetPostExtrapolation(RCCE_None)
```

<a id="sym-1061768"></a>

## FChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 400 · function

```
void FChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 400–421

```
402 Объявляет — ChannelType* Channel = ChannelHandle.Get();
403 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
405 Если (Channel && Section)
407   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
408   Если (Times.Num() == 0)
410     Записывает в MinTime значение 0.f
411     Записывает в MaxTime значение 0.f
413   Иначе
415     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
416     Объявляет — double ToTime = TickResolution.AsInterval();
417     Записывает в MinTime значение static_cast<double>(Times[0].Value) * ToTime
418     Записывает в MaxTime значение static_cast<double>(Times[Times.Num() - 1].Value) * ToTime
```

<a id="sym-1061769"></a>

## FChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 425 · function

```
void FChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 425–456

```
427 Объявляет — ChannelType* Channel = ChannelHandle.Get();
428 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
430 Если (Channel && Section)
432   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
433   Объявляет — TArrayView<const ChannelValue> Values = Channel->GetData().GetValues();
435   Если (Times.Num() == 0)
438     Записывает в MinValue значение MaxValue = Channel->GetDefault().Get(0.f)
440   Иначе
442     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
443     Объявляет — double ToTime = TickResolution.AsInterval();
444     Объявляет — int32 LastKeyIndex = Values.Num() - 1;
445     Записывает в MinValue значение MaxValue = GetKeyValue(Values, 0)
447     Цикл — for (int32 i = 0; i < Values.Num(); i++)
449       Объявляет — double Key = GetKeyValue(Values, i);
451       Записывает в MinValue значение FMath::Min(MinValue, Key)
452       Записывает в MaxValue значение FMath::Max(MaxValue, Key)
```

<a id="sym-1061770"></a>

## FChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 459 · function

```
int32 FChannelCurveModel::GetNumKeys() const
```

AST · строки 459–471

```
461 Объявляет — ChannelType* Channel = ChannelHandle.Get();
463 Если (Channel)
465   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
467   Возвращает Times.Num()
470 Возвращает 0
```

<a id="sym-1061771"></a>

## FChannelCurveModel::GetNeighboringKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 474 · function

```
void FChannelCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 474–496

```
476 Объявляет — ChannelType* Channel = ChannelHandle.Get();
478 Если (Channel)
480   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
482   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeyHandle);
483   Если (KeyIndex != INDEX_NONE)
485     Если (KeyIndex - 1 >= 0)
487       Записывает в OutPreviousKeyHandle значение ChannelData.GetHandle(KeyIndex - 1)
490     Если (KeyIndex + 1 < ChannelData.GetTimes().Num())
492       Записывает в OutNextKeyHandle значение ChannelData.GetHandle(KeyIndex + 1)
```

<a id="sym-1061772"></a>

## FChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 499 · function

```
bool FChannelCurveModel::Evaluate(double Time,double & OutValue) const
```

AST · строки 499–517

```
501 Объявляет — ChannelType* Channel = ChannelHandle.Get();
502 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
504 Если (Channel && Section)
506   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
508   Объявляет — KeyType ThisValue = 0.f;
509   Если (Channel->Evaluate(Time * TickResolution, ThisValue))
511     Записывает в OutValue значение ThisValue
512     Возвращает true
516 Возвращает false
```

<a id="sym-1061773"></a>

## FChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 520 · function

```
void FChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InKeyAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST с фрагментами · строки 520–577

```
522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::AddKeys)
523 Вызывает check(InKeyPositions.Num() == InKeyAttributes.Num() && (!OutKeyHandles || OutKeyHandles->Num() == InKeyPositions.Num()))
525 Объявляет — ChannelType* Channel = ChannelHandle.Get();
526 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
527 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
529 Если (Channel && MetaData && Section && !IsReadOnly())
531   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
532   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
534   Объявляет — TArray<FKeyHandle> NewKeyHandles;
535   Вызывает NewKeyHandles.SetNumUninitialized(InKeyPositions.Num())
537   Объявляет — FFrameNumber MinFrame = TNumericLimits<FFrameNumber>::Max();
538   Объявляет — FFrameNumber MaxFrame = TNumericLimits<FFrameNumber>::Min();
539   Цикл — for (int32 Index = 0; Index < InKeyPositions.Num(); ++Index)
541     Объявляет — FKeyPosition Position = InKeyPositions[Index];
543     Объявляет — FFrameNumber Time = (Position.InputValue * TickResolution).RoundToFrame();
544     Записывает в MinFrame значение FMath::Min(MinFrame, Time)
545     Записывает в MaxFrame значение FMath::Max(MaxFrame, Time)
547     Объявляет — ChannelValue Value = (ChannelValue)(Position.OutputValue);
548     Объявляет — const FKeyHandle NewHandle = [&] { TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::SetKeyAttributes); return ChannelData.UpdateOrAddKey(Time, Value); }();
554     Если (NewHandle != FKeyHandle::Invalid())
556       Записывает в NewKeyHandles[Index] значение NewHandle
558       Если (OutKeyHandles)
560         Записывает в (*OutKeyHandles)[Index] значение NewHandle
565   Если (InKeyPositions.Num() > 0)
567     Объявляет — FFrameNumber Offset = MetaData->GetOffsetTime(Section);
569     Вызывает Section->ExpandToFrame(MinFrame + Offset)
574   Вызывает SetKeyAttributes(NewKeyHandles, InKeyAttributes)
575   Вызывает PostProcessChanges(Channel, Section)
```

<a id="sym-1061774"></a>

## FChannelCurveModel::AddKeys::__anon7976066e0402

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 549 · function

```
FChannelCurveModel::AddKeys::__anon7976066e0402
```

Лямбда AST · строки 549–552

```
548 Захват лямбды — [&]
550 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::SetKeyAttributes)
551 Возвращает ChannelData.UpdateOrAddKey(Time, Value)
```

<a id="sym-1061775"></a>

## FChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 580 · function

```
void FChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST с фрагментами · строки 580–614

```
582 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::RemoveKeys)
584 Объявляет — ChannelType* Channel = ChannelHandle.Get();
585 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
586 Если (Channel && Section && !IsReadOnly())
588   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
589   Объявляет — double CurrentValue = 0.0;
590   Вызывает Evaluate(InCurrentTime, CurrentValue)
595   Цикл — for (int32 Index = InKeys.Num() - 1; Index >= 0; --Index)
597     Объявляет — const FKeyHandle Handle = InKeys[Index];
598     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
599     Если (KeyIndex != INDEX_NONE)
601       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::RemoveKey)
602       Вызывает ChannelData.RemoveKey(KeyIndex)
605   Если (Channel->GetNumKeys() == 0)
607     Операция — using CurveValueType = typename ChannelType::CurveValueType;
608     Объявляет — CurveValueType ValueAsCurveValue = (CurveValueType)(CurrentValue);
609     Вызывает Channel->SetDefault(ValueAsCurveValue)
612   Вызывает PostProcessChanges(Channel, Section)
```

<a id="sym-1061776"></a>

## FChannelCurveModel::ReplaceKeyHandles

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 617 · function

```
void FChannelCurveModel::ReplaceKeyHandles(TConstArrayView<FKeyHandle> InCurrentHandles,TConstArrayView<FKeyHandle> InNewHandles)
```

AST с фрагментами · строки 617–650

```
621 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::ReplaceKeyHandles)
622 Если (!ensure(InCurrentHandles.Num() == InNewHandles.Num()))
624   Завершает вызов без значения
627 Объявляет — ChannelType* Channel = ChannelHandle.Get();
628 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
629 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
631 Если (Channel && MetaData && Section && !IsReadOnly())
633   Объявляет — TMovieSceneChannelData<ChannelValue> ChannelData = Channel->GetData();
634   Цикл — for (int32 Index = 0; Index < InCurrentHandles.Num(); ++Index)
636     Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InCurrentHandles[Index]);
639     Объявляет — const bool bCannotReplace = KeyIndex == INDEX_NONE || ChannelData.GetIndex(InNewHandles[Index]) != INDEX_NONE;
640     Если (bCannotReplace)
642       Переходит к следующей итерации — continue;
645     Вызывает ChannelData.ReplaceKeyHandle(KeyIndex, InNewHandles[Index])
648   Вызывает PostProcessChanges(Channel, Section)
```

<a id="sym-1061777"></a>

## FChannelCurveModel::IsReadOnly

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 653 · function

```
bool FChannelCurveModel::IsReadOnly() const
```

AST · строки 653–662

```
655 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
656 Если (Section)
658   Возвращает Section->IsReadOnly()
661 Возвращает false
```

<a id="sym-1061778"></a>

## FChannelCurveModel::FixupCurve

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 665 · function

```
void FChannelCurveModel::FixupCurve()
```

AST · строки 665–673

```
667 Если (UMovieSceneSection* Section = WeakSection.Get())
669   Объявляет — FMovieSceneChannelProxy* NewChannelProxy = &Section->GetChannelProxy();
670   Записывает в ChannelHandle значение NewChannelProxy->CopyHandle(ChannelHandle)
671   Записывает в OnDestroyHandle значение NewChannelProxy->OnDestroy.AddRaw(this, &FChannelCurveModel<ChannelType, ChannelValue, KeyType>::FixupCurve)
```

<a id="sym-1061779"></a>

## FChannelCurveModel::GetCurveColorObjectAndName

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 677 · function

```
void FChannelCurveModel::GetCurveColorObjectAndName(UObject ** OutObject,FString & OutName) const
```

AST · строки 677–707

```
679 Если (UMovieSceneSection* Section = WeakSection.Get())
681   Записывает в *OutObject значение Section->GetImplicitObjectOwner()
683   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
684   Объявляет — const bool bHasMetaData = MetaData && !MetaData->Group.IsEmpty() && !MetaData->DisplayText.IsEmpty();
685   Если (bHasMetaData)
687     Записывает в OutName значение FString::Printf(TEXT("%s.%s"), *MetaData->Group.ToString(), *MetaData->DisplayText.ToString())
689   Иначе
689     Если (!GetIntentionName().IsEmpty())
691       Записывает в OutName значение GetIntentionName()
693     Иначе
693       Если (UMovieSceneNameableTrack* NamedTrack = Section->GetTypedOuter<UMovieSceneNameableTrack>())
695         Записывает в OutName значение NamedTrack->GetDisplayName().ToString()
697       Иначе
699         Записывает в OutName значение FString()
702 Иначе
705   Вызывает FCurveModel::GetCurveColorObjectAndName(OutObject, OutName)
```

<a id="sym-1061780"></a>

## FChannelCurveModel::PostProcessChanges

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 710 · function

```
void FChannelCurveModel::PostProcessChanges(TNotNull<ChannelType * > Channel,TNotNull<UMovieSceneSection * > Section)
```

AST с фрагментами · строки 710–728

```
712 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChannelCurveModel::PostProcessChanges)
713 Вызывает LastSignature.Invalidate()
716 Вызывает Channel->PostEditChange()
719 Вызывает Section->MarkAsChanged()
720 Вызывает Section->MarkPackageDirty()
721 Если (UMovieSceneSignedObject* SignedOwner = Cast<UMovieSceneSignedObject>(WeakOwningObject.Get()))
723   Вызывает SignedOwner->MarkAsChanged()
724   Вызывает SignedOwner->MarkPackageDirty()
727 Вызывает InvokePostChannelChangedEvents(Section)
```

<a id="sym-1061781"></a>

## FChannelCurveModel::InvokePostChannelChangedEvents

Source/Editor/MovieSceneTools/Private/Channels/ChannelCurveModel.cpp, строка 731 · function

```
void FChannelCurveModel::InvokePostChannelChangedEvents(TNotNull<UMovieSceneSection * > Section)
```

AST · строки 731–750

```
736 Объявляет — const bool bIsDeferringCallbacks = IsInChangeScope();
737 Если (bIsDeferringCallbacks)
739   Завершает вызов без значения
742 Если (WeakSequencer.IsValid())
744   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
745   Объявляет — TArray<FFrameNumber> Frames;
746   Вызывает WeakSequencer.Pin()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, Section)
749 Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1061782"></a>

## FConstraintChannelCurveModel::FConstraintChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 41 · function

```
FConstraintChannelCurveModel::FConstraintChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneConstraintChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 41–58

```
43 Объявляет — using namespace UE::Sequencer;
45 Объявляет — FMovieSceneChannelProxy* NewChannelProxy = &OwningSection->GetChannelProxy();
46 Записывает в ChannelHandle значение NewChannelProxy->MakeHandle<FMovieSceneConstraintChannel>(InChannel.GetChannelIndex())
47 Если (FMovieSceneChannelProxy* ChannelProxy = InChannel.GetChannelProxy())
49   Записывает в OnDestroyHandle значение NewChannelProxy->OnDestroy.AddRaw(this, &FConstraintChannelCurveModel::FixupCurve)
52 Записывает в WeakSection значение OwningSection
53 Записывает в LastSignature значение OwningSection->GetSignature()
54 Записывает в WeakSequencer значение InWeakSequencer
55 Записывает в SupportedViews значение ViewID
56 Записывает в Constraint значение nullptr
57 Записывает в Color значение STrackAreaView::BlendDefaultTrackColor(OwningSection->GetTypedOuter<UMovieSceneTrack>()->GetColorTint())
```

<a id="sym-1061783"></a>

## FConstraintChannelCurveModel::GetOwningObject

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 60 · function

```
UObject * FConstraintChannelCurveModel::GetOwningObject() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает WeakSection.Get()
```

<a id="sym-1061784"></a>

## FConstraintChannelCurveModel::HasChangedAndResetTest

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 65 · function

```
bool FConstraintChannelCurveModel::HasChangedAndResetTest()
```

AST · строки 65–77

```
67 Если (const UMovieSceneSection* Section = WeakSection.Get())
69   Если (Section->GetSignature() != LastSignature)
71     Записывает в LastSignature значение Section->GetSignature()
72     Возвращает true
74   Возвращает false
76 Возвращает true
```

<a id="sym-1061785"></a>

## FConstraintChannelCurveModel::~FConstraintChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 79 · function

```
FConstraintChannelCurveModel::~FConstraintChannelCurveModel()
```

AST · строки 79–85

```
81 Если (FMovieSceneChannelProxy* ChannelProxy = ChannelHandle.GetChannelProxy())
83   Вызывает ChannelProxy->OnDestroy.Remove(OnDestroyHandle)
```

<a id="sym-1061786"></a>

## FConstraintChannelCurveModel::FixupCurve

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 87 · function

```
void FConstraintChannelCurveModel::FixupCurve()
```

AST · строки 87–95

```
89 Если (const UMovieSceneSection* Section = WeakSection.Get())
91   Объявляет — FMovieSceneChannelProxy* NewChannelProxy = &Section->GetChannelProxy();
92   Записывает в ChannelHandle значение NewChannelProxy->MakeHandle<FMovieSceneConstraintChannel>(ChannelHandle.GetChannelIndex())
93   Записывает в OnDestroyHandle значение NewChannelProxy->OnDestroy.AddRaw(this, &FConstraintChannelCurveModel::FixupCurve)
```

<a id="sym-1061787"></a>

## FConstraintChannelCurveModel::FindRanges

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 97 · function

```
TArray<FKeyBarCurveModel::FBarRange> FConstraintChannelCurveModel::FindRanges()
```

AST · строки 97–103

```
99 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
100 Объявляет — const UMovieSceneSection* Section = WeakSection.Get();
101 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Ranges = FConstraintChannelEditor::GetBarRanges(Channel, Section);
102 Возвращает Ranges
```

<a id="sym-1061788"></a>

## FConstraintChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 105 · function

```
const void * FConstraintChannelCurveModel::GetCurve() const
```

Возвращает результат GetChannel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает GetChannel()
```

<a id="sym-1061789"></a>

## FConstraintChannelCurveModel::GetChannel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 110 · function

```
FMovieSceneConstraintChannel * FConstraintChannelCurveModel::GetChannel() const
```

Возвращает результат ChannelHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает ChannelHandle.Get()
```

<a id="sym-1061790"></a>

## FConstraintChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 115 · function

```
void FConstraintChannelCurveModel::Modify()
```

AST · строки 115–121

```
117 Если (UMovieSceneSection* Section = WeakSection.Get())
119   Вызывает Section->Modify()
```

<a id="sym-1061791"></a>

## FConstraintChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 123 · function

```
void FConstraintChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InKeyAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 123–154

```
125 Вызывает check(InKeyPositions.Num() == InKeyAttributes.Num() && (!OutKeyHandles || OutKeyHandles->Num() == InKeyPositions.Num()))
127 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
128 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
129 Если (Channel && Section)
131   Вызывает Section->Modify()
132   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
133   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
135   Цикл — for (int32 Index = 0; Index < InKeyPositions.Num(); ++Index)
137     Объявляет — FKeyPosition Position = InKeyPositions[Index];
138     Объявляет — FKeyAttributes Attributes = InKeyAttributes[Index];
140     Объявляет — FFrameNumber Time = (Position.InputValue * TickResolution).RoundToFrame();
141     Вызывает Section->ExpandToFrame(Time)
143     Объявляет — bool Value = false;
144     Объявляет — FKeyHandle NewHandle = ChannelData.UpdateOrAddKey(Time, Value);
145     Если (NewHandle != FKeyHandle::Invalid())
147       Если (OutKeyHandles)
149         Записывает в (*OutKeyHandles)[Index] значение NewHandle
```

<a id="sym-1061792"></a>

## FConstraintChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 156 · function

```
bool FConstraintChannelCurveModel::Evaluate(double Time,double & OutValue) const
```

AST · строки 156–161

```
159 Записывает в OutValue значение 0.0
160 Возвращает false
```

<a id="sym-1061793"></a>

## FConstraintChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 163 · function

```
void FConstraintChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 163–182

```
165 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
166 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
167 Если (Channel && Section)
169   Вызывает Section->Modify()
171   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
173   Перебор — for (FKeyHandle Handle : InKeys)
175     Объявляет — int32 KeyIndex = ChannelData.GetIndex(Handle);
176     Если (KeyIndex != INDEX_NONE)
178       Вызывает ChannelData.RemoveKey(KeyIndex)
```

<a id="sym-1061794"></a>

## FConstraintChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 184 · function

```
void FConstraintChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 184–187

```
185 Пустое тело функции.
```

<a id="sym-1061795"></a>

## FConstraintChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 189 · function

```
void FConstraintChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 189–213

```
191 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
192 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
194 Если (Channel && Section)
196   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
198   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
199   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
201   Объявляет — const FFrameNumber StartFrame = MinTime <= MIN_int32 ? MIN_int32 : (MinTime * TickResolution).CeilToFrame();
202   Объявляет — const FFrameNumber EndFrame = MaxTime >= MAX_int32 ? MAX_int32 : (MaxTime * TickResolution).FloorToFrame();
204   Объявляет — const int32 StartingIndex = Algo::LowerBound(Times, StartFrame);
205   Объявляет — const int32 EndingIndex = Algo::UpperBound(Times, EndFrame);
207   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
210     Вызывает OutKeyHandles.Add(ChannelData.GetHandle(KeyIndex))
```

<a id="sym-1061796"></a>

## FConstraintChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 216 · function

```
void FConstraintChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 216–221

```
218 Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("FilledBorder")
220 Записывает в OutDrawInfo.ScreenSize значение FVector2D(10, 24)
```

<a id="sym-1061797"></a>

## FConstraintChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 223 · function

```
void FConstraintChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 223–246

```
225 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
226 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
228 Если (Channel && Section)
230   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
232   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
233   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
235   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
237     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
238     Если (KeyIndex != INDEX_NONE)
240       Записывает в OutKeyPositions[Index].InputValue значение Times[KeyIndex] / TickResolution
242       Записывает в OutKeyPositions[Index].OutputValue значение 0.0
```

<a id="sym-1061798"></a>

## FConstraintChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 248 · function

```
void FConstraintChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 248–273

```
250 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
251 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
253 Если (Channel && Section)
255   Вызывает Section->Modify()
257   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
259   Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
260   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
262     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
263     Если (KeyIndex != INDEX_NONE)
265       Объявляет — FFrameNumber NewTime = (InKeyPositions[Index].InputValue * TickResolution).FloorToFrame();
267       Объявляет — const bool bRemoveDuplicates = ChangeType == EPropertyChangeType::ValueSet;
268       Записывает в KeyIndex значение ChannelData.MoveKey(KeyIndex, NewTime, bRemoveDuplicates)
269       Вызывает Section->ExpandToFrame(NewTime)
```

<a id="sym-1061799"></a>

## FConstraintChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 275 · function

```
void FConstraintChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 275–277

```
276 Пустое тело функции.
```

<a id="sym-1061800"></a>

## FConstraintChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 279 · function

```
void FConstraintChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-1061801"></a>

## FConstraintChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 283 · function

```
void FConstraintChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 283–288

```
286 Вызывает OutCurveAttributes.SetPreExtrapolation(RCCE_None)
287 Вызывает OutCurveAttributes.SetPostExtrapolation(RCCE_None)
```

<a id="sym-1061802"></a>

## FConstraintChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 290 · function

```
void FConstraintChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 290–292

```
291 Пустое тело функции.
```

<a id="sym-1061803"></a>

## FConstraintChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 294 · function

```
void FConstraintChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 294–296

```
295 Пустое тело функции.
```

<a id="sym-1061804"></a>

## FConstraintChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 298 · function

```
void FConstraintChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 298–319

```
300 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
301 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
303 Если (Channel && Section)
305   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
306   Если (Times.Num() == 0)
308     Записывает в MinTime значение 0.f
309     Записывает в MaxTime значение 0.f
311   Иначе
313     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
314     Объявляет — double ToTime = TickResolution.AsInterval();
315     Записывает в MinTime значение static_cast<double> (Times[0].Value) * ToTime
316     Записывает в MaxTime значение static_cast<double>(Times[Times.Num() - 1].Value) * ToTime
```

<a id="sym-1061805"></a>

## FConstraintChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 321 · function

```
void FConstraintChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 321–325

```
324 Записывает в MinValue значение MaxValue = 0.0
```

<a id="sym-1061806"></a>

## FConstraintChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 327 · function

```
int32 FConstraintChannelCurveModel::GetNumKeys() const
```

AST · строки 327–337

```
329 Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
331 Если (Channel)
333   Возвращает Channel->GetData().GetTimes().Num()
336 Возвращает 0
```

<a id="sym-1061807"></a>

## FConstraintChannelCurveModel::BuildContextMenu

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelCurveModel.cpp, строка 339 · function

```
void FConstraintChannelCurveModel::BuildContextMenu(const FCurveEditor & CurveEditor,FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint)
```

AST · строки 339–366

```
341 Если (IsReadOnly())
343   Завершает вызов без значения
345 Если (ClickedPoint.IsSet())
347   Вызывает MenuBuilder.BeginSection("SpaceContextMenuSection", NSLOCTEXT("CurveEditor", "Constraint", "Constraint"))
349   Объявляет — FMovieSceneConstraintChannel* Channel = GetChannel();
350   Объявляет — const FKeyHandle KeyHandle = ClickedPoint.GetValue().KeyHandle;
351   Если (Channel && KeyHandle != FKeyHandle::Invalid())
353     Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->GetData();
354     Объявляет — int32 KeyIndex = ChannelData.GetIndex(KeyHandle);
355     Объявляет — TArrayView<const bool> Values = ChannelData.GetValues();
356     Если (KeyIndex >= 0 && KeyIndex < Values.Num())
364   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1061808"></a>

## __anonb7025ec40111::GetRange

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 53 · function

```
IndexRange __anonb7025ec40111::GetRange(const TArrayView<const bool> & Values,const int32 Offset)
```

AST · строки 53–86

```
55 Объявляет — IndexRange Range;
56 Записывает в Range значение Range.Empty()
58 Объявляет — int32 FirstActive = INDEX_NONE;
59 Цикл — for (int32 Index = Offset; Index < Values.Num(); ++Index)
61   Если (Values[Index])
63     Записывает в FirstActive значение Index
64     Выходит из ближайшего цикла или switch — break;
68 Если (FirstActive == INDEX_NONE)
70   Возвращает Range
73 Вызывает Range.SetLowerBound(TRangeBound<int32>(FirstActive))
74 Вызывает Range.SetUpperBound(TRangeBound<int32>(FirstActive))
76 Цикл — for (int32 NextInactive = FirstActive+1; NextInactive < Values.Num(); ++NextInactive)
78   Если (Values[NextInactive] == false)
80     Вызывает Range.SetUpperBound(TRangeBound<int32>(NextInactive))
81     Возвращает Range
85 Возвращает Range
```

<a id="sym-1061809"></a>

## __anonb7025ec40111::GetIndexRanges

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 88 · function

```
TArray<IndexRange> __anonb7025ec40111::GetIndexRanges(const FMovieSceneConstraintChannel * Channel)
```

AST · строки 88–145

```
90 Объявляет — TArray<IndexRange> Ranges;
92 Объявляет — const TMovieSceneChannelData<const bool> ChannelData = Channel->GetData();
93 Объявляет — const TArrayView<const bool> Values = ChannelData.GetValues();
95 Объявляет — const bool bIsActiveByDefault = Channel->GetDefault() && *Channel->GetDefault();
96 Если (Values.Num() == 0 && bIsActiveByDefault)
98   Вызывает Ranges.Emplace(INDEX_NONE)
99   Возвращает Ranges
102 Если (Values.Num() == 1)
104   Если (Values[0] == true)
106     Вызывает Ranges.Emplace(0)
108   Иначе
110     Если (bIsActiveByDefault)
112       Вызывает Ranges.Emplace(INDEX_NONE, 0)
115   Возвращает Ranges
118 Объявляет — int32 Offset = 0;
120 Если (bIsActiveByDefault)
122   Объявляет — const int32 FirstInactive = Values.Find(false);
123   Если (FirstInactive != INDEX_NONE)
125     Вызывает Ranges.Emplace(INDEX_NONE, FirstInactive)
126     Записывает в Offset значение FirstInactive+1
130 Цикл с условием — while (Values.IsValidIndex(Offset))
132   Объявляет — TRange<int32> Range = GetRange(Values, Offset);
133   Если (!Range.IsEmpty())
135     Записывает в Offset значение Range.GetUpperBoundValue()+1
136     Вызывает Ranges.Emplace(MoveTemp(Range))
138   Иначе
140     Записывает в Offset значение INDEX_NONE
144 Возвращает Ranges
```

<a id="sym-1061810"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 148 · function

```
void DrawKeys(FMovieSceneConstraintChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 148–170

```
154 Если (!InOwner)
156   Завершает вызов без значения
159 Объявляет — static const FName SquareKeyBrushName("Sequencer.KeySquare");
160 Объявляет — static const FName FilledBorderBrushName("FilledBorder");
162 Объявляет — static FKeyDrawParams Params;
163 Записывает в Params.FillBrush значение FAppStyle::GetBrush(FilledBorderBrushName)
164 Записывает в Params.BorderBrush значение FAppStyle::GetBrush(SquareKeyBrushName)
166 Перебор — for (FKeyDrawParams& Param : OutKeyDrawParams)
168   Записывает в Param значение Params
```

<a id="sym-1061811"></a>

## __anonb7025ec40211::FConstraintChannelLabelBuilder::FConstraintChannelLabelBuilder

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 178 · function

```
__anonb7025ec40211::FConstraintChannelLabelBuilder::FConstraintChannelLabelBuilder(const UMovieSceneSection * InOwner,const FMovieSceneConstraintChannel * InChannel)
```

AST · строки 178–183

```
179 Инициализирует — : Owner(InOwner) , Channel(InChannel)
182 Вызывает ConstructLabel()
```

<a id="sym-1061812"></a>

## __anonb7025ec40211::FConstraintChannelLabelBuilder::ConstructLabel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 189 · function

```
void __anonb7025ec40211::FConstraintChannelLabelBuilder::ConstructLabel()
```

AST · строки 189–222

```
191 Если (!Channel || !Owner)
193   Завершает вызов без значения
197 Объявляет — const FString ExtraLabel = Channel->ExtraLabel ? Channel->ExtraLabel() : FString();
198 Если (!ExtraLabel.IsEmpty())
200   Записывает в Label значение FText::FromString(ExtraLabel)
201   Записывает в bValid значение true
202   Завершает вызов без значения
206 Объявляет — const FMovieSceneChannelProxy& Proxy = Owner->GetChannelProxy();
207 Объявляет — const TArrayView<FMovieSceneConstraintChannel*> ConstraintChannels = Proxy.GetChannels<FMovieSceneConstraintChannel>();
208 Объявляет — const TArrayView<const FMovieSceneChannelMetaData> MetaData = Proxy.GetMetaData<FMovieSceneConstraintChannel>();
210 Объявляет — const int32 ChannelIndex = ConstraintChannels.IndexOfByKey(Channel);
211 Если (!ConstraintChannels.IsValidIndex(ChannelIndex) || !MetaData.IsValidIndex(ChannelIndex))
213   Завершает вызов без значения
216 Объявляет — const FName& ConstraintName = MetaData[ChannelIndex].Name;
217 Если (ConstraintName != NAME_None)
219   Записывает в Label значение FText::FromName(ConstraintName)
220   Записывает в bValid значение true
```

<a id="sym-1061813"></a>

## FConstraintChannelEditor::GetBarRanges

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 230 · function

```
TArray<FKeyBarCurveModel::FBarRange> FConstraintChannelEditor::GetBarRanges(FMovieSceneConstraintChannel * Channel,const UMovieSceneSection * Owner)
```

AST · строки 230–290

```
234 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Ranges;
236 Объявляет — TArray<IndexRange> IndexRanges = GetIndexRanges(Channel);
237 Если (IndexRanges.IsEmpty())
239   Возвращает Ranges
242 Объявляет — const FConstraintChannelLabelBuilder LabelBuilder(Owner, Channel);
243 Объявляет — auto AddNewRange = [&Ranges, LabelStr = LabelBuilder.Label.ToString()]() -> FKeyBarCurveModel::FBarRange& { FKeyBarCurveModel::FBarRange& BarRange = Ranges.Emplace_GetRef(); BarRange.Name = FName(*LabelStr); BarRange.Color = FLinearColor(.2f, .5f, .1f); static FLinearColor ZebraTint = FLinearColor::White.CopyWithNewOpacity(0.01f); BarRange.Color = BarRange.Color * (1.f - ZebraTint.A) + ZebraTint * ZebraTint.A; return BarRange; };
256 Если (IndexRanges[0].HasLowerBound() && IndexRanges[0].GetLowerBoundValue() == INDEX_NONE && IndexRanges[0].HasUpperBound() && IndexRanges[0].GetUpperBoundValue() == INDEX_NONE)
259   Объявляет — FKeyBarCurveModel::FBarRange& BarRange = AddNewRange();
260   Записывает в BarRange.bRangeIsInfinite значение true
262 Иначе
264   Объявляет — FFrameRate TickResolution = Owner->GetTypedOuter<UMovieScene>()->GetTickResolution();
267   Объявляет — const TMovieSceneChannelData<const bool> ChannelData = Channel->GetData();
268   Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
269   Перебор — for (const IndexRange& ActiveRange : IndexRanges)
271     Объявляет — FKeyBarCurveModel::FBarRange& BarRange = AddNewRange();
273     Если (ActiveRange.HasLowerBound() && ActiveRange.GetLowerBoundValue() > INDEX_NONE)
275       Объявляет — double LowerValue = Times[ActiveRange.GetLowerBoundValue()] / TickResolution;
276       Вызывает BarRange.Range.SetLowerBound(TRangeBound<double>(LowerValue))
279     Если (ActiveRange.HasUpperBound() && ActiveRange.GetUpperBoundValue() > INDEX_NONE)
281       Объявляет — double UpperValue = Times[ActiveRange.GetUpperBoundValue()] / TickResolution;
282       Вызывает BarRange.Range.SetUpperBound(TRangeBound<double>(UpperValue))
285     Записывает в BarRange.bRangeIsInfinite значение false
289 Возвращает Ranges
```

<a id="sym-1061814"></a>

## FConstraintChannelEditor::GetBarRanges::__anonb7025ec40302

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 244 · function

```
FKeyBarCurveModel::FBarRange & FConstraintChannelEditor::GetBarRanges::__anonb7025ec40302()
```

Лямбда AST · строки 244–253

```
243 Захват лямбды — [&Ranges, LabelStr = LabelBuilder.Label.ToString()]
245 Объявляет — FKeyBarCurveModel::FBarRange& BarRange = Ranges.Emplace_GetRef();
247 Записывает в BarRange.Name значение FName(*LabelStr)
248 Записывает в BarRange.Color значение FLinearColor(.2f, .5f, .1f)
249 Объявляет — static FLinearColor ZebraTint = FLinearColor::White.CopyWithNewOpacity(0.01f);
250 Записывает в BarRange.Color значение BarRange.Color * (1.f - ZebraTint.A) + ZebraTint * ZebraTint.A
252 Возвращает BarRange
```

<a id="sym-1061815"></a>

## DrawExtra

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 292 · function

```
int32 DrawExtra(FMovieSceneConstraintChannel * Channel,const UMovieSceneSection * Owner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId)
```

AST · строки 292–385

```
298 Если (!Owner || !Channel)
300   Возвращает LayerId
302 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Ranges = FConstraintChannelEditor::GetBarRanges(Channel,Owner);
304 Если (Ranges.IsEmpty())
306   Возвращает LayerId
310 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
311 Объявляет — static constexpr ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
313 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
314 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
316 Объявляет — const FVector2D LocalSize = PaintArgs.Geometry.GetLocalSize();
317 Объявляет — static constexpr float LaneTop = 0;
319 Объявляет — const double InputMin = PaintArgs.TimeToPixel.PixelToSeconds(0.f);
320 Объявляет — const double InputMax = PaintArgs.TimeToPixel.PixelToSeconds(LocalSize.X);
323 Объявляет — const FConstraintChannelLabelBuilder LabelBuilder(Owner, Channel);
324 Объявляет — const FText& Label = LabelBuilder.Label;
325 Объявляет — const FVector2D TextSize = LabelBuilder.bValid ? FontMeasure->Measure(Label, FontInfo) : FVector2D::ZeroVector;
326 Объявляет — static constexpr double LabelPixelOffset = 10.0;
328 Цикл — for (int32 Index = 0; Index < Ranges.Num(); ++Index)
330   Объявляет — const FKeyBarCurveModel::FBarRange& Range = Ranges[Index];
333   Объявляет — double LowerSeconds = InputMin;
334   Объявляет — double UpperSeconds = InputMax;
336   Если (Range.Range.HasLowerBound())
338     Записывает в LowerSeconds значение Range.Range.GetLowerBoundValue()
341   Если (Range.Range.HasUpperBound())
343     Записывает в UpperSeconds значение Range.Range.GetUpperBoundValue()
344     Если (Range.Range.HasLowerBound() && UpperSeconds == Range.Range.GetLowerBoundValue())
346       Записывает в UpperSeconds значение InputMax
350   Объявляет — const double BoxStart = PaintArgs.TimeToPixel.SecondsToPixel(LowerSeconds);
351   Объявляет — const double BoxEnd = PaintArgs.TimeToPixel.SecondsToPixel(UpperSeconds);
352   Объявляет — const double BoxSize = BoxEnd - BoxStart;
354   Объявляет — const FVector2D Size = FVector2D(BoxSize, LocalSize.Y);
355   Объявляет — const FVector2D Translation = FVector2D(BoxStart, LaneTop);
356   Объявляет — const FPaintGeometry BoxGeometry = PaintArgs.Geometry.ToPaintGeometry(Size, FSlateLayoutTransform(Translation));
358   Вызывает FSlateDrawElement::MakeBox(PaintArgs.DrawElements, LayerId, BoxGeometry, WhiteBrush, DrawEffects, Range.Color)
361   Если (LabelBuilder.bValid)
363     Объявляет — const double LabelPos = BoxStart + LabelPixelOffset;
364     Объявляет — const FVector2D Position(LabelPos, LaneTop + (LocalSize.Y - TextSize.Y) * .5f);
365     Объявляет — const FPaintGeometry LabelGeometry = PaintArgs.Geometry.ToPaintGeometry(FSlateLayoutTransform(Position));
367     Объявляет — const double LabelMaxSize = BoxSize-LabelPixelOffset;
368     Если (TextSize.X < LabelMaxSize)
370       Вызывает FSlateDrawElement::MakeText(PaintArgs.DrawElements, LayerId, LabelGeometry, Label, FontInfo)
372     Иначе
375       Объявляет — const int32 End = FontMeasure->FindLastWholeCharacterIndexBeforeOffset(Label, FontInfo, FMath::RoundToInt(LabelMaxSize));
376       Если (End >= 0)
378         Вызывает FSlateDrawElement::MakeText(PaintArgs.DrawElements, LayerId, LabelGeometry, Label.ToString(), 0, End, FontInfo)
384 Возвращает LayerId + 1
```

<a id="sym-1061816"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 387 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneConstraintChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,ISequencer & Sequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–396

```
395 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1061817"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 398 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneConstraintChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<bool> & EditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–408

```
407 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1061818"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 410 · function

```
bool CanCreateKeyEditor(const FMovieSceneConstraintChannel * InChannel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 410–413

```
412 Возвращает false
```

<a id="sym-1061819"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 415 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneConstraintChannel> & InChannel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 415–418

```
417 Возвращает SNullWidget::NullWidget
```

<a id="sym-1061820"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.cpp, строка 420 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneConstraintChannel> & ChannelHandle,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 420–431

```
422 Если (FMovieSceneConstraintChannel* Channel = ChannelHandle.Get())
424   Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
425   Если (Settings && Settings->GetShowBars())
427     Возвращает MakeUnique<FConstraintChannelCurveModel>(ChannelHandle, Params.OwningSection, Params.Sequencer)
430 Возвращает nullptr
```

<a id="sym-1061821"></a>

## FConstraintChannelEditor::GetBarRanges

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 29 · prototype

```
TArray<FKeyBarCurveModel::FBarRange> FConstraintChannelEditor::GetBarRanges(FMovieSceneConstraintChannel * Channel,const UMovieSceneSection * Owner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061813)

<a id="sym-1061822"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 33 · prototype

```
void DrawKeys(FMovieSceneConstraintChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061810)

Комментарий исходника

```
Key drawing overrides
```

<a id="sym-1061823"></a>

## DrawExtra

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 39 · prototype

```
int32 DrawExtra(FMovieSceneConstraintChannel * Channel,const UMovieSceneSection * Owner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061815)

<a id="sym-1061824"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 46 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneConstraintChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,ISequencer & Sequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061816)

Комментарий исходника

```
Overrides for adding or updating a key for non-standard channels
```

<a id="sym-1061825"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 54 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneConstraintChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<bool> & EditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061817)

<a id="sym-1061826"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 64 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneConstraintChannel * InChannel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061818)

Комментарий исходника

```
Key editor overrides
```

<a id="sym-1061827"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 66 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneConstraintChannel> & InChannel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061819)

<a id="sym-1061828"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 71 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneConstraintChannel> & Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1061829"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Private/Channels/ConstraintChannelEditor.h, строка 72 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneConstraintChannel> & Channel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061820)

<a id="sym-1061830"></a>

## UE::MovieSceneTools::CurveHelpers::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/CurveModelHelpers.h, строка 15 · function

```
bool UE::MovieSceneTools::CurveHelpers::Evaluate(double InTime,double & OutValue,const ChannelType & Channel,const TWeakObjectPtr<UMovieSceneSection> WeakSection)
```

AST · строки 15–33

```
19 Если (UMovieSceneSection* Section = WeakSection.Get())
21   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
23   Операция — using KeyType = typename ChannelType::CurveValueType;
24   Объявляет — KeyType ThisValue = static_cast<KeyType>(0.0);
25   Если (Channel.Evaluate(InTime * TickResolution, ThisValue))
27     Записывает в OutValue значение ThisValue
28     Возвращает true
32 Возвращает false
```

<a id="sym-1061831"></a>

## FDoubleChannelBufferedCurveModel::FDoubleChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 44 · function

```
FDoubleChannelBufferedCurveModel::FDoubleChannelBufferedCurveModel(const FMovieSceneDoubleChannel * InMovieSceneDoubleChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 44–49

```
46 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InMovieSceneDoubleChannel) , WeakSection(InWeakSection)
49 Пустое тело функции.
```

<a id="sym-1061832"></a>

## FDoubleChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 51 · function

```
void FDoubleChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 51–66

```
53 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
55 Если (Section && Section->GetTypedOuter<UMovieScene>())
57   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
59   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
60   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
61   Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerInput());
62   Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerOutput());
64   Вызывает Channel.PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, TickResolution, OutInterpolatingPoints)
```

<a id="sym-1061833"></a>

## FDoubleChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 68 · function

```
bool FDoubleChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061834"></a>

## FDoubleChannelCurveModel::FDoubleChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 78 · function

```
FDoubleChannelCurveModel::FDoubleChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 78–81

```
79 Инициализирует — : FBezierChannelCurveModel<FMovieSceneDoubleChannel, FMovieSceneDoubleValue, double>(InChannel, OwningSection, InWeakSequencer)
80 Пустое тело функции.
```

<a id="sym-1061835"></a>

## FDoubleChannelCurveModel::FDoubleChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 83 · function

```
FDoubleChannelCurveModel::FDoubleChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannel,UMovieSceneSection * OwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 83–86

```
84 Инициализирует — : FBezierChannelCurveModel<FMovieSceneDoubleChannel, FMovieSceneDoubleValue, double>(InChannel, OwningSection, InOwningObject, InWeakSequencer)
85 Пустое тело функции.
```

<a id="sym-1061836"></a>

## FDoubleChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 88 · function

```
void FDoubleChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 88–113

```
90 Объявляет — FMovieSceneDoubleChannel* Channel = GetChannelHandle().Get();
91 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
93 Если (Channel && Section)
95   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
96   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
98   Если (Times.Num() > 0)
100     Объявляет — UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel->ComputeExtents(Times[0].Value, Times.Last().Value);
102     Записывает в MinValue значение Extents.MinValue
103     Записывает в MaxValue значение Extents.MaxValue
105   Иначе
107     Объявляет — UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel->ComputeExtents(0, 1);
109     Записывает в MinValue значение Extents.MinValue
110     Записывает в MaxValue значение Extents.MaxValue
```

<a id="sym-1061837"></a>

## UE::MovieSceneTools::LexToString

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 117 · function

```
FString UE::MovieSceneTools::LexToString(TArrayView<const FFrameNumber> Times)
```

AST · строки 117–123

```
119 Возвращает FString::JoinBy(Times, TEXT(", "), [](const FFrameNumber& FrameNumber) { return LexToString (FrameNumber); })
```

<a id="sym-1061838"></a>

## UE::MovieSceneTools::LexToString::__anonf21036090102

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 120 · function

```
UE::MovieSceneTools::LexToString::__anonf21036090102(const FFrameNumber& FrameNumber)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает LexToString (FrameNumber)
```

<a id="sym-1061839"></a>

## FDoubleChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 126 · function

```
void FDoubleChannelCurveModel::GetValueRange(double InMinTime,double InMaxTime,double & MinValue,double & MaxValue) const
```

AST · строки 126–151

```
128 Объявляет — FMovieSceneDoubleChannel* Channel = GetChannelHandle().Get();
129 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
131 Если (Channel && Section)
133   Объявляет — const TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
135   Объявляет — const FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
136   Объявляет — const FFrameTime StartTime = InMinTime * TickResolution;
137   Объявляет — const FFrameTime EndTime = InMaxTime * TickResolution;
140   Объявляет — using namespace UE::MovieSceneTools;
141   Вызывает UE_CLOGF(StartTime > EndTime, LogMovieScene, Warning, "StartTime > EndTime: InMinTime: %f, InMaxTime: %f, TickResolution: %ls, StartTime (%ls), EndTime (%ls): Array is %ls", InMinTime, InMaxTime, *TickResolution.ToPrettyText().ToString(), *LexToString(StartTime), *LexToString(EndTime), *LexToString(Times) )
145   Объявляет — UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel->ComputeExtents(StartTime, EndTime);
148   Записывает в MinValue значение Extents.MinValue
149   Записывает в MaxValue значение Extents.MaxValue
```

<a id="sym-1061840"></a>

## FDoubleChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 153 · function

```
void FDoubleChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 153–162

```
155 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
157   Объявляет — UDoubleChannelKeyProxy* NewProxy = NewObject<UDoubleChannelKeyProxy>(GetTransientPackage(), NAME_None);
159   Вызывает NewProxy->Initialize(InKeyHandles[Index], GetChannelHandle(), this->GetOwningObjectOrOuter<UMovieSceneSignedObject>())
160   Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1061841"></a>

## FDoubleChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelCurveModel.cpp, строка 164 · function

```
TUniquePtr<IBufferedCurveModel> FDoubleChannelCurveModel::CreateBufferedCurveCopy() const
```

AST · строки 164–188

```
166 Объявляет — FMovieSceneDoubleChannel* Channel = GetChannelHandle().Get();
167 Если (Channel)
169   Объявляет — TArray<FKeyHandle> TargetKeyHandles;
170   Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel->GetData();
172   Объявляет — TRange<FFrameNumber> TotalRange = ChannelData.GetTotalRange();
173   Вызывает ChannelData.GetKeys(TotalRange, nullptr, &TargetKeyHandles)
175   Объявляет — TArray<FKeyPosition> KeyPositions;
176   Вызывает KeyPositions.SetNumUninitialized(GetNumKeys())
177   Объявляет — TArray<FKeyAttributes> KeyAttributes;
178   Вызывает KeyAttributes.SetNumUninitialized(GetNumKeys())
179   Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
180   Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
182   Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
183   Вызывает GetValueRange(ValueMin, ValueMax)
185   Возвращает MakeUnique<FDoubleChannelBufferedCurveModel>(Channel, this->GetOwningObjectOrOuter<UMovieSceneSection>(), MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
187 Возвращает nullptr
```

<a id="sym-1061842"></a>

## UDoubleChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.cpp, строка 12 · function

```
void UDoubleChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSignedObject> InWeakSignedObject)
```

AST · строки 12–17

```
14 Записывает в KeyHandle значение InKeyHandle
15 Записывает в ChannelHandle значение InChannelHandle
16 Записывает в WeakSignedObject значение InWeakSignedObject
```

<a id="sym-1061843"></a>

## UDoubleChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.cpp, строка 20 · function

```
void UDoubleChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–32

```
22 Объявляет — FMovieSceneDoubleValue NewValue = Value;
24 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
26   Записывает в NewValue.Value значение -NewValue.Value
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
31 Вызывает OnProxyValueChanged(ChannelHandle, WeakSignedObject.Get(), KeyHandle, NewValue, Time)
```

<a id="sym-1061844"></a>

## UDoubleChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.cpp, строка 34 · function

```
void UDoubleChannelKeyProxy::UpdateValuesFromRawData()
```

AST · строки 34–42

```
36 Вызывает RefreshCurrentValue(ChannelHandle, KeyHandle, Value, Time)
38 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
40   Записывает в Value.Value значение -Value.Value
```

<a id="sym-1061845"></a>

## UDoubleChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.h, строка 29 · prototype

```
void UDoubleChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSignedObject> InWeakSignedObject)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061842)

Комментарий исходника

```
Initialize this key proxy object by caching the underlying key object, and retrieving the time/value each tick
```

<a id="sym-1061846"></a>

## UDoubleChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.h, строка 34 · prototype

```
void UDoubleChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061843)

Комментарий исходника

```
Apply this class's properties to the underlying key
```

<a id="sym-1061847"></a>

## UDoubleChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/DoubleChannelKeyProxy.h, строка 37 · prototype

```
void UDoubleChannelKeyProxy::UpdateValuesFromRawData()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061844)

Комментарий исходника

```
Update this class's properties from the underlying key
```

<a id="sym-1061848"></a>

## FEventChannelCurveModel::FEventChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 35 · function

```
FEventChannelCurveModel::FEventChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneEventChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 35–43

```
37 Записывает в ChannelHandle значение InChannel
38 Записывает в WeakSection значение OwningSection
39 Записывает в WeakSequencer значение InWeakSequencer
40 Записывает в SupportedViews значение EventView
42 Записывает в Color значение FSequencerSectionPainter::BlendColor(OwningSection->GetTypedOuter<UMovieSceneTrack>()->GetColorTint())
```

<a id="sym-1061849"></a>

## FEventChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 45 · function

```
const void * FEventChannelCurveModel::GetCurve() const
```

Возвращает результат ChannelHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ChannelHandle.Get()
```

<a id="sym-1061850"></a>

## FEventChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 50 · function

```
void FEventChannelCurveModel::Modify()
```

AST · строки 50–56

```
52 Если (UMovieSceneSection* Section = WeakSection.Get())
54   Вызывает Section->Modify()
```

<a id="sym-1061851"></a>

## FEventChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 58 · function

```
void FEventChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InKeyAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 58–89

```
60 Вызывает check(InKeyPositions.Num() == InKeyAttributes.Num() && (!OutKeyHandles || OutKeyHandles->Num() == InKeyPositions.Num()))
62 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
63 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
64 Если (Channel && Section)
66   Вызывает Section->Modify()
67   Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
68   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
70   Цикл — for (int32 Index = 0; Index < InKeyPositions.Num(); ++Index)
72     Объявляет — FKeyPosition Position = InKeyPositions[Index];
73     Объявляет — FKeyAttributes Attributes = InKeyAttributes[Index];
75     Объявляет — FFrameNumber Time = (Position.InputValue * TickResolution).RoundToFrame();
76     Вызывает Section->ExpandToFrame(Time)
78     Объявляет — FMovieSceneEvent Value;
79     Объявляет — FKeyHandle NewHandle = ChannelData.UpdateOrAddKey(Time, Value);
80     Если (NewHandle != FKeyHandle::Invalid())
82       Если (OutKeyHandles)
84         Записывает в (*OutKeyHandles)[Index] значение NewHandle
```

<a id="sym-1061852"></a>

## FEventChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 91 · function

```
bool FEventChannelCurveModel::Evaluate(double Time,double & OutValue) const
```

AST · строки 91–96

```
94 Записывает в OutValue значение 0.0
95 Возвращает false
```

<a id="sym-1061853"></a>

## FEventChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 98 · function

```
void FEventChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 98–117

```
100 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
101 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
102 Если (Channel && Section)
104   Вызывает Section->Modify()
106   Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
108   Перебор — for (FKeyHandle Handle : InKeys)
110     Объявляет — int32 KeyIndex = ChannelData.GetIndex(Handle);
111     Если (KeyIndex != INDEX_NONE)
113       Вызывает ChannelData.RemoveKey(KeyIndex)
```

<a id="sym-1061854"></a>

## FEventChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 119 · function

```
void FEventChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 119–122

```
120 Пустое тело функции.
```

<a id="sym-1061855"></a>

## FEventChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 124 · function

```
void FEventChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 124–148

```
126 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
127 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
129 Если (Channel && Section)
131   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
133   Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
134   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
136   Объявляет — const FFrameNumber StartFrame = MinTime <= MIN_int32 ? MIN_int32 : (MinTime * TickResolution).CeilToFrame();
137   Объявляет — const FFrameNumber EndFrame = MaxTime >= MAX_int32 ? MAX_int32 : (MaxTime * TickResolution).FloorToFrame();
139   Объявляет — const int32 StartingIndex = Algo::LowerBound(Times, StartFrame);
140   Объявляет — const int32 EndingIndex = Algo::UpperBound(Times, EndFrame);
142   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
145     Вызывает OutKeyHandles.Add(ChannelData.GetHandle(KeyIndex))
```

<a id="sym-1061856"></a>

## FEventChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 150 · function

```
void FEventChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 150–154

```
152 Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("Sequencer.KeyDiamond")
153 Записывает в OutDrawInfo.ScreenSize значение FVector2D(10, 10)
```

<a id="sym-1061857"></a>

## FEventChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 156 · function

```
void FEventChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 156–180

```
158 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
159 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
161 Если (Channel && Section)
163   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
165   Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
166   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
167   Объявляет — TArrayView<const FMovieSceneEvent> Values = ChannelData.GetValues();
169   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
171     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
172     Если (KeyIndex != INDEX_NONE)
174       Записывает в OutKeyPositions[Index].InputValue значение Times[KeyIndex] / TickResolution
176       Записывает в OutKeyPositions[Index].OutputValue значение 0.0
```

<a id="sym-1061858"></a>

## FEventChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 182 · function

```
void FEventChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 182–207

```
184 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
185 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
187 Если (Channel && Section)
189   Вызывает Section->MarkAsChanged()
191   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
193   Объявляет — TMovieSceneChannelData<FMovieSceneEvent> ChannelData = Channel->GetData();
194   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
196     Объявляет — int32 KeyIndex = ChannelData.GetIndex(InKeys[Index]);
197     Если (KeyIndex != INDEX_NONE)
199       Объявляет — FFrameNumber NewTime = (InKeyPositions[Index].InputValue * TickResolution).FloorToFrame();
201       Объявляет — const bool bRemoveDuplicates = ChangeType == EPropertyChangeType::ValueSet;
202       Записывает в KeyIndex значение ChannelData.MoveKey(KeyIndex, NewTime, bRemoveDuplicates)
203       Вызывает Section->ExpandToFrame(NewTime)
```

<a id="sym-1061859"></a>

## FEventChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 209 · function

```
void FEventChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1061860"></a>

## FEventChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 213 · function

```
void FEventChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-1061861"></a>

## FEventChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 217 · function

```
void FEventChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 217–222

```
220 Вызывает OutCurveAttributes.SetPreExtrapolation(RCCE_None)
221 Вызывает OutCurveAttributes.SetPostExtrapolation(RCCE_None)
```

<a id="sym-1061862"></a>

## FEventChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 224 · function

```
void FEventChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-1061863"></a>

## FEventChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 228 · function

```
void FEventChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 228–230

```
229 Пустое тело функции.
```

<a id="sym-1061864"></a>

## FEventChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 232 · function

```
void FEventChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 232–253

```
234 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
235 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
237 Если (Channel && Section)
239   Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
240   Если (Times.Num() == 0)
242     Записывает в MinTime значение 0.f
243     Записывает в MaxTime значение 0.f
245   Иначе
247     Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
248     Объявляет — double ToTime = TickResolution.AsInterval();
249     Записывает в MinTime значение static_cast<double> (Times[0].Value) * ToTime
250     Записывает в MaxTime значение static_cast<double>(Times[Times.Num() - 1].Value) * ToTime
```

<a id="sym-1061865"></a>

## FEventChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 255 · function

```
void FEventChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 255–259

```
258 Записывает в MinValue значение MaxValue = 0.0
```

<a id="sym-1061866"></a>

## FEventChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.cpp, строка 261 · function

```
int32 FEventChannelCurveModel::GetNumKeys() const
```

AST · строки 261–271

```
263 Объявляет — FMovieSceneEventChannel* Channel = ChannelHandle.Get();
265 Если (Channel)
267   Возвращает Channel->GetData().GetTimes().Num()
270 Возвращает 0
```

<a id="sym-1061867"></a>

## FEventChannelCurveModel::FEventChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 35 · prototype

```
FEventChannelCurveModel::FEventChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneEventChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061848)

<a id="sym-1061868"></a>

## FEventChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 37 · prototype

```
const void * FEventChannelCurveModel::GetCurve() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061849)

<a id="sym-1061869"></a>

## FEventChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 39 · prototype

```
void FEventChannelCurveModel::Modify()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061850)

<a id="sym-1061870"></a>

## FEventChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 41 · prototype

```
void FEventChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061854)

<a id="sym-1061871"></a>

## FEventChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 42 · prototype

```
void FEventChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061855)

<a id="sym-1061872"></a>

## FEventChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 43 · prototype

```
void FEventChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061856)

<a id="sym-1061873"></a>

## FEventChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 45 · prototype

```
void FEventChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061857)

<a id="sym-1061874"></a>

## FEventChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 46 · prototype

```
void FEventChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061858)

<a id="sym-1061875"></a>

## FEventChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 48 · prototype

```
void FEventChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061859)

<a id="sym-1061876"></a>

## FEventChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 49 · prototype

```
void FEventChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061860)

<a id="sym-1061877"></a>

## FEventChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 51 · prototype

```
void FEventChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061861)

<a id="sym-1061878"></a>

## FEventChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 52 · prototype

```
void FEventChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061862)

<a id="sym-1061879"></a>

## FEventChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 53 · prototype

```
void FEventChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061864)

<a id="sym-1061880"></a>

## FEventChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 54 · prototype

```
void FEventChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061865)

<a id="sym-1061881"></a>

## FEventChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 55 · prototype

```
int32 FEventChannelCurveModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061866)

<a id="sym-1061882"></a>

## FEventChannelCurveModel::GetNeighboringKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 56 · function

```
void FEventChannelCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1061883"></a>

## FEventChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 57 · prototype

```
bool FEventChannelCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061852)

<a id="sym-1061884"></a>

## FEventChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 58 · prototype

```
void FEventChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061851)

<a id="sym-1061885"></a>

## FEventChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 59 · prototype

```
void FEventChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061853)

<a id="sym-1061886"></a>

## FEventChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/EventChannelCurveModel.h, строка 61 · prototype

```
void FEventChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061863)

<a id="sym-1061887"></a>

## FFloatChannelBufferedCurveModel::FFloatChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 43 · function

```
FFloatChannelBufferedCurveModel::FFloatChannelBufferedCurveModel(const FMovieSceneFloatChannel * InMovieSceneFloatChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 43–48

```
45 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InMovieSceneFloatChannel) , WeakSection(InWeakSection)
48 Пустое тело функции.
```

<a id="sym-1061888"></a>

## FFloatChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 50 · function

```
void FFloatChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 50–65

```
52 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
54 Если (Section && Section->GetTypedOuter<UMovieScene>())
56   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
58   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
59   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
60   Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerInput());
61   Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerOutput());
63   Вызывает Channel.PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, TickResolution, OutInterpolatingPoints)
```

<a id="sym-1061889"></a>

## FFloatChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 67 · function

```
bool FFloatChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061890"></a>

## FFloatChannelCurveModel::FFloatChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 77 · function

```
FFloatChannelCurveModel::FFloatChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneFloatChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 77–80

```
78 Инициализирует — : FBezierChannelCurveModel<FMovieSceneFloatChannel, FMovieSceneFloatValue, float>(InChannel, OwningSection, InWeakSequencer)
79 Пустое тело функции.
```

<a id="sym-1061891"></a>

## FFloatChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 82 · function

```
void FFloatChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 82–91

```
84 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
86   Объявляет — UFloatChannelKeyProxy* NewProxy = NewObject<UFloatChannelKeyProxy>(GetTransientPackage(), NAME_None);
88   Вызывает NewProxy->Initialize(InKeyHandles[Index], GetChannelHandle(), this->GetOwningObjectOrOuter<UMovieSceneSection>())
89   Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1061892"></a>

## FFloatChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelCurveModel.cpp, строка 93 · function

```
TUniquePtr<IBufferedCurveModel> FFloatChannelCurveModel::CreateBufferedCurveCopy() const
```

AST · строки 93–117

```
95 Объявляет — FMovieSceneFloatChannel* Channel = GetChannelHandle().Get();
96 Если (Channel)
98   Объявляет — TArray<FKeyHandle> TargetKeyHandles;
99   Объявляет — TMovieSceneChannelData<FMovieSceneFloatValue> ChannelData = Channel->GetData();
101   Объявляет — TRange<FFrameNumber> TotalRange = ChannelData.GetTotalRange();
102   Вызывает ChannelData.GetKeys(TotalRange, nullptr, &TargetKeyHandles)
104   Объявляет — TArray<FKeyPosition> KeyPositions;
105   Вызывает KeyPositions.SetNumUninitialized(GetNumKeys())
106   Объявляет — TArray<FKeyAttributes> KeyAttributes;
107   Вызывает KeyAttributes.SetNumUninitialized(GetNumKeys())
108   Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
109   Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
111   Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
112   Вызывает GetValueRange(ValueMin, ValueMax)
114   Возвращает MakeUnique<FFloatChannelBufferedCurveModel>(Channel, this->GetOwningObjectOrOuter<UMovieSceneSection>(), MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
116 Возвращает nullptr
```

<a id="sym-1061893"></a>

## UFloatChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.cpp, строка 12 · function

```
void UFloatChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneFloatChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

AST · строки 12–17

```
14 Записывает в KeyHandle значение InKeyHandle
15 Записывает в ChannelHandle значение InChannelHandle
16 Записывает в WeakSection значение InWeakSection
```

<a id="sym-1061894"></a>

## UFloatChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.cpp, строка 20 · function

```
void UFloatChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–32

```
22 Объявляет — FMovieSceneFloatValue NewValue = Value;
24 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
26   Записывает в NewValue.Value значение -NewValue.Value
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
31 Вызывает OnProxyValueChanged(ChannelHandle, WeakSection.Get(), KeyHandle, NewValue, Time)
```

<a id="sym-1061895"></a>

## UFloatChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.cpp, строка 34 · function

```
void UFloatChannelKeyProxy::UpdateValuesFromRawData()
```

AST · строки 34–42

```
36 Вызывает RefreshCurrentValue(ChannelHandle, KeyHandle, Value, Time)
38 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
40   Записывает в Value.Value значение -Value.Value
```

<a id="sym-1061896"></a>

## UFloatChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.h, строка 29 · prototype

```
void UFloatChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneFloatChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061893)

Комментарий исходника

```
Initialize this key proxy object by caching the underlying key object, and retrieving the time/value each tick
```

<a id="sym-1061897"></a>

## UFloatChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.h, строка 34 · prototype

```
void UFloatChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061894)

Комментарий исходника

```
Apply this class's properties to the underlying key
```

<a id="sym-1061898"></a>

## UFloatChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/FloatChannelKeyProxy.h, строка 37 · prototype

```
void UFloatChannelKeyProxy::UpdateValuesFromRawData()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061895)

Комментарий исходника

```
Update this class's properties from the underlying key
```

<a id="sym-1061899"></a>

## DrawCurveImpl

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 37 · function

```
void DrawCurveImpl(const FMovieSceneIntegerChannel * Channel,const FCurveEditorScreenSpace & InScreenSpace,FFrameRate DisplayRate,FFrameRate TickResolution,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 37–103

```
39 Объявляет — TMovieSceneChannelData<const int32> ChannelData = Channel->GetData();
40 Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
41 Объявляет — TArrayView<const int32> Values = ChannelData.GetValues();
43 Объявляет — const bool bInterpolateLinearKeys = Channel->bInterpolateLinearKeys;
44 Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
45 Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
47 Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * TickResolution).FloorToFrame();
48 Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * TickResolution).CeilToFrame();
50 Объявляет — const int32 StartingIndex = Algo::UpperBound(Times, StartFrame);
51 Объявляет — const int32 EndingIndex = Algo::LowerBound(Times, EndFrame);
54 Объявляет — const bool bValidRange = StartingIndex < EndingIndex;
56 Объявляет — const bool PreNotConstant = (Channel->PreInfinityExtrap != RCCE_None && Channel->PreInfinityExtrap != RCCE_Constant);
57 Объявляет — const bool PostNotConstant = (Channel->PostInfinityExtrap != RCCE_None && Channel->PostInfinityExtrap != RCCE_Constant);
58 Если (bValidRange && (PreNotConstant || PostNotConstant))
60   Объявляет — const FFrameNumber StartTimeInDisplay = FFrameRate::TransformTime(FFrameTime(StartFrame), TickResolution, DisplayRate).FloorToFrame();
61   Объявляет — const FFrameNumber EndTimeInDisplay = FFrameRate::TransformTime(FFrameTime(EndFrame), TickResolution, DisplayRate).CeilToFrame();
63   Объявляет — double Value = 0.0;
64   Объявляет — TOptional<double> PreviousValue;
65   Цикл — for (FFrameNumber DisplayFrameNumber = StartTimeInDisplay; DisplayFrameNumber <= EndTimeInDisplay; ++DisplayFrameNumber)
67     Объявляет — FFrameTime TickFrameTime = FFrameRate::TransformTime(FFrameTime(DisplayFrameNumber), DisplayRate, TickResolution);
68     Вызывает Channel->EvaluateInterp(TickFrameTime, Value)
69     Если (!bInterpolateLinearKeys && (PreviousValue.IsSet() && PreviousValue.GetValue() != Value))
71       Вызывает OutInterpolatingPoints.Add(MakeTuple(TickFrameTime / TickResolution, PreviousValue.GetValue()))
73     Вызывает OutInterpolatingPoints.Add(MakeTuple(TickFrameTime / TickResolution, Value))
74     Записывает в PreviousValue значение Value
77 Иначе
79   Если (bValidRange)
81     Вызывает OutInterpolatingPoints.Add(MakeTuple(StartFrame / TickResolution, (double)Values[StartingIndex]))
84   Объявляет — TOptional<double> PreviousValue;
85   Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
87     Объявляет — double Value = (double)Values[KeyIndex];
88     Если (!bInterpolateLinearKeys && (PreviousValue.IsSet() && PreviousValue.GetValue() != Value))
90       Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, PreviousValue.GetValue()))
93     Вызывает OutInterpolatingPoints.Add(MakeTuple(Times[KeyIndex] / TickResolution, Value))
94     Записывает в PreviousValue значение Value
98   Если (bValidRange)
100     Вызывает OutInterpolatingPoints.Add(MakeTuple(EndFrame / TickResolution, (double)Values[EndingIndex - 1]))
```

<a id="sym-1061900"></a>

## FIntegerChannelBufferedCurveModel::FIntegerChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 112 · function

```
FIntegerChannelBufferedCurveModel::FIntegerChannelBufferedCurveModel(const FMovieSceneIntegerChannel * InMovieSceneIntegerChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

AST · строки 112–117

```
114 Инициализирует — : IBufferedCurveModel(MoveTemp(InKeyPositions), MoveTemp(InKeyAttributes), InLongDisplayName, InValueMin, InValueMax) , Channel(*InMovieSceneIntegerChannel) , WeakSection(InWeakSection)
117 Пустое тело функции.
```

<a id="sym-1061901"></a>

## FIntegerChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 119 · function

```
void FIntegerChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 119–130

```
121 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
123 Если (Section)
125   Объявляет — FFrameRate DisplayRate = Section->GetTypedOuter<UMovieScene>()->GetDisplayRate();
126   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
128   Вызывает DrawCurveImpl(&Channel, InScreenSpace, DisplayRate, TickResolution, OutInterpolatingPoints)
```

<a id="sym-1061902"></a>

## FIntegerChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 132 · function

```
bool FIntegerChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

Возвращает результат UE::MovieSceneTools::CurveHelpers::Evaluate с аргументами InTime, OutValue, Channel, WeakSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает UE::MovieSceneTools::CurveHelpers::Evaluate(InTime, OutValue, Channel, WeakSection)
```

<a id="sym-1061903"></a>

## FIntegerChannelCurveModel::FIntegerChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 142 · function

```
FIntegerChannelCurveModel::FIntegerChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneIntegerChannel> InChannel,UMovieSceneSection * OwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 142–145

```
143 Инициализирует — : FChannelCurveModel<FMovieSceneIntegerChannel, int32, int32>(InChannel, OwningSection, InWeakSequencer)
144 Пустое тело функции.
```

<a id="sym-1061904"></a>

## FIntegerChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 147 · function

```
void FIntegerChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

AST · строки 147–163

```
149 Объявляет — UMovieSceneSection* Section = this->GetOwningObjectOrOuter<UMovieSceneSection>();
150 Объявляет — FMovieSceneIntegerChannel* Channel = GetChannelHandle().Get();
152 Если (Section && Channel && Channel->bInterpolateLinearKeys)
154   Объявляет — FFrameRate DisplayRate = Section->GetTypedOuter<UMovieScene>()->GetDisplayRate();
155   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
157   Вызывает DrawCurveImpl(Channel, InScreenSpace, DisplayRate, TickResolution, OutInterpolatingPoints)
159 Иначе
161   Вызывает FChannelCurveModel<FMovieSceneIntegerChannel, int32, int32>::DrawCurve(CurveEditor, InScreenSpace, OutInterpolatingPoints)
```

<a id="sym-1061905"></a>

## FIntegerChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 165 · function

```
void FIntegerChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

AST · строки 165–174

```
167 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
169   Объявляет — UIntegerChannelKeyProxy* NewProxy = NewObject<UIntegerChannelKeyProxy>(GetTransientPackage(), NAME_None);
171   Вызывает NewProxy->Initialize(InKeyHandles[Index], GetChannelHandle(), this->GetOwningObjectOrOuter<UMovieSceneSection>())
172   Записывает в OutObjects[Index] значение NewProxy
```

<a id="sym-1061906"></a>

## FIntegerChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 176 · function

```
TUniquePtr<IBufferedCurveModel> FIntegerChannelCurveModel::CreateBufferedCurveCopy() const
```

AST · строки 176–200

```
178 Объявляет — FMovieSceneIntegerChannel* Channel = GetChannelHandle().Get();
179 Если (Channel)
181   Объявляет — TArray<FKeyHandle> TargetKeyHandles;
182   Объявляет — TMovieSceneChannelData<int32> ChannelData = Channel->GetData();
184   Объявляет — TRange<FFrameNumber> TotalRange = ChannelData.GetTotalRange();
185   Вызывает ChannelData.GetKeys(TotalRange, nullptr, &TargetKeyHandles)
187   Объявляет — TArray<FKeyPosition> KeyPositions;
188   Вызывает KeyPositions.SetNumUninitialized(GetNumKeys())
189   Объявляет — TArray<FKeyAttributes> KeyAttributes;
190   Вызывает KeyAttributes.SetNumUninitialized(GetNumKeys())
191   Вызывает GetKeyPositions(TargetKeyHandles, KeyPositions)
192   Вызывает GetKeyAttributes(TargetKeyHandles, KeyAttributes)
194   Объявляет — double ValueMin = 0.f, ValueMax = 1.f;
195   Вызывает GetValueRange(ValueMin, ValueMax)
197   Возвращает MakeUnique<FIntegerChannelBufferedCurveModel>(Channel, this->GetOwningObjectOrOuter<UMovieSceneSection>(), MoveTemp(KeyPositions), MoveTemp(KeyAttributes), GetLongDisplayName().ToString(), ValueMin, ValueMax)
199 Возвращает nullptr
```

<a id="sym-1061907"></a>

## FIntegerChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 202 · function

```
void FIntegerChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

AST · строки 202–210

```
204 Объявляет — FMovieSceneIntegerChannel* Channel = GetChannelHandle().Get();
205 Если (Channel)
207   Вызывает OutCurveAttributes.SetPreExtrapolation(Channel->PreInfinityExtrap)
208   Вызывает OutCurveAttributes.SetPostExtrapolation(Channel->PostInfinityExtrap)
```

<a id="sym-1061908"></a>

## FIntegerChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 212 · function

```
void FIntegerChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 212–232

```
214 Объявляет — FMovieSceneIntegerChannel* Channel = GetChannelHandle().Get();
215 Объявляет — UMovieSceneSection* Section = this->GetOwningObjectOrOuter<UMovieSceneSection>();
216 Если (Channel && Section && !IsReadOnly())
218   Вызывает Section->MarkAsChanged()
220   Если (InCurveAttributes.HasPreExtrapolation())
222     Записывает в Channel->PreInfinityExtrap значение InCurveAttributes.GetPreExtrapolation()
225   Если (InCurveAttributes.HasPostExtrapolation())
227     Записывает в Channel->PostInfinityExtrap значение InCurveAttributes.GetPostExtrapolation()
230   Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1061909"></a>

## FIntegerChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 234 · function

```
double FIntegerChannelCurveModel::GetKeyValue(TArrayView<const int32> Values,int32 Index) const
```

AST · строки 234–237

```
236 Возвращает (double)Values[Index]
```

<a id="sym-1061910"></a>

## FIntegerChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelCurveModel.cpp, строка 239 · function

```
void FIntegerChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

AST · строки 239–248

```
241 Объявляет — FMovieSceneIntegerChannel* Channel = GetChannelHandle().Get();
243 Если (Channel)
245   Объявляет — TMovieSceneChannelData<int32> ChannelData = Channel->GetData();
246   Записывает в ChannelData.GetValues()[Index] значение (int32)KeyValue
```

<a id="sym-1061911"></a>

## UIntegerChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.cpp, строка 14 · function

```
void UIntegerChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneIntegerChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

AST · строки 14–19

```
16 Записывает в KeyHandle значение InKeyHandle
17 Записывает в ChannelHandle значение InChannelHandle
18 Записывает в WeakSection значение InWeakSection
```

<a id="sym-1061912"></a>

## UIntegerChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.cpp, строка 21 · function

```
void UIntegerChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–33

```
23 Объявляет — int32 NewValue = Value;
25 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
27   Записывает в NewValue значение -NewValue
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
32 Вызывает OnProxyValueChanged(ChannelHandle, WeakSection.Get(), KeyHandle, NewValue, Time)
```

<a id="sym-1061913"></a>

## UIntegerChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.cpp, строка 35 · function

```
void UIntegerChannelKeyProxy::UpdateValuesFromRawData()
```

AST · строки 35–43

```
37 Вызывает RefreshCurrentValue(ChannelHandle, KeyHandle, Value, Time)
39 Если (ChannelHandle.GetMetaData() != nullptr && ChannelHandle.GetMetaData()->bInvertValue)
41   Записывает в Value значение -Value
```

<a id="sym-1061914"></a>

## UIntegerChannelKeyProxy::Initialize

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.h, строка 30 · prototype

```
void UIntegerChannelKeyProxy::Initialize(FKeyHandle InKeyHandle,TMovieSceneChannelHandle<FMovieSceneIntegerChannel> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061911)

Комментарий исходника

```
Initialize this key proxy object by caching the underlying key object, and retrieving the time/value each tick
```

<a id="sym-1061915"></a>

## UIntegerChannelKeyProxy::PostEditChangeProperty

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.h, строка 35 · prototype

```
void UIntegerChannelKeyProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061912)

Комментарий исходника

```
Apply this class's properties to the underlying key
```

<a id="sym-1061916"></a>

## UIntegerChannelKeyProxy::UpdateValuesFromRawData

Source/Editor/MovieSceneTools/Private/Channels/IntegerChannelKeyProxy.h, строка 38 · prototype

```
void UIntegerChannelKeyProxy::UpdateValuesFromRawData()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061913)

Комментарий исходника

```
Update this class's properties from the underlying key
```

<a id="sym-1061917"></a>

## UE::MovieSceneTools::TInvertedBezierChannelCurveModel::TInvertedBezierChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/InvertedBezierChannelCurveModel.h, строка 23 · function

```
UE::MovieSceneTools::TInvertedBezierChannelCurveModel::TInvertedBezierChannelCurveModel(TArg &&...Arg)
```

AST · строки 23–25

```
24 Инициализирует — : UE::CurveEditor::TInvertedCurveModel<TBase>(Forward<TArg>(Arg)...)
25 Пустое тело функции.
```

<a id="sym-1061918"></a>

## UE::MovieSceneTools::TInvertedBezierChannelCurveModel::DrawCurveToCachePool

Source/Editor/MovieSceneTools/Private/Channels/InvertedBezierChannelCurveModel.h, строка 27 · function

```
UE::CurveEditor::ICurveEditorCurveCachePool * UE::MovieSceneTools::TInvertedBezierChannelCurveModel::DrawCurveToCachePool(const TSharedRef<FCurveEditor> & CurveEditor,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle,const FCurveEditorScreenSpace & ScreenSpace)
```

AST · строки 27–58

```
29 Операция — using ChannelType = std::remove_pointer_t<decltype(this->GetChannelHandle().Get())>;
30 Объявляет — ChannelType* Channel = this->GetChannelHandle().Get();
31 Объявляет — UMovieSceneSection* Section = this->template GetOwningObjectOrOuter<UMovieSceneSection>();
33 Если (!this->CachedCurve.IsValid())
35   Записывает в this->CachedCurve значение MakeShared<UE::MovieSceneTools::FMovieSceneCachedCurve<ChannelType>>(CurveDrawParamsHandle.GetID())
36   Вызывает this->CachedCurve->Initialize(CurveEditor)
39 Если (Channel && Section && Section->GetTypedOuter<UMovieScene>())
41   Объявляет — const FMovieSceneChannelMetaData* MetaData = this->GetChannelHandle().GetMetaData();
42   Объявляет — const bool bInvertInterpolatingPointsY = MetaData ? MetaData->bInvertValue : false;
44   Объявляет — const FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
46   Объявляет — UE::MovieSceneTools::FMovieSceneUpdateCachedCurveData<ChannelType> UpdateData( *CurveEditor, *this, *Channel, ScreenSpace, TickResolution, bInvertInterpolatingPointsY);
54   Вызывает this->CachedCurve->UpdateCachedCurve(UpdateData, CurveDrawParamsHandle)
57 Возвращает &UE::MovieSceneTools::FMovieSceneCurveCachePool::Get()
```

<a id="sym-1061919"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 6 · function

```
TSharedRef<IDetailCustomization> FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::MakeInstance()
```

AST · строки 6–9

```
8 Возвращает MakeShareable(new FMovieSceneFloatPerlinNoiseChannelDetailsCustomization())
```

<a id="sym-1061920"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 11 · function

```
FName FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName()
```

AST · строки 11–17

```
13 Объявляет — static const FString ChannelProperty = GET_MEMBER_NAME_STRING_CHECKED(UMovieSceneFloatPerlinNoiseChannelContainer, PerlinNoiseChannel);
14 Объявляет — static const FString ParamsProperty = GET_MEMBER_NAME_STRING_CHECKED(FMovieSceneFloatPerlinNoiseChannel, PerlinNoiseParams);
15 Объявляет — static FName FullProperty(ChannelProperty + TEXT(".") + ParamsProperty);
16 Возвращает FullProperty
```

<a id="sym-1061921"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 19 · function

```
void FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–25

```
21 Объявляет — const FName PropertyName = GetPerlinNoiseChannelParamsPropertyName();
22 Объявляет — TSharedRef<IPropertyHandle> ParamsProperty = DetailBuilder.GetProperty(PropertyName, UMovieSceneFloatPerlinNoiseChannelContainer::StaticClass());
23 Объявляет — IDetailPropertyRow& Row = DetailBuilder.AddPropertyToCategory(ParamsProperty);
24 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneFloatPerlinNoiseChannelContainer, PerlinNoiseChannel))
```

<a id="sym-1061922"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FMovieSceneDoublePerlinNoiseChannelDetailsCustomization())
```

<a id="sym-1061923"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 32 · function

```
FName FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName()
```

AST · строки 32–38

```
34 Объявляет — static const FString ChannelProperty = GET_MEMBER_NAME_STRING_CHECKED(UMovieSceneDoublePerlinNoiseChannelContainer, PerlinNoiseChannel);
35 Объявляет — static const FString ParamsProperty = GET_MEMBER_NAME_STRING_CHECKED(FMovieSceneDoublePerlinNoiseChannel, PerlinNoiseParams);
36 Объявляет — static FName FullProperty(ChannelProperty + TEXT(".") + ParamsProperty);
37 Возвращает FullProperty
```

<a id="sym-1061924"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelDetailsCustomization.cpp, строка 40 · function

```
void FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 40–46

```
42 Объявляет — const FName PropertyName = GetPerlinNoiseChannelParamsPropertyName();
43 Объявляет — TSharedRef<IPropertyHandle> ParamsProperty = DetailBuilder.GetProperty(PropertyName, UMovieSceneDoublePerlinNoiseChannelContainer::StaticClass());
44 Объявляет — IDetailPropertyRow& Row = DetailBuilder.AddPropertyToCategory(ParamsProperty);
45 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneDoublePerlinNoiseChannelContainer, PerlinNoiseChannel))
```

<a id="sym-1061925"></a>

## FPerlinNoiseChannelSectionMenuExtension::FPerlinNoiseChannelSectionMenuExtension

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 18 · function

```
FPerlinNoiseChannelSectionMenuExtension::FPerlinNoiseChannelSectionMenuExtension(TArrayView<const FMovieSceneChannelHandle> InChannelHandles,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

AST · строки 18–23

```
19 Инициализирует — : ChannelHandles(InChannelHandles) , WeakSections(InWeakSections)
22 Вызывает Initialize()
```

<a id="sym-1061926"></a>

## FPerlinNoiseChannelSectionMenuExtension::ExtendMenu

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 25 · function

```
TSharedPtr<ISidebarChannelExtension> FPerlinNoiseChannelSectionMenuExtension::ExtendMenu(FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

AST · строки 25–65

```
27 Если (ChannelHandles.Num() > 1)
29   Если (bInSubMenu)
31     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PerlinNoiseChannelsMenu", "Perlin Noise Channels"), LOCTEXT("PerlinNoiseChannelsMenuToolTip", "Edit parameters for Perlin Noise channels"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InnerMenuBuilder) { BuildChannelsMenu(InnerMenuBuilder); }) )
40   Иначе
42     Вызывает BuildChannelsMenu(MenuBuilder)
45 Иначе
45   Если (ChannelHandles.Num() == 1)
47     Если (bInSubMenu)
49       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PerlinNoiseChannelsMenu", "Perlin Noise Channels"), LOCTEXT("PerlinNoiseChannelsMenuToolTip", "Edit parameters for Perlin Noise channels"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InnerMenuBuilder) { BuildParametersMenu(InnerMenuBuilder, 0); }) )
58     Иначе
60       Вызывает BuildParametersMenu(MenuBuilder, 0)
64 Возвращает AsShared()
```

<a id="sym-1061927"></a>

## FPerlinNoiseChannelSectionMenuExtension::ExtendMenu::__anoncd9c06f10102

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 35 · function

```
FPerlinNoiseChannelSectionMenuExtension::ExtendMenu::__anoncd9c06f10102(FMenuBuilder& InnerMenuBuilder)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает BuildChannelsMenu(InnerMenuBuilder)
```

<a id="sym-1061928"></a>

## FPerlinNoiseChannelSectionMenuExtension::ExtendMenu::__anoncd9c06f10202

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 53 · function

```
FPerlinNoiseChannelSectionMenuExtension::ExtendMenu::__anoncd9c06f10202(FMenuBuilder& InnerMenuBuilder)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает BuildParametersMenu(InnerMenuBuilder, 0)
```

<a id="sym-1061929"></a>

## FPerlinNoiseChannelSectionMenuExtension::Initialize

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 67 · function

```
void FPerlinNoiseChannelSectionMenuExtension::Initialize()
```

AST · строки 67–108

```
72 Объявляет — TArray<FMovieSceneChannelProxy*> ChannelProxies;
73 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& Section : WeakSections)
75   Вызывает ChannelProxies.Add(&Section->GetChannelProxy())
78 Перебор — for (const FMovieSceneChannelHandle& ChannelHandle : ChannelHandles)
80   Объявляет — int32 SectionIndex = ChannelProxies.Find(ChannelHandle.GetChannelProxy());
81   Вызывает ChannelHandleSectionIndexes.Add(SectionIndex)
83   Объявляет — TWeakObjectPtr<UMovieSceneSection> WeakSection = WeakSections[SectionIndex];
84   Если (!WeakSection.IsValid())
86     Переходит к следующей итерации — continue;
89   Объявляет — UObject* ObjectToModify = WeakSection.Get();
91   Объявляет — IMovieSceneChannelOverrideProvider* ChannelOverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(WeakSection);
92   Объявляет — UMovieSceneSectionChannelOverrideRegistry* ChannelOverrideRegistry = ChannelOverrideProvider ? ChannelOverrideProvider->GetChannelOverrideRegistry(false) : nullptr;
94   Если (ChannelOverrideRegistry)
96     Объявляет — const FName ChannelName = ChannelHandle.GetMetaData()->Name;
97     Объявляет — UMovieSceneChannelOverrideContainer* ChannelOverrideContainer = ChannelOverrideRegistry->GetChannel(ChannelName);
98     Если (ChannelOverrideContainer)
100       Вызывает ensureMsgf(ChannelOverrideContainer->GetChannel() == ChannelHandle.Get(), TEXT("Mismatched channel override!"))
102       Записывает в ObjectToModify значение ChannelOverrideContainer
106   Вызывает NotifyHooks.Add(FChannelNotifyHook(ObjectToModify))
```

<a id="sym-1061930"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 110 · function

```
void FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 110–157

```
112 Объявляет — const bool bMultipleSections = WeakSections.Num() > 1;
113 Объявляет — TSharedRef<FPerlinNoiseChannelSectionMenuExtension> SharedThis = this->AsShared();
115 Цикл — for (int32 Index = 0; Index < ChannelHandles.Num(); ++Index)
117   Объявляет — const int32 SectionIndex(ChannelHandleSectionIndexes[Index]);
118   Объявляет — const FMovieSceneChannelHandle ChannelHandle(ChannelHandles[Index]);
119   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
121   Объявляет — FText DisplayText;
122   Если (MetaData)
124     Если (!MetaData->Group.IsEmpty())
126       Записывает в DisplayText значение FText::Format(LOCTEXT("PerlinNoiseChannelDisplayText","{0}.{1}"), MetaData->Group, MetaData->DisplayText)
128     Иначе
130       Записывает в DisplayText значение MetaData->DisplayText
134   Если (bMultipleSections)
136     Вызывает MenuBuilder.AddSubMenu( FText::Format(LOCTEXT("PerlinNoiseChannelAndSectionSelectMenu", "Section{0}.{1}"), SectionIndex + 1, DisplayText), LOCTEXT("PerlinNoiseChannelAndSectionSelectMenuToolTip", "Edit parameters for this Perlin Noise channel"), FNewMenuDelegate::CreateLambda([this, Index](FMenuBuilder& InnerMenuBuilder) { BuildParametersMenu(InnerMenuBuilder, Index); }) )
145   Иначе
147     Вызывает MenuBuilder.AddSubMenu( DisplayText, LOCTEXT("PerlinNoiseChannelSelectMenuToolTip", "Edit parameters for this Perlin Noise channel"), FNewMenuDelegate::CreateLambda([this, Index](FMenuBuilder& InnerMenuBuilder) { BuildParametersMenu(InnerMenuBuilder, Index); }) )
```

<a id="sym-1061931"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu::__anoncd9c06f10302

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 140 · function

```
FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu::__anoncd9c06f10302(FMenuBuilder& InnerMenuBuilder)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this, Index]
141 Вызывает BuildParametersMenu(InnerMenuBuilder, Index)
```

<a id="sym-1061932"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu::__anoncd9c06f10402

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 151 · function

```
FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu::__anoncd9c06f10402(FMenuBuilder& InnerMenuBuilder)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [this, Index]
152 Вызывает BuildParametersMenu(InnerMenuBuilder, Index)
```

<a id="sym-1061933"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildParametersMenu

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 159 · function

```
void FPerlinNoiseChannelSectionMenuExtension::BuildParametersMenu(FMenuBuilder & MenuBuilder,int32 ChannelHandleIndex)
```

AST · строки 159–207

```
161 Если (!ensure(ChannelHandles.IsValidIndex(ChannelHandleIndex)))
163   Завершает вызов без значения
166 Объявляет — FPerlinNoiseParams* PerlinNoiseParams = nullptr;
167 Объявляет — FMovieSceneChannelHandle ChannelHandle(ChannelHandles[ChannelHandleIndex]);
168 Если (ChannelHandle.GetChannelTypeName() == FMovieSceneFloatPerlinNoiseChannel::StaticStruct()->GetFName())
170   Объявляет — FMovieSceneFloatPerlinNoiseChannel* FloatChannel = ChannelHandle.Cast<FMovieSceneFloatPerlinNoiseChannel>().Get();
171   Записывает в PerlinNoiseParams значение &FloatChannel->PerlinNoiseParams
173 Иначе
173   Если (ChannelHandle.GetChannelTypeName() == FMovieSceneDoublePerlinNoiseChannel::StaticStruct()->GetFName())
175     Объявляет — FMovieSceneDoublePerlinNoiseChannel* DoubleChannel = ChannelHandle.Cast<FMovieSceneDoublePerlinNoiseChannel>().Get();
176     Записывает в PerlinNoiseParams значение &DoubleChannel->PerlinNoiseParams
178   Иначе
180     Вызывает ensureMsgf(false, TEXT("Unknown perlin noise channel type: %s"), *ChannelHandle.GetChannelTypeName().ToString())
181     Завершает вызов без значения
184 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
186 Объявляет — FDetailsViewArgs DetailsViewArgs;
187 Записывает в DetailsViewArgs.bAllowSearch значение false
188 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
189 Записывает в DetailsViewArgs.bHideSelectionTip значение true
190 Записывает в DetailsViewArgs.bShowOptions значение false
191 Записывает в DetailsViewArgs.bShowScrollBar значение false
194 Записывает в DetailsViewArgs.NotifyHook значение &NotifyHooks[ChannelHandleIndex]
196 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
197 Записывает в StructureDetailsViewArgs.bShowObjects значение true
198 Записывает в StructureDetailsViewArgs.bShowAssets значение true
199 Записывает в StructureDetailsViewArgs.bShowClasses значение true
200 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
202 Объявляет — TSharedRef<FStructOnScope> StructData = MakeShareable(new FStructOnScope(FPerlinNoiseParams::StaticStruct(), (uint8*)PerlinNoiseParams));
204 Объявляет — TSharedRef<IStructureDetailsView> DetailsView = EditModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, StructData);
206 Вызывает MenuBuilder.AddWidget(DetailsView->GetWidget().ToSharedRef(), FText(), true, false)
```

<a id="sym-1061934"></a>

## FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPreChange

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 209 · function

```
void FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Границы Ctags · строки 209–214

```
211 Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("EditProperty", "Edit {0}"), PropertyAboutToChange->GetDisplayNameText()))
213 Вызывает WeakObjectToModify->Modify()
```

<a id="sym-1061935"></a>

## FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPostChange

Source/Editor/MovieSceneTools/Private/Channels/PerlinNoiseChannelInterface.cpp, строка 216 · function

```
void FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 216–219

```
218 Вызывает GEditor->EndTransaction()
```

<a id="sym-1061936"></a>

## UE::MovieScene::RefineCurvePoints

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 11 · function

```
void UE::MovieScene::RefineCurvePoints(const FPiecewiseCurve * InCurve,FFrameRate InFrameRate,double TimeThreshold,double ValueThreshold,TArray<TTuple<double,double>> & InterpolatingPoints)
```

AST · строки 11–52

```
13 Объявляет — const float InterpTimes[] = { 0.25f, 0.5f, 0.6f };
15 Цикл — for (int32 Index = 0; Index < InterpolatingPoints.Num() - 1; ++Index)
17   Объявляет — TTuple<double, double> Lower = InterpolatingPoints[Index];
18   Объявляет — TTuple<double, double> Upper = InterpolatingPoints[Index + 1];
20   Если ((Upper.Get<0>() - Lower.Get<0>()) >= TimeThreshold)
22     Объявляет — bool bSegmentIsLinear = true;
24     Объявляет — TTuple<double, double> Evaluated[UE_ARRAY_COUNT(InterpTimes)] = { TTuple<double, double>(0, 0) };
26     Цикл — for (int32 InterpIndex = 0; InterpIndex < UE_ARRAY_COUNT(InterpTimes); ++InterpIndex)
28       Объявляет — double& EvalTime = Evaluated[InterpIndex].Get<0>();
30       Записывает в EvalTime значение FMath::Lerp(Lower.Get<0>(), Upper.Get<0>(), InterpTimes[InterpIndex])
32       Объявляет — double Value = 0.0;
33       Вызывает InCurve->Evaluate(EvalTime * InFrameRate, Value)
35       Объявляет — const double LinearValue = FMath::Lerp(Lower.Get<1>(), Upper.Get<1>(), InterpTimes[InterpIndex]);
36       Если (bSegmentIsLinear)
38         Записывает в bSegmentIsLinear значение FMath::IsNearlyEqual(Value, LinearValue, ValueThreshold)
41       Записывает в Evaluated[InterpIndex].Get<1>() значение Value
44     Если (!bSegmentIsLinear)
47       Вызывает InterpolatingPoints.Insert(Evaluated, UE_ARRAY_COUNT(Evaluated), Index+1)
48       Операция — --Index
```

<a id="sym-1061937"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 54 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 54–82

```
56 Объявляет — using namespace Interpolation;
58 Объявляет — const FPiecewiseCurve* Curve = CurveAttribute.Get();
59 Объявляет — const FFrameRate FrameRate = FrameRateAttribute.Get();
60 Если (Curve && Curve->Values.Num() > 0)
62   Перебор — for (const FCachedInterpolation& Piece : Curve->Values)
64     Если (Piece.GetRange().Start.Value != MIN_int32)
66       Записывает в MinTime значение Piece.GetRange().Start / FrameRate
67       Выходит из ближайшего цикла или switch — break;
71   Цикл — for (int32 Index = Curve->Values.Num()-1; Index >= 0; --Index)
73     Объявляет — const FCachedInterpolation& Piece = Curve->Values[Index];
75     Если (Piece.GetRange().End.Value != MAX_int32)
77       Записывает в MinTime значение Piece.GetRange().End / FrameRate
78       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1061938"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 84 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 84–108

```
86 Объявляет — using namespace Interpolation;
88 Объявляет — const FPiecewiseCurve* Curve = CurveAttribute.Get();
90 Объявляет — FInterpolationExtents Extents;
92 Если (Curve)
94   Перебор — for (const FCachedInterpolation& Piece : Curve->Values)
96     Если (Piece.GetRange().Start.Value != MIN_int32 && Piece.GetRange().End.Value != MAX_int32)
98       Вызывает Extents.Combine(Piece.ComputeExtents())
103 Если (Extents.IsValid())
105   Записывает в MinValue значение Extents.MinValue
106   Записывает в MaxValue значение Extents.MaxValue
```

<a id="sym-1061939"></a>

## UE::MovieScene::FPiecewiseCurveModel::Evaluate

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 110 · function

```
bool UE::MovieScene::FPiecewiseCurveModel::Evaluate(double InTime,double & OutValue) const
```

AST · строки 110–119

```
112 Если (const FPiecewiseCurve* Curve = CurveAttribute.Get())
114   Объявляет — FFrameRate FrameRate = FrameRateAttribute.Get();
115   Возвращает Curve->Evaluate(InTime * FrameRate, OutValue)
118 Возвращает false
```

<a id="sym-1061940"></a>

## UE::MovieScene::FPiecewiseCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 121 · function

```
void UE::MovieScene::FPiecewiseCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 121–184

```
123 Объявляет — using namespace Interpolation;
125 Объявляет — const FPiecewiseCurve* Curve = CurveAttribute.Get();
126 Объявляет — const FFrameRate FrameRate = FrameRateAttribute.Get();
128 Если (Curve)
130   Объявляет — const double StartTimeSeconds = InScreenSpace.GetInputMin();
131   Объявляет — const double EndTimeSeconds = InScreenSpace.GetInputMax();
132   Объявляет — const double TimeThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerInput());
133   Объявляет — const double ValueThreshold = FMath::Max(0.0001, 1.0 / InScreenSpace.PixelsPerOutput());
136   Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * FrameRate).FloorToFrame();
137   Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * FrameRate).CeilToFrame();
139   Объявляет — const int32 StartingIndex = Algo::UpperBoundBy(Curve->Values, StartFrame, [](const FCachedInterpolation& In){ return In.GetRange().Start; });
140   Объявляет — const int32 EndingIndex = Algo::LowerBoundBy(Curve->Values, EndFrame, [](const FCachedInterpolation& In){ return In.GetRange().Start; });
143   Объявляет — double EvaluatedValue = 0.0;
144   Если (Curve->Evaluate(StartFrame, EvaluatedValue))
146     Вызывает InterpolatingPoints.Add(MakeTuple(StartFrame / FrameRate, EvaluatedValue))
150   Цикл — for (int32 PieceIndex = StartingIndex; PieceIndex < EndingIndex; ++PieceIndex)
152     Объявляет — FCachedInterpolation Interp = Curve->Values[PieceIndex];
154     Если (Interp.GetRange().Start >= StartFrame && Interp.Evaluate(Interp.GetRange().Start, EvaluatedValue))
156       Если (InterpolatingPoints.Num() > 0 && InterpolatingPoints.Last().Get<0>() != Interp.GetRange().Start / FrameRate)
158         Вызывает InterpolatingPoints.Add(MakeTuple(Interp.GetRange().Start / FrameRate, EvaluatedValue))
161     Если (Interp.GetRange().End <= EndFrame && Interp.Evaluate(Interp.GetRange().End, EvaluatedValue))
163       Если (InterpolatingPoints.Num() > 0 && InterpolatingPoints.Last().Get<0>() != Interp.GetRange().End / FrameRate)
165         Вызывает InterpolatingPoints.Add(MakeTuple(Interp.GetRange().End / FrameRate, EvaluatedValue))
171   Если (Curve->Evaluate(EndFrame, EvaluatedValue))
173     Вызывает InterpolatingPoints.Add(MakeTuple(EndFrame / FrameRate, EvaluatedValue))
176   Объявляет — int32 OldSize = InterpolatingPoints.Num();
177   Тело цикла — do
179     Записывает в OldSize значение InterpolatingPoints.Num()
180     Вызывает RefineCurvePoints(Curve, FrameRate, TimeThreshold, ValueThreshold, InterpolatingPoints)
177   Условие продолжения — (OldSize != InterpolatingPoints.Num())
```

<a id="sym-1061941"></a>

## UE::MovieScene::FPiecewiseCurveModel::DrawCurve::__anon09cd03b30102

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 139 · function

```
UE::MovieScene::FPiecewiseCurveModel::DrawCurve::__anon09cd03b30102(const FCachedInterpolation& In)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает In.GetRange().Start
```

<a id="sym-1061942"></a>

## UE::MovieScene::FPiecewiseCurveModel::DrawCurve::__anon09cd03b30202

Source/Editor/MovieSceneTools/Private/Channels/PiecewiseCurveModel.cpp, строка 140 · function

```
UE::MovieScene::FPiecewiseCurveModel::DrawCurve::__anon09cd03b30202(const FCachedInterpolation& In)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Возвращает In.GetRange().Start
```

<a id="sym-1061943"></a>

## SCurveEditorEventChannelView::Construct

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 34 · function

```
void SCurveEditorEventChannelView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 34–43

```
36 Записывает в bFixedOutputBounds значение true
37 Записывает в bAllowModelViewTransforms значение false
38 Записывает в OutputMin значение -0.5
39 Записывает в OutputMax значение 0.5
40 Записывает в SortBias значение 25
42 Вызывает SInteractiveCurveEditorView::Construct(InArgs, InCurveEditor)
```

<a id="sym-1061944"></a>

## SCurveEditorEventChannelView::ComputeDesiredSize

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 45 · function

```
FVector2D SCurveEditorEventChannelView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 45–48

```
47 Возвращает FVector2D(100.f, TrackHeight * (CurveInfoByID.Num()))
```

<a id="sym-1061945"></a>

## SCurveEditorEventChannelView::GetGridLinesY

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 50 · function

```
void SCurveEditorEventChannelView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-1061946"></a>

## SCurveEditorEventChannelView::Tick

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 53 · function

```
void SCurveEditorEventChannelView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 53–75

```
55 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
56 Если (!CurveEditor)
58   Завершает вызов без значения
61 Объявляет — double Count = 0.0;
62 Цикл — for (auto It = CurveInfoByID.CreateIterator(); It; ++It)
64   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
65   Если (ensureAlways(Curve))
67     Записывает в It->Value.ViewToCurveTransform значение FTransform2d(FVector2D(0.f, Count))
70   Обновляет Count операцией += с 1.0
73 Записывает в OutputMin значение OutputMax - FMath::Max(Count, 1e-10)
74 Вызывает SInteractiveCurveEditorView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1061947"></a>

## SCurveEditorEventChannelView::PaintView

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 77 · function

```
void SCurveEditorEventChannelView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 77–89

```
79 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
80 Если (CurveEditor)
82   Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
84   Вызывает DrawBackground(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
85   Вызывает DrawLabels(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
86   Вызывает DrawGridLines(CurveEditor.ToSharedRef(), AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
87   Вызывает DrawCurves(CurveEditor.ToSharedRef(), AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
```

<a id="sym-1061948"></a>

## SCurveEditorEventChannelView::DrawLabels

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorEventChannelView.cpp, строка 91 · function

```
void SCurveEditorEventChannelView::DrawLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 91–165

```
93 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
94 Если (!CurveEditor)
96   Завершает вызов без значения
99 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
102 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
105 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
107 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
109 Объявляет — const FCurveEditorScreenSpaceV ViewSpace = GetViewSpace();
111 Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
113   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
114   Если (!ensureAlways(Curve))
116     Переходит к следующей итерации — continue;
119   Объявляет — const int32 CurveIndex = static_cast<int32>(It->Value.ViewToCurveTransform.GetTranslation().Y);
121   Объявляет — const FCurveEditorScreenSpaceV CurveSpace = ViewSpace.ToCurveSpace(It->Value.ViewToCurveTransform);
122   Объявляет — const float LaneTop = CurveSpace.ValueToScreen(0.0) - TrackHeight*.5f;
125   Объявляет — FLinearColor CurveColor = Curve->GetColor();
128   Если (CurveIndex%2)
130     Объявляет — static FLinearColor ZebraTint = FLinearColor::White.CopyWithNewOpacity(0.01f);
131     Если (CurveColor == FLinearColor::White)
133       Записывает в CurveColor значение ZebraTint
135     Иначе
137       Записывает в CurveColor значение CurveColor * (1.f - ZebraTint.A) + ZebraTint * ZebraTint.A
141   Если (CurveColor != FLinearColor::White)
143     Объявляет — const FPaintGeometry BoxGeometry = AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.GetLocalSize().X, TrackHeight), FSlateLayoutTransform(FVector2D(0.f, LaneTop)) );
148     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Background, BoxGeometry, WhiteBrush, DrawEffects, CurveColor)
153   Объявляет — const FText Label = Curve->GetLongDisplayName();
155   Объявляет — const FVector2D TextSize = FontMeasure->Measure(Label, FontInfo);
156   Объявляет — const FVector2D Position(LocalSize.X - TextSize.X - CurveViewConstants::CurveLabelOffsetX, LaneTop + (TrackHeight - TextSize.Y)*.5f);
158   Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry( FSlateLayoutTransform(Position) );
162   Вызывает FSlateDrawElement::MakeText(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Labels, LabelGeometry, Label, FontInfo, DrawEffects, FLinearColor::White)
```

<a id="sym-1061949"></a>

## SCurveEditorKeyBarView::Construct

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 40 · function

```
void SCurveEditorKeyBarView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 40–50

```
42 Записывает в bFixedOutputBounds значение true
43 Записывает в bAllowModelViewTransforms значение false
45 Записывает в OutputMin значение -0.5
46 Записывает в OutputMax значение 0.5
47 Записывает в SortBias значение 25
49 Вызывает SInteractiveCurveEditorView::Construct(InArgs, InCurveEditor)
```

<a id="sym-1061950"></a>

## SCurveEditorKeyBarView::ComputeDesiredSize

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 52 · function

```
FVector2D SCurveEditorKeyBarView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 52–55

```
54 Возвращает FVector2D(100.f, TrackHeight * (CurveInfoByID.Num()))
```

<a id="sym-1061951"></a>

## SCurveEditorKeyBarView::GetGridLinesY

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 57 · function

```
void SCurveEditorKeyBarView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-1061952"></a>

## SCurveEditorKeyBarView::Tick

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 60 · function

```
void SCurveEditorKeyBarView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 60–82

```
62 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
63 Если (!CurveEditor)
65   Завершает вызов без значения
68 Объявляет — double Count = 0.0;
69 Цикл — for (auto It = CurveInfoByID.CreateIterator(); It; ++It)
71   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
72   Если (ensureAlways(Curve))
74     Записывает в It->Value.ViewToCurveTransform значение FTransform2d(FVector2D(0.f, Count))
77   Обновляет Count операцией += с 1.0
80 Записывает в OutputMin значение OutputMax - FMath::Max(Count, 1e-10)
81 Вызывает SInteractiveCurveEditorView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1061953"></a>

## SCurveEditorKeyBarView::PaintView

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 84 · function

```
void SCurveEditorKeyBarView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 84–96

```
86 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
87 Если (CurveEditor)
89   Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
91   Вызывает DrawBackground(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
92   Вызывает DrawLabels(AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
93   Вызывает DrawGridLines(CurveEditor.ToSharedRef(), AllottedGeometry, OutDrawElements, BaseLayerId, DrawEffects)
94   Вызывает DrawCurves(CurveEditor.ToSharedRef(), AllottedGeometry, MyCullingRect, OutDrawElements, BaseLayerId, InWidgetStyle, DrawEffects)
```

<a id="sym-1061954"></a>

## SCurveEditorKeyBarView::DrawLabels

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 98 · function

```
void SCurveEditorKeyBarView::DrawLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

AST · строки 98–226

```
100 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
101 Если (!CurveEditor)
103   Завершает вызов без значения
106 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
109 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
112 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
114 Объявляет — const FVector2D LocalSize(AllottedGeometry.GetLocalSize().X, TrackHeight);
116 Объявляет — double InputMin = 0, InputMax = 1;
117 Вызывает GetInputBounds(InputMin, InputMax)
119 Объявляет — const FCurveEditorScreenSpace ViewSpace = GetViewSpace();
121 Цикл — for (auto It = CurveInfoByID.CreateConstIterator(); It; ++It)
123   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(It.Key());
124   Если (!ensureAlways(Curve))
126     Переходит к следующей итерации — continue;
129   Объявляет — const int32 CurveIndex = static_cast<int32>(It->Value.ViewToCurveTransform.GetTranslation().Y);
131   Объявляет — const FCurveEditorScreenSpace CurveSpace = GetCurveSpace(It.Key());
132   Объявляет — const float LaneTop = CurveSpace.ValueToScreen(0.0) - TrackHeight*.5f;
135   Объявляет — FKeyBarCurveModel* KeyBarCurveModel = static_cast<FKeyBarCurveModel*>(Curve);
136   Если (KeyBarCurveModel)
138     Объявляет — TArray<FKeyBarCurveModel::FBarRange> Ranges = KeyBarCurveModel->FindRanges();
139     Объявляет — int32 LastLabelPos = -1;
140     Цикл — for (int32 Index = 0;Index < Ranges.Num(); ++Index)
142       Объявляет — const FKeyBarCurveModel::FBarRange& Range = Ranges[Index];
144       Объявляет — double LowerSeconds = Range.Range.HasLowerBound() ? Range.Range.GetLowerBoundValue() : InputMin;
145       Объявляет — double UpperSeconds = Range.Range.HasUpperBound() ? Range.Range.GetUpperBoundValue() : InputMax;
147       Если (UpperSeconds == LowerSeconds)
149         Записывает в UpperSeconds значение InputMax
152       Объявляет — const bool bOutsideUpper = (Index != Ranges.Num() - 1) && UpperSeconds < InputMin;
153       Если (LowerSeconds > InputMax || bOutsideUpper)
155         Переходит к следующей итерации — continue;
158       Объявляет — FLinearColor CurveColor = Range.Color;
161       Если (CurveIndex % 2)
163         Объявляет — static FLinearColor ZebraTint = FLinearColor::White.CopyWithNewOpacity(0.01f);
164         Если (CurveColor == FLinearColor::White)
166           Записывает в CurveColor значение ZebraTint
168         Иначе
170           Записывает в CurveColor значение CurveColor * (1.f - ZebraTint.A) + ZebraTint * ZebraTint.A
175       Если (CurveColor != FLinearColor::White)
177         Объявляет — FPaintGeometry BoxGeometry;
178         Если (Range.bRangeIsInfinite)
180           Объявляет — const double LowerSecondsForBox = Index == 0 ? InputMin : FMath::Max<double>(InputMin, LowerSeconds);
181           Объявляет — const double BoxPos = CurveSpace.SecondsToScreen(LowerSecondsForBox);
182           Записывает в BoxGeometry значение AllottedGeometry.ToPaintGeometry( LocalSize, FSlateLayoutTransform(FVector2D(BoxPos, LaneTop)) )
187         Иначе
189           Объявляет — const double LowerSecondsForBox = FMath::Max<double>(InputMin, LowerSeconds);
190           Объявляет — const double UpperSecondsForBox = FMath::Min<double>(InputMax, UpperSeconds);
191           Объявляет — const double BoxPos = CurveSpace.SecondsToScreen(LowerSecondsForBox);
192           Объявляет — const double BoxEnd = CurveSpace.SecondsToScreen(UpperSecondsForBox);
193           Объявляет — const FVector2D OurLocalSize(BoxEnd - BoxPos, LocalSize.Y);
195           Записывает в BoxGeometry значение AllottedGeometry.ToPaintGeometry( OurLocalSize, FSlateLayoutTransform(FVector2D(BoxPos, LaneTop)) )
201         Вызывает FSlateDrawElement::MakeBox(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Background, BoxGeometry, WhiteBrush, DrawEffects, CurveColor)
205       Объявляет — const double LowerSecondsForLabel = (InputMin > LowerSeconds) ? InputMin : LowerSeconds;
206       Объявляет — double LabelPos = CurveSpace.SecondsToScreen(LowerSecondsForLabel) + 10;
208       Объявляет — const FText Label = FText::FromName(Range.Name);
209       Объявляет — const FVector2D TextSize = FontMeasure->Measure(Label, FontInfo);
210       Если (Index > 0)
212         Записывает в LabelPos значение (LabelPos < LastLabelPos) ? LastLabelPos + 5 : LabelPos
214       Записывает в LastLabelPos значение LabelPos + TextSize.X + 15
215       Объявляет — const FVector2D Position(LabelPos, LaneTop + (TrackHeight - TextSize.Y) * .5f);
217       Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry( FSlateLayoutTransform(Position) );
221       Вызывает FSlateDrawElement::MakeText(OutDrawElements, BaseLayerId + CurveViewConstants::ELayerOffset::Labels, LabelGeometry, Label, FontInfo, DrawEffects, FLinearColor::White)
```

<a id="sym-1061955"></a>

## SCurveEditorKeyBarView::BuildContextMenu

Source/Editor/MovieSceneTools/Private/Channels/SCurveEditorKeyBarView.cpp, строка 228 · function

```
void SCurveEditorKeyBarView::BuildContextMenu(FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

AST · строки 228–243

```
230 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
231 Если (!CurveEditor)
233   Завершает вызов без значения
235 Объявляет — int32 NumSelectedKeys = CurveEditor->GetSelection().Count();
237 Объявляет — FCurveModel* Curve = HoveredCurveID.IsSet() ? CurveEditor->FindCurve(HoveredCurveID.GetValue()) : nullptr;
238 Объявляет — FKeyBarCurveModel* KeyBarCurveModel = static_cast<FKeyBarCurveModel*>(Curve);
239 Если (KeyBarCurveModel)
241   Вызывает KeyBarCurveModel->BuildContextMenu(*CurveEditor,MenuBuilder, ClickedPoint)
```

<a id="sym-1061956"></a>

## FTimeWarpChannelCurveModel::FTimeWarpChannelCurveModel

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 10 · function

```
FTimeWarpChannelCurveModel::FTimeWarpChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 10–13

```
11 Инициализирует — : FDoubleChannelCurveModel(InChannel, InOwningSection, InOwningObject, InWeakSequencer)
12 Пустое тело функции.
```

<a id="sym-1061957"></a>

## FTimeWarpChannelCurveModel::GetOwningObjectOrOuter

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 15 · function

```
UObject * FTimeWarpChannelCurveModel::GetOwningObjectOrOuter(UClass * Class) const
```

AST · строки 15–32

```
17 Если (UObject* Result = FDoubleChannelCurveModel::GetOwningObjectOrOuter(Class))
19   Возвращает Result
24 Если (UMovieSceneSection* Section = WeakSection.Get())
26   Если (Class && Section->IsA(Class))
28     Возвращает Section
31 Возвращает nullptr
```

<a id="sym-1061958"></a>

## FTimeWarpChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 35 · function

```
void FTimeWarpChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 35–92

```
37 Объявляет — FCurveAttributes FinalAttributes = InCurveAttributes;
39 Объявляет — const FMovieSceneTimeWarpChannel* Channel = static_cast<const FMovieSceneTimeWarpChannel*>(GetChannelHandle().Get());
42 Если (Channel && Channel->Domain == UE::MovieScene::ETimeWarpChannelDomain::PlayRate)
44   Объявляет — FCurveAttributes ExistingAttributes;
45   Вызывает GetCurveAttributes(ExistingAttributes)
47   Если (InCurveAttributes.HasPreExtrapolation())
49     Выбор ветви — switch (InCurveAttributes.GetPreExtrapolation())
51       Ветка RCCE_Cycle
52       Ветка RCCE_CycleWithOffset
53       Ветка RCCE_Oscillate
54         Если (ExistingAttributes.HasPreExtrapolation())
56           Вызывает FinalAttributes.SetPreExtrapolation(ExistingAttributes.GetPreExtrapolation())
58         Иначе
60           Вызывает FinalAttributes.SetPreExtrapolation(RCCE_None)
62         Выходит из ближайшего цикла или switch — break;
63       Ветка default
64         Выходит из ближайшего цикла или switch — break;
69   Если (InCurveAttributes.HasPostExtrapolation())
71     Выбор ветви — switch (InCurveAttributes.GetPostExtrapolation())
73       Ветка RCCE_Cycle
74       Ветка RCCE_CycleWithOffset
75       Ветка RCCE_Oscillate
76         Если (ExistingAttributes.HasPostExtrapolation())
78           Вызывает FinalAttributes.SetPostExtrapolation(ExistingAttributes.GetPostExtrapolation())
80         Иначе
82           Вызывает FinalAttributes.SetPostExtrapolation(RCCE_None)
84         Выходит из ближайшего цикла или switch — break;
85       Ветка default
86         Выходит из ближайшего цикла или switch — break;
91 Вызывает FDoubleChannelCurveModel::SetCurveAttributes(FinalAttributes)
```

<a id="sym-1061959"></a>

## FTimeWarpChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 95 · function

```
void FTimeWarpChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

Передаёт управление FDoubleChannelCurveModel::GetCurveAttributes с аргументами OutCurveAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает FDoubleChannelCurveModel::GetCurveAttributes(OutCurveAttributes)
```

<a id="sym-1061960"></a>

## FTimeWarpChannelCurveModel::AllocateAxes

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 101 · function

```
void FTimeWarpChannelCurveModel::AllocateAxes(FCurveEditor * InCurveEditor,TSharedPtr<FCurveEditorAxis> & OutHorizontalAxis,TSharedPtr<FCurveEditorAxis> & OutVerticalAxis) const
```

AST · строки 101–109

```
103 Объявляет — FMovieSceneTimeWarpChannel* Channel = static_cast<FMovieSceneTimeWarpChannel*>(GetChannelHandle().Get());
105 Если (Channel && Channel->Domain == UE::MovieScene::ETimeWarpChannelDomain::Time)
107   Записывает в OutVerticalAxis значение InCurveEditor->FindAxis("FocusedSequenceTime")
```

<a id="sym-1061961"></a>

## FTimeWarpChannelCurveModel::MakeChildCurves

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 112 · function

```
void FTimeWarpChannelCurveModel::MakeChildCurves(TArray<TUniquePtr<FCurveModel>> & OutChildCurves) const
```

AST · строки 112–152

```
114 Объявляет — using namespace UE::MovieScene;
116 Объявляет — const FMovieSceneChannelMetaData* MetaData = GetChannelHandle().GetMetaData();
117 Если (!MetaData)
119   Завершает вызов без значения
122 Объявляет — UMovieScenePlayRateCurve* Owner = Cast<UMovieScenePlayRateCurve>(MetaData->WeakOwningObject.Get());
123 Если (!Owner)
125   Завершает вызов без значения
128 Операция — struct FTimeDomainPiecewiseCurveModel : FPiecewiseCurveModel { void AllocateAxes(FCurveEditor* InCurveEditor, TSharedPtr<FCurveEditorAxis>& OutHorizontalAxis, TSharedPtr<FCurveEditorAxis>& OutVerticalAxis) const { OutVerticalAxis = InCurveEditor->FindAxis("FocusedSequenceTime"); } }
136 Объявляет — TUniquePtr<FTimeDomainPiecewiseCurveModel> Model = MakeUnique<FTimeDomainPiecewiseCurveModel>();
138 Объявляет — UMovieSceneSequence* Sequence = Owner->GetTypedOuter<UMovieSceneSequence>();
139 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
141 Записывает в Model->CurveAttribute значение MakeAttributeLambda([Owner]{ return &Owner->GetTimeWarpCurve(); })
142 Записывает в Model->FrameRateAttribute значение MovieScene ? MovieScene->GetTickResolution() : FFrameRate()
143 Если (MetaData->bRelativeToSection)
145   Записывает в Model->CurveTransformAttribute значение MakeAttributeLambda([this]{ return this->GetCurveTransform(); })
147 Вызывает Model->SetColor(FLinearColor::White)
148 Вызывает Model->SetThickness(2.f)
149 Вызывает Model->SetDashLength(5.f)
151 Вызывает OutChildCurves.Add(MoveTemp(Model))
```

<a id="sym-1061962"></a>

## FTimeWarpChannelCurveModel::MakeChildCurves::FTimeDomainPiecewiseCurveModel::AllocateAxes

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 130 · function

```
void FTimeWarpChannelCurveModel::MakeChildCurves::FTimeDomainPiecewiseCurveModel::AllocateAxes(FCurveEditor * InCurveEditor,TSharedPtr<FCurveEditorAxis> & OutHorizontalAxis,TSharedPtr<FCurveEditorAxis> & OutVerticalAxis) const
```

AST · строки 130–133

```
132 Записывает в OutVerticalAxis значение InCurveEditor->FindAxis("FocusedSequenceTime")
```

<a id="sym-1061963"></a>

## FTimeWarpChannelCurveModel::MakeChildCurves::__anon76bf45370102

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 141 · function

```
FTimeWarpChannelCurveModel::MakeChildCurves::__anon76bf45370102
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [Owner]
141 Возвращает &Owner->GetTimeWarpCurve()
```

<a id="sym-1061964"></a>

## FTimeWarpChannelCurveModel::MakeChildCurves::__anon76bf45370202

Source/Editor/MovieSceneTools/Private/Channels/TimeWarpChannelCurveModel.cpp, строка 145 · function

```
FTimeWarpChannelCurveModel::MakeChildCurves::__anon76bf45370202
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Возвращает this->GetCurveTransform()
```

<a id="sym-1061965"></a>

## FConditionClassFilter::IsClassAllowed

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 39 · function

```
bool FConditionClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 39–55

```
41 Если (InClass && InClass->IsChildOf(UMovieSceneCondition::StaticClass()))
44   Если (InClass == UMovieSceneDirectorBlueprintCondition::StaticClass())
46     Возвращает false
49   Если (MovieScene.IsValid())
51     Возвращает MovieScene->IsConditionClassAllowed(InClass)
54 Возвращает false
```

<a id="sym-1061966"></a>

## FConditionClassFilter::IsUnloadedClassAllowed

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 57 · function

```
bool FConditionClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 57–68

```
59 Объявляет — const UClass* NativeParent = InBlueprint->GetNativeParent();
60 Если (NativeParent && NativeParent->IsChildOf(UMovieSceneCondition::StaticClass()))
62   Если (MovieScene.IsValid())
64     Возвращает MovieScene->IsConditionClassAllowed(NativeParent)
67 Возвращает false
```

<a id="sym-1061967"></a>

## FMovieSceneConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 71 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneConditionCustomization::MakeInstance()
```

AST · строки 71–75

```
73 Объявляет — TSharedRef<FMovieSceneConditionCustomization> Instance = MakeShared<FMovieSceneConditionCustomization>();
74 Возвращает Instance
```

<a id="sym-1061968"></a>

## FMovieSceneConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 77 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneConditionCustomization::MakeInstance(TWeakObjectPtr<UMovieSceneSequence> InMovieSceneSequence,const TWeakPtr<ISequencer> Sequencer)
```

AST · строки 77–83

```
79 Объявляет — TSharedRef<FMovieSceneConditionCustomization> Instance = MakeShared<FMovieSceneConditionCustomization>();
80 Записывает в Instance->Sequence значение InMovieSceneSequence
81 Записывает в Instance->Sequencer значение Sequencer
82 Возвращает Instance
```

<a id="sym-1061969"></a>

## FMovieSceneConditionCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 85 · function

```
void FMovieSceneConditionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 85–173

```
87 Записывает в ConditionContainerPropertyHandle значение InPropertyHandle
89 Если (!Sequencer.IsValid())
91   Вызывает ConditionContainerPropertyHandle->MarkHiddenByCustomization()
92   Завершает вызов без значения
95 Записывает в ConditionPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneConditionContainer, Condition))
97 Если (!Sequence.IsValid())
99   Записывает в Sequence значение GetCommonSequence()
102 Если (!Track.IsValid())
104   Записывает в Track значение GetCommonTrack()
107 Объявляет — TStrongObjectPtr<UMovieSceneSequence> SequencePtr = Sequence.Pin();
108 Объявляет — TStrongObjectPtr<UMovieSceneTrack> TrackPtr = Track.Pin();
109 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
112 Если (!SequencePtr.IsValid() || !SequencePtr->GetMovieScene()->IsConditionClassAllowed(UMovieSceneCondition::StaticClass()) || (TrackPtr.IsValid() && SequencerPtr.IsValid() && !SequencerPtr->TrackSupportsConditions(TrackPtr.Get())))
116   Вызывает ConditionContainerPropertyHandle->MarkHiddenByCustomization()
117   Завершает вызов без значения
120 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
122 Операция — HeaderRow .NameContent() [ ConditionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5) .VAlign(VAlign_Center) [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &FMovieSceneConditionCustomization::GenerateConditionPicker) .ContentPadding(0.0f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &FMovieSceneConditionCustomization::GetDisplayValueIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FMovieSceneConditionCustomization::GetDisplayValueAsString) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate::CreateSP(this, &FMovieSceneConditionCustomization::OnUseSelected), LOCTEXT("UseSelectedConditionClass", "Use Selected Condition Class in Content Browser"), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMovieSceneConditionCustomization::CanUseSelectedAsset))) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FMovieSceneConditionCustomization::OnBrowseTo), LOCTEXT("BrowseToConditionClass", "Browse To Condition Class in Content Browser"), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FMovieSceneConditionCustomization::CanBrowseToAsset))) ] ]
```

<a id="sym-1061970"></a>

## FMovieSceneConditionCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 175 · function

```
void FMovieSceneConditionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 175–217

```
177 Если (!Sequencer.IsValid())
179   Завершает вызов без значения
183 Если (!Sequence.IsValid() || !Sequence->GetMovieScene()->IsConditionClassAllowed(UMovieSceneCondition::StaticClass()) || (Track.IsValid() && !Track->SupportsConditions()))
185   Завершает вызов без значения
189 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildBuilder.GetParentCategory().GetParentLayout();
194 Записывает в DetailsView значение LayoutBuilder.GetDetailsViewSharedPtr()
198 Объявляет — uint32 NumChildren;
199 Вызывает ConditionPropertyHandle->GetNumChildren(NumChildren)
202 Если (NumChildren == 1)
204   Объявляет — TSharedRef<IPropertyHandle> ObjectHandle = ConditionPropertyHandle->GetChildHandle(0).ToSharedRef();
205   Объявляет — TArray<void*> ConditionRawArray;
206   Вызывает ObjectHandle->AccessRawData(ConditionRawArray)
207   Если (ConditionRawArray.Num() > 0)
209     Объявляет — UMovieSceneCondition* Condition = reinterpret_cast<UMovieSceneCondition*>(ConditionRawArray[0]);
211     Объявляет — TArray<UObject*> ObjectArray;
212     Вызывает ObjectArray.Add(Condition)
213     Объявляет — IDetailPropertyRow* ExternalRow = ChildBuilder.AddExternalObjects(ObjectArray, FAddPropertyParams().HideRootObjectNode(true).AllowChildren(true));
```

<a id="sym-1061971"></a>

## FMovieSceneConditionCustomization::GetDisplayValueAsString

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 219 · function

```
FText FMovieSceneConditionCustomization::GetDisplayValueAsString() const
```

AST · строки 219–231

```
221 Объявляет — UObject* CurrentValue = NULL;
222 Объявляет — FPropertyAccess::Result Result = ConditionPropertyHandle->GetValue(CurrentValue);
223 Если (Result == FPropertyAccess::Success && CurrentValue != NULL)
225   Возвращает CurrentValue->GetClass()->GetDisplayNameText()
227 Иначе
229   Возвращает LOCTEXT("ConditionNone", "None")
```

<a id="sym-1061972"></a>

## FMovieSceneConditionCustomization::GetDisplayValueIcon

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 233 · function

```
const FSlateBrush * FMovieSceneConditionCustomization::GetDisplayValueIcon() const
```

AST · строки 233–243

```
235 Объявляет — UObject* CurrentValue = nullptr;
236 Объявляет — FPropertyAccess::Result Result = ConditionPropertyHandle->GetValue(CurrentValue);
237 Если (Result == FPropertyAccess::Success && CurrentValue != nullptr)
239   Возвращает FSlateIconFinder::FindIconBrushForClass(CurrentValue->GetClass())
242 Возвращает nullptr
```

<a id="sym-1061973"></a>

## FMovieSceneConditionCustomization::FillConditionClassSubMenu

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 246 · function

```
void FMovieSceneConditionCustomization::FillConditionClassSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 246–313

```
248 Если (UMovieScene* MovieScene = Sequence.IsValid() ? Sequence->GetMovieScene() : nullptr)
252   Если (MovieScene->IsConditionClassAllowed(UMovieSceneDirectorBlueprintCondition::StaticClass()))
255     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConditionAddNewBlueprintCondition", "Create new Condition Blueprint Class"), LOCTEXT("ConditionAddNewBlueprintConditionTooltip", "Creates a new condition blueprint asset"), FSlateIcon(), FUIAction(FExecuteAction::CreateSPLambda(this, [SharedThis=StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]() { FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools"); if (SharedThis->Sequence.IsValid()) { FString NewConditionPath = SharedThis->Sequence->GetPathName(); FString NewConditionName = SharedThis->Sequence->GetName() + TEXT("_Condition"); AssetToolsModule.Get().CreateUniqueAssetName(NewConditionPath + TEXT("/") + NewConditionName, TEXT(""), NewConditionPath, NewConditionName); const FScopedTransaction Transaction(LOCTEXT("CreateConditionAsset", "Create Condition Asset")); UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewConditionClass", "Create New Condition Class"), UMovieSceneCondition::StaticClass(), NewConditionName); if (Blueprint != NULL && Blueprint->GeneratedClass) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); // Implement the EvaluateCondition function UFunction* OverrideFunc = FindUField<UFunction>(UMovieSceneCondition::StaticClass(), GET_FUNCTION_NAME_CHECKED(UMovieSceneCondition, BP_EvaluateCondition)); check(OverrideFunc); Blueprint->Modify(); // Implement the function graph UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, TEXT("BP_EvaluateCondition"), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass()); FBlueprintEditorUtils::AddFunctionGraph(Blueprint, NewGraph, /*bIsUserCreated=*/ false, UMovieSceneCondition::StaticClass()); NewGraph->Modify(); FKismetEditorUtilities::CompileBlueprint(Blueprint); // Set the property to the newly created class PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), Blueprint->GeneratedClass); SharedThis->PropertyUtilities->ForceRefresh(); FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph); } } } )))
297 Вызывает MenuBuilder.BeginSection(TEXT("ChooseConditionClass"), LOCTEXT("ChooseConditionClass", "Choose Condition Class"))
299 Объявляет — TSharedPtr<FConditionClassFilter> ConditionClassFilter = nullptr;
300 Если (UMovieScene* MovieScene = Sequence.IsValid() ? Sequence->GetMovieScene() : nullptr)
302   Записывает в ConditionClassFilter значение MakeShared<FConditionClassFilter>()
303   Записывает в ConditionClassFilter->MovieScene значение MovieScene
306 Вызывает MenuBuilder.AddWidget(PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker(ConditionPropertyHandle.ToSharedRef(), FOnClassPicked::CreateSPLambda(this, [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())](UClass* Class) { FSlateApplication::Get().DismissMenuByWidget(SharedThis->OpenMenuWidget.ToSharedRef()); SharedThis->PropertyUtilities->ForceRefresh(); }), ConditionClassFilter), FText::GetEmpty(), true)
312 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1061974"></a>

## FMovieSceneConditionCustomization::FillConditionClassSubMenu::__anona483019b0102

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 260 · function

```
FMovieSceneConditionCustomization::FillConditionClassSubMenu::__anona483019b0102()
```

Лямбда AST · строки 260–292

```
259 Захват лямбды — [SharedThis=StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]
261 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
263 Если (SharedThis->Sequence.IsValid())
265   Объявляет — FString NewConditionPath = SharedThis->Sequence->GetPathName();
266   Объявляет — FString NewConditionName = SharedThis->Sequence->GetName() + TEXT("_Condition");
267   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewConditionPath + TEXT("/") + NewConditionName, TEXT(""), NewConditionPath, NewConditionName)
269   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateConditionAsset", "Create Condition Asset"));
270   Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewConditionClass", "Create New Condition Class"), UMovieSceneCondition::StaticClass(), NewConditionName);
272   Если (Blueprint != NULL && Blueprint->GeneratedClass)
274     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
278     Объявляет — UFunction* OverrideFunc = FindUField<UFunction>(UMovieSceneCondition::StaticClass(), GET_FUNCTION_NAME_CHECKED(UMovieSceneCondition, BP_EvaluateCondition));
279     Вызывает check(OverrideFunc)
280     Вызывает Blueprint->Modify()
282     Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, TEXT("BP_EvaluateCondition"), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
283     Вызывает FBlueprintEditorUtils::AddFunctionGraph(Blueprint, NewGraph, /*bIsUserCreated=*/ false, UMovieSceneCondition::StaticClass())
284     Вызывает NewGraph->Modify()
285     Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
287     Вызывает PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), Blueprint->GeneratedClass)
288     Вызывает SharedThis->PropertyUtilities->ForceRefresh()
289     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph)
```

<a id="sym-1061975"></a>

## FMovieSceneConditionCustomization::FillConditionClassSubMenu::__anona483019b0202

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 307 · function

```
FMovieSceneConditionCustomization::FillConditionClassSubMenu::__anona483019b0202(UClass* Class)
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]
308 Вызывает FSlateApplication::Get().DismissMenuByWidget(SharedThis->OpenMenuWidget.ToSharedRef())
309 Вызывает SharedThis->PropertyUtilities->ForceRefresh()
```

<a id="sym-1061976"></a>

## FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 315 · function

```
void FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 315–357

```
317 Если (Sequence.IsValid())
319   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateEndpoint_Text", "Create New Condition Endpoint"), LOCTEXT("CreateEndpoint_Tooltip", "Creates a new condition endpoint in this sequence's blueprint."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateEventBinding"), FUIAction( FExecuteAction::CreateSPLambda(this, [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]() { UMovieSceneSequence* ThisSequence = SharedThis->Sequence.Get(); if (ThisSequence) { const FScopedTransaction Transaction(LOCTEXT("CreateNewConditionEndpoint", "Create New Condition Endpoint")); ThisSequence->Modify(); SharedThis->ConditionPropertyHandle->NotifyPreChange(); // Create a new director blueprint condition and set it in the details view. Use 'interactive change' so we don't early fire the property finished changing event and reset the details view mid-change
						PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), UMovieSceneDirectorBlueprintCondition::StaticClass(), EPropertyValueSetFlags::InteractiveChange);
						TSharedPtr<IPropertyHandle> DirectorBlueprintConditionHandle = SharedThis->ConditionPropertyHandle->GetChildHandle(TEXT("DirectorBlueprintConditionData"));
						TSharedPtr<FMovieSceneDirectorBlueprintConditionCustomization> BlueprintConditionCustomization = FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(ThisSequence->GetMovieScene(), DirectorBlueprintConditionHandle, SharedThis->PropertyUtilities);
						BlueprintConditionCustomization->CreateEndpoint();
						SharedThis->ConditionPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet);
						SharedThis->PropertyUtilities->NotifyFinishedChangingProperties(FPropertyChangedEvent(SharedThis->ConditionPropertyHandle->GetProperty()));
						// Extra end transaction because we use 'Interactive Change' in the CreateNewInstance call GEditor->EndTransaction(); SharedThis->PropertyUtilities->ForceRefresh(); } } ) ))
348   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CreateQuickBinding_Text", "Quick Bind"), LOCTEXT("CreateQuickBinding_Tooltip", "Shows a list of functions in this sequence's blueprint that can be used for conditions."), FNewMenuDelegate::CreateSP(this, &FMovieSceneConditionCustomization::PopulateQuickBindSubMenu), false /* bInOpenSubMenuOnClick */, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateQuickBinding"), false /* bInShouldWindowAfterMenuSelection */ )
```

<a id="sym-1061977"></a>

## FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu::__anona483019b0302

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 325 · function

```
FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu::__anona483019b0302()
```

Лямбда AST · строки 325–344

```
324 Захват лямбды — [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]
326 Объявляет — UMovieSceneSequence* ThisSequence = SharedThis->Sequence.Get();
327 Если (ThisSequence)
329   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewConditionEndpoint", "Create New Condition Endpoint"));
331   Вызывает ThisSequence->Modify()
332   Вызывает SharedThis->ConditionPropertyHandle->NotifyPreChange()
334   Вызывает PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), UMovieSceneDirectorBlueprintCondition::StaticClass(), EPropertyValueSetFlags::InteractiveChange)
335   Объявляет — TSharedPtr<IPropertyHandle> DirectorBlueprintConditionHandle = SharedThis->ConditionPropertyHandle->GetChildHandle(TEXT("DirectorBlueprintConditionData"));
336   Объявляет — TSharedPtr<FMovieSceneDirectorBlueprintConditionCustomization> BlueprintConditionCustomization = FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(ThisSequence->GetMovieScene(), DirectorBlueprintConditionHandle, SharedThis->PropertyUtilities);
337   Вызывает BlueprintConditionCustomization->CreateEndpoint()
338   Вызывает SharedThis->ConditionPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
339   Вызывает SharedThis->PropertyUtilities->NotifyFinishedChangingProperties(FPropertyChangedEvent(SharedThis->ConditionPropertyHandle->GetProperty()))
341   Вызывает GEditor->EndTransaction()
342   Вызывает SharedThis->PropertyUtilities->ForceRefresh()
```

<a id="sym-1061978"></a>

## FMovieSceneConditionCustomization::PopulateQuickBindSubMenu

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 360 · function

```
void FMovieSceneConditionCustomization::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 360–391

```
362 Объявляет — TSharedPtr<FMovieSceneDirectorBlueprintConditionCustomization> BlueprintConditionCustomization = FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(Sequence->GetMovieScene(), nullptr, PropertyUtilities);
364 Если (BlueprintConditionCustomization.IsValid())
366   Вызывает BlueprintConditionCustomization->PopulateQuickBindSubMenu(MenuBuilder, Sequence.Get(), FOnQuickBindActionSelected::CreateSPLambda(this, [BlueprintConditionCustomization, SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())] ( const TArray<TSharedPtr<FEdGraphSchemaAction>>& SelectedAction, ESelectInfo::Type InSelectionType, UBlueprint* Blueprint, FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition ) { if (!SelectedAction.IsEmpty()) { const FScopedTransaction Transaction(LOCTEXT("SetConditionEndpoint", "Set Condition Endpoint")); // Create a new director blueprint condition and set it in the details view. Use 'interactive change' so we don't early fire the property finished changing event and reset the details view mid-change
				PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), UMovieSceneDirectorBlueprintCondition::StaticClass(), EPropertyValueSetFlags::InteractiveChange);
				TSharedPtr<IPropertyHandle> DirectorBlueprintConditionHandle = SharedThis->ConditionPropertyHandle->GetChildHandle(TEXT("DirectorBlueprintConditionData"));
				BlueprintConditionCustomization->SetPropertyHandle(DirectorBlueprintConditionHandle);
				BlueprintConditionCustomization->HandleQuickBindActionSelected(SelectedAction, InSelectionType, Blueprint, EndpointDefinition);
				// Extra end transaction because we use 'Interactive Change' in the CreateNewInstance call GEditor->EndTransaction(); SharedThis->PropertyUtilities->ForceRefresh(); } }))
```

<a id="sym-1061979"></a>

## FMovieSceneConditionCustomization::PopulateQuickBindSubMenu::__anona483019b0402

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 375 · function

```
FMovieSceneConditionCustomization::PopulateQuickBindSubMenu::__anona483019b0402( const TArray<TSharedPtr<FEdGraphSchemaAction>>& SelectedAction, ESelectInfo::Type InSelectionType, UBlueprint* Blueprint, FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition )
```

Лямбда AST · строки 375–389

```
368 Захват лямбды — [BlueprintConditionCustomization, SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]
376 Если (!SelectedAction.IsEmpty())
378   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetConditionEndpoint", "Set Condition Endpoint"));
381   Вызывает PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(SharedThis->ConditionPropertyHandle.ToSharedRef(), UMovieSceneDirectorBlueprintCondition::StaticClass(), EPropertyValueSetFlags::InteractiveChange)
382   Объявляет — TSharedPtr<IPropertyHandle> DirectorBlueprintConditionHandle = SharedThis->ConditionPropertyHandle->GetChildHandle(TEXT("DirectorBlueprintConditionData"));
383   Вызывает BlueprintConditionCustomization->SetPropertyHandle(DirectorBlueprintConditionHandle)
384   Вызывает BlueprintConditionCustomization->HandleQuickBindActionSelected(SelectedAction, InSelectionType, Blueprint, EndpointDefinition)
386   Вызывает GEditor->EndTransaction()
387   Вызывает SharedThis->PropertyUtilities->ForceRefresh()
```

<a id="sym-1061980"></a>

## FMovieSceneConditionCustomization::OnUseSelected

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 393 · function

```
void FMovieSceneConditionCustomization::OnUseSelected()
```

AST · строки 393–423

```
396 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
398 Объявляет — TArray<FAssetData> SelectedAssets;
399 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
401 Перебор — for (const FAssetData& AssetData : SelectedAssets)
403   Объявляет — UBlueprint* SelectedBlueprint = Cast<UBlueprint>(AssetData.GetAsset());
405   Если (SelectedBlueprint)
407     Если (SelectedBlueprint->GeneratedClass && SelectedBlueprint->GeneratedClass->IsChildOf<UMovieSceneCondition>())
409       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetConditionClass", "Set Condition Class"));
411       Вызывает Sequence->Modify()
412       Вызывает ConditionPropertyHandle->NotifyPreChange()
413       Вызывает PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(ConditionPropertyHandle.ToSharedRef(), SelectedBlueprint->GeneratedClass, EPropertyValueSetFlags::InteractiveChange)
414       Вызывает ConditionPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
415       Вызывает PropertyUtilities->NotifyFinishedChangingProperties(FPropertyChangedEvent(ConditionPropertyHandle->GetProperty()))
417       Вызывает GEditor->EndTransaction()
418       Вызывает PropertyUtilities->ForceRefresh()
419       Завершает вызов без значения
```

<a id="sym-1061981"></a>

## FMovieSceneConditionCustomization::CanUseSelectedAsset

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 425 · function

```
bool FMovieSceneConditionCustomization::CanUseSelectedAsset() const
```

AST · строки 425–447

```
428 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
430 Объявляет — TArray<FAssetData> SelectedAssets;
431 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
433 Перебор — for (const FAssetData& AssetData : SelectedAssets)
435   Объявляет — UBlueprint* SelectedBlueprint = Cast<UBlueprint>(AssetData.GetAsset());
437   Если (SelectedBlueprint)
439     Если (SelectedBlueprint->GeneratedClass && SelectedBlueprint->GeneratedClass->IsChildOf<UMovieSceneCondition>())
441       Возвращает true
446 Возвращает false
```

<a id="sym-1061982"></a>

## FMovieSceneConditionCustomization::OnBrowseTo

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 449 · function

```
void FMovieSceneConditionCustomization::OnBrowseTo()
```

AST · строки 449–466

```
451 Объявляет — UObject* CurrentValue = NULL;
452 Объявляет — FPropertyAccess::Result Result = ConditionPropertyHandle->GetValue(CurrentValue);
453 Если (Result == FPropertyAccess::Success && CurrentValue != NULL)
455   Объявляет — UClass* CurrentClass = CurrentValue->GetClass();
456   Если (CurrentClass)
458     Если (TObjectPtr<UObject> Blueprint = CurrentClass->ClassGeneratedBy)
460       Объявляет — TArray< UObject* > Objects;
461       Вызывает Objects.Add(Blueprint.Get())
462       Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1061983"></a>

## FMovieSceneConditionCustomization::CanBrowseToAsset

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 468 · function

```
bool FMovieSceneConditionCustomization::CanBrowseToAsset() const
```

AST · строки 468–484

```
470 Объявляет — UObject* CurrentValue = NULL;
471 Объявляет — FPropertyAccess::Result Result = ConditionPropertyHandle->GetValue(CurrentValue);
472 Если (Result == FPropertyAccess::Success && CurrentValue != NULL)
474   Объявляет — UClass* CurrentClass = CurrentValue->GetClass();
475   Если (CurrentClass)
477     Если (TObjectPtr<UObject> Blueprint = CurrentClass->ClassGeneratedBy)
479       Возвращает true
483 Возвращает false
```

<a id="sym-1061984"></a>

## FMovieSceneConditionCustomization::GenerateConditionPicker

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 486 · function

```
TSharedRef<SWidget> FMovieSceneConditionCustomization::GenerateConditionPicker()
```

AST · строки 486–526

```
488 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
491 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConditionNone", "None"), LOCTEXT("ConditionNoneTooltip", "No Condition"), FSlateIcon(), FUIAction(FExecuteAction::CreateSPLambda(this, [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]() { SharedThis->ConditionPropertyHandle->ResetToDefault(); FSlateApplication::Get().DismissMenuByWidget(SharedThis->OpenMenuWidget.ToSharedRef()); })) )
503 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ConditionClass", "Condition Class..."), LOCTEXT("ConditionClassTooltip", "Select an existing condition class, or create a new blueprint condition class"), FNewMenuDelegate::CreateSP(this, &FMovieSceneConditionCustomization::FillConditionClassSubMenu) )
509 Если (UMovieScene* MovieScene = Sequence.IsValid() ? Sequence->GetMovieScene() : nullptr)
511   Если (MovieScene->IsConditionClassAllowed(UMovieSceneDirectorBlueprintCondition::StaticClass()))
514     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ConditionDirectorBlueprint", "Director Blueprint Condition..."), LOCTEXT("ConditionDirectorBlueprintTooltip", "Use a director blueprint function as a condition"), FNewMenuDelegate::CreateSP(this, &FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu) )
524 Записывает в OpenMenuWidget значение MenuBuilder.MakeWidget().ToSharedPtr()
525 Возвращает OpenMenuWidget.ToSharedRef()
```

<a id="sym-1061985"></a>

## FMovieSceneConditionCustomization::GenerateConditionPicker::__anona483019b0502

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 496 · function

```
FMovieSceneConditionCustomization::GenerateConditionPicker::__anona483019b0502()
```

Лямбда AST · строки 496–499

```
495 Захват лямбды — [SharedThis = StaticCastSharedRef<FMovieSceneConditionCustomization>(AsShared())]
497 Вызывает SharedThis->ConditionPropertyHandle->ResetToDefault()
498 Вызывает FSlateApplication::Get().DismissMenuByWidget(SharedThis->OpenMenuWidget.ToSharedRef())
```

<a id="sym-1061986"></a>

## FMovieSceneConditionCustomization::GetCommonSequence

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 528 · function

```
UMovieSceneSequence * FMovieSceneConditionCustomization::GetCommonSequence() const
```

AST · строки 528–546

```
530 Объявляет — TArray<UObject*> EditObjects;
531 Вызывает ConditionContainerPropertyHandle->GetOuterObjects(EditObjects)
533 Объявляет — UMovieSceneSequence* CommonSequence = nullptr;
535 Перебор — for (UObject* Obj : EditObjects)
537   Объявляет — UMovieSceneSequence* ThisSequence = Obj ? Obj->GetTypedOuter<UMovieSceneSequence>() : nullptr;
538   Если (CommonSequence && CommonSequence != ThisSequence)
540     Возвращает nullptr
543   Записывает в CommonSequence значение ThisSequence
545 Возвращает CommonSequence
```

<a id="sym-1061987"></a>

## FMovieSceneConditionCustomization::GetCommonTrack

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneConditionCustomization.cpp, строка 548 · function

```
UMovieSceneTrack * FMovieSceneConditionCustomization::GetCommonTrack() const
```

AST · строки 548–580

```
550 Объявляет — TArray<UObject*> EditObjects;
551 Вызывает ConditionContainerPropertyHandle->GetOuterObjects(EditObjects)
553 Объявляет — UMovieSceneTrack* CommonTrack = nullptr;
555 Перебор — for (UObject* Obj : EditObjects)
557   Объявляет — UMovieSceneTrack* ThisTrack = Cast<UMovieSceneTrack>(Obj);
558   Если (!ThisTrack)
560     Записывает в ThisTrack значение Obj ? Obj->GetTypedOuter<UMovieSceneTrack>() : nullptr
563   Если (!ThisTrack)
566     Если (UMovieSceneTrackRowMetadataHelper* TrackRowHelper = Cast<UMovieSceneTrackRowMetadataHelper>(Obj))
568       Записывает в ThisTrack значение TrackRowHelper->OwnerTrack.Get()
572   Если (CommonTrack && CommonTrack != ThisTrack)
574     Возвращает nullptr
577   Записывает в CommonTrack значение ThisTrack
579 Возвращает CommonTrack
```

<a id="sym-1061988"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance()
```

AST · строки 30–34

```
32 Объявляет — TSharedRef<FMovieSceneDirectorBlueprintConditionCustomization> Instance = MakeShared<FMovieSceneDirectorBlueprintConditionCustomization>();
33 Возвращает Instance
```

<a id="sym-1061989"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(UMovieScene * InMovieScene)
```

AST · строки 36–41

```
38 Объявляет — TSharedRef<FMovieSceneDirectorBlueprintConditionCustomization> Instance = MakeShared<FMovieSceneDirectorBlueprintConditionCustomization>();
39 Записывает в Instance->EditedMovieScene значение InMovieScene
40 Возвращает Instance
```

<a id="sym-1061990"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 43 · function

```
TSharedRef<FMovieSceneDirectorBlueprintConditionCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(UMovieScene * InMovieScene,TSharedPtr<IPropertyHandle> InPropertyHandle,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 43–50

```
45 Объявляет — TSharedRef<FMovieSceneDirectorBlueprintConditionCustomization> Instance = MakeShared<FMovieSceneDirectorBlueprintConditionCustomization>();
46 Записывает в Instance->EditedMovieScene значение InMovieScene
47 Вызывает Instance->SetPropertyHandle(InPropertyHandle)
48 Записывает в Instance->PropertyUtilities значение InPropertyUtilities
49 Возвращает Instance
```

<a id="sym-1061991"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 52 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

AST · строки 52–59

```
54 Объявляет — const FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData);
55 Перебор — for (const TPair<FName, FMovieSceneDirectorBlueprintConditionPayloadVariable>& Pair : DirectorBlueprintConditionData->PayloadVariables)
57   Вызывает OutPayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value })
```

<a id="sym-1061992"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 61 · function

```
bool FMovieSceneDirectorBlueprintConditionCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

AST · строки 61–89

```
63 Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(EditObject);
64 Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData);
65 Если (!MovieScene || !DirectorBlueprintConditionData)
67   Возвращает false
70 Вызывает MovieScene->Modify()
72 Если (!NewVariableValue.Value.IsEmpty())
74   Объявляет — FMovieSceneDirectorBlueprintConditionPayloadVariable* PayloadVariable = DirectorBlueprintConditionData->PayloadVariables.Find(FieldName);
75   Если (!PayloadVariable)
77     Записывает в PayloadVariable значение &DirectorBlueprintConditionData->PayloadVariables.Add(FieldName)
80   Записывает в PayloadVariable->Value значение NewVariableValue.Value
81   Записывает в PayloadVariable->ObjectValue значение NewVariableValue.ObjectValue
83 Иначе
85   Вызывает DirectorBlueprintConditionData->PayloadVariables.Remove(FieldName)
88 Возвращает true
```

<a id="sym-1061993"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 91 · function

```
UK2Node * FMovieSceneDirectorBlueprintConditionCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

AST · строки 91–99

```
93 Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData);
94 Если (UK2Node* Node = Cast<UK2Node>(DirectorBlueprintConditionData->WeakEndpoint.Get()))
96   Возвращает Node
98 Возвращает nullptr
```

<a id="sym-1061994"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 101 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

AST · строки 101–105

```
103 Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData);
104 Вызывает OutWellKnownParameters.Add(DirectorBlueprintConditionData->ConditionContextPinName)
```

<a id="sym-1061995"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 107 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

AST · строки 107–130

```
109 Объявляет — FWellKnownParameterCandidates ConditionContextCandidates;
110 Записывает в ConditionContextCandidates.Metadata.PickerLabel значение LOCTEXT("ConditionContextParamsPin_Label", "Pass Condition Context To")
111 Записывает в ConditionContextCandidates.Metadata.PickerTooltip значение LOCTEXT("ContextContextParamsPin_Tooltip", "Specifies a pin to pass the condition context through when the condition is evaluated.")
113 Перебор — for (UEdGraphPin* Pin : Endpoint->Pins)
116   Если (Pin->Direction != EGPD_Output)
118     Переходит к следующей итерации — continue;
122   Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && Pin->PinType.PinSubCategoryObject == FMovieSceneConditionContext::StaticStruct())
125     Вызывает ConditionContextCandidates.CandidatePinNames.Add(Pin->GetFName())
129 Вызывает OutCandidates.Add(ConditionContextCandidates)
```

<a id="sym-1061996"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 132 · function

```
bool FMovieSceneDirectorBlueprintConditionCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

AST · строки 132–142

```
134 Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData);
135 Выбор ветви — switch (ParameterIndex)
137   Ветка 0
138     Записывает в DirectorBlueprintConditionData->ConditionContextPinName значение BoundPinName
139     Возвращает true
141 Возвращает false
```

<a id="sym-1061997"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 144 · function

```
FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneDirectorBlueprintConditionCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

AST · строки 144–158

```
146 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition Definition;
147 Записывает в Definition.EndpointType значение EMovieSceneDirectorBlueprintEndpointType::Function
150 Объявляет — static const FName SampleDirectorBlueprintConditionFuncName("SampleDirectorBlueprintCondition");
151 Объявляет — UClass* EndpointUtilClass = UMovieSceneDirectorBlueprintConditionEndpointUtil::StaticClass();
152 Записывает в Definition.EndpointSignature значение EndpointUtilClass->FindFunctionByName(SampleDirectorBlueprintConditionFuncName)
153 Вызывает check(Definition.EndpointSignature)
155 Записывает в Definition.EndpointName значение "EvaluateCondition"
157 Возвращает Definition
```

<a id="sym-1061998"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 160 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 160–201

```
162 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
164 Вызывает MovieScene->Modify()
166 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
168   Вызывает ensureMsgf( Cast<UMovieScene>(EditObjects[Index]) == MovieScene, TEXT("Editing director blueprint condition endpoint for a different sequence"))
172   Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData[Index]);
175   Если (UK2Node_FunctionEntry* CallFunction = Cast<UK2Node_FunctionEntry>(NewEndpoint))
177     Записывает в CallFunction->MetaData.bCallInEditor значение true
180   Вызывает FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint(MovieScene, DirectorBlueprintConditionData, NewEndpoint)
183   Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
184   Если (CommonEndpoint)
186     Объявляет — TArray<FWellKnownParameterCandidates> WellKnownParameterCandidates;
187     Вызывает GetWellKnownParameterCandidates(CommonEndpoint, WellKnownParameterCandidates)
188     Цикл — for(int32 ParameterIndex = 0; ParameterIndex < WellKnownParameterCandidates.Num(); ++ParameterIndex)
190       Объявляет — const FWellKnownParameterCandidates& Candidate = WellKnownParameterCandidates[ParameterIndex];
191       Если (Candidate.CandidatePinNames.Num() > 0)
194         Вызывает SetWellKnownParameterPinName(EditObjects[Index], RawData[Index], ParameterIndex, Candidate.CandidatePinNames[0])
200 Вызывает FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated(Sequence, Blueprint)
```

<a id="sym-1061999"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 203 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 203–233

```
205 Вызывает check(EditObjects.Num() == RawData.Num())
207 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
209   Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(EditObjects[Index]);
210   Объявляет — FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData = static_cast<FMovieSceneDirectorBlueprintConditionData*>(RawData[Index]);
212   Вызывает FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint(MovieScene, DirectorBlueprintConditionData, NewEndpoint)
215   Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
216   Если (CommonEndpoint)
218     Объявляет — TArray<FWellKnownParameterCandidates> WellKnownParameterCandidates;
219     Вызывает GetWellKnownParameterCandidates(CommonEndpoint, WellKnownParameterCandidates)
220     Цикл — for (int32 ParameterIndex = 0; ParameterIndex < WellKnownParameterCandidates.Num(); ++ParameterIndex)
222       Объявляет — const FWellKnownParameterCandidates& Candidate = WellKnownParameterCandidates[ParameterIndex];
223       Если (Candidate.CandidatePinNames.Num() > 0)
226         Вызывает SetWellKnownParameterPinName(EditObjects[Index], RawData[Index], ParameterIndex, Candidate.CandidatePinNames[0])
231   Вызывает FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated(Sequence, Blueprint)
```

<a id="sym-1062000"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 235 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

Передаёт управление OutObjects.Add с аргументами EditedMovieScene. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает OutObjects.Add(EditedMovieScene)
```

