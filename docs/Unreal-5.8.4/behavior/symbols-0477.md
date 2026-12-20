# Записи 476001–477000

[По модулям](README.md) · [Предыдущий том](symbols-0476.md) · [Следующий том](symbols-0478.md)

<a id="sym-476001"></a>

## UMeshTextureColorPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 290 · prototype

```
UE_API bool UMeshTextureColorPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475617)

<a id="sym-476002"></a>

## UMeshTextureColorPaintingTool::GetSelectedPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 291 · prototype

```
UE_API UTexture2D * UMeshTextureColorPaintingTool::GetSelectedPaintTexture(UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475618)

<a id="sym-476003"></a>

## UMeshTextureColorPaintingTool::GetSelectedUVChannel

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 292 · prototype

```
UE_API int32 UMeshTextureColorPaintingTool::GetSelectedUVChannel(UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475619)

<a id="sym-476004"></a>

## UMeshTextureColorPaintingTool::GetModifiedTexturesToSave

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 293 · prototype

```
UE_API void UMeshTextureColorPaintingTool::GetModifiedTexturesToSave(TArray<UObject * > & OutTexturesToSave) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475620)

<a id="sym-476005"></a>

## UMeshTextureColorPaintingTool::CacheTexturePaintData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 294 · prototype

```
UE_API void UMeshTextureColorPaintingTool::CacheTexturePaintData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475621)

<a id="sym-476006"></a>

## UMeshTextureColorPaintingTool::CanPaintTextureToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 295 · prototype

```
UE_API bool UMeshTextureColorPaintingTool::CanPaintTextureToComponent(UTexture * InTexture,UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475623)

<a id="sym-476007"></a>

## UMeshTextureAssetPaintingTool::UMeshTextureAssetPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 317 · prototype

```
UE_API UMeshTextureAssetPaintingTool::UMeshTextureAssetPaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475624)

<a id="sym-476008"></a>

## UMeshTextureAssetPaintingTool::CycleTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 320 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::CycleTextures(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475639)

Комментарий исходника

```
Change selected texture to previous or next available.
```

<a id="sym-476009"></a>

## UMeshTextureAssetPaintingTool::GetSelectedPaintTextureWithOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 323 · prototype

```
UE_API UTexture * UMeshTextureAssetPaintingTool::GetSelectedPaintTextureWithOverride() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475638)

Комментарий исходника

```
Get the selected paint texture, and return the modified overriden texture if currently painting.
```

<a id="sym-476010"></a>

## UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 326 · prototype

```
UE_API bool UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475630)

Комментарий исходника

```
Returns true if asset shouldn't be shown in UI because it is not in our paintable texture array.
```

<a id="sym-476011"></a>

## UMeshTextureAssetPaintingTool::GetSelectedUVChannel

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 328 · prototype

```
UE_API int32 UMeshTextureAssetPaintingTool::GetSelectedUVChannel(UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475628)

<a id="sym-476012"></a>

## UMeshTextureAssetPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 332 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475625)

Комментарий исходника

```
Begin UInteractiveTool Interface.
```

<a id="sym-476013"></a>

## UMeshTextureAssetPaintingTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 336 · function

```
bool UMeshTextureAssetPaintingTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–336

```
336 Возвращает true
```

<a id="sym-476014"></a>

## UMeshTextureAssetPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 337 · prototype

```
UE_API bool UMeshTextureAssetPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475626)

<a id="sym-476015"></a>

## UMeshTextureAssetPaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 338 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0476.md#sym-475632)

<a id="sym-476016"></a>

## UMeshTextureAssetPaintingTool::GetSelectedPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 339 · prototype

```
UE_API UTexture2D * UMeshTextureAssetPaintingTool::GetSelectedPaintTexture(UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475627)

<a id="sym-476017"></a>

## UMeshTextureAssetPaintingTool::GetModifiedTexturesToSave

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 340 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::GetModifiedTexturesToSave(TArray<UObject * > & OutTexturesToSave) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475629)

<a id="sym-476018"></a>

## UMeshTextureAssetPaintingTool::CacheTexturePaintData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 341 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::CacheTexturePaintData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475633)

<a id="sym-476019"></a>

## UMeshTextureAssetPaintingTool::CanPaintTextureToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 342 · prototype

```
UE_API bool UMeshTextureAssetPaintingTool::CanPaintTextureToComponent(UTexture * InTexture,UMeshComponent const * InMeshComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475637)

<a id="sym-476020"></a>

## UMeshTextureAssetPaintingTool::ApplyWorldChannelUVs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 343 · prototype

```
UE_API void UMeshTextureAssetPaintingTool::ApplyWorldChannelUVs(TArrayView<FTexturePaintTriangleInfo> TriangleInfo) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475640)

<a id="sym-476021"></a>

## UMeshVertexColorPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 61 · prototype

```
UE_API bool UMeshVertexColorPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475644)

<a id="sym-476022"></a>

## UMeshVertexColorPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 62 · prototype

```
UE_API UInteractiveTool * UMeshVertexColorPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475645)

<a id="sym-476023"></a>

## UMeshVertexWeightPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 71 · prototype

```
UE_API bool UMeshVertexWeightPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475646)

<a id="sym-476024"></a>

## UMeshVertexWeightPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 72 · prototype

```
UE_API UInteractiveTool * UMeshVertexWeightPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475647)

<a id="sym-476025"></a>

## UMeshVertexPaintingToolProperties::UMeshVertexPaintingToolProperties

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 82 · prototype

```
UE_API UMeshVertexPaintingToolProperties::UMeshVertexPaintingToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475648)

<a id="sym-476026"></a>

## UMeshVertexWeightPaintingToolProperties::UMeshVertexWeightPaintingToolProperties

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 126 · prototype

```
UE_API UMeshVertexWeightPaintingToolProperties::UMeshVertexWeightPaintingToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475679)

<a id="sym-476027"></a>

## UMeshVertexPaintingTool::UMeshVertexPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 148 · prototype

```
UE_API UMeshVertexPaintingTool::UMeshVertexPaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475649)

<a id="sym-476028"></a>

## UMeshVertexPaintingTool::PaintLODChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 150 · prototype

```
UE_API void UMeshVertexPaintingTool::PaintLODChanged()
```

[Разбор связанной реализации](symbols-0476.md#sym-475677)

<a id="sym-476029"></a>

## UMeshVertexPaintingTool::LODPaintStateChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 151 · prototype

```
UE_API void UMeshVertexPaintingTool::LODPaintStateChanged(const bool bLODPaintingEnabled)
```

[Разбор связанной реализации](symbols-0476.md#sym-475675)

<a id="sym-476030"></a>

## UMeshVertexPaintingTool::GetMaxLODIndexToPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 153 · prototype

```
UE_API int32 UMeshVertexPaintingTool::GetMaxLODIndexToPaint() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475674)

<a id="sym-476031"></a>

## UMeshVertexPaintingTool::GetCachedLODIndex

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 154 · function

```
int32 UMeshVertexPaintingTool::GetCachedLODIndex() const
```

AST · строки 154–154

```
154 Возвращает CachedLODIndex
```

<a id="sym-476032"></a>

## UMeshVertexPaintingTool::CycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 156 · prototype

```
UE_API void UMeshVertexPaintingTool::CycleMeshLODs(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475678)

<a id="sym-476033"></a>

## UMeshVertexPaintingTool::OnPaintingFinished

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 158 · function

```
FSimpleDelegate & UMeshVertexPaintingTool::OnPaintingFinished()
```

Границы Ctags · строки 158–158

```
158 Возвращает OnPaintingFinishedDelegate
```

<a id="sym-476034"></a>

## UMeshVertexPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 161 · prototype

```
UE_API void UMeshVertexPaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475651)

<a id="sym-476035"></a>

## UMeshVertexPaintingTool::Shutdown

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 162 · prototype

```
UE_API void UMeshVertexPaintingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0476.md#sym-475652)

<a id="sym-476036"></a>

## UMeshVertexPaintingTool::Render

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 163 · prototype

```
UE_API void UMeshVertexPaintingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0476.md#sym-475653)

<a id="sym-476037"></a>

## UMeshVertexPaintingTool::OnTick

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 164 · prototype

```
UE_API void UMeshVertexPaintingTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0476.md#sym-475654)

<a id="sym-476038"></a>

## UMeshVertexPaintingTool::HasCancel

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 165 · function

```
bool UMeshVertexPaintingTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-476039"></a>

## UMeshVertexPaintingTool::HasAccept

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 166 · function

```
bool UMeshVertexPaintingTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-476040"></a>

## UMeshVertexPaintingTool::CanAccept

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 167 · function

```
bool UMeshVertexPaintingTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-476041"></a>

## UMeshVertexPaintingTool::CanBeginClickDragSequence

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 168 · prototype

```
UE_API FInputRayHit UMeshVertexPaintingTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475663)

<a id="sym-476042"></a>

## UMeshVertexPaintingTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 169 · prototype

```
UE_API void UMeshVertexPaintingTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0476.md#sym-475664)

<a id="sym-476043"></a>

## UMeshVertexPaintingTool::OnBeginDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 170 · prototype

```
UE_API void UMeshVertexPaintingTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475665)

<a id="sym-476044"></a>

## UMeshVertexPaintingTool::OnUpdateDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 171 · prototype

```
UE_API void UMeshVertexPaintingTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475666)

<a id="sym-476045"></a>

## UMeshVertexPaintingTool::OnEndDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 172 · prototype

```
UE_API void UMeshVertexPaintingTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475667)

<a id="sym-476046"></a>

## UMeshVertexPaintingTool::HitTest

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 173 · prototype

```
UE_API bool UMeshVertexPaintingTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0476.md#sym-475668)

<a id="sym-476047"></a>

## UMeshVertexPaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 174 · prototype

```
UE_API void UMeshVertexPaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0476.md#sym-475655)

<a id="sym-476048"></a>

## UMeshVertexPaintingTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 175 · function

```
bool UMeshVertexPaintingTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-476049"></a>

## UMeshVertexPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 176 · prototype

```
UE_API bool UMeshVertexPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475650)

<a id="sym-476050"></a>

## UMeshVertexPaintingTool::EstimateMaximumTargetDimension

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 177 · prototype

```
UE_API double UMeshVertexPaintingTool::EstimateMaximumTargetDimension()
```

[Разбор связанной реализации](symbols-0476.md#sym-475656)

<a id="sym-476051"></a>

## UMeshVertexPaintingTool::SetAdditionalPaintParameters

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 179 · function

```
void UMeshVertexPaintingTool::SetAdditionalPaintParameters(FMeshPaintParameters & InPaintParameters)
```

Границы Ctags · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-476052"></a>

## UMeshVertexPaintingTool::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 182 · prototype

```
UE_API void UMeshVertexPaintingTool::CacheSelectionData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475672)

<a id="sym-476053"></a>

## UMeshVertexPaintingTool::ApplyForcedLODIndex

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 183 · prototype

```
UE_API void UMeshVertexPaintingTool::ApplyForcedLODIndex(int32 ForcedLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475676)

<a id="sym-476054"></a>

## UMeshVertexPaintingTool::UpdateResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 184 · prototype

```
UE_API void UMeshVertexPaintingTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0476.md#sym-475662)

<a id="sym-476055"></a>

## UMeshVertexPaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 185 · prototype

```
UE_API bool UMeshVertexPaintingTool::Paint(const FVector & InRayOrigin,const FVector & InRayDirection)
```

[Разбор связанной реализации](symbols-0476.md#sym-475658)

<a id="sym-476056"></a>

## UMeshVertexPaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 186 · prototype

```
UE_API bool UMeshVertexPaintingTool::Paint(const TArrayView<TPair<FVector,FVector>> & Rays)
```

[Разбор связанной реализации](symbols-0476.md#sym-475659)

<a id="sym-476057"></a>

## UMeshVertexPaintingTool::PaintInternal

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 187 · prototype

```
UE_API bool UMeshVertexPaintingTool::PaintInternal(const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintModeAction PaintAction,float PaintStrength)
```

[Разбор связанной реализации](symbols-0476.md#sym-475660)

<a id="sym-476058"></a>

## UMeshVertexPaintingTool::ApplyVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 188 · prototype

```
UE_API void UMeshVertexPaintingTool::ApplyVertexData(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMeshPaintParameters Parameters)
```

[Разбор связанной реализации](symbols-0476.md#sym-475661)

<a id="sym-476059"></a>

## UMeshVertexPaintingTool::FinishPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 189 · prototype

```
UE_API void UMeshVertexPaintingTool::FinishPainting()
```

[Разбор связанной реализации](symbols-0476.md#sym-475669)

<a id="sym-476060"></a>

## UMeshVertexPaintingTool::CalculateTargetEdgeLength

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 190 · prototype

```
UE_API double UMeshVertexPaintingTool::CalculateTargetEdgeLength(int TargetTriCount)
```

[Разбор связанной реализации](symbols-0476.md#sym-475657)

<a id="sym-476061"></a>

## UMeshVertexColorPaintingTool::UMeshVertexColorPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 225 · prototype

```
UE_API UMeshVertexColorPaintingTool::UMeshVertexColorPaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475670)

<a id="sym-476062"></a>

## UMeshVertexColorPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 228 · prototype

```
UE_API void UMeshVertexColorPaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475671)

<a id="sym-476063"></a>

## UMeshVertexColorPaintingTool::SetAdditionalPaintParameters

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 230 · prototype

```
UE_API void UMeshVertexColorPaintingTool::SetAdditionalPaintParameters(FMeshPaintParameters & InPaintParameters)
```

[Разбор связанной реализации](symbols-0476.md#sym-475673)

<a id="sym-476064"></a>

## UMeshVertexWeightPaintingTool::UMeshVertexWeightPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 243 · prototype

```
UE_API UMeshVertexWeightPaintingTool::UMeshVertexWeightPaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475680)

<a id="sym-476065"></a>

## UMeshVertexWeightPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 246 · prototype

```
UE_API void UMeshVertexWeightPaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475681)

<a id="sym-476066"></a>

## UMeshVertexWeightPaintingTool::SetAdditionalPaintParameters

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshVertexPaintingTool.h, строка 248 · prototype

```
UE_API void UMeshVertexWeightPaintingTool::SetAdditionalPaintParameters(FMeshPaintParameters & InPaintParameters)
```

[Разбор связанной реализации](symbols-0476.md#sym-475682)

<a id="sym-476067"></a>

## FMeshPaintTriangleOctreeSemantics::GetBoundingBox

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TMeshPaintOctree.h, строка 34 · function

```
FBoxCenterAndExtent FMeshPaintTriangleOctreeSemantics::GetBoundingBox(const FMeshPaintTriangle & Element)
```

AST · строки 34–37

```
36 Возвращает Element.BoxCenterAndExtent
```

<a id="sym-476068"></a>

## FMeshPaintTriangleOctreeSemantics::AreElementsEqual

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TMeshPaintOctree.h, строка 48 · function

```
bool FMeshPaintTriangleOctreeSemantics::AreElementsEqual(const FMeshPaintTriangle & A,const FMeshPaintTriangle & B)
```

AST · строки 48–51

```
50 Возвращает (A.Index == B.Index)
```

<a id="sym-476069"></a>

## FMeshPaintTriangleOctreeSemantics::SetElementId

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TMeshPaintOctree.h, строка 54 · function

```
void FMeshPaintTriangleOctreeSemantics::SetElementId(const FMeshPaintTriangle & Element,FOctreeElementId2 Id)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-476070"></a>

## FMeshPaintBatchedElementParameters::BindShaders

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 26 · function

```
void FMeshPaintBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

Передаёт управление MeshPaintRendering::SetMeshPaintShaders с аргументами RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает MeshPaintRendering::SetMeshPaintShaders(RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams)
```

<a id="sym-476071"></a>

## FMeshPaintDilateBatchedElementParameters::BindShaders

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 42 · function

```
void FMeshPaintDilateBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

Передаёт управление MeshPaintRendering::SetMeshPaintDilateShaders с аргументами RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает MeshPaintRendering::SetMeshPaintDilateShaders(RHICmdList, GraphicsPSOInit, InFeatureLevel, InTransform, InGamma, ShaderParams)
```

<a id="sym-476072"></a>

## UTexturePaintToolset::CopyTextureToRenderTargetTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 73 · prototype

```
UE_API void UTexturePaintToolset::CopyTextureToRenderTargetTexture(UTexture * SourceTexture,UTextureRenderTarget2D * RenderTargetTexture,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-0476.md#sym-475683)

Комментарий исходника

```
Static: Copies a texture to a render target texture
```

<a id="sym-476073"></a>

## UTexturePaintToolset::GenerateSeamMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 76 · prototype

```
UE_API bool UTexturePaintToolset::GenerateSeamMask(UMeshComponent * MeshComponent,int32 UVSet,UTextureRenderTarget2D * SeamRenderTexture,UTexture2D * Texture,UTextureRenderTarget2D * RenderTargetTexture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475685)

Комментарий исходника

```
Will generate a mask texture, used for texture dilation, and store it in the passed in render target
```

<a id="sym-476074"></a>

## UTexturePaintToolset::GetMaxSupportedBytesPerPixelForPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 79 · prototype

```
UE_API int32 UTexturePaintToolset::GetMaxSupportedBytesPerPixelForPainting()
```

[Разбор связанной реализации](symbols-0476.md#sym-475687)

Комментарий исходника

```
Returns the maximum bytes per pixel that are supported for source textures when painting. This limitation is set by CreateTempUncompressedTexture.
```

<a id="sym-476075"></a>

## UTexturePaintToolset::GetTempUncompressedTexturePixelFormat

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 82 · prototype

```
UE_API EPixelFormat UTexturePaintToolset::GetTempUncompressedTexturePixelFormat()
```

[Разбор связанной реализации](symbols-0476.md#sym-475688)

Комментарий исходника

```
Returns the pixel format that CreateTempUncompressedTexture uses to create render target data for painting.
```

<a id="sym-476076"></a>

## UTexturePaintToolset::CreateScratchUncompressedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 85 · prototype

```
UE_API UTexture2D * UTexturePaintToolset::CreateScratchUncompressedTexture(UTexture2D * SourceTexture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475689)

Комментарий исходника

```
Static: Creates a temporary texture used to transfer data to a render target in memory
```

<a id="sym-476077"></a>

## UTexturePaintToolset::SetupInitialRenderTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 88 · prototype

```
UE_API void UTexturePaintToolset::SetupInitialRenderTargetData(UTexture2D * InTextureSource,UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0476.md#sym-475690)

Комментарий исходника

```
Keep old legacy method of initializing render target data for the paint brush texture; @todo MeshPaint: Migrate to the method with texture re-use
```

<a id="sym-476078"></a>

## UTexturePaintToolset::FindMaterialIndicesUsingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 91 · prototype

```
UE_API void UTexturePaintToolset::FindMaterialIndicesUsingTexture(const UTexture * Texture,const UMeshComponent * MeshComponent,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-0476.md#sym-475691)

Комментарий исходника

```
Tries to find Materials using the given Texture and retrieve the corresponding material indices from the MEsh Compon
```

<a id="sym-476079"></a>

## UTexturePaintToolset::RetrieveMeshSectionsForTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 94 · prototype

```
UE_API void UTexturePaintToolset::RetrieveMeshSectionsForTextures(const UMeshComponent * MeshComponent,int32 LODIndex,TArray<const UTexture * > Textures,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

[Разбор связанной реализации](symbols-0476.md#sym-475692)

Комментарий исходника

```
Retrieve LOD mesh sections from MeshComponent which use one of the given textures
```

<a id="sym-476080"></a>

## UTexturePaintToolset::RetrieveMeshSectionsForMaterialIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 97 · prototype

```
UE_API void UTexturePaintToolset::RetrieveMeshSectionsForMaterialIndices(const UMeshComponent * MeshComponent,int32 LODIndex,const TArray<int32> & MaterialIndices,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

[Разбор связанной реализации](symbols-0476.md#sym-475693)

Комментарий исходника

```
Retrieve LOD mesh sections from MeshComponent which contain one of the Material Indices
```

<a id="sym-476081"></a>

## UTexturePaintToolset::RetrieveTexturesForComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/TexturePaintToolset.h, строка 100 · prototype

```
UE_API void UTexturePaintToolset::RetrieveTexturesForComponent(const UMeshComponent * Component,IMeshPaintComponentAdapter * Adapter,int32 & OutDefaultIndex,TArray<FPaintableTexture> & OutTextures)
```

[Разбор связанной реализации](symbols-0476.md#sym-475694)

Комментарий исходника

```
Retrieves all Paintable Textures from the given MeshComponent
```

<a id="sym-476082"></a>

## FMessagingDebuggerModule::StartupModule

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 32 · function

```
void FMessagingDebuggerModule::StartupModule()
```

AST с фрагментами · строки 32–47

```
34 Записывает в Style значение MakeShared<FMessagingDebuggerStyle>()
36 Вызывает FMessagingDebuggerCommands::Register()
37 Вызывает IModularFeatures::Get().RegisterModularFeature("MessagingDebugger", this)
38 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MessagingDebuggerTabName, FOnSpawnTab::CreateRaw(this, &FMessagingDebuggerModule::SpawnMessagingDebuggerTab)) .SetDisplayName(LOCTEXT("TabTitle", "Messaging Debugger"))
40 Ветка препроцессора — #if WITH_EDITOR
41   Фрагмент с неоднозначным синтаксисом — .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
42   Ветка препроцессора — #else
45 Фрагмент с неоднозначным синтаксисом — .
45 Вызывает SetIcon(FSlateIcon(Style->GetStyleSetName(), "MessagingDebuggerTabIcon")) .SetTooltipText(LOCTEXT("TooltipText", "Visual debugger for the messaging sub-system."))
```

<a id="sym-476083"></a>

## FMessagingDebuggerModule::ShutdownModule

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 49 · function

```
void FMessagingDebuggerModule::ShutdownModule()
```

AST · строки 49–60

```
52 Если (IMessagingModule* MessagingModule = FModuleManager::GetModulePtr<IMessagingModule>("Messaging"))
54   Вызывает RemoveMessagingHooks(*MessagingModule)
57 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MessagingDebuggerTabName)
58 Вызывает IModularFeatures::Get().UnregisterModularFeature("MessagingDebugger", this)
59 Вызывает FMessagingDebuggerCommands::Unregister()
```

<a id="sym-476084"></a>

## FMessagingDebuggerModule::SpawnMessagingDebuggerTab

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 69 · function

```
TSharedRef<SDockTab> FMessagingDebuggerModule::SpawnMessagingDebuggerTab(const FSpawnTabArgs &)
```

AST · строки 69–93

```
71 Записывает в MajorDebuggerTab значение SNew(SDockTab) .TabRole(ETabRole::MajorTab)
73 Вызывает MajorDebuggerTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FMessagingDebuggerModule::OnDebuggerTabClosed))
76 Объявляет — TArray<TSharedRef<IMessageBus, ESPMode::ThreadSafe>> AllBuses = IMessagingModule::Get().GetAllBuses();
77 Если (AllBuses.Num() > 0)
79   Перебор — for (const TSharedRef<IMessageBus, ESPMode::ThreadSafe>& MessageBus : AllBuses)
81     Вызывает AddDebuggerTab(MessageBus)
84 Иначе
86   Объявляет — TSharedPtr<SWidget> TabContent = SNew(STextBlock) .Text(LOCTEXT("MessagingSystemNoBusError", "No messagging bus currently exists."));
91 Вызывает AddMessagingHooks(IMessagingModule::Get())
92 Возвращает MajorDebuggerTab.ToSharedRef()
```

<a id="sym-476085"></a>

## FMessagingDebuggerModule::AddMessagingHooks

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 95 · function

```
void FMessagingDebuggerModule::AddMessagingHooks(IMessagingModule & MessagingModule)
```

AST · строки 95–106

```
97 Записывает в BusStartupHandle значение MessagingModule.OnMessageBusStartup().AddLambda([this](TWeakPtr<IMessageBus, ESPMode::ThreadSafe> WeakBus) { AddDebuggerTab(WeakBus.Pin()); })
102 Записывает в BusShutdownHandle значение MessagingModule.OnMessageBusShutdown().AddLambda([this](TWeakPtr<IMessageBus, ESPMode::ThreadSafe> WeakBus) { RemoveDebuggerTab(WeakBus.Pin()); })
```

<a id="sym-476086"></a>

## FMessagingDebuggerModule::AddMessagingHooks::__anon5ca5c02b0102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 98 · function

```
FMessagingDebuggerModule::AddMessagingHooks::__anon5ca5c02b0102(TWeakPtr<IMessageBus, ESPMode::ThreadSafe> WeakBus)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Вызывает AddDebuggerTab(WeakBus.Pin())
```

<a id="sym-476087"></a>

## FMessagingDebuggerModule::AddMessagingHooks::__anon5ca5c02b0202

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 103 · function

```
FMessagingDebuggerModule::AddMessagingHooks::__anon5ca5c02b0202(TWeakPtr<IMessageBus, ESPMode::ThreadSafe> WeakBus)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Вызывает RemoveDebuggerTab(WeakBus.Pin())
```

<a id="sym-476088"></a>

## FMessagingDebuggerModule::RemoveMessagingHooks

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 108 · function

```
void FMessagingDebuggerModule::RemoveMessagingHooks(IMessagingModule & MessagingModule)
```

AST · строки 108–119

```
110 Если (BusStartupHandle.IsValid())
112   Вызывает MessagingModule.OnMessageBusStartup().Remove(BusStartupHandle)
115 Если (BusShutdownHandle.IsValid())
117   Вызывает MessagingModule.OnMessageBusShutdown().Remove(BusShutdownHandle)
```

<a id="sym-476089"></a>

## FMessagingDebuggerModule::AddDebuggerTab

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 121 · function

```
void FMessagingDebuggerModule::AddDebuggerTab(TSharedPtr<IMessageBus,ESPMode::ThreadSafe> Bus)
```

AST · строки 121–156

```
123 Если (!TabManager)
126   Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(MajorDebuggerTab.ToSharedRef())
127   Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("MessagingDebuggerMajorTabLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(MessagingDebuggerDocumentTabName, ETabState::ClosedTab) ) );
138   Вызывает MajorDebuggerTab->SetContent(TabManager->RestoreFrom(Layout, MajorDebuggerTab->GetParentWindow()).ToSharedRef())
141 Объявляет — FText TabName = FText::FormatOrdered(LOCTEXT("OtherTabTitle", "{0}"), FText::FromString(Bus->GetName()));
142 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(TabName) // prevent tabs from being closed while still the associated bus still exists .OnCanCloseTab(SDockTab::FCanCloseTab::CreateLambda([this, WeakBus = TWeakPtr<IMessageBus, ESPMode::ThreadSafe>(Bus)]() { return !DebuggerTabs.Contains(WeakBus); }));
151 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMessagingDebugger, Tab, MajorDebuggerTab->GetParentWindow(), Bus->GetTracer(), Style.ToSharedRef());
152 Вызывает Tab->SetContent(TabContent.ToSharedRef())
153 Вызывает DebuggerTabs.Add(Bus, Tab)
155 Вызывает TabManager->InsertNewDocumentTab(MessagingDebuggerDocumentTabName, FTabManager::ESearchPreference::Type::RequireClosedTab, Tab)
```

<a id="sym-476090"></a>

## FMessagingDebuggerModule::AddDebuggerTab::__anon5ca5c02b0302

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 147 · function

```
FMessagingDebuggerModule::AddDebuggerTab::__anon5ca5c02b0302()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this, WeakBus = TWeakPtr<IMessageBus, ESPMode::ThreadSafe>(Bus)]
148 Возвращает !DebuggerTabs.Contains(WeakBus)
```

<a id="sym-476091"></a>

## FMessagingDebuggerModule::RemoveDebuggerTab

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 158 · function

```
void FMessagingDebuggerModule::RemoveDebuggerTab(TSharedPtr<IMessageBus,ESPMode::ThreadSafe> Bus)
```

AST · строки 158–167

```
161 Объявляет — TSharedPtr<SDockTab> Tab;
162 Вызывает DebuggerTabs.RemoveAndCopyValue(Bus, Tab)
163 Если (Tab)
165   Вызывает Tab->RequestCloseTab()
```

<a id="sym-476092"></a>

## FMessagingDebuggerModule::OnDebuggerTabClosed

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 169 · function

```
void FMessagingDebuggerModule::OnDebuggerTabClosed(TSharedRef<SDockTab>)
```

AST · строки 169–175

```
172 Вызывает RemoveMessagingHooks(IMessagingModule::Get())
173 Вызывает MajorDebuggerTab.Reset()
174 Вызывает TabManager.Reset()
```

<a id="sym-476093"></a>

## IMPLEMENT_MODULE

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/MessagingDebuggerModule.cpp, строка 198 · prototype

```
IMPLEMENT_MODULE(FMessagingDebuggerModule,MessagingDebugger)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-476094"></a>

## FMessagingDebuggerCommands::FMessagingDebuggerCommands

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerCommands.h, строка 17 · function

```
FMessagingDebuggerCommands::FMessagingDebuggerCommands()
```

AST · строки 17–19

```
18 Инициализирует — : TCommands<FMessagingDebuggerCommands>("MessagingDebugger", NSLOCTEXT("Contexts", "MessagingDebugger", "Messaging Debugger"), NAME_None, "MessagingDebuggerStyle")
19 Пустое тело функции.
```

<a id="sym-476095"></a>

## FMessagingDebuggerCommands::RegisterCommands

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerCommands.h, строка 25 · function

```
void FMessagingDebuggerCommands::RegisterCommands()
```

AST · строки 25–33

```
27 Вызывает UI_COMMAND(BreakDebugger, "Break", "Break the debugger at the next message", EUserInterfaceActionType::Button, FInputChord(EKeys::Pause, /*EModifierKey::Control |*/ EModifierKey::Alt))
28 Вызывает UI_COMMAND(ClearHistory, "Clear History", "Clears the message history list", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(ContinueDebugger, "Continue", "Continues debugging", EUserInterfaceActionType::Button, FInputChord(EKeys::F5))
30 Вызывает UI_COMMAND(StartDebugger, "Start", "Start the debugger", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(StepDebugger, "Step", "Step over the current message", EUserInterfaceActionType::Button, FInputChord(EKeys::F10))
32 Вызывает UI_COMMAND(StopDebugger, "Stop", "Stop the debugger", EUserInterfaceActionType::Button, FInputChord(EKeys::F5, EModifierKey::Shift))
```

<a id="sym-476096"></a>

## FMessagingDebuggerEndpointFilter::FilterEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerEndpointFilter.h, строка 21 · function

```
bool FMessagingDebuggerEndpointFilter::FilterEndpoint(const TSharedPtr<FMessageTracerEndpointInfo> & EndpointInfo) const
```

AST · строки 21–43

```
23 Если (!EndpointInfo.IsValid())
25   Возвращает false
29 Объявляет — TArray<FString> FilterSubstrings;
31 Если (FilterString.ParseIntoArray(FilterSubstrings, TEXT(" "), true) > 0)
33   Цикл — for (int32 SubstringIndex = 0; SubstringIndex < FilterSubstrings.Num(); ++SubstringIndex)
35     Если (!EndpointInfo->Name.ToString().Contains(FilterSubstrings[SubstringIndex]))
37       Возвращает false
42 Возвращает true
```

<a id="sym-476097"></a>

## FMessagingDebuggerEndpointFilter::SetFilterString

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerEndpointFilter.h, строка 50 · function

```
void FMessagingDebuggerEndpointFilter::SetFilterString(const FString & InFilterString)
```

AST · строки 50–54

```
52 Записывает в FilterString значение InFilterString
53 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-476098"></a>

## FMessagingDebuggerEndpointFilter::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerEndpointFilter.h, строка 63 · prototype

```
FMessagingDebuggerEndpointFilter::DECLARE_EVENT(FMessagingDebuggerEndpointFilter,FOnMessagingEndpointFilterChanged)
```

Явное объявление · строки 63–63

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerEndpointFilter,FOnMessagingEndpointFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476099"></a>

## FMessagingDebuggerEndpointFilter::OnChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerEndpointFilter.h, строка 64 · function

```
FOnMessagingEndpointFilterChanged & FMessagingDebuggerEndpointFilter::OnChanged()
```

Границы Ctags · строки 64–67

```
66 Возвращает ChangedEvent
```

<a id="sym-476100"></a>

## FMessagingDebuggerMessageFilter::FilterEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerMessageFilter.h, строка 23 · function

```
bool FMessagingDebuggerMessageFilter::FilterEndpoint(const TSharedPtr<FMessageTracerMessageInfo> & MessageInfo) const
```

AST · строки 23–33

```
25 Если (!MessageInfo.IsValid())
27   Возвращает false
32 Возвращает true
```

<a id="sym-476101"></a>

## FMessagingDebuggerMessageFilter::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerMessageFilter.h, строка 42 · prototype

```
FMessagingDebuggerMessageFilter::DECLARE_EVENT(FMessagingDebuggerMessageFilter,FOnMessagingMessageFilterChanged)
```

Явное объявление · строки 42–42

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerMessageFilter,FOnMessagingMessageFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476102"></a>

## FMessagingDebuggerMessageFilter::OnChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerMessageFilter.h, строка 43 · function

```
FOnMessagingMessageFilterChanged & FMessagingDebuggerMessageFilter::OnChanged()
```

Границы Ctags · строки 43–46

```
45 Возвращает ChangedEvent
```

<a id="sym-476103"></a>

## FMessagingDebuggerModel::ClearVisibilities

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 11 · function

```
void FMessagingDebuggerModel::ClearVisibilities()
```

AST · строки 11–17

```
13 Вызывает InvisibleEndpoints.Empty()
14 Вызывает InvisibleTypes.Empty()
16 Вызывает MessageVisibilityChangedEvent.Broadcast()
```

<a id="sym-476104"></a>

## FMessagingDebuggerModel::GetSelectedEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 20 · function

```
TSharedPtr<FMessageTracerEndpointInfo> FMessagingDebuggerModel::GetSelectedEndpoint() const
```

AST · строки 20–23

```
22 Возвращает SelectedEndpoint
```

<a id="sym-476105"></a>

## FMessagingDebuggerModel::GetSelectedMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 26 · function

```
TSharedPtr<FMessageTracerMessageInfo> FMessagingDebuggerModel::GetSelectedMessage() const
```

AST · строки 26–29

```
28 Возвращает SelectedMessage
```

<a id="sym-476106"></a>

## FMessagingDebuggerModel::IsEndpointVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 32 · function

```
bool FMessagingDebuggerModel::IsEndpointVisible(const TSharedRef<FMessageTracerEndpointInfo> & EndpointInfo) const
```

AST · строки 32–35

```
34 Возвращает !InvisibleEndpoints.Contains(EndpointInfo)
```

<a id="sym-476107"></a>

## FMessagingDebuggerModel::IsMessageVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 38 · function

```
bool FMessagingDebuggerModel::IsMessageVisible(const TSharedRef<FMessageTracerMessageInfo> & MessageInfo) const
```

AST · строки 38–59

```
40 Если (!IsEndpointVisible(MessageInfo->SenderInfo.ToSharedRef()) || !IsTypeVisible(MessageInfo->TypeInfo.ToSharedRef()))
42   Возвращает false
45 Если (MessageInfo->DispatchStates.Num() > 0)
47   Перебор — for (const auto& DispatchStatePair : MessageInfo->DispatchStates)
49     Объявляет — const TSharedPtr<FMessageTracerDispatchState>& DispatchState = DispatchStatePair.Value;
51     Если (IsEndpointVisible(DispatchState->EndpointInfo.ToSharedRef()))
53       Возвращает true
58 Возвращает true
```

<a id="sym-476108"></a>

## FMessagingDebuggerModel::IsTypeVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 62 · function

```
bool FMessagingDebuggerModel::IsTypeVisible(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo) const
```

AST · строки 62–65

```
64 Возвращает !InvisibleTypes.Contains(TypeInfo)
```

<a id="sym-476109"></a>

## FMessagingDebuggerModel::SelectEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 68 · function

```
void FMessagingDebuggerModel::SelectEndpoint(const TSharedPtr<FMessageTracerEndpointInfo> & EndpointInfo)
```

AST · строки 68–75

```
70 Если (SelectedEndpoint != EndpointInfo)
72   Записывает в SelectedEndpoint значение EndpointInfo
73   Вызывает SelectedEndpointChangedEvent.Broadcast()
```

<a id="sym-476110"></a>

## FMessagingDebuggerModel::SelectMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 78 · function

```
void FMessagingDebuggerModel::SelectMessage(const TSharedPtr<FMessageTracerMessageInfo> & MessageInfo)
```

AST · строки 78–85

```
80 Если (SelectedMessage != MessageInfo)
82   Записывает в SelectedMessage значение MessageInfo
83   Вызывает SelectedMessageChangedEvent.Broadcast()
```

<a id="sym-476111"></a>

## FMessagingDebuggerModel::SetEndpointVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 88 · function

```
void FMessagingDebuggerModel::SetEndpointVisibility(const TSharedRef<FMessageTracerEndpointInfo> & EndpointInfo,bool Visible)
```

AST · строки 88–100

```
90 Если (Visible)
92   Вызывает InvisibleEndpoints.Remove(EndpointInfo)
94 Иначе
96   Вызывает InvisibleEndpoints.AddUnique(EndpointInfo)
99 Вызывает MessageVisibilityChangedEvent.Broadcast()
```

<a id="sym-476112"></a>

## FMessagingDebuggerModel::SetTypeVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.cpp, строка 103 · function

```
void FMessagingDebuggerModel::SetTypeVisibility(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo,bool Visible)
```

AST · строки 103–115

```
105 Если (Visible)
107   Вызывает InvisibleTypes.Remove(TypeInfo)
109 Иначе
111   Вызывает InvisibleTypes.AddUnique(TypeInfo)
114 Вызывает MessageVisibilityChangedEvent.Broadcast()
```

<a id="sym-476113"></a>

## FMessagingDebuggerModel::ClearVisibilities

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 22 · prototype

```
void FMessagingDebuggerModel::ClearVisibilities()
```

[Разбор связанной реализации](symbols-0477.md#sym-476103)

Комментарий исходника

```
Clears all visibility filters (to show all messages).
```

<a id="sym-476114"></a>

## FMessagingDebuggerModel::GetSelectedEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 29 · prototype

```
TSharedPtr<FMessageTracerEndpointInfo> FMessagingDebuggerModel::GetSelectedEndpoint() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476104)

Комментарий исходника

```
Gets the endpoint that is currently selected in the endpoint list.

@return The selected endpoint.
```

<a id="sym-476115"></a>

## FMessagingDebuggerModel::GetSelectedMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 36 · prototype

```
TSharedPtr<FMessageTracerMessageInfo> FMessagingDebuggerModel::GetSelectedMessage() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476105)

Комментарий исходника

```
Gets the message that is currently selected in the message history.

@return The selected message.
```

<a id="sym-476116"></a>

## FMessagingDebuggerModel::IsEndpointVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 44 · prototype

```
bool FMessagingDebuggerModel::IsEndpointVisible(const TSharedRef<FMessageTracerEndpointInfo> & EndpointInfo) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476106)

Комментарий исходника

```
Checks whether messages of the given message endpoint should be visible.

@param Endpoint The information of the endpoint to check.
@return true if the endpoint's messages should be visible, false otherwise.
```

<a id="sym-476117"></a>

## FMessagingDebuggerModel::IsMessageVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 52 · prototype

```
bool FMessagingDebuggerModel::IsMessageVisible(const TSharedRef<FMessageTracerMessageInfo> & MessageInfo) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476107)

Комментарий исходника

```
Checks whether the given message should be visible.

@param MessageInfo The information of the message to check.
@return true if the message should be visible, false otherwise.
```

<a id="sym-476118"></a>

## FMessagingDebuggerModel::IsTypeVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 60 · prototype

```
bool FMessagingDebuggerModel::IsTypeVisible(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476108)

Комментарий исходника

```
Checks whether messages of the given type should be visible.

@param TypeInfo The information of the message type to check.
@return true if messages of the given type should be visible, false otherwise.
```

<a id="sym-476119"></a>

## FMessagingDebuggerModel::SelectEndpoint

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 67 · prototype

```
void FMessagingDebuggerModel::SelectEndpoint(const TSharedPtr<FMessageTracerEndpointInfo> & EndpointInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476109)

Комментарий исходника

```
Selects the specified endpoint (or none if nullptr).

@param EndpointInfo The information of the endpoint to select.
```

<a id="sym-476120"></a>

## FMessagingDebuggerModel::SelectMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 74 · prototype

```
void FMessagingDebuggerModel::SelectMessage(const TSharedPtr<FMessageTracerMessageInfo> & MessageInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476110)

Комментарий исходника

```
Selects the specified message (or none if nullptr).

@param MessageInfo The information of the message to select.
```

<a id="sym-476121"></a>

## FMessagingDebuggerModel::SetEndpointVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 82 · prototype

```
void FMessagingDebuggerModel::SetEndpointVisibility(const TSharedRef<FMessageTracerEndpointInfo> & EndpointInfo,bool Visible)
```

[Разбор связанной реализации](symbols-0477.md#sym-476111)

Комментарий исходника

```
Sets whether messages for the given endpoint should be visible.

@param Endpoint The information for the endpoint.
@param Visible Whether the endpoint's messages should be visible or not.
```

<a id="sym-476122"></a>

## FMessagingDebuggerModel::SetTypeVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 90 · prototype

```
void FMessagingDebuggerModel::SetTypeVisibility(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo,bool Visible)
```

[Разбор связанной реализации](symbols-0477.md#sym-476112)

Комментарий исходника

```
Sets whether messages for the given message type should be visible.

@param Endpoint The information for the message type.
@param Visible Whether messages of the given type should be visible or not.
```

<a id="sym-476123"></a>

## FMessagingDebuggerModel::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 99 · prototype

```
FMessagingDebuggerModel::DECLARE_EVENT(FMessagingDebuggerModel,FOnMessageVisibilityChanged)
```

Явное объявление · строки 99–99

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerModel,FOnMessageVisibilityChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476124"></a>

## FMessagingDebuggerModel::OnMessageVisibilityChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 100 · function

```
FOnMessageVisibilityChanged & FMessagingDebuggerModel::OnMessageVisibilityChanged()
```

Границы Ctags · строки 100–103

```
102 Возвращает MessageVisibilityChangedEvent
```

<a id="sym-476125"></a>

## FMessagingDebuggerModel::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 110 · prototype

```
FMessagingDebuggerModel::DECLARE_EVENT(FMessagingDebuggerModel,FOnSelectedEndpointChanged)
```

Явное объявление · строки 110–110

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerModel,FOnSelectedEndpointChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476126"></a>

## FMessagingDebuggerModel::OnSelectedEndpointChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 111 · function

```
FOnSelectedEndpointChanged & FMessagingDebuggerModel::OnSelectedEndpointChanged()
```

Границы Ctags · строки 111–114

```
113 Возвращает SelectedEndpointChangedEvent
```

<a id="sym-476127"></a>

## FMessagingDebuggerModel::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 121 · prototype

```
FMessagingDebuggerModel::DECLARE_EVENT(FMessagingDebuggerModel,FOnSelectedMessageChanged)
```

Явное объявление · строки 121–121

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerModel,FOnSelectedMessageChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476128"></a>

## FMessagingDebuggerModel::OnSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerModel.h, строка 122 · function

```
FOnSelectedMessageChanged & FMessagingDebuggerModel::OnSelectedMessageChanged()
```

Границы Ctags · строки 122–125

```
124 Возвращает SelectedMessageChangedEvent
```

<a id="sym-476129"></a>

## FMessagingDebuggerTypeFilter::FilterType

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerTypeFilter.h, строка 21 · function

```
bool FMessagingDebuggerTypeFilter::FilterType(const TSharedPtr<FMessageTracerTypeInfo> & TypeInfo) const
```

AST · строки 21–45

```
23 Если (!TypeInfo.IsValid())
25   Возвращает false
29 Объявляет — TArray<FString> FilterSubstrings;
31 Если (FilterString.ParseIntoArray(FilterSubstrings, TEXT(" "), true) > 0)
33   Объявляет — FString TypeName = TypeInfo->TypePathName.ToString();
35   Цикл — for (int32 SubstringIndex = 0; SubstringIndex < FilterSubstrings.Num(); ++SubstringIndex)
37     Если (!TypeName.Contains(FilterSubstrings[SubstringIndex]))
39       Возвращает false
44 Возвращает true
```

<a id="sym-476130"></a>

## FMessagingDebuggerTypeFilter::SetFilterString

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerTypeFilter.h, строка 52 · function

```
void FMessagingDebuggerTypeFilter::SetFilterString(const FString & InFilterString)
```

AST · строки 52–56

```
54 Записывает в FilterString значение InFilterString
55 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-476131"></a>

## FMessagingDebuggerTypeFilter::DECLARE_EVENT

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerTypeFilter.h, строка 65 · prototype

```
FMessagingDebuggerTypeFilter::DECLARE_EVENT(FMessagingDebuggerTypeFilter,FOnMessagingEndpointFilterChanged)
```

Явное объявление · строки 65–65

```
Объявляет событие. Аргументы объявления — (FMessagingDebuggerTypeFilter,FOnMessagingEndpointFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-476132"></a>

## FMessagingDebuggerTypeFilter::OnChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Models/MessagingDebuggerTypeFilter.h, строка 66 · function

```
FOnMessagingEndpointFilterChanged & FMessagingDebuggerTypeFilter::OnChanged()
```

Границы Ctags · строки 66–69

```
68 Возвращает ChangedEvent
```

<a id="sym-476133"></a>

## FMessagingDebuggerStyle::FMessagingDebuggerStyle

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Styles/MessagingDebuggerStyle.h, строка 27 · function

```
FMessagingDebuggerStyle::FMessagingDebuggerStyle()
```

AST · строки 27–101

```
28 Инициализирует — : FSlateStyleSet("MessagingDebuggerStyle")
30 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
31 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
32 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
34 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Messaging/MessagingDebugger/Content"))
37 Вызывает Set("BreakpointBorder", new BOX_BRUSH("GroupBorder", FMargin(4.0f / 16.0f)))
38 Вызывает Set("GroupBorder", new BOX_BRUSH("GroupBorder", FMargin(4.0f / 16.0f)))
41 Вызывает Set("BreakpointsTabIcon", new IMAGE_BRUSH("icon_tab_Breakpoints_16x", Icon16x16))
42 Вызывает Set("EndpointDetailsTabIcon", new IMAGE_BRUSH("icon_tab_EndpointDetails_16x", Icon16x16))
43 Вызывает Set("EndpointsTabIcon", new IMAGE_BRUSH("icon_tab_Endpoints_16x", Icon16x16))
44 Вызывает Set("InteractionGraphTabIcon", new IMAGE_BRUSH("icon_tab_InteractionGraph_16x", Icon16x16))
45 Вызывает Set("InterceptorsTabIcon", new IMAGE_BRUSH("icon_tab_Interceptors_16x", Icon16x16))
46 Вызывает Set("MessageDataTabIcon", new IMAGE_BRUSH("icon_tab_MessageData_16x", Icon16x16))
47 Вызывает Set("MessageDetailsTabIcon", new IMAGE_BRUSH("icon_tab_MessageDetails_16x", Icon16x16))
48 Вызывает Set("MessageHistoryTabIcon", new IMAGE_BRUSH("icon_tab_MessageHistory_16x", Icon16x16))
49 Вызывает Set("MessageTypesTabIcon", new IMAGE_BRUSH("icon_tab_MessageTypes_16x", Icon16x16))
50 Вызывает Set("MessagingDebuggerTabIcon", new IMAGE_BRUSH("icon_tab_MessagingDebugger_16x", Icon16x16))
51 Вызывает Set("ToolbarTabIcon", new IMAGE_BRUSH("icon_tab_Toolbar_16x", Icon16x16))
54 Вызывает Set("MessagingDebugger.BreakDebugger", new IMAGE_BRUSH("icon_debugger_break_40x", Icon40x40))
55 Вызывает Set("MessagingDebugger.BreakDebugger.Small", new IMAGE_BRUSH("icon_debugger_break_40x", Icon20x20))
56 Вызывает Set("MessagingDebugger.ClearHistory", new IMAGE_BRUSH("icon_history_clear_40x", Icon40x40))
57 Вызывает Set("MessagingDebugger.ClearHistory.Small", new IMAGE_BRUSH("icon_history_clear_40x", Icon20x20))
58 Вызывает Set("MessagingDebugger.ContinueDebugger", new IMAGE_BRUSH("icon_debugger_continue_40x", Icon40x40))
59 Вызывает Set("MessagingDebugger.ContinueDebugger.Small", new IMAGE_BRUSH("icon_debugger_continue_40x", Icon20x20))
60 Вызывает Set("MessagingDebugger.StartDebugger", new IMAGE_BRUSH("icon_debugger_start_40x", Icon40x40))
61 Вызывает Set("MessagingDebugger.StartDebugger.Small", new IMAGE_BRUSH("icon_debugger_start_40x", Icon20x20))
62 Вызывает Set("MessagingDebugger.StepDebugger", new IMAGE_BRUSH("icon_debugger_step_40x", Icon40x40))
63 Вызывает Set("MessagingDebugger.StepDebugger.Small", new IMAGE_BRUSH("icon_debugger_step_40x", Icon20x20))
64 Вызывает Set("MessagingDebugger.StopDebugger", new IMAGE_BRUSH("icon_debugger_stop_40x", Icon40x40))
65 Вызывает Set("MessagingDebugger.StopDebugger.Small", new IMAGE_BRUSH("icon_debugger_stop_40x", Icon20x20))
68 Вызывает Set("Break", new IMAGE_BRUSH("icon_break_16x", Icon16x16))
69 Вызывает Set("BreakColumn", new IMAGE_BRUSH("BreakpointBorder", Icon16x16))
70 Вызывает Set("BreakDisabled", new IMAGE_BRUSH("icon_break_disabled_16x", Icon16x16))
71 Вызывает Set("BreakIn", new IMAGE_BRUSH("icon_break_in_16x", Icon16x16))
72 Вызывает Set("BreakOut", new IMAGE_BRUSH("icon_break_out_16x", Icon16x16))
73 Вызывает Set("BreakInOut", new IMAGE_BRUSH("icon_break_inout_16x", Icon16x16))
74 Вызывает Set("DispatchDirect", new IMAGE_BRUSH("icon_dispatch_direct_16x", Icon16x16))
75 Вызывает Set("DispatchPending", new IMAGE_BRUSH("icon_dispatch_pending_16x", Icon16x16))
76 Вызывает Set("DispatchTaskGraph", new IMAGE_BRUSH("icon_dispatch_taskgraph_16x", Icon16x16))
77 Вызывает Set("DeadMessage", new IMAGE_BRUSH("icon_message_dead_16x", Icon16x16))
78 Вызывает Set("ForwardedMessage", new IMAGE_BRUSH("icon_message_forwarded_16x", Icon16x16))
79 Вызывает Set("InboundMessage", new IMAGE_BRUSH("icon_message_inbound_16x", Icon16x16))
80 Вызывает Set("LocalEndpoint", new IMAGE_BRUSH("icon_endpoint_local_16x", Icon16x16))
81 Вызывает Set("OutboundMessage", new IMAGE_BRUSH("icon_message_outbound_16x", Icon16x16))
82 Вызывает Set("PublishedMessage", new IMAGE_BRUSH("icon_message_published_16x", Icon16x16))
83 Вызывает Set("RemoteEndpoint", new IMAGE_BRUSH("icon_endpoint_remote_16x", Icon16x16))
84 Вызывает Set("SentMessage", new IMAGE_BRUSH("icon_message_sent_16x", Icon16x16))
85 Вызывает Set("Visibility", new IMAGE_BRUSH("icon_visible_16x", Icon16x16))
87 Вызывает Set("VisibilityCheckbox", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16)) .SetUncheckedHoveredImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16)) .SetUncheckedPressedImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f))) .SetCheckedImage(IMAGE_BRUSH("icon_visible_16x", Icon16x16)) .SetCheckedHoveredImage(IMAGE_BRUSH("icon_visible_16x", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f))) .SetCheckedPressedImage(IMAGE_BRUSH("icon_visible_16x", Icon16x16)) .SetUndeterminedImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16)) .SetUndeterminedHoveredImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16)) .SetUndeterminedPressedImage(IMAGE_BRUSH("icon_invisible_16x", Icon16x16, FLinearColor(0.5f, 0.5f, 0.5f))) )
100 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-476134"></a>

## FMessagingDebuggerStyle::~FMessagingDebuggerStyle

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Styles/MessagingDebuggerStyle.h, строка 104 · function

```
FMessagingDebuggerStyle::~FMessagingDebuggerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-476135"></a>

## SMessagingBreakpoints::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.cpp, строка 19 · function

```
void SMessagingBreakpoints::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

AST · строки 19–59

```
21 Операция — typedef SListView<TSharedPtr<IMessageTracerBreakpoint, ESPMode::ThreadSafe>> IMessageTracerBreakPointPtr;
23 Записывает в Style значение InStyle
24 Записывает в Tracer значение InTracer
26 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // message list SAssignNew(BreakpointListView, IMessageTracerBreakPointPtr) .ListItemsSource(&BreakpointList) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SMessagingBreakpoints::HandleBreakpointListGenerateRow) .OnSelectionChanged(this, &SMessagingBreakpoints::HandleBreakpointListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("BreakpointListNameColumnHeader", "Name")) .FillWidth(1.0f) + SHeaderRow::Column("HitCount") .DefaultLabel(LOCTEXT("BreakpointListHitCountColumnHeader", "Hit Count")) .FixedWidth(64.0f) ) ] ] ]
```

<a id="sym-476136"></a>

## SMessagingBreakpoints::HandleBreakpointListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.cpp, строка 65 · function

```
TSharedRef<ITableRow> SMessagingBreakpoints::HandleBreakpointListGenerateRow(TSharedPtr<IMessageTracerBreakpoint,ESPMode::ThreadSafe> Breakpoint,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 65–69

```
67 Возвращает SNew(SMessagingBreakpointsTableRow, OwnerTable, Breakpoint.ToSharedRef()) .Style(Style)
```

<a id="sym-476137"></a>

## SMessagingBreakpoints::HandleBreakpointListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.cpp, строка 72 · function

```
void SMessagingBreakpoints::HandleBreakpointListSelectionChanged(TSharedPtr<IMessageTracerBreakpoint,ESPMode::ThreadSafe> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-476138"></a>

## SMessagingBreakpoints::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.h, строка 25 · function

```
SMessagingBreakpoints::SLATE_BEGIN_ARGS(SMessagingBreakpoints)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476139"></a>

## SMessagingBreakpoints::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.h, строка 37 · prototype

```
void SMessagingBreakpoints::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

[Разбор связанной реализации](symbols-0477.md#sym-476135)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InStyle The visual style to use for this widget.
@param InTracer The message tracer.
```

<a id="sym-476140"></a>

## SMessagingBreakpoints::HandleBreakpointListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.h, строка 42 · prototype

```
TSharedRef<ITableRow> SMessagingBreakpoints::HandleBreakpointListGenerateRow(TSharedPtr<IMessageTracerBreakpoint,ESPMode::ThreadSafe> EndpointInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476136)

Комментарий исходника

```
Handles generating a row widget for the endpoint list view.
```

<a id="sym-476141"></a>

## SMessagingBreakpoints::HandleBreakpointListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpoints.h, строка 45 · prototype

```
void SMessagingBreakpoints::HandleBreakpointListSelectionChanged(TSharedPtr<IMessageTracerBreakpoint,ESPMode::ThreadSafe> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476137)

Комментарий исходника

```
Handles the selection of endpoints.
```

<a id="sym-476142"></a>

## SMessagingBreakpointsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpointsTableRow.cpp, строка 17 · function

```
void SMessagingBreakpointsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<IMessageTracerBreakpoint,ESPMode::ThreadSafe> InBreakpoint)
```

AST · строки 17–25

```
19 Вызывает check(InArgs._Style.IsValid())
21 Записывает в Breakpoint значение InBreakpoint
22 Записывает в Style значение InArgs._Style
24 Вызывает SMultiColumnTableRow<TSharedPtr<IMessageTracerBreakpoint, ESPMode::ThreadSafe>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476143"></a>

## SMessagingBreakpointsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpointsTableRow.cpp, строка 32 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingBreakpointsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 32–64

```
34 Если (ColumnName == "HitCount")
36   Возвращает SNullWidget::NullWidget
38 Иначе
38   Если (ColumnName == "Name")
40     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) [ SNew(SImage) .Image(Style->GetBrush("BreakDisabled")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TempNameColumn", "@todo")) ]
63 Возвращает SNullWidget::NullWidget
```

<a id="sym-476144"></a>

## SMessagingBreakpointsTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpointsTableRow.h, строка 22 · function

```
SMessagingBreakpointsTableRow::SLATE_BEGIN_ARGS(SMessagingBreakpointsTableRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-476145"></a>

## SMessagingBreakpointsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpointsTableRow.h, строка 34 · prototype

```
void SMessagingBreakpointsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<IMessageTracerBreakpoint,ESPMode::ThreadSafe> InBreakpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476142)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476146"></a>

## SMessagingBreakpointsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Breakpoints/SMessagingBreakpointsTableRow.h, строка 40 · prototype

```
TSharedRef<SWidget> SMessagingBreakpointsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476147"></a>

## SMessagingAddressTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.cpp, строка 26 · function

```
void SMessagingAddressTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

AST · строки 26–36

```
28 Вызывает check(InArgs._Style.IsValid())
29 Вызывает check(InArgs._AddressInfo.IsValid())
31 Записывает в AddressInfo значение InArgs._AddressInfo
32 Записывает в Model значение InModel
33 Записывает в Style значение InArgs._Style
35 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerAddressInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476148"></a>

## SMessagingAddressTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingAddressTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 43–77

```
45 Если (ColumnName == "Address")
47   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(AddressInfo->Address.ToString())) ]
55 Иначе
55   Если (ColumnName == "TimeRegistered")
57     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(AddressInfo->TimeRegistered - GStartTime, &MessagingAddressTableRow::TimeRegisteredFormattingOptions)) ]
65   Иначе
65     Если (ColumnName == "TimeUnregistered")
67       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMessagingAddressTableRow::HandleTimeUnregisteredText) ]
76 Возвращает SNullWidget::NullWidget
```

<a id="sym-476149"></a>

## SMessagingAddressTableRow::HandleTimeUnregisteredText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.cpp, строка 84 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SMessagingAddressTableRow::HandleTimeUnregisteredText() const
```

AST · строки 84–92

```
86 Если (AddressInfo->TimeUnregistered > 0.0)
88   Возвращает FText::AsNumber(AddressInfo->TimeUnregistered - GStartTime, &MessagingAddressTableRow::TimeRegisteredFormattingOptions)
91 Возвращает LOCTEXT("Never", "Never")
```

<a id="sym-476150"></a>

## SMessagingAddressTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.h, строка 25 · function

```
SMessagingAddressTableRow::SLATE_BEGIN_ARGS(SMessagingAddressTableRow)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476151"></a>

## SMessagingAddressTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.h, строка 38 · prototype

```
void SMessagingAddressTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

[Разбор связанной реализации](symbols-0477.md#sym-476147)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476152"></a>

## SMessagingAddressTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.h, строка 44 · prototype

```
TSharedRef<SWidget> SMessagingAddressTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476153"></a>

## SMessagingAddressTableRow::HandleTimeUnregisteredText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingAddressTableRow.h, строка 49 · prototype

```
FText SMessagingAddressTableRow::HandleTimeUnregisteredText() const
```

Комментарий исходника

```
Callback for getting the timestamp at which the address was unregistered.
```

<a id="sym-476154"></a>

## SMessagingEndpointDetails::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 20 · function

```
void SMessagingEndpointDetails::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 20–103

```
22 Записывает в Model значение InModel
23 Записывает в Style значение InStyle
25 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SGridPanel) .FillColumn(1, 1.0f) // received messages count + SGridPanel::Slot(0, 0) .Padding(0.0f, 4.0f, 32.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("EndpointDetailsReceivedMessagesLabel", "Messages Received:")) ] + SGridPanel::Slot(1, 0) .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SMessagingEndpointDetails::HandleEndpointDetailsReceivedMessagesText) ] // sent messages count + SGridPanel::Slot(0, 1) .Padding(0.0f, 4.0f, 32.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("EndpointDetailsReceivedLabel", "Messages Sent:")) ] + SGridPanel::Slot(1, 1) .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SMessagingEndpointDetails::HandleEndpointDetailsSentMessagesText) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // address list SAssignNew(AddressListView, SListView<TSharedPtr<FMessageTracerAddressInfo>>) .ListItemsSource(&AddressList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMessagingEndpointDetails::HandleAddressListGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Address") .DefaultLabel(FText::FromString(TEXT("Addresses"))) .FillWidth(1.0f) + SHeaderRow::Column("TimeRegistered") .DefaultLabel(LOCTEXT("AddressListTimeRegisteredColumnHeader", "Time Registered")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) + SHeaderRow::Column("TimeUnregistered") .DefaultLabel(LOCTEXT("AddressListTimeUnregisteredColumnHeader", "Time Unregistered")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) ) ] ] ]
```

<a id="sym-476155"></a>

## SMessagingEndpointDetails::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 109 · function

```
void SMessagingEndpointDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление RefreshAddressInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает RefreshAddressInfo()
```

<a id="sym-476156"></a>

## SMessagingEndpointDetails::RefreshAddressInfo

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 118 · function

```
void SMessagingEndpointDetails::RefreshAddressInfo()
```

AST · строки 118–132

```
120 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> SelectedEndpoint = Model->GetSelectedEndpoint();
122 Если (SelectedEndpoint.IsValid())
124   Вызывает SelectedEndpoint->AddressInfos.GenerateValueArray(AddressList)
126 Иначе
128   Вызывает AddressList.Reset()
131 Вызывает AddressListView->RequestListRefresh()
```

<a id="sym-476157"></a>

## SMessagingEndpointDetails::HandleAddressListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 138 · function

```
TSharedRef<ITableRow> SMessagingEndpointDetails::HandleAddressListGenerateRow(TSharedPtr<FMessageTracerAddressInfo> AddressInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 138–143

```
140 Возвращает SNew(SMessagingAddressTableRow, OwnerTable, Model.ToSharedRef()) .AddressInfo(AddressInfo) .Style(Style)
```

<a id="sym-476158"></a>

## SMessagingEndpointDetails::HandleEndpointDetailsReceivedMessagesText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 146 · function

```
FText SMessagingEndpointDetails::HandleEndpointDetailsReceivedMessagesText() const
```

AST · строки 146–156

```
148 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> SelectedEndpoint = Model->GetSelectedEndpoint();
150 Если (SelectedEndpoint.IsValid())
152   Возвращает FText::AsNumber(SelectedEndpoint->ReceivedMessages.Num())
155 Возвращает FText::GetEmpty()
```

<a id="sym-476159"></a>

## SMessagingEndpointDetails::HandleEndpointDetailsSentMessagesText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.cpp, строка 159 · function

```
FText SMessagingEndpointDetails::HandleEndpointDetailsSentMessagesText() const
```

AST · строки 159–169

```
161 Объявляет — TSharedPtr<FMessageTracerEndpointInfo> SelectedEndpoint = Model->GetSelectedEndpoint();
163 Если (SelectedEndpoint.IsValid())
165   Возвращает FText::AsNumber(SelectedEndpoint->SentMessages.Num())
168 Возвращает FText::GetEmpty()
```

<a id="sym-476160"></a>

## SMessagingEndpointDetails::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 25 · function

```
SMessagingEndpointDetails::SLATE_BEGIN_ARGS(SMessagingEndpointDetails)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476161"></a>

## SMessagingEndpointDetails::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 37 · prototype

```
void SMessagingEndpointDetails::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0477.md#sym-476154)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
```

<a id="sym-476162"></a>

## SMessagingEndpointDetails::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 43 · prototype

```
void SMessagingEndpointDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476155)

<a id="sym-476163"></a>

## SMessagingEndpointDetails::RefreshAddressInfo

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 48 · prototype

```
void SMessagingEndpointDetails::RefreshAddressInfo()
```

[Разбор связанной реализации](symbols-0477.md#sym-476156)

Комментарий исходника

```
Refreshes the endpoint's address information.
```

<a id="sym-476164"></a>

## SMessagingEndpointDetails::HandleAddressListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 53 · prototype

```
TSharedRef<ITableRow> SMessagingEndpointDetails::HandleAddressListGenerateRow(TSharedPtr<FMessageTracerAddressInfo> AddressInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476157)

Комментарий исходника

```
Callback for generating a row widget for the address list view.
```

<a id="sym-476165"></a>

## SMessagingEndpointDetails::HandleEndpointDetailsReceivedMessagesText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 56 · prototype

```
FText SMessagingEndpointDetails::HandleEndpointDetailsReceivedMessagesText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476158)

Комментарий исходника

```
Callback for getting the number of received messages.
```

<a id="sym-476166"></a>

## SMessagingEndpointDetails::HandleEndpointDetailsSentMessagesText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/EndpointDetails/SMessagingEndpointDetails.h, строка 59 · prototype

```
FText SMessagingEndpointDetails::HandleEndpointDetailsSentMessagesText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476159)

Комментарий исходника

```
Callback for getting the number of sent messages.
```

<a id="sym-476167"></a>

## SMessagingEndpoints::~SMessagingEndpoints

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 22 · function

```
SMessagingEndpoints::~SMessagingEndpoints()
```

AST · строки 22–28

```
24 Если (Model.IsValid())
26   Вызывает Model->OnSelectedMessageChanged().RemoveAll(this)
```

<a id="sym-476168"></a>

## SMessagingEndpoints::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 35 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingEndpoints::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

AST · строки 35–123

```
37 Записывает в Filter значение MakeShareable(new FMessagingDebuggerEndpointFilter())
38 Записывает в Model значение InModel
39 Записывает в Style значение InStyle
40 Записывает в Tracer значение InTracer
42 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("EndpointFilterAreaTitle", "Endpoint Filter")) .InitiallyCollapsed(true) .Padding(8.0f) .BodyContent() [ // filter bar SNew(SMessagingEndpointsFilterBar, Filter.ToSharedRef()) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // message list SAssignNew(EndpointListView, SListView<TSharedPtr<FMessageTracerEndpointInfo>>) .ListItemsSource(&EndpointList) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SMessagingEndpoints::HandleEndpointListGenerateRow) .OnSelectionChanged(this, &SMessagingEndpoints::HandleEndpointListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Break") .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(InStyle->GetBrush("BreakColumn")) .ToolTipText(LOCTEXT("EndpointListBreakpointsColumnTooltip", "Breakpoints")) ] + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("EndpointListNameColumnHeader", "Name")) .FillWidth(0.9f) + SHeaderRow::Column("Messages") .FillWidth(0.1f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(Style->GetBrush("SentMessage")) .ToolTipText(LOCTEXT("TypeListMessagesColumnTooltip", "Number of sent and received messages")) ] + SHeaderRow::Column("Visibility") .FixedWidth(26.0f) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(InStyle->GetBrush("Visibility")) .ToolTipText(LOCTEXT("EndpointListVisibilityColumnTooltip", "Visibility")) ] ) ] ] ]
121 Вызывает Filter->OnChanged().AddRaw(this, &SMessagingEndpoints::HandleFilterChanged)
122 Вызывает Model->OnSelectedMessageChanged().AddRaw(this, &SMessagingEndpoints::HandleModelSelectedMessageChanged)
```

<a id="sym-476169"></a>

## SMessagingEndpoints::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 126 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingEndpoints::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление ReloadEndpointList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–130

```
129 Вызывает ReloadEndpointList()
```

<a id="sym-476170"></a>

## SMessagingEndpoints::ReloadEndpointList

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 136 · function

```
void SMessagingEndpoints::ReloadEndpointList()
```

AST · строки 136–154

```
138 Вызывает EndpointList.Reset()
140 Объявляет — TArray<TSharedPtr<FMessageTracerEndpointInfo>> OutEndpoints;
141 Вызывает Tracer->GetEndpoints(OutEndpoints)
143 Цикл — for (int32 EndpointIndex = 0; EndpointIndex < OutEndpoints.Num(); ++EndpointIndex)
145   Объявляет — const TSharedPtr<FMessageTracerEndpointInfo>& Endpoint = OutEndpoints[EndpointIndex];
147   Если (Filter->FilterEndpoint(Endpoint))
149     Вызывает EndpointList.Add(Endpoint)
153 Вызывает EndpointListView->RequestListRefresh()
```

<a id="sym-476171"></a>

## SMessagingEndpoints::HandleEndpointListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 160 · function

```
TSharedRef<ITableRow> SMessagingEndpoints::HandleEndpointListGenerateRow(TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 160–167

```
162 Возвращает SNew(SMessagingEndpointsTableRow, OwnerTable, Model.ToSharedRef()) .EndpointInfo(EndpointInfo) .HighlightText(this, &SMessagingEndpoints::HandleEndpointListGetHighlightText) .Style(Style)
```

<a id="sym-476172"></a>

## SMessagingEndpoints::HandleEndpointListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 170 · function

```
FText SMessagingEndpoints::HandleEndpointListGetHighlightText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–174

```
172 Возвращает FText::GetEmpty()
```

<a id="sym-476173"></a>

## SMessagingEndpoints::HandleEndpointListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 177 · function

```
void SMessagingEndpoints::HandleEndpointListSelectionChanged(TSharedPtr<FMessageTracerEndpointInfo> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 177–187

```
179 Если (EndpointListView->GetSelectedItems().Num() == 1)
181   Вызывает Model->SelectEndpoint(InItem)
183 Иначе
185   Вызывает Model->SelectEndpoint(nullptr)
```

<a id="sym-476174"></a>

## SMessagingEndpoints::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 190 · function

```
void SMessagingEndpoints::HandleFilterChanged()
```

Передаёт управление ReloadEndpointList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает ReloadEndpointList()
```

<a id="sym-476175"></a>

## SMessagingEndpoints::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.cpp, строка 196 · function

```
void SMessagingEndpoints::HandleModelSelectedMessageChanged()
```

AST · строки 196–204

```
198 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
200 Если (SelectedMessage.IsValid())
202   Вызывает EndpointListView->SetSelection(SelectedMessage->SenderInfo)
```

<a id="sym-476176"></a>

## SMessagingEndpoints::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 28 · function

```
SMessagingEndpoints::SLATE_BEGIN_ARGS(SMessagingEndpoints)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-476177"></a>

## SMessagingEndpoints::~SMessagingEndpoints

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 34 · prototype

```
SMessagingEndpoints::~SMessagingEndpoints()
```

[Разбор связанной реализации](symbols-0477.md#sym-476167)

Комментарий исходника

```
Destructor.
```

<a id="sym-476178"></a>

## SMessagingEndpoints::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 46 · prototype

```
void SMessagingEndpoints::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
@param InTracer The message tracer.
```

<a id="sym-476179"></a>

## SMessagingEndpoints::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 52 · prototype

```
void SMessagingEndpoints::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-476180"></a>

## SMessagingEndpoints::ReloadEndpointList

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 57 · prototype

```
void SMessagingEndpoints::ReloadEndpointList()
```

[Разбор связанной реализации](symbols-0477.md#sym-476170)

Комментарий исходника

```
Reloads the list of endpoints.
```

<a id="sym-476181"></a>

## SMessagingEndpoints::HandleEndpointListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 62 · prototype

```
TSharedRef<ITableRow> SMessagingEndpoints::HandleEndpointListGenerateRow(TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476171)

Комментарий исходника

```
Handles generating a row widget for the endpoint list view.
```

<a id="sym-476182"></a>

## SMessagingEndpoints::HandleEndpointListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 65 · prototype

```
FText SMessagingEndpoints::HandleEndpointListGetHighlightText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476172)

Комментарий исходника

```
Handles getting the highlight string for endpoints.
```

<a id="sym-476183"></a>

## SMessagingEndpoints::HandleEndpointListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 68 · prototype

```
void SMessagingEndpoints::HandleEndpointListSelectionChanged(TSharedPtr<FMessageTracerEndpointInfo> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476173)

Комментарий исходника

```
Handles the selection of endpoints.
```

<a id="sym-476184"></a>

## SMessagingEndpoints::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 71 · prototype

```
void SMessagingEndpoints::HandleFilterChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476174)

Комментарий исходника

```
Handles endpoint filter changes.
```

<a id="sym-476185"></a>

## SMessagingEndpoints::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpoints.h, строка 74 · prototype

```
void SMessagingEndpoints::HandleModelSelectedMessageChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476175)

Комментарий исходника

```
Callback for handling message selection changes.
```

<a id="sym-476186"></a>

## SMessagingEndpointsFilterBar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsFilterBar.cpp, строка 17 · function

```
void SMessagingEndpointsFilterBar::Construct(const FArguments & InArgs,TSharedRef<FMessagingDebuggerEndpointFilter> InFilter)
```

AST · строки 17–37

```
19 Записывает в Filter значение InFilter
21 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ // search box SNew(SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search endpoints")) .OnTextChanged_Lambda([this](const FText& NewText) { Filter->SetFilterString(NewText.ToString()); }) ] ]
```

<a id="sym-476187"></a>

## SMessagingEndpointsFilterBar::Construct::__anon7aa8870b0102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsFilterBar.cpp, строка 32 · function

```
SMessagingEndpointsFilterBar::Construct::__anon7aa8870b0102(const FText& NewText)
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [this]
33 Вызывает Filter->SetFilterString(NewText.ToString())
```

<a id="sym-476188"></a>

## SMessagingEndpointsFilterBar::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsFilterBar.h, строка 18 · function

```
SMessagingEndpointsFilterBar::SLATE_BEGIN_ARGS(SMessagingEndpointsFilterBar)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-476189"></a>

## SMessagingEndpointsFilterBar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsFilterBar.h, строка 29 · prototype

```
void SMessagingEndpointsFilterBar::Construct(const FArguments & InArgs,TSharedRef<FMessagingDebuggerEndpointFilter> InFilter)
```

[Разбор связанной реализации](symbols-0477.md#sym-476186)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InFilter The filter model.
```

<a id="sym-476190"></a>

## SMessagingEndpointsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 19 · function

```
void SMessagingEndpointsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

AST · строки 19–30

```
21 Вызывает check(InArgs._EndpointInfo.IsValid())
22 Вызывает check(InArgs._Style.IsValid())
24 Записывает в EndpointInfo значение InArgs._EndpointInfo
25 Записывает в Model значение InModel
26 Записывает в HighlightText значение InArgs._HighlightText
27 Записывает в Style значение InArgs._Style
29 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerEndpointInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476191"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingEndpointsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 37–110

```
39 Если (ColumnName == "Break")
41   Возвращает SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.33f)) .BorderImage(Style->GetBrush("BreakpointBorder"))
48 Иначе
48   Если (ColumnName == "Name")
50     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SImage) .Image(Style->GetBrush(EndpointInfo->Remote ? "RemoteEndpoint" : "LocalEndpoint")) .ToolTipText(EndpointInfo->Remote ? LOCTEXT("RemoteEndpointTooltip", "Remote Endpoint") : LOCTEXT("LocalEndpointTooltip", "Local Endpoint")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(HighlightText) .Text(FText::FromName(EndpointInfo->Name)) ]
71   Иначе
71     Если (ColumnName == "Messages")
73       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(HighlightText) .Text_Lambda([this]() -> FText { return FText::AsNumber(EndpointInfo->ReceivedMessages.Num() + EndpointInfo->SentMessages.Num()); }) .ToolTipText_Lambda([this]() -> FText { return FText::Format(LOCTEXT("MessagesTooltipTextFmt", "In: {0}\nOut: {1}"), FText::AsNumber(EndpointInfo->ReceivedMessages.Num()), FText::AsNumber(EndpointInfo->SentMessages.Num())); }) ]
89     Иначе
89       Если (ColumnName == "Visibility")
91         Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(&Style->GetWidgetStyle<FCheckBoxStyle>("VisibilityCheckbox")) .IsChecked_Lambda([this]() -> ECheckBoxState { return (Model->IsEndpointVisible(EndpointInfo.ToSharedRef())) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckState) { Model->SetEndpointVisibility(EndpointInfo.ToSharedRef(), (CheckState == ECheckBoxState::Checked)); }) .ToolTipText(LOCTEXT("VisibilityCheckboxTooltipText", "Toggle visibility of messages from or to this endpoint")) ]
109 Возвращает SNullWidget::NullWidget
```

<a id="sym-476192"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 79 · function

```
FText SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00102()
```

Лямбда AST · строки 79–81

```
79 Захват лямбды — [this]
80 Возвращает FText::AsNumber(EndpointInfo->ReceivedMessages.Num() + EndpointInfo->SentMessages.Num())
```

<a id="sym-476193"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00202

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 82 · function

```
FText SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00202()
```

Лямбда AST · строки 82–86

```
82 Захват лямбды — [this]
83 Возвращает FText::Format(LOCTEXT("MessagesTooltipTextFmt", "In: {0}\nOut: {1}"), FText::AsNumber(EndpointInfo->ReceivedMessages.Num()), FText::AsNumber(EndpointInfo->SentMessages.Num()))
```

<a id="sym-476194"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00302

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 97 · function

```
ECheckBoxState SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00302()
```

Лямбда AST · строки 97–101

```
97 Захват лямбды — [this]
98 Возвращает (Model->IsEndpointVisible(EndpointInfo.ToSharedRef())) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-476195"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00402

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.cpp, строка 102 · function

```
SMessagingEndpointsTableRow::GenerateWidgetForColumn::__anonf94b1dd00402(ECheckBoxState CheckState)
```

Лямбда AST · строки 102–104

```
102 Захват лямбды — [this]
103 Вызывает Model->SetEndpointVisibility(EndpointInfo.ToSharedRef(), (CheckState == ECheckBoxState::Checked))
```

<a id="sym-476196"></a>

## SMessagingEndpointsTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.h, строка 25 · function

```
SMessagingEndpointsTableRow::SLATE_BEGIN_ARGS(SMessagingEndpointsTableRow)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476197"></a>

## SMessagingEndpointsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.h, строка 39 · prototype

```
void SMessagingEndpointsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

[Разбор связанной реализации](symbols-0477.md#sym-476190)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476198"></a>

## SMessagingEndpointsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Endpoints/SMessagingEndpointsTableRow.h, строка 45 · prototype

```
TSharedRef<SWidget> SMessagingEndpointsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476199"></a>

## SMessagingGraph::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Graph/SMessagingGraph.cpp, строка 13 · function

```
void SMessagingGraph::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 13–20

```
15 Операция — ChildSlot [ SNullWidget::NullWidget // SAssignNew(GraphEditor, SGraphEditor) ]
```

<a id="sym-476200"></a>

## SMessagingGraph::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Graph/SMessagingGraph.h, строка 18 · function

```
SMessagingGraph::SLATE_BEGIN_ARGS(SMessagingGraph)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-476201"></a>

## SMessagingGraph::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Graph/SMessagingGraph.h, строка 29 · prototype

```
void SMessagingGraph::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0477.md#sym-476199)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InStyle The visual style to use for this widget.
```

<a id="sym-476202"></a>

## SMessagingHistory::~SMessagingHistory

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 23 · function

```
SMessagingHistory::~SMessagingHistory()
```

AST · строки 23–35

```
25 Если (Model.IsValid())
27   Вызывает Model->OnMessageVisibilityChanged().RemoveAll(this)
30 Если (Tracer.IsValid())
32   Вызывает Tracer->OnMessageAdded().RemoveAll(this)
33   Вызывает Tracer->OnMessagesReset().RemoveAll(this)
```

<a id="sym-476203"></a>

## SMessagingHistory::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 42 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingHistory::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

AST · строки 42–185

```
44 Записывает в Filter значение MakeShareable(new FMessagingDebuggerMessageFilter())
45 Записывает в Model значение InModel
46 Записывает в ShouldScrollToLast значение true
47 Записывает в Style значение InStyle
48 Записывает в Tracer значение InTracer
50 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // filter bar SNew(SMessagingHistoryFilterBar, Filter.ToSharedRef()) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // message list SAssignNew(MessageListView, SListView<TSharedPtr<FMessageTracerMessageInfo>>) .ListItemsSource(&MessageList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SMessagingHistory::HandleMessageListGenerateRow) .OnItemScrolledIntoView(this, &SMessagingHistory::HandleMessageListItemScrolledIntoView) .OnMouseButtonDoubleClick(this, &SMessagingHistory::HandleMessageListItemDoubleClick) .OnSelectionChanged(this, &SMessagingHistory::HandleMessageListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Flag") .DefaultLabel(FText::FromString(TEXT(" "))) .FixedWidth(20.0f) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column("TimeSent") .DefaultLabel(LOCTEXT("MessageListTimeSentColumnHeader", "Time Sent")) .FillWidth(0.15f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignCell(VAlign_Center) + SHeaderRow::Column("MessageType") .DefaultLabel(LOCTEXT("MessageListMessageTypeColumnHeader", "Message Type")) .FillWidth(0.3f) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Sender") .DefaultLabel(LOCTEXT("MessageListSenderColumnHeader", "Sender")) .FillWidth(0.4f) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Recipients") .DefaultLabel(LOCTEXT("MessageListRecipientsColumnHeader", "Recipients")) .FillWidth(0.15f) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Scope") .DefaultLabel(LOCTEXT("MessageListScopeColumnHeader", "Scope")) .FixedWidth(64.0f) .VAlignCell(VAlign_Center) + SHeaderRow::Column("RouteLatency") .DefaultLabel(LOCTEXT("MessageListRouteLatencyColumnHeader", "Routing Latency")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignCell(VAlign_Center) + SHeaderRow::Column("DispatchLatency") .DefaultLabel(LOCTEXT("MessageListDispatchLatencyColumnHeader", "Dispatch Latency")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignCell(VAlign_Center) + SHeaderRow::Column("HandleTime") .DefaultLabel(LOCTEXT("MessageListHandleTimeColumnHeader", "Handle Time")) .FixedWidth(80.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignCell(VAlign_Center) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(4.0f) [ // status bar SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessagingHistory::HandleStatusBarText) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .OnNavigate(this, &SMessagingHistory::HandleShowHiddenHyperlinkNavigate) .Text(LOCTEXT("ShowHiddenHyperlinkText", "show all")) .ToolTipText(LOCTEXT("NoCulturesHyperlinkTooltip", "Reset endpoint and message type visibility filters to make all messages visible.")) .Visibility(this, &SMessagingHistory::HandleShowHiddenHyperlinkVisibility) ] ] ] ]
179 Вызывает Filter->OnChanged().AddRaw(this, &SMessagingHistory::HandleFilterChanged)
180 Вызывает Model->OnMessageVisibilityChanged().AddRaw(this, &SMessagingHistory::HandleModelMessageVisibilityChanged)
181 Вызывает Tracer->OnMessageAdded().AddRaw(this, &SMessagingHistory::HandleTracerMessageAdded)
182 Вызывает Tracer->OnMessagesReset().AddRaw(this, &SMessagingHistory::HandleTracerMessagesReset)
184 Вызывает ReloadMessages()
```

<a id="sym-476204"></a>

## SMessagingHistory::AddMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 192 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingHistory::AddMessage(const TSharedRef<FMessageTracerMessageInfo> & MessageInfo)
```

AST · строки 192–208

```
194 Операция — ++TotalMessages
196 Если (!Model->IsMessageVisible(MessageInfo))
198   Завершает вызов без значения
201 Если (!Filter->FilterEndpoint(MessageInfo))
203   Завершает вызов без значения
206 Вызывает MessageList.Add(MessageInfo)
207 Вызывает MessageListView->RequestListRefresh()
```

<a id="sym-476205"></a>

## SMessagingHistory::ReloadMessages

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 211 · function

```
void SMessagingHistory::ReloadMessages()
```

AST · строки 211–227

```
213 Вызывает MessageList.Reset()
214 Записывает в TotalMessages значение 0
216 Объявляет — TArray<TSharedPtr<FMessageTracerMessageInfo>> Messages;
218 Если (Tracer->GetMessages(Messages) > 0)
220   Перебор — for (const auto& Message : Messages)
222     Вызывает AddMessage(Message.ToSharedRef())
226 Вызывает MessageListView->RequestListRefresh()
```

<a id="sym-476206"></a>

## SMessagingHistory::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 233 · function

```
void SMessagingHistory::HandleFilterChanged()
```

Передаёт управление ReloadMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает ReloadMessages()
```

<a id="sym-476207"></a>

## SMessagingHistory::HandleMessageListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 239 · function

```
TSharedRef<ITableRow> SMessagingHistory::HandleMessageListGenerateRow(TSharedPtr<FMessageTracerMessageInfo> MessageInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 239–245

```
241 Возвращает SNew(SMessagingHistoryTableRow, OwnerTable) .HighlightText(this, &SMessagingHistory::HandleMessageListGetHighlightText) .MessageInfo(MessageInfo) .Style(Style)
```

<a id="sym-476208"></a>

## SMessagingHistory::HandleMessageListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 248 · function

```
FText SMessagingHistory::HandleMessageListGetHighlightText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–252

```
250 Возвращает FText::GetEmpty()
```

<a id="sym-476209"></a>

## SMessagingHistory::HandleMessageListItemDoubleClick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 255 · function

```
void SMessagingHistory::HandleMessageListItemDoubleClick(TSharedPtr<FMessageTracerMessageInfo> Item)
```

AST · строки 255–258

```
256 Пустое тело функции.
```

<a id="sym-476210"></a>

## SMessagingHistory::HandleMessageListItemScrolledIntoView

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 261 · function

```
void SMessagingHistory::HandleMessageListItemScrolledIntoView(TSharedPtr<FMessageTracerMessageInfo> Item,const TSharedPtr<ITableRow> & TableRow)
```

AST · строки 261–271

```
263 Если (MessageList.Num() > 0)
265   Записывает в ShouldScrollToLast значение MessageListView->IsItemVisible(MessageList.Last())
267 Иначе
269   Записывает в ShouldScrollToLast значение true
```

<a id="sym-476211"></a>

## SMessagingHistory::HandleMessageListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 274 · function

```
void SMessagingHistory::HandleMessageListSelectionChanged(TSharedPtr<FMessageTracerMessageInfo> InItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление Model->SelectMessage с аргументами InItem. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает Model->SelectMessage(InItem)
```

<a id="sym-476212"></a>

## SMessagingHistory::HandleModelMessageVisibilityChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 280 · function

```
void SMessagingHistory::HandleModelMessageVisibilityChanged()
```

Передаёт управление ReloadMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает ReloadMessages()
```

<a id="sym-476213"></a>

## SMessagingHistory::HandleShowHiddenHyperlinkNavigate

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 286 · function

```
void SMessagingHistory::HandleShowHiddenHyperlinkNavigate()
```

Передаёт управление Model->ClearVisibilities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает Model->ClearVisibilities()
```

<a id="sym-476214"></a>

## SMessagingHistory::HandleShowHiddenHyperlinkVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 292 · function

```
EVisibility SMessagingHistory::HandleShowHiddenHyperlinkVisibility() const
```

AST · строки 292–300

```
294 Если (TotalMessages > MessageList.Num())
296   Возвращает EVisibility::Visible
299 Возвращает EVisibility::Collapsed
```

<a id="sym-476215"></a>

## SMessagingHistory::HandleStatusBarText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 303 · function

```
FText SMessagingHistory::HandleStatusBarText() const
```

AST · строки 303–341

```
305 Объявляет — FText Result;
306 Объявляет — int32 VisibleMessages = MessageList.Num();
308 Если (VisibleMessages > 0)
310   Объявляет — FFormatNamedArguments Args;
311   Вызывает Args.Add(TEXT("NumberOfMessages"), MessageList.Num())
312   Вызывает Args.Add(TEXT("NumberOfSelectedMessages"), MessageListView->GetNumItemsSelected())
313   Вызывает Args.Add(TEXT("NumberOfHiddenMessages"), TotalMessages - VisibleMessages)
315   Объявляет — const bool bHasSelectedMessages = MessageListView->GetNumItemsSelected() > 0;
316   Объявляет — const bool bHasHiddenMessages = VisibleMessages < TotalMessages;
318   Если (bHasSelectedMessages && bHasHiddenMessages)
320     Записывает в Result значение FText::Format(LOCTEXT("StatusBar Number Messages, Selected Messages and Hidden Messages", "{NumberOfMessages} messages, {NumberOfSelectedMessages} selected, {NumberOfHiddenMessages} hidden"), Args)
322   Иначе
322     Если (bHasSelectedMessages && !bHasHiddenMessages)
324       Записывает в Result значение FText::Format(LOCTEXT("StatusBar Number Messages and Selected Messages", "{NumberOfMessages} messages, {NumberOfSelectedMessages} selected"), Args)
326     Иначе
326       Если (!bHasSelectedMessages && bHasHiddenMessages)
328         Записывает в Result значение FText::Format(LOCTEXT("StatusBar Number Messages and Hidden Messages", "{NumberOfMessages} messages, {NumberOfHiddenMessages} hidden"), Args)
330       Иначе
332         Записывает в Result значение FText::Format(LOCTEXT("StatusBar Number Messages", "{NumberOfMessages} messages"), Args)
335 Иначе
337   Записывает в Result значение LOCTEXT("StatusBarBeginTracing", "Press the 'Start' button to trace messages")
340 Возвращает Result
```

<a id="sym-476216"></a>

## SMessagingHistory::HandleTracerMessageAdded

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 344 · function

```
void SMessagingHistory::HandleTracerMessageAdded(TSharedRef<FMessageTracerMessageInfo> MessageInfo)
```

AST · строки 344–352

```
346 Вызывает AddMessage(MessageInfo)
348 Если (ShouldScrollToLast && !Tracer->IsBreaking() && (MessageList.Num() > 0))
350   Вызывает MessageListView->RequestScrollIntoView(MessageList.Last(0))
```

<a id="sym-476217"></a>

## SMessagingHistory::HandleTracerMessagesReset

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.cpp, строка 355 · function

```
void SMessagingHistory::HandleTracerMessagesReset()
```

Передаёт управление ReloadMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает ReloadMessages()
```

<a id="sym-476218"></a>

## SMessagingHistory::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 28 · function

```
SMessagingHistory::SLATE_BEGIN_ARGS(SMessagingHistory)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-476219"></a>

## SMessagingHistory::~SMessagingHistory

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 34 · prototype

```
SMessagingHistory::~SMessagingHistory()
```

[Разбор связанной реализации](symbols-0477.md#sym-476202)

Комментарий исходника

```
Destructor.
```

<a id="sym-476220"></a>

## SMessagingHistory::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 46 · prototype

```
void SMessagingHistory::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

Комментарий исходника

```
Construct this widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
@param InTracer The message tracer.
```

<a id="sym-476221"></a>

## SMessagingHistory::AddMessage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 59 · prototype

```
void SMessagingHistory::AddMessage(const TSharedRef<FMessageTracerMessageInfo> & MessageInfo)
```

Комментарий исходника

```
Adds the given message to the history.

@param MessageInfo The information about the message to add.
```

<a id="sym-476222"></a>

## SMessagingHistory::ReloadMessages

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 62 · prototype

```
void SMessagingHistory::ReloadMessages()
```

[Разбор связанной реализации](symbols-0477.md#sym-476205)

Комментарий исходника

```
Reloads the message history.
```

<a id="sym-476223"></a>

## SMessagingHistory::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 67 · prototype

```
void SMessagingHistory::HandleFilterChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476206)

Комментарий исходника

```
Callback for message filter changes.
```

<a id="sym-476224"></a>

## SMessagingHistory::HandleMessageListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 70 · prototype

```
TSharedRef<ITableRow> SMessagingHistory::HandleMessageListGenerateRow(TSharedPtr<FMessageTracerMessageInfo> MessageInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476207)

Комментарий исходника

```
Callback for generating a row widget for the message list view.
```

<a id="sym-476225"></a>

## SMessagingHistory::HandleMessageListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 73 · prototype

```
FText SMessagingHistory::HandleMessageListGetHighlightText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476208)

Комментарий исходника

```
Callback for getting the message list's highlight string.
```

<a id="sym-476226"></a>

## SMessagingHistory::HandleMessageListItemDoubleClick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 76 · prototype

```
void SMessagingHistory::HandleMessageListItemDoubleClick(TSharedPtr<FMessageTracerMessageInfo> Item)
```

[Разбор связанной реализации](symbols-0477.md#sym-476209)

Комментарий исходника

```
Callback for double-clicking a message item.
```

<a id="sym-476227"></a>

## SMessagingHistory::HandleMessageListItemScrolledIntoView

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 79 · prototype

```
void SMessagingHistory::HandleMessageListItemScrolledIntoView(TSharedPtr<FMessageTracerMessageInfo> Item,const TSharedPtr<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0477.md#sym-476210)

Комментарий исходника

```
Callback for scrolling a message item into view.
```

<a id="sym-476228"></a>

## SMessagingHistory::HandleMessageListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 82 · prototype

```
void SMessagingHistory::HandleMessageListSelectionChanged(TSharedPtr<FMessageTracerMessageInfo> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476211)

Комментарий исходника

```
Callback for selecting a message in the message list view.
```

<a id="sym-476229"></a>

## SMessagingHistory::HandleModelMessageVisibilityChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 85 · prototype

```
void SMessagingHistory::HandleModelMessageVisibilityChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476212)

Комментарий исходника

```
Callback for changes in message visibility.
```

<a id="sym-476230"></a>

## SMessagingHistory::HandleShowHiddenHyperlinkNavigate

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 88 · prototype

```
void SMessagingHistory::HandleShowHiddenHyperlinkNavigate()
```

[Разбор связанной реализации](symbols-0477.md#sym-476213)

Комментарий исходника

```
Callback for clicking the 'Show hidden' hyperlink.
```

<a id="sym-476231"></a>

## SMessagingHistory::HandleShowHiddenHyperlinkVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 91 · prototype

```
EVisibility SMessagingHistory::HandleShowHiddenHyperlinkVisibility() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476214)

Комментарий исходника

```
Callback for getting the visibility of the 'Show hidden' hyperlink.
```

<a id="sym-476232"></a>

## SMessagingHistory::HandleStatusBarText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 94 · prototype

```
FText SMessagingHistory::HandleStatusBarText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476215)

Комментарий исходника

```
Callback for getting the status bar text.
```

<a id="sym-476233"></a>

## SMessagingHistory::HandleTracerMessageAdded

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 97 · prototype

```
void SMessagingHistory::HandleTracerMessageAdded(TSharedRef<FMessageTracerMessageInfo> MessageInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476216)

Комментарий исходника

```
Callback for when a message has been added to the message tracer.
```

<a id="sym-476234"></a>

## SMessagingHistory::HandleTracerMessagesReset

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistory.h, строка 100 · prototype

```
void SMessagingHistory::HandleTracerMessagesReset()
```

[Разбор связанной реализации](symbols-0477.md#sym-476217)

Комментарий исходника

```
Callback for when the tracer's message history has been reset.
```

<a id="sym-476235"></a>

## SMessagingHistoryFilterBar::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryFilterBar.h, строка 22 · function

```
SMessagingHistoryFilterBar::SLATE_BEGIN_ARGS(SMessagingHistoryFilterBar)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-476236"></a>

## SMessagingHistoryFilterBar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryFilterBar.h, строка 33 · function

```
void SMessagingHistoryFilterBar::Construct(const FArguments & InArgs,TSharedRef<FMessagingDebuggerMessageFilter> InFilter)
```

AST · строки 33–39

```
35 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-476237"></a>

## SMessagingHistoryTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 16 · function

```
void SMessagingHistoryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 16–28

```
18 Вызывает check(InArgs._MessageInfo.IsValid())
19 Вызывает check(InArgs._Style.IsValid())
21 Записывает в MaxDispatchLatency значение -1.0
22 Записывает в MaxHandlingTime значение -1.0
23 Записывает в HighlightText значение InArgs._HighlightText
24 Записывает в MessageInfo значение InArgs._MessageInfo
25 Записывает в Style значение InArgs._Style
27 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerMessageInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476238"></a>

## SMessagingHistoryTableRow::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 34 · function

```
void SMessagingHistoryTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 34–53

```
36 Записывает в MaxDispatchLatency значение -1.0
37 Записывает в MaxHandlingTime значение -1.0
39 Перебор — for (const auto& DispatchStatePair : MessageInfo->DispatchStates)
41   Объявляет — const TSharedPtr<FMessageTracerDispatchState>& DispatchState = DispatchStatePair.Value;
43   Если (MessageInfo->TimeRouted > 0.0)
45     Записывает в MaxDispatchLatency значение FMath::Max(MaxDispatchLatency, DispatchState->DispatchLatency)
48   Если (DispatchState->TimeHandled > 0.0)
50     Записывает в MaxHandlingTime значение FMath::Max(MaxHandlingTime, DispatchState->TimeHandled - DispatchState->TimeDispatched)
```

<a id="sym-476239"></a>

## SMessagingHistoryTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 60 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingHistoryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 60–205

```
62 Если (ColumnName == "DispatchLatency")
64   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .Text_Lambda([this]() -> FText { return TimespanToReadableText(MaxDispatchLatency); }) ]
74 Иначе
74   Если (ColumnName == "Flag")
76     Возвращает SNew(SBox) .ToolTipText(LOCTEXT("DeadMessageTooltip", "No valid recipients (dead letter)")) [ SNew(SImage) .Image(this, &SMessagingHistoryTableRow::HandleFlagImage) ]
83   Иначе
83     Если (ColumnName == "HandleTime")
85       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .Text_Lambda([this]() -> FText { return TimespanToReadableText(MaxHandlingTime); }) ]
95     Иначе
95       Если (ColumnName == "MessageType")
97         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .HighlightText(HighlightText) .Text(FText::FromName(MessageInfo->Context->GetMessageTypePathName().GetAssetName())) ]
106       Иначе
106         Если (ColumnName == "Recipients")
108           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .ToolTipText(LOCTEXT("LocalRemoteRecipients", "Local/Remote Recipients")) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .Text(this, &SMessagingHistoryTableRow::HandleRecipientsText) ]
117         Иначе
117           Если (ColumnName == "RouteLatency")
119             Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleRouteLatencyColorAndOpacity) .Text(this, &SMessagingHistoryTableRow::HandleRouteLatencyText) ]
127           Иначе
127             Если (ColumnName == "Scope")
129               Объявляет — FText Text;
130               Объявляет — FText ToolTipText;
132               Если (MessageInfo->Context.IsValid())
134                 Объявляет — int32 NumRecipients = MessageInfo->Context->GetRecipients().Num();
136                 Если (MessageInfo->Context->IsForwarded())
139                   Объявляет — FText ScopeText = ScopeToText(MessageInfo->Context->GetScope());
140                   Записывает в Text значение FText::Format(LOCTEXT("ForwardedMessageTextFormat", "F - {0}"), ScopeText)
142                   Если (NumRecipients > 0)
144                     Записывает в ToolTipText значение FText::Format(LOCTEXT("ForwardedSentMessageToolTipTextFormat", "This message was forwarded directly to {0} recipients"), FText::AsNumber(NumRecipients))
146                   Иначе
148                     Записывает в ToolTipText значение FText::Format(LOCTEXT("ForwardedPublishedMessageToolTipTextFormat", "This message was forwarded to all subscribed recipients in scope '{0}'"), ScopeText)
151                 Иначе
151                   Если (NumRecipients == 0)
154                     Объявляет — FText ScopeText = ScopeToText(MessageInfo->Context->GetScope());
156                     Записывает в Text значение FText::Format(LOCTEXT("PublishedMessageTextFormat", "P - {0}"), ScopeText)
157                     Записывает в ToolTipText значение FText::Format(LOCTEXT("PublishedMessageToolTipTextFormat", "This message was published to all subscribed recipients in scope '{0}'"), ScopeText)
159                   Иначе
162                     Записывает в Text значение LOCTEXT("SentMessageTextFormat", "S")
163                     Записывает в ToolTipText значение FText::Format(LOCTEXT("SentMessageToolTipTextFormat", "This message was sent directly to {0} recipients"), FText::AsNumber(NumRecipients))
167               Возвращает SNew(SBox) .ToolTipText(ToolTipText) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .Text(Text) ]
175             Иначе
175               Если (ColumnName == "Sender")
177                 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .HighlightText(HighlightText) .Text_Lambda([this]() -> FText { return FText::FromString(MessageInfo->SenderInfo->Name.ToString()); }) ]
188               Иначе
188                 Если (ColumnName == "TimeSent")
190                   Объявляет — FNumberFormattingOptions NumberFormattingOptions;
191                   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 3
192                   Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 3
194                   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingHistoryTableRow::HandleTextColorAndOpacity) .HighlightText(HighlightText) .Text(FText::AsNumber(MessageInfo->TimeSent - GStartTime, &NumberFormattingOptions)) ]
204 Возвращает SNullWidget::NullWidget
```

<a id="sym-476240"></a>

## SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 69 · function

```
FText SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0102()
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — [this]
70 Возвращает TimespanToReadableText(MaxDispatchLatency)
```

<a id="sym-476241"></a>

## SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0202

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 90 · function

```
FText SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0202()
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — [this]
91 Возвращает TimespanToReadableText(MaxHandlingTime)
```

<a id="sym-476242"></a>

## SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0302

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 183 · function

```
FText SMessagingHistoryTableRow::GenerateWidgetForColumn::__anon33ee784c0302()
```

Лямбда AST · строки 183–185

```
183 Захват лямбды — [this]
184 Возвращает FText::FromString(MessageInfo->SenderInfo->Name.ToString())
```

<a id="sym-476243"></a>

## SMessagingHistoryTableRow::ScopeToText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 212 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SMessagingHistoryTableRow::ScopeToText(EMessageScope Scope) const
```

AST · строки 212–231

```
214 Выбор ветви — switch (Scope)
216   Ветка EMessageScope::Thread
217     Возвращает LOCTEXT("ScopeThread", "Thread")
219   Ветка EMessageScope::Process
220     Возвращает LOCTEXT("ScopeProcess", "Process")
222   Ветка EMessageScope::Network
223     Возвращает LOCTEXT("ScopeNetwork", "Network")
225   Ветка EMessageScope::All
226     Возвращает LOCTEXT("ScopeAll", "All")
228   Ветка default
229     Возвращает LOCTEXT("ScopeUnknown", "Unknown")
```

<a id="sym-476244"></a>

## SMessagingHistoryTableRow::TimespanToReadableText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 234 · function

```
FText SMessagingHistoryTableRow::TimespanToReadableText(double Seconds) const
```

AST · строки 234–261

```
236 Если (Seconds < 0.0)
238   Возвращает LOCTEXT("Zero Length Timespan", "-")
241 Объявляет — FNumberFormattingOptions Options;
242 Записывает в Options.MinimumFractionalDigits значение 1
243 Записывает в Options.MaximumFractionalDigits значение 1
245 Если (Seconds < 0.0001)
247   Возвращает FText::Format(LOCTEXT("Seconds < 0.0001 Length Timespan", "{0} us"), FText::AsNumber(Seconds * 1000000, &Options))
250 Если (Seconds < 0.1)
252   Возвращает FText::Format(LOCTEXT("Seconds < 0.1 Length Timespan", "{0} ms"), FText::AsNumber(Seconds * 1000, &Options))
255 Если (Seconds < 60.0)
257   Возвращает FText::Format(LOCTEXT("Seconds < 60.0 Length Timespan", "{0} s"), FText::AsNumber(Seconds, &Options))
260 Возвращает LOCTEXT("> 1 minute Length Timespan", "> 1 min")
```

<a id="sym-476245"></a>

## SMessagingHistoryTableRow::HandleDispatchLatencyColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 267 · function

```
FSlateColor SMessagingHistoryTableRow::HandleDispatchLatencyColorAndOpacity() const
```

AST · строки 267–285

```
269 Если (MaxDispatchLatency >= 0.01)
271   Возвращает FLinearColor::Red
274 Если (MaxDispatchLatency >= 0.001)
276   Возвращает FLinearColor(1.0f, 1.0f, 0.0f)
279 Если (MaxDispatchLatency >= 0.0001)
281   Возвращает FLinearColor::Yellow
284 Возвращает FSlateColor::UseForeground()
```

<a id="sym-476246"></a>

## SMessagingHistoryTableRow::HandleFlagImage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 288 · function

```
const FSlateBrush * SMessagingHistoryTableRow::HandleFlagImage() const
```

AST · строки 288–296

```
290 Если ((MessageInfo->TimeRouted > 0.0) && (MessageInfo->DispatchStates.Num() == 0))
292   Возвращает Style->GetBrush("DeadMessage")
295 Возвращает nullptr
```

<a id="sym-476247"></a>

## SMessagingHistoryTableRow::HandleRecipientsText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 299 · function

```
FText SMessagingHistoryTableRow::HandleRecipientsText() const
```

AST · строки 299–322

```
301 Объявляет — int32 LocalRecipients = 0;
302 Объявляет — int32 RemoteRecipients = 0;
304 Цикл — for (auto It = MessageInfo->DispatchStates.CreateConstIterator(); It; ++It)
306   Объявляет — TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = It.Value()->EndpointInfo;
308   Если (EndpointInfo.IsValid())
310     Если (EndpointInfo->Remote)
312       Операция — ++RemoteRecipients
314     Иначе
316       Операция — ++LocalRecipients
321 Возвращает FText::Format(LOCTEXT("RecipientsTextFormat", "{0} / {1}"), FText::AsNumber(LocalRecipients), FText::AsNumber(RemoteRecipients))
```

<a id="sym-476248"></a>

## SMessagingHistoryTableRow::HandleRouteLatencyColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 325 · function

```
FSlateColor SMessagingHistoryTableRow::HandleRouteLatencyColorAndOpacity() const
```

AST · строки 325–350

```
327 Объявляет — double RouteLatency = MessageInfo->TimeRouted - MessageInfo->TimeSent;
329 Если (RouteLatency >= 0.01)
331   Возвращает FLinearColor::Red
334 Если (RouteLatency >= 0.001)
336   Возвращает FLinearColor(1.0f, 1.0f, 0.0f)
339 Если (RouteLatency >= 0.0001)
341   Возвращает FLinearColor::Yellow
344 Если (MessageInfo->TimeRouted == 0.0)
346   Возвращает FSlateColor::UseSubduedForeground()
349 Возвращает FSlateColor::UseForeground()
```

<a id="sym-476249"></a>

## SMessagingHistoryTableRow::HandleRouteLatencyText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 353 · function

```
FText SMessagingHistoryTableRow::HandleRouteLatencyText() const
```

AST · строки 353–361

```
355 Если (MessageInfo->TimeRouted > 0.0)
357   Возвращает TimespanToReadableText(MessageInfo->TimeRouted - MessageInfo->TimeSent)
360 Возвращает LOCTEXT("RouteLatencyPending", "Pending")
```

<a id="sym-476250"></a>

## SMessagingHistoryTableRow::HandleTextColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.cpp, строка 364 · function

```
FSlateColor SMessagingHistoryTableRow::HandleTextColorAndOpacity() const
```

AST · строки 364–372

```
366 Если (MessageInfo->TimeRouted == 0.0)
368   Возвращает FSlateColor::UseSubduedForeground()
371 Возвращает FSlateColor::UseForeground()
```

<a id="sym-476251"></a>

## SMessagingHistoryTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 27 · function

```
SMessagingHistoryTableRow::SLATE_BEGIN_ARGS(SMessagingHistoryTableRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-476252"></a>

## SMessagingHistoryTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 41 · prototype

```
void SMessagingHistoryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0477.md#sym-476237)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476253"></a>

## SMessagingHistoryTableRow::Tick

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 47 · prototype

```
void SMessagingHistoryTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476238)

<a id="sym-476254"></a>

## SMessagingHistoryTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 53 · prototype

```
TSharedRef<SWidget> SMessagingHistoryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476255"></a>

## SMessagingHistoryTableRow::ScopeToText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 62 · prototype

```
FText SMessagingHistoryTableRow::ScopeToText(EMessageScope Scope) const
```

Комментарий исходника

```
Converts the given message scope to a human readable string.

@return The string representation.
```

<a id="sym-476256"></a>

## SMessagingHistoryTableRow::TimespanToReadableText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 72 · prototype

```
FText SMessagingHistoryTableRow::TimespanToReadableText(double Seconds) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476244)

Комментарий исходника

```
Converts the given time span in seconds to a human readable string.

@param Seconds The time span to convert.
@return The string representation.

@todo gmp: refactor this into FText::AsTimespan or something like that
```

<a id="sym-476257"></a>

## SMessagingHistoryTableRow::HandleDispatchLatencyColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 77 · prototype

```
FSlateColor SMessagingHistoryTableRow::HandleDispatchLatencyColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476245)

Комментарий исходника

```
Callback for getting the text color of the DispatchLatency column.
```

<a id="sym-476258"></a>

## SMessagingHistoryTableRow::HandleFlagImage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 79 · prototype

```
const FSlateBrush * SMessagingHistoryTableRow::HandleFlagImage() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476246)

<a id="sym-476259"></a>

## SMessagingHistoryTableRow::HandleRecipientsText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 82 · prototype

```
FText SMessagingHistoryTableRow::HandleRecipientsText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476247)

Комментарий исходника

```
Callback for getting the text in the Recipients column.
```

<a id="sym-476260"></a>

## SMessagingHistoryTableRow::HandleRouteLatencyColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 85 · prototype

```
FSlateColor SMessagingHistoryTableRow::HandleRouteLatencyColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476248)

Комментарий исходника

```
Callback for getting the text color of the RouteLatency column.
```

<a id="sym-476261"></a>

## SMessagingHistoryTableRow::HandleRouteLatencyText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 88 · prototype

```
FText SMessagingHistoryTableRow::HandleRouteLatencyText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476249)

Комментарий исходника

```
Callback for getting the text in the RouteLatency column.
```

<a id="sym-476262"></a>

## SMessagingHistoryTableRow::HandleTextColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/History/SMessagingHistoryTableRow.h, строка 91 · prototype

```
FSlateColor SMessagingHistoryTableRow::HandleTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476250)

Комментарий исходника

```
Callback for getting the text color of various columns.
```

<a id="sym-476263"></a>

## SMessagingInterceptors::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.cpp, строка 19 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingInterceptors::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

AST · строки 19–65

```
21 Записывает в Model значение InModel
22 Записывает в Style значение InStyle
23 Записывает в Tracer значение InTracer
25 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // interceptor list SAssignNew(InterceptorListView, SListView<TSharedPtr<FMessageTracerInterceptorInfo>>) .ListItemsSource(&InterceptorList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMessagingInterceptors::HandleInterceptorListGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(FText::FromString(TEXT("Interceptors"))) .FillWidth(1.0f) + SHeaderRow::Column("TimeRegistered") .DefaultLabel(LOCTEXT("InterceptorListTimeRegisteredColumnHeader", "Time Registered")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) + SHeaderRow::Column("TimeUnregistered") .DefaultLabel(LOCTEXT("InterceptorListTimeUnregisteredColumnHeader", "Time Unregistered")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) ) ] ] ]
```

<a id="sym-476264"></a>

## SMessagingInterceptors::ReloadInterceptorList

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.cpp, строка 72 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessagingInterceptors::ReloadInterceptorList()
```

Передаёт управление InterceptorList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает InterceptorList.Empty()
```

<a id="sym-476265"></a>

## SMessagingInterceptors::HandleInterceptorListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.cpp, строка 81 · function

```
TSharedRef<ITableRow> SMessagingInterceptors::HandleInterceptorListGenerateRow(TSharedPtr<FMessageTracerInterceptorInfo> InterceptorInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 81–87

```
83 Возвращает SNew(SMessagingInterceptorsTableRow, OwnerTable, Model.ToSharedRef()) .InterceptorInfo(InterceptorInfo) .Style(Style)
```

<a id="sym-476266"></a>

## SMessagingInterceptors::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.h, строка 23 · function

```
SMessagingInterceptors::SLATE_BEGIN_ARGS(SMessagingInterceptors)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-476267"></a>

## SMessagingInterceptors::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.h, строка 36 · prototype

```
void SMessagingInterceptors::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
@param InTracer The message tracer.
```

<a id="sym-476268"></a>

## SMessagingInterceptors::ReloadInterceptorList

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.h, строка 45 · prototype

```
void SMessagingInterceptors::ReloadInterceptorList()
```

Комментарий исходника

```
Reloads the list of interceptors.
```

<a id="sym-476269"></a>

## SMessagingInterceptors::HandleInterceptorListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptors.h, строка 50 · prototype

```
TSharedRef<ITableRow> SMessagingInterceptors::HandleInterceptorListGenerateRow(TSharedPtr<FMessageTracerInterceptorInfo> InterceptorInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476265)

Комментарий исходника

```
Handles generating a row widget for the interceptor list view.
```

<a id="sym-476270"></a>

## SMessagingInterceptorsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.cpp, строка 26 · function

```
void SMessagingInterceptorsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

AST · строки 26–36

```
28 Вызывает check(InArgs._Style.IsValid())
29 Вызывает check(InArgs._InterceptorInfo.IsValid())
31 Записывает в InterceptorInfo значение InArgs._InterceptorInfo
32 Записывает в Model значение InModel
33 Записывает в Style значение InArgs._Style
35 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerInterceptorInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476271"></a>

## SMessagingInterceptorsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingInterceptorsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 43–77

```
45 Если (ColumnName == "Name")
47   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InterceptorInfo->Name.ToString())) ]
55 Иначе
55   Если (ColumnName == "TimeRegistered")
57     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(InterceptorInfo->TimeRegistered - GStartTime, &MessagingInterceptorTableRow::TimeRegisteredFormattingOptions)) ]
65   Иначе
65     Если (ColumnName == "TimeUnregistered")
67       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMessagingInterceptorsTableRow::HandleTimeUnregisteredText) ]
76 Возвращает SNullWidget::NullWidget
```

<a id="sym-476272"></a>

## SMessagingInterceptorsTableRow::HandleTimeUnregisteredText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.cpp, строка 81 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SMessagingInterceptorsTableRow::HandleTimeUnregisteredText() const
```

AST · строки 81–89

```
83 Если (InterceptorInfo->TimeUnregistered > 0.0)
85   Возвращает FText::AsNumber(InterceptorInfo->TimeUnregistered - GStartTime, &MessagingInterceptorTableRow::TimeRegisteredFormattingOptions)
88 Возвращает LOCTEXT("Never", "Never")
```

<a id="sym-476273"></a>

## SMessagingInterceptorsTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.h, строка 24 · function

```
SMessagingInterceptorsTableRow::SLATE_BEGIN_ARGS(SMessagingInterceptorsTableRow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-476274"></a>

## SMessagingInterceptorsTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.h, строка 37 · prototype

```
void SMessagingInterceptorsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

[Разбор связанной реализации](symbols-0477.md#sym-476270)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476275"></a>

## SMessagingInterceptorsTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.h, строка 43 · prototype

```
TSharedRef<SWidget> SMessagingInterceptorsTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476276"></a>

## SMessagingInterceptorsTableRow::HandleTimeUnregisteredText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Interceptors/SMessagingInterceptorsTableRow.h, строка 48 · prototype

```
FText SMessagingInterceptorsTableRow::HandleTimeUnregisteredText() const
```

Комментарий исходника

```
Callback for getting the timestamp at which the address was unregistered.
```

<a id="sym-476277"></a>

## SMessagingMessageData::~SMessagingMessageData

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 26 · function

```
SMessagingMessageData::~SMessagingMessageData()
```

AST · строки 26–32

```
28 Если (Model.IsValid())
30   Вызывает Model->OnSelectedMessageChanged().RemoveAll(this)
```

<a id="sym-476278"></a>

## SMessagingMessageData::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 38 · function

```
void SMessagingMessageData::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 38–91

```
40 Записывает в Model значение InModel
41 Записывает в Style значение InStyle
43 Ветка препроцессора — #if WITH_EDITOR
46   Объявляет — FDetailsViewArgs DetailsViewArgs;
48   Записывает в DetailsViewArgs.bAllowSearch значение false
49   Записывает в DetailsViewArgs.bHideSelectionTip значение true
50   Записывает в DetailsViewArgs.bLockable значение false
51   Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
52   Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
53   Записывает в DetailsViewArgs.NotifyHook значение this
54   Записывает в DetailsViewArgs.bShowOptions значение false
55   Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
56   Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение true
59   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
61   Записывает в StructureViewArgs.bShowObjects значение false
62   Записывает в StructureViewArgs.bShowAssets значение true
63   Записывает в StructureViewArgs.bShowClasses значение true
64   Записывает в StructureViewArgs.bShowInterfaces значение false
67   Записывает в StructureDetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor") .CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr, LOCTEXT("MessageData", "Message Data"))
70   Объявляет — IDetailsView* DetailsView = StructureDetailsView->GetDetailsView();
71   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SMessagingMessageData::HandleDetailsViewIsPropertyEditable))
72   Вызывает DetailsView->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SMessagingMessageData::HandleDetailsViewVisibility)))
75   Операция — ChildSlot [ StructureDetailsView->GetWidget().ToSharedRef() ]
80   Ветка препроцессора — #else
82     Операция — ChildSlot [ SAssignNew(TextBox, SMultiLineEditableTextBox) .IsReadOnly(true) ]
90 Вызывает Model->OnSelectedMessageChanged().AddRaw(this, &SMessagingMessageData::HandleModelSelectedMessageChanged)
```

<a id="sym-476279"></a>

## SMessagingMessageData::NotifyPostChange

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 97 · function

```
void SMessagingMessageData::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-476280"></a>

## SMessagingMessageData::HandleDetailsViewIsPropertyEditable

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 105 · function

```
bool SMessagingMessageData::HandleDetailsViewIsPropertyEditable() const
```

AST · строки 105–115

```
107 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
109 Если (!SelectedMessage.IsValid() || !SelectedMessage->Context.IsValid())
111   Возвращает false
114 Возвращает (SelectedMessage->TimeRouted == 0.0)
```

<a id="sym-476281"></a>

## SMessagingMessageData::HandleDetailsViewVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 118 · function

```
EVisibility SMessagingMessageData::HandleDetailsViewVisibility() const
```

AST · строки 118–126

```
120 Если (Model->GetSelectedMessage().IsValid())
122   Возвращает EVisibility::Visible
125 Возвращает EVisibility::Hidden
```

<a id="sym-476282"></a>

## SMessagingMessageData::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.cpp, строка 129 · function

```
void SMessagingMessageData::HandleModelSelectedMessageChanged()
```

AST · строки 129–171

```
131 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
133 Если (SelectedMessage.IsValid() && SelectedMessage->Context.IsValid())
135   Объявляет — UScriptStruct* MessageTypeInfo = SelectedMessage->Context->GetMessageTypeInfo().Get();
137   Если (MessageTypeInfo != nullptr)
139     Ветка препроцессора — #if WITH_EDITOR
140       Вызывает StructureDetailsView->SetStructureData(MakeShareable(new FStructOnScope(MessageTypeInfo, (uint8*)SelectedMessage->Context->GetMessage())))
141       Ветка препроцессора — #else
142         Объявляет — FBufferArchive BufferArchive;
143         Объявляет — FJsonStructSerializerBackend Backend(BufferArchive, EStructSerializerBackendFlags::Default);
145         Вызывает FStructSerializer::Serialize(SelectedMessage->Context->GetMessage(), *MessageTypeInfo, Backend)
148         Вызывает BufferArchive.Add(0)
149         Вызывает BufferArchive.Add(0)
151         Вызывает TextBox->SetText(FText::FromString(FString((TCHAR*)BufferArchive.GetData()).Replace(TEXT("\t"), TEXT("    "))))
154   Иначе
156     Ветка препроцессора — #if WITH_EDITOR
157       Вызывает StructureDetailsView->SetStructureData(nullptr)
158       Ветка препроцессора — #else
159         Вызывает TextBox->SetText(FText::Format(LOCTEXT("UnknownMessageTypeFormat", "Unknown message type '{0}'"), FText::FromString(SelectedMessage->Context->GetMessageType().ToString())))
163 Иначе
165   Ветка препроцессора — #if WITH_EDITOR
166     Вызывает StructureDetailsView->SetStructureData(nullptr)
167     Ветка препроцессора — #else
168       Вызывает TextBox->SetText(FText::GetEmpty())
```

<a id="sym-476283"></a>

## SMessagingMessageData::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 25 · function

```
SMessagingMessageData::SLATE_BEGIN_ARGS(SMessagingMessageData)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476284"></a>

## SMessagingMessageData::~SMessagingMessageData

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 31 · prototype

```
SMessagingMessageData::~SMessagingMessageData()
```

[Разбор связанной реализации](symbols-0477.md#sym-476277)

Комментарий исходника

```
Destructor.
```

<a id="sym-476285"></a>

## SMessagingMessageData::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 42 · prototype

```
void SMessagingMessageData::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0477.md#sym-476278)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
```

<a id="sym-476286"></a>

## SMessagingMessageData::NotifyPostChange

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 48 · prototype

```
void SMessagingMessageData::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0477.md#sym-476279)

<a id="sym-476287"></a>

## SMessagingMessageData::HandleDetailsViewIsPropertyEditable

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 53 · prototype

```
bool SMessagingMessageData::HandleDetailsViewIsPropertyEditable() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476280)

Комментарий исходника

```
Handles checking whether the details view is editable.
```

<a id="sym-476288"></a>

## SMessagingMessageData::HandleDetailsViewVisibility

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 56 · prototype

```
EVisibility SMessagingMessageData::HandleDetailsViewVisibility() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476281)

Комментарий исходника

```
Handles determining the visibility of the details view.
```

<a id="sym-476289"></a>

## SMessagingMessageData::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageData/SMessagingMessageData.h, строка 59 · prototype

```
void SMessagingMessageData::HandleModelSelectedMessageChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476282)

Комментарий исходника

```
Callback for handling message selection changes.
```

<a id="sym-476290"></a>

## SMessagingDispatchStateTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 23 · function

```
SMessagingDispatchStateTableRow::SLATE_BEGIN_ARGS(SMessagingDispatchStateTableRow)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-476291"></a>

## SMessagingDispatchStateTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 36 · function

```
void SMessagingDispatchStateTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

AST · строки 36–46

```
38 Вызывает check(InArgs._Style.IsValid())
39 Вызывает check(InArgs._DispatchState.IsValid())
41 Записывает в DispatchState значение InArgs._DispatchState
42 Записывает в Model значение InModel
43 Записывает в Style значение InArgs._Style
45 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerDispatchState>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476292"></a>

## SMessagingDispatchStateTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 53 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingDispatchStateTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 53–123

```
55 Если (ColumnName == "DispatchLatency")
57   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TimespanToReadableText(DispatchState->DispatchLatency)) ]
65 Иначе
65   Если (ColumnName == "DispatchType")
67     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMessagingDispatchStateTableRow::HandleDispatchTypeText) .ToolTipText(this, &SMessagingDispatchStateTableRow::HandleDispatchTypeTooltip) ]
76   Иначе
76     Если (ColumnName == "HandleTime")
78       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SMessagingDispatchStateTableRow::HandleHandlingTimeColorAndOpacity) .Text(this, &SMessagingDispatchStateTableRow::HandleHandlingTimeText) ]
87     Иначе
87       Если (ColumnName == "Recipient")
89         Объявляет — TSharedPtr<FMessageTracerEndpointInfo> EndpointInfo = DispatchState->EndpointInfo;
91         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SImage) .Image(Style->GetBrush(EndpointInfo->Remote ? "RemoteEndpoint" : "LocalEndpoint")) .ToolTipText(EndpointInfo->Remote ? LOCTEXT("RemoteEndpointTooltip", "Remote Endpoint") : LOCTEXT("LocalEndpointTooltip", "Local Endpoint")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(EndpointInfo->Name)) ]
111       Иначе
111         Если (ColumnName == "RecipientThread")
113           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NamedThreadToReadableText(DispatchState->RecipientThread)) ]
122 Возвращает SNullWidget::NullWidget
```

<a id="sym-476293"></a>

## SMessagingDispatchStateTableRow::TimespanToColor

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 134 · function

```
FSlateColor SMessagingDispatchStateTableRow::TimespanToColor(double Timespan) const
```

AST · строки 134–152

```
136 Если (Timespan >= 0.01)
138   Возвращает FLinearColor::Red
141 Если (Timespan >= 0.001)
143   Возвращает FLinearColor(1.0f, 1.0f, 0.0f)
146 Если (Timespan >= 0.0001)
148   Возвращает FLinearColor::Yellow
151 Возвращает FSlateColor::UseForeground()
```

<a id="sym-476294"></a>

## SMessagingDispatchStateTableRow::NamedThreadToReadableText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 160 · function

```
FText SMessagingDispatchStateTableRow::NamedThreadToReadableText(ENamedThreads::Type NamedThread)
```

AST · строки 160–183

```
162 Выбор ветви — switch (NamedThread)
164   Ветка ENamedThreads::AnyThread
165     Возвращает LOCTEXT("AnyThread", "AnyThread")
166     Выходит из ближайшего цикла или switch — break;
168   Ветка ENamedThreads::RHIThread
169     Возвращает LOCTEXT("RHIThread", "RHIThread")
170     Выходит из ближайшего цикла или switch — break;
172   Ветка ENamedThreads::GameThread
173     Возвращает LOCTEXT("GameThread", "GameThread")
174     Выходит из ближайшего цикла или switch — break;
176   Ветка ENamedThreads::ActualRenderingThread
177     Возвращает LOCTEXT("ActualRenderingThread", "ActualRenderingThread")
178     Выходит из ближайшего цикла или switch — break;
180   Ветка default
181     Возвращает LOCTEXT("UnknownThread", "Unknown")
```

<a id="sym-476295"></a>

## SMessagingDispatchStateTableRow::TimespanToReadableText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 192 · function

```
FText SMessagingDispatchStateTableRow::TimespanToReadableText(double Seconds) const
```

AST · строки 192–219

```
194 Если (Seconds < 0.0)
196   Возвращает LOCTEXT("Zero Length Timespan", "-")
199 Объявляет — FNumberFormattingOptions Options;
200 Записывает в Options.MinimumFractionalDigits значение 1
201 Записывает в Options.MaximumFractionalDigits значение 1
203 Если (Seconds < 0.0001)
205   Возвращает FText::Format(LOCTEXT("Seconds < 0.0001 Length Timespan", "{0} us"), FText::AsNumber(Seconds * 1000000, &Options))
208 Если (Seconds < 0.1)
210   Возвращает FText::Format(LOCTEXT("Seconds < 0.1 Length Timespan", "{0} ms"), FText::AsNumber(Seconds * 1000, &Options))
213 Если (Seconds < 60.0)
215   Возвращает FText::Format(LOCTEXT("Seconds < 60.0 Length Timespan", "{0} s"), FText::AsNumber(Seconds, &Options))
218 Возвращает LOCTEXT("> 1 minute Length Timespan", "> 1 min")
```

<a id="sym-476296"></a>

## SMessagingDispatchStateTableRow::HandleDispatchTypeText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 224 · function

```
FText SMessagingDispatchStateTableRow::HandleDispatchTypeText() const
```

AST · строки 224–240

```
226 Выбор ветви — switch (DispatchState->DispatchType)
228   Ветка EMessageTracerDispatchTypes::Direct
229     Возвращает LOCTEXT("DispatchTypeDirect", "Direct")
231   Ветка EMessageTracerDispatchTypes::Pending
232     Возвращает LOCTEXT("DispatchTypePending", "Pending")
234   Ветка EMessageTracerDispatchTypes::TaskGraph
235     Возвращает LOCTEXT("DispatchTypeTaskGraph", "TaskGraph")
237   Ветка default
238     Возвращает FText::GetEmpty()
```

<a id="sym-476297"></a>

## SMessagingDispatchStateTableRow::HandleDispatchTypeTooltip

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 243 · function

```
FText SMessagingDispatchStateTableRow::HandleDispatchTypeTooltip() const
```

AST · строки 243–256

```
245 Если (DispatchState->DispatchType == EMessageTracerDispatchTypes::Direct)
247   Возвращает LOCTEXT("DispatchDirectTooltip", "Dispatched directly (synchronously)")
250 Если (DispatchState->DispatchType == EMessageTracerDispatchTypes::TaskGraph)
252   Возвращает LOCTEXT("DispatchTaskGraphTooltip", "Dispatched with Task Graph (asynchronously)")
255 Возвращает LOCTEXT("DispatchPendingTooltip", "Dispatch pending")
```

<a id="sym-476298"></a>

## SMessagingDispatchStateTableRow::HandleHandlingTimeText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 259 · function

```
FText SMessagingDispatchStateTableRow::HandleHandlingTimeText() const
```

AST · строки 259–267

```
261 Если (DispatchState->TimeHandled > 0.0)
263   Возвращает TimespanToReadableText(DispatchState->TimeHandled - DispatchState->TimeDispatched)
266 Возвращает LOCTEXT("NotHandledYetText", "Not handled yet")
```

<a id="sym-476299"></a>

## SMessagingDispatchStateTableRow::HandleHandlingTimeColorAndOpacity

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 270 · function

```
FSlateColor SMessagingDispatchStateTableRow::HandleHandlingTimeColorAndOpacity() const
```

AST · строки 270–278

```
272 Если (DispatchState->TimeHandled == 0.0)
274   Возвращает FSlateColor::UseSubduedForeground()
277 Возвращает FSlateColor::UseForeground()
```

<a id="sym-476300"></a>

## SMessagingDispatchStateTableRow::HandleTypeImage

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingDispatchStateTableRow.h, строка 281 · function

```
const FSlateBrush * SMessagingDispatchStateTableRow::HandleTypeImage() const
```

AST · строки 281–294

```
283 Если (DispatchState->DispatchType == EMessageTracerDispatchTypes::Direct)
285   Возвращает Style->GetBrush("DispatchDirect")
288 Если (DispatchState->DispatchType == EMessageTracerDispatchTypes::TaskGraph)
290   Возвращает Style->GetBrush("DispatchTaskGraph")
293 Возвращает Style->GetBrush("DispatchPending")
```

<a id="sym-476301"></a>

## SMessagingMessageDetails::~SMessagingMessageDetails

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 18 · function

```
SMessagingMessageDetails::~SMessagingMessageDetails()
```

AST · строки 18–24

```
20 Если (Model.IsValid())
22   Вызывает Model->OnSelectedMessageChanged().RemoveAll(this)
```

<a id="sym-476302"></a>

## SMessagingMessageDetails::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 30 · function

```
void SMessagingMessageDetails::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 30–138

```
32 Записывает в Model значение InModel
33 Записывает в Style значение InStyle
35 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SGridPanel) .FillColumn(1, 1.0f) // Sender thread + SGridPanel::Slot(0, 2) .Padding(0.0f, 4.0f, 32.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("SenderThreadLabel", "Sender Thread:")) ] + SGridPanel::Slot(1, 2) .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SMessagingMessageDetails::HandleSenderThreadText) ] // Timestamp + SGridPanel::Slot(0, 3) .Padding(0.0f, 4.0f, 32.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("TimestampLabel", "Timestamp:")) ] + SGridPanel::Slot(1, 3) .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SMessagingMessageDetails::HandleTimestampText) ] // Expiration + SGridPanel::Slot(0, 4) .Padding(0.0f, 4.0f, 32.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("ExpirationLabel", "Expiration:")) ] + SGridPanel::Slot(1, 4) .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SMessagingMessageDetails::HandleExpirationText) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // message list SAssignNew(DispatchStateListView, SListView<TSharedPtr<FMessageTracerDispatchState>>) .ListItemsSource(&DispatchStateList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMessagingMessageDetails::HandleDispatchStateListGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Recipient") .DefaultLabel(LOCTEXT("DispatchStateListRecipientColumnHeader", "Recipient Endpoint")) .FillWidth(0.5f) + SHeaderRow::Column("DispatchType") .DefaultLabel(LOCTEXT("DispatchStateListDispatchTypeColumnHeader", "Dispatch Type")) .FillWidth(0.25f) + SHeaderRow::Column("RecipientThread") .DefaultLabel(LOCTEXT("DispatchStateListRecipientThreadColumnHeader", "Recipient Thread")) .FillWidth(0.25f) + SHeaderRow::Column("DispatchLatency") .DefaultLabel(LOCTEXT("DispatchStateListDispatchedColumnHeader", "Dispatch Latency")) .FixedWidth(112.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) + SHeaderRow::Column("HandleTime") .DefaultLabel(LOCTEXT("DispatchStateListHandledColumnHeader", "Handle Time")) .FixedWidth(80.0f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) ) ] ] ]
137 Вызывает Model->OnSelectedMessageChanged().AddRaw(this, &SMessagingMessageDetails::HandleModelSelectedMessageChanged)
```

<a id="sym-476303"></a>

## SMessagingMessageDetails::RefreshDetails

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 144 · function

```
void SMessagingMessageDetails::RefreshDetails()
```

AST · строки 144–158

```
146 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
148 Если (SelectedMessage.IsValid())
150   Вызывает SelectedMessage->DispatchStates.GenerateValueArray(DispatchStateList)
152 Иначе
154   Вызывает DispatchStateList.Reset()
157 Вызывает DispatchStateListView->RequestListRefresh()
```

<a id="sym-476304"></a>

## SMessagingMessageDetails::HandleDispatchStateListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 164 · function

```
TSharedRef<ITableRow> SMessagingMessageDetails::HandleDispatchStateListGenerateRow(TSharedPtr<FMessageTracerDispatchState> DispatchState,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 164–169

```
166 Возвращает SNew(SMessagingDispatchStateTableRow, OwnerTable, Model.ToSharedRef()) .DispatchState(DispatchState) .Style(Style)
```

<a id="sym-476305"></a>

## SMessagingMessageDetails::HandleExpirationText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 172 · function

```
FText SMessagingMessageDetails::HandleExpirationText() const
```

AST · строки 172–189

```
174 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
176 Если (SelectedMessage.IsValid() && SelectedMessage->Context.IsValid())
178   Объявляет — const FDateTime& Expiration = SelectedMessage->Context->GetExpiration();
180   Если (Expiration == FDateTime::MaxValue())
182     Возвращает LOCTEXT("ExpirationNever", "Never")
185   Возвращает FText::AsDateTime(Expiration)
188 Возвращает FText::GetEmpty()
```

<a id="sym-476306"></a>

## SMessagingMessageDetails::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 192 · function

```
void SMessagingMessageDetails::HandleModelSelectedMessageChanged()
```

Передаёт управление RefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает RefreshDetails()
```

<a id="sym-476307"></a>

## SMessagingMessageDetails::HandleSenderThreadText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 198 · function

```
FText SMessagingMessageDetails::HandleSenderThreadText() const
```

AST · строки 198–232

```
200 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
202 Если (SelectedMessage.IsValid() && SelectedMessage->Context.IsValid())
204   Объявляет — ENamedThreads::Type Thread = SelectedMessage->Context->GetSenderThread();
206   Выбор ветви — switch (Thread)
208     Ветка ENamedThreads::AnyThread
209       Возвращает LOCTEXT("AnyThread", "AnyThread")
211     Ветка ENamedThreads::RHIThread
212       Возвращает LOCTEXT("RHIThread", "RHIThread")
214     Ветка ENamedThreads::GameThread
215       Возвращает LOCTEXT("GameThread", "GameThread")
217     Ветка ENamedThreads::ActualRenderingThread
218       Возвращает LOCTEXT("ActualRenderingThread", "ActualRenderingThread")
220     Ветка ENamedThreads::GameThread_Local
221       Возвращает LOCTEXT("GameThread_Local", "GameThread_Local")
223     Ветка ENamedThreads::ActualRenderingThread_Local
224       Возвращает LOCTEXT("ActualRenderingThread_Local", "ActualRenderingThread_Local")
226     Ветка default
227       Возвращает LOCTEXT("UnknownThread", "Unknown")
231 Возвращает FText::GetEmpty()
```

<a id="sym-476308"></a>

## SMessagingMessageDetails::HandleTimestampText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.cpp, строка 235 · function

```
FText SMessagingMessageDetails::HandleTimestampText() const
```

AST · строки 235–245

```
237 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
239 Если (SelectedMessage.IsValid() && SelectedMessage->Context.IsValid())
241   Возвращает FText::AsDateTime(SelectedMessage->Context->GetTimeSent())
244 Возвращает FText::GetEmpty()
```

<a id="sym-476309"></a>

## SMessagingMessageDetails::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 25 · function

```
SMessagingMessageDetails::SLATE_BEGIN_ARGS(SMessagingMessageDetails)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-476310"></a>

## SMessagingMessageDetails::~SMessagingMessageDetails

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 31 · prototype

```
SMessagingMessageDetails::~SMessagingMessageDetails()
```

[Разбор связанной реализации](symbols-0477.md#sym-476301)

Комментарий исходника

```
Destructor.
```

<a id="sym-476311"></a>

## SMessagingMessageDetails::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 42 · prototype

```
void SMessagingMessageDetails::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0477.md#sym-476302)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
```

<a id="sym-476312"></a>

## SMessagingMessageDetails::RefreshDetails

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 47 · prototype

```
void SMessagingMessageDetails::RefreshDetails()
```

[Разбор связанной реализации](symbols-0477.md#sym-476303)

Комментарий исходника

```
Refreshes the details widget.
```

<a id="sym-476313"></a>

## SMessagingMessageDetails::HandleDispatchStateListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 52 · prototype

```
TSharedRef<ITableRow> SMessagingMessageDetails::HandleDispatchStateListGenerateRow(TSharedPtr<FMessageTracerDispatchState> DispatchState,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476304)

Комментарий исходника

```
Callback for generating a row widget for the dispatch state list view.
```

<a id="sym-476314"></a>

## SMessagingMessageDetails::HandleExpirationText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 55 · prototype

```
FText SMessagingMessageDetails::HandleExpirationText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476305)

Комментарий исходника

```
Callback for getting the text of the 'Expiration' field.
```

<a id="sym-476315"></a>

## SMessagingMessageDetails::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 58 · prototype

```
void SMessagingMessageDetails::HandleModelSelectedMessageChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476306)

Комментарий исходника

```
Callback for handling message selection changes.
```

<a id="sym-476316"></a>

## SMessagingMessageDetails::HandleSenderThreadText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 61 · prototype

```
FText SMessagingMessageDetails::HandleSenderThreadText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476307)

Комментарий исходника

```
Callback for getting the text of the 'Sender Thread' field.
```

<a id="sym-476317"></a>

## SMessagingMessageDetails::HandleTimestampText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/MessageDetails/SMessagingMessageDetails.h, строка 64 · prototype

```
FText SMessagingMessageDetails::HandleTimestampText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476308)

Комментарий исходника

```
Callback for getting the text of the 'Timestamp' field.
```

<a id="sym-476318"></a>

## SMessagingDebugger::SMessagingDebugger

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 45 · function

```
SMessagingDebugger::SMessagingDebugger()
```

AST · строки 45–49

```
46 Инициализирует — : CommandList(MakeShareable(new FUICommandList)) , MessageTracer(nullptr) , Model(MakeShareable(new FMessagingDebuggerModel()))
49 Пустое тело функции.
```

<a id="sym-476319"></a>

## SMessagingDebugger::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 55 · function

```
void SMessagingDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InMessageTracer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 55–245

```
63 Записывает в MessageTracer значение InMessageTracer
64 Записывает в Style значение InStyle
67 Объявляет — FUICommandList& ActionList = *CommandList;
69 Объявляет — const FMessagingDebuggerCommands& Commands = FMessagingDebuggerCommands::Get();
71 Вызывает ActionList.MapAction(Commands.BreakDebugger, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleBreakDebuggerCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleBreakDebuggerCommandCanExecute))
72 Вызывает ActionList.MapAction(Commands.ClearHistory, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleClearHistoryCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleClearHistoryCommandCanExecute))
73 Вызывает ActionList.MapAction(Commands.ContinueDebugger, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleContinueDebuggerCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleContinueDebuggerCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &SMessagingDebugger::HandleContinueDebuggerCommandIsVisible))
74 Вызывает ActionList.MapAction(Commands.StartDebugger, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStartDebuggerCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStartDebuggerCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &SMessagingDebugger::HandleStartDebuggerCommandIsVisible))
75 Вызывает ActionList.MapAction(Commands.StepDebugger, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStepDebuggerCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStepDebuggerCommandCanExecute))
76 Вызывает ActionList.MapAction(Commands.StopDebugger, FExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStopDebuggerCommandExecute), FCanExecuteAction::CreateRaw(this, &SMessagingDebugger::HandleStopDebuggerCommandCanExecute))
80 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
82 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("MessagingDebuggerGroupName", "Messaging Debugger"));
84 Вызывает TabManager->RegisterTabSpawner(BreakpointsTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, BreakpointsTabId)) .SetDisplayName(LOCTEXT("BreakpointsTabTitle", "Breakpoints")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "BreakpointsTabIcon"))
89 Вызывает TabManager->RegisterTabSpawner(EndpointDetailsTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, EndpointDetailsTabId)) .SetDisplayName(LOCTEXT("EndpointDetailsTabTitle", "Endpoint Details")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "EndpointDetailsTabIcon"))
94 Вызывает TabManager->RegisterTabSpawner(EndpointsTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, EndpointsTabId)) .SetDisplayName(LOCTEXT("EndpointsTabTitle", "Endpoints")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "EndpointsTabIcon"))
99 Вызывает TabManager->RegisterTabSpawner(InteractionGraphTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, InteractionGraphTabId)) .SetDisplayName(LOCTEXT("InteractionGraphTabTitle", "Interaction Graph")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "InteractionGraphTabIcon"))
104 Вызывает TabManager->RegisterTabSpawner(InterceptorsTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, InterceptorsTabId)) .SetDisplayName(LOCTEXT("InterceptorsTabTitle", "Interceptors")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "InterceptorsTabIcon"))
109 Вызывает TabManager->RegisterTabSpawner(MessageDataTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, MessageDataTabId)) .SetDisplayName(LOCTEXT("MessageDataTabTitle", "Message Data")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MessageDataTabIcon"))
114 Вызывает TabManager->RegisterTabSpawner(MessageDetailsTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, MessageDetailsTabId)) .SetDisplayName(LOCTEXT("MessageDetailsTabTitle", "Message Details")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MessageDetailsTabIcon"))
119 Вызывает TabManager->RegisterTabSpawner(MessageHistoryTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, MessageHistoryTabId)) .SetDisplayName(LOCTEXT("MessageHistoryTabTitle", "Message History")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MessageHistoryTabIcon"))
124 Вызывает TabManager->RegisterTabSpawner(MessageTypesTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, MessageTypesTabId)) .SetDisplayName(LOCTEXT("MessageTypesTabTitle", "Message Types")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MessageTypesTabIcon"))
129 Вызывает TabManager->RegisterTabSpawner(ToolbarTabId, FOnSpawnTab::CreateRaw(this, &SMessagingDebugger::HandleTabManagerSpawnTab, ToolbarTabId)) .SetDisplayName(LOCTEXT("ToolbarTabTitle", "Toolbar")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "ToolbarTabIcon"))
136 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("MessagingDebuggerLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( // left column FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->AddTab(EndpointsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.5f) ) ->Split ( FTabManager::NewStack() ->AddTab(EndpointDetailsTabId, ETabState::OpenedTab) ->AddTab(InterceptorsTabId, ETabState::OpenedTab) ->SetForegroundTab(EndpointDetailsTabId) ->SetSizeCoefficient(0.5f) ) ) ->Split ( // center column FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewStack() ->AddTab(ToolbarTabId, ETabState::OpenedTab) ->SetHideTabWell(true) )/* ->Split ( FTabManager::NewStack() ->AddTab(InteractionGraphTabName, ETabState::OpenedTab) ->SetHideTabWell(true) )*/ ->Split ( FTabManager::NewStack() ->AddTab(MessageHistoryTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.725f) ) ->Split ( FTabManager::NewStack() ->AddTab(BreakpointsTabId, ETabState::OpenedTab) ->AddTab(MessageDetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.275f) ) ) ->Split ( // right column FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->AddTab(MessageTypesTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.5f) ) ->Split ( FTabManager::NewStack() ->AddTab(MessageDataTabId, ETabState::OpenedTab) ->SetForegroundTab(MessageDetailsTabId) ->SetSizeCoefficient(0.5f) ) ) );
218 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
220 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SMessagingDebugger::FillWindowMenu, TabManager), "Window" )
227 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ] ]
244 Вызывает ConstructUnderMajorTab->SetOnPersistVisualState(SDockTab::FOnPersistVisualState::CreateRaw(this, &SMessagingDebugger::HandleMajorTabPersistVisualState))
```

<a id="sym-476320"></a>

## SMessagingDebugger::FillWindowMenu

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 251 · function

```
void SMessagingDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 251–259

```
253 Если (!TabManager.IsValid())
255   Завершает вызов без значения
258 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-476321"></a>

## SMessagingDebugger::OnKeyDown

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 265 · function

```
FReply SMessagingDebugger::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 265–270

```
267 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-476322"></a>

## SMessagingDebugger::SupportsKeyboardFocus

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 273 · function

```
bool SMessagingDebugger::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 273–276

```
275 Возвращает true
```

<a id="sym-476323"></a>

## SMessagingDebugger::HandleBreakDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 282 · function

```
bool SMessagingDebugger::HandleBreakDebuggerCommandCanExecute() const
```

AST · строки 282–285

```
284 Возвращает MessageTracer->IsRunning() && !MessageTracer->IsBreaking()
```

<a id="sym-476324"></a>

## SMessagingDebugger::HandleBreakDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 288 · function

```
void SMessagingDebugger::HandleBreakDebuggerCommandExecute()
```

Передаёт управление MessageTracer->Break без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает MessageTracer->Break()
```

<a id="sym-476325"></a>

## SMessagingDebugger::HandleClearHistoryCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 294 · function

```
bool SMessagingDebugger::HandleClearHistoryCommandCanExecute() const
```

Возвращает результат MessageTracer->HasMessages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает MessageTracer->HasMessages()
```

<a id="sym-476326"></a>

## SMessagingDebugger::HandleClearHistoryCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 300 · function

```
void SMessagingDebugger::HandleClearHistoryCommandExecute()
```

Передаёт управление MessageTracer->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает MessageTracer->Reset()
```

<a id="sym-476327"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 306 · function

```
bool SMessagingDebugger::HandleContinueDebuggerCommandCanExecute() const
```

AST · строки 306–309

```
308 Возвращает (!MessageTracer->IsRunning() || MessageTracer->IsBreaking())
```

<a id="sym-476328"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 312 · function

```
void SMessagingDebugger::HandleContinueDebuggerCommandExecute()
```

Передаёт управление MessageTracer->Continue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает MessageTracer->Continue()
```

<a id="sym-476329"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandIsVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 318 · function

```
bool SMessagingDebugger::HandleContinueDebuggerCommandIsVisible() const
```

Возвращает результат MessageTracer->IsBreaking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает MessageTracer->IsBreaking()
```

<a id="sym-476330"></a>

## SMessagingDebugger::HandleMajorTabPersistVisualState

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 324 · function

```
void SMessagingDebugger::HandleMajorTabPersistVisualState()
```

AST · строки 324–327

```
325 Пустое тело функции.
```

<a id="sym-476331"></a>

## SMessagingDebugger::HandleStartDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 330 · function

```
bool SMessagingDebugger::HandleStartDebuggerCommandCanExecute() const
```

AST · строки 330–333

```
332 Возвращает !MessageTracer->IsRunning()
```

<a id="sym-476332"></a>

## SMessagingDebugger::HandleStartDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 336 · function

```
void SMessagingDebugger::HandleStartDebuggerCommandExecute()
```

Передаёт управление MessageTracer->Continue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает MessageTracer->Continue()
```

<a id="sym-476333"></a>

## SMessagingDebugger::HandleStartDebuggerCommandIsVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 342 · function

```
bool SMessagingDebugger::HandleStartDebuggerCommandIsVisible() const
```

AST · строки 342–345

```
344 Возвращает !MessageTracer->IsBreaking()
```

<a id="sym-476334"></a>

## SMessagingDebugger::HandleStepDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 348 · function

```
bool SMessagingDebugger::HandleStepDebuggerCommandCanExecute() const
```

Возвращает результат MessageTracer->IsBreaking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает MessageTracer->IsBreaking()
```

<a id="sym-476335"></a>

## SMessagingDebugger::HandleStepDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 354 · function

```
void SMessagingDebugger::HandleStepDebuggerCommandExecute()
```

Передаёт управление MessageTracer->Step без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает MessageTracer->Step()
```

<a id="sym-476336"></a>

## SMessagingDebugger::HandleStopDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 360 · function

```
bool SMessagingDebugger::HandleStopDebuggerCommandCanExecute() const
```

Возвращает результат MessageTracer->IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает MessageTracer->IsRunning()
```

<a id="sym-476337"></a>

## SMessagingDebugger::HandleStopDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 366 · function

```
void SMessagingDebugger::HandleStopDebuggerCommandExecute()
```

Передаёт управление MessageTracer->Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает MessageTracer->Stop()
```

<a id="sym-476338"></a>

## SMessagingDebugger::HandleTabManagerSpawnTab

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.cpp, строка 372 · function

```
TSharedRef<SDockTab> SMessagingDebugger::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

AST · строки 372–425

```
374 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
375 Объявляет — bool AutoSizeTab = false;
377 Если (TabIdentifier == BreakpointsTabId)
379   Записывает в TabWidget значение SNew(SMessagingBreakpoints, Style.ToSharedRef(), MessageTracer.ToSharedRef())
381 Иначе
381   Если (TabIdentifier == EndpointDetailsTabId)
383     Записывает в TabWidget значение SNew(SMessagingEndpointDetails, Model, Style.ToSharedRef())
385   Иначе
385     Если (TabIdentifier == EndpointsTabId)
387       Записывает в TabWidget значение SNew(SMessagingEndpoints, Model, Style.ToSharedRef(), MessageTracer.ToSharedRef())
389     Иначе
389       Если (TabIdentifier == InteractionGraphTabId)
391         Записывает в TabWidget значение SNew(SMessagingGraph, Style.ToSharedRef())
393       Иначе
393         Если (TabIdentifier == InterceptorsTabId)
395           Записывает в TabWidget значение SNew(SMessagingInterceptors, Model, Style.ToSharedRef(), MessageTracer.ToSharedRef())
397         Иначе
397           Если (TabIdentifier == MessageDataTabId)
399             Записывает в TabWidget значение SNew(SMessagingMessageData, Model, Style.ToSharedRef())
401           Иначе
401             Если (TabIdentifier == MessageDetailsTabId)
403               Записывает в TabWidget значение SNew(SMessagingMessageDetails, Model, Style.ToSharedRef())
405             Иначе
405               Если (TabIdentifier == MessageHistoryTabId)
407                 Записывает в TabWidget значение SNew(SMessagingHistory, Model, Style.ToSharedRef(), MessageTracer.ToSharedRef())
409               Иначе
409                 Если (TabIdentifier == MessageTypesTabId)
411                   Записывает в TabWidget значение SNew(SMessagingTypes, Model, Style.ToSharedRef(), MessageTracer.ToSharedRef())
413                 Иначе
413                   Если (TabIdentifier == ToolbarTabId)
415                     Записывает в TabWidget значение SNew(SMessagingDebuggerToolbar, Style.ToSharedRef(), CommandList)
416                     Записывает в AutoSizeTab значение true
419 Возвращает SNew(SDockTab) .ShouldAutosize(AutoSizeTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-476339"></a>

## SMessagingDebugger::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 27 · function

```
SMessagingDebugger::SLATE_BEGIN_ARGS(SMessagingDebugger)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-476340"></a>

## SMessagingDebugger::SMessagingDebugger

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 33 · prototype

```
SMessagingDebugger::SMessagingDebugger()
```

[Разбор связанной реализации](symbols-0477.md#sym-476318)

Комментарий исходника

```
Default constructor.
```

<a id="sym-476341"></a>

## SMessagingDebugger::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 46 · prototype

```
void SMessagingDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InMessageTracer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0477.md#sym-476319)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
@param InMessageTracer The message tracer to use for the debugger.
@param InStyleSet The style set to use.
```

<a id="sym-476342"></a>

## SMessagingDebugger::FillWindowMenu

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 61 · prototype

```
void SMessagingDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0477.md#sym-476320)

Комментарий исходника

```
Fills the Window menu with menu items.

@param MenuBuilder The multi-box builder that should be filled with content for this pull-down menu.
@param TabManager A Tab Manager from which to populate tab spawner menu items.
```

<a id="sym-476343"></a>

## SMessagingDebugger::OnKeyDown

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 67 · prototype

```
FReply SMessagingDebugger::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476321)

<a id="sym-476344"></a>

## SMessagingDebugger::SupportsKeyboardFocus

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 68 · prototype

```
bool SMessagingDebugger::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476322)

<a id="sym-476345"></a>

## SMessagingDebugger::HandleBreakDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 73 · prototype

```
bool SMessagingDebugger::HandleBreakDebuggerCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476323)

Комментарий исходника

```
Callback for checking whether the BreakDebugger command can be executed.
```

<a id="sym-476346"></a>

## SMessagingDebugger::HandleBreakDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 76 · prototype

```
void SMessagingDebugger::HandleBreakDebuggerCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476324)

Комментарий исходника

```
Callback for clicking the BreakDebugger command.
```

<a id="sym-476347"></a>

## SMessagingDebugger::HandleClearHistoryCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 79 · prototype

```
bool SMessagingDebugger::HandleClearHistoryCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476325)

Комментарий исходника

```
Callback for checking whether the ClearHistory command can be executed.
```

<a id="sym-476348"></a>

## SMessagingDebugger::HandleClearHistoryCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 82 · prototype

```
void SMessagingDebugger::HandleClearHistoryCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476326)

Комментарий исходника

```
Callback for clicking the ClearHistory command.
```

<a id="sym-476349"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 85 · prototype

```
bool SMessagingDebugger::HandleContinueDebuggerCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476327)

Комментарий исходника

```
Callback for checking whether the ContinueDebugger command can be executed.
```

<a id="sym-476350"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 88 · prototype

```
void SMessagingDebugger::HandleContinueDebuggerCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476328)

Комментарий исходника

```
Callback for clicking the ContinueDebugger command.
```

<a id="sym-476351"></a>

## SMessagingDebugger::HandleContinueDebuggerCommandIsVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 91 · prototype

```
bool SMessagingDebugger::HandleContinueDebuggerCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476329)

Комментарий исходника

```
Callback for checking whether the ContinueDebugger command is visible.
```

<a id="sym-476352"></a>

## SMessagingDebugger::HandleMajorTabPersistVisualState

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 94 · prototype

```
void SMessagingDebugger::HandleMajorTabPersistVisualState()
```

[Разбор связанной реализации](symbols-0477.md#sym-476330)

Комментарий исходника

```
Callback for for when the owner tab's visual state is being persisted.
```

<a id="sym-476353"></a>

## SMessagingDebugger::HandleStartDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 97 · prototype

```
bool SMessagingDebugger::HandleStartDebuggerCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476331)

Комментарий исходника

```
Callback for checking whether the StartDebugger command can be executed.
```

<a id="sym-476354"></a>

## SMessagingDebugger::HandleStartDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 100 · prototype

```
void SMessagingDebugger::HandleStartDebuggerCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476332)

Комментарий исходника

```
Callback for clicking the StartDebugger command.
```

<a id="sym-476355"></a>

## SMessagingDebugger::HandleStartDebuggerCommandIsVisible

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 103 · prototype

```
bool SMessagingDebugger::HandleStartDebuggerCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476333)

Комментарий исходника

```
Callback for checking whether the StartDebugger command is visible.
```

<a id="sym-476356"></a>

## SMessagingDebugger::HandleStepDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 106 · prototype

```
bool SMessagingDebugger::HandleStepDebuggerCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476334)

Комментарий исходника

```
Callback for checking whether the StepDebugger command can be executed.
```

<a id="sym-476357"></a>

## SMessagingDebugger::HandleStepDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 109 · prototype

```
void SMessagingDebugger::HandleStepDebuggerCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476335)

Комментарий исходника

```
Callback for clicking the StepDebugger command.
```

<a id="sym-476358"></a>

## SMessagingDebugger::HandleStopDebuggerCommandCanExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 112 · prototype

```
bool SMessagingDebugger::HandleStopDebuggerCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476336)

Комментарий исходника

```
Callback for checking whether the StopDebugger command can be executed.
```

<a id="sym-476359"></a>

## SMessagingDebugger::HandleStopDebuggerCommandExecute

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 115 · prototype

```
void SMessagingDebugger::HandleStopDebuggerCommandExecute()
```

[Разбор связанной реализации](symbols-0477.md#sym-476337)

Комментарий исходника

```
Callback for clicking the StopDebugger command.
```

<a id="sym-476360"></a>

## SMessagingDebugger::HandleTabManagerSpawnTab

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/SMessagingDebugger.h, строка 118 · prototype

```
TSharedRef<SDockTab> SMessagingDebugger::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476338)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-476361"></a>

## SMessagingDebuggerToolbar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Toolbar/SMessagingDebuggerToolbar.cpp, строка 17 · function

```
void SMessagingDebuggerToolbar::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 17–23

```
19 Операция — ChildSlot [ MakeToolbar(InCommandList) ]
```

<a id="sym-476362"></a>

## SMessagingDebuggerToolbar::MakeToolbar

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Toolbar/SMessagingDebuggerToolbar.cpp, строка 29 · function

```
TSharedRef<SWidget> SMessagingDebuggerToolbar::MakeToolbar(const TSharedRef<FUICommandList> & CommandList)
```

AST · строки 29–46

```
31 Объявляет — FToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None);
33 Вызывает ToolBarBuilder.BeginSection("Debugger")
35 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().StartDebugger, NAME_None, LOCTEXT("StartDebugger", "Start"))
36 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().ContinueDebugger, NAME_None, LOCTEXT("ContinueDebugger", "Continue"))
37 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().StepDebugger, NAME_None, LOCTEXT("StepDebugger", "Step"))
38 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().BreakDebugger, NAME_None, LOCTEXT("BreakAtNextMessage", "Break"))
39 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().StopDebugger, NAME_None, LOCTEXT("StopDebugger", "Stop"))
41 Вызывает ToolBarBuilder.AddSeparator()
42 Вызывает ToolBarBuilder.AddToolBarButton(FMessagingDebuggerCommands::Get().ClearHistory, NAME_None, LOCTEXT("ClearHistory", "Clear History"))
45 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-476363"></a>

## SMessagingDebuggerToolbar::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Toolbar/SMessagingDebuggerToolbar.h, строка 20 · function

```
SMessagingDebuggerToolbar::SLATE_BEGIN_ARGS(SMessagingDebuggerToolbar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-476364"></a>

## SMessagingDebuggerToolbar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Toolbar/SMessagingDebuggerToolbar.h, строка 32 · prototype

```
void SMessagingDebuggerToolbar::Construct(const FArguments & InArgs,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0477.md#sym-476361)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InStyle The visual style to use for this widget.
@param InCommandList The command list to bind to.
```

<a id="sym-476365"></a>

## SMessagingDebuggerToolbar::MakeToolbar

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Toolbar/SMessagingDebuggerToolbar.h, строка 42 · prototype

```
TSharedRef<SWidget> SMessagingDebuggerToolbar::MakeToolbar(const TSharedRef<FUICommandList> & CommandList)
```

[Разбор связанной реализации](symbols-0477.md#sym-476362)

Комментарий исходника

```
Creates the toolbar widget.

@param CommandList The command list to use for the toolbar buttons.
@return The toolbar widget.
```

<a id="sym-476366"></a>

## SMessagingTypes::~SMessagingTypes

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 21 · function

```
SMessagingTypes::~SMessagingTypes()
```

AST · строки 21–33

```
23 Если (Model.IsValid())
25   Вызывает Model->OnSelectedMessageChanged().RemoveAll(this)
28 Если (Tracer.IsValid())
30   Вызывает Tracer->OnMessagesReset().RemoveAll(this)
31   Вызывает Tracer->OnTypeAdded().RemoveAll(this)
```

<a id="sym-476367"></a>

## SMessagingTypes::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 39 · function

```
void SMessagingTypes::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

AST · строки 39–131

```
41 Записывает в Filter значение MakeShareable(new FMessagingDebuggerTypeFilter())
42 Записывает в Model значение InModel
43 Записывает в Style значение InStyle
44 Записывает в Tracer значение InTracer
46 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("TypeFilterAreaTitle", "Message Type Filter")) .InitiallyCollapsed(true) .Padding(8.0f) .BodyContent() [ // filter bar SNew(SMessagingTypesFilterBar, Filter.ToSharedRef()) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(InStyle->GetBrush("GroupBorder")) .Padding(0.0f) [ // type list SAssignNew(TypeListView, SListView<TSharedPtr<FMessageTracerTypeInfo>>) .ListItemsSource(&TypeList) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SMessagingTypes::HandleTypeListGenerateRow) .OnSelectionChanged(this, &SMessagingTypes::HandleTypeListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Break") .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(InStyle->GetBrush("BreakColumn")) .ToolTipText(LOCTEXT("EndpointListBreakpointsColumnTooltip", "Breakpoints")) ] + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("TypeListNameColumnHeader", "Name")) .FillWidth(0.9f) + SHeaderRow::Column("Messages") .FillWidth(0.1f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(Style->GetBrush("SentMessage")) .ToolTipText(LOCTEXT("TypeListMessagesColumnTooltip", "Number of messages per message type")) ] + SHeaderRow::Column("Visibility") .FixedWidth(26.0f) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(SImage) .Image(Style->GetBrush("Visibility")) .ToolTipText(LOCTEXT("TypeListVisibilityColumnTooltip", "Visibility")) ] ) ] ] ]
125 Вызывает Filter->OnChanged().AddRaw(this, &SMessagingTypes::HandleFilterChanged)
126 Вызывает Model->OnSelectedMessageChanged().AddRaw(this, &SMessagingTypes::HandleModelSelectedMessageChanged)
127 Вызывает Tracer->OnMessagesReset().AddRaw(this, &SMessagingTypes::HandleTracerMessagesReset)
128 Вызывает Tracer->OnTypeAdded().AddRaw(this, &SMessagingTypes::HandleTracerTypeAdded)
130 Вызывает ReloadTypes()
```

<a id="sym-476368"></a>

## SMessagingTypes::AddType

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 137 · function

```
void SMessagingTypes::AddType(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo)
```

AST · строки 137–144

```
139 Если (Filter->FilterType(TypeInfo))
141   Вызывает TypeList.Add(TypeInfo)
142   Вызывает TypeListView->RequestListRefresh()
```

<a id="sym-476369"></a>

## SMessagingTypes::ReloadTypes

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 147 · function

```
void SMessagingTypes::ReloadTypes()
```

AST · строки 147–162

```
149 Вызывает TypeList.Reset()
151 Объявляет — TArray<TSharedPtr<FMessageTracerTypeInfo>> Types;
153 Если (Tracer->GetMessageTypes(Types) > 0)
155   Цикл — for (TArray<TSharedPtr<FMessageTracerTypeInfo>>::TConstIterator It(Types); It; ++It)
157     Вызывает AddType(It->ToSharedRef())
161 Вызывает TypeListView->RequestListRefresh()
```

<a id="sym-476370"></a>

## SMessagingTypes::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 168 · function

```
void SMessagingTypes::HandleFilterChanged()
```

Передаёт управление ReloadTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает ReloadTypes()
```

<a id="sym-476371"></a>

## SMessagingTypes::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 174 · function

```
void SMessagingTypes::HandleModelSelectedMessageChanged()
```

AST · строки 174–182

```
176 Объявляет — TSharedPtr<FMessageTracerMessageInfo> SelectedMessage = Model->GetSelectedMessage();
178 Если (SelectedMessage.IsValid())
180   Вызывает TypeListView->SetSelection(SelectedMessage->TypeInfo)
```

<a id="sym-476372"></a>

## SMessagingTypes::HandleTracerMessagesReset

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 185 · function

```
void SMessagingTypes::HandleTracerMessagesReset()
```

Передаёт управление ReloadTypes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает ReloadTypes()
```

<a id="sym-476373"></a>

## SMessagingTypes::HandleTracerTypeAdded

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 191 · function

```
void SMessagingTypes::HandleTracerTypeAdded(TSharedRef<FMessageTracerTypeInfo> TypeInfo)
```

Передаёт управление AddType с аргументами TypeInfo. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает AddType(TypeInfo)
```

<a id="sym-476374"></a>

## SMessagingTypes::HandleTypeListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 197 · function

```
TSharedRef<ITableRow> SMessagingTypes::HandleTypeListGenerateRow(TSharedPtr<FMessageTracerTypeInfo> TypeInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 197–203

```
199 Возвращает SNew(SMessagingTypesTableRow, OwnerTable, Model.ToSharedRef()) .HighlightText(this, &SMessagingTypes::HandleTypeListGetHighlightText) .Style(Style) .TypeInfo(TypeInfo)
```

<a id="sym-476375"></a>

## SMessagingTypes::HandleTypeListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 206 · function

```
FText SMessagingTypes::HandleTypeListGetHighlightText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–210

```
208 Возвращает FText::GetEmpty()
```

<a id="sym-476376"></a>

## SMessagingTypes::HandleTypeListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.cpp, строка 213 · function

```
void SMessagingTypes::HandleTypeListSelectionChanged(TSharedPtr<FMessageTracerTypeInfo> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 213–216

```
214 Пустое тело функции.
```

<a id="sym-476377"></a>

## SMessagingTypes::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 28 · function

```
SMessagingTypes::SLATE_BEGIN_ARGS(SMessagingTypes)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-476378"></a>

## SMessagingTypes::~SMessagingTypes

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 34 · prototype

```
SMessagingTypes::~SMessagingTypes()
```

[Разбор связанной реализации](symbols-0477.md#sym-476366)

Комментарий исходника

```
Destructor.
```

<a id="sym-476379"></a>

## SMessagingTypes::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 46 · prototype

```
void SMessagingTypes::Construct(const FArguments & InArgs,const TSharedRef<FMessagingDebuggerModel> & InModel,const TSharedRef<ISlateStyle> & InStyle,const TSharedRef<IMessageTracer,ESPMode::ThreadSafe> & InTracer)
```

[Разбор связанной реализации](symbols-0477.md#sym-476367)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The view model to use.
@param InStyle The visual style to use for this widget.
@param InTracer The message tracer.
```

<a id="sym-476380"></a>

## SMessagingTypes::AddType

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 59 · prototype

```
void SMessagingTypes::AddType(const TSharedRef<FMessageTracerTypeInfo> & TypeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476368)

Комментарий исходника

```
Adds the given message to the history.

@param TypeInfo The information about the message type to add.
```

<a id="sym-476381"></a>

## SMessagingTypes::ReloadTypes

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 62 · prototype

```
void SMessagingTypes::ReloadTypes()
```

[Разбор связанной реализации](symbols-0477.md#sym-476369)

Комментарий исходника

```
Reloads the message history.
```

<a id="sym-476382"></a>

## SMessagingTypes::HandleFilterChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 67 · prototype

```
void SMessagingTypes::HandleFilterChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476370)

Комментарий исходника

```
Callback for message type filter changes.
```

<a id="sym-476383"></a>

## SMessagingTypes::HandleModelSelectedMessageChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 70 · prototype

```
void SMessagingTypes::HandleModelSelectedMessageChanged()
```

[Разбор связанной реализации](symbols-0477.md#sym-476371)

Комментарий исходника

```
Callback for handling message selection changes.
```

<a id="sym-476384"></a>

## SMessagingTypes::HandleTracerMessagesReset

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 73 · prototype

```
void SMessagingTypes::HandleTracerMessagesReset()
```

[Разбор связанной реализации](symbols-0477.md#sym-476372)

Комментарий исходника

```
Callback for when the tracer's message history has been reset.
```

<a id="sym-476385"></a>

## SMessagingTypes::HandleTracerTypeAdded

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 76 · prototype

```
void SMessagingTypes::HandleTracerTypeAdded(TSharedRef<FMessageTracerTypeInfo> TypeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476373)

Комментарий исходника

```
Callback for when a message type has been added to the message tracer.
```

<a id="sym-476386"></a>

## SMessagingTypes::HandleTypeListGenerateRow

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 79 · prototype

```
TSharedRef<ITableRow> SMessagingTypes::HandleTypeListGenerateRow(TSharedPtr<FMessageTracerTypeInfo> TypeInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0477.md#sym-476374)

Комментарий исходника

```
Callback for generating a row widget for the message type list view.
```

<a id="sym-476387"></a>

## SMessagingTypes::HandleTypeListGetHighlightText

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 82 · prototype

```
FText SMessagingTypes::HandleTypeListGetHighlightText() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476375)

Комментарий исходника

```
Callback for getting the highlight string for message types.
```

<a id="sym-476388"></a>

## SMessagingTypes::HandleTypeListSelectionChanged

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypes.h, строка 85 · prototype

```
void SMessagingTypes::HandleTypeListSelectionChanged(TSharedPtr<FMessageTracerTypeInfo> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476376)

Комментарий исходника

```
Callback for selecting message types.
```

<a id="sym-476389"></a>

## SMessagingTypesFilterBar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesFilterBar.cpp, строка 17 · function

```
void SMessagingTypesFilterBar::Construct(const FArguments & InArgs,TSharedRef<FMessagingDebuggerTypeFilter> InFilter)
```

AST · строки 17–37

```
19 Записывает в Filter значение InFilter
21 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ // search box SNew(SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search message types")) .OnTextChanged_Lambda([this](const FText& NewText) { Filter->SetFilterString(NewText.ToString()); }) ] ]
```

<a id="sym-476390"></a>

## SMessagingTypesFilterBar::Construct::__anonf728d9cd0102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesFilterBar.cpp, строка 32 · function

```
SMessagingTypesFilterBar::Construct::__anonf728d9cd0102(const FText& NewText)
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [this]
33 Вызывает Filter->SetFilterString(NewText.ToString())
```

<a id="sym-476391"></a>

## SMessagingTypesFilterBar::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesFilterBar.h, строка 18 · function

```
SMessagingTypesFilterBar::SLATE_BEGIN_ARGS(SMessagingTypesFilterBar)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-476392"></a>

## SMessagingTypesFilterBar::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesFilterBar.h, строка 33 · prototype

```
void SMessagingTypesFilterBar::Construct(const FArguments & InArgs,TSharedRef<FMessagingDebuggerTypeFilter> InFilter)
```

[Разбор связанной реализации](symbols-0477.md#sym-476389)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InFilter The filter model.
```

<a id="sym-476393"></a>

## SMessagingTypesTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.cpp, строка 19 · function

```
void SMessagingTypesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

AST · строки 19–30

```
21 Вызывает check(InArgs._Style.IsValid())
22 Вызывает check(InArgs._TypeInfo.IsValid())
24 Записывает в HighlightText значение InArgs._HighlightText
25 Записывает в Model значение InModel
26 Записывает в Style значение InArgs._Style
27 Записывает в TypeInfo значение InArgs._TypeInfo
29 Вызывает SMultiColumnTableRow<TSharedPtr<FMessageTracerTypeInfo>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-476394"></a>

## SMessagingTypesTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMessagingTypesTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 37–93

```
39 Если (ColumnName == "Break")
41   Возвращает SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.33f)) .BorderImage(Style->GetBrush("BreakpointBorder"))
48 Иначе
48   Если (ColumnName == "Messages")
50     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(HighlightText) .Text_Lambda([this]() { return FText::AsNumber(TypeInfo->Messages.Num()); }) ]
61   Иначе
61     Если (ColumnName == "Name")
63       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(HighlightText) .Text(FText::FromName(TypeInfo->TypePathName.GetAssetName())) ]
72     Иначе
72       Если (ColumnName == "Visibility")
74         Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(&Style->GetWidgetStyle<FCheckBoxStyle>("VisibilityCheckbox")) .IsChecked_Lambda([this]() -> ECheckBoxState { return (Model->IsTypeVisible(TypeInfo.ToSharedRef())) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckState) { Model->SetTypeVisibility(TypeInfo.ToSharedRef(), (CheckState == ECheckBoxState::Checked)); }) .ToolTipText(LOCTEXT("VisibilityCheckboxTooltipText", "Toggle visibility of messages of this type")) ]
92 Возвращает SNullWidget::NullWidget
```

<a id="sym-476395"></a>

## SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520102

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.cpp, строка 56 · function

```
SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520102()
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — [this]
57 Возвращает FText::AsNumber(TypeInfo->Messages.Num())
```

<a id="sym-476396"></a>

## SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520202

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.cpp, строка 80 · function

```
ECheckBoxState SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520202()
```

Лямбда AST · строки 80–84

```
80 Захват лямбды — [this]
81 Возвращает (Model->IsTypeVisible(TypeInfo.ToSharedRef())) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-476397"></a>

## SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520302

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.cpp, строка 85 · function

```
SMessagingTypesTableRow::GenerateWidgetForColumn::__anone5cb20520302(ECheckBoxState CheckState)
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — [this]
86 Вызывает Model->SetTypeVisibility(TypeInfo.ToSharedRef(), (CheckState == ECheckBoxState::Checked))
```

<a id="sym-476398"></a>

## SMessagingTypesTableRow::SLATE_BEGIN_ARGS

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.h, строка 24 · function

```
SMessagingTypesTableRow::SLATE_BEGIN_ARGS(SMessagingTypesTableRow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-476399"></a>

## SMessagingTypesTableRow::Construct

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.h, строка 38 · prototype

```
void SMessagingTypesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FMessagingDebuggerModel> & InModel)
```

[Разбор связанной реализации](symbols-0477.md#sym-476393)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InOwnerTableView The table view that owns this row.
```

<a id="sym-476400"></a>

## SMessagingTypesTableRow::GenerateWidgetForColumn

Plugins/Messaging/MessagingDebugger/Source/MessagingDebugger/Private/Widgets/Types/SMessagingTypesTableRow.h, строка 44 · prototype

```
TSharedRef<SWidget> SMessagingTypesTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-476401"></a>

## UE::MessagingInsights::FUdpMessagingInsightsModule::StartupModule

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingInsightsModule.cpp, строка 17 · function

```
void UE::MessagingInsights::FUdpMessagingInsightsModule::StartupModule()
```

AST · строки 17–21

```
19 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
20 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-476402"></a>

## UE::MessagingInsights::FUdpMessagingInsightsModule::ShutdownModule

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingInsightsModule.cpp, строка 23 · function

```
void UE::MessagingInsights::FUdpMessagingInsightsModule::ShutdownModule()
```

AST · строки 23–27

```
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
26 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-476403"></a>

## IMPLEMENT_MODULE

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingInsightsModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(UE::MessagingInsights::FUdpMessagingInsightsModule,UdpMessagingInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-476404"></a>

## UE::MessagingInsights::FMessageTimingEvent::FMessageTimingEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 29 · function

```
UE::MessagingInsights::FMessageTimingEvent::FMessageTimingEvent(const TSharedRef<const FBaseTimingTrack> & InTrack,double InStartTime,double InEndTime,uint32 InDepth,const FMessageLifecycleEvent & InEvent)
```

AST · строки 29–39

```
36 Инициализирует — : FTimingEvent(InTrack, InStartTime, InEndTime, InDepth) , MessageEvent(InEvent)
38 Пустое тело функции.
```

<a id="sym-476405"></a>

## UE::MessagingInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 51 · function

```
FMessageTimingEvent UE::MessagingInsights::INSIGHTS_IMPLEMENT_RTTI(FUdpMessagingTimingTrack)
```

Границы Ctags · строки 51–64

```
63 Пустое тело функции.
```

<a id="sym-476406"></a>

## UE::MessagingInsights::Private::GetSpanColor

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 69 · function

```
uint32 UE::MessagingInsights::Private::GetSpanColor(const FMessageLifecycleEvent & InEvent)
```

AST · строки 69–111

```
71 Объявляет — using UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent;
72 Объявляет — FLinearColor HSV(float(InEvent.MessageId) * UE_GOLDEN_RATIO * 360.f, 1.0f, 0.75f);
74 Объявляет — bool bIsInner = false;
75 Объявляет — int32 EventNum = 0;
76 Если (InEvent.Details.IsType<FMessageLifecycleEvent::FInnerEvent>())
78   Объявляет — const FMessageLifecycleEvent::FInnerEvent& InnerDetails = InEvent.Details.Get<FMessageLifecycleEvent::FInnerEvent>();
81   Записывает в bIsInner значение true
82   Записывает в EventNum значение static_cast<int32>(InnerDetails.EventType)
84 Иначе
86   Объявляет — const FMessageLifecycleEvent::FOuterEvent& OuterDetails = InEvent.Details.Get<FMessageLifecycleEvent::FOuterEvent>();
89   Записывает в EventNum значение static_cast<int32>(OuterDetails.TerminalEventType)
92 Если (EventNum >= static_cast<int32>(EUdpMessageLifecycleEvent::Discarded))
95   Записывает в HSV.B значение 0.f
97 Иначе
97   Если (bIsInner)
99     Если (EventNum >= static_cast<int32>(EUdpMessageLifecycleEvent::FirstSegmentEnqueueInbound))
102       Обновляет EventNum операцией -= с static_cast<int32>(EUdpMessageLifecycleEvent::FirstSegmentEnqueueInbound)
105     Объявляет — const float HueDegPerEvent = 30.f;
106     Обновляет HSV.R операцией += с HueDegPerEvent * EventNum
107     Обновляет HSV.G операцией *= с 0.5f
110 Возвращает HSV.HSVToLinearRGB().ToFColor(false).ToPackedARGB()
```

<a id="sym-476407"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 115 · function

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 115–175

```
120 Объявляет — const FUdpMessagingProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FUdpMessagingProvider>(FUdpMessagingProvider::ProviderName);
122 Если (!Provider)
124   Завершает вызов без значения
127 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
129 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
130 Объявляет — const FUdpMessagingProvider::FMessageTimeline* Timeline = Provider->GetMessageTimeline(NodeShortId, Direction);
131 Если (!ensure(Timeline))
133   Завершает вызов без значения
136 Объявляет — auto BuildDrawEvents = [this, &Builder, &Viewport, Provider] (double InStartTime, double InEndTime, uint32 InDepth, const FMessageLifecycleEvent& MessageEvent) { TStringBuilder<128> NameBuilder; if (MessageEvent.Details.IsType<FMessageLifecycleEvent::FInnerEvent>()) { if (!bShowLifecycleEvents) { return TraceServices::EEventEnumerate::Continue; } const FMessageLifecycleEvent::FInnerEvent& InnerDetails = MessageEvent.Details.Get<FMessageLifecycleEvent::FInnerEvent>(); NameBuilder.Appendf(TEXT("%s"), UE::UdpMessaging::Trace::LexToString(InnerDetails.EventType)); } else { TPair<const TCHAR*, const TCHAR*> TypeInfo = Provider->GetMessageTypeInfo(MessageEvent.SenderShortId, MessageEvent.RecipientShortId, MessageEvent.MessageId); if (TypeInfo.Value) { NameBuilder.Appendf(TEXT("%s"), TypeInfo.Value); } else { NameBuilder.Appendf(TEXT("Message %u"), MessageEvent.MessageId); } } const uint32 EffectiveLaneDepth = bShowLifecycleEvents ? MessageEvent.LaneDepth : MessageEvent.LaneDepth / 2; Builder.AddEvent(InStartTime, InEndTime, EffectiveLaneDepth, *NameBuilder, 0, Private::GetSpanColor(MessageEvent)); return TraceServices::EEventEnumerate::Continue; };
173 Вызывает Timeline->EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), BuildDrawEvents)
174 Вызывает Provider->EnumerateOutstandingMessages(NodeShortId, Direction, Viewport.GetStartTime(), Viewport.GetEndTime(), BuildDrawEvents)
```

<a id="sym-476408"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState::__anona4a2c7b70102

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 139 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState::__anona4a2c7b70102(double InStartTime, double InEndTime, uint32 InDepth, const FMessageLifecycleEvent& MessageEvent)
```

Лямбда AST · строки 139–171

```
137 Захват лямбды — [this, &Builder, &Viewport, Provider]
140 Объявляет — TStringBuilder<128> NameBuilder;
141 Если (MessageEvent.Details.IsType<FMessageLifecycleEvent::FInnerEvent>())
143   Если (!bShowLifecycleEvents)
145     Возвращает TraceServices::EEventEnumerate::Continue
148   Объявляет — const FMessageLifecycleEvent::FInnerEvent& InnerDetails = MessageEvent.Details.Get<FMessageLifecycleEvent::FInnerEvent>();
150   Вызывает NameBuilder.Appendf(TEXT("%s"), UE::UdpMessaging::Trace::LexToString(InnerDetails.EventType))
152 Иначе
154   Объявляет — TPair<const TCHAR*, const TCHAR*> TypeInfo = Provider->GetMessageTypeInfo(MessageEvent.SenderShortId, MessageEvent.RecipientShortId, MessageEvent.MessageId);
157   Если (TypeInfo.Value)
159     Вызывает NameBuilder.Appendf(TEXT("%s"), TypeInfo.Value)
161   Иначе
163     Вызывает NameBuilder.Appendf(TEXT("Message %u"), MessageEvent.MessageId)
167 Объявляет — const uint32 EffectiveLaneDepth = bShowLifecycleEvents ? MessageEvent.LaneDepth : MessageEvent.LaneDepth / 2;
168 Вызывает Builder.AddEvent(InStartTime, InEndTime, EffectiveLaneDepth, *NameBuilder, 0, Private::GetSpanColor(MessageEvent))
170 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-476409"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 177 · function

```
const TSharedPtr<const ITimingEvent> UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 InDepth) const
```

AST · строки 177–266

```
179 Объявляет — const FUdpMessagingProvider* Provider = SharedData.GetAnalysisSession().ReadProvider<FUdpMessagingProvider>(FUdpMessagingProvider::ProviderName);
181 Если (!Provider)
183   Возвращает nullptr
186 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
188 Объявляет — double Delta = 2.0 * SecondsPerPixel;
189 Объявляет — FMessageLifecycleEvent BestMatchEvent;
190 Объявляет — double BestGraphStartTime = 0.0;
191 Объявляет — double BestGraphEndTime = 0.0;
192 Объявляет — uint32 BestDepth = 0;
193 Объявляет — auto SetBestMatchEvent = [&BestMatchEvent, &BestGraphStartTime, &BestGraphEndTime, &BestDepth] (double GraphStartTime, double GraphEndTime, uint32 Depth, const FMessageLifecycleEvent& MessageEvent) { BestMatchEvent = MessageEvent; BestGraphStartTime = GraphStartTime; BestGraphEndTime = GraphEndTime; BestDepth = Depth; };
203 Объявляет — const FUdpMessagingProvider::FMessageTimeline* Timeline = Provider->GetMessageTimeline(NodeShortId, Direction);
204 Если (!ensure(Timeline))
206   Возвращает nullptr
209 Объявляет — auto TryFindBetterMatchEvent = [bShowLifecycleEvents = bShowLifecycleEvents, InTime, &Delta, &InDepth, &SetBestMatchEvent] (double GraphStartTime, double GraphEndTime, uint32, const FMessageLifecycleEvent& MessageEvent) { const uint32 EffectiveInDepth = bShowLifecycleEvents ? InDepth : InDepth * 2; if (GraphStartTime <= InTime && GraphEndTime >= InTime && EffectiveInDepth == MessageEvent.LaneDepth) { Delta = 0.0f; SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent); return TraceServices::EEventEnumerate::Stop; } double DeltaLeft = InTime - GraphEndTime; if (DeltaLeft >= 0 && DeltaLeft < Delta && EffectiveInDepth == MessageEvent.LaneDepth) { Delta = DeltaLeft; SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent); } double DeltaRight = GraphStartTime - InTime; if (DeltaRight >= 0 && DeltaRight < Delta && EffectiveInDepth == MessageEvent.LaneDepth) { Delta = DeltaRight; SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent); } return TraceServices::EEventEnumerate::Continue; };
238 Вызывает Timeline->EnumerateEvents(InTime - Delta, InTime + Delta, TryFindBetterMatchEvent)
239 Вызывает Provider->EnumerateOutstandingMessages(NodeShortId, Direction, InTime - Delta, InTime + Delta, TryFindBetterMatchEvent)
241 Если (Delta < 2.0 * SecondsPerPixel)
243   Объявляет — TSharedRef<FMessageTimingEvent> Event = MakeShared<FMessageTimingEvent>(SharedThis(this), BestGraphStartTime, BestGraphEndTime, BestDepth, BestMatchEvent);
245   Объявляет — TPair<const TCHAR*, const TCHAR*> TypeInfo = Provider->GetMessageTypeInfo(BestMatchEvent.SenderShortId, BestMatchEvent.RecipientShortId, BestMatchEvent.MessageId);
247   Записывает в Event->MessageTypePackage значение TypeInfo.Get<0>()
248   Записывает в Event->MessageTypeAsset значение TypeInfo.Get<1>()
250   Если (const FMessageSummary* Summary = Provider->GetMessageSummary(BestMatchEvent.SenderShortId, BestMatchEvent.RecipientShortId, BestMatchEvent.MessageId))
252     Записывает в Event->MessageSummary значение *Summary
254   Если (const FNodeDiscoveredEvent* SenderNode = Provider->GetNodeByShortId(BestMatchEvent.SenderShortId))
256     Записывает в Event->SenderNode значение *SenderNode
258   Если (const FNodeDiscoveredEvent* RecipientNode = Provider->GetNodeByShortId(BestMatchEvent.RecipientShortId))
260     Записывает в Event->RecipientNode значение *RecipientNode
262   Возвращает Event
265 Возвращает nullptr
```

<a id="sym-476410"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent::__anona4a2c7b70202

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 196 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent::__anona4a2c7b70202(double GraphStartTime, double GraphEndTime, uint32 Depth, const FMessageLifecycleEvent& MessageEvent)
```

Лямбда AST · строки 196–201

```
194 Захват лямбды — [&BestMatchEvent, &BestGraphStartTime, &BestGraphEndTime, &BestDepth]
197 Записывает в BestMatchEvent значение MessageEvent
198 Записывает в BestGraphStartTime значение GraphStartTime
199 Записывает в BestGraphEndTime значение GraphEndTime
200 Записывает в BestDepth значение Depth
```

<a id="sym-476411"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent::__anona4a2c7b70302

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 212 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent::__anona4a2c7b70302(double GraphStartTime, double GraphEndTime, uint32, const FMessageLifecycleEvent& MessageEvent)
```

Лямбда AST · строки 212–236

```
210 Захват лямбды — [bShowLifecycleEvents = bShowLifecycleEvents, InTime, &Delta, &InDepth, &SetBestMatchEvent]
213 Объявляет — const uint32 EffectiveInDepth = bShowLifecycleEvents ? InDepth : InDepth * 2;
214 Если (GraphStartTime <= InTime && GraphEndTime >= InTime && EffectiveInDepth == MessageEvent.LaneDepth)
216   Записывает в Delta значение 0.0f
217   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent)
218   Возвращает TraceServices::EEventEnumerate::Stop
221 Объявляет — double DeltaLeft = InTime - GraphEndTime;
222 Если (DeltaLeft >= 0 && DeltaLeft < Delta && EffectiveInDepth == MessageEvent.LaneDepth)
224   Записывает в Delta значение DeltaLeft
225   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent)
228 Объявляет — double DeltaRight = GraphStartTime - InTime;
229 Если (DeltaRight >= 0 && DeltaRight < Delta && EffectiveInDepth == MessageEvent.LaneDepth)
231   Записывает в Delta значение DeltaRight
232   Вызывает SetBestMatchEvent(GraphStartTime, GraphEndTime, InDepth, MessageEvent)
235 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-476412"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 268 · function

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 268–288

```
270 Вызывает InOutTooltip.ResetContent()
272 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FMessageTimingEvent>())
274   Завершает вызов без значения
277 Объявляет — const FMessageTimingEvent& TimingEvent = InTooltipEvent.As<FMessageTimingEvent>();
279 Вызывает InOutTooltip.AddTitle(FString::Printf(TEXT("Message ID: %u"), TimingEvent.MessageEvent.MessageId))
281 Вызывает EnumerateTimingEventFields(TimingEvent, [&InOutTooltip](FStringView FieldName, FStringView FieldValue) { InOutTooltip.AddNameValueTextLine(FieldName, FieldValue); })
287 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-476413"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip::__anona4a2c7b70402

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 283 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip::__anona4a2c7b70402(FStringView FieldName, FStringView FieldValue)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [&InOutTooltip]
284 Вызывает InOutTooltip.AddNameValueTextLine(FieldName, FieldValue)
```

<a id="sym-476414"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 290 · function

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 290–311

```
292 Если (!InSelectedEvent.CheckTrack(this) || !InSelectedEvent.Is<FMessageTimingEvent>())
294   Завершает вызов без значения
297 Объявляет — const FMessageTimingEvent& TimingEvent = InSelectedEvent.As<FMessageTimingEvent>();
299 Объявляет — TStringBuilder<2048> Builder;
300 Вызывает Builder.Appendf(TEXT("Message ID: %u\n"), TimingEvent.MessageEvent.MessageId)
302 Вызывает EnumerateTimingEventFields(TimingEvent, [&Builder](FStringView FieldName, FStringView FieldValue) { Builder.Appendf(TEXT("%.*s %.*s\n"), FieldName.Len(), FieldName.GetData(), FieldValue.Len(), FieldValue.GetData()); })
310 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Builder)
```

<a id="sym-476415"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent::__anona4a2c7b70502

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 304 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent::__anona4a2c7b70502(FStringView FieldName, FStringView FieldValue)
```

Лямбда AST · строки 304–308

```
303 Захват лямбды — [&Builder]
305 Вызывает Builder.Appendf(TEXT("%.*s %.*s\n"), FieldName.Len(), FieldName.GetData(), FieldValue.Len(), FieldValue.GetData())
```

<a id="sym-476416"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::EnumerateTimingEventFields

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 313 · function

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::EnumerateTimingEventFields(const FMessageTimingEvent & InTimingEvent,TFunctionRef<void (FStringView,FStringView)> InCallback) const
```

AST · строки 313–354

```
315 Объявляет — TStringBuilder<256> Builder;
317 Вызывает InCallback(TEXTVIEW("Start Time:"), UE::Insights::FormatTimeAuto(InTimingEvent.GetStartTime(), 6))
318 Вызывает InCallback(TEXTVIEW("End Time:"), UE::Insights::FormatTimeAuto(InTimingEvent.GetEndTime(), 6))
319 Вызывает InCallback(TEXTVIEW("Duration:"), UE::Insights::FormatTimeAuto(InTimingEvent.GetDuration()))
320 Если (InTimingEvent.MessageEvent.Details.IsType<FMessageLifecycleEvent::FInnerEvent>())
322   Объявляет — const FMessageLifecycleEvent::FInnerEvent& InnerDetails = InTimingEvent.MessageEvent.Details.Get<FMessageLifecycleEvent::FInnerEvent>();
324   Вызывает InCallback(TEXTVIEW("Event:"), UE::UdpMessaging::Trace::LexToString(InnerDetails.EventType))
326 Иначе
328   Вызывает InCallback(TEXT("Type Package:"), InTimingEvent.MessageTypePackage)
329   Вызывает InCallback(TEXT("Type Asset:"), InTimingEvent.MessageTypeAsset)
330   Если (InTimingEvent.MessageSummary)
332     Вызывает Builder.Reset()
333     Объявляет — const uint64 SizeBytes = InTimingEvent.MessageSummary->Size;
334     Объявляет — const FNumericUnit<uint64> SizeUnit = FUnitConversion::QuantizeUnitsToBestFit(SizeBytes, EUnit::Bytes);
335     Вызывает Builder.Appendf(TEXT("%llu %s"), SizeUnit.Value, FUnitConversion::GetUnitDisplayString(SizeUnit.Units))
336     Вызывает Builder.Appendf(TEXT(" (%s bytes)"), *FText::AsNumber(SizeBytes).ToString())
337     Вызывает InCallback(TEXTVIEW("Size:"), Builder.ToView())
339     Вызывает Builder.Reset()
340     Вызывает Builder.Appendf(TEXT("%u"), InTimingEvent.MessageSummary->NumSegments)
341     Вызывает InCallback(TEXTVIEW("# Segments:"), Builder.ToView())
344   Если (InTimingEvent.SenderNode)
346     Вызывает InCallback(TEXTVIEW("Sender:"), InTimingEvent.SenderNode->Endpoint.ToString())
349   Если (InTimingEvent.RecipientNode)
351     Вызывает InCallback(TEXTVIEW("Recipient:"), InTimingEvent.RecipientNode->Endpoint.ToString())
```

<a id="sym-476417"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 356 · function

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 356–374

```
358 Вызывает InOutMenuBuilder.BeginSection("UdpMessaging", LOCTEXT("ContextMenu_SectionHeading", "UdpMessaging"))
360 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_LifecycleEvents_Label", "Lifecycle Events"), LOCTEXT("ContextMenu_LifecycleEvents_Tooltip", "Show/Hide nested individual lifecycle events for messages"), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { bShowLifecycleEvents = !bShowLifecycleEvents;}), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return bShowLifecycleEvents; }) ), NAME_None, EUserInterfaceActionType::Check )
373 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-476418"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu::__anona4a2c7b70602

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 365 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu::__anona4a2c7b70602()
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — [this]
365 Записывает в bShowLifecycleEvents значение !bShowLifecycleEvents
```

<a id="sym-476419"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu::__anona4a2c7b70702

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.cpp, строка 367 · function

```
UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu::__anona4a2c7b70702()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [this]
367 Возвращает bShowLifecycleEvents
```

<a id="sym-476420"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::FUdpMessagingTimingTrack

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 26 · prototype

```
UE::MessagingInsights::FUdpMessagingTimingTrack::FUdpMessagingTimingTrack(const FUdpMessagingTimingViewSession & InSharedData,const uint16 InNodeShortId,const EMessageDirection InDirection)
```

Реализация для этой записи пока не установлена.

<a id="sym-476421"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 33 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0477.md#sym-476407)

Комментарий исходника

```
~ Begin FTimingEventsTrack interface
```

<a id="sym-476422"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 34 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476412)

<a id="sym-476423"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 35 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476414)

<a id="sym-476424"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 36 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0477.md#sym-476417)

<a id="sym-476425"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 37 · prototype

```
const TSharedPtr<const ITimingEvent> UE::MessagingInsights::FUdpMessagingTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476409)

<a id="sym-476426"></a>

## UE::MessagingInsights::FUdpMessagingTimingTrack::EnumerateTimingEventFields

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingTrack.h, строка 41 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingTrack::EnumerateTimingEventFields(const FMessageTimingEvent & InSelectedEvent,TFunctionRef<void (FStringView,FStringView)> InCallback) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476416)

<a id="sym-476427"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnBeginSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.cpp, строка 13 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 13–28

```
15 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
17   Завершает вызов без значения
20 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
21 Если (!PerSessionData)
23   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
24   Записывает в PerSessionData->SharedData значение MakePimpl<FUdpMessagingTimingViewSession>()
27 Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
```

<a id="sym-476428"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnEndSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.cpp, строка 30 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 30–43

```
32 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
34   Завершает вызов без значения
37 Если (FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession))
39   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
42 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-476429"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::Tick

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.cpp, строка 45 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

AST · строки 45–56

```
47 Если (InParams.Session.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
49   Завершает вызов без значения
52 Если (FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InParams.Session))
54   Вызывает PerSessionData->SharedData->Tick(InParams)
```

<a id="sym-476430"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::ExtendFilterMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.cpp, строка 58 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 58–69

```
60 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
62   Завершает вызов без значения
65 Если (FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession))
67   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-476431"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnBeginSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.h, строка 25 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0477.md#sym-476427)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender interface
```

<a id="sym-476432"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnEndSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.h, строка 26 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0477.md#sym-476428)

<a id="sym-476433"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::Tick

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.h, строка 27 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

[Разбор связанной реализации](symbols-0477.md#sym-476429)

<a id="sym-476434"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewExtender::ExtendFilterMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewExtender.h, строка 28 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0477.md#sym-476430)

<a id="sym-476435"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::FUdpMessagingTimingViewSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 22 · function

```
UE::MessagingInsights::FUdpMessagingTimingViewSession::FUdpMessagingTimingViewSession()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-476436"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::OnBeginSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 26 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 26–32

```
28 Если (InTimingViewSession.GetName() == FInsightsManagerTabs::TimingProfilerTabId)
30   Записывает в TimingViewSession значение &InTimingViewSession
```

<a id="sym-476437"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::OnEndSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 34 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 34–44

```
36 Если (&InTimingViewSession != TimingViewSession)
38   Завершает вызов без значения
41 Вызывает LocalNodeTracks.Empty()
43 Записывает в TimingViewSession значение nullptr
```

<a id="sym-476438"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::Tick

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 46 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

AST · строки 46–103

```
48 Если (&InParams.Session != TimingViewSession)
50   Завершает вызов без значения
53 Если (!InParams.AnalysisSession)
55   Завершает вызов без значения
58 Записывает в AnalysisSession значение InParams.AnalysisSession
60 Если (const FUdpMessagingProvider* Provider = AnalysisSession->ReadProvider<FUdpMessagingProvider>(FUdpMessagingProvider::ProviderName))
63   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(GetAnalysisSession());
66   Цикл — for (uint32 LocalNodeIdx = 0; LocalNodeIdx < Provider->GetNumLocalNodes(); ++LocalNodeIdx)
68     Объявляет — const uint16 LocalNodeShortId = Provider->GetLocalNodeShortId(LocalNodeIdx);
69     Объявляет — const FUdpMessagingProvider::FMessageTimeline* SendTimeline = Provider->GetMessageTimeline(LocalNodeShortId, EMessageDirection::Send);
71     Объявляет — const FUdpMessagingProvider::FMessageTimeline* ReceiveTimeline = Provider->GetMessageTimeline(LocalNodeShortId, EMessageDirection::Receive);
73     Если (!ensure(SendTimeline && ReceiveTimeline))
75       Переходит к следующей итерации — continue;
78     Если (SendTimeline->GetEventCount() == 0 && ReceiveTimeline->GetEventCount() == 0)
80       Переходит к следующей итерации — continue;
83     Если (!LocalNodeTracks.Contains(LocalNodeShortId))
85       Объявляет — TSharedRef<FUdpMessagingTimingTrack> SendTrack = MakeShared<FUdpMessagingTimingTrack>(*this, LocalNodeShortId, EMessageDirection::Send);
86       Объявляет — TSharedRef<FUdpMessagingTimingTrack> ReceiveTrack = MakeShared<FUdpMessagingTimingTrack>(*this, LocalNodeShortId, EMessageDirection::Receive);
87       Вызывает LocalNodeTracks.Emplace(LocalNodeShortId, { .SendTrack = SendTrack, .ReceiveTrack = ReceiveTrack })
89       Если (const FNodeDiscoveredEvent* NodeInfo = Provider->GetNodeByShortId(LocalNodeShortId))
91         Вызывает SendTrack->SetName(FString::Printf(TEXT("UdpMessaging - %s - Sent"), *NodeInfo->Endpoint.ToString()))
92         Вызывает ReceiveTrack->SetName(FString::Printf(TEXT("UdpMessaging - %s - Received"), *NodeInfo->Endpoint.ToString()))
95       Вызывает SendTrack->SetVisibilityFlag(bMessageTracksEnabled)
96       Вызывает ReceiveTrack->SetVisibilityFlag(bMessageTracksEnabled)
97       Вызывает TimingViewSession->AddScrollableTrack(SendTrack)
98       Вызывает TimingViewSession->AddScrollableTrack(ReceiveTrack)
99       Вызывает TimingViewSession->InvalidateScrollableTracksOrder()
```

<a id="sym-476439"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 105 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 105–123

```
107 Вызывает InMenuBuilder.BeginSection("UdpMessagingTracks", LOCTEXT("UdpMessagingHeader", "UdpMessaging"))
109 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("MessageTrackToggleLabel", "Messages"), LOCTEXT("MessageTrackToggleLabel_Tooltip", "Show/hide the Messages tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FUdpMessagingTimingViewSession::ToggleMessageTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bMessageTracksEnabled; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
122 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-476440"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu::__anon3e20e3810102

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 116 · function

```
UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu::__anon3e20e3810102()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Возвращает bMessageTracksEnabled
```

<a id="sym-476441"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::ToggleMessageTracks

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.cpp, строка 126 · function

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::ToggleMessageTracks()
```

AST · строки 126–135

```
128 Записывает в bMessageTracksEnabled значение !bMessageTracksEnabled
130 Перебор — for (TPair<uint16, FDuplexTracks>& Node : LocalNodeTracks)
132   Вызывает Node.Value.SendTrack->SetVisibilityFlag(bMessageTracksEnabled)
133   Вызывает Node.Value.ReceiveTrack->SetVisibilityFlag(bMessageTracksEnabled)
```

<a id="sym-476442"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::FUdpMessagingTimingViewSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 22 · prototype

```
UE::MessagingInsights::FUdpMessagingTimingViewSession::FUdpMessagingTimingViewSession()
```

[Разбор связанной реализации](symbols-0477.md#sym-476435)

<a id="sym-476443"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::OnBeginSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 24 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0477.md#sym-476436)

<a id="sym-476444"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::OnEndSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 25 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0477.md#sym-476437)

<a id="sym-476445"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::Tick

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 26 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

[Разбор связанной реализации](symbols-0477.md#sym-476438)

<a id="sym-476446"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 27 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0477.md#sym-476439)

<a id="sym-476447"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::GetAnalysisSession

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 30 · function

```
const TraceServices::IAnalysisSession & UE::MessagingInsights::FUdpMessagingTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 30–34

```
32 Вызывает check(AnalysisSession)
33 Возвращает *AnalysisSession
```

<a id="sym-476448"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::ToggleMessageTracks

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 37 · prototype

```
void UE::MessagingInsights::FUdpMessagingTimingViewSession::ToggleMessageTracks()
```

[Разбор связанной реализации](symbols-0477.md#sym-476441)

Комментарий исходника

```
Show/hide the message tracks.
```

<a id="sym-476449"></a>

## UE::MessagingInsights::FUdpMessagingTimingViewSession::GetTimingView

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTimingViewSession.h, строка 40 · function

```
UE::Insights::Timing::ITimingViewSession * UE::MessagingInsights::FUdpMessagingTimingViewSession::GetTimingView() const
```

AST · строки 40–43

```
42 Возвращает TimingViewSession
```

<a id="sym-476450"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::FUdpMessagingAnalyzer

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.cpp, строка 14 · function

```
UE::MessagingInsights::FUdpMessagingAnalyzer::FUdpMessagingAnalyzer(TraceServices::IAnalysisSession & InSession,FUdpMessagingProvider & InProvider)
```

AST · строки 14–19

```
15 Инициализирует — : Session(InSession) , Provider(InProvider)
17 Пустое тело функции.
```

<a id="sym-476451"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisBegin

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.cpp, строка 22 · function

```
void UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 22–30

```
24 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
26 Вызывает Builder.RouteEvent(RouteId_DiscoveredNode, "UdpMessaging", "DiscoveredNode")
27 Вызывает Builder.RouteEvent(RouteId_MessageSummary, "UdpMessaging", "MessageSummary")
28 Вызывает Builder.RouteEvent(RouteId_MessageTypeInfo, "UdpMessaging", "MessageTypeInfo")
29 Вызывает Builder.RouteEvent(RouteId_MessageLifecycle, "UdpMessaging", "MessageLifecycle")
```

<a id="sym-476452"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisEnd

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.cpp, строка 33 · function

```
void UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisEnd()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-476453"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.cpp, строка 38 · function

```
bool UE::MessagingInsights::FUdpMessagingAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 38–87

```
40 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FUdpMessagingAnalyzer"))
42 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
44 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = Context.EventData;
45 Выбор ветви — switch (RouteId)
47   Ветка RouteId_DiscoveredNode
49     Объявляет — FNodeDiscoveredEvent Event = FNodeDiscoveredEvent::FromEventData(EventData);
50     Вызывает Provider.AddNodeDiscoveredEvent(Context.EventTime.AsSeconds(Event.Cycle), MoveTemp(Event))
51     Выходит из ближайшего цикла или switch — break;
53   Ветка RouteId_MessageSummary
55     Объявляет — FMessageSummary Summary = FMessageSummary::FromEventData(EventData);
56     Вызывает Provider.AddMessageSummary(Summary.SenderShortId, Summary.RecipientShortId, Summary.MessageId, MoveTemp(Summary))
57     Выходит из ближайшего цикла или switch — break;
59   Ветка RouteId_MessageTypeInfo
61     Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session);
62     Если (DefinitionProvider)
64       Объявляет — const uint16 SenderShortId = EventData.GetValue<uint16>("SenderShortId");
65       Объявляет — const uint16 RecipientShortId = EventData.GetValue<uint16>("RecipientShortId");
66       Объявляет — const uint32 MessageId = EventData.GetValue<uint32>("MessageId");
67       Объявляет — const UE::Trace::FEventRef32 PackageNameRef = EventData.GetReferenceValue<uint32>("Package");
68       Объявляет — const UE::Trace::FEventRef32 AssetNameRef = EventData.GetReferenceValue<uint32>("Asset");
69       Объявляет — const TraceServices::FStringDefinition* PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(PackageNameRef);
70       Объявляет — const TraceServices::FStringDefinition* AssetName = DefinitionProvider->Get<TraceServices::FStringDefinition>(AssetNameRef);
71       Если (PackageName && AssetName)
73         Вызывает Provider.AddMessageTypeInfo(SenderShortId, RecipientShortId, MessageId, PackageName->Display, AssetName->Display)
76     Выходит из ближайшего цикла или switch — break;
78   Ветка RouteId_MessageLifecycle
80     Объявляет — FMessageLifecycleEvent Event = FMessageLifecycleEvent::FromEventData(EventData);
81     Вызывает Provider.AddMessageEvent(Context.EventTime.AsSeconds(Event.Cycle), MoveTemp(Event))
82     Выходит из ближайшего цикла или switch — break;
86 Возвращает true
```

<a id="sym-476454"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::FUdpMessagingAnalyzer

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.h, строка 23 · prototype

```
UE::MessagingInsights::FUdpMessagingAnalyzer::FUdpMessagingAnalyzer(TraceServices::IAnalysisSession & InSession,FUdpMessagingProvider & InProvider)
```

[Разбор связанной реализации](symbols-0477.md#sym-476450)

<a id="sym-476455"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisBegin

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.h, строка 26 · prototype

```
void UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0477.md#sym-476451)

Комментарий исходника

```
~ Begin IAnalyzer interface
```

<a id="sym-476456"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisEnd

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.h, строка 27 · prototype

```
void UE::MessagingInsights::FUdpMessagingAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0477.md#sym-476452)

<a id="sym-476457"></a>

## UE::MessagingInsights::FUdpMessagingAnalyzer::OnEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceAnalyzer.h, строка 28 · prototype

```
bool UE::MessagingInsights::FUdpMessagingAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0477.md#sym-476453)

<a id="sym-476458"></a>

## UE::MessagingInsights::FUdpMessagingTraceModule::GetModuleInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceModule.cpp, строка 12 · function

```
void UE::MessagingInsights::FUdpMessagingTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 12–16

```
14 Записывает в OutModuleInfo.Name значение ModuleName
15 Записывает в OutModuleInfo.DisplayName значение TEXT("UdpMessaging")
```

<a id="sym-476459"></a>

## UE::MessagingInsights::FUdpMessagingTraceModule::OnAnalysisBegin

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceModule.cpp, строка 18 · function

```
void UE::MessagingInsights::FUdpMessagingTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 18–23

```
20 Объявляет — TSharedRef<FUdpMessagingProvider> Provider = MakeShared<FUdpMessagingProvider>(InSession);
21 Вызывает InSession.AddProvider(FUdpMessagingProvider::ProviderName, Provider)
22 Вызывает InSession.AddAnalyzer(new FUdpMessagingAnalyzer(InSession, *Provider))
```

<a id="sym-476460"></a>

## UE::MessagingInsights::FUdpMessagingTraceModule::GetModuleInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceModule.h, строка 17 · prototype

```
void UE::MessagingInsights::FUdpMessagingTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476458)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-476461"></a>

## UE::MessagingInsights::FUdpMessagingTraceModule::OnAnalysisBegin

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceModule.h, строка 18 · prototype

```
void UE::MessagingInsights::FUdpMessagingTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0477.md#sym-476459)

<a id="sym-476462"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FUdpMessagingProvider

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 16 · function

```
UE::MessagingInsights::FUdpMessagingProvider::FUdpMessagingProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 16–20

```
17 Инициализирует — : Session(InSession) , NodeDiscoveredTimeline(Session.GetLinearAllocator())
19 Пустое тело функции.
```

<a id="sym-476463"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddNodeDiscoveredEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 23 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::AddNodeDiscoveredEvent(double InEventTimeSeconds,FNodeDiscoveredEvent && InEvent)
```

AST с фрагментами · строки 23–45

```
25 Вызывает Session.WriteAccessCheck()
27 Объявляет — const bool bIsLocalNode = InEvent.IsLocalNode();
28 Объявляет — const uint16 ShortId = InEvent.ShortId;
29 Объявляет — const uint64 EventIdx = NodeDiscoveredTimeline.EmplaceEvent(InEventTimeSeconds, MoveTemp(InEvent));
31 Если (ensure(!NodeShortIdToDiscoveredEvent.Contains(ShortId)))
33   Вызывает NodeShortIdToDiscoveredEvent.Add(ShortId, EventIdx)
35   Объявляет — const FNodeDiscoveredEvent& Event = NodeDiscoveredTimeline.GetEvent(EventIdx);
36   Если (bIsLocalNode)
38     Вызывает LocalNodeShortIds.Add(ShortId)
39     Вызывает LocalNodes.Add(ShortId, { .SendTimeline{ .MessageTimeline = FMessageTimeline(Session.GetLinearAllocator()) }, .ReceiveTimeline{ .MessageTimeline = FMessageTimeline(Session.GetLinearAllocator()) }, })
```

<a id="sym-476464"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetNodeByShortId

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 48 · function

```
const FNodeDiscoveredEvent * UE::MessagingInsights::FUdpMessagingProvider::GetNodeByShortId(uint16 InShortId) const
```

AST · строки 48–58

```
50 Вызывает Session.ReadAccessCheck()
52 Если (const uint64* DiscoveredEvent = NodeShortIdToDiscoveredEvent.Find(InShortId))
54   Возвращает &NodeDiscoveredTimeline.GetEvent(*DiscoveredEvent)
57 Возвращает nullptr
```

<a id="sym-476465"></a>

## UE::MessagingInsights::Private::IsInitialEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 63 · function

```
bool UE::MessagingInsights::Private::IsInitialEvent(UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent InEvent)
```

AST · строки 63–73

```
65 Выбор ветви — switch (InEvent)
67   Ветка UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::EnqueueOutbound
68   Ветка UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::FirstSegmentEnqueueInbound
69     Возвращает true
70   Ветка default
71     Возвращает false
```

<a id="sym-476466"></a>

## UE::MessagingInsights::Private::IsTerminalEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 75 · function

```
bool UE::MessagingInsights::Private::IsTerminalEvent(UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent InEvent)
```

AST · строки 75–86

```
77 Выбор ветви — switch (InEvent)
79   Ветка UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Complete
80   Ветка UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Delivered
81   Ветка UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded
82     Возвращает true
83   Ветка default
84     Возвращает false
```

<a id="sym-476467"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 90 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageEvent(double InEventTimeSeconds,FMessageLifecycleEvent && InEvent)
```

AST · строки 90–108

```
92 Вызывает Session.WriteAccessCheck()
94 Вызывает check(InEvent.Details.IsType<FMessageLifecycleEvent::FInnerEvent>())
96 Если (FLocalNode* LocalSender = LocalNodes.Find(InEvent.SenderShortId))
98   Вызывает LocalSender->SendTimeline.AddMessageEvent(InEventTimeSeconds, MoveTemp(InEvent))
100 Иначе
100   Если (FLocalNode* LocalReceiver = LocalNodes.Find(InEvent.RecipientShortId))
102     Вызывает LocalReceiver->ReceiveTimeline.AddMessageEvent(InEventTimeSeconds, MoveTemp(InEvent))
104   Иначе
106     Вызывает ensure(false)
```

<a id="sym-476468"></a>

## UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 111 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages(uint16 InLocalNodeShortId,EMessageDirection InDirection,double InIntervalStart,double InIntervalEnd,TraceServices::ITimeline<FMessageLifecycleEvent>::EventRangeCallback InCallback) const
```

AST · строки 111–164

```
117 Вызывает Session.ReadAccessCheck()
119 Объявляет — const FLocalNode* LocalNode = LocalNodes.Find(InLocalNodeShortId);
120 Если (!LocalNode)
122   Завершает вызов без значения
125 Объявляет — const FLocalNodeTimeline& LocalTimeline = (InDirection == EMessageDirection::Send) ? LocalNode->SendTimeline : LocalNode->ReceiveTimeline;
128 Объявляет — TArray<FEventTiming> SortedEventTimings;
129 Объявляет — int32 NextUnassignedLane = LocalTimeline.LaneFreeTimes.Num() * 2;
130 Перебор — for (const TPair<FMessageKey, TArray<FEventTiming>>& OutstandingMessage : LocalTimeline.OutstandingMessageEvents)
132   Записывает в SortedEventTimings значение OutstandingMessage.Value
133   Вызывает SortedEventTimings.StableSort([](const FEventTiming& Lhs, const FEventTiming& Rhs) { return Lhs.Value.Cycle < Rhs.Value.Cycle; })
135   Объявляет — const double MessageStartTime = SortedEventTimings[0].Key;
136   Если (MessageStartTime >= InIntervalEnd)
138     Переходит к следующей итерации — continue;
141   Объявляет — const int32 OuterLaneDepth = NextUnassignedLane;
142   Обновляет NextUnassignedLane операцией += с 2
144   Объявляет — FMessageLifecycleEvent TempEvent(SortedEventTimings[0].Value);
145   Записывает в TempEvent.LaneDepth значение OuterLaneDepth
146   Вызывает TempEvent.Details.Set<FMessageLifecycleEvent::FOuterEvent>({ SortedEventTimings.Last().Value.Details.Get<FMessageLifecycleEvent::FInnerEvent>().EventType })
149   Вызывает InCallback(MessageStartTime, std::numeric_limits<double>::infinity(), 0, TempEvent)
151   Цикл — for (int32 EventIdx = 0; EventIdx < SortedEventTimings.Num(); ++EventIdx)
153     Объявляет — const FEventTiming& EventTiming = SortedEventTimings[EventIdx];
154     Объявляет — const double StartTime = EventTiming.Key;
155     Объявляет — const double EndTime = (EventIdx + 1) < SortedEventTimings.Num() ? SortedEventTimings[EventIdx + 1].Key : std::numeric_limits<double>::infinity();
159     Записывает в TempEvent значение EventTiming.Value
160     Записывает в TempEvent.LaneDepth значение OuterLaneDepth + 1
161     Вызывает InCallback(StartTime, EndTime, 0, TempEvent)
```

<a id="sym-476469"></a>

## UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages::__anon9e1fa2540102

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 133 · function

```
UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages::__anon9e1fa2540102(const FEventTiming& Lhs, const FEventTiming& Rhs)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Возвращает Lhs.Value.Cycle < Rhs.Value.Cycle
```

<a id="sym-476470"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 167 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent(double InEventTimeSeconds,FMessageLifecycleEvent && InEvent)
```

Границы Ctags · строки 167–215

```
169 Объявляет — const UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent EventType = InEvent.Details.Get<FMessageLifecycleEvent::FInnerEvent>().EventType;
172 Объявляет — const bool bIsTerminalEvent = Private::IsTerminalEvent(EventType);
173 Объявляет — const FMessageKey MessageKey = InEvent.GetMessageKey();
174 Объявляет — TArray<FEventTiming>& EventTimings = OutstandingMessageEvents.FindOrAdd(MessageKey);
175 Вызывает EventTimings.Emplace(InEventTimeSeconds, MoveTemp(InEvent))
181 Если (bIsTerminalEvent)
183   Вызывает EventTimings.StableSort([](const FEventTiming& Lhs, const FEventTiming& Rhs) { return Lhs.Value.Cycle < Rhs.Value.Cycle; })
185   Объявляет — const double StartTime = EventTimings[0].Key;
186   Объявляет — const double EndTime = EventTimings.Last().Key;
187   Объявляет — const int32 OuterLaneDepth = AllocLaneDepth(StartTime, EndTime);
190   Объявляет — FMessageLifecycleEvent OuterEvent(EventTimings[0].Value);
191   Вызывает OuterEvent.Details.Set<FMessageLifecycleEvent::FOuterEvent>({EventType})
192   Записывает в OuterEvent.LaneDepth значение OuterLaneDepth
194   Объявляет — const uint64 OuterEventIdx = MessageTimeline.EmplaceBeginEvent(StartTime, MoveTemp(OuterEvent));
195   Объявляет — TOptional<uint64> PrevEventIdx;
197   Перебор — for (FEventTiming& EventTiming : EventTimings)
199     Если (PrevEventIdx.IsSet())
201       Вызывает MessageTimeline.EndEvent(PrevEventIdx.GetValue(), EventTiming.Key)
204     Если (!Private::IsTerminalEvent(EventTiming.Value.Details.Get<FMessageLifecycleEvent::FInnerEvent>().EventType))
206       Записывает в EventTiming.Value.LaneDepth значение OuterLaneDepth + 1
207       Записывает в PrevEventIdx значение MessageTimeline.EmplaceBeginEvent(EventTiming.Key, MoveTemp(EventTiming.Value))
211   Вызывает MessageTimeline.EndEvent(OuterEventIdx, EndTime)
213   Вызывает OutstandingMessageEvents.Remove(MessageKey)
```

<a id="sym-476471"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent::__anon9e1fa2540202

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 183 · function

```
UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent::__anon9e1fa2540202(const FEventTiming& Lhs, const FEventTiming& Rhs)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает Lhs.Value.Cycle < Rhs.Value.Cycle
```

<a id="sym-476472"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 218 · function

```
int32 UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth(double InStartTime,double InEndTime)
```

Границы Ctags · строки 218–231

```
220 Объявляет — int32 LaneIdx = LaneFreeTimes.IndexOfByPredicate([InStartTime](double Elem) { return Elem < InStartTime; });
221 Если (LaneIdx == INDEX_NONE)
223   Записывает в LaneIdx значение LaneFreeTimes.Add(InEndTime)
225 Иначе
227   Записывает в LaneFreeTimes[LaneIdx] значение InEndTime
230 Возвращает LaneIdx * 2
```

<a id="sym-476473"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth::__anon9e1fa2540302

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 220 · function

```
UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth::__anon9e1fa2540302(double Elem)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [InStartTime]
220 Возвращает Elem < InStartTime
```

<a id="sym-476474"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageSummary

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 234 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageSummary(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId,FMessageSummary && InMessageSummary)
```

AST · строки 234–242

```
236 Вызывает Session.WriteAccessCheck()
237 Объявляет — const FMessageKey MessageKey = MakeMessageKey(InSenderShortId, InRecipientShortId, InMessageId);
238 Если (ensure(!MessageKeyToSummary.Contains(MessageKey)))
240   Вызывает MessageKeyToSummary.Emplace(MessageKey, MoveTemp(InMessageSummary))
```

<a id="sym-476475"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetMessageSummary

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 245 · function

```
const FMessageSummary * UE::MessagingInsights::FUdpMessagingProvider::GetMessageSummary(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId) const
```

AST · строки 245–250

```
247 Вызывает Session.ReadAccessCheck()
248 Объявляет — const FMessageKey MessageKey = MakeMessageKey(InSenderShortId, InRecipientShortId, InMessageId);
249 Возвращает MessageKeyToSummary.Find(MessageKey)
```

<a id="sym-476476"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageTypeInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 253 · function

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageTypeInfo(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId,const TCHAR * InPackage,const TCHAR * InAsset)
```

AST · строки 253–261

```
255 Вызывает Session.WriteAccessCheck()
256 Объявляет — const FMessageKey MessageKey = MakeMessageKey(InSenderShortId, InRecipientShortId, InMessageId);
257 Если (ensure(!MessageKeyToTypeInfo.Contains(MessageKey)))
259   Вызывает MessageKeyToTypeInfo.Add(MessageKey, { InPackage, InAsset })
```

<a id="sym-476477"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetMessageTypeInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 264 · function

```
TPair<const TCHAR *,const TCHAR * > UE::MessagingInsights::FUdpMessagingProvider::GetMessageTypeInfo(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId) const
```

AST · строки 264–274

```
266 Вызывает Session.ReadAccessCheck()
267 Объявляет — const FMessageKey MessageKey = MakeMessageKey(SenderShortId, RecipientShortId, MessageId);
268 Если (const TPair<const TCHAR*, const TCHAR*>* TypeInfo = MessageKeyToTypeInfo.Find(MessageKey))
270   Возвращает *TypeInfo
273 Возвращает { nullptr, nullptr }
```

<a id="sym-476478"></a>

## UE::MessagingInsights::FNodeDiscoveredEvent::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 277 · function

```
FNodeDiscoveredEvent UE::MessagingInsights::FNodeDiscoveredEvent::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 277–300

```
279 Возвращает { .Cycle = EventData.GetValue<uint64>("Cycle"), .ShortId = EventData.GetValue<uint16>("ShortId"), .DiscoveredByShortId = EventData.GetValue<uint16>("DiscoveredByShortId"), .Id = FGuid{ EventData.GetValue<uint32>("IdA"), EventData.GetValue<uint32>("IdB"), EventData.GetValue<uint32>("IdC"), EventData.GetValue<uint32>("IdD"), }, .Endpoint = { FIPv4Address( EventData.GetValue<uint8>("IpAddrA"), EventData.GetValue<uint8>("IpAddrB"), EventData.GetValue<uint8>("IpAddrC"), EventData.GetValue<uint8>("IpAddrD") ), EventData.GetValue<uint16>("Port") }, .ProtocolVersion = EventData.GetValue<uint8>("ProtocolVersion"), }
```

<a id="sym-476479"></a>

## UE::MessagingInsights::FMessageSummary::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 302 · function

```
FMessageSummary UE::MessagingInsights::FMessageSummary::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 302–311

```
304 Возвращает { .SenderShortId = EventData.GetValue<uint16>("SenderShortId"), .RecipientShortId = EventData.GetValue<uint16>("RecipientShortId"), .MessageId = EventData.GetValue<uint32>("MessageId"), .Size = EventData.GetValue<uint64>("Size"), .NumSegments = EventData.GetValue<uint32>("NumSegments"), }
```

<a id="sym-476480"></a>

## UE::MessagingInsights::FMessageLifecycleEvent::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.cpp, строка 314 · function

```
FMessageLifecycleEvent UE::MessagingInsights::FMessageLifecycleEvent::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 314–326

```
316 Возвращает { .Cycle = EventData.GetValue<uint64>("Cycle"), .SenderShortId = EventData.GetValue<uint16>("SenderShortId"), .RecipientShortId = EventData.GetValue<uint16>("RecipientShortId"), .MessageId = EventData.GetValue<uint32>("MessageId"), .Details = TVariant<FOuterEvent, FInnerEvent>(TInPlaceType<FInnerEvent>(), static_cast<EUdpMessageLifecycleEvent>( EventData.GetValue<std::underlying_type_t<EUdpMessageLifecycleEvent>>("LifecycleEvent")) ), }
```

<a id="sym-476481"></a>

## UE::MessagingInsights::MakeMessageKey

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 21 · function

```
FMessageKey UE::MessagingInsights::MakeMessageKey(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId)
```

AST · строки 21–27

```
23 Возвращает uint64(SenderShortId) << 48 | uint64(RecipientShortId) << 32 | MessageId
```

<a id="sym-476482"></a>

## UE::MessagingInsights::FNodeDiscoveredEvent::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 38 · prototype

```
FNodeDiscoveredEvent UE::MessagingInsights::FNodeDiscoveredEvent::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0477.md#sym-476478)

<a id="sym-476483"></a>

## UE::MessagingInsights::FNodeDiscoveredEvent::IsLocalNode

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 40 · function

```
bool UE::MessagingInsights::FNodeDiscoveredEvent::IsLocalNode() const
```

Результат определяет оператор == для левого операнда DiscoveredByShortId и правого операнда 0.

AST · строки 40–43

```
42 Возвращает DiscoveredByShortId == 0
```

<a id="sym-476484"></a>

## UE::MessagingInsights::FMessageSummary::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 54 · prototype

```
FMessageSummary UE::MessagingInsights::FMessageSummary::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0477.md#sym-476479)

<a id="sym-476485"></a>

## UE::MessagingInsights::FMessageLifecycleEvent::FromEventData

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 79 · prototype

```
FMessageLifecycleEvent UE::MessagingInsights::FMessageLifecycleEvent::FromEventData(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0477.md#sym-476480)

<a id="sym-476486"></a>

## UE::MessagingInsights::FMessageLifecycleEvent::GetMessageKey

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 81 · function

```
FMessageKey UE::MessagingInsights::FMessageLifecycleEvent::GetMessageKey() const
```

Возвращает результат MakeMessageKey с аргументами SenderShortId, RecipientShortId, MessageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает MakeMessageKey(SenderShortId, RecipientShortId, MessageId)
```

<a id="sym-476487"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FUdpMessagingProvider

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 102 · prototype

```
UE::MessagingInsights::FUdpMessagingProvider::FUdpMessagingProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0477.md#sym-476462)

<a id="sym-476488"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetNodeDiscoveredTimeline

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 105 · function

```
const FNodeDiscoveredTimeline & UE::MessagingInsights::FUdpMessagingProvider::GetNodeDiscoveredTimeline() const
```

Границы Ctags · строки 105–109

```
107 Вызывает Session.ReadAccessCheck()
108 Возвращает NodeDiscoveredTimeline
```

<a id="sym-476489"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddNodeDiscoveredEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 110 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::AddNodeDiscoveredEvent(double InEventTimeSeconds,FNodeDiscoveredEvent && InEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476463)

<a id="sym-476490"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetMessageTimeline

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 113 · function

```
const FMessageTimeline * UE::MessagingInsights::FUdpMessagingProvider::GetMessageTimeline(uint16 InLocalNodeShortId,EMessageDirection InDirection) const
```

AST · строки 113–127

```
115 Вызывает Session.ReadAccessCheck()
116 Если (const FLocalNode* LocalNode = LocalNodes.Find(InLocalNodeShortId); ensure(LocalNode))
118   Выбор ветви — switch (InDirection)
120     Ветка EMessageDirection::Send
120       Возвращает &LocalNode->SendTimeline.MessageTimeline
121     Ветка EMessageDirection::Receive
121       Возвращает &LocalNode->ReceiveTimeline.MessageTimeline
122     Ветка default
122       Вызывает checkNoEntry()
126 Возвращает nullptr
```

<a id="sym-476491"></a>

## UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 129 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::EnumerateOutstandingMessages(uint16 InLocalNodeShortId,EMessageDirection InDirection,double InIntervalStart,double InIntervalEnd,TraceServices::ITimeline<FMessageLifecycleEvent>::EventRangeCallback InCallback) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476468)

<a id="sym-476492"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetNumLocalNodes

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 135 · function

```
uint32 UE::MessagingInsights::FUdpMessagingProvider::GetNumLocalNodes() const
```

AST · строки 135–139

```
137 Вызывает Session.ReadAccessCheck()
138 Возвращает LocalNodeShortIds.Num()
```

<a id="sym-476493"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetLocalNodeShortId

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 141 · function

```
uint16 UE::MessagingInsights::FUdpMessagingProvider::GetLocalNodeShortId(uint32 InLocalNodeIdx) const
```

AST · строки 141–146

```
143 Вызывает Session.ReadAccessCheck()
144 Вызывает check(InLocalNodeIdx < (uint32)LocalNodeShortIds.Num())
145 Возвращает LocalNodeShortIds[InLocalNodeIdx]
```

<a id="sym-476494"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetNodeByShortId

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 148 · prototype

```
const FNodeDiscoveredEvent * UE::MessagingInsights::FUdpMessagingProvider::GetNodeByShortId(uint16 InShortId) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476464)

<a id="sym-476495"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 150 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageEvent(double InEventTimeSeconds,FMessageLifecycleEvent && InEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476467)

<a id="sym-476496"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageSummary

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 152 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageSummary(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId,FMessageSummary && InMessageSummary)
```

[Разбор связанной реализации](symbols-0477.md#sym-476474)

<a id="sym-476497"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetMessageSummary

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 153 · prototype

```
const FMessageSummary * UE::MessagingInsights::FUdpMessagingProvider::GetMessageSummary(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476475)

<a id="sym-476498"></a>

## UE::MessagingInsights::FUdpMessagingProvider::AddMessageTypeInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 155 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::AddMessageTypeInfo(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId,const TCHAR * InPackage,const TCHAR * InAsset)
```

[Разбор связанной реализации](symbols-0477.md#sym-476476)

<a id="sym-476499"></a>

## UE::MessagingInsights::FUdpMessagingProvider::GetMessageTypeInfo

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 156 · prototype

```
TPair<const TCHAR *,const TCHAR * > UE::MessagingInsights::FUdpMessagingProvider::GetMessageTypeInfo(uint16 InSenderShortId,uint16 InRecipientShortId,uint32 InMessageId) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476477)

<a id="sym-476500"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 174 · prototype

```
void UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AddMessageEvent(double InEventTimeSeconds,FMessageLifecycleEvent && InEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476470)

<a id="sym-476501"></a>

## UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth

Plugins/Messaging/MessagingInsights/Source/UdpMessagingInsights/Private/UdpMessagingTraceProvider.h, строка 175 · prototype

```
int32 UE::MessagingInsights::FUdpMessagingProvider::FLocalNodeTimeline::AllocLaneDepth(double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476472)

<a id="sym-476502"></a>

## UTcpMessagingSettings::IsTransportEnabled

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 17 · prototype

```
bool UTcpMessagingSettings::IsTransportEnabled() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476523)

Комментарий исходника

```
Returns true if our transport is enabled
```

<a id="sym-476503"></a>

## UTcpMessagingSettings::GetListenEndpoint

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 20 · prototype

```
FString UTcpMessagingSettings::GetListenEndpoint() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476524)

Комментарий исходника

```
Gets the listen endpoint
```

<a id="sym-476504"></a>

## UTcpMessagingSettings::GetConnectToEndpoints

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 23 · prototype

```
void UTcpMessagingSettings::GetConnectToEndpoints(TArray<FString> & Endpoints) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476525)

Комментарий исходника

```
Returns array of connect endpoints
```

<a id="sym-476505"></a>

## UTcpMessagingSettings::GetConnectionRetryDelay

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 26 · prototype

```
int32 UTcpMessagingSettings::GetConnectionRetryDelay() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476526)

Комментарий исходника

```
Returns reconnection delay
```

<a id="sym-476506"></a>

## UTcpMessagingSettings::GetConnectionRetryPeriod

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 29 · prototype

```
int32 UTcpMessagingSettings::GetConnectionRetryPeriod() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476527)

Комментарий исходника

```
Returns reconnection period
```

<a id="sym-476507"></a>

## UTcpMessagingSettings::ShouldStopServiceWhenAppDeactivates

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Settings/TcpMessagingSettings.h, строка 32 · prototype

```
bool UTcpMessagingSettings::ShouldStopServiceWhenAppDeactivates() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476528)

Комментарий исходника

```
Returns whether to stop the transport service when the application deactivates
```

<a id="sym-476508"></a>

## DEFINE_LOG_CATEGORY

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogTcpMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-476509"></a>

## FTcpMessagingModule::Exec_Runtime

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 35 · function

```
bool FTcpMessagingModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 35–84

```
37 Если (!FParse::Command(&Cmd, TEXT("TCPMESSAGING")))
39   Возвращает false
42 Если (FParse::Command(&Cmd, TEXT("STATUS")))
45   Вызывает Ar.Logf(TEXT("Protocol Version: %d"), (int32)ETcpMessagingVersion::LatestVersion)
48   Если (MessageBridge.IsValid())
50     Если (MessageBridge->IsEnabled())
52       Вызывает Ar.Log(TEXT("Message Bridge: Initialized and enabled"))
54     Иначе
56       Вызывает Ar.Log(TEXT("Message Bridge: Initialized, but disabled"))
59   Иначе
61     Вызывает Ar.Log(TEXT("Message Bridge: Not initialized."))
64 Иначе
64   Если (FParse::Command(&Cmd, TEXT("RESTART")))
66     Вызывает RestartServices()
68   Иначе
68     Если (FParse::Command(&Cmd, TEXT("SHUTDOWN")))
70       Вызывает ShutdownBridge()
72     Иначе
75       Вызывает Ar.Log(TEXT("Usage: TCPMESSAGING <Command>"))
76       Вызывает Ar.Log(TEXT(""))
77       Вызывает Ar.Log(TEXT("Command"))
78       Вызывает Ar.Log(TEXT("    RESTART = Restarts the message bridge, if enabled"))
79       Вызывает Ar.Log(TEXT("    SHUTDOWN = Shut down the message bridge, if running"))
80       Вызывает Ar.Log(TEXT("    STATUS = Displays the status of the TCP message transport"))
83 Возвращает true
```

<a id="sym-476510"></a>

## FTcpMessagingModule::StartupModule

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 90 · function

```
void FTcpMessagingModule::StartupModule()
```

AST · строки 90–133

```
92 Если (!SupportsNetworkedTransport())
94   Завершает вызов без значения
98 Если (FModuleManager::Get().LoadModule(TEXT("Networking")) == nullptr)
100   Вызывает UE_LOGF(LogTcpMessaging, Error, "The required module 'Networking' failed to load. Plug-in 'Tcp Messaging' cannot be used.")
102   Завершает вызов без значения
105 Ветка препроцессора — #if WITH_EDITOR
107   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
109   Если (SettingsModule != nullptr)
111     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "TcpMessaging", LOCTEXT("TcpMessagingSettingsName", "TCP Messaging"), LOCTEXT("TcpMessagingSettingsDescription", "Configure the TCP Messaging plug-in."), GetMutableDefault<UTcpMessagingSettings>() );
117     Если (SettingsSection.IsValid())
119       Вызывает SettingsSection->OnModified().BindRaw(this, &FTcpMessagingModule::HandleSettingsSaved)
125 Объявляет — const UTcpMessagingSettings* Settings = GetDefault<UTcpMessagingSettings>();
126 Если (Settings->ShouldStopServiceWhenAppDeactivates())
128   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FTcpMessagingModule::HandleApplicationHasReactivated)
129   Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddRaw(this, &FTcpMessagingModule::HandleApplicationWillDeactivate)
132 Вызывает RestartServices()
```

<a id="sym-476511"></a>

## FTcpMessagingModule::ShutdownModule

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 135 · function

```
void FTcpMessagingModule::ShutdownModule()
```

AST · строки 135–153

```
138 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
139 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
141 Ветка препроцессора — #if WITH_EDITOR
143   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
145   Если (SettingsModule != nullptr)
147     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "TcpMessaging")
152 Вызывает ShutdownBridge()
```

<a id="sym-476512"></a>

## FTcpMessagingModule::SupportsDynamicReloading

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 155 · function

```
bool FTcpMessagingModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–158

```
157 Возвращает true
```

<a id="sym-476513"></a>

## FTcpMessagingModule::AddOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 160 · function

```
void FTcpMessagingModule::AddOutgoingConnection(const FString & EndpointString)
```

AST · строки 160–171

```
162 Объявляет — FIPv4Endpoint Endpoint;
163 Если (FIPv4Endpoint::Parse(EndpointString, Endpoint))
165   Объявляет — auto Transport = MessageTransportPtr.Pin();
166   Если (Transport.IsValid())
168     Вызывает Transport->AddOutgoingConnection(Endpoint)
```

<a id="sym-476514"></a>

## FTcpMessagingModule::RemoveOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 173 · function

```
void FTcpMessagingModule::RemoveOutgoingConnection(const FString & EndpointString)
```

AST · строки 173–184

```
175 Объявляет — FIPv4Endpoint Endpoint;
176 Если (FIPv4Endpoint::Parse(EndpointString, Endpoint))
178   Объявляет — auto Transport = MessageTransportPtr.Pin();
179   Если (Transport.IsValid())
181     Вызывает Transport->RemoveOutgoingConnection(Endpoint)
```

<a id="sym-476515"></a>

## FTcpMessagingModule::InitializeBridge

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 189 · function

```
void FTcpMessagingModule::InitializeBridge()
```

AST · строки 189–246

```
191 Вызывает ShutdownBridge()
193 Объявляет — const UTcpMessagingSettings* Settings = GetDefault<UTcpMessagingSettings>();
194 Объявляет — bool ResaveSettings = false;
196 Объявляет — FIPv4Endpoint ListenEndpoint;
197 Объявляет — TArray<FIPv4Endpoint> ConnectToEndpoints;
199 Объявляет — FString ListenEndpointString = Settings->GetListenEndpoint();
201 Если (!FIPv4Endpoint::Parse(ListenEndpointString, ListenEndpoint))
203   Если (!ListenEndpointString.IsEmpty())
205     Вызывает UE_LOGF(LogTcpMessaging, Warning, "Invalid setting for ListenEndpoint '%ls', listening disabled", *ListenEndpointString)
208   Записывает в ListenEndpoint значение FIPv4Endpoint::Any
211 Объявляет — TArray<FString> ConnectToEndpointStrings;
212 Вызывает Settings->GetConnectToEndpoints(ConnectToEndpointStrings)
214 Перебор — for (FString& ConnectToEndpointString : ConnectToEndpointStrings)
216   Объявляет — FIPv4Endpoint ConnectToEndpoint;
217   Если (FIPv4Endpoint::Parse(ConnectToEndpointString, ConnectToEndpoint) || FIPv4Endpoint::FromHostAndPort(ConnectToEndpointString, ConnectToEndpoint))
219     Вызывает ConnectToEndpoints.Add(ConnectToEndpoint)
221   Иначе
223     Вызывает UE_LOGF(LogTcpMessaging, Warning, "Invalid entry for ConnectToEndpoint '%ls', ignoring", *ConnectToEndpointString)
227 Объявляет — FString Status(TEXT("Initializing TcpMessaging bridge"));
228 Если (ConnectToEndpoints.Num())
230   Обновляет Status операцией += с FString::Printf(TEXT(" for %d outgoing connections"), ConnectToEndpoints.Num())
232 Если (ListenEndpoint != FIPv4Endpoint::Any)
234   Обновляет Status операцией += с TEXT(", listening on ")
235   Обновляет Status операцией += с ListenEndpoint.ToText().ToString()
238 Вызывает UE_LOGF(LogTcpMessaging, Log, "%ls", *Status)
240 Объявляет — TSharedRef<FTcpMessageTransport, ESPMode::ThreadSafe> Transport = MakeShareable(new FTcpMessageTransport(ListenEndpoint, ConnectToEndpoints, Settings->GetConnectionRetryDelay(), Settings->GetConnectionRetryPeriod()));
243 Записывает в MessageTransportPtr значение Transport
245 Записывает в MessageBridge значение FMessageBridgeBuilder().UsingTransport(Transport)
```

<a id="sym-476516"></a>

## FTcpMessagingModule::RestartServices

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 249 · function

```
void FTcpMessagingModule::RestartServices()
```

AST · строки 249–261

```
251 Объявляет — const UTcpMessagingSettings* Settings = GetDefault<UTcpMessagingSettings>();
253 Если (Settings->IsTransportEnabled())
255   Вызывает InitializeBridge()
257 Иначе
259   Вызывает ShutdownBridge()
```

<a id="sym-476517"></a>

## FTcpMessagingModule::SupportsNetworkedTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 268 · function

```
bool FTcpMessagingModule::SupportsNetworkedTransport() const
```

AST · строки 268–294

```
270 Ветка препроцессора — #if UE_BUILD_SHIPPING && !(defined(ALLOW_TCP_MESSAGING_SHIPPING) && ALLOW_TCP_MESSAGING_SHIPPING)
271   Возвращает false
272   Ветка препроцессора — #else
274     Если (!FPlatformMisc::SupportsMessaging())
276       Возвращает false
280     Если (!FPlatformProcess::SupportsMultithreading())
282       Возвращает false
286     Если (!FApp::IsGame() && !IsRunningCommandlet())
288       Возвращает true
292     Возвращает FParse::Param(FCommandLine::Get(), TEXT("Messaging"))
```

<a id="sym-476518"></a>

## FTcpMessagingModule::ShutdownBridge

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 297 · function

```
void FTcpMessagingModule::ShutdownBridge()
```

AST · строки 297–305

```
299 Если (MessageBridge.IsValid())
301   Вызывает MessageBridge->Disable()
302   Вызывает FPlatformProcess::Sleep(0.1f)
303   Вызывает MessageBridge.Reset()
```

<a id="sym-476519"></a>

## FTcpMessagingModule::HandleApplicationHasReactivated

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 310 · function

```
void FTcpMessagingModule::HandleApplicationHasReactivated()
```

Передаёт управление RestartServices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает RestartServices()
```

<a id="sym-476520"></a>

## FTcpMessagingModule::HandleApplicationWillDeactivate

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 316 · function

```
void FTcpMessagingModule::HandleApplicationWillDeactivate()
```

Передаёт управление ShutdownBridge без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает ShutdownBridge()
```

<a id="sym-476521"></a>

## FTcpMessagingModule::HandleSettingsSaved

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 322 · function

```
bool FTcpMessagingModule::HandleSettingsSaved()
```

AST · строки 322–327

```
324 Вызывает RestartServices()
326 Возвращает true
```

<a id="sym-476522"></a>

## IMPLEMENT_MODULE

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 338 · prototype

```
IMPLEMENT_MODULE(FTcpMessagingModule,TcpMessaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-476523"></a>

## UTcpMessagingSettings::IsTransportEnabled

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 340 · function

```
bool UTcpMessagingSettings::IsTransportEnabled() const
```

AST · строки 340–353

```
342 Если (EnableTransport)
344   Возвращает true
347 Если (FParse::Param(FCommandLine::Get(), TEXT("TcpMessagingListen=")) || FParse::Param(FCommandLine::Get(), TEXT("TcpMessagingConnect=")))
349   Возвращает true
352 Возвращает false
```

<a id="sym-476524"></a>

## UTcpMessagingSettings::GetListenEndpoint

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 355 · function

```
FString UTcpMessagingSettings::GetListenEndpoint() const
```

AST · строки 355–363

```
357 Объявляет — FString HostString = ListenEndpoint;
360 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TcpMessagingListen="), HostString)
362 Возвращает HostString
```

<a id="sym-476525"></a>

## UTcpMessagingSettings::GetConnectToEndpoints

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 365 · function

```
void UTcpMessagingSettings::GetConnectToEndpoints(TArray<FString> & Endpoints) const
```

AST · строки 365–377

```
367 Перебор — for (const FString& ConnectEndpoint : ConnectToEndpoints)
369   Вызывает Endpoints.Add(ConnectEndpoint)
372 Объявляет — FString ConnectString;
373 Если (FParse::Value(FCommandLine::Get(), TEXT("TcpMessagingConnect="), ConnectString, /* bShouldStopOnSeparator */ false))
375   Вызывает ConnectString.ParseIntoArray(Endpoints, TEXT(","))
```

<a id="sym-476526"></a>

## UTcpMessagingSettings::GetConnectionRetryDelay

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 379 · function

```
int32 UTcpMessagingSettings::GetConnectionRetryDelay() const
```

AST · строки 379–382

```
381 Возвращает ConnectionRetryDelay
```

<a id="sym-476527"></a>

## UTcpMessagingSettings::GetConnectionRetryPeriod

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 384 · function

```
int32 UTcpMessagingSettings::GetConnectionRetryPeriod() const
```

AST · строки 384–387

```
386 Возвращает ConnectionRetryPeriod
```

<a id="sym-476528"></a>

## UTcpMessagingSettings::ShouldStopServiceWhenAppDeactivates

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingModule.cpp, строка 389 · function

```
bool UTcpMessagingSettings::ShouldStopServiceWhenAppDeactivates() const
```

AST · строки 389–392

```
391 Возвращает bStopServiceWhenAppDeactivates
```

<a id="sym-476529"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/TcpMessagingPrivate.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTcpMessaging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-476530"></a>

## FTcpDeserializedMessage::FTcpDeserializedMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 14 · function

```
FTcpDeserializedMessage::FTcpDeserializedMessage(const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment)
```

AST · строки 14–17

```
15 Инициализирует — : Attachment(InAttachment) , MessageData(nullptr)
17 Пустое тело функции.
```

<a id="sym-476531"></a>

## FTcpDeserializedMessage::~FTcpDeserializedMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 20 · function

```
FTcpDeserializedMessage::~FTcpDeserializedMessage()
```

AST · строки 20–32

```
22 Если (MessageData != nullptr)
24   Если (UScriptStruct* TypeInfoPtr = TypeInfo.Get())
26     Вызывает TypeInfoPtr->DestroyStruct(MessageData)
29   Вызывает FMemory::Free(MessageData)
30   Записывает в MessageData значение nullptr
```

<a id="sym-476532"></a>

## FTcpDeserializedMessage::Deserialize

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 38 · function

```
bool FTcpDeserializedMessage::Deserialize(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Message)
```

AST · строки 38–138

```
40 Объявляет — FArrayReader& MessageReader = Message.ToSharedRef().Get();
44 Записывает в MessageReader.ArMaxSerializeSize значение NAME_SIZE
46 Объявляет — UScriptStruct* TypeInfoPtr = nullptr;
50 Объявляет — FTopLevelAssetPath MessageType;
51 Операция — MessageReader << MessageType
53 Цикл с условием — while (IsGarbageCollectingAndLockingUObjectHashTables())
56   Вызывает FPlatformProcess::Sleep(0.1f)
58 Записывает в TypeInfoPtr значение FindObjectSafe<UScriptStruct>(MessageType)
60 Записывает в TypeInfo значение TypeInfoPtr
61 Если (!TypeInfo.IsValid(false, true))
63   Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Lookup for Message Type '%ls' failed during Deserialization.", *MessageType.ToString())
64   Возвращает false
67 Вызывает check(TypeInfoPtr)
71 Операция — MessageReader << Sender
76 Объявляет — int32 NumRecipients = 0;
77 Операция — MessageReader << NumRecipients
79 Если ((NumRecipients < 0) || (NumRecipients > TCP_MESSAGING_MAX_RECIPIENTS))
81   Возвращает false
84 Вызывает Recipients.Empty(NumRecipients)
86 Цикл с условием — while (0 < NumRecipients--)
88   Операция — MessageReader << *::new(Recipients) FMessageAddress
94 Операция — MessageReader << Scope
96 Если (Scope > EMessageScope::All)
98   Возвращает false
104 Операция — MessageReader << TimeSent
105 Операция — MessageReader << Expiration
110 Объявляет — int32 NumAnnotations = 0;
111 Операция — MessageReader << NumAnnotations
113 Если (NumAnnotations > TCP_MESSAGING_MAX_ANNOTATIONS)
115   Возвращает false
118 Цикл с условием — while (0 < NumAnnotations--)
120   Объявляет — FName Key;
121   Объявляет — FString Value;
123   Операция — MessageReader << Key
124   Операция — MessageReader << Value
126   Вызывает Annotations.Add(Key, Value)
131 Записывает в MessageData значение FMemory::Malloc(TypeInfoPtr->GetStructureSize())
132 Вызывает TypeInfoPtr->InitializeStruct(MessageData)
135 Объявляет — FJsonStructDeserializerBackend Backend(MessageReader);
137 Возвращает FStructDeserializer::Deserialize(MessageData, *TypeInfoPtr, Backend)
```

<a id="sym-476533"></a>

## FTcpDeserializedMessage::GetAnnotations

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 144 · function

```
const TMap<FName,FString> & FTcpDeserializedMessage::GetAnnotations() const
```

Границы Ctags · строки 144–147

```
146 Возвращает Annotations
```

<a id="sym-476534"></a>

## FTcpDeserializedMessage::GetAttachment

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 150 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FTcpDeserializedMessage::GetAttachment() const
```

AST · строки 150–153

```
152 Возвращает Attachment
```

<a id="sym-476535"></a>

## FTcpDeserializedMessage::GetExpiration

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 156 · function

```
const FDateTime & FTcpDeserializedMessage::GetExpiration() const
```

Границы Ctags · строки 156–159

```
158 Возвращает Expiration
```

<a id="sym-476536"></a>

## FTcpDeserializedMessage::GetMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 162 · function

```
const void * FTcpDeserializedMessage::GetMessage() const
```

AST · строки 162–165

```
164 Возвращает MessageData
```

<a id="sym-476537"></a>

## FTcpDeserializedMessage::GetMessageTypeInfo

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 168 · function

```
const TWeakObjectPtr<UScriptStruct> & FTcpDeserializedMessage::GetMessageTypeInfo() const
```

Границы Ctags · строки 168–171

```
170 Возвращает TypeInfo
```

<a id="sym-476538"></a>

## FTcpDeserializedMessage::GetOriginalContext

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 174 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FTcpDeserializedMessage::GetOriginalContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–177

```
176 Возвращает nullptr
```

<a id="sym-476539"></a>

## FTcpDeserializedMessage::GetRecipients

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 180 · function

```
const TArray<FMessageAddress> & FTcpDeserializedMessage::GetRecipients() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Recipients
```

<a id="sym-476540"></a>

## FTcpDeserializedMessage::GetScope

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 186 · function

```
EMessageScope FTcpDeserializedMessage::GetScope() const
```

AST · строки 186–189

```
188 Возвращает Scope
```

<a id="sym-476541"></a>

## FTcpDeserializedMessage::GetFlags

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 191 · function

```
EMessageFlags FTcpDeserializedMessage::GetFlags() const
```

AST · строки 191–194

```
193 Возвращает EMessageFlags::None
```

<a id="sym-476542"></a>

## FTcpDeserializedMessage::GetSender

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 197 · function

```
const FMessageAddress & FTcpDeserializedMessage::GetSender() const
```

Границы Ctags · строки 197–200

```
199 Возвращает Sender
```

<a id="sym-476543"></a>

## FTcpDeserializedMessage::GetForwarder

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 203 · function

```
const FMessageAddress & FTcpDeserializedMessage::GetForwarder() const
```

Границы Ctags · строки 203–206

```
205 Возвращает Sender
```

<a id="sym-476544"></a>

## FTcpDeserializedMessage::GetSenderThread

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 209 · function

```
ENamedThreads::Type FTcpDeserializedMessage::GetSenderThread() const
```

AST · строки 209–212

```
211 Возвращает ENamedThreads::AnyThread
```

<a id="sym-476545"></a>

## FTcpDeserializedMessage::GetTimeForwarded

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 215 · function

```
const FDateTime & FTcpDeserializedMessage::GetTimeForwarded() const
```

Границы Ctags · строки 215–218

```
217 Возвращает TimeSent
```

<a id="sym-476546"></a>

## FTcpDeserializedMessage::GetTimeSent

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.cpp, строка 221 · function

```
const FDateTime & FTcpDeserializedMessage::GetTimeSent() const
```

Границы Ctags · строки 221–224

```
223 Возвращает TimeSent
```

<a id="sym-476547"></a>

## FTcpDeserializedMessage::FTcpDeserializedMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 23 · prototype

```
FTcpDeserializedMessage::FTcpDeserializedMessage(const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment)
```

[Разбор связанной реализации](symbols-0477.md#sym-476530)

Комментарий исходника

```
Creates and initializes a new instance.

@param InAttachment An optional message attachment.
```

<a id="sym-476548"></a>

## FTcpDeserializedMessage::Deserialize

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 36 · prototype

```
bool FTcpDeserializedMessage::Deserialize(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Message)
```

[Разбор связанной реализации](symbols-0477.md#sym-476532)

Комментарий исходника

```
Deserializes the given reassembled message.

@param ReassembledMessage The reassembled message to deserialize.
@return true on success, false otherwise.
```

<a id="sym-476549"></a>

## FTcpDeserializedMessage::GetAnnotations

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 42 · prototype

```
const TMap<FName,FString> & FTcpDeserializedMessage::GetAnnotations() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476533)

<a id="sym-476550"></a>

## FTcpDeserializedMessage::GetAttachment

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 43 · prototype

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FTcpDeserializedMessage::GetAttachment() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476534)

<a id="sym-476551"></a>

## FTcpDeserializedMessage::GetExpiration

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 44 · prototype

```
const FDateTime & FTcpDeserializedMessage::GetExpiration() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476535)

<a id="sym-476552"></a>

## FTcpDeserializedMessage::GetMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 45 · prototype

```
const void * FTcpDeserializedMessage::GetMessage() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476536)

<a id="sym-476553"></a>

## FTcpDeserializedMessage::GetMessageTypeInfo

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 46 · prototype

```
const TWeakObjectPtr<UScriptStruct> & FTcpDeserializedMessage::GetMessageTypeInfo() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476537)

<a id="sym-476554"></a>

## FTcpDeserializedMessage::GetOriginalContext

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 47 · prototype

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FTcpDeserializedMessage::GetOriginalContext() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476538)

<a id="sym-476555"></a>

## FTcpDeserializedMessage::GetRecipients

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 48 · prototype

```
const TArray<FMessageAddress> & FTcpDeserializedMessage::GetRecipients() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476539)

<a id="sym-476556"></a>

## FTcpDeserializedMessage::GetScope

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 49 · prototype

```
EMessageScope FTcpDeserializedMessage::GetScope() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476540)

<a id="sym-476557"></a>

## FTcpDeserializedMessage::GetFlags

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 50 · prototype

```
EMessageFlags FTcpDeserializedMessage::GetFlags() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476541)

<a id="sym-476558"></a>

## FTcpDeserializedMessage::GetSender

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 51 · prototype

```
const FMessageAddress & FTcpDeserializedMessage::GetSender() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476542)

<a id="sym-476559"></a>

## FTcpDeserializedMessage::GetForwarder

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 52 · prototype

```
const FMessageAddress & FTcpDeserializedMessage::GetForwarder() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476543)

<a id="sym-476560"></a>

## FTcpDeserializedMessage::GetSenderThread

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 53 · prototype

```
ENamedThreads::Type FTcpDeserializedMessage::GetSenderThread() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476544)

<a id="sym-476561"></a>

## FTcpDeserializedMessage::GetTimeForwarded

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 54 · prototype

```
const FDateTime & FTcpDeserializedMessage::GetTimeForwarded() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476545)

<a id="sym-476562"></a>

## FTcpDeserializedMessage::GetTimeSent

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpDeserializedMessage.h, строка 55 · prototype

```
const FDateTime & FTcpDeserializedMessage::GetTimeSent() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476546)

<a id="sym-476563"></a>

## FTcpMessageTransport::FTcpMessageTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 18 · function

```
FTcpMessageTransport::FTcpMessageTransport(const FIPv4Endpoint & InListenEndpoint,const TArray<FIPv4Endpoint> & InConnectToEndpoints,int32 InConnectionRetryDelay,int32 InConnectionRetryPeriod)
```

AST · строки 18–29

```
19 Инициализирует — : ListenEndpoint(InListenEndpoint) , ConnectToEndpoints(InConnectToEndpoints) , ConnectionRetryDelay(InConnectionRetryDelay) , ConnectionRetryPeriod(InConnectionRetryPeriod) , bStopping(false) , SocketSubsystem(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)) , Listener(nullptr) , TransportHandler(nullptr)
28 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FTcpMessageTransport"), 128 * 1024, TPri_Normal)
```

<a id="sym-476564"></a>

## FTcpMessageTransport::~FTcpMessageTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 32 · function

```
FTcpMessageTransport::~FTcpMessageTransport()
```

AST · строки 32–41

```
34 Если (Thread != nullptr)
36   Вызывает Thread->Kill(true)
37   Операция — delete Thread
40 Вызывает StopTransport()
```

<a id="sym-476565"></a>

## FTcpMessageTransport::StartTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 47 · function

```
bool FTcpMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

AST · строки 47–64

```
49 Записывает в TransportHandler значение &Handler
51 Если (ListenEndpoint != FIPv4Endpoint::Any)
53   Записывает в Listener значение new FTcpListener(ListenEndpoint)
54   Вызывает Listener->OnConnectionAccepted().BindRaw(this, &FTcpMessageTransport::HandleListenerConnectionAccepted)
58 Перебор — for (auto& ConnectToEndPoint : ConnectToEndpoints)
60   Вызывает AddOutgoingConnection(ConnectToEndPoint)
63 Возвращает true
```

<a id="sym-476566"></a>

## FTcpMessageTransport::AddOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 66 · function

```
void FTcpMessageTransport::AddOutgoingConnection(const FIPv4Endpoint & Endpoint)
```

AST · строки 66–85

```
68 Объявляет — FSocket* Socket = FTcpSocketBuilder(TEXT("FTcpMessageTransport.RemoteConnection"));
70 Если (Socket == nullptr)
72   Вызывает UE_LOGF(LogTcpMessaging, Error, "Failed to create outgoing socket for %ls", *Endpoint.ToString())
73   Завершает вызов без значения
76 Если (!Socket->Connect(*Endpoint.ToInternetAddr()))
78   Вызывает UE_LOGF(LogTcpMessaging, Error, "Connect failed on outgoing socket for %ls", *Endpoint.ToString())
79   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
81 Иначе
83   Вызывает PendingConnections.Enqueue(MakeShareable(new FTcpMessageTransportConnection(Socket, Endpoint, ConnectionRetryDelay, ConnectionRetryPeriod)))
```

<a id="sym-476567"></a>

## FTcpMessageTransport::RemoveOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 87 · function

```
void FTcpMessageTransport::RemoveOutgoingConnection(const FIPv4Endpoint & Endpoint)
```

Передаёт управление ConnectionEndpointsToRemove.Enqueue с аргументами Endpoint. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ConnectionEndpointsToRemove.Enqueue(Endpoint)
```

<a id="sym-476568"></a>

## FTcpMessageTransport::StopTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 92 · function

```
void FTcpMessageTransport::StopTransport()
```

AST · строки 92–112

```
94 Записывает в bStopping значение true
96 Если (Listener)
98   Операция — delete Listener
99   Записывает в Listener значение nullptr
102 Перебор — for (auto& Connection : Connections)
104   Вызывает Connection->Close()
107 Вызывает Connections.Empty()
108 Вызывает PendingConnections.Empty()
109 Вызывает ConnectionEndpointsToRemove.Empty()
111 Записывает в TransportHandler значение nullptr
```

<a id="sym-476569"></a>

## FTcpMessageTransport::TransportMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 115 · function

```
bool FTcpMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

AST · строки 115–178

```
117 Если (Context->GetRecipients().Num() > TCP_MESSAGING_MAX_RECIPIENTS)
119   Возвращает false
123 Объявляет — FNodeConnectionMapUpdate UpdateInfo;
124 Цикл с условием — while (NodeConnectionMapUpdates.Dequeue(UpdateInfo))
126   Вызывает check(UpdateInfo.NodeId.IsValid())
127   Если (UpdateInfo.bNewNode)
129     Объявляет — TSharedPtr<FTcpMessageTransportConnection> ConnectionPtr = UpdateInfo.Connection.Pin();
130     Если (ConnectionPtr.IsValid())
132       Вызывает NodeConnectionMap.Add(UpdateInfo.NodeId, ConnectionPtr)
135   Иначе
137     Вызывает NodeConnectionMap.Remove(UpdateInfo.NodeId)
142 Объявляет — TArray<TSharedPtr<FTcpMessageTransportConnection>> RecipientConnections;
144 Если (Recipients.Num() == 0)
147   Записывает в RecipientConnections значение Connections.FilterByPredicate([&](const TSharedPtr<FTcpMessageTransportConnection>& Connection) -> bool { return Connection->GetConnectionState() == FTcpMessageTransportConnection::STATE_Connected; })
152 Иначе
155   Перебор — for (auto& Recipient : Recipients)
157     Объявляет — TSharedPtr<FTcpMessageTransportConnection>* RecipientConnection = NodeConnectionMap.Find(Recipient);
158     Если (RecipientConnection && (*RecipientConnection)->GetConnectionState() == FTcpMessageTransportConnection::STATE_Connected)
160       Вызывает RecipientConnections.AddUnique(*RecipientConnection)
165 Если (RecipientConnections.Num() == 0)
167   Вызывает UE_LOGF(LogTcpMessaging, Verbose, "No recipients for message %ls from %ls", *Context->GetMessageTypePathName().ToString(), *Context->GetSender().ToString())
168   Возвращает false
171 Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Transporting message '%ls' to %d connections", *Context->GetMessageTypePathName().ToString(), RecipientConnections.Num())
173 Объявляет — FTcpSerializedMessageRef SerializedMessage = MakeShareable(new FTcpSerializedMessage());
175 Вызывает TGraphTask<FTcpSerializeMessageTask>::CreateTask().ConstructAndDispatchWhenReady(Context, SerializedMessage, RecipientConnections)
177 Возвращает true
```

<a id="sym-476570"></a>

## FTcpMessageTransport::TransportMessage::__anon74fdb97b0102

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 148 · function

```
bool FTcpMessageTransport::TransportMessage::__anon74fdb97b0102(const TSharedPtr<FTcpMessageTransportConnection>& Connection)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&]
149 Возвращает Connection->GetConnectionState() == FTcpMessageTransportConnection::STATE_Connected
```

<a id="sym-476571"></a>

## FTcpMessageTransport::Exit

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 184 · function

```
void FTcpMessageTransport::Exit()
```

AST · строки 184–187

```
185 Пустое тело функции.
```

<a id="sym-476572"></a>

## FTcpMessageTransport::Init

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 190 · function

```
bool FTcpMessageTransport::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–193

```
192 Возвращает true
```

<a id="sym-476573"></a>

## FTcpMessageTransport::Run

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 196 · function

```
uint32 FTcpMessageTransport::Run()
```

AST · строки 196–270

```
198 Цикл с условием — while (!bStopping)
202   Объявляет — TSharedPtr<FTcpMessageTransportConnection> Connection;
203   Цикл с условием — while (PendingConnections.Dequeue(Connection))
205     Вызывает Connection->OnTcpMessageTransportConnectionStateChanged().BindRaw(this, &FTcpMessageTransport::HandleConnectionStateChanged, Connection)
206     Вызывает Connection->Start()
207     Вызывает Connections.Add(Connection)
213   Объявляет — FIPv4Endpoint Endpoint;
214   Цикл с условием — while (ConnectionEndpointsToRemove.Dequeue(Endpoint))
216     Цикл — for (int32 Index = 0; Index < Connections.Num(); Index++)
218       Объявляет — auto& Connection = Connections[Index];
220       Если (Connection->GetRemoteEndpoint() == Endpoint)
222         Вызывает Connection->Close()
223         Выходит из ближайшего цикла или switch — break;
229   Объявляет — int32 ActiveConnections = 0;
230   Цикл — for (int32 Index = 0;Index < Connections.Num(); Index++)
232     Объявляет — auto& Connection = Connections[Index];
235     Выбор ветви — switch (Connection->GetConnectionState())
237       Ветка FTcpMessageTransportConnection::STATE_Connected
238         Операция — ActiveConnections++
239         Выходит из ближайшего цикла или switch — break;
241       Ветка FTcpMessageTransportConnection::STATE_Disconnected
242         Вызывает Connections.RemoveAtSwap(Index)
243         Операция — Index--
244         Выходит из ближайшего цикла или switch — break;
246       Ветка default
247         Выходит из ближайшего цикла или switch — break;
253   Перебор — for (auto& Connection : Connections)
255     Объявляет — TSharedPtr<FTcpDeserializedMessage, ESPMode::ThreadSafe> Message;
256     Объявляет — FGuid SenderNodeId;
258     Цикл с условием — while (Connection->Receive(Message, SenderNodeId))
260       Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Received message '%ls'", *Message->GetMessageTypePathName().ToString())
261       Вызывает TransportHandler->ReceiveTransportMessage(Message.ToSharedRef(), SenderNodeId)
266   Вызывает FPlatformProcess::Sleep(ActiveConnections > 0 ? 0.01f : 1.f)
269 Возвращает 0
```

<a id="sym-476574"></a>

## FTcpMessageTransport::Stop

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 273 · function

```
void FTcpMessageTransport::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–276

```
275 Записывает в bStopping значение true
```

<a id="sym-476575"></a>

## FTcpMessageTransport::HandleListenerConnectionAccepted

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 282 · function

```
bool FTcpMessageTransport::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 282–287

```
284 Вызывает PendingConnections.Enqueue(MakeShareable(new FTcpMessageTransportConnection(ClientSocket, ClientEndpoint, 0)))
286 Возвращает true
```

<a id="sym-476576"></a>

## FTcpMessageTransport::HandleConnectionStateChanged

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.cpp, строка 290 · function

```
void FTcpMessageTransport::HandleConnectionStateChanged(TSharedPtr<FTcpMessageTransportConnection> Connection)
```

AST · строки 290–310

```
292 Объявляет — const FGuid NodeId = Connection->GetRemoteNodeId();
293 Объявляет — const FIPv4Endpoint RemoteEndpoint = Connection->GetRemoteEndpoint();
294 Объявляет — const FTcpMessageTransportConnection::EConnectionState State = Connection->GetConnectionState();
296 Если (State == FTcpMessageTransportConnection::STATE_Connected)
298   Вызывает NodeConnectionMapUpdates.Enqueue(FNodeConnectionMapUpdate(true, NodeId, TWeakPtr<FTcpMessageTransportConnection>(Connection)))
299   Вызывает TransportHandler->DiscoverTransportNode(NodeId)
301   Вызывает UE_LOGF(LogTcpMessaging, Log, "Discovered node '%ls' on connection '%ls'...", *NodeId.ToString(), *RemoteEndpoint.ToString())
303 Иначе
303   Если (NodeId.IsValid())
305     Вызывает UE_LOGF(LogTcpMessaging, Log, "Lost node '%ls' on connection '%ls'...", *NodeId.ToString(), *RemoteEndpoint.ToString())
307     Вызывает NodeConnectionMapUpdates.Enqueue(FNodeConnectionMapUpdate(false, NodeId, TWeakPtr<FTcpMessageTransportConnection>(Connection)))
308     Вызывает TransportHandler->ForgetTransportNode(NodeId)
```

<a id="sym-476577"></a>

## FNodeConnectionMapUpdate::FNodeConnectionMapUpdate

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 19 · function

```
FNodeConnectionMapUpdate::FNodeConnectionMapUpdate(bool bInNewNode,const FGuid & InNodeId,const TWeakPtr<FTcpMessageTransportConnection> & InConnection)
```

AST · строки 19–23

```
20 Инициализирует — : bNewNode(bInNewNode) , NodeId(InNodeId) , Connection(InConnection)
23 Пустое тело функции.
```

<a id="sym-476578"></a>

## FNodeConnectionMapUpdate::FNodeConnectionMapUpdate

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 25 · function

```
FNodeConnectionMapUpdate::FNodeConnectionMapUpdate()
```

AST · строки 25–27

```
26 Инициализирует — : bNewNode(false)
27 Пустое тело функции.
```

<a id="sym-476579"></a>

## FTcpMessageTransport::FTcpMessageTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 52 · prototype

```
FTcpMessageTransport::FTcpMessageTransport(const FIPv4Endpoint & InListenEndpoint,const TArray<FIPv4Endpoint> & InConnectToEndpoints,int32 InConnectionRetryDelay,int32 InConnectionRetryPeriod=0)
```

[Разбор связанной реализации](symbols-0477.md#sym-476563)

Комментарий исходника

```
Creates and initializes a new instance.
```

<a id="sym-476580"></a>

## FTcpMessageTransport::~FTcpMessageTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 55 · prototype

```
FTcpMessageTransport::~FTcpMessageTransport()
```

[Разбор связанной реализации](symbols-0477.md#sym-476564)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-476581"></a>

## FTcpMessageTransport::AddOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 59 · prototype

```
void FTcpMessageTransport::AddOutgoingConnection(const FIPv4Endpoint & Endpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476566)

<a id="sym-476582"></a>

## FTcpMessageTransport::RemoveOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 60 · prototype

```
void FTcpMessageTransport::RemoveOutgoingConnection(const FIPv4Endpoint & Endpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476567)

<a id="sym-476583"></a>

## FTcpMessageTransport::GetDebugName

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 66 · function

```
FName FTcpMessageTransport::GetDebugName() const
```

AST · строки 66–69

```
68 Возвращает "TcpMessageTransport"
```

<a id="sym-476584"></a>

## FTcpMessageTransport::StartTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 71 · prototype

```
bool FTcpMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

[Разбор связанной реализации](symbols-0477.md#sym-476565)

<a id="sym-476585"></a>

## FTcpMessageTransport::StopTransport

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 72 · prototype

```
void FTcpMessageTransport::StopTransport()
```

[Разбор связанной реализации](symbols-0477.md#sym-476568)

<a id="sym-476586"></a>

## FTcpMessageTransport::TransportMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 73 · prototype

```
bool FTcpMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

[Разбор связанной реализации](symbols-0477.md#sym-476569)

<a id="sym-476587"></a>

## FTcpMessageTransport::Exit

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 79 · prototype

```
void FTcpMessageTransport::Exit()
```

[Разбор связанной реализации](symbols-0477.md#sym-476571)

<a id="sym-476588"></a>

## FTcpMessageTransport::Init

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 80 · prototype

```
bool FTcpMessageTransport::Init()
```

[Разбор связанной реализации](symbols-0477.md#sym-476572)

<a id="sym-476589"></a>

## FTcpMessageTransport::Run

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 81 · prototype

```
uint32 FTcpMessageTransport::Run()
```

[Разбор связанной реализации](symbols-0477.md#sym-476573)

<a id="sym-476590"></a>

## FTcpMessageTransport::Stop

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 82 · prototype

```
void FTcpMessageTransport::Stop()
```

[Разбор связанной реализации](symbols-0477.md#sym-476574)

<a id="sym-476591"></a>

## FTcpMessageTransport::HandleListenerConnectionAccepted

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 87 · prototype

```
bool FTcpMessageTransport::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476575)

Комментарий исходника

```
Callback for accepted connections to the local server.
```

<a id="sym-476592"></a>

## FTcpMessageTransport::HandleConnectionStateChanged

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransport.h, строка 90 · prototype

```
void FTcpMessageTransport::HandleConnectionStateChanged(TSharedPtr<FTcpMessageTransportConnection> Connection)
```

[Разбор связанной реализации](symbols-0477.md#sym-476576)

Комментарий исходника

```
Callback from connections for node discovery/loss
```

<a id="sym-476593"></a>

## FTcpMessageHeader::FTcpMessageHeader

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 19 · function

```
FTcpMessageHeader::FTcpMessageHeader()
```

AST · строки 19–22

```
20 Инициализирует — : MagicNumber(0) , Version(0)
22 Пустое тело функции.
```

<a id="sym-476594"></a>

## FTcpMessageHeader::FTcpMessageHeader

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 24 · function

```
FTcpMessageHeader::FTcpMessageHeader(const FGuid & InNodeId)
```

AST · строки 24–28

```
25 Инициализирует — : MagicNumber(TCP_MESSAGING_TRANSPORT_PROTOCOL_MAGIC) , Version(ETcpMessagingVersion::LatestVersion) , NodeId(InNodeId)
28 Пустое тело функции.
```

<a id="sym-476595"></a>

## FTcpMessageHeader::IsValid

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 30 · function

```
bool FTcpMessageHeader::IsValid() const
```

AST · строки 30–36

```
32 Возвращает MagicNumber == TCP_MESSAGING_TRANSPORT_PROTOCOL_MAGIC && Version >= ETcpMessagingVersion::OldestSupportedVersion && NodeId.IsValid()
```

<a id="sym-476596"></a>

## FTcpMessageHeader::GetNodeId

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 38 · function

```
FGuid FTcpMessageHeader::GetNodeId() const
```

AST · строки 38–41

```
40 Возвращает NodeId
```

<a id="sym-476597"></a>

## FTcpMessageHeader::GetVersion

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 43 · function

```
uint32 FTcpMessageHeader::GetVersion() const
```

AST · строки 43–46

```
45 Возвращает Version
```

<a id="sym-476598"></a>

## operator <<

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FTcpMessageHeader & H)
```

Границы Ctags · строки 49–52

```
51 Возвращает Ar << H.MagicNumber << H.Version << H.NodeId
```

<a id="sym-476599"></a>

## FTcpMessageTransportConnection::FTcpMessageTransportConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 59 · function

```
FTcpMessageTransportConnection::FTcpMessageTransportConnection(FSocket * InSocket,const FIPv4Endpoint & InRemoteEndpoint,int32 InConnectionRetryDelay,int32 InConnectionRetryPeriod)
```

AST · строки 59–79

```
60 Инициализирует — : ConnectionState(STATE_Connecting) , OpenedTime(FDateTime::UtcNow()) , RemoteEndpoint(InRemoteEndpoint) , LocalNodeId(FGuid::NewGuid()) , bSentHeader(false) , bReceivedHeader(false) , RemoteProtocolVersion(0) , Socket(InSocket) , Thread(nullptr) , TotalBytesReceived(0) , TotalBytesSent(0) , bRun(false) , ConnectionRetryDelay(InConnectionRetryDelay) , ConnectionRetryPeriod(InConnectionRetryPeriod) , RecvMessageDataRemaining(0)
76 Объявляет — int32 NewSize = 0;
77 Вызывает Socket->SetReceiveBufferSize(TCP_MESSAGING_RECEIVE_BUFFER_SIZE, NewSize)
78 Вызывает Socket->SetSendBufferSize(TCP_MESSAGING_SEND_BUFFER_SIZE, NewSize)
```

<a id="sym-476600"></a>

## FTcpMessageTransportConnection::~FTcpMessageTransportConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 81 · function

```
FTcpMessageTransportConnection::~FTcpMessageTransportConnection()
```

AST · строки 81–97

```
83 Если (Thread != nullptr)
85   Если (bRun)
87     Записывает в bRun значение false
88     Вызывает Thread->WaitForCompletion()
90   Операция — delete Thread
93 Если (Socket)
95   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
```

<a id="sym-476601"></a>

## FTcpMessageTransportConnection::Start

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 102 · function

```
void FTcpMessageTransportConnection::Start()
```

AST · строки 102–107

```
104 Вызывает check(Thread == nullptr)
105 Записывает в bRun значение true
106 Записывает в Thread значение FRunnableThread::Create(this, *FString::Printf(TEXT("FTcpMessageTransportConnection %s"), *RemoteEndpoint.ToString()), 128 * 1024, TPri_Normal)
```

<a id="sym-476602"></a>

## FTcpMessageTransportConnection::Receive

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 109 · function

```
bool FTcpMessageTransportConnection::Receive(TSharedPtr<FTcpDeserializedMessage,ESPMode::ThreadSafe> & OutMessage,FGuid & OutSenderNodeId)
```

AST · строки 109–117

```
111 Если (Inbox.Dequeue(OutMessage))
113   Записывает в OutSenderNodeId значение RemoteNodeId
114   Возвращает true
116 Возвращает false
```

<a id="sym-476603"></a>

## FTcpMessageTransportConnection::Send

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 119 · function

```
bool FTcpMessageTransportConnection::Send(FTcpSerializedMessagePtr Message)
```

AST · строки 119–154

```
121 Объявляет — FScopeLock SendLock(&SendCriticalSection);
123 Если (GetConnectionState() == STATE_Connected && bSentHeader)
125   Объявляет — int32 BytesSent = 0;
126   Объявляет — const TArray<uint8>& Payload = Message->GetDataArray();
129   Объявляет — FArrayWriter MessagesizeData = FArrayWriter(true);
130   Объявляет — uint32 Messagesize = Payload.Num();
131   Операция — MessagesizeData << Messagesize
133   Если (!BlockingSend(MessagesizeData.GetData(), sizeof(uint32)))
135     Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Payload size write failed with code %d", (int32)ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode())
136     Возвращает false
139   Обновляет TotalBytesSent операцией += с sizeof(uint32)
142   Если (!ChunkedBlockingSend(Payload))
144     Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Payload write failed with code %d", (int32)ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode())
145     Возвращает false
148   Обновляет TotalBytesSent операцией += с Payload.Num()
150   Возвращает true
153 Возвращает false
```

<a id="sym-476604"></a>

## FTcpMessageTransportConnection::Init

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 160 · function

```
bool FTcpMessageTransportConnection::Init()
```

AST · строки 160–163

```
162 Возвращает (Socket != nullptr)
```

<a id="sym-476605"></a>

## FTcpMessageTransportConnection::Run

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 165 · function

```
uint32 FTcpMessageTransportConnection::Run()
```

AST · строки 165–246

```
167 Вызывает UE_LOGF(LogTcpMessaging, Log, "Started Connection to '%ls'", *RemoteEndpoint.ToString())
169 Цикл с условием — while (bRun)
172   Если ((!SendHeader() || !ReceiveMessages() || Socket->GetConnectionState() == SCS_ConnectionError) && bRun)
175     Объявляет — const float Delay = ConnectionRetryDelay;
176     Если (Delay > 0)
178       Объявляет — bool bReconnectPending = false;
181       Объявляет — FScopeLock SendLock(&SendCriticalSection);
183       Вызывает Socket->Close()
184       Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
185       Записывает в Socket значение nullptr
187       Цикл — for (float TimeSpentRetrying = 0; bRun && Socket == nullptr && TimeSpentRetrying <= ConnectionRetryPeriod; TimeSpentRetrying += Delay)
189         Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Connection to '%ls' failed, retrying...", *RemoteEndpoint.ToString())
190         Вызывает FPlatformProcess::Sleep(ConnectionRetryDelay)
192         Записывает в Socket значение FTcpSocketBuilder(TEXT("FTcpMessageTransport.RemoteConnection")) .WithSendBufferSize(TCP_MESSAGING_SEND_BUFFER_SIZE) .WithReceiveBufferSize(TCP_MESSAGING_RECEIVE_BUFFER_SIZE)
196         Если (Socket && Socket->Connect(RemoteEndpoint.ToInternetAddr().Get()))
198           Записывает в bSentHeader значение false
199           Записывает в bReceivedHeader значение false
200           Записывает в ConnectionState значение STATE_DisconnectReconnectPending
201           Вызывает RemoteNodeId.Invalidate()
202           Записывает в bReconnectPending значение true
204         Иначе
206           Если (Socket)
208             Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
209             Записывает в Socket значение nullptr
210             Записывает в bRun значение false
216       Если (bReconnectPending)
218         Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
220       Иначе
222         Вызывает UE_LOGF(LogTcpMessaging, Error, "Reconnection to '%ls' failed.", *RemoteEndpoint.ToString())
225     Иначе
227       Записывает в bRun значение false
231   Вызывает FPlatformProcess::SleepNoStats(0.0001f)
235 Объявляет — FScopeLock SendLock(&SendCriticalSection);
236 Записывает в ConnectionState значение STATE_Disconnected
238 Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
240 Вызывает RemoteNodeId.Invalidate()
241 Записывает в ClosedTime значение FDateTime::UtcNow()
244 Вызывает ConnectionStateChangedDelegate.Unbind()
245 Возвращает 0
```

<a id="sym-476606"></a>

## FTcpMessageTransportConnection::Stop

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 248 · function

```
void FTcpMessageTransportConnection::Stop()
```

AST · строки 248–254

```
250 Если (Socket)
252   Вызывает Socket->Close()
```

<a id="sym-476607"></a>

## FTcpMessageTransportConnection::Exit

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 256 · function

```
void FTcpMessageTransportConnection::Exit()
```

AST · строки 256–259

```
257 Пустое тело функции.
```

<a id="sym-476608"></a>

## FTcpMessageTransportConnection::Close

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 265 · function

```
void FTcpMessageTransportConnection::Close()
```

AST · строки 265–281

```
268 Если (Thread != nullptr)
270   Записывает в bRun значение false
271   Вызывает Thread->WaitForCompletion()
272   Операция — delete Thread
273   Записывает в Thread значение nullptr
277 Если (Socket)
279   Вызывает Socket->Close()
```

<a id="sym-476609"></a>

## FTcpMessageTransportConnection::GetTotalBytesReceived

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 283 · function

```
uint64 FTcpMessageTransportConnection::GetTotalBytesReceived() const
```

AST · строки 283–286

```
285 Возвращает TotalBytesReceived
```

<a id="sym-476610"></a>

## FTcpMessageTransportConnection::GetTotalBytesSent

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 288 · function

```
uint64 FTcpMessageTransportConnection::GetTotalBytesSent() const
```

AST · строки 288–291

```
290 Возвращает TotalBytesSent
```

<a id="sym-476611"></a>

## FTcpMessageTransportConnection::GetName

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 293 · function

```
FText FTcpMessageTransportConnection::GetName() const
```

Возвращает результат RemoteEndpoint.ToText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает RemoteEndpoint.ToText()
```

<a id="sym-476612"></a>

## FTcpMessageTransportConnection::GetUptime

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 298 · function

```
FTimespan FTcpMessageTransportConnection::GetUptime() const
```

AST · строки 298–306

```
300 Если (ConnectionState == STATE_Connected)
302   Возвращает (FDateTime::UtcNow() - OpenedTime)
305 Возвращает (ClosedTime - OpenedTime)
```

<a id="sym-476613"></a>

## FTcpMessageTransportConnection::GetConnectionState

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 308 · function

```
FTcpMessageTransportConnection::EConnectionState FTcpMessageTransportConnection::GetConnectionState() const
```

AST · строки 308–311

```
310 Возвращает ConnectionState
```

<a id="sym-476614"></a>

## FTcpMessageTransportConnection::GetRemoteNodeId

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 313 · function

```
FGuid FTcpMessageTransportConnection::GetRemoteNodeId() const
```

AST · строки 313–316

```
315 Возвращает RemoteNodeId
```

<a id="sym-476615"></a>

## FTcpMessageTransportConnection::ReceiveMessages

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 318 · function

```
bool FTcpMessageTransportConnection::ReceiveMessages()
```

AST · строки 318–459

```
320 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
321 Объявляет — uint32 PendingDataSize = 0;
323 Объявляет — auto GetReadableErrorCode = [SocketSubsystem]() -> FString { ESocketErrors LastError = SocketSubsystem->GetLastErrorCode(); return FString::Printf(TEXT("%s (%d)"), SocketSubsystem->GetSocketError(LastError), (int32)LastError); };
331 Объявляет — int32 BytesRead;
332 Объявляет — uint8 Dummy;
333 Если (!Socket->Recv(&Dummy, 1, BytesRead, ESocketReceiveFlags::Peek))
335   Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Dummy read failed with code %ls", *GetReadableErrorCode())
336   Возвращает false
341 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(1.0)))
343   Возвращает (Socket->GetConnectionState() != SCS_ConnectionError)
346 Если (!bReceivedHeader)
348   Если (Socket->HasPendingData(PendingDataSize) && PendingDataSize >= sizeof(FTcpMessageHeader))
350     Объявляет — FArrayReader HeaderData = FArrayReader(true);
351     Вызывает HeaderData.SetNumUninitialized(sizeof(FTcpMessageHeader))
352     Объявляет — int32 BytesRead = 0;
353     Если (!Socket->Recv(HeaderData.GetData(), sizeof(FTcpMessageHeader), BytesRead))
355       Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Header read failed with code %ls", *GetReadableErrorCode())
356       Возвращает false
359     Вызывает check(BytesRead == sizeof(FTcpMessageHeader))
360     Обновляет TotalBytesReceived операцией += с BytesRead
362     Объявляет — FTcpMessageHeader MessageHeader;
363     Операция — HeaderData << MessageHeader
365     Если (!MessageHeader.IsValid())
367       Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Header read failed with invalid header")
368       Возвращает false
370     Иначе
372       Записывает в RemoteNodeId значение MessageHeader.GetNodeId()
373       Записывает в RemoteProtocolVersion значение MessageHeader.GetVersion()
374       Записывает в bReceivedHeader значение true
375       Записывает в OpenedTime значение FDateTime::UtcNow()
377       Объявляет — FScopeLock SendLock(&SendCriticalSection);
378       Записывает в ConnectionState значение STATE_Connected
380       Вызывает ConnectionStateChangedDelegate.ExecuteIfBound()
383   Иначе
386     Возвращает true
391 Цикл — for(;;)
393   Объявляет — int32 BytesRead = 0;
395   Если (RecvMessageDataRemaining == 0)
398     Если (!Socket->HasPendingData(PendingDataSize) || (PendingDataSize < sizeof(uint32)))
401       Возвращает true
404     Объявляет — FArrayReader MessagesizeData = FArrayReader(true);
405     Вызывает MessagesizeData.SetNumUninitialized(sizeof(uint32))
408     Записывает в BytesRead значение 0
409     Если (!Socket->Recv(MessagesizeData.GetData(), sizeof(uint32), BytesRead))
411       Вызывает UE_LOGF(LogTcpMessaging, Verbose, "In progress read failed with code %ls", *GetReadableErrorCode())
412       Возвращает false
415     Вызывает check(BytesRead == sizeof(uint32))
416     Обновляет TotalBytesReceived операцией += с BytesRead
419     Операция — MessagesizeData << RecvMessageDataRemaining
421     Если (RecvMessageDataRemaining <= 0)
423       Вызывает UE_LOGF(LogTcpMessaging, Error, "Read failed due to invalid Message Size: %d", RecvMessageDataRemaining)
424       Возвращает false
427     Записывает в RecvMessageData значение MakeShareable(new FArrayReader(true))
428     Вызывает RecvMessageData->SetNumUninitialized(RecvMessageDataRemaining)
431   Записывает в BytesRead значение 0
432   Если (!Socket->Recv(RecvMessageData->GetData() + RecvMessageData->Num() - RecvMessageDataRemaining, RecvMessageDataRemaining, BytesRead))
434     Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Read failed with code %ls", *GetReadableErrorCode())
435     Возвращает false
438   Если (BytesRead > 0)
440     Вызывает check(BytesRead <= RecvMessageDataRemaining)
441     Обновляет TotalBytesReceived операцией += с BytesRead
442     Обновляет RecvMessageDataRemaining операцией -= с BytesRead
443     Если (RecvMessageDataRemaining == 0)
445       Объявляет — TSharedPtr<FTcpDeserializedMessage, ESPMode::ThreadSafe> DeserializedMessage = MakeShareable(new FTcpDeserializedMessage(nullptr));
446       Если (DeserializedMessage->Deserialize(RecvMessageData))
448         Вызывает Inbox.Enqueue(DeserializedMessage)
450       Вызывает RecvMessageData.Reset()
453   Иначе
456     Возвращает true
```

<a id="sym-476616"></a>

## FTcpMessageTransportConnection::ReceiveMessages::__anon1f6d7f6b0102

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 324 · function

```
FString FTcpMessageTransportConnection::ReceiveMessages::__anon1f6d7f6b0102()
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [SocketSubsystem]
325 Объявляет — ESocketErrors LastError = SocketSubsystem->GetLastErrorCode();
326 Возвращает FString::Printf(TEXT("%s (%d)"), SocketSubsystem->GetSocketError(LastError), (int32)LastError)
```

<a id="sym-476617"></a>

## FTcpMessageTransportConnection::ChunkedBlockingSend

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 461 · function

```
bool FTcpMessageTransportConnection::ChunkedBlockingSend(const TArray<uint8> & Payload)
```

AST · строки 461–508

```
464 Если (!BlockingSend(Payload.GetData(), Payload.Num()))
466   Объявляет — ESocketErrors LastError = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode();
467   Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Payload write failed with code %d", (int32)LastError)
469   Если (LastError == SE_ENOBUFS)
471     Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Could not send %d bytes in one blocking send. Trying really small chunks.", Payload.Num())
473     Объявляет — const int32 Max64kb = 64*1024;
474     Объявляет — const uint32 MaxRetries = 16;
475     Объявляет — uint32 NumRetries = 0;
477     Вызывает FPlatformProcess::Sleep(1)
478     Объявляет — const uint8* Buf = Payload.GetData();
479     Объявляет — int32 BufSz = Payload.Num();
480     Цикл с условием — while (BufSz > 0)
482       Объявляет — int SendMax = FMath::Min(BufSz, Max64kb);
483       Если (BlockingSend(Buf, SendMax))
485         Обновляет Buf операцией += с SendMax
486         Обновляет BufSz операцией -= с SendMax
488       Иначе
488         Если (NumRetries < MaxRetries)
490           Вызывает FPlatformProcess::Sleep(1)
491           Операция — NumRetries++
492           Вызывает UE_LOGF(LogTcpMessaging, Verbose, "%d retries sending small chunks", NumRetries)
494         Иначе
497           Возвращает false
501   Иначе
503     Возвращает false
507 Возвращает true
```

<a id="sym-476618"></a>

## FTcpMessageTransportConnection::BlockingSend

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 510 · function

```
bool FTcpMessageTransportConnection::BlockingSend(const uint8 * Data,int32 BytesToSend)
```

AST · строки 510–532

```
512 Объявляет — int32 TotalBytes = BytesToSend;
513 Цикл с условием — while (BytesToSend > 0)
515   Цикл с условием — while (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(1.0)))
517     Если (Socket->GetConnectionState() == SCS_ConnectionError)
519       Возвращает false
523   Объявляет — int32 BytesSent = 0;
524   Если (!Socket->Send(Data, BytesToSend, BytesSent))
526     Возвращает false
528   Обновляет BytesToSend операцией -= с BytesSent
529   Обновляет Data операцией += с BytesSent
531 Возвращает true
```

<a id="sym-476619"></a>

## FTcpMessageTransportConnection::SendHeader

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.cpp, строка 534 · function

```
bool FTcpMessageTransportConnection::SendHeader()
```

AST · строки 534–565

```
536 Если (bSentHeader)
538   Возвращает true
541 Объявляет — FScopeLock SendLock(&SendCriticalSection);
543 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
546 Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(5)))
548   Возвращает true
551 Объявляет — FArrayWriter HeaderData;
552 Объявляет — FTcpMessageHeader MessageHeader(LocalNodeId);
553 Операция — HeaderData << MessageHeader
555 Если (!BlockingSend(HeaderData.GetData(), sizeof(FTcpMessageHeader)))
557   Вызывает UE_LOGF(LogTcpMessaging, Verbose, "Header write failed with code %d", (int32)SocketSubsystem->GetLastErrorCode())
558   Возвращает false
561 Записывает в bSentHeader значение true
562 Обновляет TotalBytesSent операцией += с sizeof(FTcpMessageHeader)
564 Возвращает true
```

<a id="sym-476620"></a>

## FTcpMessageTransportConnection::FTcpMessageTransportConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 45 · prototype

```
FTcpMessageTransportConnection::FTcpMessageTransportConnection(FSocket * InSocket,const FIPv4Endpoint & InRemoteEndpoint,int32 InConnectionRetryDelay,int32 InConnectionRetryPeriod=0)
```

[Разбор связанной реализации](symbols-0477.md#sym-476599)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSocket The socket to use for this connection.
@param InRemoteAddress The IP endpoint of the remote client.
@param int32 InConnectionRetryDelay Delay before retrying connection, 0 disables
@param int32 InConnectionRetryPeriod period during which retrying connection, 0 means to retry only once
```

<a id="sym-476621"></a>

## FTcpMessageTransportConnection::~FTcpMessageTransportConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 48 · prototype

```
FTcpMessageTransportConnection::~FTcpMessageTransportConnection()
```

[Разбор связанной реализации](symbols-0477.md#sym-476600)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-476622"></a>

## FTcpMessageTransportConnection::Start

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 54 · prototype

```
void FTcpMessageTransportConnection::Start()
```

[Разбор связанной реализации](symbols-0477.md#sym-476601)

Комментарий исходника

```
Starts processing of the connection. Needs to be called immediately after construction
```

<a id="sym-476623"></a>

## FTcpMessageTransportConnection::Receive

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 63 · prototype

```
bool FTcpMessageTransportConnection::Receive(TSharedPtr<FTcpDeserializedMessage,ESPMode::ThreadSafe> & OutMessage,FGuid & OutSenderNodeId)
```

[Разбор связанной реализации](symbols-0477.md#sym-476602)

Комментарий исходника

```
Receives a message from the connection's inbox.

@param OutMessage will hold the received message, if any.
@return true if a message was returned, false otherwise.
@see Send
```

<a id="sym-476624"></a>

## FTcpMessageTransportConnection::Send

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 71 · prototype

```
bool FTcpMessageTransportConnection::Send(FTcpSerializedMessagePtr Message)
```

[Разбор связанной реализации](symbols-0477.md#sym-476603)

Комментарий исходника

```
Sends a serialized message through this connection.

@param Message The message to send.
@see Receive
```

<a id="sym-476625"></a>

## FTcpMessageTransportConnection::Close

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 74 · prototype

```
void FTcpMessageTransportConnection::Close()
```

[Разбор связанной реализации](symbols-0477.md#sym-476608)

Комментарий исходника

```
Closes this connection.
```

<a id="sym-476626"></a>

## FTcpMessageTransportConnection::GetTotalBytesReceived

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 81 · prototype

```
uint64 FTcpMessageTransportConnection::GetTotalBytesReceived() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476609)

Комментарий исходника

```
Gets the total number of bytes received from this connection.

@return Number of bytes.
```

<a id="sym-476627"></a>

## FTcpMessageTransportConnection::GetTotalBytesSent

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 88 · prototype

```
uint64 FTcpMessageTransportConnection::GetTotalBytesSent() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476610)

Комментарий исходника

```
Gets the total number of bytes received from this connection.

@return Number of bytes.
```

<a id="sym-476628"></a>

## FTcpMessageTransportConnection::GetName

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 95 · prototype

```
FText FTcpMessageTransportConnection::GetName() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476611)

Комментарий исходника

```
Gets the human readable name of the connection.

@return Connection name.
```

<a id="sym-476629"></a>

## FTcpMessageTransportConnection::GetUptime

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 102 · prototype

```
FTimespan FTcpMessageTransportConnection::GetUptime() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476612)

Комментарий исходника

```
Gets the amount of time that the connection has been established.

@return Time span.
```

<a id="sym-476630"></a>

## FTcpMessageTransportConnection::GetConnectionState

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 109 · prototype

```
EConnectionState FTcpMessageTransportConnection::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476613)

Комментарий исходника

```
Gets the current state of the connection.

@return EConnectionState current state.
```

<a id="sym-476631"></a>

## FTcpMessageTransportConnection::GetRemoteNodeId

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 116 · prototype

```
FGuid FTcpMessageTransportConnection::GetRemoteNodeId() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476614)

Комментарий исходника

```
Gets the remote node's id

@return FGuid the remote node's id, or and invalid FGuid if there is no current valid remote node id.
```

<a id="sym-476632"></a>

## FTcpMessageTransportConnection::GetRemoteEndpoint

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 123 · function

```
FIPv4Endpoint FTcpMessageTransportConnection::GetRemoteEndpoint() const
```

AST · строки 123–123

```
123 Возвращает RemoteEndpoint
```

<a id="sym-476633"></a>

## FTcpMessageTransportConnection::OnTcpMessageTransportConnectionStateChanged

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 130 · function

```
FOnTcpMessageTransportConnectionStateChanged & FTcpMessageTransportConnection::OnTcpMessageTransportConnectionStateChanged()
```

Границы Ctags · строки 130–133

```
132 Возвращает ConnectionStateChangedDelegate
```

<a id="sym-476634"></a>

## FTcpMessageTransportConnection::ReceiveMessages

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 143 · prototype

```
bool FTcpMessageTransportConnection::ReceiveMessages()
```

[Разбор связанной реализации](symbols-0477.md#sym-476615)

Комментарий исходника

```
Receives all pending messages from the socket.

@return true on success, false otherwise.
@see SendMessages
```

<a id="sym-476635"></a>

## FTcpMessageTransportConnection::SendHeader

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 150 · prototype

```
bool FTcpMessageTransportConnection::SendHeader()
```

[Разбор связанной реализации](symbols-0477.md#sym-476619)

Комментарий исходника

```
Sends header to the socket.

@return true on success, false otherwise.
```

<a id="sym-476636"></a>

## FTcpMessageTransportConnection::Init

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 156 · prototype

```
bool FTcpMessageTransportConnection::Init()
```

[Разбор связанной реализации](symbols-0477.md#sym-476604)

<a id="sym-476637"></a>

## FTcpMessageTransportConnection::Run

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 157 · prototype

```
uint32 FTcpMessageTransportConnection::Run()
```

[Разбор связанной реализации](symbols-0477.md#sym-476605)

<a id="sym-476638"></a>

## FTcpMessageTransportConnection::Stop

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 158 · prototype

```
void FTcpMessageTransportConnection::Stop()
```

[Разбор связанной реализации](symbols-0477.md#sym-476606)

<a id="sym-476639"></a>

## FTcpMessageTransportConnection::Exit

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 159 · prototype

```
void FTcpMessageTransportConnection::Exit()
```

[Разбор связанной реализации](symbols-0477.md#sym-476607)

<a id="sym-476640"></a>

## FTcpMessageTransportConnection::ChunkedBlockingSend

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 164 · prototype

```
bool FTcpMessageTransportConnection::ChunkedBlockingSend(const TArray<uint8> & Payload)
```

[Разбор связанной реализации](symbols-0477.md#sym-476617)

Комментарий исходника

```
Split the send data into chunks until all data is sent.
```

<a id="sym-476641"></a>

## FTcpMessageTransportConnection::BlockingSend

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpMessageTransportConnection.h, строка 167 · prototype

```
bool FTcpMessageTransportConnection::BlockingSend(const uint8 * Data,int32 BytesToSend)
```

[Разбор связанной реализации](symbols-0477.md#sym-476618)

Комментарий исходника

```
Try to send data, but if all data is not sent in one go, block on send until data is sent or an error occurs
```

<a id="sym-476642"></a>

## FTcpSerializeMessageTask::DoTask

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.cpp, строка 14 · function

```
void FTcpSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 14–64

```
16 Если (MessageContext->IsValid())
23   Объявляет — FArchive& Archive = SerializedMessage.Get();
25   Объявляет — const FTopLevelAssetPath& MessageType = MessageContext->GetMessageTypePathName();
26   Операция — Archive << const_cast<FTopLevelAssetPath&>(MessageType)
28   Объявляет — const FMessageAddress& Sender = MessageContext->GetSender();
29   Операция — Archive << const_cast<FMessageAddress&>(Sender)
31   Объявляет — const TArray<FMessageAddress>& Recipients = MessageContext->GetRecipients();
32   Операция — Archive << const_cast<TArray<FMessageAddress>&>(Recipients)
34   Объявляет — EMessageScope Scope = MessageContext->GetScope();
35   Операция — Archive << Scope
37   Объявляет — const FDateTime& TimeSent = MessageContext->GetTimeSent();
38   Операция — Archive << const_cast<FDateTime&>(TimeSent)
40   Объявляет — const FDateTime& Expiration = MessageContext->GetExpiration();
41   Операция — Archive << const_cast<FDateTime&>(Expiration)
43   Объявляет — int32 NumAnnotations = MessageContext->GetAnnotations().Num();
44   Операция — Archive << NumAnnotations
46   Перебор — for (const auto& AnnotationPair : MessageContext->GetAnnotations())
48     Операция — Archive << const_cast<FName&>(AnnotationPair.Key)
49     Операция — Archive << const_cast<FString&>(AnnotationPair.Value)
54   Объявляет — UScriptStruct* MessageTypeInfoPtr = MessageContext->GetMessageTypeInfo().Get();
55   Объявляет — FJsonStructSerializerBackend Backend(Archive, EStructSerializerBackendFlags::None);
56   Вызывает FStructSerializer::Serialize(MessageContext->GetMessage(), *MessageTypeInfoPtr, Backend)
59   Перебор — for (auto& Connection : RecipientConnections)
61     Вызывает Connection->Send(SerializedMessage)
```

<a id="sym-476643"></a>

## FTcpSerializeMessageTask::GetDesiredThread

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.cpp, строка 67 · function

```
ENamedThreads::Type FTcpSerializeMessageTask::GetDesiredThread()
```

AST · строки 67–70

```
69 Возвращает ENamedThreads::AnyThread
```

<a id="sym-476644"></a>

## FTcpSerializeMessageTask::GetStatId

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.cpp, строка 73 · function

```
TStatId FTcpSerializeMessageTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTcpSerializeMessageTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTcpSerializeMessageTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-476645"></a>

## FTcpSerializeMessageTask::GetSubsequentsMode

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.cpp, строка 79 · function

```
ESubsequentsMode::Type FTcpSerializeMessageTask::GetSubsequentsMode()
```

AST · строки 79–82

```
81 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-476646"></a>

## FTcpSerializeMessageTask::FTcpSerializeMessageTask

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.h, строка 26 · function

```
FTcpSerializeMessageTask::FTcpSerializeMessageTask(TSharedRef<IMessageContext,ESPMode::ThreadSafe> InMessageContext,FTcpSerializedMessageRef InSerializedMessage,const TArray<TSharedPtr<FTcpMessageTransportConnection>> & InRecipientConnections)
```

AST · строки 26–30

```
27 Инициализирует — : MessageContext(InMessageContext) , SerializedMessage(InSerializedMessage) , RecipientConnections(InRecipientConnections)
30 Пустое тело функции.
```

<a id="sym-476647"></a>

## FTcpSerializeMessageTask::DoTask

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.h, строка 40 · prototype

```
void FTcpSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476642)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on.
@param MyCompletionGraphEvent The completion event.
```

<a id="sym-476648"></a>

## FTcpSerializeMessageTask::GetDesiredThread

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.h, строка 47 · prototype

```
ENamedThreads::Type FTcpSerializeMessageTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-0477.md#sym-476643)

Комментарий исходника

```
Returns the name of the thread that this task should run on.

@return Thread name.
```

<a id="sym-476649"></a>

## FTcpSerializeMessageTask::GetStatId

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.h, строка 54 · prototype

```
TStatId FTcpSerializeMessageTask::GetStatId() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476644)

Комментарий исходника

```
Gets the task's stats tracking identifier.

@return Stats identifier.
```

<a id="sym-476650"></a>

## FTcpSerializeMessageTask::GetSubsequentsMode

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializeMessageTask.h, строка 61 · prototype

```
ESubsequentsMode::Type FTcpSerializeMessageTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-0477.md#sym-476645)

Комментарий исходника

```
Gets the mode for tracking subsequent tasks.

@return Always track subsequent tasks.
```

<a id="sym-476651"></a>

## FTcpSerializedMessage::FTcpSerializedMessage

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializedMessage.h, строка 18 · function

```
FTcpSerializedMessage::FTcpSerializedMessage()
```

AST · строки 18–20

```
19 Инициализирует — : FMemoryWriter(DataArray, true)
20 Пустое тело функции.
```

<a id="sym-476652"></a>

## FTcpSerializedMessage::CreateReader

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializedMessage.h, строка 31 · function

```
FArchive * FTcpSerializedMessage::CreateReader()
```

AST · строки 31–34

```
33 Возвращает new FMemoryReader(DataArray, true)
```

<a id="sym-476653"></a>

## FTcpSerializedMessage::GetDataArray

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Private/Transport/TcpSerializedMessage.h, строка 42 · function

```
const TArray<uint8> & FTcpSerializedMessage::GetDataArray()
```

Границы Ctags · строки 42–45

```
44 Возвращает DataArray
```

<a id="sym-476654"></a>

## ITcpMessagingModule::AddOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Public/ITcpMessagingModule.h, строка 18 · prototype

```
void ITcpMessagingModule::AddOutgoingConnection(const FString & Endpoint)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-476655"></a>

## ITcpMessagingModule::RemoveOutgoingConnection

Plugins/Messaging/TcpMessaging/Source/TcpMessaging/Public/ITcpMessagingModule.h, строка 19 · prototype

```
void ITcpMessagingModule::RemoveOutgoingConnection(const FString & Endpoint)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-476656"></a>

## UE::UdpMessaging::Trace::LexToString

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Internal/Trace/UdpMessagingTrace.h, строка 45 · prototype

```
const TCHAR * UE::UdpMessaging::Trace::LexToString(EUdpMessageLifecycleEvent InEvent)
```

[Разбор связанной реализации](symbols-0477.md#sym-476778)

<a id="sym-476657"></a>

## UE::UdpMessaging::Trace::OutputDiscoveredNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Internal/Trace/UdpMessagingTrace.h, строка 54 · prototype

```
void UE::UdpMessaging::Trace::OutputDiscoveredNode(uint16 ShortId,uint16 DiscoveredByShortId,const FGuid & NodeId,const FIPv4Endpoint & Endpoint,uint8 ProtocolVersion)
```

[Разбор связанной реализации](symbols-0477.md#sym-476779)

<a id="sym-476658"></a>

## UE::UdpMessaging::Trace::OutputMessageSummary

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Internal/Trace/UdpMessagingTrace.h, строка 56 · prototype

```
void UE::UdpMessaging::Trace::OutputMessageSummary(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,uint64 Size,uint32 NumSegments,EMessageFlags Flags)
```

[Разбор связанной реализации](symbols-0477.md#sym-476780)

<a id="sym-476659"></a>

## UE::UdpMessaging::Trace::OutputMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Internal/Trace/UdpMessagingTrace.h, строка 57 · prototype

```
void UE::UdpMessaging::Trace::OutputMessageTypeInfo(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,const TVariant<FName,FTopLevelAssetPath> & TypeInfo)
```

[Разбор связанной реализации](symbols-0477.md#sym-476781)

<a id="sym-476660"></a>

## UE::UdpMessaging::Trace::OutputMessageLifecycle

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Internal/Trace/UdpMessagingTrace.h, строка 58 · prototype

```
void UE::UdpMessaging::Trace::OutputMessageLifecycle(uint64 Cycle,uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,EUdpMessageLifecycleEvent Event)
```

[Разбор связанной реализации](symbols-0477.md#sym-476782)

<a id="sym-476661"></a>

## UE::UdpMessaging::Private::GetLocalNetworkInterfaceCardIPs

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.cpp, строка 14 · function

```
TArray<TSharedPtr<FString>> UE::UdpMessaging::Private::GetLocalNetworkInterfaceCardIPs()
```

AST · строки 14–35

```
16 Объявляет — TArray<TSharedPtr<FString>> LocalNetworkInterfaceCardIPs;
17 Ветка препроцессора — #if PLATFORM_WINDOWS
19   Объявляет — const FString DefaultRouteLocalAdapterAddress = TEXT("0.0.0.0:0");
20   Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(DefaultRouteLocalAdapterAddress))
23 Объявляет — const FString LocalHostIpAddress = TEXT("127.0.0.1:0");
24 Вызывает LocalNetworkInterfaceCardIPs.Add(MakeShared<FString>(LocalHostIpAddress))
26 Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
27 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(Addresses)
28 Перебор — for (TSharedPtr<FInternetAddr> Address : Addresses)
31   Вызывает LocalNetworkInterfaceCardIPs.AddUnique(MakeShared<FString>(Address->ToString(false) + ":0"))
34 Возвращает LocalNetworkInterfaceCardIPs
```

<a id="sym-476662"></a>

## SIpAddressComboBox::Construct

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.cpp, строка 38 · function

```
void SIpAddressComboBox::Construct(const FArguments & InArgs)
```

AST · строки 38–56

```
40 Записывает в OnIPAddressSelectedDelegate значение InArgs._OnIPAddressSelected
41 Записывает в LocalAdapterAddressSource значение UE::UdpMessaging::Private::GetLocalNetworkInterfaceCardIPs()
42 Операция — ChildSlot [ SAssignNew(LocalAdapterAddressComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&LocalAdapterAddressSource) .OnGenerateWidget(this, &SIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry) .OnSelectionChanged(this, &SIpAddressComboBox::OnIpAddressSelected) .Content() [ SAssignNew(IPAddressEditableTextBlock, SEditableText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(InArgs._InitialValue)) .OnTextCommitted(this, &SIpAddressComboBox::OnIPAddressTextCommmited) ] ]
```

<a id="sym-476663"></a>

## SIpAddressComboBox::OnIpAddressSelected

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.cpp, строка 58 · function

```
void SIpAddressComboBox::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

AST · строки 58–66

```
60 Объявляет — TSharedPtr<FString> SelectedIPAddress = LocalAdapterAddressComboBox->GetSelectedItem();
61 Если (SelectedIPAddress.IsValid())
63   Вызывает IPAddressEditableTextBlock->SetText(FText::FromString(*SelectedIPAddress))
64   Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(*InAddress.Get())
```

<a id="sym-476664"></a>

## SIpAddressComboBox::OnIPAddressTextCommmited

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.cpp, строка 68 · function

```
void SIpAddressComboBox::OnIPAddressTextCommmited(const FText & Text,ETextCommit::Type)
```

AST · строки 68–71

```
70 Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(Text.ToString())
```

<a id="sym-476665"></a>

## SIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.cpp, строка 73 · function

```
TSharedRef<SWidget> SIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry(TSharedPtr<FString> InAddress)
```

AST · строки 73–79

```
75 Возвращает SNew(STextBlock) .Text(FText::FromString(*InAddress)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-476666"></a>

## SIpAddressComboBox::DECLARE_DELEGATE_OneParam

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.h, строка 20 · function

```
SIpAddressComboBox::DECLARE_DELEGATE_OneParam(FOnChooseIP,FString)
```

Границы Ctags · строки 20–23

```
23 Пустое тело функции.
```

<a id="sym-476667"></a>

## SIpAddressComboBox::SLATE_ARGUMENT

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.h, строка 24 · prototype

```
SIpAddressComboBox::SLATE_ARGUMENT(FString,InitialValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-476668"></a>

## SIpAddressComboBox::OnIpAddressSelected

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.h, строка 43 · prototype

```
void SIpAddressComboBox::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

[Разбор связанной реализации](symbols-0477.md#sym-476663)

Комментарий исходника

```
Handles changes in the local adapter address combo box
```

<a id="sym-476669"></a>

## SIpAddressComboBox::OnIPAddressTextCommmited

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.h, строка 46 · prototype

```
void SIpAddressComboBox::OnIPAddressTextCommmited(const FText &,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0477.md#sym-476664)

Комментарий исходника

```
Called when the IP Address was commited in the editable text block
```

<a id="sym-476670"></a>

## SIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/SIpAddressComboBox.h, строка 49 · prototype

```
TSharedRef<SWidget> SIpAddressComboBox::GenerateLocalAdapterAddressComboBoxEntry(TSharedPtr<FString> InAddress)
```

[Разбор связанной реализации](symbols-0477.md#sym-476665)

Комментарий исходника

```
Generates an entry in the local adapter address combo box
```

<a id="sym-476671"></a>

## FUdpSettingsDetailsCustomization::MakeInstance

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FUdpSettingsDetailsCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FUdpSettingsDetailsCustomization>()
```

<a id="sym-476672"></a>

## FUdpSettingsDetailsCustomization::CustomizeDetails

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.cpp, строка 16 · function

```
void FUdpSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–20

```
18 Объявляет — UUdpMessagingSettings* Settings = GetMutableDefault<UUdpMessagingSettings>();
19 Вызывает CustomizeStringAsIpDropDown(Settings->UnicastEndpoint, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUdpMessagingSettings, UnicastEndpoint)), DetailBuilder)
```

<a id="sym-476673"></a>

## FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.cpp, строка 22 · function

```
void FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown(const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–43

```
24 Объявляет — IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(PropertyHandle);
26 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
27 Вызывает Row->GetDefaultWidgets(NameWidget, ValueWidget)
29 Операция — Row->CustomWidget() .NameContent() [ NameWidget->AsShared() ] .ValueContent() [ SNew(SIpAddressComboBox) .InitialValue(InitialValue) .OnIPAddressSelected_Lambda([PropertyHandle](const FString& SelectedIp) { PropertyHandle->SetPerObjectValue(0, SelectedIp); }) ]
```

<a id="sym-476674"></a>

## FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown::__anon54c952eb0102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.cpp, строка 39 · function

```
FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown::__anon54c952eb0102(const FString& SelectedIp)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [PropertyHandle]
40 Вызывает PropertyHandle->SetPerObjectValue(0, SelectedIp)
```

<a id="sym-476675"></a>

## FUdpSettingsDetailsCustomization::MakeInstance

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FUdpSettingsDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0477.md#sym-476671)

<a id="sym-476676"></a>

## FUdpSettingsDetailsCustomization::CustomizeDetails

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.h, строка 17 · prototype

```
void FUdpSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0477.md#sym-476672)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-476677"></a>

## FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Customization/UdpSettingsDetailsCustomization.h, строка 22 · prototype

```
void FUdpSettingsDetailsCustomization::CustomizeStringAsIpDropDown(const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0477.md#sym-476673)

<a id="sym-476678"></a>

## UE::UdpMessaging::FSocketSender::FSocketSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 18 · function

```
UE::UdpMessaging::FSocketSender::FSocketSender(FSocket * InSocket,const TCHAR * InDescription,const FOptions & InOptions)
```

AST · строки 18–47

```
19 Инициализирует — : Socket(InSocket) , SocketSubsystem(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)) , SocketAddr(SocketSubsystem->CreateInternetAddr()) , bStopping(false) , WaitTime(InOptions.WaitTime) , Description(InDescription) , TokenBucket(InOptions.BytesPerSec, InOptions.MaxBurstBytes)
27 Вызывает check(Socket != nullptr)
28 Вызывает check(Socket->GetSocketType() == SOCKTYPE_Datagram)
30 Вызывает Socket->GetAddress(*SocketAddr)
32 Объявляет — int32 NewSize = 0;
33 Вызывает Socket->SetSendBufferSize(InOptions.SendBufferSize, NewSize)
35 Записывает в WorkEvent значение FPlatformProcess::GetSynchEventFromPool()
36 Записывает в Thread значение FRunnableThread::Create(this, InDescription, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
39 Если (InOptions.SegmentOffloadSize != 0)
41   Вызывает TryEnableSegmentationOffload(InOptions.SegmentOffloadSize)
43 Иначе
45   Записывает в SegmentOffloadSize значение 0
```

<a id="sym-476679"></a>

## UE::UdpMessaging::FSocketSender::~FSocketSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 50 · function

```
UE::UdpMessaging::FSocketSender::~FSocketSender()
```

AST · строки 50–60

```
52 Если (Thread != nullptr)
54   Вызывает Thread->Kill(true)
55   Операция — delete Thread
58 Вызывает FPlatformProcess::ReturnSynchEventToPool(WorkEvent)
59 Записывает в WorkEvent значение nullptr
```

<a id="sym-476680"></a>

## UE::UdpMessaging::FSocketSender::Send

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 63 · function

```
bool UE::UdpMessaging::FSocketSender::Send(const TSharedRef<TArray<uint8>> & InData,const FIPv4Endpoint & InRecipient,bool bAllowSegmentation,bool bHighPriority)
```

AST · строки 63–87

```
70 Если (!bStopping)
72   Если (!bAllowSegmentation && SegmentOffloadSize > 0)
76     Вызывает checkf(InData->Num() <= SegmentOffloadSize, TEXT("Send data exceeds USO offload size, but bAllowSegmentation was false"))
80   Объявляет — TMpscQueue<FPacket>& Queue = bHighPriority ? PrioritySendQueue : SendQueue;
81   Вызывает Queue.Enqueue(InData, InRecipient)
82   Вызывает WorkEvent->Trigger()
83   Возвращает true
86 Возвращает false
```

<a id="sym-476681"></a>

## UE::UdpMessaging::FSocketSender::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 89 · function

```
uint32 UE::UdpMessaging::FSocketSender::Run()
```

AST · строки 89–108

```
91 Цикл с условием — while (!bStopping)
93   Объявляет — const EUpdateResult Result = Update(WaitTime);
94   Выбор ветви — switch (Result)
96     Ветка EUpdateResult::Done
97       Вызывает WorkEvent->Wait(WaitTime)
98       Переходит к следующей итерации — continue;
99     Ветка EUpdateResult::Retry
100       Переходит к следующей итерации — continue;
101     Ветка EUpdateResult::Fatal
102       Записывает в bStopping значение true
103       Возвращает 0
107 Возвращает 0
```

<a id="sym-476682"></a>

## UE::UdpMessaging::FSocketSender::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 111 · function

```
void UE::UdpMessaging::FSocketSender::Stop()
```

AST · строки 111–115

```
113 Записывает в bStopping значение true
114 Вызывает WorkEvent->Trigger()
```

<a id="sym-476683"></a>

## UE::UdpMessaging::FSocketSender::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 118 · function

```
FSocketSender::EUpdateResult UE::UdpMessaging::FSocketSender::Update(const FTimespan & InSocketWaitTime)
```

AST · строки 118–225

```
120 Цикл с условием — while (!PrioritySendQueue.IsEmpty() || !SendQueue.IsEmpty())
122   Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, InSocketWaitTime))
124     Возвращает EUpdateResult::Retry
127   Вызывает SCOPED_MESSAGING_TRACE(UdpMessaging_FSocketSender_Update)
129   Объявляет — const bool bIsPriority = !PrioritySendQueue.IsEmpty();
130   Объявляет — TMpscQueue<FPacket>& Queue = bIsPriority ? PrioritySendQueue : SendQueue;
132   Объявляет — const FPacket* Packet = Queue.Peek();
133   Объявляет — const FIPv4Endpoint Recipient = Packet->Recipient;
134   Объявляет — const int32 PacketNumBytes = Packet->Data->Num();
136   Объявляет — const int32 TokenBytes = PacketNumBytes + PacketHeaderBytes;
137   Объявляет — const bool bConsumedTokens = TokenBucket.TryConsume(TokenBytes);
138   Если (!bConsumedTokens && !bIsPriority)
140     Если (!ensure(TokenBytes <= TokenBucket.Max()))
142       Вызывает UE_LOGFMT(LogUdpMessaging, Error, "Packet size {TokenBytes} exceeds max burst size {MaxBytes}", TokenBytes, TokenBucket.Max())
146       Возвращает EUpdateResult::Fatal
149     Возвращает EUpdateResult::Retry
152   Объявляет — int32 SentNumBytes = 0;
153   Объявляет — const bool bSendResult = Socket->SendTo(Packet->Data->GetData(), PacketNumBytes, SentNumBytes, *Recipient.ToInternetAddr());
156   Объявляет — ESocketErrors SocketError = SE_NO_ERROR;
158   Если (!bSendResult)
160     Если (bConsumedTokens)
163       Вызывает TokenBucket.Credit(TokenBytes)
166     Записывает в SocketError значение SocketSubsystem->GetLastErrorCode()
167     Если (SocketError == SE_EWOULDBLOCK || SocketError == SE_ENOBUFS || SocketError == SE_EINTR)
170       Возвращает EUpdateResult::Retry
175   Записывает в Packet значение nullptr
176   Вызывает Queue.Dequeue()
178   Если (!bSendResult)
180     Объявляет — bool bFatalError;
181     Выбор ветви — switch (SocketError)
183       Ветка SE_ENETDOWN
184       Ветка SE_ENETUNREACH
185       Ветка SE_EHOSTDOWN
186       Ветка SE_EHOSTUNREACH
187       Ветка SE_EADDRNOTAVAIL
188         Записывает в bFatalError значение false
189         Выходит из ближайшего цикла или switch — break;
190       Ветка default
191         Записывает в bFatalError значение true
192         Выходит из ближайшего цикла или switch — break;
195     Если (!bFatalError)
198       Вызывает UE_LOGFMT(LogUdpMessaging, Verbose, "Sender {Description}: SendTo failed (destination: {Recipient}) ({ErrorStr})", Description, Recipient.ToString(), SocketSubsystem->GetSocketError(SocketError))
201       Переходит к следующей итерации — continue;
203     Иначе
205       Вызывает UE_LOGFMT(LogUdpMessaging, Error, "Sender {Description}: SendTo failed (destination: {Recipient}) ({ErrorStr})", Description, Recipient.ToString(), SocketSubsystem->GetSocketError(SocketError))
211   Если (SentNumBytes != PacketNumBytes)
213     Если (SentNumBytes >= 0)
216       Вызывает UE_LOGFMT(LogUdpMessaging, Error, "Sender {Description}: Incomplete send (destination: {Recipient}) ({Sent}/{Total} bytes)", Description, Recipient.ToString(), SentNumBytes, PacketNumBytes)
220     Возвращает EUpdateResult::Fatal
224 Возвращает EUpdateResult::Done
```

<a id="sym-476684"></a>

## UE::UdpMessaging::FSocketSender::TryEnableSegmentationOffload

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.cpp, строка 228 · function

```
void UE::UdpMessaging::FSocketSender::TryEnableSegmentationOffload(uint16 InSegmentOffloadSize)
```

AST · строки 228–247

```
230 Вызывает UE_LOGFMT(LogUdpMessaging, Log, "Sender {Description}: Attempting to enable segmentation offload", Description)
232 Если (Socket->SetSendSegmentationOffloadSize(InSegmentOffloadSize))
234   Вызывает UE_LOGFMT(LogUdpMessaging, Log, "Sender {Description}: Segmentation offload enabled ({SegmentSize} bytes)", Description, InSegmentOffloadSize)
237   Записывает в SegmentOffloadSize значение InSegmentOffloadSize
239 Иначе
241   Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
242   Вызывает UE_LOGFMT(LogUdpMessaging, Warning, "Sender {Description}: Failed to enable segmentation offload ({Error})", Description, SocketSubsystem->GetSocketError())
245   Записывает в SegmentOffloadSize значение 0
```

<a id="sym-476685"></a>

## UE::UdpMessaging::FSocketSender::FPacket::FPacket

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 40 · function

```
UE::UdpMessaging::FSocketSender::FPacket::FPacket()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-476686"></a>

## UE::UdpMessaging::FSocketSender::FPacket::FPacket

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 43 · function

```
UE::UdpMessaging::FSocketSender::FPacket::FPacket(const TSharedRef<TArray<uint8>> & InData,const FIPv4Endpoint & InRecipient)
```

AST · строки 43–46

```
44 Инициализирует — : Data(InData) , Recipient(InRecipient)
46 Пустое тело функции.
```

<a id="sym-476687"></a>

## UE::UdpMessaging::FSocketSender::FOptions::FOptions

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 76 · function

```
UE::UdpMessaging::FSocketSender::FOptions::FOptions()
```

AST · строки 76–81

```
77 Пустое тело функции.
```

<a id="sym-476688"></a>

## UE::UdpMessaging::FSocketSender::FSocketSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 91 · prototype

```
UE::UdpMessaging::FSocketSender::FSocketSender(FSocket * InSocket,const TCHAR * InDescription,const FOptions & InOptions=FOptions ())
```

[Разбор связанной реализации](symbols-0477.md#sym-476678)

Комментарий исходника

```
Creates and initializes a new socket sender.

@param InSocket The UDP socket to use for sending data.
@param InDescription The description text (for debugging).
@param InOptions Other configuration.
```

<a id="sym-476689"></a>

## UE::UdpMessaging::FSocketSender::~FSocketSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 94 · prototype

```
UE::UdpMessaging::FSocketSender::~FSocketSender()
```

[Разбор связанной реализации](symbols-0477.md#sym-476679)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-476690"></a>

## UE::UdpMessaging::FSocketSender::Send

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 105 · prototype

```
bool UE::UdpMessaging::FSocketSender::Send(const TSharedRef<TArray<uint8>> & InData,const FIPv4Endpoint & InRecipient,bool bAllowSegmentation=false,bool bHighPriority=false)
```

[Разбор связанной реализации](symbols-0477.md#sym-476680)

Комментарий исходника

```
Sends data to the specified recipient.

@param InData The data to send.
@param InRecipient The recipient.
@param bAllowSegmentation Pass true if you are intentionally sending more than `GetSegmentOffloadSize()` bytes.
@param bHighPriority Packets in this queue are always sent first.
@return true if the data will be sent, false otherwise.
```

<a id="sym-476691"></a>

## UE::UdpMessaging::FSocketSender::GetAddress

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 113 · function

```
const TSharedRef<FInternetAddr> & UE::UdpMessaging::FSocketSender::GetAddress() const
```

Границы Ctags · строки 113–113

```
113 Возвращает SocketAddr
```

<a id="sym-476692"></a>

## UE::UdpMessaging::FSocketSender::GetSegmentOffloadSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 116 · function

```
uint16 UE::UdpMessaging::FSocketSender::GetSegmentOffloadSize() const
```

AST · строки 116–116

```
116 Возвращает SegmentOffloadSize
```

<a id="sym-476693"></a>

## UE::UdpMessaging::FSocketSender::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 119 · function

```
FSingleThreadRunnable * UE::UdpMessaging::FSocketSender::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 119–122

```
121 Возвращает this
```

<a id="sym-476694"></a>

## UE::UdpMessaging::FSocketSender::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 124 · function

```
bool UE::UdpMessaging::FSocketSender::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–127

```
126 Возвращает true
```

<a id="sym-476695"></a>

## UE::UdpMessaging::FSocketSender::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 129 · prototype

```
uint32 UE::UdpMessaging::FSocketSender::Run()
```

[Разбор связанной реализации](symbols-0477.md#sym-476681)

<a id="sym-476696"></a>

## UE::UdpMessaging::FSocketSender::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 130 · prototype

```
void UE::UdpMessaging::FSocketSender::Stop()
```

[Разбор связанной реализации](symbols-0477.md#sym-476682)

<a id="sym-476697"></a>

## UE::UdpMessaging::FSocketSender::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 131 · function

```
void UE::UdpMessaging::FSocketSender::Exit()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-476698"></a>

## UE::UdpMessaging::FSocketSender::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 134 · function

```
void UE::UdpMessaging::FSocketSender::Tick()
```

AST · строки 134–137

```
136 Вызывает Update(FTimespan::Zero())
```

<a id="sym-476699"></a>

## UE::UdpMessaging::FSocketSender::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 145 · prototype

```
EUpdateResult UE::UdpMessaging::FSocketSender::Update(const FTimespan & InSocketWaitTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476683)

Комментарий исходника

```
Update this socket sender.

@param InSocketWaitTime Time to wait for socket write conditions.
```

<a id="sym-476700"></a>

## UE::UdpMessaging::FSocketSender::TryEnableSegmentationOffload

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/SocketSender.h, строка 147 · prototype

```
void UE::UdpMessaging::FSocketSender::TryEnableSegmentationOffload(uint16 InSegmentOffloadSize)
```

[Разбор связанной реализации](symbols-0477.md#sym-476684)

<a id="sym-476701"></a>

## UE::UdpMessaging::FLockFreeTokenBucket::FLockFreeTokenBucket

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/TokenBucket.h, строка 17 · function

```
UE::UdpMessaging::FLockFreeTokenBucket::FLockFreeTokenBucket(int64 InTokensPerSec,int64 InMaxBurstTokens)
```

AST · строки 17–25

```
18 Инициализирует — : TokensPerSec(InTokensPerSec) , MaxBurstTokens(InMaxBurstTokens)
21 Вызывает check(TokensPerSec > 0)
22 Вызывает check(MaxBurstTokens > 0)
24 Записывает в FullAtTimeCycles значение FPlatformTime::Cycles64()
```

<a id="sym-476702"></a>

## UE::UdpMessaging::FLockFreeTokenBucket::Max

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/TokenBucket.h, строка 27 · function

```
int64 UE::UdpMessaging::FLockFreeTokenBucket::Max() const
```

AST · строки 27–30

```
29 Возвращает MaxBurstTokens
```

<a id="sym-476703"></a>

## UE::UdpMessaging::FLockFreeTokenBucket::TryConsume

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/TokenBucket.h, строка 32 · function

```
bool UE::UdpMessaging::FLockFreeTokenBucket::TryConsume(int64 InConsumeTokens)
```

AST · строки 32–60

```
34 Вызывает check(InConsumeTokens > 0)
36 Если (UNLIKELY(!ensure(InConsumeTokens <= MaxBurstTokens)))
38   Возвращает false
41 Объявляет — const double SecondsPerCycle64 = FPlatformTime::GetSecondsPerCycle64();
42 Объявляет — int64 Expected = FullAtTimeCycles.load(std::memory_order_relaxed);
43 Объявляет — int64 Desired;
44 Тело цикла — do
46   Объявляет — const int64 NowCycles = FPlatformTime::Cycles64();
47   Объявляет — const double SecToFull = (Expected - NowCycles) * SecondsPerCycle64;
48   Объявляет — const int64 TokensAvailable = FMath::Clamp(MaxBurstTokens - SecToFull * TokensPerSec, 0ll, MaxBurstTokens);
49   Если (InConsumeTokens > TokensAvailable)
51     Возвращает false
54   Объявляет — const double ConsumedSec = InConsumeTokens / static_cast<double>(TokensPerSec);
55   Объявляет — const int64 ConsumedCycles = FMath::CeilToInt64(ConsumedSec / SecondsPerCycle64);
56   Записывает в Desired значение FMath::Max(Expected, NowCycles) + ConsumedCycles
44 Условие продолжения — (!FullAtTimeCycles.compare_exchange_weak(Expected, Desired))
59 Возвращает true
```

<a id="sym-476704"></a>

## UE::UdpMessaging::FLockFreeTokenBucket::Credit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/TokenBucket.h, строка 62 · function

```
void UE::UdpMessaging::FLockFreeTokenBucket::Credit(int64 InCreditTokens)
```

AST · строки 62–70

```
64 Вызывает check(InCreditTokens > 0)
66 Объявляет — const double SecondsPerCycle64 = FPlatformTime::GetSecondsPerCycle64();
67 Объявляет — const double CreditSec = InCreditTokens / static_cast<double>(TokensPerSec);
68 Объявляет — const int64 CreditCycles = FMath::CeilToInt64(CreditSec / SecondsPerCycle64);
69 Вызывает FullAtTimeCycles.fetch_sub(CreditCycles)
```

<a id="sym-476705"></a>

## FUdpMessageSegment::operator <<

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 95 · function

```
FArchive & FUdpMessageSegment::operator <<(FArchive & Ar,FHeader & Header)
```

Границы Ctags · строки 95–98

```
97 Возвращает Ar << Header.ProtocolVersion << Header.RecipientNodeId << Header.SenderNodeId << Header.SegmentType
```

<a id="sym-476706"></a>

## FUdpMessageSegment::FAbortChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 117 · function

```
void FUdpMessageSegment::FAbortChunk::Serialize(FArchive & Ar,uint8)
```

AST · строки 117–120

```
119 Операция — Ar << MessageId
```

<a id="sym-476707"></a>

## FUdpMessageSegment::FAcknowledgeChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 139 · function

```
void FUdpMessageSegment::FAcknowledgeChunk::Serialize(FArchive & Ar,uint8)
```

AST · строки 139–142

```
141 Операция — Ar << MessageId
```

<a id="sym-476708"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::FV10_11

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 159 · function

```
FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::FV10_11(FAcknowledgeSegmentsChunk & InChunk)
```

AST · строки 159–167

```
160 Инициализирует — : MessageId(InChunk.MessageId) , Chunk(InChunk)
163 Вызывает Algo::Transform(Chunk.Segments, Segments, [](uint32 Value) { return (uint16)Value; })
```

<a id="sym-476709"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::FV10_11::__anoncb69a1960102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 164 · function

```
FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::FV10_11::__anoncb69a1960102(uint32 Value)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает (uint16)Value
```

<a id="sym-476710"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 169 · function

```
void FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::Serialize(FArchive & Ar,uint8)
```

AST · строки 169–182

```
171 Операция — Ar << MessageId << Segments
174 Если (Ar.IsLoading())
176   Записывает в Chunk.MessageId значение MessageId
177   Вызывает Algo::Transform(Segments, Chunk.Segments, [](uint16 Value) { return (uint32)Value; })
```

<a id="sym-476711"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::Serialize::__anoncb69a1960202

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 178 · function

```
FUdpMessageSegment::FAcknowledgeSegmentsChunk::FV10_11::Serialize::__anoncb69a1960202(uint16 Value)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает (uint32)Value
```

<a id="sym-476712"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FAcknowledgeSegmentsChunk

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 198 · prototype

```
FUdpMessageSegment::FAcknowledgeSegmentsChunk::FAcknowledgeSegmentsChunk()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-476713"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::FAcknowledgeSegmentsChunk

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 200 · function

```
FUdpMessageSegment::FAcknowledgeSegmentsChunk::FAcknowledgeSegmentsChunk(int32 InMessageId,TArray<uint32> && InSegments)
```

AST · строки 200–203

```
201 Инициализирует — : MessageId(InMessageId) , Segments(MoveTemp(InSegments))
203 Пустое тело функции.
```

<a id="sym-476714"></a>

## FUdpMessageSegment::FAcknowledgeSegmentsChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 211 · function

```
void FUdpMessageSegment::FAcknowledgeSegmentsChunk::Serialize(FArchive & Ar,uint8 ProtocolVersion)
```

AST · строки 211–225

```
214 Если (ProtocolVersion > 11)
216   Операция — Ar << MessageId << Segments
220 Иначе
222   Объявляет — FV10_11 PreviousV10_11(*this);
223   Вызывает PreviousV10_11.Serialize(Ar, ProtocolVersion)
```

<a id="sym-476715"></a>

## FUdpMessageSegment::FDataChunk::FV10_11::FV10_11

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 249 · function

```
FUdpMessageSegment::FDataChunk::FV10_11::FV10_11(FDataChunk & InChunk)
```

AST · строки 249–258

```
250 Инициализирует — : MessageId(InChunk.MessageId) , MessageSize((int32)InChunk.MessageSize) , SegmentNumber((uint16)InChunk.SegmentNumber) , SegmentOffset((uint32)InChunk.SegmentOffset) , Sequence(InChunk.Sequence) , TotalSegments((uint16)InChunk.TotalSegments) , MessageFlags(InChunk.MessageFlags) , Chunk(InChunk)
258 Пустое тело функции.
```

<a id="sym-476716"></a>

## FUdpMessageSegment::FDataChunk::FV10_11::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 260 · function

```
void FUdpMessageSegment::FDataChunk::FV10_11::Serialize(FArchive & Ar,uint8 ProtocolVersion)
```

AST · строки 260–284

```
262 Операция — Ar << MessageId << MessageSize << SegmentNumber << SegmentOffset << Sequence << TotalSegments << Chunk.Data
269 Если (ProtocolVersion > 10)
271   Операция — Ar << MessageFlags
274 Если (Ar.IsLoading())
276   Записывает в Chunk.MessageId значение MessageId
277   Записывает в Chunk.MessageSize значение MessageSize
278   Записывает в Chunk.MessageFlags значение MessageFlags
279   Записывает в Chunk.SegmentNumber значение SegmentNumber
280   Записывает в Chunk.SegmentOffset значение SegmentOffset
281   Записывает в Chunk.TotalSegments значение TotalSegments
282   Записывает в Chunk.Sequence значение Sequence
```

<a id="sym-476717"></a>

## FUdpMessageSegment::FDataChunk::FDataChunk

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 324 · prototype

```
FUdpMessageSegment::FDataChunk::FDataChunk()
```

Явное объявление · строки 324–324

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-476718"></a>

## FUdpMessageSegment::FDataChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 332 · function

```
void FUdpMessageSegment::FDataChunk::Serialize(FArchive & Ar,uint8 ProtocolVersion)
```

AST · строки 332–352

```
335 Если (ProtocolVersion > 11)
337   Операция — Ar << MessageId << MessageSize << MessageFlags << SegmentNumber << SegmentOffset << TotalSegments << Sequence << Data
347 Иначе
349   Объявляет — FV10_11 PreviousV10_11(*this);
350   Вызывает PreviousV10_11.Serialize(Ar, ProtocolVersion)
```

<a id="sym-476719"></a>

## FUdpMessageSegment::FRetransmitChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 379 · function

```
void FUdpMessageSegment::FRetransmitChunk::Serialize(FArchive & Ar,uint8)
```

AST · строки 379–382

```
381 Операция — Ar << MessageId << Segments
```

<a id="sym-476720"></a>

## FUdpMessageSegment::FRetransmitChunk::GetMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 384 · function

```
int32 FUdpMessageSegment::FRetransmitChunk::GetMessageId(FArchive & Ar)
```

AST · строки 384–389

```
386 Объявляет — int32 Id;
387 Операция — Ar << Id
388 Возвращает Id
```

<a id="sym-476721"></a>

## FUdpMessageSegment::FTimeoutChunk::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessageSegment.h, строка 409 · function

```
void FUdpMessageSegment::FTimeoutChunk::Serialize(FArchive & Ar,uint8)
```

AST · строки 409–412

```
411 Операция — Ar << MessageId
```

<a id="sym-476722"></a>

## FUdpMessagingTime::Now

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 15 · function

```
FUdpMessagingTime FUdpMessagingTime::Now()
```

AST · строки 15–18

```
17 Возвращает { .Cycles = static_cast<int64>(FPlatformTime::Cycles64()) }
```

<a id="sym-476723"></a>

## FUdpMessagingTime::EstimatedLocalDateTime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 20 · function

```
FDateTime FUdpMessagingTime::EstimatedLocalDateTime() const
```

AST · строки 20–25

```
22 Объявляет — const FUdpMessagingTime RelNow = Now();
23 Объявляет — const FDateTime AbsNow = FDateTime::Now();
24 Возвращает AbsNow - (RelNow - *this)
```

<a id="sym-476724"></a>

## FUdpMessagingTime::operator -

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 27 · function

```
FTimespan FUdpMessagingTime::operator -(FUdpMessagingTime Other) const
```

AST · строки 27–30

```
29 Возвращает FTimespan::FromSeconds((Cycles - Other.Cycles) * FPlatformTime::GetSecondsPerCycle64())
```

<a id="sym-476725"></a>

## FUdpMessagingTime::operator +

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 32 · prototype

```
auto FUdpMessagingTime::operator +(FUdpMessagingTime Other) const
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-476726"></a>

## FUdpMessagingTime::operator +=

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 33 · prototype

```
auto FUdpMessagingTime::operator +=(FUdpMessagingTime Other) const
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-476727"></a>

## FUdpMessagingTime::operator -

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 35 · function

```
FUdpMessagingTime FUdpMessagingTime::operator -(FTimespan Other) const
```

AST · строки 35–39

```
37 Объявляет — const int64 Delta = FMath::RoundToInt64(Other.GetTotalSeconds() / FPlatformTime::GetSecondsPerCycle64());
38 Возвращает { .Cycles = Cycles - Delta }
```

<a id="sym-476728"></a>

## FUdpMessagingTime::operator +

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 41 · function

```
FUdpMessagingTime FUdpMessagingTime::operator +(FTimespan Other) const
```

AST · строки 41–45

```
43 Объявляет — const int64 Delta = FMath::RoundToInt64(Other.GetTotalSeconds() / FPlatformTime::GetSecondsPerCycle64());
44 Возвращает { .Cycles = Cycles + Delta }
```

<a id="sym-476729"></a>

## FUdpMessagingTime::operator ==

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 51 · function

```
bool FUdpMessagingTime::operator ==(FUdpMessagingTime Other) const
```

Результат определяет оператор == для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 51–51

```
51 Возвращает Cycles == Other.Cycles
```

<a id="sym-476730"></a>

## FUdpMessagingTime::operator !=

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 52 · function

```
bool FUdpMessagingTime::operator !=(FUdpMessagingTime Other) const
```

Результат определяет оператор != для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 52–52

```
52 Возвращает Cycles != Other.Cycles
```

<a id="sym-476731"></a>

## FUdpMessagingTime::operator >

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 53 · function

```
bool FUdpMessagingTime::operator >(FUdpMessagingTime Other) const
```

Результат определяет оператор > для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 53–53

```
53 Возвращает Cycles > Other.Cycles
```

<a id="sym-476732"></a>

## FUdpMessagingTime::operator >=

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 54 · function

```
bool FUdpMessagingTime::operator >=(FUdpMessagingTime Other) const
```

Результат определяет оператор >= для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 54–54

```
54 Возвращает Cycles >= Other.Cycles
```

<a id="sym-476733"></a>

## FUdpMessagingTime::operator <

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 55 · function

```
bool FUdpMessagingTime::operator <(FUdpMessagingTime Other) const
```

Результат определяет оператор < для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 55–55

```
55 Возвращает Cycles < Other.Cycles
```

<a id="sym-476734"></a>

## FUdpMessagingTime::operator <=

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Shared/UdpMessagingTime.h, строка 56 · function

```
bool FUdpMessagingTime::operator <=(FUdpMessagingTime Other) const
```

Результат определяет оператор <= для левого операнда Cycles и правого операнда Other.Cycles.

AST · строки 56–56

```
56 Возвращает Cycles <= Other.Cycles
```

<a id="sym-476735"></a>

## RunSegmentationTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageSegmenterTest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUdpMessageSegmenterTest,"System.Core.Messaging.Transports.Udp.UdpMessageSegmenter",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)void RunSegmentationTest(FAutomationTestBase & Test,uint32 MessageSize,uint16 SegmentPayloadSize,bool WithReliableMessages)
```

AST · строки 15–179

```
17 Вызывает check(MessageSize < (uint32)255 * SegmentPayloadSize)
19 Объявляет — uint16 NumSegments = (MessageSize + SegmentPayloadSize - 1) / SegmentPayloadSize;
20 Вызывает Test.AddInfo(FString::Printf(TEXT("Segmenting message of size %i with %i payloads of size %i (Reliable=%d)..."), MessageSize, NumSegments, SegmentPayloadSize, WithReliableMessages))
24 Объявляет — TSharedRef<FUdpSerializedMessage> Message = MakeShared<FUdpSerializedMessage>( EUdpMessageFormat::CborPlatformEndianness, UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION, WithReliableMessages ? EMessageFlags::Reliable : EMessageFlags::None);
28 Цикл — for (uint8 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
31   Цикл — for (uint16 Offset = 0; (Offset < SegmentPayloadSize) && (Message->TotalSize() < MessageSize); ++Offset)
33     Операция — *Message << SegmentIndex
37 Вызывает Message->UpdateState(EUdpSerializedMessageState::Complete)
40 Объявляет — const uint16 SegmentSize = IntCastChecked<uint16>((uint32)SegmentPayloadSize + FUdpMessageSegmenter::GetDataSegmentHeaderSize());
41 Объявляет — FUdpMessageSegmenter Segmenter = FUdpMessageSegmenter(Message, SegmentSize);
43 Объявляет — const bool bInitializeResult = Segmenter.TryInitialize();
44 Вызывает Test.TestTrue(TEXT("Attempting to initialize the segmenter succeeds"), bInitializeResult)
46 Вызывает Test.TestEqual(TEXT("Our calculation of segment count must match the segmenter"), Segmenter.GetSegmentCount(), NumSegments)
50 Вызывает Test.TestEqual(TEXT("The message size must match the actual message size"), Segmenter.GetMessageSize(), Message->TotalSize())
51 Вызывает Test.TestEqual(TEXT("The total number of segments must match the actual number of segments in the message"), Segmenter.GetSegmentCount(), (uint32)NumSegments)
56 Вызывает Test.TestEqual(TEXT("The initial number of pending segments must match the total number of segments in the message"), Segmenter.GetPendingSendSegmentsCount(), (uint32)NumSegments)
57 Вызывает Test.TestFalse(TEXT("Segmentation of a non-empty message must not be complete initially"), Segmenter.IsSendingComplete())
62 Объявляет — TArray<uint8> OutData;
63 Объявляет — uint32 OutSegmentNumber;
65 Вызывает Segmenter.GetNextPendingSegment(OutData, OutSegmentNumber)
67 Вызывает Test.TestEqual(TEXT("The number of pending segments must not change when peeking at a pending segment"), Segmenter.GetPendingSendSegmentsCount(), (uint32)NumSegments)
70 Объявляет — uint32 GeneratedSegmentCount = 0;
74 Объявляет — TArray<uint8> OutData;
75 Объявляет — uint32 OutSegmentNumber = 0;
76 Объявляет — uint32 NumInvalidSegments = 0;
77 Объявляет — uint32 NumSends = 0;
79 Цикл с условием — while (Segmenter.GetNextPendingSegment(OutData, OutSegmentNumber))
81   Вызывает Test.TestFalse(TEXT("IsSendingComplete should return false for the segment until all segments are sent"), Segmenter.IsSendingComplete())
84   Вызывает Segmenter.MarkAsSent(TArrayBuilder<uint32>().Add(OutSegmentNumber))
85   Операция — NumSends++
88   Вызывает Test.TestEqual(TEXT("The number of pending send segments must be the total count minus those sent"), Segmenter.GetPendingSendSegmentsCount(), NumSegments - NumSends)
90   Вызывает Test.TestEqual(TEXT("The number of bits in the pending segment array must match the returned count"), Segmenter.GetPendingSendSegments().CountSetBits(), Segmenter.GetPendingSendSegmentsCount())
93   Если (WithReliableMessages)
95     Вызывает Test.TestEqual(TEXT("The number of acknowledged segments should be 0 after sending"), Segmenter.GetAcknowledgedSegmentsCount(), 0)
96     Вызывает Test.TestEqual(TEXT("The number of bits in the pending acknowledgement array must be zero"), Segmenter.GetAcknowledgedSegments().CountSetBits(), 0)
97     Вызывает Test.TestFalse(TEXT("The message should have outstanding acknowledgements"), Segmenter.AreAcknowledgementsComplete())
99   Иначе
101     Вызывает Test.TestEqual(TEXT("Unreliable messages should not have any received ack segments"), Segmenter.GetAcknowledgedSegmentsCount(), 0)
102     Вызывает Test.TestEqual(TEXT("The bits in the pending acknowledgement array must be zero for unreliable messages"), Segmenter.GetAcknowledgedSegments().CountSetBits(), 0)
103     Вызывает Test.TestTrue(TEXT("Unreliable messages should always be marked as ack's being complete"), Segmenter.AreAcknowledgementsComplete())
106   Операция — ++GeneratedSegmentCount
109   Объявляет — int32 ExpectedSegmentSize = (OutSegmentNumber == (NumSegments - 1)) ? MessageSize % SegmentPayloadSize : SegmentPayloadSize;
113   Если (ExpectedSegmentSize == 0)
115     Записывает в ExpectedSegmentSize значение SegmentPayloadSize
118   Если (OutData.Num() != ExpectedSegmentSize)
120     Операция — ++NumInvalidSegments
122     Переходит к следующей итерации — continue;
126   Перебор — for (const auto& Element : OutData)
128     Если (OutSegmentNumber != Element)
130       Операция — ++NumInvalidSegments
135 Вызывает Test.TestTrue(TEXT("IsSendingComplete should return true after all segments are sent"), Segmenter.IsSendingComplete())
137 Если (WithReliableMessages)
139   Вызывает Test.TestFalse(TEXT("AreAcknowledgementsComplete should return false after all segments for a reliable message are sent"), Segmenter.AreAcknowledgementsComplete())
144   Объявляет — auto SegmentsToRetransmit = TArrayBuilder<uint16>().Add(OutSegmentNumber);
145   Вызывает Segmenter.MarkForRetransmission(SegmentsToRetransmit)
146   Вызывает Test.TestFalse(TEXT("Marking an outstanding segment for restransmission should result in sending being incomplete"), Segmenter.IsSendingComplete())
149   Объявляет — uint32 NumAckd = 0;
150   Цикл — for (uint32 i = 0; i < NumSends; i++)
152     Вызывает Segmenter.MarkAsAcknowledged(TArrayBuilder<uint32>().Add(NumAckd++))
153     Вызывает Test.TestEqual(TEXT("The number of bits in the pending acknowledgement array must match the internal count"), Segmenter.GetAcknowledgedSegments().CountSetBits(), Segmenter.GetAcknowledgedSegmentsCount())
157   Объявляет — auto SegmentsToSend = TArrayBuilder<uint32>().Add(OutSegmentNumber);
158   Вызывает Segmenter.MarkAsSent(SegmentsToSend)
159   Вызывает Test.TestTrue(TEXT("Retransmitting an outstanding segment should result in sending being complete"), Segmenter.IsSendingComplete())
162   Вызывает Test.TestTrue(TEXT("MarkForRetransmission should not cause the state of an acknowledged packet to change"), Segmenter.AreAcknowledgementsComplete())
164 Иначе
166   Вызывает Test.TestTrue(TEXT("AreAcknowledgementsComplete should always be true for an unreliable message"), Segmenter.AreAcknowledgementsComplete())
170 Вызывает Test.TestEqual(TEXT("The number of generated segments must match the total number of segments in the message"), GeneratedSegmentCount, (uint32)NumSegments)
171 Вызывает Test.TestEqual(TEXT("The number of invalid segments must be zero"), NumInvalidSegments, 0u)
176 Вызывает Test.TestEqual(TEXT("The number of pending segments must be zero after segmentation is complete"), Segmenter.GetPendingSendSegmentsCount(), 0u)
177 Вызывает Test.TestTrue(TEXT("Segmentation must be complete when there are no more pending segments"), Segmenter.IsSendingComplete())
```

<a id="sym-476736"></a>

## FUdpMessageSegmenterTest::RunTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageSegmenterTest.cpp, строка 182 · function

```
bool FUdpMessageSegmenterTest::RunTest(const FString & Parameters)
```

AST · строки 182–202

```
184 Объявляет — bool ReliableOptions[] = {false, true};
186 Перебор — for(bool WithReliable : ReliableOptions)
189   Вызывает RunSegmentationTest(*this, 123, 1024, WithReliable)
192   Вызывает RunSegmentationTest(*this, 1024, 1024, WithReliable)
195   Вызывает RunSegmentationTest(*this, 100000, 1024, WithReliable)
198   Вызывает RunSegmentationTest(*this, 131072, 1024, WithReliable)
201 Возвращает true
```

<a id="sym-476737"></a>

## EmptyLinkFunctionForStaticInitializationUdpMessageSegmenterTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageSegmenterTest.cpp, строка 205 · function

```
void EmptyLinkFunctionForStaticInitializationUdpMessageSegmenterTest()
```

AST · строки 205–209

```
206 Пустое тело функции.
```

<a id="sym-476738"></a>

## FUdpMessageTransportTestState::FUdpMessageTransportTestState

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 19 · function

```
FUdpMessageTransportTestState::FUdpMessageTransportTestState(FAutomationTestBase & InTest,const FIPv4Endpoint & UnicastEndpoint,const FIPv4Endpoint & MulticastEndpoint,uint8 MulticastTimeToLive)
```

AST · строки 19–27

```
20 Инициализирует — : NumReceivedMessages(0)
22 Объявляет — TArray<FIPv4Endpoint> StaticEndpoints;
23 Объявляет — TArray<FString> ExcludeEndpoints;
24 Записывает в Transport значение MakeShared<FUdpMessageTransport, ESPMode::ThreadSafe>(UnicastEndpoint, MulticastEndpoint, MoveTemp(StaticEndpoints), MoveTemp(ExcludeEndpoints), MulticastTimeToLive)
```

<a id="sym-476739"></a>

## FUdpMessageTransportTestState::GetDiscoveredNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 31 · function

```
const TArray<FGuid> & FUdpMessageTransportTestState::GetDiscoveredNodes() const
```

Границы Ctags · строки 31–34

```
33 Возвращает DiscoveredNodes
```

<a id="sym-476740"></a>

## FUdpMessageTransportTestState::GetLostNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 36 · function

```
const TArray<FGuid> & FUdpMessageTransportTestState::GetLostNodes() const
```

Границы Ctags · строки 36–39

```
38 Возвращает LostNodes
```

<a id="sym-476741"></a>

## FUdpMessageTransportTestState::GetNumReceivedMessages

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 41 · function

```
int32 FUdpMessageTransportTestState::GetNumReceivedMessages() const
```

AST · строки 41–44

```
43 Возвращает NumReceivedMessages
```

<a id="sym-476742"></a>

## FUdpMessageTransportTestState::Publish

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 46 · function

```
bool FUdpMessageTransportTestState::Publish(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 46–49

```
48 Возвращает Transport->TransportMessage(Context, TArray<FGuid>())
```

<a id="sym-476743"></a>

## FUdpMessageTransportTestState::Start

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 51 · function

```
bool FUdpMessageTransportTestState::Start()
```

Возвращает результат Transport->StartTransport с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Transport->StartTransport(*this)
```

<a id="sym-476744"></a>

## FUdpMessageTransportTestState::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 56 · function

```
void FUdpMessageTransportTestState::Stop()
```

Передаёт управление Transport->StopTransport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Transport->StopTransport()
```

<a id="sym-476745"></a>

## FUdpMessageTransportTestState::DiscoverTransportNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 65 · function

```
void FUdpMessageTransportTestState::DiscoverTransportNode(const FGuid & NodeId)
```

Передаёт управление DiscoveredNodes.Add с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает DiscoveredNodes.Add(NodeId)
```

<a id="sym-476746"></a>

## FUdpMessageTransportTestState::ForgetTransportNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 70 · function

```
void FUdpMessageTransportTestState::ForgetTransportNode(const FGuid & NodeId)
```

Передаёт управление LostNodes.Add с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает LostNodes.Add(NodeId)
```

<a id="sym-476747"></a>

## FUdpMessageTransportTestState::ReceiveTransportMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 75 · function

```
void FUdpMessageTransportTestState::ReceiveTransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & NodeId)
```

AST · строки 75–80

```
77 Вызывает FPlatformAtomics::InterlockedIncrement(&NumReceivedMessages)
78 Объявляет — FScopeLock LastMessageContextScopeLock(&LastMessageContextLock);
79 Записывает в LastMessageContext значение Context
```

<a id="sym-476748"></a>

## FUdpMessageTransportTestState::GetLastMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 82 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FUdpMessageTransportTestState::GetLastMessage() const
```

AST · строки 82–86

```
84 Объявляет — FScopeLock LastMessageContextScopeLock(&LastMessageContextLock);
85 Возвращает LastMessageContext
```

<a id="sym-476749"></a>

## FUdpMessageTransportTestState::TestWildcardEndpointExclusion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 90 · prototype

```
void FUdpMessageTransportTestState::TestWildcardEndpointExclusion()
```

Реализация для этой записи пока не установлена.

<a id="sym-476750"></a>

## FUdpMessageTransportTestExclusionList::RunTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 102 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUdpMessageTransportTestExclusionList,"System.Core.Messaging.Transports.Udp.UdpMessageTransportExclusionList",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FUdpMessageTransportTestExclusionList::RunTest(const FString & Parameters)
```

AST · строки 102–132

```
104 Объявляет — const FIPv4Endpoint SimpleEndpoint(FIPv4Address(192, 168, 10, 120), 12777);
106 Объявляет — TArray<FString> PassTests = { TEXT("192.16?.10.*"), TEXT("192.168.10.120"), TEXT("192.168.10.*:0"), TEXT("192.168.10.120:12777"), TEXT("*.*.*.*:12777") };
113 Перебор — for (const FString& Test : PassTests)
115   Вызывает AddInfo(FString::Printf(TEXT("Testing wildcard string %s against target %s"), *Test, *SimpleEndpoint.ToString()))
116   Вызывает TestTrue(TEXT("Wilcard match should succeed."), FUdpMessageTransport::MatchesEndpoint(Test, SimpleEndpoint))
119 Объявляет — TArray<FString> FailTests = { TEXT("192.168.10.11"), TEXT("192.168.10.120:1210"), TEXT("192.168.*.55:0"), TEXT("192.168.11.11") };
126 Перебор — for (const FString& Test : FailTests)
128   Вызывает AddInfo(FString::Printf(TEXT("Testing wildcard string %s against target %s"), *Test, *SimpleEndpoint.ToString()))
129   Вызывает TestFalse(TEXT("Wilcard match should not succeed."), FUdpMessageTransport::MatchesEndpoint(Test, SimpleEndpoint))
131 Возвращает true
```

<a id="sym-476751"></a>

## FUdpMessageTransportTest::RunTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 134 · function

```
bool FUdpMessageTransportTest::RunTest(const FString & Parameters)
```

AST · строки 134–249

```
136 Объявляет — const FIPv4Endpoint MulticastEndpoint(FIPv4Address(231, 0, 0, 1), 7777);
137 Объявляет — const FIPv4Endpoint UnicastEndpoint = FIPv4Endpoint::Any;
138 Объявляет — const uint8 MulticastTimeToLive = 0;
139 Объявляет — const int32 NumTestMessages = 10000;
140 Объявляет — const int32 MessageSize = 1280;
143 Объявляет — FUdpMessageTransportTestState Transport1(*this, UnicastEndpoint, MulticastEndpoint, MulticastTimeToLive);
144 Объявляет — const auto& DiscoveredNodes1 = Transport1.GetDiscoveredNodes();
146 Объявляет — FUdpMessageTransportTestState Transport2(*this, UnicastEndpoint, MulticastEndpoint, MulticastTimeToLive);
147 Объявляет — const auto& DiscoveredNodes2 = Transport2.GetDiscoveredNodes();
151 Вызывает Transport1.Start()
152 Вызывает FPlatformProcess::Sleep(3.0f)
154 Вызывает TestTrue(TEXT("A single message transport must not discover any remote nodes"), DiscoveredNodes1.Num() == 0)
156 Вызывает Transport2.Start()
157 Вызывает FPlatformProcess::Sleep(3.0f)
159 Если (DiscoveredNodes1.Num() == 0)
161   Вызывает AddError(TEXT("The first transport did not discover any nodes"))
162   Возвращает false
165 Если (DiscoveredNodes2.Num() == 0)
167   Вызывает AddError(TEXT("The second transport did not discover any nodes"))
168   Возвращает false
171 Вызывает TestTrue(TEXT("The first transport must discover exactly one node"), DiscoveredNodes1.Num() == 1)
172 Вызывает TestTrue(TEXT("The second transport must discover exactly one node"), DiscoveredNodes2.Num() == 1)
173 Вызывает TestTrue(TEXT("The discovered node IDs must be valid"), DiscoveredNodes1[0].IsValid() && DiscoveredNodes2[0].IsValid())
174 Вызывает TestTrue(TEXT("The discovered node IDs must be unique"), DiscoveredNodes1[0] != DiscoveredNodes2[0])
177 Если (HasAnyErrors())
179   Возвращает false
184 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
186 Цикл — for (int32 Count = 0; Count < NumTestMessages; ++Count)
188   Объявляет — FUdpMockMessage* Message = FMessageEndpoint::MakeMessage<FUdpMockMessage>(MessageSize);
190   Объявляет — TSharedRef<IMessageContext, ESPMode::ThreadSafe> Context = MakeShareable(new FUdpMockMessageContext(Message, StartTime, EMessageFlags::Reliable));
192   Вызывает Transport1.Publish(Context)
195 Вызывает AddInfo(FString::Printf(TEXT("Sent %i messages in %s"), NumTestMessages, *(FDateTime::UtcNow() - StartTime).ToString()))
197 Цикл с условием — while ((Transport2.GetNumReceivedMessages() < NumTestMessages) && ((FDateTime::UtcNow() - StartTime) < FTimespan::FromSeconds(120.0)))
199   Вызывает FPlatformProcess::Sleep(0.0f)
202 Вызывает AddInfo(FString::Printf(TEXT("Received %i messages in %s"), Transport2.GetNumReceivedMessages(), *(FDateTime::UtcNow() - StartTime).ToString()))
203 Вызывает TestTrue(TEXT("All sent messages must have been received"), Transport2.GetNumReceivedMessages() == NumTestMessages)
206 Если (Transport2.GetNumReceivedMessages() != NumTestMessages)
208   Возвращает false
212 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
215 Объявляет — const int32 LargeMessageSize = 1024*1024*100;
216 Объявляет — FUdpMockMessage* MockMessageToSend = FMessageEndpoint::MakeMessage<FUdpMockMessage>(LargeMessageSize);
218 Объявляет — TSharedRef<IMessageContext, ESPMode::ThreadSafe> Context = MakeShareable(new FUdpMockMessageContext(MockMessageToSend, StartTime, EMessageFlags::Reliable));
220 Объявляет — const uint32 SenderCRC = MockMessageToSend->ComputeCRC();
221 Вызывает Transport1.Publish(Context)
223 Цикл с условием — while ((Transport2.GetNumReceivedMessages() < NumTestMessages+1) && ((FDateTime::UtcNow() - StartTime) < FTimespan::FromSeconds(120.0)))
225   Вызывает FPlatformProcess::Sleep(0.0f)
228 Если ((Transport2.GetNumReceivedMessages() == NumTestMessages+1))
230   Объявляет — TSharedPtr<IMessageContext, ESPMode::ThreadSafe> ReceivedContext = Transport2.GetLastMessage();
231   Объявляет — const UScriptStruct* MessageTypeInfo = Context->GetMessageTypeInfo().Get();
233   Объявляет — const bool bIsAMockMessage = MessageTypeInfo->IsChildOf(FUdpMockMessage::StaticStruct());
234   Вызывает TestTrue(TEXT("Is Udp Mock Message"), bIsAMockMessage)
236   Если (bIsAMockMessage)
238     Объявляет — const FUdpMockMessage* ReceivedMockMessage = static_cast<const FUdpMockMessage*>(Context->GetMessage());
239     Вызывает TestTrue(TEXT("Mock message size matches"), ReceivedMockMessage->Data.Num() == MockMessageToSend->Data.Num())
240     Объявляет — const uint32 ReceiverCRC = ReceivedMockMessage->ComputeCRC();
241     Вызывает TestTrue(TEXT("CRC Match for large message send. "), ReceiverCRC == SenderCRC)
244   Вызывает AddInfo(TEXT("Completed large message test."))
248 Возвращает true
```

<a id="sym-476752"></a>

## EmptyLinkFunctionForStaticInitializationUdpMessageTransportTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessageTransportTest.cpp, строка 252 · function

```
void EmptyLinkFunctionForStaticInitializationUdpMessageTransportTest()
```

AST · строки 252–255

```
253 Пустое тело функции.
```

<a id="sym-476753"></a>

## FUdpMockMessage::GENERATED_USTRUCT_BODY

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 14 · prototype

```
FUdpMockMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-476754"></a>

## FUdpMockMessage::FUdpMockMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 19 · function

```
FUdpMockMessage::FUdpMockMessage()
```

Передаёт управление Data.AddUninitialized с аргументами 64. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Data.AddUninitialized(64)
```

<a id="sym-476755"></a>

## FUdpMockMessage::FUdpMockMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 24 · function

```
FUdpMockMessage::FUdpMockMessage(int32 DataSize)
```

Передаёт управление Data.AddUninitialized с аргументами DataSize. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Data.AddUninitialized(DataSize)
```

<a id="sym-476756"></a>

## FUdpMockMessage::Serialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 29 · function

```
bool FUdpMockMessage::Serialize(FArchive & Ar)
```

AST · строки 29–39

```
31 Объявляет — int32 Num = Data.Num();
32 Операция — Ar << Num
33 Если (Ar.IsLoading())
35   Вызывает Data.AddUninitialized(Num)
37 Вызывает Ar.Serialize(Data.GetData(), Num)
38 Возвращает true
```

<a id="sym-476757"></a>

## FUdpMockMessage::ComputeCRC

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 41 · function

```
uint32 FUdpMockMessage::ComputeCRC() const
```

AST · строки 41–45

```
43 Объявляет — uint32 CRC = 0;
44 Возвращает FCrc::MemCrc32(Data.GetData(), Data.Num(), CRC)
```

<a id="sym-476758"></a>

## FUdpMockMessageContext::FUdpMockMessageContext

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 54 · function

```
FUdpMockMessageContext::FUdpMockMessageContext(FUdpMockMessage * InMessage,const FDateTime & InTimeSent,EMessageFlags SentFlags=EMessageFlags::None)
```

AST · строки 54–64

```
55 Инициализирует — : Expiration(FDateTime::MaxValue()) , Message(InMessage) , Scope(EMessageScope::Network) , Flags(SentFlags) , SenderThread(ENamedThreads::AnyThread) , TimeSent(InTimeSent) , TypeInfo(FUdpMockMessage::StaticStruct())
63 Вызывает FMessageAddress::Parse(TEXT("11111111-22222222-33333333-44444444"), Sender)
```

<a id="sym-476759"></a>

## FUdpMockMessageContext::~FUdpMockMessageContext

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 66 · function

```
FUdpMockMessageContext::~FUdpMockMessageContext()
```

AST · строки 66–77

```
68 Если (Message != nullptr)
70   Если (TypeInfo.IsValid())
72     Вызывает TypeInfo->DestroyStruct(Message)
75   Вызывает FMemory::Free(Message)
```

<a id="sym-476760"></a>

## FUdpMockMessageContext::GetAnnotations

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 83 · function

```
const TMap<FName,FString> & FUdpMockMessageContext::GetAnnotations() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Annotations
```

<a id="sym-476761"></a>

## FUdpMockMessageContext::GetAttachment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 84 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FUdpMockMessageContext::GetAttachment() const
```

AST · строки 84–84

```
84 Возвращает Attachment
```

<a id="sym-476762"></a>

## FUdpMockMessageContext::GetExpiration

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 85 · function

```
const FDateTime & FUdpMockMessageContext::GetExpiration() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Expiration
```

<a id="sym-476763"></a>

## FUdpMockMessageContext::GetMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 86 · function

```
const void * FUdpMockMessageContext::GetMessage() const
```

AST · строки 86–86

```
86 Возвращает Message
```

<a id="sym-476764"></a>

## FUdpMockMessageContext::GetMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 87 · function

```
const TWeakObjectPtr<UScriptStruct> & FUdpMockMessageContext::GetMessageTypeInfo() const
```

Границы Ctags · строки 87–87

```
87 Возвращает TypeInfo
```

<a id="sym-476765"></a>

## FUdpMockMessageContext::GetOriginalContext

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 88 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FUdpMockMessageContext::GetOriginalContext() const
```

AST · строки 88–88

```
88 Возвращает OriginalContext
```

<a id="sym-476766"></a>

## FUdpMockMessageContext::GetRecipients

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 89 · function

```
const TArray<FMessageAddress> & FUdpMockMessageContext::GetRecipients() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Recipients
```

<a id="sym-476767"></a>

## FUdpMockMessageContext::GetScope

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 90 · function

```
EMessageScope FUdpMockMessageContext::GetScope() const
```

AST · строки 90–90

```
90 Возвращает Scope
```

<a id="sym-476768"></a>

## FUdpMockMessageContext::GetFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 91 · function

```
EMessageFlags FUdpMockMessageContext::GetFlags() const
```

AST · строки 91–91

```
91 Возвращает Flags
```

<a id="sym-476769"></a>

## FUdpMockMessageContext::GetSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 92 · function

```
const FMessageAddress & FUdpMockMessageContext::GetSender() const
```

Границы Ctags · строки 92–92

```
92 Возвращает Sender
```

<a id="sym-476770"></a>

## FUdpMockMessageContext::GetForwarder

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 93 · function

```
const FMessageAddress & FUdpMockMessageContext::GetForwarder() const
```

Границы Ctags · строки 93–93

```
93 Возвращает Sender
```

<a id="sym-476771"></a>

## FUdpMockMessageContext::GetSenderThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 94 · function

```
ENamedThreads::Type FUdpMockMessageContext::GetSenderThread() const
```

AST · строки 94–94

```
94 Возвращает SenderThread
```

<a id="sym-476772"></a>

## FUdpMockMessageContext::GetTimeForwarded

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 95 · function

```
const FDateTime & FUdpMockMessageContext::GetTimeForwarded() const
```

Границы Ctags · строки 95–95

```
95 Возвращает TimeSent
```

<a id="sym-476773"></a>

## FUdpMockMessageContext::GetTimeSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpMessagingTestTypes.h, строка 96 · function

```
const FDateTime & FUdpMockMessageContext::GetTimeSent() const
```

Границы Ctags · строки 96–96

```
96 Возвращает TimeSent
```

<a id="sym-476774"></a>

## FUdpSerializeMessageTaskTest::RunTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpSerializeMessageTaskTest.cpp, строка 22 · function

```
bool FUdpSerializeMessageTaskTest::RunTest(const FString & Parameters)
```

AST · строки 22–71

```
24 Объявляет — using namespace UdpSerializeMessageTaskTest;
26 Объявляет — auto RunTestWithMessageFormat = [&](EUdpMessageFormat MessageFormat, uint8 ProtocolVersion) { const auto TimeSent = FDateTime(2015, 9, 17, 10, 59, 23, 666); const auto Context = MakeShared<FUdpMockMessageContext, ESPMode::ThreadSafe>(FMessageEndpoint::MakeMessage<FUdpMockMessage>(), TimeSent); // synchronous reference serialization const auto Message1 = MakeShared<FUdpSerializedMessage, ESPMode::ThreadSafe>(MessageFormat, ProtocolVersion, Context->GetFlags()); FUdpSerializeMessageTask Task1(Context, Message1, nullptr); { Task1.DoTask(FTaskGraphInterface::Get().GetCurrentThreadIfKnown(), FGraphEventRef()); } // asynchronous serialization TSharedRef<FEvent, ESPMode::ThreadSafe> CompletionEvent = MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); }); TSharedRef<FUdpSerializedMessage, ESPMode::ThreadSafe> Message2 = MakeShared<FUdpSerializedMessage, ESPMode::ThreadSafe>(MessageFormat, ProtocolVersion, Context->GetFlags()); TGraphTask<FUdpSerializeMessageTask>::CreateTask().ConstructAndDispatchWhenReady(Context, Message2, CompletionEvent); const bool Completed = CompletionEvent->Wait(MaxWaitTime); const TArray<uint8>& DataArray1 = Message1->GetDataArray(); const TArray<uint8>& DataArray2 = Message2->GetDataArray(); const void* Data1 = DataArray1.GetData(); const void* Data2 = DataArray2.GetData(); const bool Equal = (FMemory::Memcmp(Data1, Data2, DataArray1.Num()) == 0); TestEqual(TEXT("Synchronous message serialization must succeed"), Message1->GetState(), EUdpSerializedMessageState::Complete); TestTrue(TEXT("Asynchronous message serialization must complete"), Completed); TestEqual(TEXT("Asynchronous message serialization must succeed"), Message2->GetState(), EUdpSerializedMessageState::Complete); TestTrue(TEXT("Synchronous and asynchronous message serialization must yield same results"), Equal); return (Completed && Equal); };
66 Объявляет — bool JsonTest = RunTestWithMessageFormat(EUdpMessageFormat::Json, 10);
67 Объявляет — bool PlatformEndianTest = RunTestWithMessageFormat(EUdpMessageFormat::CborPlatformEndianness, UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION);
68 Объявляет — bool StandardEndianTest = RunTestWithMessageFormat(EUdpMessageFormat::CborStandardEndianness, UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION);
70 Возвращает JsonTest && PlatformEndianTest && StandardEndianTest
```

<a id="sym-476775"></a>

## FUdpSerializeMessageTaskTest::RunTest::__anon093443b50102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpSerializeMessageTaskTest.cpp, строка 27 · function

```
FUdpSerializeMessageTaskTest::RunTest::__anon093443b50102(EUdpMessageFormat MessageFormat, uint8 ProtocolVersion)
```

Лямбда AST · строки 27–64

```
26 Захват лямбды — [&]
28 Объявляет — const auto TimeSent = FDateTime(2015, 9, 17, 10, 59, 23, 666);
29 Объявляет — const auto Context = MakeShared<FUdpMockMessageContext, ESPMode::ThreadSafe>(FMessageEndpoint::MakeMessage<FUdpMockMessage>(), TimeSent);
32 Объявляет — const auto Message1 = MakeShared<FUdpSerializedMessage, ESPMode::ThreadSafe>(MessageFormat, ProtocolVersion, Context->GetFlags());
34 Объявляет — FUdpSerializeMessageTask Task1(Context, Message1, nullptr);
36 Вызывает Task1.DoTask(FTaskGraphInterface::Get().GetCurrentThreadIfKnown(), FGraphEventRef())
40 Объявляет — TSharedRef<FEvent, ESPMode::ThreadSafe> CompletionEvent = MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); });
45 Объявляет — TSharedRef<FUdpSerializedMessage, ESPMode::ThreadSafe> Message2 = MakeShared<FUdpSerializedMessage, ESPMode::ThreadSafe>(MessageFormat, ProtocolVersion, Context->GetFlags());
46 Вызывает TGraphTask<FUdpSerializeMessageTask>::CreateTask().ConstructAndDispatchWhenReady(Context, Message2, CompletionEvent)
48 Объявляет — const bool Completed = CompletionEvent->Wait(MaxWaitTime);
50 Объявляет — const TArray<uint8>& DataArray1 = Message1->GetDataArray();
51 Объявляет — const TArray<uint8>& DataArray2 = Message2->GetDataArray();
53 Объявляет — const void* Data1 = DataArray1.GetData();
54 Объявляет — const void* Data2 = DataArray2.GetData();
56 Объявляет — const bool Equal = (FMemory::Memcmp(Data1, Data2, DataArray1.Num()) == 0);
58 Вызывает TestEqual(TEXT("Synchronous message serialization must succeed"), Message1->GetState(), EUdpSerializedMessageState::Complete)
59 Вызывает TestTrue(TEXT("Asynchronous message serialization must complete"), Completed)
60 Вызывает TestEqual(TEXT("Asynchronous message serialization must succeed"), Message2->GetState(), EUdpSerializedMessageState::Complete)
61 Вызывает TestTrue(TEXT("Synchronous and asynchronous message serialization must yield same results"), Equal)
63 Возвращает (Completed && Equal)
```

<a id="sym-476776"></a>

## FUdpSerializeMessageTaskTest::RunTest::__anon093443b50102::__anon093443b50202

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpSerializeMessageTaskTest.cpp, строка 41 · function

```
FUdpSerializeMessageTaskTest::RunTest::__anon093443b50102::__anon093443b50202(FEvent* EventToDelete)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-476777"></a>

## EmptyLinkFunctionForStaticInitializationUdpSerializeMessageTaskTest

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Tests/UdpSerializeMessageTaskTest.cpp, строка 73 · function

```
void EmptyLinkFunctionForStaticInitializationUdpSerializeMessageTaskTest()
```

AST · строки 73–76

```
74 Пустое тело функции.
```

<a id="sym-476778"></a>

## UE::UdpMessaging::Trace::LexToString

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Trace/UdpMessagingTrace.cpp, строка 8 · function

```
const TCHAR * UE::UdpMessaging::Trace::LexToString(EUdpMessageLifecycleEvent InEvent)
```

AST · строки 8–30

```
10 Выбор ветви — switch (InEvent)
12   Ветка EUdpMessageLifecycleEvent::EnqueueOutbound
12     Возвращает TEXT("EnqueueOutbound")
13   Ветка EUdpMessageLifecycleEvent::BeginSerialize
13     Возвращает TEXT("BeginSerialize")
14   Ветка EUdpMessageLifecycleEvent::EndSerialize
14     Возвращает TEXT("EndSerialize")
15   Ветка EUdpMessageLifecycleEvent::ConsumeOutbound
15     Возвращает TEXT("ConsumeOutbound")
16   Ветка EUdpMessageLifecycleEvent::Complete
16     Возвращает TEXT("Complete")
18   Ветка EUdpMessageLifecycleEvent::FirstSegmentEnqueueInbound
18     Возвращает TEXT("FirstSegmentEnqueueInbound")
19   Ветка EUdpMessageLifecycleEvent::BeginReassembly
19     Возвращает TEXT("BeginReassembly")
20   Ветка EUdpMessageLifecycleEvent::EndReassembly
20     Возвращает TEXT("EndReassembly")
21   Ветка EUdpMessageLifecycleEvent::PendingDelivery
21     Возвращает TEXT("PendingDelivery")
22   Ветка EUdpMessageLifecycleEvent::BeginDeserialize
22     Возвращает TEXT("BeginDeserialize")
23   Ветка EUdpMessageLifecycleEvent::Delivered
23     Возвращает TEXT("Delivered")
25   Ветка EUdpMessageLifecycleEvent::Discarded
25     Возвращает TEXT("Discarded")
27   Ветка default
28     Возвращает TEXT("Unknown")
```

<a id="sym-476779"></a>

## UE::UdpMessaging::Trace::OutputDiscoveredNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Trace/UdpMessagingTrace.cpp, строка 93 · function

```
void UE::UdpMessaging::Trace::OutputDiscoveredNode(uint16 ShortId,uint16 DiscoveredByShortId,const FGuid & NodeId,const FIPv4Endpoint & Endpoint,uint8 ProtocolVersion)
```

AST · строки 93–109

```
95 Операция — UE_TRACE_LOG(UdpMessaging, DiscoveredNode, MessagingChannel) << DiscoveredNode.Cycle(FPlatformTime::Cycles64()) << DiscoveredNode.ShortId(ShortId) << DiscoveredNode.DiscoveredByShortId(DiscoveredByShortId) << DiscoveredNode.IdA(NodeId.A) << DiscoveredNode.IdB(NodeId.B) << DiscoveredNode.IdC(NodeId.C) << DiscoveredNode.IdD(NodeId.D) << DiscoveredNode.IpAddrA(Endpoint.Address.A) << DiscoveredNode.IpAddrB(Endpoint.Address.B) << DiscoveredNode.IpAddrC(Endpoint.Address.C) << DiscoveredNode.IpAddrD(Endpoint.Address.D) << DiscoveredNode.Port(Endpoint.Port) << DiscoveredNode.ProtocolVersion(ProtocolVersion)
```

<a id="sym-476780"></a>

## UE::UdpMessaging::Trace::OutputMessageSummary

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Trace/UdpMessagingTrace.cpp, строка 111 · function

```
void UE::UdpMessaging::Trace::OutputMessageSummary(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,uint64 Size,uint32 NumSegments,EMessageFlags Flags)
```

AST · строки 111–120

```
113 Операция — UE_TRACE_LOG(UdpMessaging, MessageSummary, MessagingChannel) << MessageSummary.SenderShortId(SenderShortId) << MessageSummary.RecipientShortId(RecipientShortId) << MessageSummary.MessageId(MessageId) << MessageSummary.Size(Size) << MessageSummary.NumSegments(NumSegments) << MessageSummary.Flags(static_cast<std::underlying_type_t<EMessageFlags>>(Flags))
```

<a id="sym-476781"></a>

## UE::UdpMessaging::Trace::OutputMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Trace/UdpMessagingTrace.cpp, строка 122 · function

```
void UE::UdpMessaging::Trace::OutputMessageTypeInfo(uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,const TVariant<FName,FTopLevelAssetPath> & TypeInfo)
```

AST · строки 122–137

```
124 Объявляет — const FTopLevelAssetPath* Path = TypeInfo.TryGet<FTopLevelAssetPath>();
125 Объявляет — const FName Package = Path ? Path->GetPackageName() : NAME_None;
126 Объявляет — const FName Asset = Path ? Path->GetAssetName() : TypeInfo.Get<FName>();
128 Объявляет — const UE::Trace::FEventRef32 PackageRef = FStringTrace::GetNameRef(Package);
129 Объявляет — const UE::Trace::FEventRef32 AssetRef = FStringTrace::GetNameRef(Asset);
131 Операция — UE_TRACE_LOG(UdpMessaging, MessageTypeInfo, MessagingChannel) << MessageTypeInfo.SenderShortId(SenderShortId) << MessageTypeInfo.RecipientShortId(RecipientShortId) << MessageTypeInfo.MessageId(MessageId) << MessageTypeInfo.Package(PackageRef) << MessageTypeInfo.Asset(AssetRef)
```

<a id="sym-476782"></a>

## UE::UdpMessaging::Trace::OutputMessageLifecycle

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Trace/UdpMessagingTrace.cpp, строка 139 · function

```
void UE::UdpMessaging::Trace::OutputMessageLifecycle(uint64 Cycle,uint16 SenderShortId,uint16 RecipientShortId,uint32 MessageId,EUdpMessageLifecycleEvent Event)
```

AST · строки 139–147

```
141 Операция — UE_TRACE_LOG(UdpMessaging, MessageLifecycle, MessagingChannel) << MessageLifecycle.Cycle(Cycle) << MessageLifecycle.SenderShortId(SenderShortId) << MessageLifecycle.RecipientShortId(RecipientShortId) << MessageLifecycle.MessageId(MessageId) << MessageLifecycle.LifecycleEvent(static_cast<std::underlying_type_t<EUdpMessageLifecycleEvent>>(Event))
```

<a id="sym-476783"></a>

## TUdpCircularQueue::TUdpCircularQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 26 · function

```
TUdpCircularQueue::TUdpCircularQueue(uint32 CapacityPlusOne)
```

AST · строки 26–30

```
27 Инициализирует — : Buffer(CapacityPlusOne) , Head(0) , Tail(0)
30 Пустое тело функции.
```

<a id="sym-476784"></a>

## TUdpCircularQueue::Count

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 42 · function

```
uint32 TUdpCircularQueue::Count() const
```

AST · строки 42–52

```
44 Объявляет — int32 Count = Tail - Head;
46 Если (Count < 0)
48   Обновляет Count операцией += с Buffer.Capacity()
51 Возвращает (uint32)Count
```

<a id="sym-476785"></a>

## TUdpCircularQueue::Dequeue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 60 · function

```
bool TUdpCircularQueue::Dequeue(ElementType & OutElement)
```

AST · строки 60–73

```
62 Объявляет — const uint32 CurrentHead = Head;
64 Если (CurrentHead != Tail)
66   Записывает в OutElement значение MoveTemp(Buffer[CurrentHead])
67   Записывает в Head значение Buffer.GetNextIndex(CurrentHead)
69   Возвращает true
72 Возвращает false
```

<a id="sym-476786"></a>

## TUdpCircularQueue::Dequeue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 80 · function

```
bool TUdpCircularQueue::Dequeue()
```

AST · строки 80–92

```
82 Объявляет — const uint32 CurrentHead = Head;
84 Если (CurrentHead != Tail)
86   Записывает в Head значение Buffer.GetNextIndex(CurrentHead)
88   Возвращает true
91 Возвращает false
```

<a id="sym-476787"></a>

## TUdpCircularQueue::Empty

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 99 · function

```
void TUdpCircularQueue::Empty()
```

Выполняет присваивание Head из Tail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в Head значение Tail
```

<a id="sym-476788"></a>

## TUdpCircularQueue::Enqueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 110 · function

```
bool TUdpCircularQueue::Enqueue(const ElementType & Element)
```

AST · строки 110–124

```
112 Объявляет — const uint32 CurrentTail = Tail;
113 Объявляет — uint32 NewTail = Buffer.GetNextIndex(CurrentTail);
115 Если (NewTail != Head)
117   Записывает в Buffer[CurrentTail] значение Element
118   Записывает в Tail значение NewTail
120   Возвращает true
123 Возвращает false
```

<a id="sym-476789"></a>

## TUdpCircularQueue::Enqueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 132 · function

```
bool TUdpCircularQueue::Enqueue(ElementType && Element)
```

AST · строки 132–146

```
134 Объявляет — const uint32 CurrentTail = Tail;
135 Объявляет — uint32 NewTail = Buffer.GetNextIndex(CurrentTail);
137 Если (NewTail != Head)
139   Записывает в Buffer[CurrentTail] значение MoveTemp(Element)
140   Записывает в Tail значение NewTail
142   Возвращает true
145 Возвращает false
```

<a id="sym-476790"></a>

## TUdpCircularQueue::IsEmpty

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 157 · function

```
bool TUdpCircularQueue::IsEmpty() const
```

AST · строки 157–160

```
159 Возвращает (Head == Tail)
```

<a id="sym-476791"></a>

## TUdpCircularQueue::IsFull

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 171 · function

```
bool TUdpCircularQueue::IsFull() const
```

AST · строки 171–174

```
173 Возвращает (Buffer.GetNextIndex(Tail) == Head)
```

<a id="sym-476792"></a>

## TUdpCircularQueue::Peek

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 182 · function

```
bool TUdpCircularQueue::Peek(ElementType & OutItem) const
```

AST · строки 182–194

```
184 Объявляет — const uint32 CurrentHead = Head;
186 Если (CurrentHead != Tail)
188   Записывает в OutItem значение Buffer[CurrentHead]
190   Возвращает true
193 Возвращает false
```

<a id="sym-476793"></a>

## TUdpCircularQueue::Peek

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpCircularQueue.h, строка 202 · function

```
const ElementType * TUdpCircularQueue::Peek() const
```

AST · строки 202–212

```
204 Объявляет — const uint32 CurrentHead = Head;
206 Если (CurrentHead != Tail)
208   Возвращает &Buffer[CurrentHead]
211 Возвращает nullptr
```

<a id="sym-476794"></a>

## FUdpDeserializedMessage::FUdpDeserializedMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 20 · function

```
FUdpDeserializedMessage::FUdpDeserializedMessage(const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment)
```

AST · строки 20–24

```
21 Инициализирует — : Attachment(InAttachment) , MessageData(nullptr) , Flags(EMessageFlags::None)
24 Пустое тело функции.
```

<a id="sym-476795"></a>

## FUdpDeserializedMessage::~FUdpDeserializedMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 27 · function

```
FUdpDeserializedMessage::~FUdpDeserializedMessage()
```

AST · строки 27–39

```
29 Если (MessageData != nullptr)
31   Если (TypeInfo.IsValid())
33     Вызывает TypeInfo->DestroyStruct(MessageData)
36   Вызывает FMemory::Free(MessageData)
37   Записывает в MessageData значение nullptr
```

<a id="sym-476796"></a>

## FUdpDeserializedMessageDetails::DeserializeV10

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 45 · prototype

```
bool FUdpDeserializedMessageDetails::DeserializeV10(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader)
```

[Разбор связанной реализации](symbols-0477.md#sym-476818)

<a id="sym-476797"></a>

## FUdpDeserializedMessageDetails::DeserializeV11_15

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 46 · prototype

```
bool FUdpDeserializedMessageDetails::DeserializeV11_15(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader,bool bIsLWCBackwardCompatibilityMode)
```

[Разбор связанной реализации](symbols-0477.md#sym-476819)

<a id="sym-476798"></a>

## FUdpDeserializedMessageDetails::DeserializeV16_18

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 47 · prototype

```
bool FUdpDeserializedMessageDetails::DeserializeV16_18(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader)
```

[Разбор связанной реализации](symbols-0477.md#sym-476820)

<a id="sym-476799"></a>

## FUdpDeserializedMessageDetails::Deserialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 48 · prototype

```
bool FUdpDeserializedMessageDetails::Deserialize(FUdpDeserializedMessage & DeserializedMessage,const FUdpReassembledMessage & ReassembledMessage)
```

[Разбор связанной реализации](symbols-0477.md#sym-476823)

<a id="sym-476800"></a>

## FUdpDeserializedMessageDetails::GetMessageType

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 51 · prototype

```
ReturnType FUdpDeserializedMessageDetails::GetMessageType(FMemoryReader & MessageReader)
```

[Разбор связанной реализации](symbols-0477.md#sym-476817)

<a id="sym-476801"></a>

## FUdpDeserializedMessage::Deserialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 57 · function

```
bool FUdpDeserializedMessage::Deserialize(const FUdpReassembledMessage & ReassembledMessage)
```

AST · строки 57–61

```
59 Вызывает SCOPED_MESSAGING_TRACE(FUdpDeserializedMessage_Deserialize)
60 Возвращает FUdpDeserializedMessageDetails::Deserialize(*this, ReassembledMessage)
```

<a id="sym-476802"></a>

## FUdpDeserializedMessage::GetAnnotations

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 66 · function

```
const TMap<FName,FString> & FUdpDeserializedMessage::GetAnnotations() const
```

Границы Ctags · строки 66–69

```
68 Возвращает Annotations
```

<a id="sym-476803"></a>

## FUdpDeserializedMessage::GetAttachment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 72 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FUdpDeserializedMessage::GetAttachment() const
```

AST · строки 72–75

```
74 Возвращает Attachment
```

<a id="sym-476804"></a>

## FUdpDeserializedMessage::GetExpiration

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 78 · function

```
const FDateTime & FUdpDeserializedMessage::GetExpiration() const
```

Границы Ctags · строки 78–81

```
80 Возвращает Expiration
```

<a id="sym-476805"></a>

## FUdpDeserializedMessage::GetMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 84 · function

```
const void * FUdpDeserializedMessage::GetMessage() const
```

AST · строки 84–87

```
86 Возвращает MessageData
```

<a id="sym-476806"></a>

## FUdpDeserializedMessage::GetMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 90 · function

```
const TWeakObjectPtr<UScriptStruct> & FUdpDeserializedMessage::GetMessageTypeInfo() const
```

Границы Ctags · строки 90–93

```
92 Возвращает TypeInfo
```

<a id="sym-476807"></a>

## FUdpDeserializedMessage::GetOriginalContext

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 96 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FUdpDeserializedMessage::GetOriginalContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 96–99

```
98 Возвращает nullptr
```

<a id="sym-476808"></a>

## FUdpDeserializedMessage::GetRecipients

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 102 · function

```
const TArray<FMessageAddress> & FUdpDeserializedMessage::GetRecipients() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Recipients
```

<a id="sym-476809"></a>

## FUdpDeserializedMessage::GetScope

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 108 · function

```
EMessageScope FUdpDeserializedMessage::GetScope() const
```

AST · строки 108–111

```
110 Возвращает Scope
```

<a id="sym-476810"></a>

## FUdpDeserializedMessage::GetFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 114 · function

```
EMessageFlags FUdpDeserializedMessage::GetFlags() const
```

AST · строки 114–117

```
116 Возвращает Flags
```

<a id="sym-476811"></a>

## FUdpDeserializedMessage::GetSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 120 · function

```
const FMessageAddress & FUdpDeserializedMessage::GetSender() const
```

Границы Ctags · строки 120–123

```
122 Возвращает Sender
```

<a id="sym-476812"></a>

## FUdpDeserializedMessage::GetForwarder

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 126 · function

```
const FMessageAddress & FUdpDeserializedMessage::GetForwarder() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Sender
```

<a id="sym-476813"></a>

## FUdpDeserializedMessage::GetSenderThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 132 · function

```
ENamedThreads::Type FUdpDeserializedMessage::GetSenderThread() const
```

AST · строки 132–135

```
134 Возвращает ENamedThreads::AnyThread
```

<a id="sym-476814"></a>

## FUdpDeserializedMessage::GetTimeForwarded

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 138 · function

```
const FDateTime & FUdpDeserializedMessage::GetTimeForwarded() const
```

Границы Ctags · строки 138–141

```
140 Возвращает TimeSent
```

<a id="sym-476815"></a>

## FUdpDeserializedMessage::GetTimeSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 144 · function

```
const FDateTime & FUdpDeserializedMessage::GetTimeSent() const
```

Границы Ctags · строки 144–147

```
146 Возвращает TimeSent
```

<a id="sym-476816"></a>

## DeserializeSafeLookupForFindObject_InThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 153 · function

```
TWeakObjectPtr<UScriptStruct> DeserializeSafeLookupForFindObject_InThread(FStringView TypeName)
```

AST · строки 153–173

```
155 Объявляет — UUdpMessagingSettings const* CurrentSettings = GetDefault<UUdpMessagingSettings>();
156 Объявляет — const bool bRunningInTaskThread = (CurrentSettings->MaxConcurrentDeserializationTasks > 1);
157 Если (bRunningInTaskThread)
159   Объявляет — FGCScopeGuard Guard;
160   Возвращает FindFirstObjectSafe<UScriptStruct>(TypeName, EFindFirstObjectOptions::EnsureIfAmbiguous)
162 Иначе
165   Объявляет — FGCScopeTryGuard MaybeGuard;
166   Если (MaybeGuard.LockSucceeded())
168     Возвращает FindFirstObjectSafe<UScriptStruct>(TypeName, EFindFirstObjectOptions::EnsureIfAmbiguous)
172 Возвращает nullptr
```

<a id="sym-476817"></a>

## FUdpDeserializedMessageDetails::GetMessageType

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 176 · function

```
ReturnType FUdpDeserializedMessageDetails::GetMessageType(FMemoryReader & MessageReader)
```

AST · строки 176–185

```
179 Операция — static_assert(std::is_same<FName, ReturnType>::value || std::is_same<FTopLevelAssetPath, ReturnType>::value);
182 Объявляет — ReturnType MessageType;
183 Операция — MessageReader << MessageType
184 Возвращает MessageType
```

<a id="sym-476818"></a>

## FUdpDeserializedMessageDetails::DeserializeV10

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 187 · function

```
bool FUdpDeserializedMessageDetails::DeserializeV10(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader)
```

AST · строки 187–272

```
191 Объявляет — FName MessageType = GetMessageType<FName>(MessageReader);
193 Если (DeserializedMessage.TypeInfo == nullptr)
195   Записывает в DeserializedMessage.TypeInfo значение DeserializeSafeLookupForFindObject_InThread(*MessageType.ToString())
198 Если (!DeserializedMessage.TypeInfo.IsValid(false, true))
200   Возвращает false
206 Операция — MessageReader << DeserializedMessage.Sender
211 Объявляет — int32 NumRecipients = 0;
212 Операция — MessageReader << NumRecipients
214 Если ((NumRecipients < 0) || (NumRecipients > UDP_MESSAGING_MAX_RECIPIENTS))
216   Возвращает false
219 Вызывает DeserializedMessage.Recipients.Empty(NumRecipients)
221 Цикл с условием — while (0 < NumRecipients--)
223   Операция — MessageReader << DeserializedMessage.Recipients.AddDefaulted_GetRef()
229 Операция — MessageReader << DeserializedMessage.Scope
231 Если (DeserializedMessage.Scope > EMessageScope::All)
233   Возвращает false
239 Операция — MessageReader << DeserializedMessage.TimeSent
240 Операция — MessageReader << DeserializedMessage.Expiration
245 Объявляет — int32 NumAnnotations = 0;
246 Операция — MessageReader << NumAnnotations
248 Если (NumAnnotations > UDP_MESSAGING_MAX_ANNOTATIONS)
250   Возвращает false
253 Цикл с условием — while (0 < NumAnnotations--)
255   Объявляет — FName Key;
256   Объявляет — FString Value;
258   Операция — MessageReader << Key
259   Операция — MessageReader << Value
261   Вызывает DeserializedMessage.Annotations.Add(Key, Value)
266 Записывает в DeserializedMessage.MessageData значение FMemory::Malloc(DeserializedMessage.TypeInfo->GetStructureSize())
267 Вызывает DeserializedMessage.TypeInfo->InitializeStruct(DeserializedMessage.MessageData)
270 Объявляет — FJsonStructDeserializerBackend Backend(MessageReader);
271 Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
```

<a id="sym-476819"></a>

## FUdpDeserializedMessageDetails::DeserializeV11_15

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 274 · function

```
bool FUdpDeserializedMessageDetails::DeserializeV11_15(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader,bool bIsLWCBackwardCompatibilityMode)
```

AST · строки 274–398

```
278 Объявляет — FName MessageType = GetMessageType<FName>(MessageReader);
280 Если (DeserializedMessage.TypeInfo == nullptr)
282   Записывает в DeserializedMessage.TypeInfo значение DeserializeSafeLookupForFindObject_InThread(*MessageType.ToString())
285 Если (!DeserializedMessage.TypeInfo.IsValid(false, true))
287   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "No valid type info found for message type %ls", *MessageType.ToString())
288   Возвращает false
294 Операция — MessageReader << DeserializedMessage.Sender
299 Объявляет — int32 NumRecipients = 0;
300 Операция — MessageReader << NumRecipients
302 Если ((NumRecipients < 0) || (NumRecipients > UDP_MESSAGING_MAX_RECIPIENTS))
304   Возвращает false
307 Вызывает DeserializedMessage.Recipients.Empty(NumRecipients)
309 Цикл с условием — while (0 < NumRecipients--)
311   Операция — MessageReader << DeserializedMessage.Recipients.AddDefaulted_GetRef()
317 Операция — MessageReader << DeserializedMessage.Scope
319 Если (DeserializedMessage.Scope > EMessageScope::All)
321   Возвращает false
327 Операция — MessageReader << DeserializedMessage.Flags
332 Операция — MessageReader << DeserializedMessage.TimeSent
333 Операция — MessageReader << DeserializedMessage.Expiration
338 Объявляет — int32 NumAnnotations = 0;
339 Операция — MessageReader << NumAnnotations
341 Если (NumAnnotations > UDP_MESSAGING_MAX_ANNOTATIONS)
343   Возвращает false
346 Цикл с условием — while (0 < NumAnnotations--)
348   Объявляет — FName Key;
349   Объявляет — FString Value;
351   Операция — MessageReader << Key
352   Операция — MessageReader << Value
354   Вызывает DeserializedMessage.Annotations.Add(Key, Value)
359 Объявляет — uint8 FormatId;
360 Операция — MessageReader << FormatId
361 Объявляет — EUdpMessageFormat MessageFormat = (EUdpMessageFormat)FormatId;
364 Записывает в DeserializedMessage.MessageData значение FMemory::Malloc(DeserializedMessage.TypeInfo->GetStructureSize())
365 Вызывает DeserializedMessage.TypeInfo->InitializeStruct(DeserializedMessage.MessageData)
367 Выбор ветви — switch (MessageFormat)
369   Ветка EUdpMessageFormat::Json
372     Объявляет — FJsonStructDeserializerBackend Backend(MessageReader);
373     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
375   Ветка EUdpMessageFormat::CborPlatformEndianness
378     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::Platform, bIsLWCBackwardCompatibilityMode);
379     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
381   Ветка EUdpMessageFormat::CborStandardEndianness
384     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::StandardCompliant, bIsLWCBackwardCompatibilityMode);
385     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
387   Ветка EUdpMessageFormat::TaggedProperty
391     Вызывает DeserializedMessage.TypeInfo->SerializeItem(MessageReader, DeserializedMessage.MessageData, nullptr)
392     Возвращает !MessageReader.GetError()
394   Ветка default
396     Возвращает false
```

<a id="sym-476820"></a>

## FUdpDeserializedMessageDetails::DeserializeV16_18

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 400 · function

```
bool FUdpDeserializedMessageDetails::DeserializeV16_18(FUdpDeserializedMessage & DeserializedMessage,FMemoryReader & MessageReader)
```

AST · строки 400–525

```
404 Объявляет — FTopLevelAssetPath MessageType = GetMessageType<FTopLevelAssetPath>(MessageReader);
406 Если (DeserializedMessage.TypeInfo == nullptr)
408   Записывает в DeserializedMessage.TypeInfo значение DeserializeSafeLookupForFindObject_InThread(*MessageType.ToString())
411 Если (!DeserializedMessage.TypeInfo.IsValid(false, true))
413   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "No valid type info found for message type %ls", *MessageType.ToString())
414   Возвращает false
420 Операция — MessageReader << DeserializedMessage.Sender
425 Объявляет — int32 NumRecipients = 0;
426 Операция — MessageReader << NumRecipients
428 Если ((NumRecipients < 0) || (NumRecipients > UDP_MESSAGING_MAX_RECIPIENTS))
430   Возвращает false
433 Вызывает DeserializedMessage.Recipients.Empty(NumRecipients)
435 Цикл с условием — while (0 < NumRecipients--)
437   Операция — MessageReader << DeserializedMessage.Recipients.AddDefaulted_GetRef()
443 Операция — MessageReader << DeserializedMessage.Scope
445 Если (DeserializedMessage.Scope > EMessageScope::All)
447   Возвращает false
453 Операция — MessageReader << DeserializedMessage.Flags
458 Операция — MessageReader << DeserializedMessage.TimeSent
459 Операция — MessageReader << DeserializedMessage.Expiration
464 Объявляет — int32 NumAnnotations = 0;
465 Операция — MessageReader << NumAnnotations
467 Если (NumAnnotations > UDP_MESSAGING_MAX_ANNOTATIONS)
469   Возвращает false
472 Цикл с условием — while (0 < NumAnnotations--)
474   Объявляет — FName Key;
475   Объявляет — FString Value;
477   Операция — MessageReader << Key
478   Операция — MessageReader << Value
480   Вызывает DeserializedMessage.Annotations.Add(Key, Value)
485 Объявляет — uint8 FormatId;
486 Операция — MessageReader << FormatId
487 Объявляет — EUdpMessageFormat MessageFormat = (EUdpMessageFormat)FormatId;
490 Записывает в DeserializedMessage.MessageData значение FMemory::Malloc(DeserializedMessage.TypeInfo->GetStructureSize())
491 Вызывает DeserializedMessage.TypeInfo->InitializeStruct(DeserializedMessage.MessageData)
493 Объявляет — constexpr bool bIsLWCBackwardCompatibilityMode = false;
494 Выбор ветви — switch (MessageFormat)
496   Ветка EUdpMessageFormat::Json
499     Объявляет — FJsonStructDeserializerBackend Backend(MessageReader);
500     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
502   Ветка EUdpMessageFormat::CborPlatformEndianness
505     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::Platform, bIsLWCBackwardCompatibilityMode);
506     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
508   Ветка EUdpMessageFormat::CborStandardEndianness
511     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::StandardCompliant, bIsLWCBackwardCompatibilityMode);
512     Возвращает FStructDeserializer::Deserialize(DeserializedMessage.MessageData, *DeserializedMessage.TypeInfo, Backend)
514   Ветка EUdpMessageFormat::TaggedProperty
518     Вызывает DeserializedMessage.TypeInfo->SerializeItem(MessageReader, DeserializedMessage.MessageData, nullptr)
519     Возвращает !MessageReader.GetError()
521   Ветка default
523     Возвращает false
```

<a id="sym-476821"></a>

## FUdpDeserializedMessage::PeekMessageTypeInfoName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 527 · function

```
FNameOrFTopLevel FUdpDeserializedMessage::PeekMessageTypeInfoName(const FUdpReassembledMessage & PartialMessage)
```

AST · строки 527–561

```
529 Вызывает check(PartialMessage.HasFirstSegment())
530 Объявляет — FNameOrFTopLevel Path;
532 Объявляет — FMemoryReader MessageReader(PartialMessage.GetData());
533 Выбор ветви — switch (PartialMessage.GetProtocolVersion())
535   Ветка 10
536   Ветка 11
537   Ветка 12
538   Ветка 13
539   Ветка 14
540   Ветка 15
542     Объявляет — FName MessageName = FUdpDeserializedMessageDetails::GetMessageType<FName>(MessageReader);
543     Вызывает Path.Set<FName>(MessageName)
544     Выходит из ближайшего цикла или switch — break;
546   Ветка 16
548   Ветка 17
550   Ветка 18
552     Объявляет — FTopLevelAssetPath AssetPath = FUdpDeserializedMessageDetails::GetMessageType<FTopLevelAssetPath>(MessageReader);
553     Вызывает Path.Set<FTopLevelAssetPath>(AssetPath)
554     Выходит из ближайшего цикла или switch — break;
556   Ветка default
557     Вызывает UE_LOGF(LogUdpMessaging, Error, "Unsupported Protocol Version message tasked for MessageType query.")
558     Выходит из ближайшего цикла или switch — break;
559 Операция — ;
560 Возвращает Path
```

<a id="sym-476822"></a>

## FUdpDeserializedMessage::ResolvePath

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 563 · function

```
TWeakObjectPtr<UScriptStruct> FUdpDeserializedMessage::ResolvePath(const FNameOrFTopLevel & Path)
```

AST · строки 563–579

```
565 Объявляет — TWeakObjectPtr<UScriptStruct> TypeInfo;
566 Если (Path.IsType<FName>())
568   Записывает в TypeInfo значение FindFirstObjectSafe<UScriptStruct>(*Path.Get<FName>().ToString(), EFindFirstObjectOptions::EnsureIfAmbiguous)
570 Иначе
570   Если (Path.IsType<FTopLevelAssetPath>())
572     Записывает в TypeInfo значение FindObjectSafe<UScriptStruct>(Path.Get<FTopLevelAssetPath>())
574   Иначе
576     Вызывает checkNoEntry()
578 Возвращает TypeInfo
```

<a id="sym-476823"></a>

## FUdpDeserializedMessageDetails::Deserialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.cpp, строка 581 · function

```
bool FUdpDeserializedMessageDetails::Deserialize(FUdpDeserializedMessage & DeserializedMessage,const FUdpReassembledMessage & ReassembledMessage)
```

AST · строки 581–629

```
586 Объявляет — FMemoryReader MessageReader(ReassembledMessage.GetData());
587 Записывает в MessageReader.ArMaxSerializeSize значение NAME_SIZE
592 Записывает в DeserializedMessage.TypeInfo значение ReassembledMessage.GetMessageTypeInfo()
593 Выбор ветви — switch (ReassembledMessage.GetProtocolVersion())
595   Ветка 10
596     Возвращает DeserializeV10(DeserializedMessage, MessageReader)
598   Ветка 11
600   Ветка 12
602   Ветка 13
604   Ветка 14
607     Объявляет — constexpr bool bIsLWCBackwardCompatibilityMode = true;
608     Возвращает DeserializeV11_15(DeserializedMessage, MessageReader, bIsLWCBackwardCompatibilityMode)
610   Ветка 15
612     Объявляет — constexpr bool bIsLWCBackwardCompatibilityMode = false;
613     Возвращает DeserializeV11_15(DeserializedMessage, MessageReader, bIsLWCBackwardCompatibilityMode)
615   Ветка 16
617   Ветка 17
619   Ветка 18
621     Возвращает DeserializeV16_18(DeserializedMessage, MessageReader)
624   Ветка default
625     Вызывает UE_LOGF(LogUdpMessaging, Error, "Unsupported Protocol Version message tasked for deserialization, discarding...")
626     Выходит из ближайшего цикла или switch — break;
628 Возвращает false
```

<a id="sym-476824"></a>

## FUdpDeserializedMessage::FUdpDeserializedMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 29 · prototype

```
FUdpDeserializedMessage::FUdpDeserializedMessage(const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment)
```

[Разбор связанной реализации](symbols-0477.md#sym-476794)

Комментарий исходника

```
Creates and initializes a new instance.

@param InAttachment An optional message attachment.
```

<a id="sym-476825"></a>

## FUdpDeserializedMessage::Deserialize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 42 · prototype

```
bool FUdpDeserializedMessage::Deserialize(const FUdpReassembledMessage & ReassembledMessage)
```

[Разбор связанной реализации](symbols-0477.md#sym-476801)

Комментарий исходника

```
Deserializes the given reassembled message.

@param ReassembledMessage The reassembled message to deserialize.
@return true on success, false otherwise.
```

<a id="sym-476826"></a>

## FUdpDeserializedMessage::PeekMessageTypeInfoName

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 47 · prototype

```
FNameOrFTopLevel FUdpDeserializedMessage::PeekMessageTypeInfoName(const FUdpReassembledMessage & ReassembledMessage)
```

[Разбор связанной реализации](symbols-0477.md#sym-476821)

Комментарий исходника

```
Called early by the message processor to peek at the typeinfo name.
```

<a id="sym-476827"></a>

## FUdpDeserializedMessage::ResolvePath

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 48 · prototype

```
TWeakObjectPtr<UScriptStruct> FUdpDeserializedMessage::ResolvePath(const FNameOrFTopLevel & Path)
```

[Разбор связанной реализации](symbols-0477.md#sym-476822)

<a id="sym-476828"></a>

## FUdpDeserializedMessage::GetAnnotations

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 54 · prototype

```
const TMap<FName,FString> & FUdpDeserializedMessage::GetAnnotations() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476802)

<a id="sym-476829"></a>

## FUdpDeserializedMessage::GetAttachment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 55 · prototype

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FUdpDeserializedMessage::GetAttachment() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476803)

<a id="sym-476830"></a>

## FUdpDeserializedMessage::GetExpiration

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 56 · prototype

```
const FDateTime & FUdpDeserializedMessage::GetExpiration() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476804)

<a id="sym-476831"></a>

## FUdpDeserializedMessage::GetMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 57 · prototype

```
const void * FUdpDeserializedMessage::GetMessage() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476805)

<a id="sym-476832"></a>

## FUdpDeserializedMessage::GetMessageTypeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 58 · prototype

```
const TWeakObjectPtr<UScriptStruct> & FUdpDeserializedMessage::GetMessageTypeInfo() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476806)

<a id="sym-476833"></a>

## FUdpDeserializedMessage::GetOriginalContext

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 59 · prototype

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FUdpDeserializedMessage::GetOriginalContext() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476807)

<a id="sym-476834"></a>

## FUdpDeserializedMessage::GetRecipients

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 60 · prototype

```
const TArray<FMessageAddress> & FUdpDeserializedMessage::GetRecipients() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476808)

<a id="sym-476835"></a>

## FUdpDeserializedMessage::GetScope

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 61 · prototype

```
EMessageScope FUdpDeserializedMessage::GetScope() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476809)

<a id="sym-476836"></a>

## FUdpDeserializedMessage::GetFlags

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 62 · prototype

```
EMessageFlags FUdpDeserializedMessage::GetFlags() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476810)

<a id="sym-476837"></a>

## FUdpDeserializedMessage::GetSender

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 64 · prototype

```
const FMessageAddress & FUdpDeserializedMessage::GetSender() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476811)

<a id="sym-476838"></a>

## FUdpDeserializedMessage::GetForwarder

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 65 · prototype

```
const FMessageAddress & FUdpDeserializedMessage::GetForwarder() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476812)

<a id="sym-476839"></a>

## FUdpDeserializedMessage::GetSenderThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 66 · prototype

```
ENamedThreads::Type FUdpDeserializedMessage::GetSenderThread() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476813)

<a id="sym-476840"></a>

## FUdpDeserializedMessage::GetTimeForwarded

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 67 · prototype

```
const FDateTime & FUdpDeserializedMessage::GetTimeForwarded() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476814)

<a id="sym-476841"></a>

## FUdpDeserializedMessage::GetTimeSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpDeserializedMessage.h, строка 68 · prototype

```
const FDateTime & FUdpDeserializedMessage::GetTimeSent() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476815)

<a id="sym-476842"></a>

## FUdpMessageBeacon::FUdpMessageBeacon

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 25 · function

```
FUdpMessageBeacon::FUdpMessageBeacon(UE::UdpMessaging::FSocketSender * InSocketSender,const FGuid & InSocketId,const FIPv4Endpoint & InMulticastEndpoint)
```

AST · строки 25–45

```
30 Инициализирует — : BeaconInterval(MinimumInterval) , LastEndpointCount(1) , LastHelloSent(FDateTime::MinValue()) , NextHelloTime(FDateTime::UtcNow()) , NodeId(InSocketId) , SocketSender(InSocketSender) , Stopping(false) , bSocketError(false)
39 Вызывает check(SocketSender)
40 Записывает в EndpointLeftEvent значение FPlatformProcess::GetSynchEventFromPool(false)
41 Записывает в MulticastAddress значение InMulticastEndpoint.ToInternetAddr()
42 Вызывает AddLocalEndpoints()
44 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FUdpMessageBeacon"), 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-476843"></a>

## FUdpMessageBeacon::~FUdpMessageBeacon

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 48 · function

```
FUdpMessageBeacon::~FUdpMessageBeacon()
```

AST · строки 48–61

```
50 Если (Thread != nullptr)
52   Вызывает Thread->Kill(true)
53   Операция — delete Thread
56 Записывает в MulticastAddress значение nullptr
57 Вызывает StaticAddresses.Empty()
59 Вызывает FPlatformProcess::ReturnSynchEventToPool(EndpointLeftEvent)
60 Записывает в EndpointLeftEvent значение nullptr
```

<a id="sym-476844"></a>

## FUdpMessageBeacon::SetEndpointCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 67 · function

```
void FUdpMessageBeacon::SetEndpointCount(int32 EndpointCount)
```

AST · строки 67–82

```
69 Вызывает check(EndpointCount > 0)
71 Если (EndpointCount < LastEndpointCount)
73   Объявляет — FDateTime CurrentTime = FDateTime::UtcNow();
76   Записывает в NextHelloTime значение CurrentTime + (EndpointCount / LastEndpointCount) * (NextHelloTime - CurrentTime)
77   Записывает в LastHelloSent значение CurrentTime - (EndpointCount / LastEndpointCount) * (CurrentTime - LastHelloSent)
78   Записывает в LastEndpointCount значение EndpointCount
80   Вызывает EndpointLeftEvent->Trigger()
```

<a id="sym-476845"></a>

## FUdpMessageBeacon::HasSocketError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 85 · function

```
bool FUdpMessageBeacon::HasSocketError() const
```

AST · строки 85–88

```
87 Возвращает bSocketError
```

<a id="sym-476846"></a>

## FUdpMessageBeacon::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 90 · function

```
void FUdpMessageBeacon::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 90–94

```
92 Объявляет — FPendingEndpoint EndPt{InEndpoint,true};
93 Вызывает StaticEndpointQueue.Enqueue(MoveTemp(EndPt))
```

<a id="sym-476847"></a>

## FUdpMessageBeacon::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 96 · function

```
void FUdpMessageBeacon::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 96–100

```
98 Объявляет — FPendingEndpoint EndPt{InEndpoint, false};
99 Вызывает StaticEndpointQueue.Enqueue(MoveTemp(EndPt))
```

<a id="sym-476848"></a>

## FUdpMessageBeacon::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 105 · function

```
FSingleThreadRunnable * FUdpMessageBeacon::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 105–108

```
107 Возвращает this
```

<a id="sym-476849"></a>

## FUdpMessageBeacon::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 111 · function

```
bool FUdpMessageBeacon::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-476850"></a>

## FUdpMessageBeacon::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 117 · function

```
uint32 FUdpMessageBeacon::Run()
```

AST · строки 117–131

```
119 Цикл с условием — while (!Stopping)
121   Объявляет — FDateTime CurrentTime = FDateTime::UtcNow();
122   Вызывает Update(CurrentTime, BeaconInterval)
124   Объявляет — uint32 WaitTimeMs = (uint32)FMath::Max((NextHelloTime - CurrentTime).GetTotalMilliseconds(), 100.0);
125   Вызывает EndpointLeftEvent->Wait(WaitTimeMs)
128 Вызывает SendSegment(EUdpMessageSegments::Bye, BeaconInterval)
130 Возвращает 0
```

<a id="sym-476851"></a>

## FUdpMessageBeacon::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 134 · function

```
void FUdpMessageBeacon::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в Stopping значение true
```

<a id="sym-476852"></a>

## FUdpMessageBeacon::SendSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 143 · function

```
bool FUdpMessageBeacon::SendSegment(EUdpMessageSegments SegmentType,const FTimespan & SocketWaitTime)
```

AST · строки 143–164

```
145 Объявляет — FUdpMessageSegment::FHeader Header;
147 Записывает в Header.SenderNodeId значение NodeId
148 Записывает в Header.ProtocolVersion значение UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION
149 Записывает в Header.SegmentType значение SegmentType
152 Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
154 Операция — *Writer << Header
155 Операция — *Writer << NodeId
157 Если (!SocketSender->Send(Writer, MulticastAddress))
159   Записывает в bSocketError значение true
160   Возвращает false
163 Возвращает true
```

<a id="sym-476853"></a>

## FUdpMessageBeacon::SendPing

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 167 · function

```
bool FUdpMessageBeacon::SendPing(const FTimespan & SocketWaitTime)
```

AST · строки 167–195

```
169 Объявляет — FUdpMessageSegment::FHeader Header;
171 Записывает в Header.SenderNodeId значение NodeId
173 Записывает в Header.ProtocolVersion значение 11
174 Записывает в Header.SegmentType значение EUdpMessageSegments::Ping
176 Объявляет — uint8 ActualProtocolVersion = UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION;
178 Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
180 Операция — *Writer << Header
181 Операция — *Writer << NodeId
182 Операция — *Writer << ActualProtocolVersion
186 Объявляет — bool Result = true;
187 Перебор — for (const auto& StaticAddress : StaticAddresses)
189   Если (!SocketSender->Send(Writer, StaticAddress))
191     Записывает в Result значение false
194 Возвращает Result
```

<a id="sym-476854"></a>

## FUdpMessageBeacon::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 198 · function

```
void FUdpMessageBeacon::Update(const FDateTime & CurrentTime,const FTimespan & SocketWaitTime)
```

AST · строки 198–213

```
200 Вызывает ProcessStaticEndpointQueue()
202 Если (CurrentTime < NextHelloTime)
204   Завершает вызов без значения
207 Записывает в BeaconInterval значение FMath::Max(MinimumInterval, IntervalPerEndpoint * LastEndpointCount)
208 Если (SendSegment(EUdpMessageSegments::Hello, SocketWaitTime))
210   Записывает в NextHelloTime значение CurrentTime + BeaconInterval
212 Вызывает SendPing(SocketWaitTime)
```

<a id="sym-476855"></a>

## FUdpMessageBeacon::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 218 · function

```
void FUdpMessageBeacon::Tick()
```

AST · строки 218–221

```
220 Вызывает Update(FDateTime::UtcNow(), FTimespan::Zero())
```

<a id="sym-476856"></a>

## FUdpMessageBeacon::ProcessStaticEndpointQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 226 · function

```
void FUdpMessageBeacon::ProcessStaticEndpointQueue()
```

AST · строки 226–244

```
228 Объявляет — FPendingEndpoint PendingEndpoint;
229 Цикл с условием — while (StaticEndpointQueue.Dequeue(PendingEndpoint))
231   Объявляет — TSharedRef<FInternetAddr> Address = PendingEndpoint.StaticEndpoint.ToInternetAddr();
232   Если (PendingEndpoint.bAdd)
234     Вызывает StaticAddresses.Add(Address)
236   Иначе
238     Вызывает StaticAddresses.RemoveAll([Address](TSharedPtr<FInternetAddr> Addr) { return Address->CompareEndpoints(*Addr.Get()); })
```

<a id="sym-476857"></a>

## FUdpMessageBeacon::ProcessStaticEndpointQueue::__anonbcec8cfc0102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 239 · function

```
FUdpMessageBeacon::ProcessStaticEndpointQueue::__anonbcec8cfc0102(TSharedPtr<FInternetAddr> Addr)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [Address]
240 Возвращает Address->CompareEndpoints(*Addr.Get())
```

<a id="sym-476858"></a>

## FUdpMessageBeacon::AddLocalEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.cpp, строка 247 · function

```
void FUdpMessageBeacon::AddLocalEndpoints()
```

AST · строки 247–255

```
251 Объявляет — FIPv4Endpoint LocalEndpoint(FIPv4Address(127, 0, 0, 1), MulticastAddress->GetPort());
253 Вызывает StaticAddresses.Add(LocalEndpoint.ToInternetAddr())
```

<a id="sym-476859"></a>

## FUdpMessageBeacon::FUdpMessageBeacon

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 38 · prototype

```
FUdpMessageBeacon::FUdpMessageBeacon(UE::UdpMessaging::FSocketSender * InSocketSender,const FGuid & InSocketId,const FIPv4Endpoint & InMulticastEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476842)

Комментарий исходника

```
Creates and initializes a new beacon sender.

@param InSocketSender The network socket sender used to send Hello segments.
@param InSocketId The network socket identifier (used to detect unicast endpoint).
@param InMulticastEndpoint The multicast group endpoint to transport messages to.
```

<a id="sym-476860"></a>

## FUdpMessageBeacon::~FUdpMessageBeacon

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 45 · prototype

```
FUdpMessageBeacon::~FUdpMessageBeacon()
```

[Разбор связанной реализации](symbols-0477.md#sym-476843)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-476861"></a>

## FUdpMessageBeacon::GetBeaconInterval

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 54 · function

```
FTimespan FUdpMessageBeacon::GetBeaconInterval()
```

AST · строки 54–57

```
56 Возвращает BeaconInterval
```

<a id="sym-476862"></a>

## FUdpMessageBeacon::SetEndpointCount

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 64 · prototype

```
void FUdpMessageBeacon::SetEndpointCount(int32 EndpointCount)
```

[Разбор связанной реализации](symbols-0477.md#sym-476844)

Комментарий исходника

```
Sets the number of known IP endpoints.

@param EndpointCount The current number of known endpoints.
```

<a id="sym-476863"></a>

## FUdpMessageBeacon::HasSocketError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 70 · prototype

```
bool FUdpMessageBeacon::HasSocketError() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476845)

Комментарий исходника

```
Get the socket error flag.
@return if there were any socket error
```

<a id="sym-476864"></a>

## FUdpMessageBeacon::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 76 · prototype

```
void FUdpMessageBeacon::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476846)

Комментарий исходника

```
Add a static endpoint to the beacon
@param InEndpoint the endpoint to add
```

<a id="sym-476865"></a>

## FUdpMessageBeacon::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 82 · prototype

```
void FUdpMessageBeacon::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476847)

Комментарий исходника

```
Remove a static endpoint from the beacon
@param InEndpoint the endpoint to remove
```

<a id="sym-476866"></a>

## FUdpMessageBeacon::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 88 · prototype

```
FSingleThreadRunnable * FUdpMessageBeacon::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0477.md#sym-476848)

<a id="sym-476867"></a>

## FUdpMessageBeacon::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 89 · prototype

```
bool FUdpMessageBeacon::Init()
```

[Разбор связанной реализации](symbols-0477.md#sym-476849)

<a id="sym-476868"></a>

## FUdpMessageBeacon::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 90 · prototype

```
uint32 FUdpMessageBeacon::Run()
```

[Разбор связанной реализации](symbols-0477.md#sym-476850)

<a id="sym-476869"></a>

## FUdpMessageBeacon::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 91 · prototype

```
void FUdpMessageBeacon::Stop()
```

[Разбор связанной реализации](symbols-0477.md#sym-476851)

<a id="sym-476870"></a>

## FUdpMessageBeacon::Exit

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 92 · function

```
void FUdpMessageBeacon::Exit()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-476871"></a>

## FUdpMessageBeacon::SendSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 103 · prototype

```
bool FUdpMessageBeacon::SendSegment(EUdpMessageSegments SegmentType,const FTimespan & SocketWaitTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476852)

Комментарий исходника

```
Sends the specified segment.

@param SegmentType The type of segment to send (Hello or Bye).
@param SocketWaitTime Maximum time to wait for the socket to be ready.
@return true on success, false otherwise.
```

<a id="sym-476872"></a>

## FUdpMessageBeacon::SendPing

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 109 · prototype

```
bool FUdpMessageBeacon::SendPing(const FTimespan & SocketWaitTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476853)

Комментарий исходника

```
Sends a ping segment to static addresses.
@return true on success, false otherwise.
```

<a id="sym-476873"></a>

## FUdpMessageBeacon::Update

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 117 · prototype

```
void FUdpMessageBeacon::Update(const FDateTime & CurrentTime,const FTimespan & SocketWaitTime)
```

[Разбор связанной реализации](symbols-0477.md#sym-476854)

Комментарий исходника

```
Update the beacon sender.

@param CurrentTime The current time (in UTC).
@param SocketWaitTime Maximum time to wait for the socket to be ready.
```

<a id="sym-476874"></a>

## FUdpMessageBeacon::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 123 · prototype

```
void FUdpMessageBeacon::Tick()
```

[Разбор связанной реализации](symbols-0477.md#sym-476855)

<a id="sym-476875"></a>

## FUdpMessageBeacon::ProcessStaticEndpointQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 127 · prototype

```
void FUdpMessageBeacon::ProcessStaticEndpointQueue()
```

[Разбор связанной реализации](symbols-0477.md#sym-476856)

Комментарий исходника

```
Add pending endpoints to the list of static addresses.
```

<a id="sym-476876"></a>

## FUdpMessageBeacon::AddLocalEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageBeacon.h, строка 130 · prototype

```
void FUdpMessageBeacon::AddLocalEndpoints()
```

[Разбор связанной реализации](symbols-0477.md#sym-476858)

Комментарий исходника

```
Add local static endpoints to discover other processes bound to other local network adapters.
```

<a id="sym-476877"></a>

## UE::Private::MessageProcessor::ShouldErrorOnConnection

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 68 · function

```
bool UE::Private::MessageProcessor::ShouldErrorOnConnection(const FIPv4Endpoint & InEndpoint)
```

AST · строки 68–91

```
70 Если (CVarFakeSocketError.GetValueOnAnyThread() == 0)
72   Возвращает false
75 Объявляет — const FString ConnectionsToErrorString = CVarConnectionsToError.GetValueOnAnyThread();
76 Объявляет — TArray<FString> EndpointStrings;
77 Вызывает ConnectionsToErrorString.ParseIntoArray(EndpointStrings, TEXT(","))
78 Перебор — for (const FString& EndpointString : EndpointStrings)
80   Объявляет — FIPv4Endpoint Endpoint;
81   Если (FIPv4Endpoint::Parse(EndpointString, Endpoint))
83     Если (Endpoint.Address == InEndpoint.Address && (Endpoint.Port == 0 || Endpoint.Port == InEndpoint.Port))
86       Возвращает true
90 Возвращает false
```

<a id="sym-476878"></a>

## UE::Private::MessageProcessor::OnSegmenterUpdated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 93 · function

```
FOnOutboundTransferDataUpdated & UE::Private::MessageProcessor::OnSegmenterUpdated()
```

Границы Ctags · строки 93–97

```
95 Объявляет — static FOnOutboundTransferDataUpdated OnTransferUpdated;
96 Возвращает OnTransferUpdated
```

<a id="sym-476879"></a>

## UE::Private::MessageProcessor::OnReassemblerUpdated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 99 · function

```
FOnInboundTransferDataUpdated & UE::Private::MessageProcessor::OnReassemblerUpdated()
```

Границы Ctags · строки 99–103

```
101 Объявляет — static FOnInboundTransferDataUpdated OnTransferUpdated;
102 Возвращает OnTransferUpdated
```

<a id="sym-476880"></a>

## FUdpMessageProcessor::FNodeInfo::FNodeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 109 · function

```
FUdpMessageProcessor::FNodeInfo::FNodeInfo()
```

Передаёт управление ComputeWindowSize с аргументами 0, 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 109–116

```
115 Вызывает ComputeWindowSize(0, 0)
```

<a id="sym-476881"></a>

## FUdpMessageProcessor::FUdpMessageProcessor

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 118 · function

```
FUdpMessageProcessor::FUdpMessageProcessor(FSocket & InSocket,const FGuid & InNodeId,const FIPv4Endpoint & InMulticastEndpoint)
```

AST · строки 118–147

```
119 Инициализирует — : Beacon(nullptr) , LocalNodeId(InNodeId) , LastSentMessage(-1) , MulticastEndpoint(InMulticastEndpoint) , Socket(&InSocket) , SocketSender(nullptr) , bStopping(false) , bIsInitialized(false) , MessageFormat(GetDefault<UUdpMessagingSettings>()->MessageFormat)
129 Вызывает Init()
131 Записывает в MemoryLoggingThresholdMB значение GConfig->GetFloatOrDefault(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("NodeMemoryLoggingThresholdMB"), -1, GEngineIni)
133 Записывает в WorkEvent значение MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); })
138 Объявляет — const ELoadingPhase::Type LoadingPhase = IPluginManager::Get().GetLastCompletedLoadingPhase();
139 Если (LoadingPhase == ELoadingPhase::None || LoadingPhase < ELoadingPhase::PostDefault)
141   Вызывает IPluginManager::Get().OnLoadingPhaseComplete().AddRaw(this, &FUdpMessageProcessor::OnPluginLoadingPhaseComplete)
143 Иначе
145   Вызывает StartThread()
```

<a id="sym-476882"></a>

## FUdpMessageProcessor::FUdpMessageProcessor::__anonfd3a21f40102

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 134 · function

```
FUdpMessageProcessor::FUdpMessageProcessor::__anonfd3a21f40102(FEvent* EventToDelete)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-476883"></a>

## FUdpMessageProcessor::~FUdpMessageProcessor

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 150 · function

```
FUdpMessageProcessor::~FUdpMessageProcessor()
```

AST · строки 150–176

```
153 Если (Thread)
155   Вызывает Thread->Kill()
158 Записывает в Thread значение {}
159 Записывает в Beacon значение {}
162 Записывает в SocketSender значение {}
164 Вызывает IPluginManager::Get().OnLoadingPhaseComplete().RemoveAll(this)
167 Если (NodeLostDelegate.IsBound())
169   Перебор — for (auto& KnownNodePair : KnownNodes)
171     Вызывает NodeLostDelegate.Execute(KnownNodePair.Key)
175 Вызывает KnownNodes.Empty()
```

<a id="sym-476884"></a>

## FUdpMessageProcessor::StartThread

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 178 · function

```
void FUdpMessageProcessor::StartThread()
```

AST · строки 178–181

```
180 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FUdpMessageProcessor"), 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-476885"></a>

## FUdpMessageProcessor::OnPluginLoadingPhaseComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 183 · function

```
void FUdpMessageProcessor::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bPhaseSuccessful)
```

AST · строки 183–191

```
185 Вызывает check(!Thread)
186 Если (LoadingPhase == ELoadingPhase::PostDefault)
188   Вызывает IPluginManager::Get().OnLoadingPhaseComplete().RemoveAll(this)
189   Вызывает StartThread()
```

<a id="sym-476886"></a>

## FUdpMessageProcessor::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 193 · function

```
void FUdpMessageProcessor::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 193–199

```
195 Если (Beacon)
197   Вызывает Beacon->AddStaticEndpoint(InEndpoint)
```

<a id="sym-476887"></a>

## FUdpMessageProcessor::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 202 · function

```
void FUdpMessageProcessor::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 202–208

```
204 Если (Beacon)
206   Вызывает Beacon->RemoveStaticEndpoint(InEndpoint)
```

<a id="sym-476888"></a>

## FUdpMessageProcessor::GetKnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 210 · function

```
TArray<FIPv4Endpoint> FUdpMessageProcessor::GetKnownEndpoints() const
```

AST · строки 210–218

```
212 Объявляет — TArray<FIPv4Endpoint> Endpoints;
213 Перебор — for (const auto& NodePair : KnownNodes)
215   Вызывает Endpoints.Add(NodePair.Value.Endpoint)
217 Возвращает Endpoints
```

<a id="sym-476889"></a>

## FUdpMessageProcessor::GetRecipientsPerProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 223 · function

```
TMap<uint8,TArray<FGuid>> FUdpMessageProcessor::GetRecipientsPerProtocolVersion(const TArray<FGuid> & Recipients)
```

AST · строки 223–251

```
225 Объявляет — TMap<uint8, TArray<FGuid>> NodesPerVersion;
227 Объявляет — FScopeLock NodeVersionsLock(&NodeVersionCS);
231 Если (Recipients.Num() == 0)
233   Перебор — for (auto& NodePair : NodeVersions)
235     Вызывает NodesPerVersion.FindOrAdd(NodePair.Value).Add(NodePair.Key)
238 Иначе
240   Перебор — for (const FGuid& Recipient : Recipients)
242     Объявляет — uint8* Version = NodeVersions.Find(Recipient);
243     Если (Version)
245       Вызывает NodesPerVersion.FindOrAdd(*Version).Add(Recipient)
250 Возвращает NodesPerVersion
```

<a id="sym-476890"></a>

## FUdpMessageProcessor::EnqueueInboundSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 253 · function

```
bool FUdpMessageProcessor::EnqueueInboundSegment(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & InSender)
```

AST · строки 253–265

```
255 Если (bStopping)
257   Возвращает false
260 Вызывает InboundSegments.Enqueue(Data, InSender, FUdpMessagingTime::Now())
262 Вызывает WorkEvent->Trigger()
264 Возвращает true
```

<a id="sym-476891"></a>

## FUdpMessageProcessor::EnqueueOutboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 267 · function

```
bool FUdpMessageProcessor::EnqueueOutboundMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext,const TArray<FGuid> & Recipients)
```

AST · строки 267–290

```
269 Если (bStopping)
271   Возвращает false
274 Объявляет — TMap<uint8, TArray<FGuid>> RecipientPerVersions = GetRecipientsPerProtocolVersion(Recipients);
275 Перебор — for (const auto& RecipientVersion : RecipientPerVersions)
277   Объявляет — const FUdpMessagingTime EnqueueTime = FUdpMessagingTime::Now();
280   Объявляет — TSharedRef<FUdpSerializedMessage, ESPMode::ThreadSafe> SerializedMessage = MakeShared<FUdpSerializedMessage, ESPMode::ThreadSafe>(MessageFormat, RecipientVersion.Key, MessageContext->GetFlags());
283   Вызывает TGraphTask<FUdpSerializeMessageTask>::CreateTask().ConstructAndDispatchWhenReady(MessageContext, SerializedMessage, WorkEvent)
286   Вызывает OutboundMessages.Enqueue(SerializedMessage, RecipientVersion.Value, MessageContext->GetFlags(), EnqueueTime)
289 Возвращает true
```

<a id="sym-476892"></a>

## FUdpMessageProcessor::GetStats

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 292 · function

```
FMessageTransportStatistics FUdpMessageProcessor::GetStats(FGuid Node) const
```

AST · строки 292–300

```
294 Объявляет — FScopeLock NodeVersionLock(&StatisticsCS);
295 Если (FMessageTransportStatistics const* Stats = NodeStats.Find(Node))
297   Возвращает *Stats
299 Возвращает {}
```

<a id="sym-476893"></a>

## FUdpMessageProcessor::SendSegmenterStatsToListeners

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 302 · function

```
void FUdpMessageProcessor::SendSegmenterStatsToListeners(int32 MessageId,FGuid NodeId,const TSharedPtr<FUdpMessageSegmenter> & Segmenter)
```

AST · строки 302–329

```
304 Объявляет — FOnOutboundTransferDataUpdated& SegmenterUpdatedDelegate = UE::Private::MessageProcessor::OnSegmenterUpdated();
305 Если (!SegmenterUpdatedDelegate.IsBound())
307   Завершает вызов без значения
310 Если (!Segmenter->IsInitialized() || Segmenter->IsInvalid())
312   Завершает вызов без значения
315 Объявляет — const uint16 MaxSegmentSize = Segmenter->GetTotalSegmentSize();
316 Объявляет — const uint32 SegmentCount = Segmenter->GetSegmentCount();
317 Вызывает SegmenterUpdatedDelegate.Broadcast( { NodeId, MessageId, // Convert segment data into bytes. MaxSegmentSize * SegmentCount, MaxSegmentSize * (SegmentCount - Segmenter->GetPendingSendSegmentsCount()), MaxSegmentSize * (Segmenter->GetAcknowledgedSegmentsCount()), EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Reliable), EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Traced), Segmenter->AreAcknowledgementsComplete() })
```

<a id="sym-476894"></a>

## FUdpMessageProcessor::UpdateNetworkStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 331 · function

```
void FUdpMessageProcessor::UpdateNetworkStatistics()
```

AST · строки 331–339

```
333 Объявляет — FScopeLock NodeVersionLock(&StatisticsCS);
334 Вызывает NodeStats.Reset()
335 Перебор — for (const auto& NodePair : KnownNodes)
337   Вызывает NodeStats.Add(NodePair.Key, NodePair.Value.Statistics)
```

<a id="sym-476895"></a>

## FUdpMessageProcessor::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 344 · function

```
FSingleThreadRunnable * FUdpMessageProcessor::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 344–347

```
346 Возвращает this
```

<a id="sym-476896"></a>

## FUdpMessageProcessor::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 350 · function

```
bool FUdpMessageProcessor::Init()
```

AST · строки 350–393

```
352 Если (!bIsInitialized)
354   Объявляет — const UUdpMessagingSettings* Settings = GetDefault<UUdpMessagingSettings>();
356   Объявляет — UE::UdpMessaging::FSocketSender::FOptions SenderOpts;
358   Записывает в SenderOpts.SegmentOffloadSize значение Settings->bSegmentationOffload ? (Settings->GetMaxPacketSize() - UE::UdpMessaging::PacketHeaderBytes) : 0
363   Объявляет — const uint64 OneGbitPerSecondInBytes = 125000000;
364   Записывает в SenderOpts.BytesPerSec значение GetDefault<UUdpMessagingSettings>()->GetMaxSendRate() * OneGbitPerSecondInBytes
365   Записывает в SenderOpts.MaxBurstBytes значение SenderOpts.BytesPerSec * 0.1
367   Записывает в SocketSender значение MakeUnique<UE::UdpMessaging::FSocketSender>(Socket, TEXT("FUdpMessageProcessor.Sender"), SenderOpts)
369   Записывает в Beacon значение MakeUnique<FUdpMessageBeacon>(SocketSender.Get(), LocalNodeId, MulticastEndpoint)
371   Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
372     Записывает в LocalNodeTraceId значение NextNodeTraceId++
375   Вызывает TRACE_UDPMESSAGING_DISCOVERED_NODE( LocalNodeTraceId, 0, LocalNodeId, FIPv4Endpoint(SocketSender->GetAddress()), UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION )
380   Вызывает SupportedProtocolVersions.Add(UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION)
382   Вызывает SupportedProtocolVersions.Add(17)
383   Вызывает SupportedProtocolVersions.Add(16)
384   Вызывает SupportedProtocolVersions.Add(15)
385   Вызывает SupportedProtocolVersions.Add(14)
386   Вызывает SupportedProtocolVersions.Add(13)
387   Вызывает SupportedProtocolVersions.Add(12)
388   Вызывает SupportedProtocolVersions.Add(11)
389   Вызывает SupportedProtocolVersions.Add(10)
390   Записывает в bIsInitialized значение true
392 Возвращает bIsInitialized
```

<a id="sym-476897"></a>

## FUdpMessageProcessor::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 396 · function

```
uint32 FUdpMessageProcessor::Run()
```

AST · строки 396–430

```
398 Объявляет — FUdpMessagingTime LastTime = FUdpMessagingTime::Now();
400 Цикл с условием — while (!bStopping)
402   Вызывает WorkEvent->Wait(CalculateWaitTime())
404   Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_Run)
406   Тело цикла — do
408     Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_Run_Frame)
410     Объявляет — const FUdpMessagingTime Now = FUdpMessagingTime::Now();
411     Записывает в DeltaTime значение Now - LastTime
412     Записывает в LastTime значение Now
414     Цикл — for (TSet<FUdpReassembledMessageSharedPtr>::TIterator It = PendingTypeLookup.CreateIterator(); It; ++It)
416       Если (LookupAndCacheMessageType(*It))
418         Вызывает It.RemoveCurrent()
422     Вызывает ConsumeInboundSegments()
423     Вызывает ConsumeOutboundMessages()
424     Вызывает UpdateKnownNodes()
425     Вызывает UpdateNetworkStatistics()
406   Условие продолжения — ((!InboundSegments.IsEmpty() || MoreToSend()) && !bStopping)
429 Возвращает 0
```

<a id="sym-476898"></a>

## FUdpMessageProcessor::Stop

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 433 · function

```
void FUdpMessageProcessor::Stop()
```

AST · строки 433–437

```
435 Записывает в bStopping значение true
436 Вызывает WorkEvent->Trigger()
```

<a id="sym-476899"></a>

## FUdpMessageProcessor::WaitAsyncTaskCompletion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 440 · function

```
void FUdpMessageProcessor::WaitAsyncTaskCompletion()
```

AST · строки 440–474

```
443 Вызывает Stop()
446 Если (Thread)
448   Вызывает Thread->WaitForCompletion()
452 Объявляет — auto HasIncompleteSerializationTasks = [this]() { for (const TPair<FGuid, FNodeInfo>& GuidNodeInfoPair : KnownNodes) { for (const TPair<int32, TSharedPtr<FUdpMessageSegmenter>>& SegmenterPair: GuidNodeInfoPair.Value.Segmenters) { if (!SegmenterPair.Value->IsMessageSerializationDone()) { return true; } } } return false; };
470 Цикл с условием — while (HasIncompleteSerializationTasks())
472   Вызывает FPlatformProcess::Sleep(0)
```

<a id="sym-476900"></a>

## FUdpMessageProcessor::WaitAsyncTaskCompletion::__anonfd3a21f40202

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 453 · function

```
FUdpMessageProcessor::WaitAsyncTaskCompletion::__anonfd3a21f40202()
```

Лямбда AST · строки 453–466

```
452 Захват лямбды — [this]
454 Перебор — for (const TPair<FGuid, FNodeInfo>& GuidNodeInfoPair : KnownNodes)
456   Перебор — for (const TPair<int32, TSharedPtr<FUdpMessageSegmenter>>& SegmenterPair: GuidNodeInfoPair.Value.Segmenters)
458     Если (!SegmenterPair.Value->IsMessageSerializationDone())
460       Возвращает true
465 Возвращает false
```

<a id="sym-476901"></a>

## FUdpMessageProcessor::Tick

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 479 · function

```
void FUdpMessageProcessor::Tick()
```

AST · строки 479–485

```
481 Вызывает ConsumeInboundSegments()
482 Вызывает ConsumeOutboundMessages()
483 Вызывает UpdateKnownNodes()
484 Вызывает UpdateNetworkStatistics()
```

<a id="sym-476902"></a>

## FUdpMessageProcessor::AcknowledgeReceipt

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 490 · function

```
void FUdpMessageProcessor::AcknowledgeReceipt(int32 MessageId,const FNodeInfo & NodeInfo)
```

AST · строки 490–518

```
492 Объявляет — FUdpMessageSegment::FHeader Header;
494 Записывает в Header.ProtocolVersion значение NodeInfo.ProtocolVersion
495 Записывает в Header.RecipientNodeId значение NodeInfo.NodeId
496 Записывает в Header.SenderNodeId значение LocalNodeId
497 Записывает в Header.SegmentType значение EUdpMessageSegments::Acknowledge
500 Объявляет — FUdpMessageSegment::FAcknowledgeChunk AcknowledgeChunk;
502 Записывает в AcknowledgeChunk.MessageId значение MessageId
505 Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
506 Операция — *Writer << Header
507 Вызывает AcknowledgeChunk.Serialize(*Writer, NodeInfo.ProtocolVersion)
509 Объявляет — const bool bAllowSegmentation_false = false;
510 Объявляет — const bool bHighPriority_true = true;
511 Если (!SocketSender->Send(Writer, NodeInfo.Endpoint, bAllowSegmentation_false, bHighPriority_true))
513   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::AcknowledgeReceipt failed to send %ls.", *NodeInfo.Endpoint.ToString())
514   Завершает вызов без значения
517 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Sending EUdpMessageSegments::Acknowledge for msg %d from %ls", MessageId, *NodeInfo.NodeId.ToString())
```

<a id="sym-476903"></a>

## FUdpMessageProcessor::CalculateWaitTime

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 521 · function

```
FTimespan FUdpMessageProcessor::CalculateWaitTime() const
```

Возвращает результат FTimespan::FromMilliseconds с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–525

```
524 Возвращает FTimespan::FromMilliseconds(10)
```

<a id="sym-476904"></a>

## FUdpMessageProcessor::ConsumeInboundSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 528 · function

```
void FUdpMessageProcessor::ConsumeInboundSegments()
```

AST · строки 528–647

```
530 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ConsumeInboundSegments)
532 Объявляет — const FTimespan MaxWorkTimespan = FTimespan::FromMilliseconds(5);
533 Объявляет — const FUdpMessagingTime EndWorkTime = FUdpMessagingTime::Now() + MaxWorkTimespan;
535 Цикл с условием — while (TOptional<FInboundSegment> SegmentOptional = InboundSegments.Dequeue())
537   Объявляет — FInboundSegment& Segment = SegmentOptional.GetValue();
540   Если (!Segment.Data.IsValid())
542     Переходит к следующей итерации — continue;
545   Объявляет — FUdpMessageSegment::FHeader Header;
546   Операция — *Segment.Data << Header
548   Объявляет — const bool bPassesFilter = FilterSegment(Header, Segment.Sender);
549   Если (bEnableMessageDelegates)
551     Вызывает InboundSegmentDelegate.Broadcast(Segment, Header.SenderNodeId, Header.SegmentType, bPassesFilter)
554   Если (bPassesFilter)
556     Объявляет — FNodeInfo& NodeInfo = KnownNodes.FindOrAdd(Header.SenderNodeId);
558     Если (!NodeInfo.NodeId.IsValid())
560       Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
561         Записывает в NodeInfo.NodeTraceId значение NextNodeTraceId++
563       Записывает в NodeInfo.NodeId значение Header.SenderNodeId
564       Записывает в NodeInfo.ProtocolVersion значение Header.ProtocolVersion
566       Вызывает TRACE_UDPMESSAGING_DISCOVERED_NODE(NodeInfo.NodeTraceId, LocalNodeTraceId, NodeInfo.NodeId, Segment.Sender, NodeInfo.ProtocolVersion)
569       Объявляет — const uint16 MaxSegmentSizeV10_V17 = 2048 - UE::UdpMessaging::PacketHeaderBytes;
570       Объявляет — const uint16 MaxSegmentSize = GetDefault<UUdpMessagingSettings>()->GetMaxPacketSize() - UE::UdpMessaging::PacketHeaderBytes;
573       Записывает в NodeInfo.MaxSegmentSize значение (Header.ProtocolVersion >= 18) ? MaxSegmentSize : MaxSegmentSizeV10_V17
578       Если (const uint16 SegmentOffloadPayloadSize = SocketSender->GetSegmentOffloadSize())
580         Записывает в NodeInfo.MaxSegmentSize значение FMath::Min(NodeInfo.MaxSegmentSize, SegmentOffloadPayloadSize)
583       Вызывает NodeDiscoveredDelegate.ExecuteIfBound(NodeInfo.NodeId)
584       Записывает в bAddedNewKnownNodes значение true
587     Записывает в NodeInfo.Endpoint значение Segment.Sender
588     Записывает в NodeInfo.LastSegmentReceivedTime значение FUdpMessagingTime::Now()
589     Записывает в NodeInfo.MaxWindowSize значение CVarUdpMessagingMaxWindowSize.GetValueOnAnyThread()
591     Выбор ветви — switch (Header.SegmentType)
593       Ветка EUdpMessageSegments::Abort
594         Вызывает ProcessAbortSegment(Segment, NodeInfo)
595         Выходит из ближайшего цикла или switch — break;
597       Ветка EUdpMessageSegments::Acknowledge
598         Вызывает ProcessAcknowledgeSegment(Segment, NodeInfo)
599         Выходит из ближайшего цикла или switch — break;
601       Ветка EUdpMessageSegments::AcknowledgeSegments
602         Вызывает ProcessAcknowledgeSegmentsSegment(Segment, NodeInfo)
603         Выходит из ближайшего цикла или switch — break;
605       Ветка EUdpMessageSegments::Bye
606         Вызывает ProcessByeSegment(Segment, NodeInfo)
607         Выходит из ближайшего цикла или switch — break;
609       Ветка EUdpMessageSegments::Data
610         Вызывает ProcessDataSegment(Segment, NodeInfo)
611         Выходит из ближайшего цикла или switch — break;
613       Ветка EUdpMessageSegments::Hello
614         Вызывает ProcessHelloSegment(Segment, NodeInfo)
615         Выходит из ближайшего цикла или switch — break;
617       Ветка EUdpMessageSegments::Ping
618         Вызывает ProcessPingSegment(Segment, NodeInfo)
619         Выходит из ближайшего цикла или switch — break;
621       Ветка EUdpMessageSegments::Pong
622         Вызывает ProcessPongSegment(Segment, NodeInfo)
623         Выходит из ближайшего цикла или switch — break;
625       Ветка EUdpMessageSegments::Retransmit
626         Вызывает ProcessRetransmitSegment(Segment, NodeInfo)
627         Выходит из ближайшего цикла или switch — break;
629       Ветка EUdpMessageSegments::Timeout
630         Вызывает ProcessTimeoutSegment(Segment, NodeInfo)
631         Выходит из ближайшего цикла или switch — break;
633       Ветка EUdpMessageSegments::Mesh
634         Вызывает ProcessMeshSegment(Segment, NodeInfo)
635         Выходит из ближайшего цикла или switch — break;
637       Ветка default
638         Вызывает ProcessUnknownSegment(Segment, NodeInfo, (uint8)Header.SegmentType)
642   Если (FUdpMessagingTime::Now() >= EndWorkTime)
644     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-476905"></a>

## FUdpMessageProcessor::AssignNextMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 649 · function

```
int32 FUdpMessageProcessor::AssignNextMessageId()
```

AST · строки 649–658

```
651 Операция — ++LastSentMessage
652 Если (LastSentMessage < 0)
655   Записывает в LastSentMessage значение 0
657 Возвращает LastSentMessage
```

<a id="sym-476906"></a>

## FUdpMessageProcessor::ConsumeOneOutboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 660 · function

```
void FUdpMessageProcessor::ConsumeOneOutboundMessage(const FOutboundMessage & OutboundMessage)
```

AST с фрагментами · строки 660–731

```
662 Объявляет — const auto FindNodeWithLog = [this](const FGuid &Id) { FNodeInfo *NodeInfo = KnownNodes.Find(Id); if (NodeInfo == nullptr) { UE_LOGF(LogUdpMessaging, Verbose, "No recipient NodeInfo found for %ls", *Id.ToString()); } return NodeInfo; };
672 Объявляет — TArray<FNodeInfo*> Recipients;
673 Вызывает Algo::TransformIf(OutboundMessage.RecipientIds, Recipients, [FindNodeWithLog](const FGuid &Id) {return FindNodeWithLog(Id);}, [this](const FGuid &Id) {return KnownNodes.Find(Id);} )
677 Объявляет — const bool bIsReliable = EnumHasAnyFlags(OutboundMessage.MessageFlags, EMessageFlags::Reliable);
679 Объявляет — const int32 MessageId = AssignNextMessageId();
681 Перебор — for (FNodeInfo* RecipientNodeInfo : Recipients)
683   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( OutboundMessage.EnqueueTime.Cycles, LocalNodeTraceId, RecipientNodeInfo->NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::EnqueueOutbound )
691   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, RecipientNodeInfo->NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::ConsumeOutbound )
699   Вызывает UE_LOG(LogUdpMessaging, VeryVerbose, TEXT("Passing %" INT64_FMT " byte message to be segment-sent %d to %s with id %s"), OutboundMessage.SerializedMessage->TotalSize(), MessageId, *RecipientNodeInfo->Endpoint.ToString(), *RecipientNodeInfo->NodeId.ToString())
705   Если (!bIsReliable && !RecipientNodeInfo->CanSendSegments())
708     Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, RecipientNodeInfo->NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
715     Переходит к следующей итерации — continue;
718   Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = MakeShared<FUdpMessageSegmenter>( OutboundMessage.SerializedMessage.ToSharedRef(), RecipientNodeInfo->MaxSegmentSize);
721   Вызывает RecipientNodeInfo->Segmenters.Add(MessageId, Segmenter)
722   Если (bIsReliable)
724     Вызывает RecipientNodeInfo->ReliableWorkQueue.Add(MessageId)
726   Иначе
728     Вызывает RecipientNodeInfo->UnreliableWorkQueue.Add(MessageId)
```

<a id="sym-476907"></a>

## FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40302

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 663 · function

```
FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40302(const FGuid &Id)
```

Лямбда AST · строки 663–670

```
662 Захват лямбды — [this]
664 Объявляет — FNodeInfo *NodeInfo = KnownNodes.Find(Id);
665 Если (NodeInfo == nullptr)
667   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "No recipient NodeInfo found for %ls", *Id.ToString())
669 Возвращает NodeInfo
```

<a id="sym-476908"></a>

## FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40402

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 674 · function

```
FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40402(const FGuid &Id)
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — [FindNodeWithLog]
674 Возвращает FindNodeWithLog(Id)
```

<a id="sym-476909"></a>

## FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40502

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 675 · function

```
FUdpMessageProcessor::ConsumeOneOutboundMessage::__anonfd3a21f40502(const FGuid &Id)
```

Лямбда AST · строки 675–675

```
675 Захват лямбды — [this]
675 Возвращает KnownNodes.Find(Id)
```

<a id="sym-476910"></a>

## FUdpMessageProcessor::ConsumeOutboundMessages

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 733 · function

```
void FUdpMessageProcessor::ConsumeOutboundMessages()
```

AST · строки 733–742

```
735 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ConsumeOutputMessages)
737 Цикл с условием — while (TOptional<FOutboundMessage> OutboundMessageOptional = OutboundMessages.Dequeue())
739   Объявляет — const FOutboundMessage& OutboundMessage = OutboundMessageOptional.GetValue();
740   Вызывает ConsumeOneOutboundMessage(OutboundMessage)
```

<a id="sym-476911"></a>

## FUdpMessageProcessor::FilterSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 744 · function

```
bool FUdpMessageProcessor::FilterSegment(const FUdpMessageSegment::FHeader & Header,const FIPv4Endpoint & Sender)
```

AST · строки 744–764

```
747 Если (Header.SenderNodeId == LocalNodeId)
749   Возвращает false
752 Если (!CanAcceptEndpointDelegate.Execute(Header.SenderNodeId, Sender))
754   Возвращает false
758 Если (!SupportedProtocolVersions.Contains(Header.ProtocolVersion))
760   Возвращает false
763 Возвращает true
```

<a id="sym-476912"></a>

## FUdpMessageProcessor::ProcessAbortSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 767 · function

```
void FUdpMessageProcessor::ProcessAbortSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 767–786

```
769 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessAbortSegment)
771 Объявляет — FUdpMessageSegment::FAbortChunk AbortChunk;
772 Вызывает AbortChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
774 Объявляет — const int32 NumRemoved = NodeInfo.Segmenters.Remove(AbortChunk.MessageId);
776 Если (NumRemoved)
778   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, AbortChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
```

<a id="sym-476913"></a>

## FUdpMessageProcessor::ProcessAcknowledgeSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 789 · function

```
void FUdpMessageProcessor::ProcessAcknowledgeSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 789–820

```
791 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessAcknowledgeSegment)
793 Объявляет — FUdpMessageSegment::FAcknowledgeChunk AcknowledgeChunk;
794 Вызывает AcknowledgeChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
796 Объявляет — TSharedPtr<FUdpMessageSegmenter>* FoundSegmenter = NodeInfo.Segmenters.Find(AcknowledgeChunk.MessageId);
797 Если (FoundSegmenter)
799   Объявляет — TSharedPtr<FUdpMessageSegmenter>& Segmenter = *FoundSegmenter;
800   Если (EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Reliable))
802     Вызывает NodeInfo.MarkComplete(AcknowledgeChunk.MessageId, FUdpMessagingTime::Now())
804   Вызывает SendSegmenterStatsToListeners(AcknowledgeChunk.MessageId, NodeInfo.NodeId, Segmenter)
807 Объявляет — const int32 NumRemoved = NodeInfo.Segmenters.Remove(AcknowledgeChunk.MessageId);
808 Если (NumRemoved)
810   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, AcknowledgeChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Complete )
819 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Received Acknowledge for %d from %ls", AcknowledgeChunk.MessageId , *NodeInfo.NodeId.ToString())
```

<a id="sym-476914"></a>

## FUdpMessageProcessor::ProcessAcknowledgeSegmentsSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 823 · function

```
void FUdpMessageProcessor::ProcessAcknowledgeSegmentsSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 823–842

```
825 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessAcknowledgeSegmentsSegment)
827 Объявляет — FUdpMessageSegment::FAcknowledgeSegmentsChunk AcknowledgeChunk;
828 Вызывает AcknowledgeChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
830 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Received AcknowledgeSegments for %d from %ls", AcknowledgeChunk.MessageId, *NodeInfo.NodeId.ToString())
831 Объявляет — const bool bIsComplete = NodeInfo.MarkAcks(AcknowledgeChunk.MessageId, AcknowledgeChunk.Segments, FUdpMessagingTime::Now());
832 Если (bIsComplete)
834   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, AcknowledgeChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Complete )
```

<a id="sym-476915"></a>

## FUdpMessageProcessor::ProcessByeSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 845 · function

```
void FUdpMessageProcessor::ProcessByeSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 845–856

```
847 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessByeSegment)
849 Объявляет — FGuid RemoteNodeId;
850 Операция — *Segment.Data << RemoteNodeId
852 Если (RemoteNodeId.IsValid() && (RemoteNodeId == NodeInfo.NodeId))
854   Вызывает RemoveKnownNode(RemoteNodeId)
```

<a id="sym-476916"></a>

## FUdpMessageProcessor::ProcessDataSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 859 · function

```
void FUdpMessageProcessor::ProcessDataSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 859–958

```
861 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessDataSegment)
863 Объявляет — FUdpMessageSegment::FDataChunk DataChunk;
864 Вызывает DataChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
866 Если (Segment.Data->IsError())
868   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::ProcessDataSegment: Failed to serialize DataChunk. Sender=%ls", *(Segment.Sender.ToString()))
870   Завершает вызов без значения
873 Если (NodeInfo.RecentlyDeliveredMessages.Contains(DataChunk.MessageId))
875   Вызывает UE_LOGF(LogUdpMessaging, VeryVerbose, "FUdpMessageProcessor::ProcessDataSegment: Ignoring segment for recently delivered message %d", DataChunk.MessageId)
877   Завершает вызов без значения
880 Объявляет — TSharedPtr<FUdpReassembledMessage>& ReassembledMessage = NodeInfo.ReassembledMessages.FindOrAdd(DataChunk.MessageId);
883 Если (!ReassembledMessage.IsValid())
885   Записывает в ReassembledMessage значение MakeShared<FUdpReassembledMessage>( NodeInfo.ProtocolVersion, DataChunk.MessageFlags, DataChunk.MessageSize, DataChunk.TotalSegments, DataChunk.Sequence, Segment.Sender )
894   Если (ReassembledMessage->IsMalformed())
898     Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::ProcessDataSegment: Ignoring malformed Message %ls", *(ReassembledMessage->Describe()))
899     Вызывает NodeInfo.ReassembledMessages.Remove(DataChunk.MessageId)
900     Вызывает ReassembledMessage.Reset()
901     Завершает вызов без значения
904   Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
905     Записывает в ReassembledMessage->GetTraceMetadata() значение { .SenderShortId = NodeInfo.NodeTraceId, .RecipientShortId = LocalNodeTraceId, .MessageId = DataChunk.MessageId }
908   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE(Segment.EnqueueTime.Cycles, NodeInfo.NodeTraceId, LocalNodeTraceId, DataChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::FirstSegmentEnqueueInbound)
909   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE(FPlatformTime::Cycles64(), NodeInfo.NodeTraceId, LocalNodeTraceId, DataChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::BeginReassembly)
910   Вызывает TRACE_UDPMESSAGING_MESSAGE_SUMMARY(NodeInfo.NodeTraceId, LocalNodeTraceId, DataChunk.MessageId, DataChunk.MessageSize, DataChunk.TotalSegments, DataChunk.MessageFlags)
913 Обновляет NodeInfo.Statistics.TotalBytesReceived операцией += с DataChunk.Data.Num()
914 Операция — NodeInfo.Statistics.PacketsReceived++
915 Вызывает ReassembledMessage->Reassemble(DataChunk.SegmentNumber, DataChunk.SegmentOffset, DataChunk.Data, FUdpMessagingTime::Now())
917 Если (DataChunk.SegmentNumber == 0)
919   Если (!LookupAndCacheMessageType(ReassembledMessage))
921     Вызывает PendingTypeLookup.Add(ReassembledMessage)
925 Объявляет — FOnInboundTransferDataUpdated& ReassemblerUpdated = UE::Private::MessageProcessor::OnReassemblerUpdated();
926 Если (ReassemblerUpdated.IsBound())
928   Вызывает ReassemblerUpdated.Broadcast( { NodeInfo.NodeId, DataChunk.MessageId, NodeInfo.MaxSegmentSize * ReassembledMessage->GetPendingSegmentsCount(), ReassembledMessage->GetReceivedBytes(), ReassembledMessage->IsReliable(), EnumHasAnyFlags(ReassembledMessage->GetFlags(), EMessageFlags::Traced), ReassembledMessage->IsComplete() } )
942 Если (!ReassembledMessage->IsComplete() || ReassembledMessage->IsPendingDelivery() || ReassembledMessage->IsDelivered())
944   Завершает вызов без значения
947 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE(FPlatformTime::Cycles64(), NodeInfo.NodeTraceId, LocalNodeTraceId, DataChunk.MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::EndReassembly)
949 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "FUdpMessageProcessor::ProcessDataSegment: Reassembled %d bytes message %ls with %d for %ls (%ls)", ReassembledMessage->GetData().Num(), *ReassembledMessage->Describe(), DataChunk.MessageId, *NodeInfo.NodeId.ToString(), *NodeInfo.Endpoint.ToString())
956 Вызывает AcknowledgeReceipt(DataChunk.MessageId, NodeInfo)
957 Вызывает TryDeliverMessage(ReassembledMessage, NodeInfo)
```

<a id="sym-476917"></a>

## FUdpMessageProcessor::ProcessHelloSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 961 · function

```
void FUdpMessageProcessor::ProcessHelloSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 961–967

```
963 Объявляет — FGuid RemoteNodeId;
964 Операция — *Segment.Data << RemoteNodeId
966 Вызывает ensure(RemoteNodeId == NodeInfo.NodeId)
```

<a id="sym-476918"></a>

## FUdpMessageProcessor::ProcessPingSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 969 · function

```
void FUdpMessageProcessor::ProcessPingSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 969–1013

```
971 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessPingSegment)
973 Объявляет — FGuid RemoteNodeId;
974 Операция — *Segment.Data << RemoteNodeId
975 Объявляет — uint8 NodeProtocolVersion;
976 Операция — *Segment.Data << NodeProtocolVersion
978 Вызывает ensure(RemoteNodeId == NodeInfo.NodeId)
981 Объявляет — uint8 ProtocolVersion = FMath::Min<uint8>(NodeProtocolVersion, UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION);
984 Если (!SupportedProtocolVersions.Contains(ProtocolVersion))
986   Вызывает RemoveKnownNode(NodeInfo.NodeId)
987   Завершает вызов без значения
991 Записывает в NodeInfo.ProtocolVersion значение ProtocolVersion
994 Объявляет — FUdpMessageSegment::FHeader Header;
997 Записывает в Header.ProtocolVersion значение ProtocolVersion
998 Записывает в Header.RecipientNodeId значение NodeInfo.NodeId
999 Записывает в Header.SenderNodeId значение LocalNodeId
1000 Записывает в Header.SegmentType значение EUdpMessageSegments::Pong
1003 Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
1005 Операция — *Writer << Header
1006 Операция — *Writer << LocalNodeId
1009 Если (!SocketSender->Send(Writer, NodeInfo.Endpoint))
1011   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::ProcessPingSegment failed to send ping segment %ls.", *NodeInfo.Endpoint.ToString())
```

<a id="sym-476919"></a>

## FUdpMessageProcessor::ProcessPongSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1016 · function

```
void FUdpMessageProcessor::ProcessPongSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 1016–1022

```
1018 Объявляет — FGuid RemoteNodeId;
1019 Операция — *Segment.Data << RemoteNodeId
1021 Вызывает ensure(RemoteNodeId == NodeInfo.NodeId)
```

<a id="sym-476920"></a>

## FUdpMessageProcessor::ProcessRetransmitSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1024 · function

```
void FUdpMessageProcessor::ProcessRetransmitSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 1024–1050

```
1026 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessRetransmitSegment)
1028 Объявляет — FUdpMessageSegment::FRetransmitChunk RetransmitChunk;
1029 Объявляет — int32 TargetMessageId = RetransmitChunk.GetMessageId(*Segment.Data);
1030 Если (NodeInfo.Segmenters.IsEmpty() || !NodeInfo.Segmenters.Contains(TargetMessageId))
1033   Завершает вызов без значения
1036 Вызывает RetransmitChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
1038 Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = NodeInfo.Segmenters.FindRef(RetransmitChunk.MessageId);
1040 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Received retransmit for %d from %ls", RetransmitChunk.MessageId, *NodeInfo.NodeId.ToString())
1042 Если (Segmenter.IsValid())
1044   Вызывает Segmenter->MarkForRetransmission(RetransmitChunk.Segments)
1046 Иначе
1048   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "No such segmenter for message %d", RetransmitChunk.MessageId)
```

<a id="sym-476921"></a>

## FUdpMessageProcessor::ProcessTimeoutSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1053 · function

```
void FUdpMessageProcessor::ProcessTimeoutSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 1053–1071

```
1055 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_ProcessTimeoutSegment)
1057 Если (NodeInfo.Segmenters.IsEmpty())
1060   Завершает вызов без значения
1062 Объявляет — FUdpMessageSegment::FTimeoutChunk TimeoutChunk;
1063 Вызывает TimeoutChunk.Serialize(*Segment.Data, NodeInfo.ProtocolVersion)
1065 Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = NodeInfo.Segmenters.FindRef(TimeoutChunk.MessageId);
1067 Если (Segmenter.IsValid())
1069   Вызывает Segmenter->MarkForRetransmission()
```

<a id="sym-476922"></a>

## FUdpMessageProcessor::ProcessUnknownSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1073 · function

```
void FUdpMessageProcessor::ProcessUnknownSegment(FInboundSegment & Segment,FNodeInfo & EndpointInfo,uint8 SegmentType)
```

AST · строки 1073–1076

```
1075 Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Received unknown segment type '%i' from %ls", SegmentType, *Segment.Sender.ToText().ToString())
```

<a id="sym-476923"></a>

## FUdpMessageProcessor::LookupAndCacheMessageType

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1078 · function

```
bool FUdpMessageProcessor::LookupAndCacheMessageType(TSharedPtr<FUdpReassembledMessage,ESPMode::ThreadSafe> & ReassembledMessage)
```

AST · строки 1078–1116

```
1080 Если (ReassembledMessage->GetMessageTypeInfo().IsValid())
1082   Возвращает true
1085 Если (!ReassembledMessage->HasFirstSegment())
1087   Возвращает false
1090 Объявляет — FNameOrFTopLevel AssetPath = FUdpDeserializedMessage::PeekMessageTypeInfoName(*ReassembledMessage);
1092 Вызывает TRACE_UDPMESSAGING_MESSAGE_TYPEINFO( ReassembledMessage->GetTraceMetadata().SenderShortId, ReassembledMessage->GetTraceMetadata().RecipientShortId, ReassembledMessage->GetTraceMetadata().MessageId, AssetPath )
1099 Объявляет — FString PathAsString = Visit([](auto&& Path) -> FString { return Path.ToString(); }, AssetPath);
1100 Если (TWeakObjectPtr<UScriptStruct>* TypeInfo = CachedTypeInfoMap.Find(PathAsString))
1102   Вызывает ReassembledMessage->SetMessageTypeInfo(*TypeInfo)
1103   Возвращает true
1105 Иначе
1105   Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
1109     Объявляет — TWeakObjectPtr<UScriptStruct> Obj = FUdpDeserializedMessage::ResolvePath(AssetPath);
1110     Вызывает CachedTypeInfoMap.Add(PathAsString, Obj)
1111     Вызывает ReassembledMessage->SetMessageTypeInfo(MoveTemp(Obj))
1112     Возвращает true
1115 Возвращает false
```

<a id="sym-476924"></a>

## FUdpMessageProcessor::LookupAndCacheMessageType::__anonfd3a21f40602

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1099 · function

```
FString FUdpMessageProcessor::LookupAndCacheMessageType::__anonfd3a21f40602(auto&& Path)
```

Лямбда AST · строки 1099–1099

```
1099 Захват лямбды — []
1099 Возвращает Path.ToString()
```

<a id="sym-476925"></a>

## FUdpMessageProcessor::TryDeliverMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1118 · function

```
void FUdpMessageProcessor::TryDeliverMessage(const TSharedPtr<FUdpReassembledMessage> & ReassembledMessage,FNodeInfo & NodeInfo)
```

AST · строки 1118–1154

```
1121 Если (ReassembledMessage->GetMessageTypeInfo() == nullptr && (UE::IsSavingPackage() || IsGarbageCollecting()))
1123   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Skipping delivery of %ls", *ReassembledMessage->Describe())
1124   Завершает вызов без значения
1127 Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), NodeInfo.NodeTraceId, LocalNodeTraceId, ReassembledMessage->GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::PendingDelivery )
1135 Если (NodeInfo.NodeId.IsValid())
1137   Вызывает MessageReassembledDelegate.ExecuteIfBound(ReassembledMessage, nullptr, NodeInfo.NodeId)
1139 Иначе
1141   Вызывает UE_LOGF(LogUdpMessaging, Display, "Unable to deliver %ls due to invalid NodeId", *ReassembledMessage->Describe())
1143   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessage->GetTraceMetadata().SenderShortId, ReassembledMessage->GetTraceMetadata().RecipientShortId, ReassembledMessage->GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
1153 Вызывает ReassembledMessage->MarkPendingDelivery()
```

<a id="sym-476926"></a>

## FUdpMessageProcessor::RemoveKnownNode

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1157 · function

```
void FUdpMessageProcessor::RemoveKnownNode(const FGuid & NodeId)
```

AST · строки 1157–1161

```
1159 Вызывает NodeLostDelegate.ExecuteIfBound(NodeId)
1160 Вызывает KnownNodes.Remove(NodeId)
```

<a id="sym-476927"></a>

## HasTimedOut

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1163 · function

```
bool HasTimedOut(const FUdpMessagingTime & ReceivedTime,const FUdpMessagingTime & CurrentTime)
```

AST · строки 1163–1168

```
1165 Объявляет — const float TimeoutInSeconds = GetDefault<UUdpMessagingSettings>()->ConnectionTimeoutPeriod;
1166 Объявляет — FTimespan TimeoutInterval = FTimespan::FromSeconds(TimeoutInSeconds);
1167 Возвращает (ReceivedTime + TimeoutInterval) < CurrentTime
```

<a id="sym-476928"></a>

## FUdpMessageProcessor::RemoveDeadNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1170 · function

```
void FUdpMessageProcessor::RemoveDeadNodes()
```

AST · строки 1170–1192

```
1173 Объявляет — FTimespan DeadHelloTimespan = DeadHelloIntervals * Beacon->GetBeaconInterval();
1174 Если (DeadHelloTimespan.IsZero())
1177   Завершает вызов без значения
1180 Цикл — for (auto It = KnownNodes.CreateIterator(); It; ++It)
1182   Объявляет — FGuid& NodeId = It->Key;
1183   Объявляет — FNodeInfo& NodeInfo = It->Value;
1185   Если ((NodeId.IsValid()) && HasTimedOut(NodeInfo.LastSegmentReceivedTime, FUdpMessagingTime::Now()))
1187     Вызывает UE_LOGF(LogUdpMessaging, Display, "FUdpMessageProcessor::UpdateKnownNodes: Removing Node %ls (%ls)", *NodeInfo.NodeId.ToString(), *NodeInfo.Endpoint.ToString())
1188     Вызывает NodeLostDelegate.ExecuteIfBound(NodeId)
1189     Вызывает It.RemoveCurrent()
```

<a id="sym-476929"></a>

## FUdpMessageProcessor::MoreToSend

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1194 · function

```
bool FUdpMessageProcessor::MoreToSend()
```

AST · строки 1194–1204

```
1196 Перебор — for (auto& KnownNodePair : KnownNodes)
1198   Если (KnownNodePair.Value.CanSendSegments() && KnownNodePair.Value.HasSegmenterThatCanSend(FUdpMessagingTime::Now()))
1200     Возвращает true
1203 Возвращает false
```

<a id="sym-476930"></a>

## FUdpMessageProcessor::HandleSocketError

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1206 · function

```
void FUdpMessageProcessor::HandleSocketError(const TCHAR * ErrorReference,const FNodeInfo & NodeInfo) const
```

AST · строки 1206–1210

```
1208 Вызывает UE_LOGF(LogUdpMessaging, Error, "%ls, Socket error detected when communicating with %ls, Banning communication to that endpoint.", ErrorReference, *NodeInfo.Endpoint.ToString())
1209 Вызывает ErrorSendingToEndpointDelegate.Execute(NodeInfo.NodeId, NodeInfo.Endpoint)
```

<a id="sym-476931"></a>

## FUdpMessageProcessor::CanSendKnownNodesToKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1212 · function

```
bool FUdpMessageProcessor::CanSendKnownNodesToKnownNodes() const
```

AST · строки 1212–1215

```
1214 Возвращает bShareKnownNodes && bAddedNewKnownNodes
```

<a id="sym-476932"></a>

## FUdpMessageProcessor::SendKnownNodesToKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1217 · function

```
void FUdpMessageProcessor::SendKnownNodesToKnownNodes()
```

AST · строки 1217–1289

```
1219 Объявляет — FUdpMessageSegment::FHeader Header;
1221 Записывает в Header.SenderNodeId значение LocalNodeId
1222 Записывает в Header.ProtocolVersion значение UDP_MESSAGING_TRANSPORT_PROTOCOL_VERSION
1223 Записывает в Header.SegmentType значение EUdpMessageSegments::Mesh
1224 Операция — ;
1227 Объявляет — TArray<FIPv4Endpoint> Endpoints, OutEndpoints;
1228 Объявляет — TArray<FGuid> EndpointIds, OutIds;
1229 Перебор — for (const TPair<FGuid, FNodeInfo>& NodePair : KnownNodes)
1231   Вызывает EndpointIds.Add(NodePair.Key)
1232   Вызывает Endpoints.Add(NodePair.Value.Endpoint)
1236 Перебор — for (const TPair<FGuid, FNodeInfo>& NodePair : KnownNodes)
1239   Объявляет — TArrayView<FIPv4Endpoint> KnownEndpointsView(Endpoints);
1240   Объявляет — TArrayView<FGuid> KnownIdView(EndpointIds);
1242   Объявляет — const uint16 MeshSegmentFixedBytes = FUdpMessageSegment::FHeader::SerializedBytes + sizeof(decltype(OutEndpoints)::SizeType) + sizeof(decltype(OutIds)::SizeType);
1246   Если (!ensure(MeshSegmentFixedBytes < NodePair.Value.MaxSegmentSize))
1248     Переходит к следующей итерации — continue;
1251   Объявляет — const uint16 MaxMeshPayload = NodePair.Value.MaxSegmentSize - MeshSegmentFixedBytes;
1252   Объявляет — const int32 NumEndpointsCanSend = MaxMeshPayload / (sizeof(FIPv4Endpoint) + sizeof(FGuid)) - 1;
1254   Если (!ensure(NumEndpointsCanSend > 0))
1256     Переходит к следующей итерации — continue;
1259   Объявляет — int32 Index = 0;
1260   Цикл с условием — while (Index < KnownEndpointsView.Num())
1262     Объявляет — const int32 NextBlockItemCount = FMath::Min(NumEndpointsCanSend, KnownEndpointsView.Num() - Index);
1263     Объявляет — TArrayView<FIPv4Endpoint> SlicedEndpointView = KnownEndpointsView.Slice(Index, NextBlockItemCount);
1264     Объявляет — TArrayView<FGuid> SlicedIdView = KnownIdView.Slice(Index, NextBlockItemCount);
1266     Записывает в OutEndpoints значение SlicedEndpointView
1267     Записывает в OutIds значение SlicedIdView
1269     Вызывает UE_LOGF(LogUdpMessaging, VeryVerbose, "FUdpMessageProcessor::SendKnownNodesToKnownNodes Sending updated known nodes.")
1271     Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
1273     Операция — *Writer << Header
1274     Операция — *Writer << OutEndpoints
1275     Операция — *Writer << OutIds
1278     Объявляет — const FIPv4Endpoint& Endpoint = NodePair.Value.Endpoint;
1279     Если (!SocketSender->Send(Writer, Endpoint))
1281       Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::SendKnownNodesToKnownNodes failed to share endpoint information to %ls.", *Endpoint.ToString())
1284     Обновляет Index операцией += с NumEndpointsCanSend
1288 Записывает в bAddedNewKnownNodes значение false
```

<a id="sym-476933"></a>

## FUdpMessageProcessor::ProcessMeshSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1291 · function

```
void FUdpMessageProcessor::ProcessMeshSegment(FInboundSegment & Segment,FNodeInfo & NodeInfo)
```

AST · строки 1291–1306

```
1293 Объявляет — TArray<FGuid> Ids;
1294 Объявляет — TArray<FIPv4Endpoint> Endpoints;
1295 Операция — *Segment.Data << Endpoints
1296 Операция — *Segment.Data << Ids
1298 Вызывает check(Ids.Num() == Endpoints.Num())
1299 Цикл — for (int32 Index = 0; Index < Ids.Num(); Index ++)
1301   Если (LocalNodeId != Ids[Index] && !KnownNodes.Find(Ids[Index]))
1303     Вызывает AddStaticEndpoint(Endpoints[Index])
```

<a id="sym-476934"></a>

## FUdpMessageProcessor::UpdateKnownNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1308 · function

```
void FUdpMessageProcessor::UpdateKnownNodes()
```

AST · строки 1308–1377

```
1310 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_UpdateKnownNodes)
1312 Вызывает RemoveDeadNodes()
1314 Вызывает UpdateNodesPerVersion()
1315 Вызывает Beacon->SetEndpointCount(KnownNodes.Num() + 1)
1317 Если (CanSendKnownNodesToKnownNodes())
1319   Вызывает SendKnownNodesToKnownNodes()
1322 Объявляет — float OutboundMessagesMemory = 0.0f;
1323 Объявляет — float ReassemblersMemory = 0.0f;
1324 Объявляет — constexpr uint32 LogFrequencySeconds = 5 * 60;
1325 Объявляет — bool bCanLogDebugInfo = FPlatformTime::Seconds() > LastReassemblersLogTime + LogFrequencySeconds;
1327 Объявляет — bool bSuccess = true;
1328 Перебор — for (auto& KnownNodePair : KnownNodes)
1330   Объявляет — int32 NodeByteSent = UpdateSegmenters(KnownNodePair.Value);
1332   Записывает в bSuccess значение NodeByteSent >= 0
1333   Если (!bSuccess || UE::Private::MessageProcessor::ShouldErrorOnConnection(KnownNodePair.Value.Endpoint))
1335     Записывает в bSuccess значение false
1336     Вызывает HandleSocketError(TEXT("UpdateSegmenters"), KnownNodePair.Value)
1337     Выходит из ближайшего цикла или switch — break;
1340   Записывает в bSuccess значение UpdateReassemblers(KnownNodePair.Value)
1342   Если (!bSuccess)
1344     Вызывает HandleSocketError(TEXT("UpdateReassemblers"), KnownNodePair.Value)
1345     Выходит из ближайшего цикла или switch — break;
1348   Если (MemoryLoggingThresholdMB >= 0 && bCanLogDebugInfo)
1350     Объявляет — uint32 ReassembledTotalBytes = 0;
1351     Перебор — for (const TPair<int32, TSharedPtr<FUdpReassembledMessage>>& Pair : KnownNodePair.Value.ReassembledMessages)
1353       Если (Pair.Value)
1355         Обновляет ReassembledTotalBytes операцией += с sizeof(FUdpReassembledMessage) + Pair.Value->GetReceivedBytes()
1359     Обновляет OutboundMessagesMemory операцией += с ReassembledTotalBytes / 1'000'000.f
1360     Обновляет ReassemblersMemory операцией += с KnownNodePair.Value.Statistics.BytesInflight / 1'000'000.f
1365 Если (MemoryLoggingThresholdMB >= 0 && OutboundMessagesMemory + ReassemblersMemory > MemoryLoggingThresholdMB && bCanLogDebugInfo)
1367   Вызывает UE_LOGF(LogUdpMessaging, Log, "(Debug) MessageBus Memory Usage: Reassemblers: %.2f MB, Outbound messages: %.2f MB", ReassemblersMemory, OutboundMessagesMemory)
1368   Записывает в LastReassemblersLogTime значение FPlatformTime::Seconds()
1372 Если (!bSuccess || Beacon->HasSocketError())
1374   Записывает в bStopping значение true
1375   Вызывает ErrorDelegate.ExecuteIfBound()
```

<a id="sym-476935"></a>

## FUdpMessageProcessor::GetSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1379 · function

```
TSharedPtr<FUdpMessageSegmenter> * FUdpMessageProcessor::GetSegmenter(FNodeInfo & NodeInfo,int32 MessageId)
```

AST · строки 1379–1415

```
1381 Объявляет — TSharedPtr<FUdpMessageSegmenter>* FoundSegmenter = NodeInfo.Segmenters.Find(MessageId);
1382 Если (!FoundSegmenter)
1385   Возвращает nullptr
1388 Объявляет — TSharedPtr<FUdpMessageSegmenter>& Segmenter = *FoundSegmenter;
1389 Если (!Segmenter->IsInitialized())
1392   Если (Segmenter->TryInitialize())
1394     Ветка препроцессора — #if UDPMESSAGINGTRACE_ENABLED
1395       Вызывает Segmenter->EmitPostInitializeTraceEvents(LocalNodeTraceId, NodeInfo.NodeTraceId, MessageId)
1400 Если (Segmenter->IsInvalid())
1402   Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::GetInitializedSegments segmenter is invalid. Removing from send queue.")
1403   Вызывает NodeInfo.Segmenters.Remove(MessageId)
1404   Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
1411   Возвращает nullptr
1414 Возвращает FoundSegmenter
```

<a id="sym-476936"></a>

## FUdpMessageProcessor::FillDataChunk

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1417 · function

```
bool FUdpMessageProcessor::FillDataChunk(FUdpMessageSegment::FDataChunk & OutDataChunk,FNodeInfo & NodeInfo,TSharedPtr<FUdpMessageSegmenter> & Segmenter,int32 MessageId)
```

AST · строки 1417–1435

```
1420 Объявляет — uint32 OutSegmentNumber;
1421 Если (!Segmenter->GetNextPendingSegment(OutDataChunk.Data, OutSegmentNumber))
1423   Возвращает false
1426 Записывает в OutDataChunk.MessageId значение MessageId
1427 Записывает в OutDataChunk.MessageSize значение Segmenter->GetMessageSize()
1428 Записывает в OutDataChunk.MessageFlags значение Segmenter->GetMessageFlags()
1429 Записывает в OutDataChunk.SegmentNumber значение OutSegmentNumber
1430 Записывает в OutDataChunk.SegmentOffset значение OutSegmentNumber * static_cast<uint64>(Segmenter->GetSegmentPayloadSize())
1431 Записывает в OutDataChunk.TotalSegments значение Segmenter->GetSegmentCount()
1432 Записывает в OutDataChunk.Sequence значение 0
1434 Возвращает true
```

<a id="sym-476937"></a>

## FUdpMessageProcessor::ClampMaxSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1437 · function

```
int32 FUdpMessageProcessor::ClampMaxSegments(int32 MaxSegments,const TSharedPtr<FUdpMessageSegmenter> & Segmenter,const FNodeInfo & NodeInfo) const
```

AST · строки 1437–1463

```
1439 Объявляет — const int32 SegmentOffloadPayloadSize = SocketSender->GetSegmentOffloadSize();
1440 Если (SegmentOffloadPayloadSize > 0 && NodeInfo.MaxSegmentSize >= SegmentOffloadPayloadSize && Segmenter->GetTotalSegmentSize() == SegmentOffloadPayloadSize)
1445   Объявляет — const int32 SenderMaxSubmitSize = UINT16_MAX;
1446   Объявляет — const int32 SenderMaxSubmitSegments = SenderMaxSubmitSize / SegmentOffloadPayloadSize;
1447   Записывает в MaxSegments значение FMath::Min(MaxSegments, SenderMaxSubmitSegments)
1450   Объявляет — const int32 SenderMaxGeneratedSegments = 64;
1451   Записывает в MaxSegments значение FMath::Min(MaxSegments, SenderMaxGeneratedSegments)
1453   Объявляет — const int32 CvarMaxGeneratedSegments = CVarUdpMessagingMaxOffloadSegments.GetValueOnAnyThread();
1454   Записывает в MaxSegments значение FMath::Clamp(MaxSegments, 1, CvarMaxGeneratedSegments)
1456 Иначе
1459   Записывает в MaxSegments значение 1
1462 Возвращает MaxSegments
```

<a id="sym-476938"></a>

## FUdpMessageProcessor::SendNextSegmentsForMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1465 · function

```
FSentSegmentInfo FUdpMessageProcessor::SendNextSegmentsForMessageId(FNodeInfo & NodeInfo,FUdpMessageSegment::FHeader & Header,int32 MessageId,int32 MaxSegments)
```

AST с фрагментами · строки 1465–1613

```
1472 Объявляет — TSharedPtr<FUdpMessageSegmenter>* FoundSegmenter = GetSegmenter(NodeInfo, MessageId);
1473 Если (!FoundSegmenter)
1476   Возвращает FSentSegmentInfo(MessageId)
1479 Объявляет — TSharedPtr<FUdpMessageSegmenter>& Segmenter = *FoundSegmenter;
1481 Объявляет — FSentSegmentInfo SentInfo(MessageId);
1482 Объявляет — TArray<FSentData, TInlineAllocator<64>> SentDatas;
1483 Если (Segmenter->IsInitialized() && !Segmenter->IsSendingComplete())
1485   Если (Header.ProtocolVersion != Segmenter->GetProtocolVersion())
1487     Вызывает UE_LOGF(LogUdpMessaging, Error, "FUdpMessageProcessor::SendNextSegmentsForMessageId: Node %ls initially asked for protocol version %d but changed to %d. Cannot deliver message %d", *NodeInfo.Endpoint.ToString(), Segmenter->GetProtocolVersion(), Header.ProtocolVersion, MessageId)
1490     Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
1497     Вызывает NodeInfo.Segmenters.Remove(MessageId)
1498     Возвращает FSentSegmentInfo(MessageId)
1501   Объявляет — const bool bIsReliable = EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Reliable);
1503   Записывает в MaxSegments значение ClampMaxSegments(MaxSegments, Segmenter, NodeInfo)
1505   Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
1506   Вызывает Writer->Reserve(NodeInfo.MaxSegmentSize * MaxSegments)
1508   Объявляет — FUdpMessageSegment::FDataChunk DataChunk;
1510   Цикл — for (int32 SendIdx = 0; SendIdx < MaxSegments; ++SendIdx)
1512     Если (Segmenter->IsSendingComplete())
1514       Выходит из ближайшего цикла или switch — break;
1517     Если (!FillDataChunk(DataChunk, NodeInfo, Segmenter, MessageId))
1519       Вызывает UE_LOGF(LogUdpMessaging, Error, "FUdpMessageProcessor::SendNextSegmentsForMessageId: FillDataChunk failed")
1521       Выходит из ближайшего цикла или switch — break;
1524     Объявляет — const int64 WriteStartPos = Writer->Tell();
1525     Операция — *Writer << Header
1526     Вызывает DataChunk.Serialize(*Writer, Header.ProtocolVersion)
1527     Объявляет — const int64 WriteEndPos = Writer->Tell();
1528     Объявляет — const int64 BytesWritten = WriteEndPos - WriteStartPos;
1530     Вызывает UE_LOG(LogUdpMessaging, VeryVerbose, TEXT("FUdpMessageProcessor::UpdateSegmenters: Sending msg %d as segment %d/%d of %" INT64_FMT " bytes to %s"), MessageId, DataChunk.SegmentNumber + 1, DataChunk.TotalSegments, Segmenter->GetMessageSize(), *NodeInfo.NodeId.ToString())
1538     Вызывает Segmenter->MarkAsSent(DataChunk.SegmentNumber)
1540     Вызывает SentDatas.Emplace( MessageId, DataChunk.SegmentNumber, ++NodeInfo.SequenceId, bIsReliable, FUdpMessagingTime::Now() )
1549   Объявляет — const bool bAllowSegmentation_true = true;
1550   Если (SocketSender->Send(Writer, NodeInfo.Endpoint, bAllowSegmentation_true))
1552     Записывает в SentInfo.SequenceNumber значение NodeInfo.SequenceId
1553     Записывает в SentInfo.BytesSent значение Writer->Tell()
1554     Записывает в SentInfo.SegmentsSent значение SentDatas.Num()
1555     Записывает в SentInfo.bIsReliable значение bIsReliable
1556     Записывает в SentInfo.bRequiresRequeue значение !Segmenter->IsSendingComplete() || SentInfo.bIsReliable
1557     Записывает в SentInfo.bFullySent значение Segmenter->IsSendingComplete()
1558     Записывает в SentInfo.bIsTraced значение EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Traced)
1560     Обновляет NodeInfo.Statistics.PacketsSent операцией += с SentDatas.Num()
1562     Перебор — for (FSentData& SentData : SentDatas)
1564       Вызывает NodeInfo.AddInflight(SentData)
1567     Вызывает SendSegmenterStatsToListeners(MessageId, NodeInfo.NodeId, Segmenter)
1569     Если (Segmenter->IsSendingComplete() && !bIsReliable)
1572       Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), LocalNodeTraceId, NodeInfo.NodeTraceId, MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Complete )
1579       Вызывает UE_LOGF(LogUdpMessaging, VeryVerbose, "FUdpMessageProcessor::UpdateSegmenters: Finished with message segmenter for %ls", *NodeInfo.NodeId.ToString())
1580       Вызывает NodeInfo.Segmenters.Remove(MessageId)
1583   Иначе
1585     Перебор — for (const FSentData& SentData : SentDatas)
1588       Вызывает NodeInfo.RemoveInflight(SentData)
1589       Вызывает Segmenter->MarkForRetransmission(SentData.SegmentNumber)
1592     Записывает в SentInfo.bSendSocketError значение true
1593     Записывает в SentInfo.SegmentsSent значение 0
1594     Возвращает MoveTemp(SentInfo)
1597 Иначе
1599   Объявляет — const bool bIsReady = Segmenter->IsInitialized();
1600   Если (bIsReady)
1602     Записывает в SentInfo.bIsTraced значение EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Traced)
1603     Записывает в SentInfo.bIsReliable значение EnumHasAnyFlags(Segmenter->GetMessageFlags(), EMessageFlags::Reliable)
1604     Записывает в SentInfo.bFullySent значение Segmenter->IsSendingComplete()
1606   Записывает в SentInfo.bRequiresRequeue значение true
1607   Записывает в SentInfo.bIsReady значение bIsReady
1610 Обновляет NodeInfo.Statistics.TotalBytesSent операцией += с SentInfo.BytesSent
1611 Записывает в NodeInfo.Statistics.IPv4AsString значение NodeInfo.Endpoint.ToString()
1612 Возвращает MoveTemp(SentInfo)
```

<a id="sym-476939"></a>

## FUdpMessageProcessor::DrainQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1615 · function

```
TOptional<FSentSegmentInfoArray> FUdpMessageProcessor::DrainQueue(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,int64 DrainCount,const bool bDrainOverflow)
```

AST · строки 1615–1657

```
1617 Объявляет — FUdpMessageSegment::FHeader Header { NodeInfo.ProtocolVersion, // Header.ProtocolVersion - Send data segment using the node protocol version NodeInfo.NodeId, // Header.RecipientNodeId LocalNodeId, // Header.SenderNodeId EUdpMessageSegments::Data // Header.SegmentType };
1625 Объявляет — FSentSegmentInfoArray ProcessedMessages;
1627 Если (bDrainOverflow)
1630   Цикл с условием — while (DrainCount > 0 && NodeInfo.CanSendSegments() && !NodeInfo.OverflowForPendingAck.IsEmpty())
1632     Объявляет — const int32 MessageId = NodeInfo.OverflowForPendingAck.Pop();
1633     Объявляет — FSentSegmentInfo Info = SendNextSegmentsForMessageId(NodeInfo, Header, MessageId, DrainCount);
1634     Если (Info.bSendSocketError)
1636       Возвращает {}
1638     Вызывает ProcessedMessages.Emplace(MoveTemp(Info))
1639     Обновляет DrainCount операцией -= с FMath::Max(1u, Info.SegmentsSent)
1644 Цикл с условием — while (DrainCount > 0 && NodeInfo.CanSendSegments() && !WorkQueue.IsEmpty())
1646   Объявляет — const int32 MessageId = WorkQueue.PopFrontValue();
1647   Объявляет — FSentSegmentInfo Info = SendNextSegmentsForMessageId(NodeInfo, Header, MessageId, DrainCount);
1648   Если (Info.bSendSocketError)
1650     Возвращает {}
1652   Вызывает ProcessedMessages.Emplace(MoveTemp(Info))
1653   Обновляет DrainCount операцией -= с FMath::Max(1u, Info.SegmentsSent)
1656 Возвращает ProcessedMessages
```

<a id="sym-476940"></a>

## FUdpMessageProcessor::RequeueWork

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1659 · function

```
int32 FUdpMessageProcessor::RequeueWork(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,const FSentSegmentInfoArray & ProcessedMessages)
```

AST · строки 1659–1676

```
1661 Объявляет — int32 BytesSent = 0;
1662 Перебор — for (const FSentSegmentInfo& Info : ProcessedMessages)
1664   Если (Info.bRequiresRequeue && Info.bFullySent)
1666     Вызывает NodeInfo.OverflowForPendingAck.Add(Info.MessageId)
1668   Иначе
1668     Если (Info.bRequiresRequeue)
1670       Вызывает WorkQueue.Add(Info.MessageId)
1673   Обновляет BytesSent операцией += с Info.BytesSent
1675 Возвращает BytesSent
```

<a id="sym-476941"></a>

## FUdpMessageProcessor::ProcessQueue

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1678 · function

```
bool FUdpMessageProcessor::ProcessQueue(FNodeInfo & NodeInfo,FNodeInfo::FWorkQueue & WorkQueue,int64 DrainLimit,int32 & BytesSent,bool bShouldDrainOverflowQueue)
```

AST · строки 1678–1699

```
1680 Объявляет — int64 SendCapacity = NodeInfo.SendCapacity();
1681 Объявляет — int64 MaxSend = SendCapacity - DrainLimit;
1683 Цикл с условием — while (!WorkQueue.IsEmpty() && NodeInfo.CanSendSegments() && SendCapacity > DrainLimit)
1685   Если (TOptional<FSentSegmentInfoArray> ProcessedMessages = DrainQueue(NodeInfo, WorkQueue, MaxSend, bShouldDrainOverflowQueue))
1687     Записывает в bShouldDrainOverflowQueue значение false
1688     Обновляет BytesSent операцией += с RequeueWork(NodeInfo, WorkQueue, *ProcessedMessages)
1689     Записывает в SendCapacity значение NodeInfo.SendCapacity()
1690     Записывает в MaxSend значение SendCapacity - DrainLimit
1692   Иначе
1695     Возвращает false
1698 Возвращает true
```

<a id="sym-476942"></a>

## FUdpMessageProcessor::UpdateSegmenters

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1701 · function

```
int32 FUdpMessageProcessor::UpdateSegmenters(FNodeInfo & NodeInfo)
```

AST · строки 1701–1749

```
1703 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_UpdateSegmenters)
1705 Объявляет — const float ReliableQueuePriority = GetDefault<UUdpMessagingSettings>()->ReliableQueuePriority / 100.f;
1707 Объявляет — int32 BytesSent = 0;
1708 Объявляет — int64 SendCapacity = NodeInfo.SendCapacity();
1709 Объявляет — const int64 SendRoomForUnreliables = (1 - ReliableQueuePriority) * SendCapacity;
1710 Объявляет — int64 MaxSendForReliables = SendCapacity - SendRoomForUnreliables;
1715 Если (!ProcessQueue(NodeInfo, NodeInfo.ReliableWorkQueue, SendRoomForUnreliables, BytesSent, true))
1718   Возвращает -1
1721 Если (!ProcessQueue(NodeInfo, NodeInfo.UnreliableWorkQueue, 0, BytesSent))
1724   Возвращает -1
1727 Если (NodeInfo.SendCapacity() > 0)
1731   Если (!ProcessQueue(NodeInfo, NodeInfo.ReliableWorkQueue, 0, BytesSent))
1734     Возвращает -1
1740 Объявляет — const uint32 LostSegmentCount = NodeInfo.ExpireSegments(FUdpMessagingTime::Now());
1741 Вызывает NodeInfo.ComputeWindowSize(0, LostSegmentCount)
1743 Вызывает NodeInfo.ExpireRecentDeliveries()
1745 Записывает в NodeInfo.Statistics.PacketsInFlight значение NodeInfo.InflightSegments.Num()
1746 Записывает в NodeInfo.Statistics.BytesInflight значение NodeInfo.InflightSegments.Num() * NodeInfo.MaxSegmentSize
1748 Возвращает BytesSent
```

<a id="sym-476943"></a>

## FUdpMessageProcessor::UpdateReassemblers

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1753 · function

```
bool FUdpMessageProcessor::UpdateReassemblers(FNodeInfo & NodeInfo)
```

AST · строки 1753–1862

```
1755 Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_UpdateReassemblers)
1757 Объявляет — FUdpMessageSegment::FHeader Header { FMath::Max(NodeInfo.ProtocolVersion, (uint8)11), // Header.ProtocolVersion, AcknowledgeSegments are version 11 and onward segment NodeInfo.NodeId, // Header.RecipientNodeId LocalNodeId, // Header.SenderNodeId EUdpMessageSegments::AcknowledgeSegments // Header.SegmentType };
1765 Объявляет — const uint16 MaxAckSegmentPayload = NodeInfo.MaxSegmentSize - FUdpMessageSegment::FHeader::SerializedBytes - FUdpMessageSegment::FAcknowledgeSegmentsChunk::FixedSerializedBytes;
1769 Объявляет — const int32 MaxAckNum = (MaxAckSegmentPayload / sizeof(uint32));
1770 Если (!ensure(MaxAckNum > 0))
1772   Возвращает true
1775 Объявляет — const FUdpMessagingTime StaleLastSegmentTime = FUdpMessagingTime::Now() - StaleReassemblyInterval;
1777 Цикл — for (TMap<int32, TSharedPtr<FUdpReassembledMessage, ESPMode::ThreadSafe>>::TIterator It(NodeInfo.ReassembledMessages); It; ++It)
1779   Объявляет — const int32 MessageId = It.Key();
1780   Объявляет — TSharedPtr<FUdpReassembledMessage, ESPMode::ThreadSafe>& ReassembledMessagePtr = It.Value();
1782   Объявляет — FUdpReassembledMessage* ReassembledMessage = It.Value().Get();
1784   Если (ReassembledMessage->IsDelivered())
1787     Вызывает It.RemoveCurrent()
1788     Вызывает NodeInfo.RecentlyDeliveredMessages.Add(MessageId)
1789     Вызывает NodeInfo.DeliveryExpiry.Emplace(FUdpMessagingTime::Now(), MessageId)
1790     Переходит к следующей итерации — continue;
1792   Иначе
1792     Если (ReassembledMessage->IsPendingDelivery())
1795       Переходит к следующей итерации — continue;
1798   Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_UpdateReassemblers_Message)
1800   Объявляет — const FUdpMessagingTime MaxAckDelay = FUdpMessagingTime::Now() - FTimespan::FromMilliseconds(5);
1801   Объявляет — const bool bShouldAck = (ReassembledMessage->GetLastAckTime() < MaxAckDelay) || (ReassembledMessage->NumPendingAcknowledgements() >= MaxAckNum);
1803   Объявляет — int BytesSent = 0;
1804   Цикл с условием — while (bShouldAck && ReassembledMessage->NumPendingAcknowledgements() > 0)
1806     Вызывает SCOPED_MESSAGING_TRACE(FUdpMessageProcessor_UpdateReassemblers_Acks)
1807     Объявляет — TArray<uint32> PendingAcknowledgments = ReassembledMessage->TakePendingAcknowledgments(MaxAckNum, FUdpMessagingTime::Now());
1808     Объявляет — const int32 AckCount = PendingAcknowledgments.Num();
1810     Объявляет — FUdpMessageSegment::FAcknowledgeSegmentsChunk AcknowledgeChunk(MessageId, MoveTemp(PendingAcknowledgments)/*Segments*/);
1811     Объявляет — TSharedRef<FArrayWriter, ESPMode::ThreadSafe> Writer = MakeShared<FArrayWriter, ESPMode::ThreadSafe>();
1813     Операция — *Writer << Header
1814     Вызывает AcknowledgeChunk.Serialize(*Writer, Header.ProtocolVersion)
1816     Обновляет BytesSent операцией += с Writer->Num()
1818     Вызывает UE_LOGF(LogUdpMessaging, VeryVerbose, "FUdpMessageProcessor::UpdateReassemblers: Sending EUdpMessageSegments::AcknowledgeSegments for %d segments for message %d from %ls", AckCount, MessageId, *ReassembledMessage->Describe())
1821     Объявляет — const bool bAllowSegmentation_false = false;
1822     Объявляет — const bool bHighPriority_true = true;
1823     Если (!SocketSender->Send(Writer, NodeInfo.Endpoint, bAllowSegmentation_false, bHighPriority_true))
1825       Вызывает UE_LOGF(LogUdpMessaging, Error, "FUdpMessageProcessor::UpdateReassemblers: error sending EUdpMessageSegments::AcknowledgeSegments from %ls", *NodeInfo.NodeId.ToString())
1826       Возвращает false
1831   Если (ReassembledMessage->IsComplete() && !(ReassembledMessage->IsPendingDelivery() || ReassembledMessage->IsDelivered()))
1833     Вызывает TryDeliverMessage(ReassembledMessagePtr, NodeInfo)
1837   Если (ReassembledMessage->GetLastSegmentTime() <= StaleLastSegmentTime && (!EnumHasAnyFlags(ReassembledMessage->GetFlags(), EMessageFlags::Reliable)))
1840     Если (!ReassembledMessage->IsDelivered() && !ReassembledMessage->IsPendingDelivery())
1842       Объявляет — const int ReceivedSegments = ReassembledMessage->GetTotalSegmentsCount() - ReassembledMessage->GetPendingSegmentsCount();
1843       Вызывает UE_LOGF(LogUdpMessaging, Warning, "FUdpMessageProcessor::UpdateReassemblers Discarding %d/%d of stale message segments from %ls", ReceivedSegments, ReassembledMessage->GetTotalSegmentsCount(), *ReassembledMessage->Describe())
1847     Если (!ReassembledMessage->IsPendingDelivery())
1849       Вызывает TRACE_UDPMESSAGING_MESSAGE_LIFECYCLE( FPlatformTime::Cycles64(), ReassembledMessagePtr->GetTraceMetadata().SenderShortId, ReassembledMessagePtr->GetTraceMetadata().RecipientShortId, ReassembledMessagePtr->GetTraceMetadata().MessageId, UE::UdpMessaging::Trace::EUdpMessageLifecycleEvent::Discarded )
1856       Вызывает PendingTypeLookup.Remove(ReassembledMessagePtr)
1857       Вызывает It.RemoveCurrent()
1861 Возвращает true
```

<a id="sym-476944"></a>

## FUdpMessageProcessor::UpdateNodesPerVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.cpp, строка 1865 · function

```
void FUdpMessageProcessor::UpdateNodesPerVersion()
```

AST · строки 1865–1873

```
1867 Объявляет — FScopeLock NodeVersionLock(&NodeVersionCS);
1868 Вызывает NodeVersions.Empty()
1869 Перебор — for (auto& NodePair : KnownNodes)
1871   Вызывает NodeVersions.Add(NodePair.Key, NodePair.Value.ProtocolVersion)
```

<a id="sym-476945"></a>

## FSentSegmentInfo::FSentSegmentInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 89 · prototype

```
FSentSegmentInfo::FSentSegmentInfo()
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-476946"></a>

## FSentSegmentInfo::FSentSegmentInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 90 · function

```
FSentSegmentInfo::FSentSegmentInfo(int32 InMessageId)
```

AST · строки 90–93

```
91 Инициализирует — : MessageId(InMessageId)
92 Пустое тело функции.
```

<a id="sym-476947"></a>

## FSentSegmentInfo::WasSent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 107 · function

```
bool FSentSegmentInfo::WasSent() const
```

Результат определяет оператор > для левого операнда BytesSent и правого операнда 0.

AST · строки 107–110

```
109 Возвращает BytesSent > 0
```

<a id="sym-476948"></a>

## UE::Private::MessageProcessor::OnSegmenterUpdated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 120 · prototype

```
FOnOutboundTransferDataUpdated & UE::Private::MessageProcessor::OnSegmenterUpdated()
```

[Разбор связанной реализации](symbols-0477.md#sym-476878)

Комментарий исходника

```
Global delegate for handling segmenter (aka sent data) updates.
```

<a id="sym-476949"></a>

## UE::Private::MessageProcessor::OnReassemblerUpdated

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 125 · prototype

```
FOnInboundTransferDataUpdated & UE::Private::MessageProcessor::OnReassemblerUpdated()
```

[Разбор связанной реализации](symbols-0477.md#sym-476879)

Комментарий исходника

```
Global delegate for handling reassembler (aka received data) updates.
```

<a id="sym-476950"></a>

## FUdpMessageProcessor::FNodeInfo::FNodeInfo

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 228 · prototype

```
FUdpMessageProcessor::FNodeInfo::FNodeInfo()
```

[Разбор связанной реализации](symbols-0477.md#sym-476880)

Комментарий исходника

```
Default constructor.
```

<a id="sym-476951"></a>

## FUdpMessageProcessor::FNodeInfo::Remap

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 233 · function

```
uint64 FUdpMessageProcessor::FNodeInfo::Remap(uint32 MessageId,uint32 SegmentId)
```

AST · строки 233–246

```
238 Если (MessageId >= SegmentId)
240   Возвращает (uint64)MessageId * MessageId + MessageId + SegmentId
242 Иначе
244   Возвращает (uint64)SegmentId * SegmentId + MessageId
```

<a id="sym-476952"></a>

## FUdpMessageProcessor::FNodeInfo::MarkAcksOnSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 251 · function

```
TSharedPtr<FUdpMessageSegmenter> FUdpMessageProcessor::FNodeInfo::MarkAcksOnSegmenter(int32 MessageId,const TArray<uint32> & Segments,const FUdpMessagingTime InCurrentTime)
```

AST · строки 251–268

```
253 Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = Segmenters.FindRef(MessageId);
254 Если (Segmenter.IsValid())
256   Вызывает Segmenter->MarkAsAcknowledged(Segments)
257   Если (Segmenter->IsSendingComplete() && Segmenter->AreAcknowledgementsComplete())
259     Вызывает UE_LOGF(LogUdpMessaging, Verbose, "Segmenter for %ls is now complete. Removing", *NodeId.ToString())
260     Вызывает Segmenters.Remove(MessageId)
263 Иначе
265   Вызывает UE_LOGF(LogUdpMessaging, Verbose, "No such segmenter for message %d", MessageId)
267 Возвращает Segmenter
```

<a id="sym-476953"></a>

## FUdpMessageProcessor::FNodeInfo::RemoveInflightIf

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 274 · function

```
void FUdpMessageProcessor::FNodeInfo::RemoveInflightIf(PredFunc && Pred)
```

AST · строки 274–283

```
276 Цикл — for (TMap<uint64, FSentData>::TIterator ItRemove = InflightSegments.CreateIterator(); ItRemove; ++ItRemove)
278   Если (Pred(ItRemove.Value()))
280     Вызывает ItRemove.RemoveCurrent()
```

<a id="sym-476954"></a>

## FUdpMessageProcessor::FNodeInfo::CalculateNewRTT

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 288 · function

```
void FUdpMessageProcessor::FNodeInfo::CalculateNewRTT(const FTimespan & NewSpan)
```

AST · строки 288–320

```
290 Объявляет — constexpr double ClockGranularity = 0.005;
293 Объявляет — const double RTT = NewSpan.GetTotalSeconds();
295 Если (SmoothedRTT > 0)
298   Объявляет — const double VarianceWeight = 1 / 4.0;
299   Записывает в RTTVariance значение (1 - VarianceWeight) * RTTVariance + VarianceWeight * FMath::Abs(RTT - SmoothedRTT)
302   Объявляет — const double Weight = 1 / 8.0;
303   Записывает в SmoothedRTT значение (1 - Weight) * SmoothedRTT + Weight * RTT
305 Иначе
308   Записывает в SmoothedRTT значение RTT
309   Записывает в RTTVariance значение SmoothedRTT / 2
312 Записывает в Statistics.AverageRTT значение FTimespan::FromSeconds(SmoothedRTT)
315 Записывает в RetransmissionTimeout значение SmoothedRTT + FMath::Max(ClockGranularity, 4 * RTTVariance)
317 Объявляет — static constexpr double MinRTO = 0.020;
318 Объявляет — static constexpr double MaxRTO = 3.000;
319 Записывает в RetransmissionTimeout значение FMath::Clamp(RetransmissionTimeout, MinRTO, MaxRTO)
```

<a id="sym-476955"></a>

## FUdpMessageProcessor::FNodeInfo::ComputeWindowSize

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 326 · function

```
void FUdpMessageProcessor::FNodeInfo::ComputeWindowSize(uint32 NumAcks,uint32 SegmentLoss=0)
```

AST · строки 326–342

```
328 Объявляет — const uint64 MinimumWindowSize = 64;
329 Объявляет — const uint64 MaximumWindowSize = MaxWindowSize;
330 Если (SegmentLoss == 0)
333   Записывает в WindowSize значение FGenericPlatformMath::Min<uint64>(WindowSize+NumAcks, MaximumWindowSize)
335 Иначе
338   Записывает в WindowSize значение FGenericPlatformMath::Max<uint64>(WindowSize/2, MinimumWindowSize)
340 Обновляет Statistics.PacketsAcked операцией += с NumAcks
341 Записывает в Statistics.WindowSize значение WindowSize
```

<a id="sym-476956"></a>

## FUdpMessageProcessor::FNodeInfo::AddInflight

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 345 · function

```
void FUdpMessageProcessor::FNodeInfo::AddInflight(const FSentData & SentData)
```

AST · строки 345–356

```
347 Объявляет — const int32 MessageId = SentData.MessageId;
348 Объявляет — const uint32 SegmentNumber = SentData.SegmentNumber;
350 Объявляет — const uint64 Key = Remap(MessageId, SegmentNumber);
351 Вызывает InflightSegments.Add(Key, SentData)
353 Объявляет — TRingBuffer<FSegmentSendExpiry>& ExpiryQueue = SentData.bIsReliable ? ReliableExpiry : UnreliableExpiry;
354 Вызывает ExpiryQueue.Emplace(FSegmentSendExpiry{ .TimeSent = SentData.TimeSent, .MessageId = MessageId, .SegmentNumber = SegmentNumber })
```

<a id="sym-476957"></a>

## FUdpMessageProcessor::FNodeInfo::RemoveInflight

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 359 · function

```
void FUdpMessageProcessor::FNodeInfo::RemoveInflight(const FSentData & SentData)
```

AST · строки 359–367

```
361 Объявляет — const int32 MessageId = SentData.MessageId;
362 Объявляет — const uint32 SegmentNumber = SentData.SegmentNumber;
364 Объявляет — const uint64 Key = Remap(MessageId, SegmentNumber);
365 Вызывает InflightSegments.Remove(Key)
```

<a id="sym-476958"></a>

## FUdpMessageProcessor::FNodeInfo::RemoveAllInflightFromMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 372 · function

```
uint32 FUdpMessageProcessor::FNodeInfo::RemoveAllInflightFromMessageId(int32 MessageId)
```

AST · строки 372–380

```
374 Объявляет — int32 BeforeRemove = InflightSegments.Num();
375 Вызывает RemoveInflightIf([MessageId](const FSentData& Data) { return Data.MessageId == MessageId; })
379 Возвращает BeforeRemove - InflightSegments.Num()
```

<a id="sym-476959"></a>

## FUdpMessageProcessor::FNodeInfo::RemoveAllInflightFromMessageId::__anon47b23e190202

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 376 · function

```
FUdpMessageProcessor::FNodeInfo::RemoveAllInflightFromMessageId::__anon47b23e190202(const FSentData& Data)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [MessageId]
377 Возвращает Data.MessageId == MessageId
```

<a id="sym-476960"></a>

## FUdpMessageProcessor::FNodeInfo::MarkComplete

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 386 · function

```
void FUdpMessageProcessor::FNodeInfo::MarkComplete(int32 MessageId,const FUdpMessagingTime InCurrentTime)
```

AST · строки 386–391

```
388 Объявляет — const uint32 AckSegments = RemoveAllInflightFromMessageId(MessageId);
389 Объявляет — const uint32 LostSegmentCount = ExpireSegments(InCurrentTime);
390 Вызывает ComputeWindowSize(AckSegments, LostSegmentCount)
```

<a id="sym-476961"></a>

## FUdpMessageProcessor::FNodeInfo::MarkAcks

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 398 · function

```
bool FUdpMessageProcessor::FNodeInfo::MarkAcks(int32 MessageId,const TArray<uint32> & Segments,const FUdpMessagingTime InCurrentTime)
```

AST · строки 398–435

```
400 Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = MarkAcksOnSegmenter(MessageId, Segments, InCurrentTime);
401 Объявляет — FTimespan MaxSpan(0);
402 Объявляет — uint32 Acks = 0;
403 Перебор — for (uint32 SegmentId : Segments)
405   Объявляет — const uint64 Id = Remap(MessageId, SegmentId);
406   Объявляет — FSentData SentData;
407   Если (InflightSegments.RemoveAndCopyValue(Id, SentData))
410     Если (Segmenter && !Segmenter->WasRetransmitted(SegmentId))
412       Записывает в MaxSpan значение FGenericPlatformMath::Max<FTimespan>(InCurrentTime - SentData.TimeSent, MaxSpan)
415     Операция — ++Acks
419 Если (MaxSpan > 0)
421   Вызывает CalculateNewRTT(MaxSpan)
424 Объявляет — const uint32 LostSegmentCount = ExpireSegments(InCurrentTime);
425 Вызывает ComputeWindowSize(Acks, LostSegmentCount)
427 Если (Segmenter)
429   Возвращает Segmenter->IsSendingComplete() && Segmenter->AreAcknowledgementsComplete()
431 Иначе
433   Возвращает false
```

<a id="sym-476962"></a>

## FUdpMessageProcessor::FNodeInfo::MarkSegmenterSegmentLoss

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 440 · function

```
void FUdpMessageProcessor::FNodeInfo::MarkSegmenterSegmentLoss(const FSentData & Data)
```

AST · строки 440–447

```
442 Объявляет — TSharedPtr<FUdpMessageSegmenter> Segmenter = Segmenters.FindRef(Data.MessageId);
443 Если (Segmenter.IsValid())
445   Вызывает Segmenter->MarkForRetransmission(Data.SegmentNumber)
```

<a id="sym-476963"></a>

## FUdpMessageProcessor::FNodeInfo::ExpireSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 454 · function

```
uint32 FUdpMessageProcessor::FNodeInfo::ExpireSegments(const FUdpMessagingTime InCurrentTime)
```

AST · строки 454–501

```
456 Вызывает SCOPED_MESSAGING_TRACE(FNodeInfo_ExpireSegments)
458 Объявляет — auto ExpireUpTo = [this] (TRingBuffer<FSegmentSendExpiry>& ExpiryQueue, FUdpMessagingTime ExpiryTime, bool bMarkLoss) -> uint32 { uint32 SegmentsExpired = 0; while (ExpiryQueue.Num() && ExpiryQueue.First().TimeSent <= ExpiryTime) { const FSegmentSendExpiry Expiry = ExpiryQueue.PopFrontValue(); const uint64 ExpiredKey = Remap(Expiry.MessageId, Expiry.SegmentNumber); const FSentData* ExpiredData = InflightSegments.Find(ExpiredKey); // This may have already been removed for other reasons; that's OK.
					// If the timestamp doesn't match, we retransmitted; ignore this stale expiry. if (!ExpiredData || ExpiredData->TimeSent != Expiry.TimeSent) { continue; } if (bMarkLoss) { MarkSegmenterSegmentLoss(*ExpiredData); } ++SegmentsExpired; InflightSegments.Remove(ExpiredKey); } return SegmentsExpired; };
489 Объявляет — const FTimespan ReliableTimeout = FTimespan::FromSeconds(RetransmissionTimeout);
490 Объявляет — const FUdpMessagingTime ReliableSentExpiryTime = InCurrentTime - ReliableTimeout;
491 Объявляет — const uint32 ReliableSegmentsLost = ExpireUpTo(ReliableExpiry, ReliableSentExpiryTime, true);
494 Объявляет — const FTimespan UnreliableTimeout = ReliableTimeout / 2;
495 Объявляет — const FUdpMessagingTime UnreliableSentExpiryTime = InCurrentTime - UnreliableTimeout;
496 Вызывает ExpireUpTo(UnreliableExpiry, UnreliableSentExpiryTime, false)
498 Обновляет Statistics.TotalBytesLost операцией += с ReliableSegmentsLost * MaxSegmentSize
499 Обновляет Statistics.PacketsLost операцией += с ReliableSegmentsLost
500 Возвращает ReliableSegmentsLost
```

<a id="sym-476964"></a>

## FUdpMessageProcessor::FNodeInfo::ExpireSegments::__anon47b23e190302

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 460 · function

```
uint32 FUdpMessageProcessor::FNodeInfo::ExpireSegments::__anon47b23e190302(TRingBuffer<FSegmentSendExpiry>& ExpiryQueue, FUdpMessagingTime ExpiryTime, bool bMarkLoss)
```

Лямбда AST · строки 460–486

```
458 Захват лямбды — [this]
461 Объявляет — uint32 SegmentsExpired = 0;
462 Цикл с условием — while (ExpiryQueue.Num() && ExpiryQueue.First().TimeSent <= ExpiryTime)
464   Объявляет — const FSegmentSendExpiry Expiry = ExpiryQueue.PopFrontValue();
466   Объявляет — const uint64 ExpiredKey = Remap(Expiry.MessageId, Expiry.SegmentNumber);
467   Объявляет — const FSentData* ExpiredData = InflightSegments.Find(ExpiredKey);
471   Если (!ExpiredData || ExpiredData->TimeSent != Expiry.TimeSent)
473     Переходит к следующей итерации — continue;
476   Если (bMarkLoss)
478     Вызывает MarkSegmenterSegmentLoss(*ExpiredData)
481   Операция — ++SegmentsExpired
482   Вызывает InflightSegments.Remove(ExpiredKey)
485 Возвращает SegmentsExpired
```

<a id="sym-476965"></a>

## FUdpMessageProcessor::FNodeInfo::ExpireRecentDeliveries

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 504 · function

```
void FUdpMessageProcessor::FNodeInfo::ExpireRecentDeliveries()
```

AST · строки 504–513

```
506 Объявляет — const FTimespan RedeliveryGuardband = FTimespan::FromSeconds(10);
507 Объявляет — const FUdpMessagingTime ExpiryTime = FUdpMessagingTime::Now() - RedeliveryGuardband;
508 Цикл с условием — while (DeliveryExpiry.Num() && DeliveryExpiry.First().TimeDelivered <= ExpiryTime)
510   Объявляет — const FMessageDeliverExpiry Expiry = DeliveryExpiry.PopFrontValue();
511   Вызывает RecentlyDeliveredMessages.Remove(Expiry.MessageId)
```

<a id="sym-476966"></a>

## FUdpMessageProcessor::FNodeInfo::HasSegmenterThatCanSend

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 518 · function

```
bool FUdpMessageProcessor::FNodeInfo::HasSegmenterThatCanSend(const FUdpMessagingTime InCurrentTime)
```

AST · строки 518–529

```
520 Операция — using FSegmenterTuple = TTuple<int32,TSharedPtr<FUdpMessageSegmenter>>;
521 Перебор — for (FSegmenterTuple& Segmenter : Segmenters)
523   Если (Segmenter.Value->IsInitialized() && !Segmenter.Value->IsSendingComplete())
525     Возвращает true
528 Возвращает false
```

<a id="sym-476967"></a>

## FUdpMessageProcessor::FNodeInfo::CanSendSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 534 · function

```
bool FUdpMessageProcessor::FNodeInfo::CanSendSegments() const
```

AST · строки 534–537

```
536 Возвращает InflightSegments.Num() < WindowSize
```

<a id="sym-476968"></a>

## FUdpMessageProcessor::FNodeInfo::SendCapacity

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 539 · function

```
int64 FUdpMessageProcessor::FNodeInfo::SendCapacity() const
```

AST · строки 539–542

```
541 Возвращает static_cast<int64>(WindowSize) - static_cast<int64>(InflightSegments.Num())
```

<a id="sym-476969"></a>

## FUdpMessageProcessor::FInboundSegment::FInboundSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 560 · function

```
FUdpMessageProcessor::FInboundSegment::FInboundSegment(const TSharedPtr<FArrayReader> & InData,const FIPv4Endpoint & InSender,FUdpMessagingTime InEnqueueTime)
```

AST · строки 560–570

```
565 Инициализирует — : Data(InData) , Sender(InSender) #if UDPMESSAGINGTRACE_ENABLED , EnqueueTime(InEnqueueTime)
570 Пустое тело функции.
```

<a id="sym-476970"></a>

## FUdpMessageProcessor::FOutboundMessage::FOutboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 590 · function

```
FUdpMessageProcessor::FOutboundMessage::FOutboundMessage(const TSharedRef<FUdpSerializedMessage> & InSerializedMessage,const TArray<FGuid> & InRecipientIds,EMessageFlags InFlags,FUdpMessagingTime InEnqueueTime)
```

AST · строки 590–602

```
596 Инициализирует — : SerializedMessage(InSerializedMessage) , RecipientIds(InRecipientIds) , MessageFlags(InFlags) #if UDPMESSAGINGTRACE_ENABLED , EnqueueTime(InEnqueueTime)
602 Пустое тело функции.
```

<a id="sym-476971"></a>

## FUdpMessageProcessor::FillDataChunk

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 605 · prototype

```
bool FUdpMessageProcessor::FillDataChunk(FUdpMessageSegment::FDataChunk & OutDataChunk,FNodeInfo & NodeInfo,TSharedPtr<FUdpMessageSegmenter> & Segmenter,int32 MessageId)
```

[Разбор связанной реализации](symbols-0477.md#sym-476936)

<a id="sym-476972"></a>

## FUdpMessageProcessor::GetSegmenter

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 608 · prototype

```
TSharedPtr<FUdpMessageSegmenter> * FUdpMessageProcessor::GetSegmenter(FNodeInfo & NodeInfo,int32 MessageId)
```

[Разбор связанной реализации](symbols-0477.md#sym-476935)

Комментарий исходника

```
Returns the specified segmenter if valid, and attempts to initialize it if necessary.
```

<a id="sym-476973"></a>

## FUdpMessageProcessor::ClampMaxSegments

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 610 · prototype

```
int32 FUdpMessageProcessor::ClampMaxSegments(int32 MaxSegments,const TSharedPtr<FUdpMessageSegmenter> & Segmenter,const FNodeInfo & NodeInfo) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476937)

<a id="sym-476974"></a>

## FUdpMessageProcessor::SendNextSegmentsForMessageId

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 613 · prototype

```
FSentSegmentInfo FUdpMessageProcessor::SendNextSegmentsForMessageId(FNodeInfo & NodeInfo,FUdpMessageSegment::FHeader & Header,int32 MessageId,int32 MaxSegments=1)
```

[Разбор связанной реализации](symbols-0477.md#sym-476938)

Комментарий исходника

```
Send one or more segments out for the given message id. Send state is provided by the return value.
```

<a id="sym-476975"></a>

## FUdpMessageProcessor::RemoveDeadNodes

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 616 · prototype

```
void FUdpMessageProcessor::RemoveDeadNodes()
```

[Разбор связанной реализации](symbols-0477.md#sym-476928)

Комментарий исходника

```
Remove any nodes we have not heard from in a while.
```

<a id="sym-476976"></a>

## FUdpMessageProcessor::UpdateNetworkStatistics

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 619 · prototype

```
void FUdpMessageProcessor::UpdateNetworkStatistics()
```

[Разбор связанной реализации](symbols-0477.md#sym-476894)

Комментарий исходника

```
Update network statistics table that callers can use to gather info about running connections.
```

<a id="sym-476977"></a>

## FUdpMessageProcessor::SendSegmenterStatsToListeners

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 622 · prototype

```
void FUdpMessageProcessor::SendSegmenterStatsToListeners(int32 MessageId,FGuid NodeId,const TSharedPtr<FUdpMessageSegmenter> & Segmenter)
```

[Разбор связанной реализации](symbols-0477.md#sym-476893)

Комментарий исходника

```
Send a segmenter stats to listeners
```

<a id="sym-476978"></a>

## FUdpMessageProcessor::FUdpMessageProcessor

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 633 · prototype

```
FUdpMessageProcessor::FUdpMessageProcessor(FSocket & InSocket,const FGuid & InNodeId,const FIPv4Endpoint & InMulticastEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476881)

Комментарий исходника

```
Creates and initializes a new message processor.

@param InSocket The network socket used to transport messages.
@param InNodeId The local node identifier (used to detect the unicast endpoint).
@param InMulticastEndpoint The multicast group endpoint to transport messages to.
```

<a id="sym-476979"></a>

## FUdpMessageProcessor::~FUdpMessageProcessor

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 636 · prototype

```
FUdpMessageProcessor::~FUdpMessageProcessor()
```

[Разбор связанной реализации](symbols-0477.md#sym-476883)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-476980"></a>

## FUdpMessageProcessor::AddStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 642 · prototype

```
void FUdpMessageProcessor::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476886)

Комментарий исходника

```
Add a static endpoint to the processor
@param InEndpoint the endpoint to add
```

<a id="sym-476981"></a>

## FUdpMessageProcessor::RemoveStaticEndpoint

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 648 · prototype

```
void FUdpMessageProcessor::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0477.md#sym-476887)

Комментарий исходника

```
Remove a static endpoint from the processor
@param InEndpoint the endpoint to remove
```

<a id="sym-476982"></a>

## FUdpMessageProcessor::GetRecipientsPerProtocolVersion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 656 · prototype

```
TMap<uint8,TArray<FGuid>> FUdpMessageProcessor::GetRecipientsPerProtocolVersion(const TArray<FGuid> & Recipients)
```

[Разбор связанной реализации](symbols-0477.md#sym-476889)

Комментарий исходника

```
Get a list of Nodes Ids split by supported Protocol version

@param Recipients The list of recipients Ids
@return A map of protocol version -> list of node ids for that protocol
```

<a id="sym-476983"></a>

## FUdpMessageProcessor::EnqueueInboundSegment

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 665 · prototype

```
bool FUdpMessageProcessor::EnqueueInboundSegment(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Sender)
```

[Разбор связанной реализации](symbols-0477.md#sym-476890)

Комментарий исходника

```
Queues up an inbound message segment.

@param Data The segment data.
@param Sender The sender's network endpoint.
@return true if the segment was queued up, false otherwise.
```

<a id="sym-476984"></a>

## FUdpMessageProcessor::EnqueueOutboundMessage

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 674 · prototype

```
bool FUdpMessageProcessor::EnqueueOutboundMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & MessageContext,const TArray<FGuid> & Recipients)
```

[Разбор связанной реализации](symbols-0477.md#sym-476891)

Комментарий исходника

```
Queues up an outbound message.

@param MessageContext The message to serialize and send.
@param Recipients The recipients ids to send to.
@return true if the message was queued up, false otherwise.
```

<a id="sym-476985"></a>

## FUdpMessageProcessor::GetWorkEvent

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 681 · function

```
const TSharedPtr<FEvent,ESPMode::ThreadSafe> & FUdpMessageProcessor::GetWorkEvent() const
```

Границы Ctags · строки 681–684

```
683 Возвращает WorkEvent
```

<a id="sym-476986"></a>

## FUdpMessageProcessor::WaitAsyncTaskCompletion

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 690 · prototype

```
void FUdpMessageProcessor::WaitAsyncTaskCompletion()
```

[Разбор связанной реализации](symbols-0477.md#sym-476899)

Комментарий исходника

```
Waits for all serialization tasks fired by this processor to complete. Expected to be called when the application exit
to prevent serialized (UStruct) object to being use after the UObject system is shutdown.
```

<a id="sym-476987"></a>

## FUdpMessageProcessor::GetStats

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 695 · prototype

```
FMessageTransportStatistics FUdpMessageProcessor::GetStats(FGuid Node) const
```

[Разбор связанной реализации](symbols-0477.md#sym-476892)

Комментарий исходника

```
Get the current running network statistics for the given node.
```

<a id="sym-476988"></a>

## FUdpMessageProcessor::SetShareKnownNodesState

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 697 · function

```
void FUdpMessageProcessor::SetShareKnownNodesState(bool bInShareKnownNodes)
```

Выполняет присваивание bShareKnownNodes из bInShareKnownNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–700

```
699 Записывает в bShareKnownNodes значение bInShareKnownNodes
```

<a id="sym-476989"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE_ThreeParams

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 711 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE_ThreeParams(FOnMessageReassembled,FUdpReassembledMessageSharedPtr,const IMessageAttachmentPtr &,const FGuid &)
```

Границы Ctags · строки 711–715

```
714 Возвращает MessageReassembledDelegate
```

<a id="sym-476990"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE_OneParam

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 723 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE_OneParam(FOnNodeDiscovered,const FGuid &)
```

Границы Ctags · строки 723–727

```
726 Возвращает NodeDiscoveredDelegate
```

<a id="sym-476991"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE_OneParam

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 735 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE_OneParam(FOnNodeLost,const FGuid &)
```

Границы Ctags · строки 735–739

```
738 Возвращает NodeLostDelegate
```

<a id="sym-476992"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 747 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE(FOnError)
```

Границы Ctags · строки 747–751

```
750 Возвращает ErrorDelegate
```

<a id="sym-476993"></a>

## FUdpMessageProcessor::SetEnableMessageDelegates

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 753 · function

```
void FUdpMessageProcessor::SetEnableMessageDelegates(bool bShouldEnable)
```

Выполняет присваивание bEnableMessageDelegates из bShouldEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 753–756

```
755 Записывает в bEnableMessageDelegates значение bShouldEnable
```

<a id="sym-476994"></a>

## FUdpMessageProcessor::DECLARE_TS_MULTICAST_DELEGATE_FourParams

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 763 · function

```
FUdpMessageProcessor::DECLARE_TS_MULTICAST_DELEGATE_FourParams(FOnInboundSegment,const FInboundSegment &,const FGuid &,EUdpMessageSegments,bool)
```

Границы Ctags · строки 763–767

```
766 Возвращает InboundSegmentDelegate
```

<a id="sym-476995"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE_TwoParams

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 775 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE_TwoParams(FOnErrorSendingToEndpoint,const FGuid &,const FIPv4Endpoint &)
```

Границы Ctags · строки 775–779

```
778 Возвращает ErrorSendingToEndpointDelegate
```

<a id="sym-476996"></a>

## FUdpMessageProcessor::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 787 · function

```
FUdpMessageProcessor::DECLARE_DELEGATE_RetVal_TwoParams(bool,FCanAcceptEndpoint,const FGuid &,const FIPv4Endpoint &)
```

Границы Ctags · строки 787–791

```
790 Возвращает CanAcceptEndpointDelegate
```

<a id="sym-476997"></a>

## FUdpMessageProcessor::GetKnownEndpoints

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 793 · prototype

```
TArray<FIPv4Endpoint> FUdpMessageProcessor::GetKnownEndpoints() const
```

[Разбор связанной реализации](symbols-0477.md#sym-476888)

<a id="sym-476998"></a>

## FUdpMessageProcessor::GetSingleThreadInterface

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 799 · prototype

```
FSingleThreadRunnable * FUdpMessageProcessor::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0477.md#sym-476895)

<a id="sym-476999"></a>

## FUdpMessageProcessor::Init

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 800 · prototype

```
bool FUdpMessageProcessor::Init()
```

[Разбор связанной реализации](symbols-0477.md#sym-476896)

<a id="sym-477000"></a>

## FUdpMessageProcessor::Run

Plugins/Messaging/UdpMessaging/Source/UdpMessaging/Private/Transport/UdpMessageProcessor.h, строка 801 · prototype

```
uint32 FUdpMessageProcessor::Run()
```

[Разбор связанной реализации](symbols-0477.md#sym-476897)

