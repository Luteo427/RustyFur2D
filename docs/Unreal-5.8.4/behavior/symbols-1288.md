# Записи 1287001–1288000

[По модулям](README.md) · [Предыдущий том](symbols-1287.md) · [Следующий том](symbols-1289.md)

<a id="sym-1287001"></a>

## ULocalLightComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 64 · prototype

```
void ULocalLightComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321280)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287002"></a>

## ULocalLightComponent::AffectsBounds

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 69 · prototype

```
bool ULocalLightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321279)

Комментарий исходника

```
~ Begin ULightComponent Interface.
```

<a id="sym-1287003"></a>

## ULocalLightComponent::GetLightPosition

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 70 · prototype

```
FVector4 ULocalLightComponent::GetLightPosition() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321281)

<a id="sym-1287004"></a>

## ULocalLightComponent::GetBoundingBox

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 71 · prototype

```
FBox ULocalLightComponent::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321282)

<a id="sym-1287005"></a>

## ULocalLightComponent::GetBoundingSphere

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 72 · prototype

```
FSphere ULocalLightComponent::GetBoundingSphere() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321283)

<a id="sym-1287006"></a>

## ULocalLightComponent::GetLightmassSettings

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 73 · function

```
FLightmassLightSettings ULocalLightComponent::GetLightmassSettings() const
```

AST · строки 73–76

```
75 Возвращает LightmassSettings
```

<a id="sym-1287007"></a>

## ULocalLightComponent::GetLightUnits

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 77 · function

```
ELightUnits ULocalLightComponent::GetLightUnits() const
```

AST · строки 77–77

```
77 Возвращает IntensityUnits
```

<a id="sym-1287008"></a>

## ULocalLightComponent::Serialize

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 80 · prototype

```
void ULocalLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321284)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287009"></a>

## ULocalLightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 82 · prototype

```
bool ULocalLightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321285)

<a id="sym-1287010"></a>

## ULocalLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 83 · prototype

```
void ULocalLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321286)

<a id="sym-1287011"></a>

## ULocalLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 87 · function

```
FLocalLightSceneProxyDesc ULocalLightComponent::BuildSceneProxyDesc(const ULocalLightComponent & InLightComponent)
```

AST · строки 87–92

```
89 Объявляет — FLocalLightSceneProxyDesc ProxyDesc;
90 Вызывает BuildSceneProxyDesc(InLightComponent, ProxyDesc)
91 Возвращает ProxyDesc
```

<a id="sym-1287012"></a>

## ULocalLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 96 · prototype

```
void ULocalLightComponent::BuildSceneProxyDesc(const ULocalLightComponent & InLightComponent,FLocalLightSceneProxyDesc & OutProxyDesc)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321289)

<a id="sym-1287013"></a>

## ULocalLightComponent::PushRadiusToRenderThread

Source/Runtime/Engine/Classes/Components/LocalLightComponent.h, строка 101 · prototype

```
void ULocalLightComponent::PushRadiusToRenderThread()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321287)

Комментарий исходника

```
Pushes the value of radius to the rendering thread.
```

<a id="sym-1287014"></a>

## FMaterialSpriteElement::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 18 · prototype

```
FMaterialSpriteElement::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1287015"></a>

## FMaterialSpriteElement::FMaterialSpriteElement

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 44 · function

```
FMaterialSpriteElement::FMaterialSpriteElement()
```

AST · строки 44–52

```
45 Инициализирует — : Material(NULL) , DistanceToOpacityCurve(NULL) , bSizeIsInScreenSpace(false) , BaseSizeX(32) , BaseSizeY(32) , DistanceToSizeCurve(NULL)
51 Пустое тело функции.
```

<a id="sym-1287016"></a>

## UMaterialBillboardComponent::SetElements

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 71 · prototype

```
void UMaterialBillboardComponent::SetElements(const TArray<FMaterialSpriteElement> & NewElements)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321305)

Комментарий исходника

```
Set all elements of this material billboard component
```

<a id="sym-1287017"></a>

## UMaterialBillboardComponent::AddElement

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 75 · prototype

```
void UMaterialBillboardComponent::AddElement(class UMaterialInterface * Material,class UCurveFloat * DistanceToOpacityCurve,bool bSizeIsInScreenSpace,float BaseSizeX,float BaseSizeY,class UCurveFloat * DistanceToSizeCurve)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321304)

Комментарий исходника

```
Adds an element to the sprite.
```

<a id="sym-1287018"></a>

## UMaterialBillboardComponent::PostLoad

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 85 · prototype

```
void UMaterialBillboardComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321307)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1287019"></a>

## UMaterialBillboardComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 89 · prototype

```
FPrimitiveSceneProxy * UMaterialBillboardComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321301)

Комментарий исходника

```
~ End UObject Interface.

~ Begin UPrimitiveComponent Interface
```

<a id="sym-1287020"></a>

## UMaterialBillboardComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 90 · prototype

```
FBoxSphereBounds UMaterialBillboardComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321302)

<a id="sym-1287021"></a>

## UMaterialBillboardComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 91 · prototype

```
UMaterialInterface * UMaterialBillboardComponent::GetMaterial(int32 Index) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321306)

<a id="sym-1287022"></a>

## UMaterialBillboardComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 92 · prototype

```
void UMaterialBillboardComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321308)

<a id="sym-1287023"></a>

## UMaterialBillboardComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 93 · prototype

```
void UMaterialBillboardComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321309)

<a id="sym-1287024"></a>

## UMaterialBillboardComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 97 · prototype

```
void UMaterialBillboardComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321310)

Комментарий исходника

```
Collect all the PSO precache data used by the material billboard component
```

<a id="sym-1287025"></a>

## UMaterialBillboardComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/MaterialBillboardComponent.h, строка 101 · prototype

```
bool UMaterialBillboardComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321303)

<a id="sym-1287026"></a>

## UMeshComponent::GetMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 34 · prototype

```
TArray<class UMaterialInterface * > UMeshComponent::GetMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321340)

<a id="sym-1287027"></a>

## UMeshComponent::UseNaniteOverrideMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 37 · function

```
bool UMeshComponent::UseNaniteOverrideMaterials() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1287028"></a>

## UMeshComponent::GetNumOverrideMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 40 · prototype

```
int32 UMeshComponent::GetNumOverrideMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321319)

Комментарий исходника

```
Returns override materials count
```

<a id="sym-1287029"></a>

## UMeshComponent::GetOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 52 · prototype

```
class:UMaterialInterface * UMeshComponent::GetOverlayMaterial(bool bGetMaterialSlot=false,int32 SlotIndex=0) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321329)

Комментарий исходника

```
Get the overlay material used by this instance. If GetMaterialSlot is enabled, the relative slot material is returned.
```

<a id="sym-1287030"></a>

## UMeshComponent::SetOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 56 · prototype

```
void UMeshComponent::SetOverlayMaterial(class UMaterialInterface * NewOverlayMaterial,bool bSetMaterialSlot=false,int32 SlotIndex=0)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321330)

Комментарий исходника

```
Change the overlay material used by this instance. If SetMaterialSlot is enabled, the relative slot material is changed.
```

<a id="sym-1287031"></a>

## UMeshComponent::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 60 · prototype

```
float UMeshComponent::GetOverlayMaterialMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321331)

Комментарий исходника

```
Get the overlay material used by this instance
```

<a id="sym-1287032"></a>

## UMeshComponent::SetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 64 · prototype

```
void UMeshComponent::SetOverlayMaterialMaxDrawDistance(float InMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321332)

Комментарий исходника

```
Change the overlay material max draw distance used by this instance
```

<a id="sym-1287033"></a>

## UMeshComponent::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 81 · prototype

```
void UMeshComponent::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<class UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321334)

Комментарий исходника

```
Fill the array with every material slot overlay material use by this instance.

If this component material slot overlay material will be used if not null.
If there is no valid component material slot overlay material, the mesh material slot overlay material will be used if not null.
If there is no valid asset material slot overlay material, a null entry will be set for the material slot overlay material.
```

<a id="sym-1287034"></a>

## UMeshComponent::CleanUpOverrideMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 89 · prototype

```
void UMeshComponent::CleanUpOverrideMaterials()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321321)

Комментарий исходника

```
Make sure the Override array is using only the space it should use.
1. The override array cannot be bigger then the number of mesh material.
2. The override array must not end with a nullptr UMaterialInterface.
```

<a id="sym-1287035"></a>

## UMeshComponent::CleanUpMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 95 · prototype

```
void UMeshComponent::CleanUpMaterialSlotsOverlayMaterial()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321322)

Комментарий исходника

```
Make sure the MaterialSlotsOverlayMaterial is using only the space it should use.
- The data should be only on existing mesh material slot.
```

<a id="sym-1287036"></a>

## UMeshComponent::EmptyOverrideMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 101 · prototype

```
void UMeshComponent::EmptyOverrideMaterials()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321323)

Комментарий исходника

```
This empties all override materials and used by editor when replacing preview mesh
```

<a id="sym-1287037"></a>

## UMeshComponent::HasOverrideMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 106 · prototype

```
bool UMeshComponent::HasOverrideMaterials()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321324)

Комментарий исходника

```
Returns true if there are any override materials set for this component
```

<a id="sym-1287038"></a>

## UMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 109 · prototype

```
void UMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321320)

<a id="sym-1287039"></a>

## UMeshComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 113 · prototype

```
void UMeshComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321325)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287040"></a>

## UMeshComponent::EndPlay

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 114 · prototype

```
void UMeshComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321326)

<a id="sym-1287041"></a>

## UMeshComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 118 · prototype

```
int32 UMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321327)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1287042"></a>

## UMeshComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 119 · prototype

```
UMaterialInterface * UMeshComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321313)

<a id="sym-1287043"></a>

## UMeshComponent::GetMaterialByName

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 120 · prototype

```
UMaterialInterface * UMeshComponent::GetMaterialByName(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321314)

<a id="sym-1287044"></a>

## UMeshComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 121 · prototype

```
void UMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321315)

<a id="sym-1287045"></a>

## UMeshComponent::SetMaterialByName

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 122 · prototype

```
void UMeshComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321316)

<a id="sym-1287046"></a>

## UMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 123 · prototype

```
void UMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321328)

<a id="sym-1287047"></a>

## UMeshComponent::GetMaterialRelevance

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 128 · prototype

```
FMaterialRelevance UMeshComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321317)

Комментарий исходника

```
Accesses the scene relevance information for the materials applied to the mesh. Valid from game thread only.
```

<a id="sym-1287048"></a>

## UMeshComponent::GetMaterialRelevance

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 129 · prototype

```
FMaterialRelevance UMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321318)

<a id="sym-1287049"></a>

## UMeshComponent::SetTextureForceResidentFlag

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 135 · prototype

```
void UMeshComponent::SetTextureForceResidentFlag(bool bForceMiplevelsToBeResident)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321338)

Комментарий исходника

```
Tell the streaming system whether or not all mip levels of all textures used by this component should be loaded and remain loaded.
@param bForceMiplevelsToBeResident		Whether textures should be forced to be resident or not.
```

<a id="sym-1287050"></a>

## UMeshComponent::SetMarkTextureAsEditorStreamingPool

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 142 · prototype

```
void UMeshComponent::SetMarkTextureAsEditorStreamingPool(bool bInMarkAsEditorStreamingPool)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321339)

Комментарий исходника

```
Set the bMarkAsEditorStreamingPool on all textures used by this component.
@param bInMarkAsEditorStreamingPool		Whether textures should only be counted for the Editor pool stats.
```

<a id="sym-1287051"></a>

## UMeshComponent::PrestreamTextures

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 152 · prototype

```
void UMeshComponent::PrestreamTextures(float Seconds,bool bPrioritizeCharacterTextures,int32 CinematicTextureGroups=0)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321335)

Комментарий исходника

```
Tell the streaming system to start loading all textures with all mip-levels.
@param Seconds							Number of seconds to force all mip-levels to be resident
@param bPrioritizeCharacterTextures		Whether character textures should be prioritized for a while by the streaming system
@param CinematicTextureGroups			Bitfield indicating which texture groups that use extra high-resolution mips
```

<a id="sym-1287052"></a>

## UMeshComponent::PrestreamMeshLODs

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 161 · function

```
bool UMeshComponent::PrestreamMeshLODs(float Seconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-1287053"></a>

## UMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 170 · prototype

```
void UMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321336)

Комментарий исходника

```
Register a one-time callback that will be called when criteria met
@param Callback
@param LODIdx		The LOD index expected. Specify -1 for the MinLOD.
@param TimeoutSecs	Timeout in seconds
@param bOnStreamIn	To get notified when the expected LOD is streamed in or out
```

<a id="sym-1287054"></a>

## UMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 178 · prototype

```
void UMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321337)

Комментарий исходника

```
Register a one-time callback that will be called when streaming starts or ends.
@param CallbackStreamingStart	The callback to notify when streaming new LODs in begins. The callback will not always be called if the asset is not streamable, or the asset or component is unloaded.
@param CallbackStreamingDone		The callback to notify when streaming is done. The callback will not be called if the start timeout expired.
@param TimeoutStartSecs			Timeout for streaming to start, in seconds
@param TimeoutDoneSecs			Timeout for streaming to end, in seconds
```

<a id="sym-1287055"></a>

## UMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 181 · function

```
bool UMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-1287056"></a>

## UMeshComponent::GetStreamingTextureInfoInner

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 184 · prototype

```
void UMeshComponent::GetStreamingTextureInfoInner(FStreamingTextureLevelContext & LevelContext,const TArray<FStreamingTextureBuildInfo> * PreBuiltData,float ComponentScaling,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321359)

Комментарий исходника

```
Generate streaming data for all materials.
```

<a id="sym-1287057"></a>

## UMeshComponent::GetWireframeColorForSceneProxy

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 187 · prototype

```
FColor UMeshComponent::GetWireframeColorForSceneProxy() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321360)

Комментарий исходника

```
Returns the wireframe color to use for this component.
```

<a id="sym-1287058"></a>

## UMeshComponent::LogMaterialsAndTextures

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 194 · prototype

```
void UMeshComponent::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321361)

Комментарий исходника

```
Output to the log which materials and textures are used by this component.
@param Indent	Number of tabs to put before the log.
```

<a id="sym-1287059"></a>

## UMeshComponent::GetMeshPaintTexture

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 198 · function

```
UTexture * UMeshComponent::GetMeshPaintTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 198–198

```
198 Возвращает nullptr
```

<a id="sym-1287060"></a>

## UMeshComponent::SetMeshPaintTexture

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 200 · function

```
void UMeshComponent::SetMeshPaintTexture(UTexture * Texture)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1287061"></a>

## UMeshComponent::SetMeshPaintTextureOverride

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 202 · function

```
void UMeshComponent::SetMeshPaintTextureOverride(UTexture * OverrideTexture)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1287062"></a>

## UMeshComponent::GetMeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 204 · function

```
int32 UMeshComponent::GetMeshPaintTextureCoordinateIndex() const
```

AST · строки 204–204

```
204 Возвращает 0
```

<a id="sym-1287063"></a>

## UMeshComponent::SetScalarParameterValueOnMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 210 · prototype

```
void UMeshComponent::SetScalarParameterValueOnMaterials(const FName ParameterName,const float ParameterValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321348)

Комментарий исходника

```
Set all occurrences of Scalar Material Parameters with ParameterName in the set of materials of the SkeletalMesh to ParameterValue
```

<a id="sym-1287064"></a>

## UMeshComponent::SetVectorParameterValueOnMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 214 · prototype

```
void UMeshComponent::SetVectorParameterValueOnMaterials(const FName ParameterName,const FVector ParameterValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321351)

Комментарий исходника

```
Set all occurrences of Vector Material Parameters with ParameterName in the set of materials of the SkeletalMesh to ParameterValue
```

<a id="sym-1287065"></a>

## UMeshComponent::SetColorParameterValueOnMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 218 · prototype

```
void UMeshComponent::SetColorParameterValueOnMaterials(const FName ParameterName,const FLinearColor ParameterValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321352)

Комментарий исходника

```
Set all occurrences of Vector Material Parameters with ParameterName in the set of materials of the SkeletalMesh to ParameterValue
```

<a id="sym-1287066"></a>

## UMeshComponent::GetScalarParameterDefaultValue

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 226 · function

```
float UMeshComponent::GetScalarParameterDefaultValue(const FName ParameterName)
```

AST · строки 226–230

```
228 Объявляет — FMaterialParameterCache* ParameterCache = MaterialParameterCache.Find(ParameterName);
229 Возвращает (ParameterCache ? ParameterCache->ScalarParameterDefaultValue : 0.f)
```

<a id="sym-1287067"></a>

## UMeshComponent::GetComponentMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 233 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & UMeshComponent::GetComponentMaterialSlotsOverlayMaterial() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321333)

Комментарий исходника

```
Retrieve the material slots overly materials assigned to this component
```

<a id="sym-1287068"></a>

## UMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 238 · function

```
void UMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

AST · строки 238–238

```
238 Завершает вызов без значения
```

<a id="sym-1287069"></a>

## UMeshComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 242 · prototype

```
void UMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321356)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1287070"></a>

## UMeshComponent::GetDefaultOverlayMaterial

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 246 · function

```
UMaterialInterface * UMeshComponent::GetDefaultOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 246–246

```
246 Возвращает nullptr
```

<a id="sym-1287071"></a>

## UMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 249 · function

```
float UMeshComponent::GetDefaultOverlayMaterialMaxDrawDistance() const
```

AST · строки 249–249

```
249 Возвращает 0.f
```

<a id="sym-1287072"></a>

## UMeshComponent::CacheMaterialParameterNameIndices

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 252 · prototype

```
void UMeshComponent::CacheMaterialParameterNameIndices()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321357)

Комментарий исходника

```
Retrieves all the (scalar/vector-)parameters from within the used materials on the SkeletalMesh, and stores material index vs parameter names
```

<a id="sym-1287073"></a>

## UMeshComponent::MarkCachedMaterialParameterNameIndicesDirty

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 255 · prototype

```
void UMeshComponent::MarkCachedMaterialParameterNameIndicesDirty()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321355)

Комментарий исходника

```
Mark cache parameters map as dirty, cache will be rebuild once SetScalar/SetVector functions are called
```

<a id="sym-1287074"></a>

## UMeshComponent::SetParameterValueOnMaterials

Source/Runtime/Engine/Classes/Components/MeshComponent.h, строка 270 · prototype

```
void UMeshComponent::SetParameterValueOnMaterials(const FName ParameterName,const TFunction<void (UMaterialInstanceDynamic * DynamicMaterial)> & SetParameterFunction,const TFunction<const TArray<int32> & (const FMaterialParameterCache * ParameterCache)> & GetMaterialIndicesFromCacheFunction)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321341)

<a id="sym-1287075"></a>

## UModelComponent::InitializeModelComponent

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 63 · prototype

```
void UModelComponent::InitializeModelComponent(UModel * InModel,uint16 InComponentIndex,uint32 MaskedSurfaceFlags,const TArray<uint16> & InNodes)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321368)

Комментарий исходника

```
Minimal initialization.
```

<a id="sym-1287076"></a>

## UModelComponent::CommitSurfaces

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 70 · prototype

```
void UModelComponent::CommitSurfaces()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321370)

Комментарий исходника

```
Commit the editor's changes to BSP surfaces.  Reconstructs rendering info based on the new surface data.
The model should not be attached when this is called.
```

<a id="sym-1287077"></a>

## UModelComponent::BuildRenderData

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 75 · prototype

```
void UModelComponent::BuildRenderData()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339289)

Комментарий исходника

```
Rebuild the model's rendering info.
```

<a id="sym-1287078"></a>

## UModelComponent::ShrinkElements

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 80 · prototype

```
void UModelComponent::ShrinkElements()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321371)

Комментарий исходника

```
Free empty elements.
```

<a id="sym-1287079"></a>

## UModelComponent::GetSurfaceLightMapResolution

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 83 · prototype

```
void UModelComponent::GetSurfaceLightMapResolution(int32 SurfaceIndex,int32 QualityScale,int32 & Width,int32 & Height,FMatrix & WorldToMap,TArray<int32> * GatheredNodes=NULL) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339267)

Комментарий исходника

```
Calculate the lightmap resolution to be used by the given surface.
```

<a id="sym-1287080"></a>

## UModelComponent::CopyElementsFrom

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 86 · prototype

```
void UModelComponent::CopyElementsFrom(UModelComponent * OtherModelComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321387)

Комментарий исходника

```
Copy model elements from the other component. This is used when duplicating components for PIE to guarantee correct rendering.
```

<a id="sym-1287081"></a>

## UModelComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 89 · prototype

```
void UModelComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339314)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1287082"></a>

## UModelComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 90 · prototype

```
void UModelComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339315)

<a id="sym-1287083"></a>

## UModelComponent::GetLightMapResolution

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 91 · prototype

```
bool UModelComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339268)

<a id="sym-1287084"></a>

## UModelComponent::GetStaticLightMapResolution

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 92 · prototype

```
int32 UModelComponent::GetStaticLightMapResolution() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339269)

<a id="sym-1287085"></a>

## UModelComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 93 · prototype

```
void UModelComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339270)

<a id="sym-1287086"></a>

## UModelComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 94 · prototype

```
FBoxSphereBounds UModelComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339318)

<a id="sym-1287087"></a>

## UModelComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 95 · prototype

```
FPrimitiveSceneProxy * UModelComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339316)

<a id="sym-1287088"></a>

## UModelComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 96 · prototype

```
bool UModelComponent::ShouldRecreateProxyOnUpdateTransform() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339317)

<a id="sym-1287089"></a>

## UModelComponent::GetStaticLightingInfo

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 98 · prototype

```
void UModelComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339261)

<a id="sym-1287090"></a>

## UModelComponent::AddMapBuildDataGUIDs

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 99 · prototype

```
void UModelComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339262)

<a id="sym-1287091"></a>

## UModelComponent::GetStaticLightingType

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 101 · function

```
ELightMapInteractionType UModelComponent::GetStaticLightingType() const
```

AST · строки 101–101

```
101 Возвращает LMIT_Texture
```

<a id="sym-1287092"></a>

## UModelComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 102 · prototype

```
void UModelComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321382)

<a id="sym-1287093"></a>

## UModelComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 103 · prototype

```
void UModelComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321376)

<a id="sym-1287094"></a>

## UModelComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 104 · function

```
class:UBodySetup * UModelComponent::GetBodySetup()
```

AST · строки 104–104

```
104 Возвращает ModelBodySetup
```

<a id="sym-1287095"></a>

## UModelComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 105 · prototype

```
int32 UModelComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321377)

<a id="sym-1287096"></a>

## UModelComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 106 · prototype

```
UMaterialInterface * UModelComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321378)

<a id="sym-1287097"></a>

## UModelComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 107 · prototype

```
UMaterialInterface * UModelComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321379)

<a id="sym-1287098"></a>

## UModelComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 108 · prototype

```
bool UModelComponent::IsPrecomputedLightingValid() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321380)

<a id="sym-1287099"></a>

## UModelComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 112 · prototype

```
void UModelComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339265)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1287100"></a>

## UModelComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 113 · prototype

```
void UModelComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339266)

<a id="sym-1287101"></a>

## UModelComponent::Serialize

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 117 · prototype

```
void UModelComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321372)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1287102"></a>

## UModelComponent::PostLoad

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 118 · prototype

```
void UModelComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321373)

<a id="sym-1287103"></a>

## UModelComponent::PostEditUndo

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 120 · prototype

```
void UModelComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321374)

<a id="sym-1287104"></a>

## UModelComponent::IsNameStableForNetworking

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 122 · prototype

```
bool UModelComponent::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321375)

<a id="sym-1287105"></a>

## UModelComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 123 · prototype

```
void UModelComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321369)

<a id="sym-1287106"></a>

## UModelComponent::GetPhysicsTriMeshData

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 127 · prototype

```
bool UModelComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321391)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-1287107"></a>

## UModelComponent::GetTriMeshSizeEstimates

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 128 · prototype

```
bool UModelComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321390)

<a id="sym-1287108"></a>

## UModelComponent::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 129 · prototype

```
bool UModelComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321392)

<a id="sym-1287109"></a>

## UModelComponent::WantsNegXTriMesh

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 130 · function

```
bool UModelComponent::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–130

```
130 Возвращает false
```

<a id="sym-1287110"></a>

## UModelComponent::CreateModelBodySetup

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 135 · prototype

```
void UModelComponent::CreateModelBodySetup()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321388)

Комментарий исходника

```
Ensure ModelBodySetup is present and correctly configured.
```

<a id="sym-1287111"></a>

## UModelComponent::SelectAllSurfaces

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 139 · prototype

```
void UModelComponent::SelectAllSurfaces()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321381)

Комментарий исходника

```
Selects all surfaces that are part of this model component.
```

<a id="sym-1287112"></a>

## UModelComponent::InvalidateCollisionData

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 142 · prototype

```
void UModelComponent::InvalidateCollisionData()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321389)

Комментарий исходника

```
Invalidate current collision data
```

<a id="sym-1287113"></a>

## UModelComponent::GenerateElements

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 151 · prototype

```
bool UModelComponent::GenerateElements(bool bBuildRenderData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321386)

Комментарий исходника

```
Generate the Elements array.

@param	bBuildRenderData	If true, build render data after generating the elements.

@return	bool				true if successful, false if not.
```

<a id="sym-1287114"></a>

## UModelComponent::GetModel

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 158 · function

```
UModel * UModelComponent::GetModel() const
```

AST · строки 158–158

```
158 Возвращает Model
```

<a id="sym-1287115"></a>

## UModelComponent::GetElements

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 159 · function

```
const TIndirectArray<FModelElement> & UModelComponent::GetElements() const
```

Границы Ctags · строки 159–159

```
159 Возвращает Elements
```

<a id="sym-1287116"></a>

## UModelComponent::GetElements

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 160 · function

```
TIndirectArray<FModelElement> & UModelComponent::GetElements()
```

Границы Ctags · строки 160–160

```
160 Возвращает Elements
```

<a id="sym-1287117"></a>

## UModelComponent::CreateNewTempElement

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 168 · prototype

```
FModelElement * UModelComponent::CreateNewTempElement(UModelComponent * Component)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339259)

Комментарий исходника

```
Create a new temp FModelElement element for the component, which will be applied
when lighting is all done.

@param Component The UModelComponent to make the temp element in
```

<a id="sym-1287118"></a>

## UModelComponent::ApplyTempElements

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 176 · prototype

```
void UModelComponent::ApplyTempElements(bool bLightingWasSuccessful)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339260)

Комментарий исходника

```
Apply all the elements that we were putting into the TempBSPElements map to
the Elements arrays in all components

@param bLightingWasSuccessful If true, the lighting should be applied, otherwise, the temp lighting should be cleaned up
```

<a id="sym-1287119"></a>

## UModelComponent::SupportsStaticLighting

Source/Runtime/Engine/Classes/Components/ModelComponent.h, строка 189 · function

```
bool UModelComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–192

```
191 Возвращает true
```

<a id="sym-1287120"></a>

## UPawnNoiseEmitterComponent::MakeNoise

Source/Runtime/Engine/Classes/Components/PawnNoiseEmitterComponent.h, строка 44 · prototype

```
void UPawnNoiseEmitterComponent::MakeNoise(AActor * NoiseMaker,float Loudness,const FVector & NoiseLocation)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321469)

Комментарий исходника

```
Cache noises instigated by the owning pawn for AI sensing 
 @param NoiseMaker - is the actual actor which made the noise
 @param Loudness - is the relative loudness of the noise (0.0 to 1.0)
 @param NoiseLocation - is the position of the noise
```

<a id="sym-1287121"></a>

## UPawnNoiseEmitterComponent::GetLastNoiseVolume

Source/Runtime/Engine/Classes/Components/PawnNoiseEmitterComponent.h, строка 46 · prototype

```
float UPawnNoiseEmitterComponent::GetLastNoiseVolume(bool bSourceWithinNoiseEmitter) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321470)

<a id="sym-1287122"></a>

## UPawnNoiseEmitterComponent::GetLastNoiseTime

Source/Runtime/Engine/Classes/Components/PawnNoiseEmitterComponent.h, строка 47 · prototype

```
float UPawnNoiseEmitterComponent::GetLastNoiseTime(bool bSourceWithinNoiseEmitter) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321471)

<a id="sym-1287123"></a>

## UPlanarReflectionComponent::Serialize

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 83 · prototype

```
void UPlanarReflectionComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322073)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287124"></a>

## UPlanarReflectionComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 84 · prototype

```
void UPlanarReflectionComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322080)

<a id="sym-1287125"></a>

## UPlanarReflectionComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 85 · prototype

```
bool UPlanarReflectionComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322081)

<a id="sym-1287126"></a>

## UPlanarReflectionComponent::FinishDestroy

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 86 · prototype

```
void UPlanarReflectionComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322082)

<a id="sym-1287127"></a>

## UPlanarReflectionComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 90 · prototype

```
void UPlanarReflectionComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322074)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287128"></a>

## UPlanarReflectionComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 91 · prototype

```
void UPlanarReflectionComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322075)

<a id="sym-1287129"></a>

## UPlanarReflectionComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 92 · prototype

```
void UPlanarReflectionComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322076)

<a id="sym-1287130"></a>

## UPlanarReflectionComponent::OnRegister

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 93 · prototype

```
void UPlanarReflectionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322072)

<a id="sym-1287131"></a>

## UPlanarReflectionComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 97 · prototype

```
void UPlanarReflectionComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322079)

<a id="sym-1287132"></a>

## UPlanarReflectionComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 100 · prototype

```
void UPlanarReflectionComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322083)

<a id="sym-1287133"></a>

## UPlanarReflectionComponent::GetProjectionWithExtraFOV

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 102 · function

```
void UPlanarReflectionComponent::GetProjectionWithExtraFOV(FMatrix & OutMatrix,const uint32 StereoIndex) const
```

AST · строки 102–106

```
104 Вызывает check(StereoIndex < 2)
105 Записывает в OutMatrix значение ProjectionWithExtraFOV[StereoIndex]
```

<a id="sym-1287134"></a>

## UPlanarReflectionComponent::GetPlanarReflectionId

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 108 · function

```
int32 UPlanarReflectionComponent::GetPlanarReflectionId() const
```

AST · строки 108–111

```
110 Возвращает PlanarReflectionId
```

<a id="sym-1287135"></a>

## UPlanarReflectionComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Classes/Components/PlanarReflectionComponent.h, строка 113 · prototype

```
bool UPlanarReflectionComponent::ShouldComponentAddToScene() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322078)

<a id="sym-1287136"></a>

## UPlaneReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/PlaneReflectionCaptureComponent.h, строка 28 · prototype

```
void UPlaneReflectionCaptureComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321959)

<a id="sym-1287137"></a>

## UPlaneReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Classes/Components/PlaneReflectionCaptureComponent.h, строка 29 · prototype

```
float UPlaneReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321960)

<a id="sym-1287138"></a>

## UPlatformEventsComponent::IsInLaptopMode

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 26 · prototype

```
bool UPlatformEventsComponent::IsInLaptopMode()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321473)

Комментарий исходника

```
Check whether a convertible laptop is laptop mode.

@return true if in laptop mode, false otherwise or if not a convertible laptop.
@see IsInTabletMode, SupportsConvertibleLaptops
```

<a id="sym-1287139"></a>

## UPlatformEventsComponent::IsInTabletMode

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 35 · prototype

```
bool UPlatformEventsComponent::IsInTabletMode()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321474)

Комментарий исходника

```
Check whether a convertible laptop is laptop mode.

@return true if in tablet mode, false otherwise or if not a convertible laptop.
@see IsInLaptopMode, SupportsConvertibleLaptops
```

<a id="sym-1287140"></a>

## UPlatformEventsComponent::SupportsConvertibleLaptops

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 48 · prototype

```
bool UPlatformEventsComponent::SupportsConvertibleLaptops()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321475)

Комментарий исходника

```
Check whether the platform supports convertible laptops.

Note: This does not necessarily mean that the platform is a convertible laptop.
For example, convertible laptops running Windows 7 or older will return false,
and regular laptops running Windows 8 or newer will return true.

@return true for convertible laptop platforms, false otherwise.
@see IsInLaptopMode, IsInTabletMode
```

<a id="sym-1287141"></a>

## UPlatformEventsComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 52 · prototype

```
UPlatformEventsComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FPlatformEventDelegate)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformEventDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1287142"></a>

## UPlatformEventsComponent::OnRegister

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 66 · prototype

```
void UPlatformEventsComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321476)

<a id="sym-1287143"></a>

## UPlatformEventsComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 67 · prototype

```
void UPlatformEventsComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321477)

<a id="sym-1287144"></a>

## UPlatformEventsComponent::HandlePlatformChangedLaptopMode

Source/Runtime/Engine/Classes/Components/PlatformEventsComponent.h, строка 72 · prototype

```
void UPlatformEventsComponent::HandlePlatformChangedLaptopMode(EConvertibleLaptopMode NewMode)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321478)

Комментарий исходника

```
Handles the FCoreDelegates.PlatformChangedLaptopMode delegate.
```

<a id="sym-1287145"></a>

## UPointLightComponent::SetUseInverseSquaredFalloff

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 62 · prototype

```
void UPointLightComponent::SetUseInverseSquaredFalloff(bool bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321483)

<a id="sym-1287146"></a>

## UPointLightComponent::SetLightFalloffExponent

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 65 · prototype

```
void UPointLightComponent::SetLightFalloffExponent(float NewLightFalloffExponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321484)

<a id="sym-1287147"></a>

## UPointLightComponent::SetInverseExposureBlend

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 68 · prototype

```
void UPointLightComponent::SetInverseExposureBlend(float NewInverseExposureBlend)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321485)

<a id="sym-1287148"></a>

## UPointLightComponent::SetSourceRadius

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 71 · prototype

```
void UPointLightComponent::SetSourceRadius(float bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321486)

<a id="sym-1287149"></a>

## UPointLightComponent::SetSoftSourceRadius

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 74 · prototype

```
void UPointLightComponent::SetSoftSourceRadius(float bNewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321487)

<a id="sym-1287150"></a>

## UPointLightComponent::SetSourceLength

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 77 · prototype

```
void UPointLightComponent::SetSourceLength(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321488)

<a id="sym-1287151"></a>

## UPointLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 81 · prototype

```
float UPointLightComponent::ComputeLightBrightness() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321489)

<a id="sym-1287152"></a>

## UPointLightComponent::SetLightBrightness

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 83 · prototype

```
void UPointLightComponent::SetLightBrightness(float InBrightness)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321490)

<a id="sym-1287153"></a>

## UPointLightComponent::GetLightType

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 87 · prototype

```
ELightComponentType UPointLightComponent::GetLightType() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321491)

Комментарий исходника

```
~ Begin ULightComponent Interface.
```

<a id="sym-1287154"></a>

## UPointLightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 88 · prototype

```
float UPointLightComponent::GetUniformPenumbraSize() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321492)

<a id="sym-1287155"></a>

## UPointLightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 89 · prototype

```
FLightSceneProxy * UPointLightComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321481)

<a id="sym-1287156"></a>

## UPointLightComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 90 · prototype

```
void UPointLightComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321482)

<a id="sym-1287157"></a>

## UPointLightComponent::Serialize

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 93 · prototype

```
void UPointLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321493)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287158"></a>

## UPointLightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 95 · prototype

```
bool UPointLightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321494)

<a id="sym-1287159"></a>

## UPointLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 96 · prototype

```
void UPointLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321495)

<a id="sym-1287160"></a>

## UPointLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 100 · function

```
FPointLightSceneProxyDesc UPointLightComponent::BuildSceneProxyDesc(const UPointLightComponent & InLightComponent)
```

AST · строки 100–105

```
102 Объявляет — FPointLightSceneProxyDesc ProxyDesc;
103 Вызывает BuildSceneProxyDesc(InLightComponent, ProxyDesc)
104 Возвращает ProxyDesc
```

<a id="sym-1287161"></a>

## UPointLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/PointLightComponent.h, строка 109 · prototype

```
void UPointLightComponent::BuildSceneProxyDesc(const UPointLightComponent & InLightComponent,FPointLightSceneProxyDesc & OutProxyDesc)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321496)

<a id="sym-1287162"></a>

## UPoseableMeshComponent::GetBoneSpaceTransforms

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 25 · function

```
const TArray<FTransform> & UPoseableMeshComponent::GetBoneSpaceTransforms() const
```

Границы Ctags · строки 25–25

```
25 Возвращает BoneSpaceTransforms
```

<a id="sym-1287163"></a>

## UPoseableMeshComponent::SetBoneTransformByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 34 · prototype

```
void UPoseableMeshComponent::SetBoneTransformByName(FName BoneName,const FTransform & InTransform,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321508)

<a id="sym-1287164"></a>

## UPoseableMeshComponent::SetBoneLocationByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 37 · prototype

```
void UPoseableMeshComponent::SetBoneLocationByName(FName BoneName,FVector InLocation,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321509)

<a id="sym-1287165"></a>

## UPoseableMeshComponent::SetBoneRotationByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 40 · prototype

```
void UPoseableMeshComponent::SetBoneRotationByName(FName BoneName,FRotator InRotation,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321510)

<a id="sym-1287166"></a>

## UPoseableMeshComponent::SetBoneScaleByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 43 · prototype

```
void UPoseableMeshComponent::SetBoneScaleByName(FName BoneName,FVector InScale3D,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321511)

<a id="sym-1287167"></a>

## UPoseableMeshComponent::GetBoneTransformByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 46 · prototype

```
FTransform UPoseableMeshComponent::GetBoneTransformByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321513)

<a id="sym-1287168"></a>

## UPoseableMeshComponent::GetBoneLocationByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 49 · prototype

```
FVector UPoseableMeshComponent::GetBoneLocationByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321514)

<a id="sym-1287169"></a>

## UPoseableMeshComponent::GetBoneRotationByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 52 · prototype

```
FRotator UPoseableMeshComponent::GetBoneRotationByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321515)

<a id="sym-1287170"></a>

## UPoseableMeshComponent::GetBoneScaleByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 55 · prototype

```
FVector UPoseableMeshComponent::GetBoneScaleByName(FName BoneName,EBoneSpaces::Type BoneSpace)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321516)

<a id="sym-1287171"></a>

## UPoseableMeshComponent::ResetBoneTransformByName

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 58 · prototype

```
void UPoseableMeshComponent::ResetBoneTransformByName(FName BoneName)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321517)

<a id="sym-1287172"></a>

## UPoseableMeshComponent::CopyPoseFromSkeletalComponent

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 61 · prototype

```
void UPoseableMeshComponent::CopyPoseFromSkeletalComponent(USkeletalMeshComponent * InComponentToCopy)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321518)

<a id="sym-1287173"></a>

## UPoseableMeshComponent::RefreshBoneTransforms

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 64 · prototype

```
void UPoseableMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=NULL)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321506)

Комментарий исходника

```
~ Begin USkinnedMeshComponent Interface
```

<a id="sym-1287174"></a>

## UPoseableMeshComponent::AllocateTransformData

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 65 · prototype

```
bool UPoseableMeshComponent::AllocateTransformData()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321505)

<a id="sym-1287175"></a>

## UPoseableMeshComponent::ShouldUpdateTransform

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 66 · prototype

```
bool UPoseableMeshComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321519)

<a id="sym-1287176"></a>

## UPoseableMeshComponent::IsRunningParallelEvaluation

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 69 · function

```
bool UPoseableMeshComponent::IsRunningParallelEvaluation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1287177"></a>

## UPoseableMeshComponent::FillComponentSpaceTransforms

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 75 · prototype

```
void UPoseableMeshComponent::FillComponentSpaceTransforms()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321507)

Комментарий исходника

```
Take the BoneSpaceTransforms array (translation vector, rotation quaternion and scale vector) and update the array of component-space bone transformation matrices (SpaceBases).
It will work down hierarchy multiplying the component-space transform of the parent by the relative transform of the child.
This code also applies any per-bone rotators etc. as part of the composition process
```

<a id="sym-1287178"></a>

## UPoseableMeshComponent::MarkRefreshTransformDirty

Source/Runtime/Engine/Classes/Components/PoseableMeshComponent.h, строка 77 · prototype

```
void UPoseableMeshComponent::MarkRefreshTransformDirty()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321520)

<a id="sym-1287179"></a>

## UPostProcessComponent::GetPostProcessBounds

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 61 · prototype

```
TOptional<FBoxSphereBounds> UPostProcessComponent::GetPostProcessBounds() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321525)

<a id="sym-1287180"></a>

## UPostProcessComponent::EncompassesPoint

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 64 · prototype

```
bool UPostProcessComponent::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321532)

Комментарий исходника

```
~ Begin IInterface_PostProcessVolume Interface
```

<a id="sym-1287181"></a>

## UPostProcessComponent::GetProperties

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 65 · function

```
FPostProcessVolumeProperties UPostProcessComponent::GetProperties() const
```

AST · строки 65–79

```
67 Объявляет — TOptional<FBoxSphereBounds> PPBounds = GetPostProcessBounds();
69 Объявляет — FPostProcessVolumeProperties Ret;
70 Записывает в Ret.bIsEnabled значение bEnabled != 0 && ShouldRender()
71 Записывает в Ret.bIsUnbound значение bUnbound != 0 || !PPBounds.IsSet()
72 Записывает в Ret.BlendRadius значение BlendRadius
73 Записывает в Ret.BlendWeight значение BlendWeight
74 Записывает в Ret.Priority значение Priority
75 Записывает в Ret.Settings значение &Settings
76 Записывает в Ret.Size значение PPBounds.IsSet() ? PPBounds->GetBox().GetVolume() : DBL_MAX
77 Записывает в Ret.VolumeGuid значение VolumeGuid
78 Возвращает Ret
```

<a id="sym-1287182"></a>

## UPostProcessComponent::GetDebugName

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 81 · function

```
FString UPostProcessComponent::GetDebugName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetName()
```

<a id="sym-1287183"></a>

## UPostProcessComponent::AddOrUpdateBlendable

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 90 · function

```
void UPostProcessComponent::AddOrUpdateBlendable(TScriptInterface<IBlendableInterface> InBlendableObject,float InWeight=1.0f)
```

Передаёт управление Settings.AddBlendable с аргументами InBlendableObject, InWeight. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает Settings.AddBlendable(InBlendableObject, InWeight)
```

<a id="sym-1287184"></a>

## UPostProcessComponent::OnRegister

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 94 · prototype

```
void UPostProcessComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321522)

<a id="sym-1287185"></a>

## UPostProcessComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 95 · prototype

```
void UPostProcessComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321523)

<a id="sym-1287186"></a>

## UPostProcessComponent::Serialize

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 98 · prototype

```
void UPostProcessComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321524)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287187"></a>

## UPostProcessComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/PostProcessComponent.h, строка 99 · prototype

```
void UPostProcessComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321526)

<a id="sym-1287188"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 75 · prototype

```
ENUM_CLASS_FLAGS(ETouchEventFamilies)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1287189"></a>

## FRendererStencilMaskEvaluation::ToStencilMask

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 167 · function

```
EStencilMask FRendererStencilMaskEvaluation::ToStencilMask(const ERendererStencilMask InEnum)
```

AST · строки 167–196

```
169 Выбор ветви — switch (InEnum)
171   Ветка ERendererStencilMask::ERSM_Default
172     Возвращает EStencilMask::SM_Default
173   Ветка ERendererStencilMask::ERSM_255
174     Возвращает EStencilMask::SM_255
175   Ветка ERendererStencilMask::ERSM_1
176     Возвращает EStencilMask::SM_1
177   Ветка ERendererStencilMask::ERSM_2
178     Возвращает EStencilMask::SM_2
179   Ветка ERendererStencilMask::ERSM_4
180     Возвращает EStencilMask::SM_4
181   Ветка ERendererStencilMask::ERSM_8
182     Возвращает EStencilMask::SM_8
183   Ветка ERendererStencilMask::ERSM_16
184     Возвращает EStencilMask::SM_16
185   Ветка ERendererStencilMask::ERSM_32
186     Возвращает EStencilMask::SM_32
187   Ветка ERendererStencilMask::ERSM_64
188     Возвращает EStencilMask::SM_64
189   Ветка ERendererStencilMask::ERSM_128
190     Возвращает EStencilMask::SM_128
191   Ветка default
193     Вызывает check(false)
194     Возвращает EStencilMask::SM_Default
```

<a id="sym-1287190"></a>

## FPredicateOverlapHasSameActor::FPredicateOverlapHasSameActor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 202 · function

```
FPredicateOverlapHasSameActor::FPredicateOverlapHasSameActor(const AActor & Owner)
```

AST · строки 202–205

```
203 Инициализирует — : MyOwnerPtr(&Owner)
204 Пустое тело функции.
```

<a id="sym-1287191"></a>

## FPredicateOverlapHasSameActor::operator () 

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 207 · function

```
bool FPredicateOverlapHasSameActor::operator () (const FOverlapInfo & Info)
```

AST · строки 207–217

```
214 Объявляет — const AActor* HitActor = Info.OverlapInfo.HitObjectHandle.GetCachedActor();
216 Возвращает HitActor && MyOwnerPtr.HasSameIndexAndSerialNumber(HitActor)
```

<a id="sym-1287192"></a>

## FPredicateOverlapHasDifferentActor::FPredicateOverlapHasDifferentActor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 226 · function

```
FPredicateOverlapHasDifferentActor::FPredicateOverlapHasDifferentActor(const AActor & Owner)
```

AST · строки 226–229

```
227 Инициализирует — : MyOwnerPtr(&Owner)
228 Пустое тело функции.
```

<a id="sym-1287193"></a>

## FPredicateOverlapHasDifferentActor::operator () 

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 231 · function

```
bool FPredicateOverlapHasDifferentActor::operator () (const FOverlapInfo & Info)
```

AST · строки 231–241

```
238 Объявляет — const AActor* HitActor = Info.OverlapInfo.HitObjectHandle.GetCachedActor();
240 Возвращает !HitActor || !MyOwnerPtr.HasSameIndexAndSerialNumber(HitActor)
```

<a id="sym-1287194"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 274 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FiveParams(FComponentHitSignature,UPrimitiveComponent,OnComponentHit,UPrimitiveComponent *,HitComponent,AActor *,OtherActor,UPrimitiveComponent *,OtherComp,FVector,NormalImpulse,const FHitResult &,Hit)
```

[Одноимённые определения макроса](macros.md#macro-293)

Комментарий исходника

```
Delegate for notification of blocking collision against a specific component.  
NormalImpulse will be filled in for physics-simulating bodies, but will be zero for swept-component blocking collisions.
```

<a id="sym-1287195"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_SixParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 276 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_SixParams(FComponentBeginOverlapSignature,UPrimitiveComponent,OnComponentBeginOverlap,UPrimitiveComponent *,OverlappedComponent,AActor *,OtherActor,UPrimitiveComponent *,OtherComp,int32,OtherBodyIndex,bool,bFromSweep,const FHitResult &,SweepResult)
```

[Одноимённые определения макроса](macros.md#macro-298)

Комментарий исходника

```
Delegate for notification of start of overlap with a specific component
```

<a id="sym-1287196"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 278 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FComponentEndOverlapSignature,UPrimitiveComponent,OnComponentEndOverlap,UPrimitiveComponent *,OverlappedComponent,AActor *,OtherActor,UPrimitiveComponent *,OtherComp,int32,OtherBodyIndex)
```

[Одноимённые определения макроса](macros.md#macro-294)

Комментарий исходника

```
Delegate for notification of end of overlap with a specific component
```

<a id="sym-1287197"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 280 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentWakeSignature,UPrimitiveComponent,OnComponentWake,UPrimitiveComponent *,WakingComponent,FName,BoneName)
```

[Одноимённые определения макроса](macros.md#macro-300)

Комментарий исходника

```
Delegate for notification when a wake event is fired by physics
```

<a id="sym-1287198"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 282 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentSleepSignature,UPrimitiveComponent,OnComponentSleep,UPrimitiveComponent *,SleepingComponent,FName,BoneName)
```

[Одноимённые определения макроса](macros.md#macro-300)

Комментарий исходника

```
Delegate for notification when a sleep event is fired by physics
```

<a id="sym-1287199"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 284 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FComponentCollisionSettingsChangedSignature,UPrimitiveComponent,OnComponentCollisionSettingsChangedEvent,UPrimitiveComponent *,ChangedComponent)
```

[Одноимённые определения макроса](macros.md#macro-296)

Комментарий исходника

```
Delegate for notification when collision settings change.
```

<a id="sym-1287200"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 286 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentPhysicsStateChanged,UPrimitiveComponent,OnComponentPhysicsStateChanged,UPrimitiveComponent *,ChangedComponent,EComponentPhysicsStateChange,StateChange)
```

[Одноимённые определения макроса](macros.md#macro-300)

Комментарий исходника

```
Delegate for physics state created
```

<a id="sym-1287201"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 288 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FComponentBeginCursorOverSignature,UPrimitiveComponent,OnBeginCursorOver,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1287202"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 289 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FComponentEndCursorOverSignature,UPrimitiveComponent,OnEndCursorOver,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1287203"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 290 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentOnClickedSignature,UPrimitiveComponent,OnClicked,UPrimitiveComponent *,TouchedComponent,FKey,ButtonPressed)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287204"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 291 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentOnReleasedSignature,UPrimitiveComponent,OnReleased,UPrimitiveComponent *,TouchedComponent,FKey,ButtonReleased)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287205"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 292 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FComponentOnTouchBeganSignature,UPrimitiveComponent,OnTouchBegan,const FTouchId,TouchId,APlayerController *,Controller,const FHitResult &,HitResult,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-294)

<a id="sym-1287206"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 293 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FComponentOnTouchEndedSignature,UPrimitiveComponent,OnTouchEnded,const FTouchId,TouchId,APlayerController *,Controller,const FHitResult &,HitResult,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-294)

<a id="sym-1287207"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 294 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FComponentOnTouchEnteredSignature,UPrimitiveComponent,OnTouchEntered,const FTouchId,TouchId,APlayerController *,Controller,const FHitResult &,HitResult,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-294)

<a id="sym-1287208"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 295 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_FourParams(FComponentOnTouchExitedSignature,UPrimitiveComponent,OnTouchExited,const FTouchId,TouchId,APlayerController *,Controller,const FHitResult &,HitResult,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-294)

<a id="sym-1287209"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 296 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentOnInputTouchBeginSignature,UPrimitiveComponent,OnInputTouchBegin,ETouchIndex::Type,FingerIndex,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287210"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 297 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentOnInputTouchEndSignature,UPrimitiveComponent,OnInputTouchEnd,ETouchIndex::Type,FingerIndex,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287211"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 298 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentBeginTouchOverSignature,UPrimitiveComponent,OnInputTouchEnter,ETouchIndex::Type,FingerIndex,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287212"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 299 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FComponentEndTouchOverSignature,UPrimitiveComponent,OnInputTouchLeave,ETouchIndex::Type,FingerIndex,UPrimitiveComponent *,TouchedComponent)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287213"></a>

## UPrimitiveComponent::UPrimitiveComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 316 · prototype

```
UPrimitiveComponent::UPrimitiveComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1322.md#sym-1321553)

Комментарий исходника

```
Default UObject constructor.
```

<a id="sym-1287214"></a>

## UPrimitiveComponent::UPrimitiveComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 317 · prototype

```
UPrimitiveComponent::UPrimitiveComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321551)

<a id="sym-1287215"></a>

## UPrimitiveComponent::~UPrimitiveComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 318 · prototype

```
UPrimitiveComponent::~UPrimitiveComponent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321552)

<a id="sym-1287216"></a>

## UPrimitiveComponent::GetMinDrawDistance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 330 · function

```
float UPrimitiveComponent::GetMinDrawDistance() const
```

AST · строки 330–333

```
332 Возвращает MinDrawDistance
```

<a id="sym-1287217"></a>

## UPrimitiveComponent::GetLightmapType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 363 · prototype

```
ELightmapType UPrimitiveComponent::GetLightmapType() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321556)

<a id="sym-1287218"></a>

## UPrimitiveComponent::SetLightmapType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 364 · prototype

```
void UPrimitiveComponent::SetLightmapType(ELightmapType InLightmapType)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321557)

<a id="sym-1287219"></a>

## UPrimitiveComponent::GetStreamingState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 393 · function

```
FRenderAssetOwnerStreamingState & UPrimitiveComponent::GetStreamingState() const
```

Границы Ctags · строки 393–396

```
395 Возвращает static_cast<FRenderAssetOwnerStreamingState&>(const_cast<UPrimitiveComponent&>(*this))
```

<a id="sym-1287220"></a>

## UPrimitiveComponent::GetGenerateOverlapEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 414 · prototype

```
bool UPrimitiveComponent::GetGenerateOverlapEvents() const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287683)

Комментарий исходника

```
If true, this component will generate overlap events when it is overlapping other components (eg Begin Overlap).
Both components (this and the other) must have this enabled for overlap events to occur.

@see [Overlap Events](https://docs.unrealengine.com/InteractiveExperiences/Physics/Collision/Overview#overlapandgenerateoverlapevents)
@see UpdateOverlaps(), BeginComponentOverlap(), EndComponentOverlap()
```

<a id="sym-1287221"></a>

## UPrimitiveComponent::SetGenerateOverlapEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 418 · prototype

```
void UPrimitiveComponent::SetGenerateOverlapEvents(bool bInGenerateOverlapEvents)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321777)

Комментарий исходника

```
Modifies value returned by GetGenerateOverlapEvents()
```

<a id="sym-1287222"></a>

## UPrimitiveComponent::SetLightingChannels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 421 · prototype

```
void UPrimitiveComponent::SetLightingChannels(bool bChannel0,bool bChannel1,bool bChannel2)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321779)

<a id="sym-1287223"></a>

## UPrimitiveComponent::InvalidateLumenSurfaceCache

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 425 · prototype

```
void UPrimitiveComponent::InvalidateLumenSurfaceCache()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321780)

Комментарий исходника

```
Invalidates Lumen surface cache and forces it to be refreshed. Useful to make material updates more responsive.
```

<a id="sym-1287224"></a>

## UPrimitiveComponent::IsMipStreamingForced

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 533 · function

```
bool UPrimitiveComponent::IsMipStreamingForced() const
```

AST · строки 533–536

```
535 Возвращает bForceMipStreaming
```

<a id="sym-1287225"></a>

## UPrimitiveComponent::IsExcludedFromHLODLevel

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 781 · prototype

```
bool UPrimitiveComponent::IsExcludedFromHLODLevel(EHLODLevelExclusion HLODLevel) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321831)

Комментарий исходника

```
Whether this primitive is excluded from the specified HLOD level
```

<a id="sym-1287226"></a>

## UPrimitiveComponent::SetExcludedFromHLODLevel

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 785 · prototype

```
void UPrimitiveComponent::SetExcludedFromHLODLevel(EHLODLevelExclusion HLODLevel,bool bExcluded)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321832)

Комментарий исходника

```
Exclude this primitive from the specified HLOD level
```

<a id="sym-1287227"></a>

## UPrimitiveComponent::ComputeHLODHash

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 788 · prototype

```
void UPrimitiveComponent::ComputeHLODHash(class FHLODHashBuilder & HashBuilder) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321833)

<a id="sym-1287228"></a>

## UPrimitiveComponent::SetExcludeForSpecificHLODLevels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 794 · prototype

```
void UPrimitiveComponent::SetExcludeForSpecificHLODLevels(const TArray<int32> & InExcludeForSpecificHLODLevels)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321829)

<a id="sym-1287229"></a>

## UPrimitiveComponent::GetExcludeForSpecificHLODLevels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 798 · prototype

```
TArray<int32> UPrimitiveComponent::GetExcludeForSpecificHLODLevels() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321830)

<a id="sym-1287230"></a>

## UPrimitiveComponent::GetRuntimeVirtualTextures

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 935 · function

```
TArray<URuntimeVirtualTexture * > const & UPrimitiveComponent::GetRuntimeVirtualTextures() const
```

Границы Ctags · строки 935–935

```
935 Возвращает RuntimeVirtualTextures
```

<a id="sym-1287231"></a>

## UPrimitiveComponent::GetVirtualTextureRenderPassType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 937 · function

```
ERuntimeVirtualTextureMainPassType UPrimitiveComponent::GetVirtualTextureRenderPassType() const
```

AST · строки 937–937

```
937 Возвращает VirtualTextureRenderPassType
```

<a id="sym-1287232"></a>

## UPrimitiveComponent::GetVirtualTextureMainPassMaxDrawDistance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 939 · function

```
float UPrimitiveComponent::GetVirtualTextureMainPassMaxDrawDistance() const
```

AST · строки 939–939

```
939 Возвращает 0.f
```

<a id="sym-1287233"></a>

## UPrimitiveComponent::GetPrimitiveSceneId

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 942 · function

```
FPrimitiveComponentId UPrimitiveComponent::GetPrimitiveSceneId() const
```

AST · строки 942–942

```
942 Возвращает SceneData.PrimitiveSceneId
```

<a id="sym-1287234"></a>

## UPrimitiveComponent::BeginPlay

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 945 · prototype

```
void UPrimitiveComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321770)

Комментарий исходника

```
Used to detach physics objects before simulation begins. This is needed because at runtime we can't have simulated objects inside the attachment hierarchy
```

<a id="sym-1287235"></a>

## UPrimitiveComponent::AreAllCollideableDescendantsRelative

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 949 · prototype

```
bool UPrimitiveComponent::AreAllCollideableDescendantsRelative(bool bAllowCachedValue=true) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321769)

Комментарий исходника

```
Returns true if all descendant components that we can possibly overlap with use relative location and rotation.
```

<a id="sym-1287236"></a>

## UPrimitiveComponent::GetSceneData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 986 · function

```
FPrimitiveSceneInfoData & UPrimitiveComponent::GetSceneData()
```

Границы Ctags · строки 986–986

```
986 Возвращает SceneData
```

<a id="sym-1287237"></a>

## UPrimitiveComponent::GetAttachmentCounter

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 987 · function

```
FAttachmentCounter * UPrimitiveComponent::GetAttachmentCounter()
```

AST · строки 987–987

```
987 Возвращает &GetSceneData().AttachmentCounter
```

<a id="sym-1287238"></a>

## UPrimitiveComponent::GetRayTracingGroupId

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 989 · prototype

```
int32 UPrimitiveComponent::GetRayTracingGroupId() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321814)

<a id="sym-1287239"></a>

## UPrimitiveComponent::WasRecentlyRendered

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 999 · prototype

```
bool UPrimitiveComponent::WasRecentlyRendered(float Tolerance=0.2f) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321815)

Комментарий исходника

```
Returns true if this component has been rendered "recently", with a tolerance in seconds to define what "recent" means.
e.g.: If a tolerance of 0.1 is used, this function will return true only if the actor was rendered in the last 0.1 seconds of game time.

@param Tolerance  How many seconds ago the actor last render time can be and still count as having been "recently" rendered.
@return Whether this actor was recently rendered.
```

<a id="sym-1287240"></a>

## UPrimitiveComponent::SetLastRenderTime

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1001 · prototype

```
void UPrimitiveComponent::SetLastRenderTime(float InLastRenderTime)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321816)

<a id="sym-1287241"></a>

## UPrimitiveComponent::GetLastRenderTime

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1003 · prototype

```
float UPrimitiveComponent::GetLastRenderTime() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321817)

<a id="sym-1287242"></a>

## UPrimitiveComponent::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1004 · prototype

```
float UPrimitiveComponent::GetLastRenderTimeOnScreen() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321818)

<a id="sym-1287243"></a>

## UPrimitiveComponent::SetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1007 · prototype

```
void UPrimitiveComponent::SetMeshDrawCommandStatsCategory(FName StatsCategory)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321819)

<a id="sym-1287244"></a>

## UPrimitiveComponent::GetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1008 · prototype

```
FName UPrimitiveComponent::GetMeshDrawCommandStatsCategory() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321820)

<a id="sym-1287245"></a>

## UPrimitiveComponent::SetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1010 · function

```
void UPrimitiveComponent::SetMeshDrawCommandStatsCategory(FName StatsCategory)
```

AST · строки 1010–1010

```
1010 Пустое тело функции.
```

<a id="sym-1287246"></a>

## UPrimitiveComponent::SetupPrecachePSOParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1017 · prototype

```
void UPrimitiveComponent::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321821)

Комментарий исходника

```
Setup the parameter struct used to precache the PSOs used by this component. 
Precaching uses certain component attributes to derive the shader or state used to render the component such as static lighting, cast shadows, ...
```

<a id="sym-1287247"></a>

## UPrimitiveComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1022 · function

```
void UPrimitiveComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 1022–1022

```
1022 Пустое тело функции.
```

<a id="sym-1287248"></a>

## UPrimitiveComponent::PrecachePSOs

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1025 · prototype

```
void UPrimitiveComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321822)

Комментарий исходника

```
Precache all PSOs which can be used by the primitive component
```

<a id="sym-1287249"></a>

## UPrimitiveComponent::SetMaterialPSOPrecacheData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1028 · prototype

```
void UPrimitiveComponent::SetMaterialPSOPrecacheData(TArray<FMaterialPSOPrecacheRequestID> & MaterialPSOPrecacheRequestIDs,const FGraphEventArray & PSOPrecacheCompileEvents)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321823)

Комментарий исходника

```
Store all the PSO precache data and schedule task to mark when precaching is done so component can be notified about it
```

<a id="sym-1287250"></a>

## UPrimitiveComponent::IsPSOPrecaching

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1031 · function

```
bool UPrimitiveComponent::IsPSOPrecaching() const
```

Возвращает результат PSOPrecacheComponentData.IsPSOPrecaching без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1031–1031

```
1031 Возвращает PSOPrecacheComponentData.IsPSOPrecaching()
```

<a id="sym-1287251"></a>

## UPrimitiveComponent::GetPSOPrecacheComponentData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1034 · function

```
FPSOPrecacheComponentData & UPrimitiveComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 1034–1034

```
1034 Возвращает PSOPrecacheComponentData
```

<a id="sym-1287252"></a>

## UPrimitiveComponent::GetPSOPrecacheComponentData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1035 · function

```
const FPSOPrecacheComponentData & UPrimitiveComponent::GetPSOPrecacheComponentData() const
```

Границы Ctags · строки 1035–1035

```
1035 Возвращает PSOPrecacheComponentData
```

<a id="sym-1287253"></a>

## UPrimitiveComponent::CheckPSOPrecachingAndBoostPriority

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1042 · function

```
bool UPrimitiveComponent::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority PSOPrecachePriority=EPSOPrecachePriority::High)
```

Возвращает результат PSOPrecacheComponentData.CheckPSOPrecachingAndBoostPriority с аргументами PSOPrecachePriority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает PSOPrecacheComponentData.CheckPSOPrecachingAndBoostPriority(PSOPrecachePriority)
```

<a id="sym-1287254"></a>

## UPrimitiveComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1054 · prototype

```
FPrimitiveMaterialPropertyDescriptor UPrimitiveComponent::GetUsedMaterialPropertyDesc(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321826)

Комментарий исходника

```
Examines the used materials (GetUsedMaterials) and returns a descriptor. This may be called when there is no proxy created
which can be useful. But will use the information in the proxy if it is present.
```

<a id="sym-1287255"></a>

## UPrimitiveComponent::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1055 · prototype

```
FPrimitiveMaterialPropertyDescriptor UPrimitiveComponent::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321827)

<a id="sym-1287256"></a>

## UPrimitiveComponent::UsePSOPrecacheRenderProxyDelay

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1062 · prototype

```
bool UPrimitiveComponent::UsePSOPrecacheRenderProxyDelay() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321825)

Комментарий исходника

```
Returns true if this component opts in to participate in the render proxy delay mechanism that kicks in
if PSO precaching hasn't finished. Otherwise, PSO precaching will still be active but the render proxy
will be created as normal.
```

<a id="sym-1287257"></a>

## UPrimitiveComponent::IgnoreActorWhenMoving

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1082 · prototype

```
void UPrimitiveComponent::IgnoreActorWhenMoving(AActor * Actor,bool bShouldIgnore)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321771)

Комментарий исходника

```
Tells this component whether to ignore collision with all components of a specific Actor when this component is moved.
Components on the other Actor may also need to be told to do the same when they move.
Does not affect movement of this component when simulating physics.
```

<a id="sym-1287258"></a>

## UPrimitiveComponent::CopyArrayOfMoveIgnoreActors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1088 · prototype

```
TArray<AActor * > UPrimitiveComponent::CopyArrayOfMoveIgnoreActors()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321772)

Комментарий исходника

```
Returns the list of actors we currently ignore when moving.
```

<a id="sym-1287259"></a>

## UPrimitiveComponent::GetMoveIgnoreActors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1093 · function

```
const TArray<AActor * > & UPrimitiveComponent::GetMoveIgnoreActors() const
```

Границы Ctags · строки 1093–1093

```
1093 Возвращает MoveIgnoreActors
```

<a id="sym-1287260"></a>

## UPrimitiveComponent::ClearMoveIgnoreActors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1099 · prototype

```
void UPrimitiveComponent::ClearMoveIgnoreActors()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321773)

Комментарий исходника

```
Clear the list of actors we ignore when moving.
```

<a id="sym-1287261"></a>

## UPrimitiveComponent::IgnoreComponentWhenMoving

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1117 · prototype

```
void UPrimitiveComponent::IgnoreComponentWhenMoving(UPrimitiveComponent * Component,bool bShouldIgnore)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321774)

Комментарий исходника

```
Tells this component whether to ignore collision with another component when this component is moved.
The other components may also need to be told to do the same when they move.
Does not affect movement of this component when simulating physics.
```

<a id="sym-1287262"></a>

## UPrimitiveComponent::CopyArrayOfMoveIgnoreComponents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1123 · prototype

```
TArray<UPrimitiveComponent * > UPrimitiveComponent::CopyArrayOfMoveIgnoreComponents()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321775)

Комментарий исходника

```
Returns the list of actors we currently ignore when moving.
```

<a id="sym-1287263"></a>

## UPrimitiveComponent::GetMoveIgnoreComponents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1128 · function

```
const TArray<UPrimitiveComponent * > & UPrimitiveComponent::GetMoveIgnoreComponents() const
```

Границы Ctags · строки 1128–1128

```
1128 Возвращает MoveIgnoreComponents
```

<a id="sym-1287264"></a>

## UPrimitiveComponent::ClearMoveIgnoreComponents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1134 · function

```
void UPrimitiveComponent::ClearMoveIgnoreComponents()
```

Передаёт управление MoveIgnoreComponents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1134–1134

```
1134 Вызывает MoveIgnoreComponents.Empty()
```

<a id="sym-1287265"></a>

## UPrimitiveComponent::SetMoveIgnoreMask

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1137 · prototype

```
void UPrimitiveComponent::SetMoveIgnoreMask(FMaskFilter InMoveIgnoreMask)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321721)

Комментарий исходника

```
Set the mask filter we use when moving.
```

<a id="sym-1287266"></a>

## UPrimitiveComponent::GetMoveIgnoreMask

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1140 · function

```
FMaskFilter UPrimitiveComponent::GetMoveIgnoreMask() const
```

AST · строки 1140–1140

```
1140 Возвращает MoveIgnoreMask
```

<a id="sym-1287267"></a>

## UPrimitiveComponent::ShouldComponentIgnoreHitResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1143 · prototype

```
bool UPrimitiveComponent::ShouldComponentIgnoreHitResult(FHitResult const & TestHit,EMoveComponentFlags MoveFlags)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321722)

Комментарий исходника

```
Should the hit result be ignored based on this component
```

<a id="sym-1287268"></a>

## UPrimitiveComponent::SetMaskFilterOnBodyInstance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1146 · function

```
void UPrimitiveComponent::SetMaskFilterOnBodyInstance(FMaskFilter InMaskFilter)
```

Передаёт управление BodyInstance.SetMaskFilter с аргументами InMaskFilter. Сам вызов записан как отдельная инструкция.

AST · строки 1146–1146

```
1146 Вызывает BodyInstance.SetMaskFilter(InMaskFilter)
```

<a id="sym-1287269"></a>

## UPrimitiveComponent::GetMaskFilterOnBodyInstance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1149 · function

```
FMaskFilter UPrimitiveComponent::GetMaskFilterOnBodyInstance(FMaskFilter InMaskFilter) const
```

Возвращает результат BodyInstance.GetMaskFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1149–1149

```
1149 Возвращает BodyInstance.GetMaskFilter()
```

<a id="sym-1287270"></a>

## UPrimitiveComponent::GetCustomPrimitiveDataIndexForScalarParameter

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1157 · prototype

```
int32 UPrimitiveComponent::GetCustomPrimitiveDataIndexForScalarParameter(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321687)

Комментарий исходника

```
Gets the index of the scalar parameter for the custom primitive data array
@param	ParameterName	The parameter name of the custom primitive
@return	The index of the custom primitive, INDEX_NONE (-1) if not found
```

<a id="sym-1287271"></a>

## UPrimitiveComponent::GetCustomPrimitiveDataIndexForVectorParameter

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1165 · prototype

```
int32 UPrimitiveComponent::GetCustomPrimitiveDataIndexForVectorParameter(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321688)

Комментарий исходника

```
Gets the index of the vector parameter for the custom primitive data array
@param	ParameterName	The parameter name of the custom primitive
@return	The index of the custom primitive, INDEX_NONE (-1) if not found
```

<a id="sym-1287272"></a>

## UPrimitiveComponent::SetScalarParameterForCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1173 · prototype

```
void UPrimitiveComponent::SetScalarParameterForCustomPrimitiveData(FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321689)

Комментарий исходника

```
Set a scalar parameter for custom primitive data. This sets the run-time data only, so it doesn't serialize.
@param	ParameterName	The parameter name of the custom primitive
@param	Value			The new value of the custom primitive
```

<a id="sym-1287273"></a>

## UPrimitiveComponent::SetVectorParameterForCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1181 · prototype

```
void UPrimitiveComponent::SetVectorParameterForCustomPrimitiveData(FName ParameterName,FVector4 Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321690)

Комментарий исходника

```
Set a vector parameter for custom primitive data. This sets the run-time data only, so it doesn't serialize.
@param	ParameterName	The parameter name of the custom primitive
@param	Value			The new value of the custom primitive
```

<a id="sym-1287274"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloat

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1185 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloat(int32 DataIndex,float Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321691)

Комментарий исходника

```
Set custom primitive data at index DataIndex. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287275"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector2

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1189 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector2(int32 DataIndex,FVector2D Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321692)

Комментарий исходника

```
Set custom primitive data, two floats at once, from index DataIndex to index DataIndex + 1. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287276"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector2f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1192 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector2f(int32 DataIndex,FVector2f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321693)

Комментарий исходника

```
Set custom primitive data, two floats at once, from index DataIndex to index DataIndex + 1. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287277"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector3

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1196 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector3(int32 DataIndex,FVector Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321694)

Комментарий исходника

```
Set custom primitive data, three floats at once, from index DataIndex to index DataIndex + 2. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287278"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector3f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1199 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector3f(int32 DataIndex,FVector3f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321695)

Комментарий исходника

```
Set custom primitive data, three floats at once, from index DataIndex to index DataIndex + 2. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287279"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector4

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1203 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector4(int32 DataIndex,FVector4 Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321696)

Комментарий исходника

```
Set custom primitive data, four floats at once, from index DataIndex to index DataIndex + 3. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287280"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataVector4f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1206 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataVector4f(int32 DataIndex,FVector4f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321697)

Комментарий исходника

```
Set custom primitive data, four floats at once, from index DataIndex to index DataIndex + 3. This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287281"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1210 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloatArray(int32 DataIndex,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321698)

Комментарий исходника

```
Set custom primitive data, an array of floats at once, from index DataIndex to index DataIndex + Values.Num(). This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287282"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1213 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataFloatArray(int32 DataIndex,TConstArrayView<float> Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321699)

Комментарий исходника

```
Set custom primitive data, an array of floats at once, from index DataIndex to index DataIndex + Values.Num(). This sets the run-time data only, so it doesn't serialize.
```

<a id="sym-1287283"></a>

## UPrimitiveComponent::GetCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1219 · function

```
const FCustomPrimitiveData & UPrimitiveComponent::GetCustomPrimitiveData() const
```

Границы Ctags · строки 1219–1219

```
1219 Возвращает CustomPrimitiveDataInternal
```

<a id="sym-1287284"></a>

## UPrimitiveComponent::ResetCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1222 · prototype

```
void UPrimitiveComponent::ResetCustomPrimitiveData()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321683)

Комментарий исходника

```
Reset the custom primitive data of this primitive to the optional user defined default
```

<a id="sym-1287285"></a>

## UPrimitiveComponent::SetScalarParameterForDefaultCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1230 · prototype

```
void UPrimitiveComponent::SetScalarParameterForDefaultCustomPrimitiveData(FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321700)

Комментарий исходника

```
Set a scalar parameter for default custom primitive data. This will be serialized and is useful in construction scripts.
@param	ParameterName	The parameter name of the custom primitive
@param	Value			The new value of the custom primitive
```

<a id="sym-1287286"></a>

## UPrimitiveComponent::SetVectorParameterForDefaultCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1238 · prototype

```
void UPrimitiveComponent::SetVectorParameterForDefaultCustomPrimitiveData(FName ParameterName,FVector4 Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321701)

Комментарий исходника

```
Set a vector parameter for default custom primitive data. This will be serialized and is useful in construction scripts.
@param	ParameterName	The parameter name of the custom primitive
@param	Value			The new value of the custom primitive
```

<a id="sym-1287287"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloat

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1242 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloat(int32 DataIndex,float Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321702)

Комментарий исходника

```
Set default custom primitive data at index DataIndex, and marks the render state dirty
```

<a id="sym-1287288"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1246 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2(int32 DataIndex,FVector2D Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321703)

Комментарий исходника

```
Set default custom primitive data, two floats at once, from index DataIndex to index DataIndex + 1, and marks the render state dirty
```

<a id="sym-1287289"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1249 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector2f(int32 DataIndex,FVector2f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321704)

Комментарий исходника

```
Set default custom primitive data, two floats at once, from index DataIndex to index DataIndex + 1, and marks the render state dirty
```

<a id="sym-1287290"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1253 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3(int32 DataIndex,FVector Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321705)

Комментарий исходника

```
Set default custom primitive data, three floats at once, from index DataIndex to index DataIndex + 2, and marks the render state dirty
```

<a id="sym-1287291"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1256 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector3f(int32 DataIndex,FVector3f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321706)

Комментарий исходника

```
Set default custom primitive data, three floats at once, from index DataIndex to index DataIndex + 2, and marks the render state dirty
```

<a id="sym-1287292"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1260 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4(int32 DataIndex,FVector4 Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321707)

Комментарий исходника

```
Set default custom primitive data, four floats at once, from index DataIndex to index DataIndex + 3, and marks the render state dirty
```

<a id="sym-1287293"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4f

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1263 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataVector4f(int32 DataIndex,FVector4f Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321708)

Комментарий исходника

```
Set default custom primitive data, four floats at once, from index DataIndex to index DataIndex + 3, and marks the render state dirty
```

<a id="sym-1287294"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1267 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray(int32 DataIndex,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321709)

Комментарий исходника

```
Set default custom primitive data, an array floats at once, from index DataIndex to index DataIndex + Values.Num(), and marks the render state dirty
```

<a id="sym-1287295"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1270 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveDataFloatArray(int32 DataIndex,TConstArrayView<float> Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321710)

Комментарий исходника

```
Set default custom primitive data, an array floats at once, from index DataIndex to index DataIndex + Values.Num(), and marks the render state dirty
```

<a id="sym-1287296"></a>

## UPrimitiveComponent::GetDefaultCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1276 · function

```
const FCustomPrimitiveData & UPrimitiveComponent::GetDefaultCustomPrimitiveData() const
```

Границы Ctags · строки 1276–1276

```
1276 Возвращает CustomPrimitiveData
```

<a id="sym-1287297"></a>

## UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1282 · prototype

```
void UPrimitiveComponent::GatherDefaultCustomPrimitiveDataParametersFromMaterials(TArray<TPair<uint8,FCustomPrimitiveDataParameter>> & OutParameters,int32 & OutMaxPrimitiveDataIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321711)

Комментарий исходника

```
Gather the default custom primitive data parameters. Non-const as it keeps a non-const weak pointer on 'this'.
Outputs an array of pairs of primitive indices with the corresponding parameter and the max primitive data index.
```

<a id="sym-1287298"></a>

## UPrimitiveComponent::SetupDefaultCustomPrimitiveDataFromMaterials

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1288 · prototype

```
void UPrimitiveComponent::SetupDefaultCustomPrimitiveDataFromMaterials()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321713)

Комментарий исходника

```
Setup the Default Custom Primitive Data based on the assigned materials. Wipes any existing data.
```

<a id="sym-1287299"></a>

## UPrimitiveComponent::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1292 · prototype

```
UPrimitiveComponent::DECLARE_DELEGATE_RetVal_OneParam(bool,FSelectionOverride,const UPrimitiveComponent *)
```

Явное объявление · строки 1292–1292

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSelectionOverride,const UPrimitiveComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1287300"></a>

## UPrimitiveComponent::SetCustomPrimitiveDataInternal

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1299 · prototype

```
void UPrimitiveComponent::SetCustomPrimitiveDataInternal(int32 DataIndex,TConstArrayView<float> Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321685)

Комментарий исходника

```
Insert an array of floats into the CustomPrimitiveData, starting at the given index
```

<a id="sym-1287301"></a>

## UPrimitiveComponent::SetDefaultCustomPrimitiveData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1302 · prototype

```
void UPrimitiveComponent::SetDefaultCustomPrimitiveData(int32 DataIndex,TConstArrayView<float> Values)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321686)

Комментарий исходника

```
Insert an array of floats into the CustomPrimitiveData defaults, starting at the given index
```

<a id="sym-1287302"></a>

## UPrimitiveComponent::ConvertSweptOverlapsToCurrentOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1310 · prototype

```
bool UPrimitiveComponent::ConvertSweptOverlapsToCurrentOverlaps(TArray<FOverlapInfo,AllocatorType> & OutOverlapsAtEndLocation,const TOverlapArrayView & SweptOverlaps,int32 SweptOverlapsIndex,const FVector & EndLocation,const FQuat & EndRotationQuat)
```

[Разбор связанной реализации](symbols-1288.md#sym-1287685)

Комментарий исходника

```
Convert a set of overlaps from a sweep to a subset that includes only those at the end location (filling in OverlapsAtEndLocation).
```

<a id="sym-1287303"></a>

## UPrimitiveComponent::ConvertRotationOverlapsToCurrentOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1314 · prototype

```
bool UPrimitiveComponent::ConvertRotationOverlapsToCurrentOverlaps(TArray<FOverlapInfo,AllocatorType> & OutOverlapsAtEndLocation,const TOverlapArrayView & CurrentOverlaps)
```

[Разбор связанной реализации](symbols-1288.md#sym-1287686)

Комментарий исходника

```
Convert a set of overlaps from a symmetric change in rotation to a subset that includes only those at the end location (filling in OverlapsAtEndLocation).
```

<a id="sym-1287304"></a>

## UPrimitiveComponent::GetOverlapsWithActor_Template

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1318 · prototype

```
bool UPrimitiveComponent::GetOverlapsWithActor_Template(const AActor * Actor,TArray<FOverlapInfo,AllocatorType> & OutOverlaps) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287687)

<a id="sym-1287305"></a>

## UPrimitiveComponent::BeginComponentOverlap

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1330 · prototype

```
void UPrimitiveComponent::BeginComponentOverlap(const FOverlapInfo & OtherOverlap,bool bDoNotifies)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321763)

Комментарий исходника

```
Begin tracking an overlap interaction with the component specified.
@param OtherComp - The component of the other actor that this component is now overlapping
@param bDoNotifies - True to dispatch appropriate begin/end overlap notifications when these events occur.
@see [Overlap Events](https://docs.unrealengine.com/InteractiveExperiences/Physics/Collision/Overview#overlapandgenerateoverlapevents)
```

<a id="sym-1287306"></a>

## UPrimitiveComponent::EndComponentOverlap

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1339 · prototype

```
void UPrimitiveComponent::EndComponentOverlap(const FOverlapInfo & OtherOverlap,bool bDoNotifies=true,bool bSkipNotifySelf=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321764)

Комментарий исходника

```
Finish tracking an overlap interaction that is no longer occurring between this component and the component specified. 
@param OtherComp The component of the other actor to stop overlapping
@param bDoNotifies True to dispatch appropriate begin/end overlap notifications when these events occur.
@param bSkipNotifySelf True to skip end overlap notifications to this component's.  Does not affect notifications to OtherComp's actor.
@see [Overlap Events](https://docs.unrealengine.com/InteractiveExperiences/Physics/Collision/Overview#overlapandgenerateoverlapevents)
```

<a id="sym-1287307"></a>

## UPrimitiveComponent::IsOverlappingComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1347 · prototype

```
bool UPrimitiveComponent::IsOverlappingComponent(const UPrimitiveComponent * OtherComp) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321753)

Комментарий исходника

```
Check whether this component is overlapping another component.
@param OtherComp Component to test this component against.
@return Whether this component is overlapping another component.
```

<a id="sym-1287308"></a>

## UPrimitiveComponent::IsOverlappingComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1350 · prototype

```
bool UPrimitiveComponent::IsOverlappingComponent(const FOverlapInfo & Overlap) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321754)

Комментарий исходника

```
Check whether this component has the specified overlap.
```

<a id="sym-1287309"></a>

## UPrimitiveComponent::IsOverlappingActor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1358 · prototype

```
bool UPrimitiveComponent::IsOverlappingActor(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321755)

Комментарий исходника

```
Check whether this component is overlapping any component of the given Actor.
@param Other Actor to test this component against.
@return Whether this component is overlapping any component of the given Actor.
```

<a id="sym-1287310"></a>

## UPrimitiveComponent::GetOverlapsWithActor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1361 · prototype

```
bool UPrimitiveComponent::GetOverlapsWithActor(const AActor * Actor,TArray<FOverlapInfo> & OutOverlaps) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321756)

Комментарий исходника

```
Appends list of overlaps with components owned by the given actor to the 'OutOverlaps' array. Returns true if any overlaps were added.
```

<a id="sym-1287311"></a>

## UPrimitiveComponent::GetOverlappingActors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1369 · prototype

```
void UPrimitiveComponent::GetOverlappingActors(TArray<AActor * > & OverlappingActors,TSubclassOf<AActor> ClassFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321765)

Комментарий исходника

```
Returns a list of actors that this component is overlapping.
@param OverlappingActors		[out] Returned list of overlapping actors
@param ClassFilter			[optional] If set, only returns actors of this class or subclasses
```

<a id="sym-1287312"></a>

## UPrimitiveComponent::GetOverlappingActors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1376 · prototype

```
void UPrimitiveComponent::GetOverlappingActors(TSet<AActor * > & OverlappingActors,TSubclassOf<AActor> ClassFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321766)

Комментарий исходника

```
Returns the set of actors that this component is overlapping.
@param OverlappingActors		[out] Returned list of overlapping actors
@param ClassFilter			[optional] If set, only returns actors of this class or subclasses
```

<a id="sym-1287313"></a>

## UPrimitiveComponent::GetOverlappingComponents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1380 · prototype

```
void UPrimitiveComponent::GetOverlappingComponents(TArray<UPrimitiveComponent * > & OutOverlappingComponents) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321767)

Комментарий исходника

```
Returns unique list of components this component is overlapping.
```

<a id="sym-1287314"></a>

## UPrimitiveComponent::GetOverlappingComponents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1383 · prototype

```
void UPrimitiveComponent::GetOverlappingComponents(TSet<UPrimitiveComponent * > & OutOverlappingComponents) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321768)

Комментарий исходника

```
Returns unique set of components this component is overlapping.
```

<a id="sym-1287315"></a>

## UPrimitiveComponent::GetOverlapInfos

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1386 · prototype

```
const TArray<FOverlapInfo> & UPrimitiveComponent::GetOverlapInfos() const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287679)

Комментарий исходника

```
Returns list of components this component is overlapping.
```

<a id="sym-1287316"></a>

## UPrimitiveComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1397 · prototype

```
bool UPrimitiveComponent::UpdateOverlapsImpl(const TOverlapArrayView * NewPendingOverlaps=nullptr,bool bDoNotifies=true,const TOverlapArrayView * OverlapsAtEndLocation=nullptr)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321776)

Комментарий исходника

```
Queries world and updates overlap tracking state for this component.
@param NewPendingOverlaps		An ordered list of components that the MovedComponent overlapped during its movement (eg. generated during a sweep). Only used to add potentially new overlaps.
								Might not be overlapping them now.
@param bDoNotifies				True to dispatch being/end overlap notifications when these events occur.
@param OverlapsAtEndLocation		If non-null, the given list of overlaps will be used as the overlaps for this component at the current location, rather than checking for them with a scene query.
								Generally this should only be used if this component is the RootComponent of the owning actor and overlaps with other descendant components have been verified.
@return							True if we can skip calling this in the future (i.e. no useful work is being done.)
```

<a id="sym-1287317"></a>

## UPrimitiveComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1404 · function

```
bool UPrimitiveComponent::GetIgnoreBoundsForEditorFocus() const
```

AST · строки 1404–1404

```
1404 Возвращает bIgnoreBoundsForEditorFocus
```

<a id="sym-1287318"></a>

## UPrimitiveComponent::SetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1410 · function

```
void UPrimitiveComponent::SetIgnoreBoundsForEditorFocus(bool bIgnore)
```

Выполняет присваивание bIgnoreBoundsForEditorFocus из bIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1410–1410

```
1410 Записывает в bIgnoreBoundsForEditorFocus значение bIgnore
```

<a id="sym-1287319"></a>

## UPrimitiveComponent::UpdatePhysicsVolume

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1413 · prototype

```
void UPrimitiveComponent::UpdatePhysicsVolume(bool bTriggerNotifiers)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321786)

Комментарий исходника

```
Update current physics volume for this component, if bShouldUpdatePhysicsVolume is true. Overridden to use the overlaps to find the physics volume.
```

<a id="sym-1287320"></a>

## UPrimitiveComponent::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1427 · prototype

```
bool UPrimitiveComponent::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const struct FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287673)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation, and determine the set of components that it overlaps.
 @note This overload taking rotation as a FQuat is slightly faster than the version using FRotator.
 @note This simply calls the virtual ComponentOverlapMultiImpl() which can be overridden to implement custom behavior.
 @param  OutOverlaps     Array of overlaps found between this component in specified pose and the world
 @param  World			World to use for overlap test
 @param  Pos             Location of component's geometry for the test against the world
 @param  Rot             Rotation of component's geometry for the test against the world
 @param  TestChannel		The 'channel' that this ray is in, used to determine which components to hit
 @param	ObjectQueryParams	List of object types it's looking for. When this enters, we do object query with component shape
 @return true if OutOverlaps contains any blocking results
```

<a id="sym-1287321"></a>

## UPrimitiveComponent::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1428 · prototype

```
bool UPrimitiveComponent::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FRotator & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params=FComponentQueryParams::DefaultComponentQueryParams,const struct FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287674)

<a id="sym-1287322"></a>

## UPrimitiveComponent::GetLightingAttachmentRoot

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1434 · prototype

```
const UPrimitiveComponent * UPrimitiveComponent::GetLightingAttachmentRoot() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321783)

Комментарий исходника

```
Walks up the attachment tree until a primitive component with LightAttachmentsAsGroup enabled is found. This component will effectively act as the root of the attachment group.
Return nullptr if none is found.
```

<a id="sym-1287323"></a>

## UPrimitiveComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1438 · prototype

```
bool UPrimitiveComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321782)

Комментарий исходника

```
Override this method for custom behavior for ComponentOverlapMulti()
```

<a id="sym-1287324"></a>

## UPrimitiveComponent::SetBoundsScale

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1558 · prototype

```
void UPrimitiveComponent::SetBoundsScale(float NewBoundsScale=1.f)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321671)

Комментарий исходника

```
Scale the bounds of this object, used for frustum culling. Useful for features like WorldPositionOffset.
```

<a id="sym-1287325"></a>

## UPrimitiveComponent::GetMaterial

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1566 · prototype

```
class:UMaterialInterface * UPrimitiveComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321672)

Комментарий исходника

```
Returns the material used by the element at the specified index
@param ElementIndex - The element to access the material of.
@return the material used by the indexed element of this mesh.
```

<a id="sym-1287326"></a>

## UPrimitiveComponent::GetEditorMaterial

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1571 · function

```
class:UMaterialInterface * UPrimitiveComponent::GetEditorMaterial(int32 ElementIndex) const
```

Возвращает результат GetMaterial с аргументами ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1571–1574

```
1573 Возвращает GetMaterial(ElementIndex)
```

<a id="sym-1287327"></a>

## UPrimitiveComponent::GetMaterialIndex

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1578 · prototype

```
int32 UPrimitiveComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321673)

<a id="sym-1287328"></a>

## UPrimitiveComponent::GetMaterialSlotNames

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1581 · prototype

```
TArray<FName> UPrimitiveComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321674)

<a id="sym-1287329"></a>

## UPrimitiveComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1584 · prototype

```
bool UPrimitiveComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321675)

<a id="sym-1287330"></a>

## UPrimitiveComponent::GetMaterialByName

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1592 · prototype

```
class:UMaterialInterface * UPrimitiveComponent::GetMaterialByName(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321676)

Комментарий исходника

```
Returns the material used by the element in the slot with the specified name.
@param MaterialSlotName - The slot name to access the material of.
@return the material used in the slot specified, or null if none exists or the slot name is not found.
```

<a id="sym-1287331"></a>

## UPrimitiveComponent::SetMaterial

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1600 · prototype

```
void UPrimitiveComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321677)

Комментарий исходника

```
Changes the material applied to an element of the mesh.
@param ElementIndex - The element to access the material of.
@return the material used by the indexed element of this mesh.
```

<a id="sym-1287332"></a>

## UPrimitiveComponent::SetMaterialByName

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1608 · prototype

```
void UPrimitiveComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321678)

Комментарий исходника

```
Changes the material applied to an element of the mesh.
@param MaterialSlotName - The slot name to access the material of.
@return the material used by the indexed element of this mesh.
```

<a id="sym-1287333"></a>

## UPrimitiveComponent::CreateAndSetMaterialInstanceDynamic

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1615 · prototype

```
class:UMaterialInstanceDynamic * UPrimitiveComponent::CreateAndSetMaterialInstanceDynamic(int32 ElementIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321680)

Комментарий исходника

```
Creates a Dynamic Material Instance for the specified element index.  The parent of the instance is set to the material being replaced.
@param ElementIndex - The index of the skin to replace the material for.  If invalid, the material is unchanged and NULL is returned.
```

<a id="sym-1287334"></a>

## UPrimitiveComponent::CreateAndSetMaterialInstanceDynamicFromMaterial

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1622 · prototype

```
class:UMaterialInstanceDynamic * UPrimitiveComponent::CreateAndSetMaterialInstanceDynamicFromMaterial(int32 ElementIndex,class UMaterialInterface * Parent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321681)

Комментарий исходника

```
Creates a Dynamic Material Instance for the specified element index.  The parent of the instance is set to the material being replaced.
@param ElementIndex - The index of the skin to replace the material for.  If invalid, the material is unchanged and NULL is returned.
```

<a id="sym-1287335"></a>

## UPrimitiveComponent::CreateDynamicMaterialInstance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1629 · prototype

```
class:UMaterialInstanceDynamic * UPrimitiveComponent::CreateDynamicMaterialInstance(int32 ElementIndex,class UMaterialInterface * SourceMaterial=NULL,FName OptionalName=NAME_None)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321682)

Комментарий исходника

```
Creates a Dynamic Material Instance for the specified element index, optionally from the supplied material.
@param ElementIndex - The index of the skin to replace the material for.  If invalid, the material is unchanged and NULL is returned.
```

<a id="sym-1287336"></a>

## UPrimitiveComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1638 · prototype

```
UMaterialInterface * UPrimitiveComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321714)

Комментарий исходника

```
Try and retrieve the material applied to a particular collision face of mesh. Used with face index returned from collision trace. 
@param	FaceIndex		Face index from hit result that was hit by a trace
@param	SectionIndex	Section of the mesh that the face belongs to
@return					Material applied to section that the hit face belongs to
```

<a id="sym-1287337"></a>

## UPrimitiveComponent::GetWalkableSlopeOverride

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1642 · prototype

```
const struct FWalkableSlopeOverride & UPrimitiveComponent::GetWalkableSlopeOverride() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347044)

Комментарий исходника

```
Returns the slope override struct for this component.
```

<a id="sym-1287338"></a>

## UPrimitiveComponent::SetWalkableSlopeOverride

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1646 · prototype

```
void UPrimitiveComponent::SetWalkableSlopeOverride(const FWalkableSlopeOverride & NewOverride)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347045)

Комментарий исходника

```
Sets a new slope override for this component instance.
```

<a id="sym-1287339"></a>

## UPrimitiveComponent::SetSimulatePhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1661 · prototype

```
void UPrimitiveComponent::SetSimulatePhysics(bool bSimulate)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347047)

Комментарий исходника

```
When this component is a simple/single body, this will enable or disable simulation on that body. In addition, 
if this component is currently attached to something, beginning simulation will detach it. Note that stopping
simulation will not reattach the component - that would need to be done explicitly. 

For more complex components (e.g. skeletal meshes), simulation will apply to the bodies contained by the
component (e.g. using a physics asset). Since these bodies will be free to move independently of the component, 
the component will not be automatically detached. If detachment is required, then that can be done by 
calling DetachFromComponent.

@param bSimulate New simulation state for the single body or multiple bodies
```

<a id="sym-1287340"></a>

## UPrimitiveComponent::SetStaticWhenNotMoveable

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1667 · prototype

```
void UPrimitiveComponent::SetStaticWhenNotMoveable(bool bInStaticWhenNotMoveable)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347048)

<a id="sym-1287341"></a>

## UPrimitiveComponent::GetStaticWhenNotMoveable

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1670 · function

```
bool UPrimitiveComponent::GetStaticWhenNotMoveable() const
```

AST · строки 1670–1670

```
1670 Возвращает bStaticWhenNotMoveable
```

<a id="sym-1287342"></a>

## UPrimitiveComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1675 · prototype

```
bool UPrimitiveComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321812)

Комментарий исходника

```
Determines whether or not the simulate physics setting can be edited interactively on this component
```

<a id="sym-1287343"></a>

## UPrimitiveComponent::SetConstraintMode

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1682 · prototype

```
void UPrimitiveComponent::SetConstraintMode(EDOFMode::Type ConstraintMode)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347049)

Комментарий исходника

```
Sets the constraint mode of the component.
@param ConstraintMode	The type of constraint to use.
```

<a id="sym-1287344"></a>

## UPrimitiveComponent::AddImpulse

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1692 · prototype

```
void UPrimitiveComponent::AddImpulse(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347050)

Комментарий исходника

```
Add an impulse to a single rigid body. Good for one time instant burst.

@param	Impulse		Magnitude and direction of impulse to apply.
@param	BoneName	If a SkeletalMeshComponent, name of body to apply impulse to. 'None' indicates root body.
@param	bVelChange	If true, the Strength is taken as a change in velocity instead of an impulse (ie. mass will have no effect).
```

<a id="sym-1287345"></a>

## UPrimitiveComponent::AddAngularImpulseInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1702 · prototype

```
void UPrimitiveComponent::AddAngularImpulseInRadians(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347052)

Комментарий исходника

```
Add an angular impulse to a single rigid body. Good for one time instant burst.

@param	AngularImpulse	Magnitude and direction of impulse to apply. Direction is axis of rotation.
@param	BoneName	If a SkeletalMeshComponent, name of body to apply angular impulse to. 'None' indicates root body.
@param	bVelChange	If true, the Strength is taken as a change in angular velocity instead of an impulse (ie. mass will have no effect).
```

<a id="sym-1287346"></a>

## UPrimitiveComponent::AddAngularImpulseInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1712 · function

```
void UPrimitiveComponent::AddAngularImpulseInDegrees(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false)
```

AST · строки 1712–1715

```
1714 Вызывает AddAngularImpulseInRadians(FMath::DegreesToRadians(Impulse), BoneName, bVelChange)
```

<a id="sym-1287347"></a>

## UPrimitiveComponent::AddImpulseAtLocation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1725 · prototype

```
void UPrimitiveComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347053)

Комментарий исходника

```
Add an impulse to a single rigid body at a specific location. 

@param	Impulse		Magnitude and direction of impulse to apply.
@param	Location	Point in world space to apply impulse at.
@param	BoneName	If a SkeletalMeshComponent, name of bone to apply impulse to. 'None' indicates root body.
```

<a id="sym-1287348"></a>

## UPrimitiveComponent::AddVelocityChangeImpulseAtLocation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1735 · prototype

```
void UPrimitiveComponent::AddVelocityChangeImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347054)

Комментарий исходника

```
Add an impulse to a single rigid body at a specific location. The Strength is taken as a change in angular velocity instead of an impulse (ie. mass will have no effect).

@param	Impulse		Magnitude and direction of impulse to apply.
@param	Location	Point in world space to apply impulse at.
@param	BoneName	If a SkeletalMeshComponent, name of bone to apply impulse to. 'None' indicates root body.
```

<a id="sym-1287349"></a>

## UPrimitiveComponent::AddRadialImpulse

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1748 · prototype

```
void UPrimitiveComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347055)

Комментарий исходника

```
Add an impulse to all rigid bodies in this component, radiating out from the specified position.

@param Origin		Point of origin for the radial impulse blast, in world space
@param Radius		Size of radial impulse. Beyond this distance from Origin, there will be no affect.
@param Strength		Maximum strength of impulse applied to body.
@param Falloff		Allows you to control the strength of the impulse as a function of distance from Origin.
@param bVelChange	If true, the Strength is taken as a change in velocity instead of an impulse (ie. mass will have no effect).
```

<a id="sym-1287350"></a>

## UPrimitiveComponent::AddForce

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1759 · prototype

```
void UPrimitiveComponent::AddForce(FVector Force,FName BoneName=NAME_None,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347057)

Комментарий исходника

```
Add a force to a single rigid body.
 This is like a 'thruster'. Good for adding a burst over some (non zero) time. Should be called every frame for the duration of the force.

@param	Force		 Force vector to apply. Magnitude indicates strength of force.
@param	BoneName	 If a SkeletalMeshComponent, name of body to apply force to. 'None' indicates root body.
 @param  bAccelChange If true, Force is taken as a change in acceleration instead of a physical force (i.e. mass will have no effect).
```

<a id="sym-1287351"></a>

## UPrimitiveComponent::AddForceAtLocation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1770 · prototype

```
void UPrimitiveComponent::AddForceAtLocation(FVector Force,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347059)

Комментарий исходника

```
Add a force to a single rigid body at a particular location in world space.
 This is like a 'thruster'. Good for adding a burst over some (non zero) time. Should be called every frame for the duration of the force.

@param Force		Force vector to apply. Magnitude indicates strength of force.
@param Location		Location to apply force, in world space.
@param BoneName		If a SkeletalMeshComponent, name of body to apply force to. 'None' indicates root body.
```

<a id="sym-1287352"></a>

## UPrimitiveComponent::AddForceAtLocationLocal

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1781 · prototype

```
void UPrimitiveComponent::AddForceAtLocationLocal(FVector Force,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347060)

Комментарий исходника

```
Add a force to a single rigid body at a particular location. Both Force and Location should be in body space.
 This is like a 'thruster'. Good for adding a burst over some (non zero) time. Should be called every frame for the duration of the force.

@param Force		Force vector to apply. Magnitude indicates strength of force.
@param Location		Location to apply force, in component space.
@param BoneName		If a SkeletalMeshComponent, name of body to apply force to. 'None' indicates root body.
```

<a id="sym-1287353"></a>

## UPrimitiveComponent::AddRadialForce

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1793 · prototype

```
void UPrimitiveComponent::AddRadialForce(FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347061)

Комментарий исходника

```
Add a force to all bodies in this component, originating from the supplied world-space location.

@param Origin		Origin of force in world space.
@param Radius		Radius within which to apply the force.
@param Strength		Strength of force to apply.
 @param Falloff		Allows you to control the strength of the force as a function of distance from Origin.
 @param bAccelChange If true, Strength is taken as a change in acceleration instead of a physical force (i.e. mass will have no effect).
```

<a id="sym-1287354"></a>

## UPrimitiveComponent::AddTorqueInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1802 · prototype

```
void UPrimitiveComponent::AddTorqueInRadians(FVector Torque,FName BoneName=NAME_None,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347062)

Комментарий исходника

```
Add a torque to a single rigid body.
@param Torque		Torque to apply. Direction is axis of rotation and magnitude is strength of torque.
@param BoneName		If a SkeletalMeshComponent, name of body to apply torque to. 'None' indicates root body.
 @param bAccelChange If true, Torque is taken as a change in angular acceleration instead of a physical torque (i.e. mass will have no effect).
```

<a id="sym-1287355"></a>

## UPrimitiveComponent::AddTorqueInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1811 · function

```
void UPrimitiveComponent::AddTorqueInDegrees(FVector Torque,FName BoneName=NAME_None,bool bAccelChange=false)
```

AST · строки 1811–1814

```
1813 Вызывает AddTorqueInRadians(FMath::DegreesToRadians(Torque), BoneName, bAccelChange)
```

<a id="sym-1287356"></a>

## UPrimitiveComponent::SetPhysicsLinearVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1825 · prototype

```
void UPrimitiveComponent::SetPhysicsLinearVelocity(FVector NewVel,bool bAddToCurrent=false,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347064)

Комментарий исходника

```
Set the linear velocity of a single body.
This should be used cautiously - it may be better to use AddForce or AddImpulse.

@param NewVel			New linear velocity to apply to physics.
@param bAddToCurrent	If true, NewVel is added to the existing velocity of the body.
@param BoneName			If a SkeletalMeshComponent, name of body to modify velocity of. 'None' indicates root body.
```

<a id="sym-1287357"></a>

## UPrimitiveComponent::GetPhysicsLinearVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1832 · prototype

```
FVector UPrimitiveComponent::GetPhysicsLinearVelocity(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347066)

Комментарий исходника

```
Get the linear velocity of a single body. 
@param BoneName			If a SkeletalMeshComponent, name of body to get velocity of. 'None' indicates root body.
```

<a id="sym-1287358"></a>

## UPrimitiveComponent::GetPhysicsLinearVelocityAtPoint

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1840 · prototype

```
FVector UPrimitiveComponent::GetPhysicsLinearVelocityAtPoint(FVector Point,FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347067)

Комментарий исходника

```
Get the linear velocity of a point on a single body.
@param Point			Point is specified in world space.
@param BoneName			If a SkeletalMeshComponent, name of body to get velocity of. 'None' indicates root body.
```

<a id="sym-1287359"></a>

## UPrimitiveComponent::SetAllPhysicsLinearVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1849 · prototype

```
void UPrimitiveComponent::SetAllPhysicsLinearVelocity(FVector NewVel,bool bAddToCurrent=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347068)

Комментарий исходника

```
Set the linear velocity of all bodies in this component.

@param NewVel			New linear velocity to apply to physics.
@param bAddToCurrent	If true, NewVel is added to the existing velocity of the body.
```

<a id="sym-1287360"></a>

## UPrimitiveComponent::SetPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1860 · prototype

```
void UPrimitiveComponent::SetPhysicsAngularVelocityInRadians(FVector NewAngVel,bool bAddToCurrent=false,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347069)

Комментарий исходника

```
Set the angular velocity of a single body.
This should be used cautiously - it may be better to use AddTorque or AddImpulse.

@param NewAngVel		New angular velocity to apply to body, in radians per second.
@param bAddToCurrent	If true, NewAngVel is added to the existing angular velocity of the body.
@param BoneName			If a SkeletalMeshComponent, name of body to modify angular velocity of. 'None' indicates root body.
```

<a id="sym-1287361"></a>

## UPrimitiveComponent::SetPhysicsAngularVelocityInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1871 · function

```
void UPrimitiveComponent::SetPhysicsAngularVelocityInDegrees(FVector NewAngVel,bool bAddToCurrent=false,FName BoneName=NAME_None)
```

AST · строки 1871–1874

```
1873 Вызывает SetPhysicsAngularVelocityInRadians(FMath::DegreesToRadians(NewAngVel), bAddToCurrent, BoneName)
```

<a id="sym-1287362"></a>

## UPrimitiveComponent::SetPhysicsMaxAngularVelocityInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1884 · function

```
void UPrimitiveComponent::SetPhysicsMaxAngularVelocityInDegrees(float NewMaxAngVel,bool bAddToCurrent=false,FName BoneName=NAME_None)
```

AST · строки 1884–1887

```
1886 Вызывает SetPhysicsMaxAngularVelocityInRadians(FMath::DegreesToRadians(NewMaxAngVel), bAddToCurrent, BoneName)
```

<a id="sym-1287363"></a>

## UPrimitiveComponent::SetPhysicsMaxAngularVelocityInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1897 · prototype

```
void UPrimitiveComponent::SetPhysicsMaxAngularVelocityInRadians(float NewMaxAngVel,bool bAddToCurrent=false,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347071)

Комментарий исходника

```
Set the maximum angular velocity of a single body.

@param NewMaxAngVel		New maximum angular velocity to apply to body, in radians per second.
@param bAddToCurrent	If true, NewMaxAngVel is added to the existing maximum angular velocity of the body.
@param BoneName			If a SkeletalMeshComponent, name of body to modify maximum angular velocity of. 'None' indicates root body.
```

<a id="sym-1287364"></a>

## UPrimitiveComponent::GetPhysicsAngularVelocityInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1904 · function

```
FVector UPrimitiveComponent::GetPhysicsAngularVelocityInDegrees(FName BoneName=NAME_None) const
```

AST · строки 1904–1907

```
1906 Возвращает FMath::RadiansToDegrees(GetPhysicsAngularVelocityInRadians(BoneName))
```

<a id="sym-1287365"></a>

## UPrimitiveComponent::GetPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1914 · prototype

```
FVector UPrimitiveComponent::GetPhysicsAngularVelocityInRadians(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347072)

Комментарий исходника

```
Get the angular velocity of a single body, in radians per second. 
@param BoneName			If a SkeletalMeshComponent, name of body to get velocity of. 'None' indicates root body.
```

<a id="sym-1287366"></a>

## UPrimitiveComponent::GetCenterOfMass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1922 · prototype

```
FVector UPrimitiveComponent::GetCenterOfMass(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347073)

Комментарий исходника

```
Get the center of mass of a single body. In the case of a welded body this will return the center of mass of the entire welded body (including its parent and children)
  Objects that are not simulated return (0,0,0) as they do not have COM
@param BoneName			If a SkeletalMeshComponent, name of body to get center of mass of. 'None' indicates root body.
```

<a id="sym-1287367"></a>

## UPrimitiveComponent::SetCenterOfMass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1931 · prototype

```
void UPrimitiveComponent::SetCenterOfMass(FVector CenterOfMassOffset,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347074)

Комментарий исходника

```
Set the center of mass of a single body. This will offset the physx-calculated center of mass.
Note that in the case where multiple bodies are attached together, the center of mass will be set for the entire group.
@param CenterOfMassOffset		User specified offset for the center of mass of this object, from the calculated location.
@param BoneName			If a SkeletalMeshComponent, name of body to set center of mass of. 'None' indicates root body.
```

<a id="sym-1287368"></a>

## UPrimitiveComponent::WakeRigidBody

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1938 · prototype

```
void UPrimitiveComponent::WakeRigidBody(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347079)

Комментарий исходника

```
'Wake' physics simulation for a single body.
@param	BoneName	If a SkeletalMeshComponent, name of body to wake. 'None' indicates root body.
```

<a id="sym-1287369"></a>

## UPrimitiveComponent::PutRigidBodyToSleep

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1945 · prototype

```
void UPrimitiveComponent::PutRigidBodyToSleep(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347109)

Комментарий исходника

```
Force a single body back to sleep. 
@param	BoneName	If a SkeletalMeshComponent, name of body to put to sleep. 'None' indicates root body.
```

<a id="sym-1287370"></a>

## UPrimitiveComponent::SetNotifyRigidBodyCollision

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1949 · prototype

```
void UPrimitiveComponent::SetNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347114)

Комментарий исходника

```
Changes the value of bNotifyRigidBodyCollision
```

<a id="sym-1287371"></a>

## UPrimitiveComponent::SetOwnerNoSee

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1953 · prototype

```
void UPrimitiveComponent::SetOwnerNoSee(bool bNewOwnerNoSee)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321630)

Комментарий исходника

```
Changes the value of bOwnerNoSee.
```

<a id="sym-1287372"></a>

## UPrimitiveComponent::SetOnlyOwnerSee

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1957 · prototype

```
void UPrimitiveComponent::SetOnlyOwnerSee(bool bNewOnlyOwnerSee)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321631)

Комментарий исходника

```
Changes the value of bOnlyOwnerSee.
```

<a id="sym-1287373"></a>

## UPrimitiveComponent::SetVisibleInRayTracing

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1961 · prototype

```
void UPrimitiveComponent::SetVisibleInRayTracing(bool bNewVisibleInRayTracing)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321638)

Комментарий исходника

```
Changes the value of bIsVisibleInRayTracing.
```

<a id="sym-1287374"></a>

## UPrimitiveComponent::SetCastShadow

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1965 · prototype

```
void UPrimitiveComponent::SetCastShadow(bool NewCastShadow)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321639)

Комментарий исходника

```
Changes the value of CastShadow.
```

<a id="sym-1287375"></a>

## UPrimitiveComponent::SetEmissiveLightSource

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1969 · prototype

```
void UPrimitiveComponent::SetEmissiveLightSource(bool NewEmissiveLightSource)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321640)

Комментарий исходника

```
Changes the value of EmissiveLightSource.
```

<a id="sym-1287376"></a>

## UPrimitiveComponent::SetCastHiddenShadow

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1973 · prototype

```
void UPrimitiveComponent::SetCastHiddenShadow(bool NewCastHiddenShadow)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321641)

Комментарий исходника

```
Changes the value of CastHiddenShadow.
```

<a id="sym-1287377"></a>

## UPrimitiveComponent::SetCastInsetShadow

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1977 · prototype

```
void UPrimitiveComponent::SetCastInsetShadow(bool bInCastInsetShadow)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321642)

Комментарий исходника

```
Changes the value of CastInsetShadow.
```

<a id="sym-1287378"></a>

## UPrimitiveComponent::SetCastContactShadow

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1981 · prototype

```
void UPrimitiveComponent::SetCastContactShadow(bool bInCastContactShadow)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321643)

Комментарий исходника

```
Changes the value of bCastContactShadow.
```

<a id="sym-1287379"></a>

## UPrimitiveComponent::SetLightAttachmentsAsGroup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1985 · prototype

```
void UPrimitiveComponent::SetLightAttachmentsAsGroup(bool bInLightAttachmentsAsGroup)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321644)

Комментарий исходника

```
Changes the value of LightAttachmentsAsGroup.
```

<a id="sym-1287380"></a>

## UPrimitiveComponent::SetExcludeFromLightAttachmentGroup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1989 · prototype

```
void UPrimitiveComponent::SetExcludeFromLightAttachmentGroup(bool bInExcludeFromLightAttachmentGroup)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321645)

Комментарий исходника

```
Changes the value of ExcludeFromLightAttachmentGroup.
```

<a id="sym-1287381"></a>

## UPrimitiveComponent::SetSingleSampleShadowFromStationaryLights

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1993 · prototype

```
void UPrimitiveComponent::SetSingleSampleShadowFromStationaryLights(bool bNewSingleSampleShadowFromStationaryLights)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321646)

Комментарий исходника

```
Changes the value of bSingleSampleShadowFromStationaryLights.
```

<a id="sym-1287382"></a>

## UPrimitiveComponent::SetTranslucentSortPriority

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 1997 · prototype

```
void UPrimitiveComponent::SetTranslucentSortPriority(int32 NewTranslucentSortPriority)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321647)

Комментарий исходника

```
Changes the value of TranslucentSortPriority.
```

<a id="sym-1287383"></a>

## UPrimitiveComponent::SetTranslucencySortDistanceOffset

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2001 · prototype

```
void UPrimitiveComponent::SetTranslucencySortDistanceOffset(float NewTranslucencySortDistanceOffset)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321649)

Комментарий исходника

```
Changes the value of TranslucencySortDistanceOffset.
```

<a id="sym-1287384"></a>

## UPrimitiveComponent::SetAffectDistanceFieldLighting

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2005 · prototype

```
void UPrimitiveComponent::SetAffectDistanceFieldLighting(bool NewAffectDistanceFieldLighting)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321648)

Комментарий исходника

```
Changes the value of Affect Distance Field Lighting
```

<a id="sym-1287385"></a>

## UPrimitiveComponent::SetReceivesDecals

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2009 · prototype

```
void UPrimitiveComponent::SetReceivesDecals(bool bNewReceivesDecals)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321650)

Комментарий исходника

```
Changes the value of bReceivesDecals.
```

<a id="sym-1287386"></a>

## UPrimitiveComponent::SetHoldout

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2013 · prototype

```
void UPrimitiveComponent::SetHoldout(bool bNewHoldout)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321651)

Комментарий исходника

```
Changes the value of bHoldout
```

<a id="sym-1287387"></a>

## UPrimitiveComponent::SetAffectDynamicIndirectLighting

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2017 · prototype

```
void UPrimitiveComponent::SetAffectDynamicIndirectLighting(bool bNewAffectDynamicIndirectLighting)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321652)

Комментарий исходника

```
Changes the value of bAffectDynamicIndirectLighting
```

<a id="sym-1287388"></a>

## UPrimitiveComponent::SetAffectIndirectLightingWhileHidden

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2021 · prototype

```
void UPrimitiveComponent::SetAffectIndirectLightingWhileHidden(bool bNewAffectIndirectLightingWhileHidden)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321653)

Комментарий исходника

```
Changes the value of bAffectIndirectLightingWhileHidden
```

<a id="sym-1287389"></a>

## UPrimitiveComponent::SetCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2026 · prototype

```
void UPrimitiveComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347139)

Комментарий исходника

```
Controls what kind of collision is enabled for this body
```

<a id="sym-1287390"></a>

## UPrimitiveComponent::SetCollisionProfileName

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2036 · prototype

```
void UPrimitiveComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347140)

Комментарий исходника

```
Set Collision Profile Name
This function is called by constructors when they set ProfileName
This will change current CollisionProfileName to be this, and overwrite Collision Setting

@param InCollisionProfileName : New Profile Name
```

<a id="sym-1287391"></a>

## UPrimitiveComponent::GetCollisionProfileName

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2040 · prototype

```
FName UPrimitiveComponent::GetCollisionProfileName() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347141)

Комментарий исходника

```
Get the collision profile name
```

<a id="sym-1287392"></a>

## UPrimitiveComponent::SetCollisionObjectType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2047 · prototype

```
void UPrimitiveComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347135)

Комментарий исходника

```
Changes the collision channel that this object uses when it moves
@param      Channel     The new channel for this component to use
```

<a id="sym-1287393"></a>

## UPrimitiveComponent::K2_LineTraceComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2057 · prototype

```
bool UPrimitiveComponent::K2_LineTraceComponent(FVector TraceStart,FVector TraceEnd,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347144)

Комментарий исходника

```
Perform a line trace against a single component
@param TraceStart The start of the trace in world-space
@param TraceEnd The end of the trace in world-space
@param bTraceComplex Whether or not to trace the complex physics representation or just the simple representation
@param bShowTrace Whether or not to draw the trace in the world (for debugging)
@param bPersistentShowTrace Whether or not to make the debugging draw stay in the world permanently
```

<a id="sym-1287394"></a>

## UPrimitiveComponent::K2_SphereTraceComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2068 · prototype

```
bool UPrimitiveComponent::K2_SphereTraceComponent(FVector TraceStart,FVector TraceEnd,float SphereRadius,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347145)

Комментарий исходника

```
Perform a sphere trace against a single component
@param TraceStart The start of the trace in world-space
@param TraceEnd The end of the trace in world-space
@param SphereRadius Radius of the sphere to trace against the component
@param bTraceComplex Whether or not to trace the complex physics representation or just the simple representation
@param bShowTrace Whether or not to draw the trace in the world (for debugging)
@param bPersistentShowTrace Whether or not to make the debugging draw stay in the world permanently
```

<a id="sym-1287395"></a>

## UPrimitiveComponent::K2_BoxOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2078 · prototype

```
bool UPrimitiveComponent::K2_BoxOverlapComponent(FVector InBoxCentre,const FBox InBox,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347146)

Комментарий исходника

```
Perform a box overlap against a single component as an AABB (No rotation)
@param InBoxCentre The centre of the box to overlap with the component
@param InBox Description of the box to use in the overlap
@param bTraceComplex Whether or not to trace the complex physics representation or just the simple representation
@param bShowTrace Whether or not to draw the trace in the world (for debugging)
@param bPersistentShowTrace Whether or not to make the debugging draw stay in the world permanently
```

<a id="sym-1287396"></a>

## UPrimitiveComponent::K2_SphereOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2088 · prototype

```
bool UPrimitiveComponent::K2_SphereOverlapComponent(FVector InSphereCentre,float InSphereRadius,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347147)

Комментарий исходника

```
Perform a sphere overlap against a single component
@param InSphereCentre The centre of the sphere to overlap with the component
@param InSphereRadius The Radius of the sphere to overlap with the component
@param bTraceComplex Whether or not to trace the complex physics representation or just the simple representation
@param bShowTrace Whether or not to draw the trace in the world (for debugging)
@param bPersistentShowTrace Whether or not to make the debugging draw stay in the world permanently
```

<a id="sym-1287397"></a>

## UPrimitiveComponent::SetRenderCustomDepth

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2092 · prototype

```
void UPrimitiveComponent::SetRenderCustomDepth(bool bValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321798)

Комментарий исходника

```
Sets the bRenderCustomDepth property and marks the render state dirty.
```

<a id="sym-1287398"></a>

## UPrimitiveComponent::SetCustomDepthStencilValue

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2096 · prototype

```
void UPrimitiveComponent::SetCustomDepthStencilValue(int32 Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321799)

Комментарий исходника

```
Sets the CustomDepth stencil value (0 - 255) and marks the render state dirty.
```

<a id="sym-1287399"></a>

## UPrimitiveComponent::SetCustomDepthStencilWriteMask

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2100 · prototype

```
void UPrimitiveComponent::SetCustomDepthStencilWriteMask(ERendererStencilMask WriteMaskBit)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321800)

Комментарий исходника

```
Sets the CustomDepth stencil write mask and marks the render state dirty.
```

<a id="sym-1287400"></a>

## UPrimitiveComponent::SetRenderInMainPass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2104 · prototype

```
void UPrimitiveComponent::SetRenderInMainPass(bool bValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321801)

Комментарий исходника

```
Sets bRenderInMainPass property and marks the render state dirty.
```

<a id="sym-1287401"></a>

## UPrimitiveComponent::SetRenderInDepthPass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2108 · prototype

```
void UPrimitiveComponent::SetRenderInDepthPass(bool bValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321802)

Комментарий исходника

```
Sets bRenderInDepthPass property and marks the render state dirty.
```

<a id="sym-1287402"></a>

## UPrimitiveComponent::SetVisibleInSceneCaptureOnly

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2112 · prototype

```
void UPrimitiveComponent::SetVisibleInSceneCaptureOnly(bool bValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321803)

Комментарий исходника

```
Sets bVisibleInSceneCaptureOnly property and marks the render state dirty.
```

<a id="sym-1287403"></a>

## UPrimitiveComponent::SetHiddenInSceneCapture

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2116 · prototype

```
void UPrimitiveComponent::SetHiddenInSceneCapture(bool bValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321804)

Комментарий исходника

```
Sets bHideInSceneCapture property and marks the render state dirty.
```

<a id="sym-1287404"></a>

## UPrimitiveComponent::SetFirstPersonPrimitiveType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2120 · prototype

```
void UPrimitiveComponent::SetFirstPersonPrimitiveType(EFirstPersonPrimitiveType Value)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321805)

Комментарий исходника

```
Sets FirstPersonPrimitiveType property and marks the render state dirty.
```

<a id="sym-1287405"></a>

## UPrimitiveComponent::GetSceneProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2132 · function

```
FPrimitiveSceneProxy * UPrimitiveComponent::GetSceneProxy() const
```

AST · строки 2132–2132

```
2132 Вызывает check(SceneProxy == SceneData.SceneProxy)
2132 Возвращает SceneData.SceneProxy
```

<a id="sym-1287406"></a>

## UPrimitiveComponent::AssignSceneProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2134 · prototype

```
void UPrimitiveComponent::AssignSceneProxy(FPrimitiveSceneProxy * SceneProxy)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321835)

<a id="sym-1287407"></a>

## UPrimitiveComponent::ReleaseSceneProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2135 · prototype

```
void UPrimitiveComponent::ReleaseSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321837)

<a id="sym-1287408"></a>

## UPrimitiveComponent::IsAlwaysVisible

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2138 · function

```
bool UPrimitiveComponent::IsAlwaysVisible() const
```

AST · строки 2138–2138

```
2138 Возвращает SceneData.bAlwaysVisible
```

<a id="sym-1287409"></a>

## UPrimitiveComponent::AllowHLODLevelsExclusion

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2150 · prototype

```
bool UPrimitiveComponent::AllowHLODLevelsExclusion() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321808)

Комментарий исходника

```
Returns true if component can be excluded from specific HLOD levels
```

<a id="sym-1287410"></a>

## UPrimitiveComponent::SetLODParentPrimitive

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2155 · prototype

```
void UPrimitiveComponent::SetLODParentPrimitive(UPrimitiveComponent * InLODParentPrimitive)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321806)

Комментарий исходника

```
Set the LOD parent component
```

<a id="sym-1287411"></a>

## UPrimitiveComponent::GetLODParentPrimitive

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2158 · prototype

```
UPrimitiveComponent * UPrimitiveComponent::GetLODParentPrimitive() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321809)

Комментарий исходника

```
Gets the LOD Parent, which is used to compute visibility when hierarchical LOD is enabled
```

<a id="sym-1287412"></a>

## UPrimitiveComponent::ShouldGenerateAutoLOD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2162 · prototype

```
const bool UPrimitiveComponent::ShouldGenerateAutoLOD(const int32 HierarchicalLevelIndex) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321828)

Комментарий исходника

```
This function is used to create hierarchical LOD for the level. You can decide to opt out if you don't want.
```

<a id="sym-1287413"></a>

## UPrimitiveComponent::ShouldRenderSelected

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2165 · prototype

```
bool UPrimitiveComponent::ShouldRenderSelected() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321636)

Комментарий исходника

```
Return true if the owner is selected and this component is selectable
```

<a id="sym-1287414"></a>

## UPrimitiveComponent::GetLevelInstanceEditingState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2168 · prototype

```
bool UPrimitiveComponent::GetLevelInstanceEditingState() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321637)

Комментарий исходника

```
Returns true if the owning actor is part of a level instance which is being edited.
```

<a id="sym-1287415"></a>

## UPrimitiveComponent::IsComponentIndividuallySelected

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2171 · prototype

```
bool UPrimitiveComponent::IsComponentIndividuallySelected() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321635)

Комментарий исходника

```
Component is directly selected in the editor separate from its parent actor
```

<a id="sym-1287416"></a>

## UPrimitiveComponent::HasStaticLighting

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2174 · prototype

```
bool UPrimitiveComponent::HasStaticLighting() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321561)

Комментарий исходника

```
Return True if a primitive's parameters as well as its position is static during gameplay, and can thus use static lighting.
```

<a id="sym-1287417"></a>

## UPrimitiveComponent::CanSkipGetTextureStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2177 · prototype

```
bool UPrimitiveComponent::CanSkipGetTextureStreamingRenderAssetInfo() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321618)

Комментарий исходника

```
Return true if primitive can skip getting texture streaming render asset info.
```

<a id="sym-1287418"></a>

## UPrimitiveComponent::GetStreamingScale

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2179 · function

```
float UPrimitiveComponent::GetStreamingScale() const
```

AST · строки 2179–2179

```
2179 Возвращает 1.f
```

<a id="sym-1287419"></a>

## UPrimitiveComponent::HasValidSettingsForStaticLighting

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2182 · function

```
bool UPrimitiveComponent::HasValidSettingsForStaticLighting(bool bOverlookInvalidComponents) const
```

Возвращает результат HasStaticLighting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2182–2185

```
2184 Возвращает HasStaticLighting()
```

<a id="sym-1287420"></a>

## UPrimitiveComponent::UsesOnlyUnlitMaterials

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2188 · prototype

```
bool UPrimitiveComponent::UsesOnlyUnlitMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321554)

Комментарий исходника

```
Returns true if only unlit materials are used for rendering, false otherwise.
```

<a id="sym-1287421"></a>

## UPrimitiveComponent::GetLightMapResolution

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2198 · prototype

```
bool UPrimitiveComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321555)

Комментарий исходника

```
Returns the lightmap resolution used for this primitive instance in the case of it supporting texture light/ shadow maps.
0 if not supported or no static shadowing.

@param	Width	[out]	Width of light/shadow map
@param	Height	[out]	Height of light/shadow map
@return	bool			true if LightMap values are padded, false if not
```

<a id="sym-1287422"></a>

## UPrimitiveComponent::GetStaticLightMapResolution

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2206 · function

```
int32 UPrimitiveComponent::GetStaticLightMapResolution() const
```

AST · строки 2206–2206

```
2206 Возвращает 0
```

<a id="sym-1287423"></a>

## UPrimitiveComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2216 · prototype

```
void UPrimitiveComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321558)

Комментарий исходника

```
Returns the light and shadow map memory for this primitive in its out variables.

Shadow map memory usage is per light whereof lightmap data is independent of number of lights, assuming at least one.

@param [out] LightMapMemoryUsage		Memory usage in bytes for light map (either texel or vertex) data
@param [out]	ShadowMapMemoryUsage	Memory usage in bytes for shadow map (either texel or vertex) data
```

<a id="sym-1287424"></a>

## UPrimitiveComponent::GetStaticLightingInfo

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2225 · function

```
void UPrimitiveComponent::GetStaticLightingInfo(struct FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<class ULightComponent * > & InRelevantLights,const class FLightingBuildOptions & Options)
```

AST · строки 2225–2225

```
2225 Пустое тело функции.
```

<a id="sym-1287425"></a>

## UPrimitiveComponent::AddMapBuildDataGUIDs

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2228 · function

```
void UPrimitiveComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

AST · строки 2228–2228

```
2228 Пустое тело функции.
```

<a id="sym-1287426"></a>

## UPrimitiveComponent::RemapActorTextureStreamingBuiltDataToLevel

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2234 · function

```
bool UPrimitiveComponent::RemapActorTextureStreamingBuiltDataToLevel(const class UActorTextureStreamingBuildDataComponent * InActorTextureBuildData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2234–2234

```
2234 Возвращает false
```

<a id="sym-1287427"></a>

## UPrimitiveComponent::ComputeHashTextureStreamingBuiltData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2237 · function

```
uint32 UPrimitiveComponent::ComputeHashTextureStreamingBuiltData() const
```

AST · строки 2237–2237

```
2237 Возвращает 0
```

<a id="sym-1287428"></a>

## UPrimitiveComponent::GetStaticLightingType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2245 · function

```
ELightMapInteractionType UPrimitiveComponent::GetStaticLightingType() const
```

AST · строки 2245–2245

```
2245 Возвращает LMIT_None
```

<a id="sym-1287429"></a>

## UPrimitiveComponent::GetStreamableNaniteAsset

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2250 · prototype

```
UStreamableRenderAsset * UPrimitiveComponent::GetStreamableNaniteAsset() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321562)

Комментарий исходника

```
Returns the streamable Nanite asset owned by this primitive.
```

<a id="sym-1287430"></a>

## UPrimitiveComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2257 · prototype

```
void UPrimitiveComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321563)

Комментарий исходника

```
Enumerates the streaming textures/meshes used by the primitive.
@param LevelContext - Level scope context used to process texture streaming build data.
@param OutStreamingRenderAssets - Upon return, contains a list of the streaming textures/meshes used by the primitive.
```

<a id="sym-1287431"></a>

## UPrimitiveComponent::GetStreamingRenderAssetInfoWithNULLRemoval

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2264 · prototype

```
void UPrimitiveComponent::GetStreamingRenderAssetInfoWithNULLRemoval(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321566)

Комментарий исходника

```
Call GetStreamingRenderAssetInfo and remove the elements with a NULL texture
@param OutStreamingRenderAssets - Upon return, contains a list of the non-null streaming textures or meshes used by the primitive.
```

<a id="sym-1287432"></a>

## UPrimitiveComponent::BuildTextureStreamingData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2275 · prototype

```
bool UPrimitiveComponent::BuildTextureStreamingData(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321565)

Комментарий исходника

```
Update the streaming data of this component.

@param	BuildType		[in]		The type of build. Affects what the build is allowed to do.
@param	QualityLevel	[in]		The quality level being used in the texture streaming build.
@param	FeatureLevel	[in]		The feature level being used in the texture streaming build.
@param	DependentResources [out]	The resource the build depends on.
@return								Returns false if some data needs rebuild but couldn't be rebuilt (because of the build type).
```

<a id="sym-1287433"></a>

## UPrimitiveComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2286 · prototype

```
bool UPrimitiveComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321564)

Комментарий исходника

```
Component type implementation of updating the streaming data of this component.

@param	BuildType		[in]		The type of build. Affects what the build is allowed to do.
@param	QualityLevel	[in]		The quality level being used in the texture streaming build.
@param	FeatureLevel	[in]		The feature level being used in the texture streaming build.
@param	DependentResources [out]	The resource the build depends on.
@return								Returns false if some data needs rebuild but couldn't be rebuilt (because of the build type).
```

<a id="sym-1287434"></a>

## UPrimitiveComponent::GetStaticDepthPriorityGroup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2293 · function

```
ESceneDepthPriorityGroup UPrimitiveComponent::GetStaticDepthPriorityGroup() const
```

AST · строки 2293–2293

```
2293 Возвращает DepthPriorityGroup
```

<a id="sym-1287435"></a>

## UPrimitiveComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2300 · function

```
void UPrimitiveComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

AST · строки 2300–2300

```
2300 Пустое тело функции.
```

<a id="sym-1287436"></a>

## UPrimitiveComponent::GetUsedTextures

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2308 · prototype

```
void UPrimitiveComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321567)

Комментарий исходника

```
Returns the material textures used to render this primitive for the given platform.
Internally calls GetUsedMaterials() and GetUsedTextures() for each material.

@param OutTextures	[out] The list of used textures.
```

<a id="sym-1287437"></a>

## UPrimitiveComponent::GetBodySetup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2311 · function

```
class:UBodySetup * UPrimitiveComponent::GetBodySetup()
```

AST · строки 2311–2311

```
2311 Возвращает NULL
```

<a id="sym-1287438"></a>

## UPrimitiveComponent::SyncComponentToRBPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2314 · prototype

```
void UPrimitiveComponent::SyncComponentToRBPhysics()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347117)

Комментарий исходника

```
Move this component to match the physics rigid body pose. Note, a warning will be generated if you call this function on a component that is attached to something
```

<a id="sym-1287439"></a>

## UPrimitiveComponent::GetRenderMatrix

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2322 · prototype

```
FMatrix UPrimitiveComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321600)

Комментарий исходника

```
Returns the matrix that should be used to render this component. 
Allows component class to perform graphical distortion to the component not supported by an FTransform 
NOTE: When overriding this method to alter the transform used for rendering it is typically neccessary to also implement USceneComponent::UpdateBounds.
      Otherwise the Local bounds will not match the world space bounds, causing incorrect culling.
```

<a id="sym-1287440"></a>

## UPrimitiveComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2326 · prototype

```
int32 UPrimitiveComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321679)

Комментарий исходника

```
Return number of material elements in this primitive
```

<a id="sym-1287441"></a>

## UPrimitiveComponent::GetBodyInstance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2337 · prototype

```
FBodyInstance * UPrimitiveComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347128)

Комментарий исходника

```
Returns BodyInstance of the component.

@param BoneName				Used to get body associated with specific bone. NAME_None automatically gets the root most body
@param bGetWelded				If the component has been welded to another component and bGetWelded is true we return the single welded BodyInstance that is used in the simulation
@param Index					Index used in Components with multiple body instances

@return		Returns the BodyInstance based on various states (does component have multiple bodies? Is the body welded to another body?)
```

<a id="sym-1287442"></a>

## UPrimitiveComponent::GetBodyInstanceAsyncPhysicsTickHandle

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2349 · prototype

```
FBodyInstanceAsyncPhysicsTickHandle UPrimitiveComponent::GetBodyInstanceAsyncPhysicsTickHandle(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=-1) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347129)

Комментарий исходника

```
Returns BodyInstanceAsyncPhysicsTickHandle of the component. For use in the Async Physics Tick event

@param BoneName				Used to get body associated with specific bone. NAME_None automatically gets the root most body
@param bGetWelded				If the component has been welded to another component and bGetWelded is true we return the single welded BodyInstance that is used in the simulation
@param Index					Index used in Components with multiple body instances

@return		Returns the BodyInstanceAsyncPhysicsTickHandle based on various states (does component have multiple bodies? Is the body welded to another body?)
```

<a id="sym-1287443"></a>

## UPrimitiveComponent::GetSquaredDistanceToCollision

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2360 · prototype

```
bool UPrimitiveComponent::GetSquaredDistanceToCollision(const FVector & Point,float & OutSquaredDistance,FVector & OutClosestPointOnCollision) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347130)

Комментарий исходника

```
Returns The square of the distance to closest Body Instance surface. 

@param Point				World 3D vector
@param OutSquaredDistance The squared distance to closest Body Instance surface. 0 if inside of the body
@param OutPointOnBody	Point on the surface of collision closest to Point

@return		true if a distance to the body was found and OutDistanceSquared has been populated
```

<a id="sym-1287444"></a>

## UPrimitiveComponent::GetDistanceToCollision

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2371 · function

```
float UPrimitiveComponent::GetDistanceToCollision(const FVector & Point,FVector & ClosestPointOnCollision) const
```

AST · строки 2371–2375

```
2373 Объявляет — float DistanceSqr = -1.f;
2374 Возвращает (GetSquaredDistanceToCollision(Point, DistanceSqr, ClosestPointOnCollision) ? FMath::Sqrt(DistanceSqr) : -1.f)
```

<a id="sym-1287445"></a>

## UPrimitiveComponent::GetClosestPointOnCollision

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2389 · prototype

```
float UPrimitiveComponent::GetClosestPointOnCollision(const FVector & Point,FVector & OutPointOnBody,FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347131)

Комментарий исходника

```
Returns the distance and closest point to the collision surface.
Component must have simple collision to be queried for closest point.

@param Point				World 3D vector
@param OutPointOnBody		Point on the surface of collision closest to Point
@param BoneName			If a SkeletalMeshComponent, name of body to set center of mass of. 'None' indicates root body.

@return		Success if returns > 0.f, if returns 0.f, it is either not convex or inside of the point
			If returns < 0.f, this primitive does not have collsion
```

<a id="sym-1287446"></a>

## UPrimitiveComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2395 · function

```
FPrimitiveSceneProxy * UPrimitiveComponent::CreateSceneProxy()
```

AST · строки 2395–2398

```
2397 Возвращает NULL
```

<a id="sym-1287447"></a>

## UPrimitiveComponent::CreateMeshHitProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2405 · function

```
HHitProxy * UPrimitiveComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2405–2408

```
2407 Возвращает nullptr
```

<a id="sym-1287448"></a>

## UPrimitiveComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2415 · function

```
bool UPrimitiveComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2415–2418

```
2417 Возвращает false
```

<a id="sym-1287449"></a>

## UPrimitiveComponent::IsZeroExtent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2424 · function

```
bool UPrimitiveComponent::IsZeroExtent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2424–2427

```
2426 Возвращает false
```

<a id="sym-1287450"></a>

## UPrimitiveComponent::RecreateInstanceBody

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2430 · prototype

```
void UPrimitiveComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321613)

Комментарий исходника

```
Called when the CollisionEnabled of the BodyInstance is changed.
```

<a id="sym-1287451"></a>

## UPrimitiveComponent::ReceiveComponentDamage

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2433 · prototype

```
void UPrimitiveComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321614)

Комментарий исходника

```
Event called when a component is 'damaged', allowing for component class specific behaviour
```

<a id="sym-1287452"></a>

## UPrimitiveComponent::WeldTo

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2448 · prototype

```
void UPrimitiveComponent::WeldTo(class USceneComponent * InParent,FName InSocketName=NAME_None,bool bWeldToKinematicParent=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347123)

Комментарий исходника

```
Welds this component to another scene component, optionally at a named socket. Component is automatically attached if not already
Welding allows the child physics object to become physically connected to its parent. This is useful for creating compound rigid bodies with correct mass distribution.
  @param InParent the component to be physically attached to
  @param InSocketName optional socket to attach component to
@param bWeldToKinematicParent if true, children will be welded onto the parent even if the parent is kinematic (default false)

By default if the root is kinematic then the welded bodies are set to kinematic rather than actually welded. This is beneficial if
the actor is not moved very often or only contains a few welded shapes. However it can be expensive to move a kinematic actor
that contains a large number of (unwelded) kinematic children, in which case you can setting bWeldToKinematicParent to true to generate
a welded kinematic actor. There is no real benefit to welding if the actor does not move and, since the initial weld cost is fairly high,
you generally would not enable welding on all kinematics in the world if you have a lot of them.
```

<a id="sym-1287453"></a>

## UPrimitiveComponent::WeldToImplementation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2456 · prototype

```
bool UPrimitiveComponent::WeldToImplementation(USceneComponent * InParent,FName ParentSocketName=NAME_None,bool bWeldSimulatedChild=true,bool bWeldToKinematicParent=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347121)

Комментарий исходника

```
Does the actual work for welding.
@param bWeldSimulatedChild if true, simulated children will be welded onto the parent (default true)
@param bWeldToKinematicParent if true, children will be welded onto the parent even if the parent is kinematic (default false)
@return true if did a true weld of shapes, meaning body initialization is not needed
```

<a id="sym-1287454"></a>

## UPrimitiveComponent::UnWeldFromParent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2461 · prototype

```
void UPrimitiveComponent::UnWeldFromParent()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347124)

Комментарий исходника

```
UnWelds this component from its parent component. Attachment is maintained (DetachFromParent automatically unwelds)
```

<a id="sym-1287455"></a>

## UPrimitiveComponent::UnWeldChildren

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2466 · prototype

```
void UPrimitiveComponent::UnWeldChildren()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347127)

Комментарий исходника

```
Unwelds the children of this component. Attachment is maintained
```

<a id="sym-1287456"></a>

## UPrimitiveComponent::GetWeldedBodies

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2471 · prototype

```
void UPrimitiveComponent::GetWeldedBodies(TArray<FBodyInstance * > & OutWeldedBodies,TArray<FName> & OutLabels,bool bIncludingAutoWeld=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347119)

Комментарий исходника

```
Adds the bodies that are currently welded to the OutWeldedBodies array
```

<a id="sym-1287457"></a>

## UPrimitiveComponent::IsWelded

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2474 · prototype

```
bool UPrimitiveComponent::IsWelded() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321586)

Комментарий исходника

```
Whether the component has been welded to another simulating component
```

<a id="sym-1287458"></a>

## UPrimitiveComponent::GetComponentTransformFromBodyInstance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2485 · prototype

```
FTransform UPrimitiveComponent::GetComponentTransformFromBodyInstance(FBodyInstance * UseBI)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347116)

Комментарий исходника

```
Called to get the Component To World Transform from the Root BodyInstance
This needs to be virtual since SkeletalMeshComponent Root has to undo its own transform
Without this, the root LocalToAtom is overridden by physics simulation, causing kinematic velocity to 
accelerate simulation

@param : UseBI - root body instance
@return : New GetComponentTransform() to use
```

<a id="sym-1287459"></a>

## UPrimitiveComponent::IsShown

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2492 · prototype

```
bool UPrimitiveComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321757)

Комментарий исходника

```
Would this primitive be shown with these rendering flags.

@Note: Currently this only implemented properly for the editor selectable primitives.
```

<a id="sym-1287460"></a>

## UPrimitiveComponent::SupportsWorldPositionOffsetVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2495 · function

```
bool UPrimitiveComponent::SupportsWorldPositionOffsetVelocity() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2495–2495

```
2495 Возвращает true
```

<a id="sym-1287461"></a>

## UPrimitiveComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2508 · prototype

```
bool UPrimitiveComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321758)

Комментарий исходника

```
Determines whether the supplied bounding box intersects with the component.
Used by the editor in orthographic viewports.

@param	InSelBBox						Bounding box to test against
@param	bConsiderOnlyBSP				If only BSP geometry should be tested
@param	bMustEncompassEntireComponent	Whether the component bounding box must lay wholly within the supplied bounding box

@return	true if the supplied bounding box is determined to intersect the component (partially or wholly)
```

<a id="sym-1287462"></a>

## UPrimitiveComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2520 · prototype

```
bool UPrimitiveComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321759)

Комментарий исходника

```
Determines whether the supplied frustum intersects with the component.
Used by the editor in perspective viewports.

@param	InFrustum						Frustum to test against
@param	bConsiderOnlyBSP				If only BSP geometry should be tested
@param	bMustEncompassEntireComponent	Whether the component bounding box must lay wholly within the supplied bounding box

@return	true if the supplied bounding box is determined to intersect the component (partially or wholly)
```

<a id="sym-1287463"></a>

## UPrimitiveComponent::SupportsStaticLighting

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2529 · function

```
bool UPrimitiveComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2529–2532

```
2531 Возвращает false
```

<a id="sym-1287464"></a>

## UPrimitiveComponent::SendRenderDebugPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2537 · prototype

```
void UPrimitiveComponent::SendRenderDebugPhysics(FPrimitiveSceneProxy * OverrideSceneProxy=nullptr)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321596)

Комментарий исходника

```
Updates the renderer with the center of mass data
```

<a id="sym-1287465"></a>

## UPrimitiveComponent::BatchSendRenderDebugPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2540 · prototype

```
void UPrimitiveComponent::BatchSendRenderDebugPhysics(TArrayView<UPrimitiveComponent * > InPrimitives)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321598)

Комментарий исходника

```
Only currently used for static mesh primitives, but could eventually be applied to other types
```

<a id="sym-1287466"></a>

## UPrimitiveComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2547 · prototype

```
void UPrimitiveComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321568)

<a id="sym-1287467"></a>

## UPrimitiveComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2548 · prototype

```
void UPrimitiveComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321569)

<a id="sym-1287468"></a>

## UPrimitiveComponent::OnRegister

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2549 · prototype

```
void UPrimitiveComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321570)

<a id="sym-1287469"></a>

## UPrimitiveComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2550 · prototype

```
void UPrimitiveComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321571)

<a id="sym-1287470"></a>

## UPrimitiveComponent::PostRename

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2551 · prototype

```
void UPrimitiveComponent::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321836)

<a id="sym-1287471"></a>

## UPrimitiveComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2552 · prototype

```
void UPrimitiveComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321579)

<a id="sym-1287472"></a>

## UPrimitiveComponent::OnCreatePhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2553 · prototype

```
void UPrimitiveComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321580)

<a id="sym-1287473"></a>

## UPrimitiveComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2554 · prototype

```
void UPrimitiveComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321594)

<a id="sym-1287474"></a>

## UPrimitiveComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2555 · prototype

```
void UPrimitiveComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347142)

<a id="sym-1287475"></a>

## UPrimitiveComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2556 · prototype

```
void UPrimitiveComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321559)

<a id="sym-1287476"></a>

## UPrimitiveComponent::IsEditorOnly

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2557 · prototype

```
bool UPrimitiveComponent::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321560)

<a id="sym-1287477"></a>

## UPrimitiveComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2558 · prototype

```
bool UPrimitiveComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321633)

<a id="sym-1287478"></a>

## UPrimitiveComponent::HasValidPhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2559 · prototype

```
bool UPrimitiveComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321634)

<a id="sym-1287479"></a>

## UPrimitiveComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2560 · prototype

```
TStructOnScope<FActorComponentInstanceData> UPrimitiveComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321577)

<a id="sym-1287480"></a>

## UPrimitiveComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2561 · prototype

```
void UPrimitiveComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321625)

<a id="sym-1287481"></a>

## UPrimitiveComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2563 · prototype

```
void UPrimitiveComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321610)

<a id="sym-1287482"></a>

## UPrimitiveComponent::GetActorDescProperties

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2564 · prototype

```
void UPrimitiveComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321611)

<a id="sym-1287483"></a>

## UPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2569 · prototype

```
void UPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321581)

Комментарий исходника

```
~ Begin IAsyncPhysicsStateProcessor
```

<a id="sym-1287484"></a>

## UPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2570 · prototype

```
void UPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321582)

<a id="sym-1287485"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2571 · prototype

```
bool UPrimitiveComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321591)

<a id="sym-1287486"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2572 · prototype

```
void UPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321590)

<a id="sym-1287487"></a>

## UPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2573 · prototype

```
void UPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321592)

<a id="sym-1287488"></a>

## UPrimitiveComponent::CollectBodySetupsWithPhysicsMeshesToCreate

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2574 · prototype

```
void UPrimitiveComponent::CollectBodySetupsWithPhysicsMeshesToCreate(TSet<UBodySetup * > & OutBodySetups) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321593)

<a id="sym-1287489"></a>

## UPrimitiveComponent::UpdatePhysicsToRBChannels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2579 · prototype

```
void UPrimitiveComponent::UpdatePhysicsToRBChannels()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347151)

Комментарий исходника

```
Internal function that updates physics objects to match the component collision settings.
```

<a id="sym-1287490"></a>

## UPrimitiveComponent::SendPhysicsTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2582 · prototype

```
void UPrimitiveComponent::SendPhysicsTransform(ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321589)

Комментарий исходника

```
Called to send a transform update for this component to the physics engine
```

<a id="sym-1287491"></a>

## UPrimitiveComponent::EnsurePhysicsStateCreated

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2585 · prototype

```
void UPrimitiveComponent::EnsurePhysicsStateCreated()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321583)

Комментарий исходника

```
Ensure physics state created *
```

<a id="sym-1287492"></a>

## UPrimitiveComponent::MarkChildPrimitiveComponentRenderStateDirty

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2588 · prototype

```
void UPrimitiveComponent::MarkChildPrimitiveComponentRenderStateDirty()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321584)

Комментарий исходника

```
Go through attached primitive components and call MarkRenderStateDirty
```

<a id="sym-1287493"></a>

## UPrimitiveComponent::ConditionalNotifyStreamingPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2591 · prototype

```
void UPrimitiveComponent::ConditionalNotifyStreamingPrimitiveUpdated_Concurrent() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321585)

Комментарий исходника

```
Conditionally notify streamers that this primitive has updated its render state
```

<a id="sym-1287494"></a>

## UPrimitiveComponent::Serialize

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2595 · prototype

```
void UPrimitiveComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321601)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1287495"></a>

## UPrimitiveComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2596 · prototype

```
void UPrimitiveComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321615)

<a id="sym-1287496"></a>

## UPrimitiveComponent::PostLoad

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2597 · prototype

```
void UPrimitiveComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321616)

<a id="sym-1287497"></a>

## UPrimitiveComponent::PostDuplicate

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2598 · prototype

```
void UPrimitiveComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321617)

<a id="sym-1287498"></a>

## UPrimitiveComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2599 · prototype

```
void UPrimitiveComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321797)

<a id="sym-1287499"></a>

## UPrimitiveComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2600 · prototype

```
void UPrimitiveComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321621)

<a id="sym-1287500"></a>

## UPrimitiveComponent::FinishDestroy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2601 · prototype

```
void UPrimitiveComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321627)

<a id="sym-1287501"></a>

## UPrimitiveComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2602 · prototype

```
bool UPrimitiveComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321626)

<a id="sym-1287502"></a>

## UPrimitiveComponent::NeedsLoadForClient

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2603 · prototype

```
bool UPrimitiveComponent::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321628)

<a id="sym-1287503"></a>

## UPrimitiveComponent::NeedsLoadForServer

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2604 · prototype

```
bool UPrimitiveComponent::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321629)

<a id="sym-1287504"></a>

## UPrimitiveComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2606 · prototype

```
void UPrimitiveComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321607)

<a id="sym-1287505"></a>

## UPrimitiveComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2607 · prototype

```
void UPrimitiveComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321609)

<a id="sym-1287506"></a>

## UPrimitiveComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2608 · prototype

```
bool UPrimitiveComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321608)

<a id="sym-1287507"></a>

## UPrimitiveComponent::UpdateCollisionProfile

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2609 · prototype

```
void UPrimitiveComponent::UpdateCollisionProfile()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321612)

<a id="sym-1287508"></a>

## UPrimitiveComponent::PostEditImport

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2610 · prototype

```
void UPrimitiveComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321619)

<a id="sym-1287509"></a>

## UPrimitiveComponent::PreSave

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2611 · prototype

```
void UPrimitiveComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321620)

<a id="sym-1287510"></a>

## UPrimitiveComponent::GetCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2619 · prototype

```
ECollisionEnabled::Type UPrimitiveComponent::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347148)

Комментарий исходника

```
Returns the form of collision for this component
```

<a id="sym-1287511"></a>

## UPrimitiveComponent::K2_IsCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2623 · prototype

```
bool UPrimitiveComponent::K2_IsCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287680)

Комментарий исходника

```
Utility to see if there is any form of collision (query or physics) enabled on this component.
```

<a id="sym-1287512"></a>

## UPrimitiveComponent::K2_IsQueryCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2627 · prototype

```
bool UPrimitiveComponent::K2_IsQueryCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287681)

Комментарий исходника

```
Utility to see if there is any query collision enabled on this component.
```

<a id="sym-1287513"></a>

## UPrimitiveComponent::K2_IsPhysicsCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2631 · prototype

```
bool UPrimitiveComponent::K2_IsPhysicsCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287682)

Комментарий исходника

```
Utility to see if there is any physics collision enabled on this component.
```

<a id="sym-1287514"></a>

## UPrimitiveComponent::GetCollisionResponseToChannel

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2635 · prototype

```
ECollisionResponse UPrimitiveComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347149)

Комментарий исходника

```
Gets the response type given a specific channel
```

<a id="sym-1287515"></a>

## UPrimitiveComponent::GetCollisionObjectType

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2639 · prototype

```
ECollisionChannel UPrimitiveComponent::GetCollisionObjectType() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321670)

Комментарий исходника

```
Gets the collision object type
```

<a id="sym-1287516"></a>

## UPrimitiveComponent::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2641 · prototype

```
void UPrimitiveComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321587)

<a id="sym-1287517"></a>

## UPrimitiveComponent::OnUpdateTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2642 · prototype

```
void UPrimitiveComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321588)

<a id="sym-1287518"></a>

## UPrimitiveComponent::OnAttachmentChanged

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2643 · prototype

```
void UPrimitiveComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321578)

<a id="sym-1287519"></a>

## UPrimitiveComponent::IsSimulatingPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2644 · prototype

```
bool UPrimitiveComponent::IsSimulatingPhysics(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347132)

<a id="sym-1287520"></a>

## UPrimitiveComponent::MoveComponentImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2645 · prototype

```
bool UPrimitiveComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit=NULL,EMoveComponentFlags MoveFlags=MOVECOMP_NoFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321724)

<a id="sym-1287521"></a>

## UPrimitiveComponent::IsWorldGeometry

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2646 · prototype

```
bool UPrimitiveComponent::IsWorldGeometry() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321669)

<a id="sym-1287522"></a>

## UPrimitiveComponent::GetCollisionResponseToChannels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2647 · prototype

```
const FCollisionResponseContainer & UPrimitiveComponent::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347150)

<a id="sym-1287523"></a>

## UPrimitiveComponent::GetComponentVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2648 · prototype

```
FVector UPrimitiveComponent::GetComponentVelocity() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347134)

<a id="sym-1287524"></a>

## UPrimitiveComponent::UpdateBounds

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2650 · prototype

```
void UPrimitiveComponent::UpdateBounds()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321784)

<a id="sym-1287525"></a>

## UPrimitiveComponent::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2651 · prototype

```
const int32 UPrimitiveComponent::GetNumUncachedStaticLightingInteractions() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321810)

<a id="sym-1287526"></a>

## UPrimitiveComponent::UpdateOcclusionBoundsSlack

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2655 · prototype

```
void UPrimitiveComponent::UpdateOcclusionBoundsSlack(float NewSlack)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321785)

<a id="sym-1287527"></a>

## UPrimitiveComponent::DispatchBlockingHit

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2663 · prototype

```
void UPrimitiveComponent::DispatchBlockingHit(AActor & OutOwner,FHitResult const & BlockingHit)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321725)

Комментарий исходника

```
Dispatch notifications for the given HitResult.

@param Owner: AActor that owns this component
@param BlockingHit: FHitResult that generated the blocking hit.
```

<a id="sym-1287528"></a>

## UPrimitiveComponent::DispatchWakeEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2669 · prototype

```
void UPrimitiveComponent::DispatchWakeEvents(ESleepEvent WakeEvent,FName BoneName)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321726)

<a id="sym-1287529"></a>

## UPrimitiveComponent::ShouldDispatchWakeEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2674 · prototype

```
bool UPrimitiveComponent::ShouldDispatchWakeEvents(FName BoneName) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321727)

Комментарий исходника

```
Whether or not the primitive component should dispatch sleep/wake events.
```

<a id="sym-1287530"></a>

## UPrimitiveComponent::InitSweepCollisionParams

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2679 · prototype

```
void UPrimitiveComponent::InitSweepCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321720)

Комментарий исходника

```
Set collision params on OutParams (such as CollisionResponse) to match the settings on this PrimitiveComponent.
```

<a id="sym-1287531"></a>

## UPrimitiveComponent::GetCollisionShape

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2684 · prototype

```
struct:FCollisionShape UPrimitiveComponent::GetCollisionShape(float Inflation=0.0f) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321723)

Комментарий исходника

```
Return a CollisionShape that most closely matches this primitive.
```

<a id="sym-1287532"></a>

## UPrimitiveComponent::AreSymmetricRotations

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2691 · function

```
bool UPrimitiveComponent::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2691–2691

```
2691 Возвращает A.Equals(B)
```

<a id="sym-1287533"></a>

## UPrimitiveComponent::PushSelectionToProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2696 · prototype

```
void UPrimitiveComponent::PushSelectionToProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321654)

Комментарий исходника

```
Pushes new selection state to the render thread primitive proxy
```

<a id="sym-1287534"></a>

## UPrimitiveComponent::PushLevelInstanceEditingStateToProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2701 · prototype

```
void UPrimitiveComponent::PushLevelInstanceEditingStateToProxy(bool bInEditingState)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321655)

Комментарий исходника

```
Pushes new LevelInstance editing state to the render thread primitive proxy.
```

<a id="sym-1287535"></a>

## UPrimitiveComponent::PushHoveredToProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2707 · prototype

```
void UPrimitiveComponent::PushHoveredToProxy(const bool bInHovered)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321664)

Комментарий исходника

```
Pushes new hover state to the render thread primitive proxy
@param bInHovered - true if the proxy should display as if hovered
```

<a id="sym-1287536"></a>

## UPrimitiveComponent::PushEditorVisibilityToProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2710 · prototype

```
void UPrimitiveComponent::PushEditorVisibilityToProxy(uint64 InVisibility)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321656)

Комментарий исходника

```
Sends editor visibility updates to the render thread
```

<a id="sym-1287537"></a>

## UPrimitiveComponent::GetEmissiveBoost

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2713 · function

```
float UPrimitiveComponent::GetEmissiveBoost(int32 ElementIndex) const
```

AST · строки 2713–2713

```
2713 Возвращает 1.0f
```

<a id="sym-1287538"></a>

## UPrimitiveComponent::GetDiffuseBoost

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2716 · function

```
float UPrimitiveComponent::GetDiffuseBoost(int32 ElementIndex) const
```

AST · строки 2716–2716

```
2716 Возвращает 1.0f
```

<a id="sym-1287539"></a>

## UPrimitiveComponent::GetShadowIndirectOnly

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2719 · function

```
bool UPrimitiveComponent::GetShadowIndirectOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2719–2719

```
2719 Возвращает false
```

<a id="sym-1287540"></a>

## UPrimitiveComponent::IsCompiling

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2722 · function

```
bool UPrimitiveComponent::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2722–2722

```
2722 Возвращает false
```

<a id="sym-1287541"></a>

## UPrimitiveComponent::GetPrimitiveStats

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2724 · prototype

```
void UPrimitiveComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321834)

<a id="sym-1287542"></a>

## UPrimitiveComponent::PushPrimitiveColorToProxy

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2728 · prototype

```
void UPrimitiveComponent::PushPrimitiveColorToProxy(const FLinearColor & InPrimitiveColor)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321657)

Комментарий исходника

```
Sends primitive color updates to the render thread
```

<a id="sym-1287543"></a>

## UPrimitiveComponent::GetHiddenEditorViews

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2733 · prototype

```
uint64 UPrimitiveComponent::GetHiddenEditorViews() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321658)

Комментарий исходника

```
Returns mask that represents in which views this primitive is hidden
```

<a id="sym-1287544"></a>

## UPrimitiveComponent::SetIsBeingMovedByEditor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2736 · prototype

```
void UPrimitiveComponent::SetIsBeingMovedByEditor(bool bNewIsBeingMoved)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321659)

Комментарий исходника

```
Sets whether this component is being moved by the editor so the renderer can render velocities for it, even when Static.
```

<a id="sym-1287545"></a>

## UPrimitiveComponent::SetSelectionOutlineColorIndex

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2739 · prototype

```
void UPrimitiveComponent::SetSelectionOutlineColorIndex(uint8 SelectionOutlineColorIndex)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321660)

<a id="sym-1287546"></a>

## UPrimitiveComponent::SetOverlayColor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2741 · prototype

```
void UPrimitiveComponent::SetOverlayColor(FColor OverlayColor)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321661)

<a id="sym-1287547"></a>

## UPrimitiveComponent::RemoveOverlayColor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2742 · prototype

```
void UPrimitiveComponent::RemoveOverlayColor()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321662)

<a id="sym-1287548"></a>

## UPrimitiveComponent::ResetSceneVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2746 · prototype

```
void UPrimitiveComponent::ResetSceneVelocity()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321663)

Комментарий исходника

```
Resets the cached scene velocity. Useful to prevent motion blur when teleporting components. See also SetIsBeingMovedByEditor().
```

<a id="sym-1287549"></a>

## UPrimitiveComponent::SetAllPhysicsAngularVelocityInDegrees

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2755 · function

```
void UPrimitiveComponent::SetAllPhysicsAngularVelocityInDegrees(const FVector & NewAngVel,bool bAddToCurrent=false)
```

AST · строки 2755–2758

```
2757 Вызывает SetAllPhysicsAngularVelocityInRadians(FMath::DegreesToRadians(NewAngVel), bAddToCurrent)
```

<a id="sym-1287550"></a>

## UPrimitiveComponent::SetAllPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2767 · prototype

```
void UPrimitiveComponent::SetAllPhysicsAngularVelocityInRadians(const FVector & NewAngVel,bool bAddToCurrent=false)
```

Комментарий исходника

```
Set the angular velocity of all bodies in this component.

@param NewAngVel		New angular velocity to apply to physics, in radians per second.
@param bAddToCurrent	If true, NewAngVel is added to the existing angular velocity of all bodies.
```

<a id="sym-1287551"></a>

## UPrimitiveComponent::SetAllPhysicsPosition

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2775 · prototype

```
void UPrimitiveComponent::SetAllPhysicsPosition(FVector NewPos)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347076)

Комментарий исходника

```
Set the position of all bodies in this component.
If a SkeletalMeshComponent, the root body will be placed at the desired position, and the same delta is applied to all other bodies.

@param	NewPos		New position for the body
```

<a id="sym-1287552"></a>

## UPrimitiveComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2783 · prototype

```
void UPrimitiveComponent::SetAllPhysicsRotation(FRotator NewRot)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347077)

Комментарий исходника

```
Set the rotation of all bodies in this component.
If a SkeletalMeshComponent, the root body will be changed to the desired orientation, and the same delta is applied to all other bodies.

@param NewRot	New orienatation for the body
```

<a id="sym-1287553"></a>

## UPrimitiveComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2791 · prototype

```
void UPrimitiveComponent::SetAllPhysicsRotation(const FQuat & NewRot)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347078)

Комментарий исходника

```
Set the rotation of all bodies in this component.
If a SkeletalMeshComponent, the root body will be changed to the desired orientation, and the same delta is applied to all other bodies.

@param NewRot	New orienatation for the body
```

<a id="sym-1287554"></a>

## UPrimitiveComponent::WakeAllRigidBodies

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2797 · prototype

```
void UPrimitiveComponent::WakeAllRigidBodies()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347081)

Комментарий исходника

```
Ensure simulation is running for all bodies in this component.
```

<a id="sym-1287555"></a>

## UPrimitiveComponent::SetEnableGravity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2801 · prototype

```
void UPrimitiveComponent::SetEnableGravity(bool bGravityEnabled)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347082)

Комментарий исходника

```
Enables/disables whether this component is affected by gravity. This applies only to components with bSimulatePhysics set to true.
```

<a id="sym-1287556"></a>

## UPrimitiveComponent::IsGravityEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2805 · prototype

```
bool UPrimitiveComponent::IsGravityEnabled() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347083)

Комментарий исходника

```
Returns whether this component is affected by gravity. Returns always false if the component is not simulated.
```

<a id="sym-1287557"></a>

## UPrimitiveComponent::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2809 · prototype

```
void UPrimitiveComponent::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347084)

Комментарий исходника

```
Enables/disables whether this component should be updated by simulation when it is kinematic. This is needed if (for example) its velocity needs to be accessed.
```

<a id="sym-1287558"></a>

## UPrimitiveComponent::GetUpdateKinematicFromSimulation

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2813 · prototype

```
bool UPrimitiveComponent::GetUpdateKinematicFromSimulation() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347085)

Комментарий исходника

```
Returns whether this component should be updated by simulation when it is kinematic.
```

<a id="sym-1287559"></a>

## UPrimitiveComponent::SetGyroscopicTorqueEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2817 · prototype

```
void UPrimitiveComponent::SetGyroscopicTorqueEnabled(bool bInGyroscopicTorqueEnabled)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347086)

Комментарий исходника

```
Enabled/disables whether this body is affected by gyroscopic torque, mainly useful for long/thin objects that spin
```

<a id="sym-1287560"></a>

## UPrimitiveComponent::GetGyroscopicTorqueEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2821 · prototype

```
bool UPrimitiveComponent::GetGyroscopicTorqueEnabled() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347087)

Комментарий исходника

```
Returns whether this component is affected by gyroscopic torque.
```

<a id="sym-1287561"></a>

## UPrimitiveComponent::SetLinearDamping

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2825 · prototype

```
void UPrimitiveComponent::SetLinearDamping(float InDamping)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347088)

Комментарий исходника

```
Sets the linear damping of this component.
```

<a id="sym-1287562"></a>

## UPrimitiveComponent::GetLinearDamping

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2829 · prototype

```
float UPrimitiveComponent::GetLinearDamping() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347089)

Комментарий исходника

```
Returns the linear damping of this component.
```

<a id="sym-1287563"></a>

## UPrimitiveComponent::SetAngularDamping

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2833 · prototype

```
void UPrimitiveComponent::SetAngularDamping(float InDamping)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347090)

Комментарий исходника

```
Sets the angular damping of this component.
```

<a id="sym-1287564"></a>

## UPrimitiveComponent::GetAngularDamping

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2837 · prototype

```
float UPrimitiveComponent::GetAngularDamping() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347091)

Комментарий исходника

```
Returns the angular damping of this component.
```

<a id="sym-1287565"></a>

## UPrimitiveComponent::SetMassScale

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2841 · prototype

```
void UPrimitiveComponent::SetMassScale(FName BoneName=NAME_None,float InMassScale=1.f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347092)

Комментарий исходника

```
Change the mass scale used to calculate the mass of a single physics body
```

<a id="sym-1287566"></a>

## UPrimitiveComponent::GetMassScale

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2845 · prototype

```
float UPrimitiveComponent::GetMassScale(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347093)

Комментарий исходника

```
Returns the mass scale used to calculate the mass of a single physics body
```

<a id="sym-1287567"></a>

## UPrimitiveComponent::SetAllMassScale

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2849 · prototype

```
void UPrimitiveComponent::SetAllMassScale(float InMassScale=1.f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347094)

Комментарий исходника

```
Change the mass scale used fo all bodies in this component
```

<a id="sym-1287568"></a>

## UPrimitiveComponent::SetMassOverrideInKg

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2857 · prototype

```
void UPrimitiveComponent::SetMassOverrideInKg(FName BoneName=NAME_None,float MassInKg=1.f,bool bOverrideMass=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347095)

Комментарий исходника

```
Override the mass (in Kg) of a single physics body.
Note that in the case where multiple bodies are attached together, the override mass will be set for the entire group.
Set the Override Mass to false if you want to reset the body's mass to the auto-calculated physx mass.
```

<a id="sym-1287569"></a>

## UPrimitiveComponent::GetMass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2861 · prototype

```
float UPrimitiveComponent::GetMass() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347096)

Комментарий исходника

```
Returns the mass of this component in kg.
```

<a id="sym-1287570"></a>

## UPrimitiveComponent::GetInertiaTensor

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2865 · prototype

```
FVector UPrimitiveComponent::GetInertiaTensor(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347098)

Комментарий исходника

```
Returns the inertia tensor of this component in kg cm^2. The inertia tensor is in local component space.
```

<a id="sym-1287571"></a>

## UPrimitiveComponent::ScaleByMomentOfInertia

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2869 · prototype

```
FVector UPrimitiveComponent::ScaleByMomentOfInertia(FVector InputVector,FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347099)

Комментарий исходника

```
Scales the given vector by the world space moment of inertia. Useful for computing the torque needed to rotate an object.
```

<a id="sym-1287572"></a>

## UPrimitiveComponent::CalculateMass

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2872 · prototype

```
float UPrimitiveComponent::CalculateMass(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347100)

Комментарий исходника

```
Returns the calculated mass in kg. This is not 100% exactly the mass physx will calculate, but it is very close ( difference < 0.1kg ).
```

<a id="sym-1287573"></a>

## UPrimitiveComponent::GetMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2881 · prototype

```
float UPrimitiveComponent::GetMaxDepenetrationVelocity(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347101)

Комментарий исходника

```
The maximum velocity used to depenetrate this object from others when spawned or teleported with initial overlaps (does not affect overlaps as a result of normal movement).
A value of zero will allow objects that are spawned overlapping to go to sleep without moving rather than pop out of each other. E.g., use zero if you spawn dynamic rocks
partially embedded in the ground and want them to be interactive but not pop out of the ground when touched.
A negative value means that the config setting CollisionInitialOverlapDepenetrationVelocity will be used.
```

<a id="sym-1287574"></a>

## UPrimitiveComponent::SetMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2890 · prototype

```
void UPrimitiveComponent::SetMaxDepenetrationVelocity(FName BoneName=NAME_None,float InMaxDepenetrationVelocity=-1.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347102)

Комментарий исходника

```
The maximum velocity used to depenetrate this object from others when spawned or teleported with initial overlaps (does not affect overlaps as a result of normal movement).
A value of zero will allow objects that are spawned overlapping to go to sleep without moving rather than pop out of each other. E.g., use zero if you spawn dynamic rocks
partially embedded in the ground and want them to be interactive but not pop out of the ground when touched.
A negative value means that the config setting CollisionInitialOverlapDepenetrationVelocity will be used.
```

<a id="sym-1287575"></a>

## UPrimitiveComponent::SetUseCCD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2894 · prototype

```
void UPrimitiveComponent::SetUseCCD(bool InUseCCD,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347103)

Комментарий исходника

```
Set whether this component should use Continuous Collision Detection
```

<a id="sym-1287576"></a>

## UPrimitiveComponent::SetAllUseCCD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2898 · prototype

```
void UPrimitiveComponent::SetAllUseCCD(bool InUseCCD)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347104)

Комментарий исходника

```
Set whether all bodies in this component should use Continuous Collision Detection
```

<a id="sym-1287577"></a>

## UPrimitiveComponent::SetUseMACD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2902 · prototype

```
void UPrimitiveComponent::SetUseMACD(bool InUseMACD,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347105)

Комментарий исходника

```
[EXPERIMENTAL] Set whether this component should use Motion-Aware Collision Detection
```

<a id="sym-1287578"></a>

## UPrimitiveComponent::SetAllUseMACD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2906 · prototype

```
void UPrimitiveComponent::SetAllUseMACD(bool InUseMACD)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347106)

Комментарий исходника

```
[EXPERIMENTAL] Set whether all bodies in this component should use Motion-Aware Collision Detection
```

<a id="sym-1287579"></a>

## UPrimitiveComponent::SetAllowPartialIslandSleep

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2912 · prototype

```
void UPrimitiveComponent::SetAllowPartialIslandSleep(bool InAllowPartialIslandSleep=true,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347107)

Комментарий исходника

```
[EXPERIMENTAL] Set whether this component allows Partial Island Sleeping for the island it is in.
Note that Partial Island Sleeping is a CPU optimization disabling non-moving bodies in the solver. 
This feature is useful for scenes with many rigid bodies but can affect the physics behavior.
```

<a id="sym-1287580"></a>

## UPrimitiveComponent::SetAllAllowPartialIslandSleep

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2918 · prototype

```
void UPrimitiveComponent::SetAllAllowPartialIslandSleep(bool InAllowPartialIslandSleep=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347108)

Комментарий исходника

```
[EXPERIMENTAL] Set whether all bodies in this component allow Partial Island Sleeping for the island they are in.
Note that Partial Island Sleeping is a CPU optimization disabling non-moving bodies in the solver.
This feature is useful for scenes with many rigid bodies but can affect the physics behavior.
```

<a id="sym-1287581"></a>

## UPrimitiveComponent::PutAllRigidBodiesToSleep

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2923 · prototype

```
void UPrimitiveComponent::PutAllRigidBodiesToSleep()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347111)

Комментарий исходника

```
Force all bodies in this component to sleep.
```

<a id="sym-1287582"></a>

## UPrimitiveComponent::RigidBodyIsAwake

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2929 · prototype

```
bool UPrimitiveComponent::RigidBodyIsAwake(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347112)

Комментарий исходника

```
Returns if a single body is currently awake and simulating.
@param	BoneName	If a SkeletalMeshComponent, name of body to return wakeful state from. 'None' indicates root body.
```

<a id="sym-1287583"></a>

## UPrimitiveComponent::IsAnyRigidBodyAwake

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2935 · prototype

```
bool UPrimitiveComponent::IsAnyRigidBodyAwake()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347113)

Комментарий исходника

```
Returns if any body in this component is currently awake and simulating.
```

<a id="sym-1287584"></a>

## UPrimitiveComponent::SetCollisionResponseToChannel

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2944 · prototype

```
void UPrimitiveComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347136)

Комментарий исходника

```
Changes a member of the ResponseToChannels container for this PrimitiveComponent.

@param       Channel      The channel to change the response of
@param       NewResponse  What the new response should be to the supplied Channel
```

<a id="sym-1287585"></a>

## UPrimitiveComponent::SetCollisionResponseToAllChannels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2952 · prototype

```
void UPrimitiveComponent::SetCollisionResponseToAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347137)

Комментарий исходника

```
Changes all ResponseToChannels container for this PrimitiveComponent. to be NewResponse

@param       NewResponse  What the new response should be to the supplied Channel
```

<a id="sym-1287586"></a>

## UPrimitiveComponent::SetCollisionResponseToChannels

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2959 · prototype

```
void UPrimitiveComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewReponses)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347138)

Комментарий исходника

```
Changes the whole ResponseToChannels container for this PrimitiveComponent.

@param       NewResponses  New set of responses for this component
```

<a id="sym-1287587"></a>

## UPrimitiveComponent::OnComponentCollisionSettingsChanged

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2963 · prototype

```
void UPrimitiveComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347143)

Комментарий исходника

```
Called when the BodyInstance ResponseToChannels, CollisionEnabled or bNotifyRigidBodyCollision changes, in case subclasses want to use that information.
```

<a id="sym-1287588"></a>

## UPrimitiveComponent::OnGenerateOverlapEventsChanged

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2966 · prototype

```
void UPrimitiveComponent::OnGenerateOverlapEventsChanged()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321778)

Комментарий исходника

```
Called when bGenerateOverlapEvents changes, in case subclasses want to use that information.
```

<a id="sym-1287589"></a>

## UPrimitiveComponent::ClearComponentOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2969 · prototype

```
void UPrimitiveComponent::ClearComponentOverlaps(bool bDoNotifies,bool bSkipNotifySelf)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321781)

Комментарий исходника

```
Ends all current component overlaps. Generally used when destroying this component or when it can no longer generate overlaps.
```

<a id="sym-1287590"></a>

## UPrimitiveComponent::WarnInvalidPhysicsOperations_Internal

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2973 · prototype

```
void UPrimitiveComponent::WarnInvalidPhysicsOperations_Internal(const FText & ActionText,const FBodyInstance * BodyInstanceRequiresSimulation,FName BoneName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347046)

Комментарий исходника

```
Check if mobility is set to non-static. If BodyInstanceRequiresSimulation is non-null we check that it is simulated. Triggers a PIE warning if conditions fails
```

<a id="sym-1287591"></a>

## UPrimitiveComponent::SetRigidBodyReplicatedTarget

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2980 · prototype

```
void UPrimitiveComponent::SetRigidBodyReplicatedTarget(FRigidBodyState & UpdatedState,const FName BoneName=NAME_None,int32 ServerFrame=0,int32 ServerHandle=0)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347040)

Комментарий исходника

```
Applies RigidBodyState only if it needs to be updated
NeedsUpdate flag will be removed from UpdatedState after all velocity corrections are finished
```

<a id="sym-1287592"></a>

## UPrimitiveComponent::RegisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2984 · prototype

```
void UPrimitiveComponent::RegisterAsFocalPointInPhysicsReplicationLOD() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347041)

Комментарий исходника

```
Register this components physics object as a focal particle in Physics Replication LOD
```

<a id="sym-1287593"></a>

## UPrimitiveComponent::UnregisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2988 · prototype

```
void UPrimitiveComponent::UnregisterAsFocalPointInPhysicsReplicationLOD() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347042)

Комментарий исходника

```
Unregister this components physics object from being a focal particle in Physics Replication LOD
```

<a id="sym-1287594"></a>

## UPrimitiveComponent::CanBeUsedInPhysicsReplication

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 2991 · function

```
bool UPrimitiveComponent::CanBeUsedInPhysicsReplication(const FName BoneName=NAME_None) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2991–2991

```
2991 Возвращает true
```

<a id="sym-1287595"></a>

## UPrimitiveComponent::GetRigidBodyState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3000 · prototype

```
bool UPrimitiveComponent::GetRigidBodyState(FRigidBodyState & OutState,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347043)

Комментарий исходника

```
Get the state of the rigid body responsible for this Actor's physics, and fill in the supplied FRigidBodyState struct based on it.

@return	true if we successfully found a physics-engine body and update the state structure from it.
```

<a id="sym-1287596"></a>

## UPrimitiveComponent::SetPhysMaterialOverride

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3008 · prototype

```
void UPrimitiveComponent::SetPhysMaterialOverride(class UPhysicalMaterial * NewPhysMaterial)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347115)

Комментарий исходника

```
Changes the current PhysMaterialOverride for this component. 
Note that if physics is already running on this component, this will _not_ alter its mass/inertia etc,  
it will only change its surface properties like friction.
```

<a id="sym-1287597"></a>

## UPrimitiveComponent::ShouldComponentAddToScene

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3015 · prototype

```
bool UPrimitiveComponent::ShouldComponentAddToScene() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321632)

Комментарий исходника

```
Looking at various values of the component, determines if this
 component should be added to the scene
@return true if the component is visible and should be added to the scene, false otherwise
```

<a id="sym-1287598"></a>

## UPrimitiveComponent::SetCullDistance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3022 · prototype

```
void UPrimitiveComponent::SetCullDistance(float NewCullDistance)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321665)

Комментарий исходника

```
Changes the value of CullDistance.
@param NewCullDistance - The value to assign to CullDistance.
```

<a id="sym-1287599"></a>

## UPrimitiveComponent::SetCachedMaxDrawDistance

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3027 · prototype

```
void UPrimitiveComponent::SetCachedMaxDrawDistance(const float NewCachedMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321666)

Комментарий исходника

```
Utility to cache the max draw distance based on cull distance volumes or the desired max draw distance
```

<a id="sym-1287600"></a>

## UPrimitiveComponent::SetDepthPriorityGroup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3033 · prototype

```
void UPrimitiveComponent::SetDepthPriorityGroup(ESceneDepthPriorityGroup NewDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321667)

Комментарий исходника

```
Changes the value of DepthPriorityGroup.
@param NewDepthPriorityGroup - The value to assign to DepthPriorityGroup.
```

<a id="sym-1287601"></a>

## UPrimitiveComponent::SetViewOwnerDepthPriorityGroup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3040 · prototype

```
void UPrimitiveComponent::SetViewOwnerDepthPriorityGroup(bool bNewUseViewOwnerDepthPriorityGroup,ESceneDepthPriorityGroup NewViewOwnerDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321668)

Комментарий исходника

```
Changes the value of bUseViewOwnerDepthPriorityGroup and ViewOwnerDepthPriorityGroup.
@param bNewUseViewOwnerDepthPriorityGroup - The value to assign to bUseViewOwnerDepthPriorityGroup.
@param NewViewOwnerDepthPriorityGroup - The value to assign to ViewOwnerDepthPriorityGroup.
```

<a id="sym-1287602"></a>

## UPrimitiveComponent::LineTraceComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3053 · prototype

```
bool UPrimitiveComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321736)

Комментарий исходника

```
Trace a ray against just this component.
 @param  OutHit          Information about hit against this component, if true is returned
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  Params          Additional parameters used for the trace
 @return true if a hit is found
```

<a id="sym-1287603"></a>

## UPrimitiveComponent::LineTraceComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3066 · prototype

```
bool UPrimitiveComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321737)

Комментарий исходника

```
Trace a ray against just this component.
 @param  OutHit          Information about hit against this component, if true is returned
 @param  Start           Start location of the ray
 @param  End             End location of the ray
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
@param	ObjectQueryParams	List of object types it's looking for
 @return true if a hit is found
```

<a id="sym-1287604"></a>

## UPrimitiveComponent::SweepComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3078 · prototype

```
bool UPrimitiveComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321739)

Комментарий исходника

```
Trace a shape against just this component.
 @param  OutHit          	Information about hit against this component, if true is returned
 @param  Start           	Start location of the box
 @param  End             	End location of the box
 @param  ShapeWorldRotation  The rotation applied to the collision shape in world space.
 @param  CollisionShape  	Collision Shape
@param	bTraceComplex	Whether or not to trace complex
 @return true if a hit is found
```

<a id="sym-1287605"></a>

## UPrimitiveComponent::SweepComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3093 · prototype

```
bool UPrimitiveComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321740)

Комментарий исходника

```
Trace a shape against just this component.
 @param  OutHit          	Information about hit against this component, if true is returned
 @param  Start           	Start location of the box
 @param  End             	End location of the box
 @param  ShapeWorldRotation  The rotation applied to the collision shape in world space.
 @param  Geometry			Geometry to sweep with.
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
@param	ObjectQueryParams	List of object types it's looking for
 @return true if a hit is found
```

<a id="sym-1287606"></a>

## UPrimitiveComponent::ComponentOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3105 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponent(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Rot,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1288.md#sym-1287675)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation, and determine if it overlaps this component.
 @note This overload taking rotation as a FQuat is slightly faster than the version using FRotator.
 @note This simply calls the virtual ComponentOverlapComponentImpl() which can be overridden to implement custom behavior.
 @param  PrimComp        Component to use geometry from to test against this component. Transform of this component is ignored.
 @param  Pos             Location to place PrimComp geometry at 
 @param  Rot             Rotation to place PrimComp geometry at 
 @param  Params          Parameter for trace. TraceTag is only used.
 @return true if PrimComp overlaps this component at the specified location/rotation
```

<a id="sym-1287607"></a>

## UPrimitiveComponent::ComponentOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3106 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponent(class UPrimitiveComponent * PrimComp,const FVector Pos,const FRotator Rot,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1288.md#sym-1287676)

<a id="sym-1287608"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3119 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResult(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287677)

Комментарий исходника

```
Test the collision of the supplied component at the supplied location/rotation, and determine if it overlaps this component.
 @note This overload taking rotation as a FQuat is slightly faster than the version using FRotator.
 @note This simply calls the virtual ComponentOverlapComponentImpl() which can be overridden to implement custom behavior.
 @param  PrimComp        Component to use geometry from to test against this component. Transform of this component is ignored.
 @param  Pos             Location to place PrimComp geometry at
 @param  Rot             Rotation to place PrimComp geometry at
 @param  Params          Parameter for trace. TraceTag is only used.
 @param  OutOverlap      Also returns all the sub-overlaps within the component.
 @return true if PrimComp overlaps this component at the specified location/rotation
```

<a id="sym-1287609"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3120 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResult(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FRotator & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287678)

<a id="sym-1287610"></a>

## UPrimitiveComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3123 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Rot,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321742)

Комментарий исходника

```
Override this method for custom behavior for ComponentOverlapComponent()
```

<a id="sym-1287611"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResultImpl

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3124 · prototype

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResultImpl(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321745)

<a id="sym-1287612"></a>

## UPrimitiveComponent::OverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3137 · function

```
bool UPrimitiveComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape)
```

AST · строки 3137–3140

```
3139 Возвращает const_cast<const UPrimitiveComponent*>(this)->OverlapComponent(Pos, Rot, CollisionShape)
```

<a id="sym-1287613"></a>

## UPrimitiveComponent::OverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3141 · prototype

```
bool UPrimitiveComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321748)

<a id="sym-1287614"></a>

## UPrimitiveComponent::OverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3152 · prototype

```
bool UPrimitiveComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321749)

Комментарий исходника

```
Test the collision of the supplied shape at the supplied location, and determine if it overlaps this component.
Also will return information about the overlap.
 @param  Pos             Location to place PrimComp geometry at
@param  Rot             Rotation of PrimComp geometry
 @param  CollisionShape  Shape of collision of PrimComp geometry
 @param  OutOverlap      Additional information about what exactly was overlapped.
 @return true if PrimComp overlaps this component at the specified location/rotation
```

<a id="sym-1287615"></a>

## UPrimitiveComponent::OverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3167 · prototype

```
bool UPrimitiveComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & OutOverlap) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321750)

Комментарий исходника

```
Test the collision of the supplied shape at the supplied location, and determine if it overlaps this component.
Also will return information about the overlap.
 @param  Pos             Location to place PrimComp geometry at
@param  Rot             Rotation of PrimComp geometry
 @param  Geometry		Geometry to use for the overlap check.
 @param  TraceChannel    The 'channel' that this query is in, used to determine which components to hit
 @param  Params          Additional parameters used for the trace
	@param 	ResponseParam	ResponseContainer to be used for this trace
@param	ObjectQueryParams	List of object types it's looking for
 @param  OutOverlap      Additional information about what exactly was overlapped.
 @return true if PrimComp overlaps this component at the specified location/rotation
```

<a id="sym-1287616"></a>

## UPrimitiveComponent::ComputePenetration

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3177 · prototype

```
bool UPrimitiveComponent::ComputePenetration(FMTDResult & OutMTD,const FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321752)

Комментарий исходника

```
Computes the minimum translation direction (MTD) when an overlap exists between the component and the given shape.
@param OutMTD			Outputs the MTD to move CollisionShape out of penetration
@param CollisionShape	Shape information for the geometry testing against
@param Pos				Location of collision shape
@param Rot				Rotation of collision shape
@return true if the computation succeeded - assumes that there is an overlap at the specified position/rotation
```

<a id="sym-1287617"></a>

## UPrimitiveComponent::CanCharacterStepUp

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3186 · prototype

```
bool UPrimitiveComponent::CanCharacterStepUp(class APawn * Pawn) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321811)

Комментарий исходника

```
Return true if the given Pawn can step up onto this component.
This controls whether they can try to step up on it when they bump in to it, not whether they can walk on it after landing on it.
@param Pawn the Pawn that wants to step onto this component.
@see CanCharacterStepUpOn
```

<a id="sym-1287618"></a>

## UPrimitiveComponent::GetNavigationData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3189 · prototype

```
void UPrimitiveComponent::GetNavigationData(FNavigationRelevantData & OutData) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321728)

Комментарий исходника

```
~ Begin INavRelevantInterface Interface
```

<a id="sym-1287619"></a>

## UPrimitiveComponent::GetNavigationBounds

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3190 · prototype

```
FBox UPrimitiveComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321735)

<a id="sym-1287620"></a>

## UPrimitiveComponent::IsNavigationRelevant

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3191 · prototype

```
bool UPrimitiveComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321730)

<a id="sym-1287621"></a>

## UPrimitiveComponent::GetNavigableGeometryBodySetup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3192 · prototype

```
UBodySetup * UPrimitiveComponent::GetNavigableGeometryBodySetup()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321731)

<a id="sym-1287622"></a>

## UPrimitiveComponent::GetNavigableGeometryTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3193 · prototype

```
FTransform UPrimitiveComponent::GetNavigableGeometryTransform() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321732)

<a id="sym-1287623"></a>

## UPrimitiveComponent::HasCustomNavigableGeometry

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3196 · prototype

```
EHasCustomNavigableGeometry::Type UPrimitiveComponent::HasCustomNavigableGeometry() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321733)

Комментарий исходника

```
If true then DoCustomNavigableGeometryExport will be called to collect navigable geometry of this component.
```

<a id="sym-1287624"></a>

## UPrimitiveComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3201 · prototype

```
bool UPrimitiveComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321734)

Комментарий исходника

```
Collects custom navigable geometry of component.
@return true if regular navigable geometry exporting should be run as well
```

<a id="sym-1287625"></a>

## UPrimitiveComponent::ShouldCheckOverlapFlagToQueueOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3205 · prototype

```
bool UPrimitiveComponent::ShouldCheckOverlapFlagToQueueOverlaps(const UPrimitiveComponent & ThisComponent) const
```

[Разбор связанной реализации](symbols-1288.md#sym-1287684)

Комментарий исходника

```
Returns true if we should check the GetGenerateOverlapEvents() flag when gathering overlaps, otherwise we'll always just do it.
```

<a id="sym-1287626"></a>

## UPrimitiveComponent::SetCustomNavigableGeometry

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3208 · prototype

```
void UPrimitiveComponent::SetCustomNavigableGeometry(const EHasCustomNavigableGeometry::Type InType)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321813)

Комментарий исходника

```
Set value of HasCustomNavigableGeometry
```

<a id="sym-1287627"></a>

## UPrimitiveComponent::DispatchTouchHitResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3217 · prototype

```
void UPrimitiveComponent::DispatchTouchHitResult(const FTouchId TouchId,const ETouchType::Type Type,const FHitResult & HitResult,const bool bHit,APlayerController * const Controller,const ETouchEventFamilies EnabledFamilies,TArrayView<TWeakObjectPtr<UPrimitiveComponent>> TouchedPrimitives)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321788)

Комментарий исходника

```
Dispatches Begin/End/Over component events for a single touch.

@param Controller the responsible Player Controller, or null.
@param EnabledFamilies selects which event families to fire (BeginEnd, Over, or both).
@param TouchedPrimitives per-finger-index array of the caller's currently touched components.  Assumes caller is coupled to a single device.
```

<a id="sym-1287628"></a>

## UPrimitiveComponent::DispatchMouseOverEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3226 · prototype

```
void UPrimitiveComponent::DispatchMouseOverEvents(UPrimitiveComponent * CurrentComponent,UPrimitiveComponent * NewComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321787)

<a id="sym-1287629"></a>

## UPrimitiveComponent::DispatchTouchOverEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3229 · prototype

```
void UPrimitiveComponent::DispatchTouchOverEvents(ETouchIndex::Type FingerIndex,UPrimitiveComponent * CurrentComponent,UPrimitiveComponent * NewComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321789)

<a id="sym-1287630"></a>

## UPrimitiveComponent::DispatchTouchOverEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3231 · prototype

```
void UPrimitiveComponent::DispatchTouchOverEvents(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult,UPrimitiveComponent * const CurrentComponent,UPrimitiveComponent * const NewComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321796)

<a id="sym-1287631"></a>

## UPrimitiveComponent::DispatchOnClicked

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3233 · prototype

```
void UPrimitiveComponent::DispatchOnClicked(FKey ButtonClicked=EKeys::LeftMouseButton)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321790)

<a id="sym-1287632"></a>

## UPrimitiveComponent::DispatchOnReleased

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3234 · prototype

```
void UPrimitiveComponent::DispatchOnReleased(FKey ButtonReleased=EKeys::LeftMouseButton)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321791)

<a id="sym-1287633"></a>

## UPrimitiveComponent::DispatchOnInputTouchBegin

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3237 · prototype

```
void UPrimitiveComponent::DispatchOnInputTouchBegin(const ETouchIndex::Type Key)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321792)

<a id="sym-1287634"></a>

## UPrimitiveComponent::DispatchOnInputTouchEnd

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3240 · prototype

```
void UPrimitiveComponent::DispatchOnInputTouchEnd(const ETouchIndex::Type Key)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321793)

<a id="sym-1287635"></a>

## UPrimitiveComponent::DispatchOnInputTouchBegin

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3242 · prototype

```
void UPrimitiveComponent::DispatchOnInputTouchBegin(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321794)

<a id="sym-1287636"></a>

## UPrimitiveComponent::DispatchOnInputTouchEnd

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3244 · prototype

```
void UPrimitiveComponent::DispatchOnInputTouchEnd(const FTouchId TouchId,APlayerController * const Controller,const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321795)

<a id="sym-1287637"></a>

## UPrimitiveComponent::GetPhysicsObjectById

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3248 · prototype

```
Chaos::FPhysicsObject * UPrimitiveComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347152)

<a id="sym-1287638"></a>

## UPrimitiveComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3249 · prototype

```
Chaos::FPhysicsObject * UPrimitiveComponent::GetPhysicsObjectByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347153)

<a id="sym-1287639"></a>

## UPrimitiveComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3250 · prototype

```
TArray<Chaos::FPhysicsObject * > UPrimitiveComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347154)

<a id="sym-1287640"></a>

## UPrimitiveComponent::GetIdFromGTParticle

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3251 · prototype

```
Chaos::FPhysicsObjectId UPrimitiveComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347155)

<a id="sym-1287641"></a>

## UPrimitiveComponent::ResolvePhysicsBodyInstanceOwner

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3255 · prototype

```
IPhysicsBodyInstanceOwner * UPrimitiveComponent::ResolvePhysicsBodyInstanceOwner(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347156)

Комментарий исходника

```
~Begin IPhysicsBodyInstanceOwnerResolver
```

<a id="sym-1287642"></a>

## UPrimitiveComponent::IsStaticPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3261 · function

```
bool UPrimitiveComponent::IsStaticPhysics() const
```

AST · строки 3261–3261

```
3261 Возвращает Mobility != EComponentMobility::Movable && bStaticWhenNotMoveable
```

<a id="sym-1287643"></a>

## UPrimitiveComponent::IsMultiBodyOverlap

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3268 · function

```
bool UPrimitiveComponent::IsMultiBodyOverlap() const
```

AST · строки 3268–3268

```
3268 Возвращает bMultiBodyOverlap
```

<a id="sym-1287644"></a>

## UPrimitiveComponent::GetSourceObject

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3271 · function

```
UObject * UPrimitiveComponent::GetSourceObject() const
```

AST · строки 3271–3271

```
3271 Возвращает const_cast<UPrimitiveComponent*>(this)
```

<a id="sym-1287645"></a>

## UPrimitiveComponent::GetSourceObjectOwner

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3274 · prototype

```
UObject * UPrimitiveComponent::GetSourceObjectOwner() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347157)

Комментарий исходника

```
Returns the owner of the source UObject of this body instance owner.
```

<a id="sym-1287646"></a>

## UPrimitiveComponent::GetPhysicsOwnerTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3277 · function

```
FTransform UPrimitiveComponent::GetPhysicsOwnerTransform() const
```

Возвращает результат GetComponentTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3277–3277

```
3277 Возвращает GetComponentTransform()
```

<a id="sym-1287647"></a>

## UPrimitiveComponent::GetPhysicsBodySetup

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3280 · function

```
UBodySetup * UPrimitiveComponent::GetPhysicsBodySetup() const
```

AST · строки 3280–3280

```
3280 Возвращает const_cast<UPrimitiveComponent*>(this)->GetBodySetup()
```

<a id="sym-1287648"></a>

## UPrimitiveComponent::GetPhysicsMaterialOverride

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3283 · prototype

```
UPhysicalMaterial * UPrimitiveComponent::GetPhysicsMaterialOverride() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347158)

Комментарий исходника

```
Returns the body instance's physical material override.
```

<a id="sym-1287649"></a>

## UPrimitiveComponent::GetPhysicsMaterialBase

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3286 · prototype

```
UMaterialInterface * UPrimitiveComponent::GetPhysicsMaterialBase() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347159)

Комментарий исходника

```
Returns the body instance owner mesh material.
```

<a id="sym-1287650"></a>

## UPrimitiveComponent::IsPhysicsOwnerMovable

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3289 · prototype

```
bool UPrimitiveComponent::IsPhysicsOwnerMovable() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347160)

Комментарий исходника

```
Whether this body instance owner is movable or not. On UPrimitiveComponents this checks the Mobility type property.
```

<a id="sym-1287651"></a>

## UPrimitiveComponent::IsPhysicsOwnerSimulatingPhysics

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3292 · prototype

```
bool UPrimitiveComponent::IsPhysicsOwnerSimulatingPhysics() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347161)

Комментарий исходника

```
Whether this body instance owner is simulating physics or not
```

<a id="sym-1287652"></a>

## UPrimitiveComponent::GetPhysicsOwnerVelocity

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3295 · prototype

```
FVector UPrimitiveComponent::GetPhysicsOwnerVelocity() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347162)

Комментарий исходника

```
Gets the body instance owner velocity. Since this is a UPrimitiveComponent we will also check component velocity.
```

<a id="sym-1287653"></a>

## UPrimitiveComponent::GetPhysicsOwnerAttachmentRoot

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3298 · prototype

```
UObject * UPrimitiveComponent::GetPhysicsOwnerAttachmentRoot() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347163)

Комментарий исходника

```
Returns the attachment root of the body instance owner if it exists
```

<a id="sym-1287654"></a>

## UPrimitiveComponent::IsPhysicsObjectWorldGeometry

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3301 · prototype

```
bool UPrimitiveComponent::IsPhysicsObjectWorldGeometry() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347164)

Комментарий исходника

```
Whether this body instance is world geometry or not
```

<a id="sym-1287655"></a>

## UPrimitiveComponent::GetPhysicsOwnerSocketTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3303 · prototype

```
FTransform UPrimitiveComponent::GetPhysicsOwnerSocketTransform(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347165)

<a id="sym-1287656"></a>

## UPrimitiveComponent::DoesSocketExistOnPhysicsOwner

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3306 · prototype

```
bool UPrimitiveComponent::DoesSocketExistOnPhysicsOwner(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347166)

Комментарий исходника

```
Checks for a socket on the body instance owner
```

<a id="sym-1287657"></a>

## UPrimitiveComponent::IsFirstPersonRelevant

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3311 · function

```
bool UPrimitiveComponent::IsFirstPersonRelevant() const
```

Результат определяет оператор != для левого операнда FirstPersonPrimitiveType и правого операнда EFirstPersonPrimitiveType::None.

AST · строки 3311–3311

```
3311 Возвращает FirstPersonPrimitiveType != EFirstPersonPrimitiveType::None
```

<a id="sym-1287658"></a>

## UPrimitiveComponent::GetSSAMPrimitiveHandle

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3316 · function

```
FSSAMPrimitiveHandle UPrimitiveComponent::GetSSAMPrimitiveHandle() const
```

AST · строки 3316–3316

```
3316 Возвращает SSAMPrimitiveHandle
```

<a id="sym-1287659"></a>

## UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3325 · prototype

```
void UPrimitiveComponent::HandlePostMigrationPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321606)

<a id="sym-1287660"></a>

## UPrimitiveComponent::CanSendMigratedPhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3329 · prototype

```
bool UPrimitiveComponent::CanSendMigratedPhysicsState(const FUObjectMigrationContext * MigrationContext,EObjectMigrationSendType ObjMigrationSendType) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321602)

<a id="sym-1287661"></a>

## UPrimitiveComponent::MigratePhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3331 · prototype

```
void UPrimitiveComponent::MigratePhysicsState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321603)

<a id="sym-1287662"></a>

## UPrimitiveComponent::ApplyMigratedPhysicsState

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3333 · prototype

```
void UPrimitiveComponent::ApplyMigratedPhysicsState(Chaos::FSerializedDataBufferPtr MigratedStateData=nullptr)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321604)

<a id="sym-1287663"></a>

## UPrimitiveComponent::PostMigrate

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3335 · prototype

```
void UPrimitiveComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321605)

<a id="sym-1287664"></a>

## UPrimitiveComponent::AddNavigationModifier

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3339 · prototype

```
void UPrimitiveComponent::AddNavigationModifier(FNavigationRelevantData & OutData) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321729)

<a id="sym-1287665"></a>

## FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3351 · prototype

```
FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData()
```

Явное объявление · строки 3351–3351

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1287666"></a>

## FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3352 · prototype

```
FPrimitiveComponentInstanceData::FPrimitiveComponentInstanceData(const UPrimitiveComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321572)

<a id="sym-1287667"></a>

## FPrimitiveComponentInstanceData::~FPrimitiveComponentInstanceData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3353 · prototype

```
FPrimitiveComponentInstanceData::~FPrimitiveComponentInstanceData()
```

Явное объявление · строки 3353–3353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1287668"></a>

## FPrimitiveComponentInstanceData::ContainsData

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3355 · prototype

```
bool FPrimitiveComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321574)

<a id="sym-1287669"></a>

## FPrimitiveComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3357 · prototype

```
void FPrimitiveComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321573)

<a id="sym-1287670"></a>

## FPrimitiveComponentInstanceData::FindAndReplaceInstances

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3358 · prototype

```
void FPrimitiveComponentInstanceData::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321576)

<a id="sym-1287671"></a>

## FPrimitiveComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3359 · prototype

```
void FPrimitiveComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321575)

<a id="sym-1287672"></a>

## FPrimitiveComponentInstanceData::GetComponentTransform

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3361 · function

```
const FTransform & FPrimitiveComponentInstanceData::GetComponentTransform() const
```

Границы Ctags · строки 3361–3361

```
3361 Возвращает ComponentTransform
```

<a id="sym-1287673"></a>

## UPrimitiveComponent::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3383 · function

```
bool UPrimitiveComponent::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

Возвращает результат ComponentOverlapMultiImpl с аргументами OutOverlaps, InWorld, Pos, Rot, TestChannel, Params, ObjectQueryParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3383–3386

```
3385 Возвращает ComponentOverlapMultiImpl(OutOverlaps, InWorld, Pos, Rot, TestChannel, Params, ObjectQueryParams)
```

<a id="sym-1287674"></a>

## UPrimitiveComponent::ComponentOverlapMulti

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3388 · function

```
bool UPrimitiveComponent::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FRotator & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 3388–3391

```
3390 Возвращает ComponentOverlapMultiImpl(OutOverlaps, InWorld, Pos, Rot.Quaternion(), TestChannel, Params, ObjectQueryParams)
```

<a id="sym-1287675"></a>

## UPrimitiveComponent::ComponentOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3393 · function

```
bool UPrimitiveComponent::ComponentOverlapComponent(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Rot,const FCollisionQueryParams & Params)
```

Возвращает результат ComponentOverlapComponentImpl с аргументами PrimComp, Pos, Rot, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3393–3396

```
3395 Возвращает ComponentOverlapComponentImpl(PrimComp, Pos, Rot, Params)
```

<a id="sym-1287676"></a>

## UPrimitiveComponent::ComponentOverlapComponent

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3398 · function

```
bool UPrimitiveComponent::ComponentOverlapComponent(class UPrimitiveComponent * PrimComp,const FVector Pos,const FRotator Rot,const FCollisionQueryParams & Params)
```

AST · строки 3398–3401

```
3400 Возвращает ComponentOverlapComponentImpl(PrimComp, Pos, Rot.Quaternion(), Params)
```

<a id="sym-1287677"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3403 · function

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResult(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

Возвращает результат ComponentOverlapComponentWithResultImpl с аргументами PrimComp, Pos, Rot, Params, OutOverlap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3403–3406

```
3405 Возвращает ComponentOverlapComponentWithResultImpl(PrimComp, Pos, Rot, Params, OutOverlap)
```

<a id="sym-1287678"></a>

## UPrimitiveComponent::ComponentOverlapComponentWithResult

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3408 · function

```
bool UPrimitiveComponent::ComponentOverlapComponentWithResult(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FRotator & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 3408–3411

```
3410 Возвращает ComponentOverlapComponentWithResultImpl(PrimComp, Pos, Rot.Quaternion(), Params, OutOverlap)
```

<a id="sym-1287679"></a>

## UPrimitiveComponent::GetOverlapInfos

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3413 · function

```
const TArray<FOverlapInfo> & UPrimitiveComponent::GetOverlapInfos() const
```

Границы Ctags · строки 3413–3416

```
3415 Возвращает OverlappingComponents
```

<a id="sym-1287680"></a>

## UPrimitiveComponent::K2_IsCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3418 · function

```
bool UPrimitiveComponent::K2_IsCollisionEnabled() const
```

Возвращает результат IsCollisionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3418–3421

```
3420 Возвращает IsCollisionEnabled()
```

<a id="sym-1287681"></a>

## UPrimitiveComponent::K2_IsQueryCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3423 · function

```
bool UPrimitiveComponent::K2_IsQueryCollisionEnabled() const
```

Возвращает результат IsQueryCollisionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3423–3426

```
3425 Возвращает IsQueryCollisionEnabled()
```

<a id="sym-1287682"></a>

## UPrimitiveComponent::K2_IsPhysicsCollisionEnabled

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3428 · function

```
bool UPrimitiveComponent::K2_IsPhysicsCollisionEnabled() const
```

Возвращает результат IsPhysicsCollisionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3428–3431

```
3430 Возвращает IsPhysicsCollisionEnabled()
```

<a id="sym-1287683"></a>

## UPrimitiveComponent::GetGenerateOverlapEvents

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3433 · function

```
bool UPrimitiveComponent::GetGenerateOverlapEvents() const
```

AST · строки 3433–3436

```
3435 Возвращает bGenerateOverlapEvents
```

<a id="sym-1287684"></a>

## UPrimitiveComponent::ShouldCheckOverlapFlagToQueueOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3438 · function

```
bool UPrimitiveComponent::ShouldCheckOverlapFlagToQueueOverlaps(const UPrimitiveComponent & ThisComponent) const
```

AST · строки 3438–3447

```
3440 Объявляет — const FScopedMovementUpdate* CurrentUpdate = ThisComponent.GetCurrentScopedMovement();
3441 Если (CurrentUpdate)
3443   Возвращает CurrentUpdate->RequiresOverlapsEventFlag()
3446 Возвращает true
```

<a id="sym-1287685"></a>

## UPrimitiveComponent::ConvertSweptOverlapsToCurrentOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3453 · function

```
bool UPrimitiveComponent::ConvertSweptOverlapsToCurrentOverlaps(TArray<FOverlapInfo,AllocatorType> & OverlapsAtEndLocation,const TOverlapArrayView & SweptOverlaps,int32 SweptOverlapsIndex,const FVector & EndLocation,const FQuat & EndRotationQuat)
```

AST · строки 3453–3518

```
3457 Вызывает checkSlow(SweptOverlapsIndex >= 0)
3459 Объявляет — bool bResult = false;
3460 Объявляет — const bool bForceGatherOverlaps = !ShouldCheckOverlapFlagToQueueOverlaps(*this);
3461 Если ((GetGenerateOverlapEvents() || bForceGatherOverlaps) && PrimitiveComponentCVars::bAllowCachedOverlapsCVar)
3463   Объявляет — const AActor* Actor = GetOwner();
3464   Если (Actor && Actor->GetRootComponent() == this)
3467     Если (PrimitiveComponentCVars::bEnableFastOverlapCheck)
3469       Вызывает SCOPE_CYCLE_COUNTER(STAT_MoveComponent_FastOverlap)
3472       Объявляет — const FCollisionQueryParams UnusedQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId());
3473       Объявляет — const int32 NumSweptOverlaps = SweptOverlaps.Num();
3474       Вызывает OverlapsAtEndLocation.Reserve(OverlapsAtEndLocation.Num() + NumSweptOverlaps)
3475       Цикл — for (int32 Index = SweptOverlapsIndex; Index < NumSweptOverlaps; ++Index)
3477         Объявляет — const FOverlapInfo& OtherOverlap = SweptOverlaps[Index];
3478         Объявляет — UPrimitiveComponent* OtherPrimitive = OtherOverlap.OverlapInfo.GetComponent();
3479         Если (OtherPrimitive && (OtherPrimitive->GetGenerateOverlapEvents() || bForceGatherOverlaps))
3481           Если (OtherPrimitive->bMultiBodyOverlap)
3484             Возвращает false
3486           Иначе
3486             Если (Cast<USkeletalMeshComponent>(OtherPrimitive) || Cast<USkeletalMeshComponent>(this))
3489               Возвращает false
3491             Иначе
3491               Если (OtherPrimitive->ComponentOverlapComponent(this, EndLocation, EndRotationQuat, UnusedQueryParams))
3493                 Вызывает OverlapsAtEndLocation.Add(OtherOverlap)
3500       Вызывает checkfSlow(OverlapsAtEndLocation.FindByPredicate(FPredicateOverlapHasSameActor(*Actor)) == nullptr, TEXT("Child overlaps should not be included in the SweptOverlaps() array in UPrimitiveComponent::ConvertSweptOverlapsToCurrentOverlaps()."))
3503       Записывает в bResult значение true
3505     Иначе
3507       Если (SweptOverlaps.Num() == 0 && AreAllCollideableDescendantsRelative())
3510         Вызывает GetOverlapsWithActor_Template(Actor, OverlapsAtEndLocation)
3511         Записывает в bResult значение true
3517 Возвращает bResult
```

<a id="sym-1287686"></a>

## UPrimitiveComponent::ConvertRotationOverlapsToCurrentOverlaps

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3521 · function

```
bool UPrimitiveComponent::ConvertRotationOverlapsToCurrentOverlaps(TArray<FOverlapInfo,AllocatorType> & OutOverlapsAtEndLocation,const TOverlapArrayView & CurrentOverlaps)
```

AST · строки 3521–3541

```
3523 Объявляет — bool bResult = false;
3524 Объявляет — const bool bForceGatherOverlaps = !ShouldCheckOverlapFlagToQueueOverlaps(*this);
3525 Если ((GetGenerateOverlapEvents() || bForceGatherOverlaps) && PrimitiveComponentCVars::bAllowCachedOverlapsCVar)
3527   Объявляет — const AActor* Actor = GetOwner();
3528   Если (Actor && Actor->GetRootComponent() == this)
3530     Если (PrimitiveComponentCVars::bEnableFastOverlapCheck)
3533       Вызывает OutOverlapsAtEndLocation.Reserve(OutOverlapsAtEndLocation.Num() + CurrentOverlaps.Num())
3534       Вызывает Algo::CopyIf(CurrentOverlaps, OutOverlapsAtEndLocation, FPredicateOverlapHasDifferentActor(*Actor))
3535       Записывает в bResult значение true
3540 Возвращает bResult
```

<a id="sym-1287687"></a>

## UPrimitiveComponent::GetOverlapsWithActor_Template

Source/Runtime/Engine/Classes/Components/PrimitiveComponent.h, строка 3544 · function

```
bool UPrimitiveComponent::GetOverlapsWithActor_Template(const AActor * Actor,TArray<FOverlapInfo,AllocatorType> & OutOverlaps) const
```

AST · строки 3544–3560

```
3546 Объявляет — const int32 InitialCount = OutOverlaps.Num();
3547 Если (Actor)
3549   Цикл — for (int32 OverlapIdx = 0; OverlapIdx < OverlappingComponents.Num(); ++OverlapIdx)
3551     Объявляет — UPrimitiveComponent const* const PrimComp = OverlappingComponents[OverlapIdx].OverlapInfo.Component.Get();
3552     Если (PrimComp && (PrimComp->GetOwner() == Actor))
3554       Вызывает OutOverlaps.Add(OverlappingComponents[OverlapIdx])
3559 Возвращает InitialCount != OutOverlaps.Num()
```

<a id="sym-1287688"></a>

## GetRectLightBarnDoorMaxAngle

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 13 · prototype

```
float GetRectLightBarnDoorMaxAngle()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321871)

<a id="sym-1287689"></a>

## CalculateRectLightCullingBarnExtentAndDepth

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 15 · prototype

```
void CalculateRectLightCullingBarnExtentAndDepth(float Size,float Length,float AngleRad,float Radius,float & OutExtent,float & OutDepth)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321873)

<a id="sym-1287690"></a>

## CalculateRectLightBarnCorners

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 16 · prototype

```
void CalculateRectLightBarnCorners(float SourceWidth,float SourceHeight,float BarnExtent,float BarnDepth,TStaticArray<FVector,8> & OutCorners)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321874)

<a id="sym-1287691"></a>

## URectLightComponent::SetSourceTexture

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 78 · prototype

```
void URectLightComponent::SetSourceTexture(UTexture * NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321877)

<a id="sym-1287692"></a>

## URectLightComponent::SetSourceWidth

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 81 · prototype

```
void URectLightComponent::SetSourceWidth(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321878)

<a id="sym-1287693"></a>

## URectLightComponent::SetSourceHeight

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 84 · prototype

```
void URectLightComponent::SetSourceHeight(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321879)

<a id="sym-1287694"></a>

## URectLightComponent::SetBarnDoorAngle

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 87 · prototype

```
void URectLightComponent::SetBarnDoorAngle(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321881)

<a id="sym-1287695"></a>

## URectLightComponent::SetBarnDoorLength

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 90 · prototype

```
void URectLightComponent::SetBarnDoorLength(float NewValue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321880)

<a id="sym-1287696"></a>

## URectLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 94 · prototype

```
float URectLightComponent::ComputeLightBrightness() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321882)

<a id="sym-1287697"></a>

## URectLightComponent::SetLightBrightness

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 96 · prototype

```
void URectLightComponent::SetLightBrightness(float InBrightness)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321883)

<a id="sym-1287698"></a>

## URectLightComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 97 · prototype

```
bool URectLightComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321884)

<a id="sym-1287699"></a>

## URectLightComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 98 · prototype

```
void URectLightComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321885)

<a id="sym-1287700"></a>

## URectLightComponent::GetLightType

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 102 · prototype

```
ELightComponentType URectLightComponent::GetLightType() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321888)

Комментарий исходника

```
~ Begin ULightComponent Interface.
```

<a id="sym-1287701"></a>

## URectLightComponent::GetUniformPenumbraSize

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 103 · prototype

```
float URectLightComponent::GetUniformPenumbraSize() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321889)

<a id="sym-1287702"></a>

## URectLightComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 104 · prototype

```
FLightSceneProxy * URectLightComponent::CreateSceneProxy() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321876)

<a id="sym-1287703"></a>

## URectLightComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 106 · prototype

```
void URectLightComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321890)

<a id="sym-1287704"></a>

## URectLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 109 · prototype

```
void URectLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321891)

<a id="sym-1287705"></a>

## URectLightComponent::Serialize

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 113 · prototype

```
void URectLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321892)

<a id="sym-1287706"></a>

## URectLightComponent::PostLoad

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 114 · prototype

```
void URectLightComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321893)

<a id="sym-1287707"></a>

## URectLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 116 · function

```
FRectLightSceneProxyDesc URectLightComponent::BuildSceneProxyDesc(const URectLightComponent & InLightComponent)
```

AST · строки 116–121

```
118 Объявляет — FRectLightSceneProxyDesc ProxyDesc;
119 Вызывает BuildSceneProxyDesc(InLightComponent, ProxyDesc)
120 Возвращает ProxyDesc
```

<a id="sym-1287708"></a>

## URectLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 125 · prototype

```
void URectLightComponent::BuildSceneProxyDesc(const URectLightComponent & InLightComponent,FRectLightSceneProxyDesc & OutProxyDesc)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321894)

<a id="sym-1287709"></a>

## URectLightComponent::ValidateTexture

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 129 · prototype

```
void URectLightComponent::ValidateTexture() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321886)

Комментарий исходника

```
Validate source texture is of a valid type.
```

<a id="sym-1287710"></a>

## URectLightComponent::ShouldFilterSourceTexture

Source/Runtime/Engine/Classes/Components/RectLightComponent.h, строка 132 · prototype

```
bool URectLightComponent::ShouldFilterSourceTexture(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321887)

<a id="sym-1287711"></a>

## UReflectionCaptureComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 96 · prototype

```
FReflectionCaptureProxy * UReflectionCaptureComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321938)

Комментарий исходника

```
Callback to create the rendering thread mirror.
```

<a id="sym-1287712"></a>

## UReflectionCaptureComponent::UpdatePreviewShape

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 99 · prototype

```
void UReflectionCaptureComponent::UpdatePreviewShape()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321939)

Комментарий исходника

```
Called to update the preview shapes when something they are dependent on has changed.
```

<a id="sym-1287713"></a>

## UReflectionCaptureComponent::MarkDirtyForRecaptureOrUpload

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 102 · prototype

```
void UReflectionCaptureComponent::MarkDirtyForRecaptureOrUpload()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321945)

Комментарий исходника

```
Adds the capture to the capture queue processed by UpdateReflectionCaptureContents.
```

<a id="sym-1287714"></a>

## UReflectionCaptureComponent::MarkDirtyForRecapture

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 105 · prototype

```
void UReflectionCaptureComponent::MarkDirtyForRecapture()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321946)

Комментарий исходника

```
Generates a new MapBuildDataId and adds the capture to the capture queue processed by UpdateReflectionCaptureContents.
```

<a id="sym-1287715"></a>

## UReflectionCaptureComponent::SetCaptureCompleted

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 108 · function

```
void UReflectionCaptureComponent::SetCaptureCompleted()
```

Выполняет присваивание bNeedsRecaptureOrUpload из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в bNeedsRecaptureOrUpload значение false
```

<a id="sym-1287716"></a>

## UReflectionCaptureComponent::GetInfluenceBoundingRadius

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 111 · prototype

```
float UReflectionCaptureComponent::GetInfluenceBoundingRadius() const
```

Явное объявление · строки 111–111

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1287717"></a>

## UReflectionCaptureComponent::UpdateReflectionCaptureContents

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 117 · prototype

```
void UReflectionCaptureComponent::UpdateReflectionCaptureContents(UWorld * WorldToUpdate,const TCHAR * CaptureReason=nullptr,bool bVerifyOnlyCapturing=false,bool bCapturingForMobile=false,bool bInsideTick=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321947)

Комментарий исходника

```
Generally called each tick to recapture any queued reflection captures.  In some cases, it's also called from Editor utility functions or commands.
Set "bInsideTick" to true if called from inside a Tick function, indicating a render frame is already active, and the capture doesn't need to start one.
```

<a id="sym-1287718"></a>

## UReflectionCaptureComponent::HasReflectionCapturesToUpdate

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 119 · prototype

```
bool UReflectionCaptureComponent::HasReflectionCapturesToUpdate()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321949)

<a id="sym-1287719"></a>

## UReflectionCaptureComponent::GetMapBuildData

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 121 · prototype

```
class:FReflectionCaptureMapBuildData * UReflectionCaptureComponent::GetMapBuildData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321901)

<a id="sym-1287720"></a>

## UReflectionCaptureComponent::IsEncodedHDRCubemapTextureRequired

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 123 · prototype

```
bool UReflectionCaptureComponent::IsEncodedHDRCubemapTextureRequired(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321902)

<a id="sym-1287721"></a>

## UReflectionCaptureComponent::AllocateEncodedHDRCubemapTexture

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 125 · prototype

```
void UReflectionCaptureComponent::AllocateEncodedHDRCubemapTexture(FStaticShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321932)

<a id="sym-1287722"></a>

## UReflectionCaptureComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 127 · prototype

```
void UReflectionCaptureComponent::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321903)

<a id="sym-1287723"></a>

## UReflectionCaptureComponent::GetReflectionCaptureSize

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 129 · prototype

```
int32 UReflectionCaptureComponent::GetReflectionCaptureSize()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321899)

<a id="sym-1287724"></a>

## UReflectionCaptureComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 132 · prototype

```
void UReflectionCaptureComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321924)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287725"></a>

## UReflectionCaptureComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 133 · prototype

```
void UReflectionCaptureComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321933)

<a id="sym-1287726"></a>

## UReflectionCaptureComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 134 · prototype

```
void UReflectionCaptureComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321925)

<a id="sym-1287727"></a>

## UReflectionCaptureComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 135 · prototype

```
void UReflectionCaptureComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321934)

<a id="sym-1287728"></a>

## UReflectionCaptureComponent::PostInitProperties

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 139 · prototype

```
void UReflectionCaptureComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321935)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287729"></a>

## UReflectionCaptureComponent::Serialize

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 140 · prototype

```
void UReflectionCaptureComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321937)

<a id="sym-1287730"></a>

## UReflectionCaptureComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 142 · prototype

```
bool UReflectionCaptureComponent::CanEditChange(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321940)

<a id="sym-1287731"></a>

## UReflectionCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 143 · prototype

```
void UReflectionCaptureComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321941)

<a id="sym-1287732"></a>

## UReflectionCaptureComponent::PreFeatureLevelChange

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 144 · prototype

```
void UReflectionCaptureComponent::PreFeatureLevelChange(ERHIFeatureLevel::Type PendingFeatureLevel)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321950)

<a id="sym-1287733"></a>

## UReflectionCaptureComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 146 · prototype

```
void UReflectionCaptureComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321942)

<a id="sym-1287734"></a>

## UReflectionCaptureComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 147 · prototype

```
bool UReflectionCaptureComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321943)

<a id="sym-1287735"></a>

## UReflectionCaptureComponent::FinishDestroy

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 148 · prototype

```
void UReflectionCaptureComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321944)

<a id="sym-1287736"></a>

## UReflectionCaptureComponent::IsRuntimeCapture

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 153 · function

```
bool UReflectionCaptureComponent::IsRuntimeCapture() const
```

AST · строки 153–153

```
153 Возвращает bRuntimeCapture
```

<a id="sym-1287737"></a>

## UReflectionCaptureComponent::RefreshCapture

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 162 · prototype

```
void UReflectionCaptureComponent::RefreshCapture(bool bFastRender=false,bool bSmoothBlend=false)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321900)

Комментарий исходника

```
Request this runtime capture to refresh on the next available frame.  If bFastRender is true, the capture renders all
6 faces in a single frame rather than timeslicing across frames.  If bSmoothBlend is true and a blend slot is available
(see r.ReflectionCapture.Runtime.SmoothBlendSlots), the capture will cross-fade from its old content to the newly
rendered content over r.ReflectionCapture.Runtime.SmoothBlendTime seconds; if no slot is free the refresh pops.
```

<a id="sym-1287738"></a>

## UReflectionCaptureComponent::SerializeLegacyData

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 230 · prototype

```
void UReflectionCaptureComponent::SerializeLegacyData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321936)

Комментарий исходника

```
void UpdateDerivedData(FReflectionCaptureFullHDR* NewDerivedData);
```

<a id="sym-1287739"></a>

## UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 232 · prototype

```
void UReflectionCaptureComponent::SafeReleaseEncodedHDRCubemapTexture()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321926)

<a id="sym-1287740"></a>

## UReflectionCaptureComponent::RuntimeCaptureResetState

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 235 · function

```
void UReflectionCaptureComponent::RuntimeCaptureResetState()
```

AST · строки 235–243

```
237 Записывает в RuntimeLastRenderedFrame значение 0
238 Записывает в RuntimeFade значение {}
239 Записывает в bRefreshRequested значение false
240 Записывает в bFastRenderRequested значение false
241 Записывает в bSmoothBlendRequested значение false
242 Записывает в bRefreshInFlight значение false
```

<a id="sym-1287741"></a>

## UReflectionCaptureComponent::IsRuntimeCaptureFadingOut

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 246 · function

```
bool UReflectionCaptureComponent::IsRuntimeCaptureFadingOut() const
```

Результат определяет оператор == для левого операнда RuntimeFade.TargetValue и правого операнда 0.0f.

AST · строки 246–249

```
248 Возвращает RuntimeFade.TargetValue == 0.0f
```

<a id="sym-1287742"></a>

## UReflectionCaptureComponent::ComputeCurrentRuntimeCaptureFade

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 252 · prototype

```
float UReflectionCaptureComponent::ComputeCurrentRuntimeCaptureFade(double Now,float Duration) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321928)

Комментарий исходника

```
Compute the current blend value for the supplied time and fade duration.
```

<a id="sym-1287743"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeIn

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 255 · prototype

```
void UReflectionCaptureComponent::RuntimeCaptureFadeIn(double Now,float FromValue,TArray<FRuntimeFadeEntry> & BlendQueue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321929)

Комментарий исходника

```
Begin a fade toward 1 (active), from StartValue.  Used for initial activation or reversing a fade-out.
```

<a id="sym-1287744"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeOut

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 258 · prototype

```
void UReflectionCaptureComponent::RuntimeCaptureFadeOut(double Now,float FromValue,TArray<FRuntimeFadeEntry> & BlendQueue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321930)

Комментарий исходника

```
Begin a fade toward 0 (eviction) starting from the current blend value.
```

<a id="sym-1287745"></a>

## UReflectionCaptureComponent::RuntimeCaptureFadeSet

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 261 · prototype

```
void UReflectionCaptureComponent::RuntimeCaptureFadeSet(float Value,TArray<FRuntimeFadeEntry> & BlendQueue)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321931)

Комментарий исходника

```
Set fade to given steady state value.
```

<a id="sym-1287746"></a>

## GenerateEncodedHDRData

Source/Runtime/Engine/Classes/Components/ReflectionCaptureComponent.h, строка 267 · prototype

```
void GenerateEncodedHDRData(const TArray<uint8> & FullHDRData,int32 CubemapSize,TArray<uint8> & OutEncodedHDRData)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321915)

<a id="sym-1287747"></a>

## URuntimeVirtualTextureComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 151 · prototype

```
URuntimeVirtualTextureComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FGetHidePrimitivesDelegate,bool &,bool &)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FGetHidePrimitivesDelegate,bool &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1287748"></a>

## URuntimeVirtualTextureComponent::Invalidate

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 165 · prototype

```
void URuntimeVirtualTextureComponent::Invalidate(FBoxSphereBounds const & WorldBounds,EVTInvalidatePriority InvalidatePriority=EVTInvalidatePriority::High)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321986)

Комментарий исходника

```
This function marks an area of the runtime virtual texture as dirty.
@param WorldBounds : The world space bounds of the pages to invalidate.
@param InvalidatePriority Allows the pages affected by this area to get processed in priority. 
This allows increased responsiveness when there are more pages being updated than can be handled in a given frame (throttling)
```

<a id="sym-1287749"></a>

## URuntimeVirtualTextureComponent::RequestPreload

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 173 · prototype

```
void URuntimeVirtualTextureComponent::RequestPreload(FBoxSphereBounds const & WorldBounds,int32 Level)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321987)

Комментарий исходника

```
Request preload of an area of the runtime virtual texture at a given mip level. 
@param WorldBounds : The world space bounds of the pages to preload.
@param Level : The mip map level to preload.
```

<a id="sym-1287750"></a>

## URuntimeVirtualTextureComponent::SetVirtualTexture

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 176 · prototype

```
void URuntimeVirtualTextureComponent::SetVirtualTexture(URuntimeVirtualTexture * InVirtualTexture)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321977)

Комментарий исходника

```
Set the runtime virtual texture object on this component.
```

<a id="sym-1287751"></a>

## URuntimeVirtualTextureComponent::GetVirtualTexture

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 179 · function

```
URuntimeVirtualTexture * URuntimeVirtualTextureComponent::GetVirtualTexture() const
```

AST · строки 179–179

```
179 Возвращает VirtualTexture
```

<a id="sym-1287752"></a>

## URuntimeVirtualTextureComponent::IsEnabledInScene

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 182 · prototype

```
bool URuntimeVirtualTextureComponent::IsEnabledInScene() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321985)

Комментарий исходника

```
Get if the runtime virtual texture should be fully instantiated by it's render proxy.
```

<a id="sym-1287753"></a>

## URuntimeVirtualTextureComponent::GetCustomMaterialData

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 185 · prototype

```
FVector4f URuntimeVirtualTextureComponent::GetCustomMaterialData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321999)

Комментарий исходника

```
Public getter for the custom material data on this component.
```

<a id="sym-1287754"></a>

## URuntimeVirtualTextureComponent::IsScalable

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 188 · function

```
bool URuntimeVirtualTextureComponent::IsScalable() const
```

AST · строки 188–188

```
188 Возвращает bEnableScalability
```

<a id="sym-1287755"></a>

## URuntimeVirtualTextureComponent::GetScalabilityGroup

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 191 · function

```
uint32 URuntimeVirtualTextureComponent::GetScalabilityGroup() const
```

AST · строки 191–191

```
191 Возвращает ScalabilityGroup
```

<a id="sym-1287756"></a>

## URuntimeVirtualTextureComponent::GetHidePrimitivesDelegate

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 194 · function

```
FGetHidePrimitivesDelegate & URuntimeVirtualTextureComponent::GetHidePrimitivesDelegate()
```

Границы Ctags · строки 194–194

```
194 Возвращает HidePrimitivesDelegate
```

<a id="sym-1287757"></a>

## URuntimeVirtualTextureComponent::GetHidePrimitiveSettings

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 197 · prototype

```
void URuntimeVirtualTextureComponent::GetHidePrimitiveSettings(bool & OutHidePrimitiveEditor,bool & OutHidePrimitiveGame) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321978)

Комментарий исходника

```
Get the full hide primitive state including the evaluating the GetHidePrimitivesDelegate delegate.
```

<a id="sym-1287758"></a>

## URuntimeVirtualTextureComponent::GetStreamingTexture

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 200 · function

```
UVirtualTextureBuilder * URuntimeVirtualTextureComponent::GetStreamingTexture() const
```

AST · строки 200–200

```
200 Возвращает StreamingTexture
```

<a id="sym-1287759"></a>

## URuntimeVirtualTextureComponent::NumStreamingMips

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 203 · function

```
int32 URuntimeVirtualTextureComponent::NumStreamingMips() const
```

Возвращает результат FMath::Clamp с аргументами StreamLowMips, 0, 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает FMath::Clamp(StreamLowMips, 0, 12)
```

<a id="sym-1287760"></a>

## URuntimeVirtualTextureComponent::IsStreamingLowMips

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 206 · prototype

```
bool URuntimeVirtualTextureComponent::IsStreamingLowMips(EShadingPath ShadingPath) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321993)

Комментарий исходника

```
Get if we want to use any streaming low mips on this component.
```

<a id="sym-1287761"></a>

## URuntimeVirtualTextureComponent::IsStreamingLowMipsOnly

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 209 · prototype

```
bool URuntimeVirtualTextureComponent::IsStreamingLowMipsOnly()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321994)

Комментарий исходника

```
Public getter for using streaming low mips only.
```

<a id="sym-1287762"></a>

## URuntimeVirtualTextureComponent::GetStreamingMipsFixedColor

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 212 · prototype

```
FLinearColor URuntimeVirtualTextureComponent::GetStreamingMipsFixedColor() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322002)

Комментарий исходника

```
Public getter for streaming mips fixed color.
```

<a id="sym-1287763"></a>

## URuntimeVirtualTextureComponent::GetLossyCompressionAmount

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 215 · function

```
TEnumAsByte<ETextureLossyCompressionAmount> URuntimeVirtualTextureComponent::GetLossyCompressionAmount() const
```

AST · строки 215–215

```
215 Возвращает LossyCompressionAmount
```

<a id="sym-1287764"></a>

## URuntimeVirtualTextureComponent::IsStreamingTextureInvalid

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 218 · prototype

```
bool URuntimeVirtualTextureComponent::IsStreamingTextureInvalid(EShadingPath ShadingPath) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321996)

Комментарий исходника

```
Returns whether the StreamingTexure contents is valid for use for the specified shading path
```

<a id="sym-1287765"></a>

## URuntimeVirtualTextureComponent::GetPriority

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 221 · prototype

```
EVTProducerPriority URuntimeVirtualTextureComponent::GetPriority() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321998)

Комментарий исходника

```
Public getter for priority setting.
```

<a id="sym-1287766"></a>

## URuntimeVirtualTextureComponent::GetStreamingTextureStatus

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 232 · prototype

```
EStreamingTextureStatusFlags URuntimeVirtualTextureComponent::GetStreamingTextureStatus(EShadingPath ShadingPath) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321997)

Комментарий исходника

```
Returns the status of the StreamingTexure contents for the specified shading path
```

<a id="sym-1287767"></a>

## URuntimeVirtualTextureComponent::IsStreamingTextureInvalid

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 236 · prototype

```
bool URuntimeVirtualTextureComponent::IsStreamingTextureInvalid() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1322000)

Комментарий исходника

```
Returns whether the StreamingTexure contents is valid for use, taking into account all rendering modes
```

<a id="sym-1287768"></a>

## URuntimeVirtualTextureComponent::GetStreamingTextureStatus

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 238 · prototype

```
EStreamingTextureStatusFlags URuntimeVirtualTextureComponent::GetStreamingTextureStatus() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322001)

Комментарий исходника

```
Returns the status of the StreamingTexure contents, taking into account all rendering modes
```

<a id="sym-1287769"></a>

## URuntimeVirtualTextureComponent::SetStreamingTexture

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 240 · function

```
void URuntimeVirtualTextureComponent::SetStreamingTexture(UVirtualTextureBuilder * InTexture)
```

Выполняет присваивание StreamingTexture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–240

```
240 Записывает в StreamingTexture значение InTexture
```

<a id="sym-1287770"></a>

## URuntimeVirtualTextureComponent::InitializeStreamingTexture

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 242 · prototype

```
void URuntimeVirtualTextureComponent::InitializeStreamingTexture(EShadingPath ShadingPath,uint32 InSizeX,uint32 InSizeY,uint8 * InData)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322005)

Комментарий исходника

```
Initialize the low mip streaming texture with the passed in size and data.
```

<a id="sym-1287771"></a>

## URuntimeVirtualTextureComponent::SetBoundsAlignActor

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 247 · prototype

```
void URuntimeVirtualTextureComponent::SetBoundsAlignActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321989)

Комментарий исходника

```
Get the BoundsAlignActor on this component.
```

<a id="sym-1287772"></a>

## URuntimeVirtualTextureComponent::GetBoundsAlignActor

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 249 · function

```
TSoftObjectPtr<AActor> & URuntimeVirtualTextureComponent::GetBoundsAlignActor()
```

Границы Ctags · строки 249–249

```
249 Возвращает BoundsAlignActor
```

<a id="sym-1287773"></a>

## URuntimeVirtualTextureComponent::GetSnapBoundsToLandscape

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 251 · function

```
bool URuntimeVirtualTextureComponent::GetSnapBoundsToLandscape() const
```

AST · строки 251–251

```
251 Возвращает bSnapBoundsToLandscape
```

<a id="sym-1287774"></a>

## URuntimeVirtualTextureComponent::GetExpandBounds

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 253 · function

```
float URuntimeVirtualTextureComponent::GetExpandBounds() const
```

AST · строки 253–253

```
253 Возвращает ExpandBounds
```

<a id="sym-1287775"></a>

## URuntimeVirtualTextureComponent::GetTexelSnapTransform

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 256 · prototype

```
FTransform URuntimeVirtualTextureComponent::GetTexelSnapTransform() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321990)

Комментарий исходника

```
Get a translation to account for any vertex sample offset from the use of bSnapBoundsToLandscape.
```

<a id="sym-1287776"></a>

## URuntimeVirtualTextureComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 260 · prototype

```
void URuntimeVirtualTextureComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321971)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287777"></a>

## URuntimeVirtualTextureComponent::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 261 · prototype

```
bool URuntimeVirtualTextureComponent::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321972)

<a id="sym-1287778"></a>

## URuntimeVirtualTextureComponent::Serialize

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 262 · prototype

```
void URuntimeVirtualTextureComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321974)

<a id="sym-1287779"></a>

## URuntimeVirtualTextureComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 264 · prototype

```
bool URuntimeVirtualTextureComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322006)

<a id="sym-1287780"></a>

## URuntimeVirtualTextureComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 266 · prototype

```
void URuntimeVirtualTextureComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321980)

<a id="sym-1287781"></a>

## URuntimeVirtualTextureComponent::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 270 · prototype

```
bool URuntimeVirtualTextureComponent::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321979)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287782"></a>

## URuntimeVirtualTextureComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 271 · prototype

```
void URuntimeVirtualTextureComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321981)

<a id="sym-1287783"></a>

## URuntimeVirtualTextureComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 272 · prototype

```
void URuntimeVirtualTextureComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321982)

<a id="sym-1287784"></a>

## URuntimeVirtualTextureComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 273 · prototype

```
void URuntimeVirtualTextureComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321983)

<a id="sym-1287785"></a>

## URuntimeVirtualTextureComponent::CheckForErrors

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 275 · prototype

```
void URuntimeVirtualTextureComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322007)

<a id="sym-1287786"></a>

## URuntimeVirtualTextureComponent::OnRegister

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 281 · prototype

```
void URuntimeVirtualTextureComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321975)

<a id="sym-1287787"></a>

## URuntimeVirtualTextureComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 282 · prototype

```
void URuntimeVirtualTextureComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321976)

<a id="sym-1287788"></a>

## URuntimeVirtualTextureComponent::CalcBounds

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 284 · prototype

```
FBoxSphereBounds URuntimeVirtualTextureComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321988)

<a id="sym-1287789"></a>

## URuntimeVirtualTextureComponent::CalculateStreamingTextureSettingsHash

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 289 · prototype

```
uint64 URuntimeVirtualTextureComponent::CalculateStreamingTextureSettingsHash() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321992)

Комментарий исходника

```
Calculate a hash used to determine if the StreamingTexture contents are valid for use. The hash doesn't include whether the contents are up to date.
```

<a id="sym-1287790"></a>

## URuntimeVirtualTextureComponent::IsActiveInWorld

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 292 · prototype

```
bool URuntimeVirtualTextureComponent::IsActiveInWorld() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321973)

Комментарий исходника

```
@return true if the owning World is one where URuntimeVirtualTextureComponent should actually do anything (avoids updating RVT for non-game/PIE/editor world types)
```

<a id="sym-1287791"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Components/RuntimeVirtualTextureComponent.h, строка 299 · prototype

```
ENUM_CLASS_FLAGS(URuntimeVirtualTextureComponent::EStreamingTextureStatusFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1287792"></a>

## FEngineShowFlagsSetting::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 44 · prototype

```
FEngineShowFlagsSetting::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1287793"></a>

## FEngineShowFlagsSetting::operator ==

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 53 · function

```
bool FEngineShowFlagsSetting::operator ==(const FEngineShowFlagsSetting & Other) const
```

AST · строки 53–56

```
55 Возвращает ShowFlagName == Other.ShowFlagName && Other.Enabled == Enabled
```

<a id="sym-1287794"></a>

## USceneCaptureComponent::GetShowFlagSettings

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 193 · prototype

```
const TArray<FEngineShowFlagsSetting> & USceneCaptureComponent::GetShowFlagSettings() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322020)

Комментарий исходника

```
Get the show flag settings.
```

<a id="sym-1287795"></a>

## USceneCaptureComponent::SetShowFlagSettings

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 197 · prototype

```
void USceneCaptureComponent::SetShowFlagSettings(const TArray<FEngineShowFlagsSetting> & InShowFlagSettings)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322021)

Комментарий исходника

```
Set the show flag settings.
```

<a id="sym-1287796"></a>

## USceneCaptureComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 207 · prototype

```
void USceneCaptureComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322022)

<a id="sym-1287797"></a>

## USceneCaptureComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 210 · prototype

```
void USceneCaptureComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322026)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287798"></a>

## USceneCaptureComponent::OnRegister

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 211 · prototype

```
void USceneCaptureComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322025)

<a id="sym-1287799"></a>

## USceneCaptureComponent::HideComponent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 216 · prototype

```
void USceneCaptureComponent::HideComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322028)

Комментарий исходника

```
Adds the component to our list of hidden components.
```

<a id="sym-1287800"></a>

## USceneCaptureComponent::HideActorComponents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 223 · prototype

```
void USceneCaptureComponent::HideActorComponents(AActor * InActor,const bool bIncludeFromChildActors=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322029)

Комментарий исходника

```
Adds all primitive components in the actor to our list of hidden components.
@param bIncludeFromChildActors Whether to include the components from child actors
```

<a id="sym-1287801"></a>

## USceneCaptureComponent::ShowOnlyComponent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 227 · prototype

```
void USceneCaptureComponent::ShowOnlyComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322030)

Комментарий исходника

```
Adds the component to our list of show-only components.
```

<a id="sym-1287802"></a>

## USceneCaptureComponent::ShowOnlyActorComponents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 234 · prototype

```
void USceneCaptureComponent::ShowOnlyActorComponents(AActor * InActor,const bool bIncludeFromChildActors=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322031)

Комментарий исходника

```
Adds all primitive components in the actor to our list of show-only components.
@param bIncludeFromChildActors Whether to include the components from child actors
```

<a id="sym-1287803"></a>

## USceneCaptureComponent::RemoveShowOnlyComponent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 238 · prototype

```
void USceneCaptureComponent::RemoveShowOnlyComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322032)

Комментарий исходника

```
Removes a component from the Show Only list.
```

<a id="sym-1287804"></a>

## USceneCaptureComponent::RemoveShowOnlyActorComponents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 245 · prototype

```
void USceneCaptureComponent::RemoveShowOnlyActorComponents(AActor * InActor,const bool bIncludeFromChildActors=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322033)

Комментарий исходника

```
Removes an actor's components from the Show Only list.
@param bIncludeFromChildActors Whether to remove the components from child actors
```

<a id="sym-1287805"></a>

## USceneCaptureComponent::ClearShowOnlyComponents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 249 · prototype

```
void USceneCaptureComponent::ClearShowOnlyComponents()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322034)

Комментарий исходника

```
Clears the Show Only list.
```

<a id="sym-1287806"></a>

## USceneCaptureComponent::ClearHiddenComponents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 253 · prototype

```
void USceneCaptureComponent::ClearHiddenComponents()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322035)

Комментарий исходника

```
Clears the hidden list.
```

<a id="sym-1287807"></a>

## USceneCaptureComponent::SetCaptureSortPriority

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 257 · prototype

```
void USceneCaptureComponent::SetCaptureSortPriority(int32 NewCaptureSortPriority)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322036)

Комментарий исходника

```
Changes the value of TranslucentSortPriority.
```

<a id="sym-1287808"></a>

## USceneCaptureComponent::GetViewState

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 260 · prototype

```
FSceneViewStateInterface * USceneCaptureComponent::GetViewState(int32 ViewIndex)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322037)

Комментарий исходника

```
Returns the view state, if any, and allocates one if needed. This function can return NULL, e.g. when bCaptureEveryFrame is false.
```

<a id="sym-1287809"></a>

## USceneCaptureComponent::CanEditChange

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 263 · prototype

```
bool USceneCaptureComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322039)

<a id="sym-1287810"></a>

## USceneCaptureComponent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 264 · prototype

```
void USceneCaptureComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322040)

<a id="sym-1287811"></a>

## USceneCaptureComponent::Serialize

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 267 · prototype

```
void USceneCaptureComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322041)

<a id="sym-1287812"></a>

## USceneCaptureComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 269 · prototype

```
void USceneCaptureComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322045)

<a id="sym-1287813"></a>

## USceneCaptureComponent::PostLoad

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 270 · prototype

```
void USceneCaptureComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322019)

<a id="sym-1287814"></a>

## USceneCaptureComponent::GetViewOwner

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 273 · function

```
const AActor * USceneCaptureComponent::GetViewOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 273–273

```
273 Возвращает nullptr
```

<a id="sym-1287815"></a>

## USceneCaptureComponent::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 275 · prototype

```
void USceneCaptureComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322027)

<a id="sym-1287816"></a>

## USceneCaptureComponent::UpdateDeferredCaptures

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 277 · prototype

```
void USceneCaptureComponent::UpdateDeferredCaptures(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322042)

<a id="sym-1287817"></a>

## USceneCaptureComponent::Is2D

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 280 · function

```
bool USceneCaptureComponent::Is2D() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 280–280

```
280 Возвращает false
```

<a id="sym-1287818"></a>

## USceneCaptureComponent::IsCube

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 283 · function

```
bool USceneCaptureComponent::IsCube() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–283

```
283 Возвращает false
```

<a id="sym-1287819"></a>

## USceneCaptureComponent::SetFrameUpdated

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 286 · function

```
bool USceneCaptureComponent::SetFrameUpdated()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–286

```
286 Возвращает false
```

<a id="sym-1287820"></a>

## USceneCaptureComponent::UpdateSceneCaptureContents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 289 · function

```
void USceneCaptureComponent::UpdateSceneCaptureContents(FSceneInterface * Scene)
```

Границы Ctags · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1287821"></a>

## USceneCaptureComponent::UpdateSceneCaptureContents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 291 · function

```
void USceneCaptureComponent::UpdateSceneCaptureContents(FSceneInterface * Scene,class ISceneRenderBuilder & SceneRenderBuilder)
```

Границы Ctags · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1287822"></a>

## USceneCaptureComponent::IsUnlit

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 299 · function

```
bool USceneCaptureComponent::IsUnlit() const
```

AST · строки 299–303

```
301 Возвращает CaptureSource == SCS_SceneDepth || CaptureSource == SCS_DeviceDepth || CaptureSource == SCS_Normal || CaptureSource == SCS_BaseColor || (ShowFlags.Lighting == false && (CaptureSource == SCS_SceneColorHDR || CaptureSource == SCS_SceneColorHDRNoAlpha || CaptureSource == SCS_SceneColorSceneDepth))
```

<a id="sym-1287823"></a>

## USceneCaptureComponent::UpdateShowFlags

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 307 · prototype

```
void USceneCaptureComponent::UpdateShowFlags()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322038)

Комментарий исходника

```
Update the show flags from our show flags settings (ideally, you'd be able to set this more directly, but currently unable to make FEngineShowFlags a UStruct to use it as a FProperty...)
```

<a id="sym-1287824"></a>

## USceneCaptureComponent::RegisterDelegates

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 309 · prototype

```
void USceneCaptureComponent::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322017)

<a id="sym-1287825"></a>

## USceneCaptureComponent::UnregisterDelegates

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 310 · prototype

```
void USceneCaptureComponent::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322018)

<a id="sym-1287826"></a>

## USceneCaptureComponent::ReleaseGarbageReferences

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 311 · prototype

```
void USceneCaptureComponent::ReleaseGarbageReferences()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322023)

<a id="sym-1287827"></a>

## USceneCaptureComponent::IsCulledByDetailMode

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent.h, строка 313 · prototype

```
bool USceneCaptureComponent::IsCulledByDetailMode() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322046)

<a id="sym-1287828"></a>

## USceneCaptureComponent2D::ShouldRenderInMainRenderer

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 210 · function

```
bool USceneCaptureComponent2D::ShouldRenderInMainRenderer() const
```

AST · строки 210–213

```
212 Возвращает bRenderInMainRenderer && (CaptureSource == ESceneCaptureSource::SCS_SceneDepth || CaptureSource == ESceneCaptureSource::SCS_DeviceDepth || CaptureSource == ESceneCaptureSource::SCS_BaseColor || CaptureSource == ESceneCaptureSource::SCS_Normal || CaptureSource == ESceneCaptureSource::SCS_SceneColorHDR || CaptureSource == ESceneCaptureSource::SCS_SceneColorHDRNoAlpha || CaptureSource == ESceneCaptureSource::SCS_SceneColorSceneDepth)
```

<a id="sym-1287829"></a>

## USceneCaptureComponent2D::ShouldRenderWithMainViewResolution

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 215 · function

```
bool USceneCaptureComponent2D::ShouldRenderWithMainViewResolution() const
```

AST · строки 215–218

```
217 Возвращает bMainViewResolution || (ShouldRenderInMainRenderer() && (!UserSceneTextureBaseColor.IsNone() || !UserSceneTextureNormal.IsNone() || !UserSceneTextureSceneColor.IsNone()))
```

<a id="sym-1287830"></a>

## USceneCaptureComponent2D::ShouldRenderWithMainViewFamily

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 220 · function

```
bool USceneCaptureComponent2D::ShouldRenderWithMainViewFamily() const
```

AST · строки 220–223

```
222 Возвращает bMainViewFamily || bMainViewCamera || ShouldRenderWithMainViewResolution()
```

<a id="sym-1287831"></a>

## USceneCaptureComponent2D::ShouldRenderWithMainViewCamera

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 225 · function

```
bool USceneCaptureComponent2D::ShouldRenderWithMainViewCamera() const
```

AST · строки 225–228

```
227 Возвращает bMainViewCamera
```

<a id="sym-1287832"></a>

## USceneCaptureComponent2D::ShouldIgnoreScreenPercentage

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 230 · function

```
bool USceneCaptureComponent2D::ShouldIgnoreScreenPercentage() const
```

AST · строки 230–234

```
233 Возвращает ShouldRenderInMainRenderer() ? bIgnoreScreenPercentage && UserSceneTextureBaseColor.IsNone() && UserSceneTextureNormal.IsNone() && UserSceneTextureSceneColor.IsNone() : bIgnoreScreenPercentage
```

<a id="sym-1287833"></a>

## USceneCaptureComponent2D::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 246 · prototype

```
void USceneCaptureComponent2D::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322057)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287834"></a>

## USceneCaptureComponent2D::OnRegister

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 247 · prototype

```
void USceneCaptureComponent2D::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322048)

<a id="sym-1287835"></a>

## USceneCaptureComponent2D::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 248 · prototype

```
void USceneCaptureComponent2D::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322049)

<a id="sym-1287836"></a>

## USceneCaptureComponent2D::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 249 · function

```
bool USceneCaptureComponent2D::RequiresGameThreadEndOfFrameUpdates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–253

```
252 Возвращает true
```

<a id="sym-1287837"></a>

## USceneCaptureComponent2D::TickComponent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 254 · prototype

```
void USceneCaptureComponent2D::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322050)

<a id="sym-1287838"></a>

## USceneCaptureComponent2D::ResetOrthographicTilingCounter

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 257 · prototype

```
void USceneCaptureComponent2D::ResetOrthographicTilingCounter()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322051)

Комментарий исходника

```
Reset Orthographic tiling counter
```

<a id="sym-1287839"></a>

## USceneCaptureComponent2D::CanEditChange

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 263 · prototype

```
bool USceneCaptureComponent2D::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322059)

<a id="sym-1287840"></a>

## USceneCaptureComponent2D::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 264 · prototype

```
void USceneCaptureComponent2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322060)

<a id="sym-1287841"></a>

## USceneCaptureComponent2D::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 267 · prototype

```
void USceneCaptureComponent2D::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322056)

<a id="sym-1287842"></a>

## USceneCaptureComponent2D::Serialize

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 268 · prototype

```
void USceneCaptureComponent2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322061)

<a id="sym-1287843"></a>

## USceneCaptureComponent2D::SetCameraView

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 272 · prototype

```
void USceneCaptureComponent2D::SetCameraView(const FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322052)

<a id="sym-1287844"></a>

## USceneCaptureComponent2D::GetCameraView

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 274 · prototype

```
void USceneCaptureComponent2D::GetCameraView(float DeltaTime,FMinimalViewInfo & OutDesiredView)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322053)

<a id="sym-1287845"></a>

## USceneCaptureComponent2D::AddOrUpdateBlendable

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 278 · function

```
void USceneCaptureComponent2D::AddOrUpdateBlendable(TScriptInterface<IBlendableInterface> InBlendableObject,float InWeight=1.0f)
```

Передаёт управление PostProcessSettings.AddBlendable с аргументами InBlendableObject, InWeight. Сам вызов записан как отдельная инструкция.

AST · строки 278–278

```
278 Вызывает PostProcessSettings.AddBlendable(InBlendableObject, InWeight)
```

<a id="sym-1287846"></a>

## USceneCaptureComponent2D::RemoveBlendable

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 282 · function

```
void USceneCaptureComponent2D::RemoveBlendable(TScriptInterface<IBlendableInterface> InBlendableObject)
```

Передаёт управление PostProcessSettings.RemoveBlendable с аргументами InBlendableObject. Сам вызов записан как отдельная инструкция.

AST · строки 282–282

```
282 Вызывает PostProcessSettings.RemoveBlendable(InBlendableObject)
```

<a id="sym-1287847"></a>

## USceneCaptureComponent2D::CaptureSceneDeferred

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 288 · prototype

```
void USceneCaptureComponent2D::CaptureSceneDeferred()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322054)

Комментарий исходника

```
Render the scene to the texture the next time the main view is rendered.
If r.SceneCapture.CullByDetailMode is set, nothing will happen if DetailMode is higher than r.DetailMode.
```

<a id="sym-1287848"></a>

## USceneCaptureComponent2D::UpdateContent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 291 · function

```
void USceneCaptureComponent2D::UpdateContent()
```

Передаёт управление CaptureSceneDeferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 291–291

```
291 Вызывает CaptureSceneDeferred()
```

<a id="sym-1287849"></a>

## USceneCaptureComponent2D::CaptureScene

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 299 · prototype

```
void USceneCaptureComponent2D::CaptureScene()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322055)

Комментарий исходника

```
Render the scene to the texture target immediately.  
This should not be used if bCaptureEveryFrame is enabled, or the scene capture will render redundantly. 
If r.SceneCapture.CullByDetailMode is set, nothing will happen if DetailMode is higher than r.DetailMode.
```

<a id="sym-1287850"></a>

## USceneCaptureComponent2D::UpdateSceneCaptureContents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 301 · prototype

```
void USceneCaptureComponent2D::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322062)

<a id="sym-1287851"></a>

## USceneCaptureComponent2D::GetEnableOrthographicTiling

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 304 · prototype

```
bool USceneCaptureComponent2D::GetEnableOrthographicTiling() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322063)

Комментарий исходника

```
Return if orthographic tiling rendering is enabled or not
```

<a id="sym-1287852"></a>

## USceneCaptureComponent2D::GetNumXTiles

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 307 · prototype

```
int32 USceneCaptureComponent2D::GetNumXTiles() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322064)

Комментарий исходника

```
Return number of X tiles to render (to be used when orthographic tiling rendering is enabled)
```

<a id="sym-1287853"></a>

## USceneCaptureComponent2D::GetNumYTiles

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 310 · prototype

```
int32 USceneCaptureComponent2D::GetNumYTiles() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322065)

Комментарий исходника

```
Return number of Y tiles to render (to be used when orthographic tiling rendering is enabled)
```

<a id="sym-1287854"></a>

## USceneCaptureComponent2D::Is2D

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 313 · function

```
bool USceneCaptureComponent2D::Is2D() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 313–313

```
313 Возвращает true
```

<a id="sym-1287855"></a>

## USceneCaptureComponent2D::UpdateDrawFrustum

Source/Runtime/Engine/Classes/Components/SceneCaptureComponent2D.h, строка 316 · prototype

```
void USceneCaptureComponent2D::UpdateDrawFrustum()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322058)

<a id="sym-1287856"></a>

## USceneCaptureComponentCube::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 46 · prototype

```
void USceneCaptureComponentCube::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322089)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1287857"></a>

## USceneCaptureComponentCube::OnRegister

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 47 · prototype

```
void USceneCaptureComponentCube::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322085)

<a id="sym-1287858"></a>

## USceneCaptureComponentCube::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 48 · prototype

```
void USceneCaptureComponentCube::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322086)

<a id="sym-1287859"></a>

## USceneCaptureComponentCube::TickComponent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 49 · prototype

```
void USceneCaptureComponentCube::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322087)

<a id="sym-1287860"></a>

## USceneCaptureComponentCube::AddReferencedObjects

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 53 · prototype

```
void USceneCaptureComponentCube::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322088)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1287861"></a>

## USceneCaptureComponentCube::Serialize

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 54 · prototype

```
void USceneCaptureComponentCube::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322094)

<a id="sym-1287862"></a>

## USceneCaptureComponentCube::PostEditChangeProperty

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 56 · prototype

```
void USceneCaptureComponentCube::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322095)

<a id="sym-1287863"></a>

## USceneCaptureComponentCube::CaptureSceneDeferred

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 64 · prototype

```
void USceneCaptureComponentCube::CaptureSceneDeferred()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322091)

Комментарий исходника

```
Render the scene to the texture the next time the main view is rendered.
If r.SceneCapture.CullByDetailMode is set, nothing will happen if DetailMode is higher than r.DetailMode.
```

<a id="sym-1287864"></a>

## USceneCaptureComponentCube::CaptureScene

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 72 · prototype

```
void USceneCaptureComponentCube::CaptureScene()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322092)

Комментарий исходника

```
Render the scene to the texture target immediately.  
This should not be used if bCaptureEveryFrame is enabled, or the scene capture will render redundantly. 
If r.SceneCapture.CullByDetailMode is set, nothing will happen if DetailMode is higher than r.DetailMode.
```

<a id="sym-1287865"></a>

## USceneCaptureComponentCube::UpdateContent

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 75 · function

```
void USceneCaptureComponentCube::UpdateContent()
```

Передаёт управление CaptureSceneDeferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает CaptureSceneDeferred()
```

<a id="sym-1287866"></a>

## USceneCaptureComponentCube::UpdateSceneCaptureContents

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 77 · prototype

```
void USceneCaptureComponentCube::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322093)

<a id="sym-1287867"></a>

## USceneCaptureComponentCube::IsCube

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 80 · function

```
bool USceneCaptureComponentCube::IsCube() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-1287868"></a>

## USceneCaptureComponentCube::UpdateDrawFrustum

Source/Runtime/Engine/Classes/Components/SceneCaptureComponentCube.h, строка 83 · prototype

```
void USceneCaptureComponentCube::UpdateDrawFrustum()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322090)

<a id="sym-1287869"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 71 · prototype

```
ENUM_CLASS_FLAGS(EMoveComponentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

Комментарий исходника

```
Declare bitwise operators to allow EMoveComponentFlags to be combined but still retain type safety
```

<a id="sym-1287870"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 78 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_OneParam(FPhysicsVolumeChanged,USceneComponent,PhysicsVolumeChangedDelegate,class APhysicsVolume *,NewVolume)
```

[Одноимённые определения макроса](macros.md#macro-296)

<a id="sym-1287871"></a>

## DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 79 · prototype

```
DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FIsRootComponentChanged,USceneComponent,IsRootComponentChanged,USceneComponent *,UpdatedComponent,bool,bIsRootComponent)
```

[Одноимённые определения макроса](macros.md#macro-300)

<a id="sym-1287872"></a>

## DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 80 · prototype

```
DECLARE_EVENT_ThreeParams(USceneComponent,FTransformUpdated,USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

Явное объявление · строки 80–80

```
Объявляет событие. Аргументы объявления — (USceneComponent,FTransformUpdated,USceneComponent *,EUpdateTransformFlags,ETeleportType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1287873"></a>

## USceneComponent::GetDefaultSceneRootVariableName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 94 · prototype

```
FName USceneComponent::GetDefaultSceneRootVariableName()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322097)

Комментарий исходника

```
The name to use for the default scene root variable
```

<a id="sym-1287874"></a>

## USceneComponent::USceneComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 97 · prototype

```
USceneComponent::USceneComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1323.md#sym-1322098)

Комментарий исходника

```
UObject constructor that takes an optional ObjectInitializer
```

<a id="sym-1287875"></a>

## USceneComponent::GetBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 131 · function

```
const FBoxSphereBounds & USceneComponent::GetBounds() const
```

Границы Ctags · строки 131–134

```
133 Возвращает Bounds
```

<a id="sym-1287876"></a>

## USceneComponent::SetShouldBeAttached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 205 · prototype

```
void USceneComponent::SetShouldBeAttached(bool bNewShouldBeAttached)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322299)

Комментарий исходника

```
Sets bShouldBeAttached, push model aware.
```

<a id="sym-1287877"></a>

## USceneComponent::SetShouldSnapLocationWhenAttached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 208 · prototype

```
void USceneComponent::SetShouldSnapLocationWhenAttached(bool bShouldSnapLocation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322300)

Комментарий исходника

```
Sets bShouldSnapLocationWhenAttached, push model aware.
```

<a id="sym-1287878"></a>

## USceneComponent::SetShouldSnapRotationWhenAttached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 211 · prototype

```
void USceneComponent::SetShouldSnapRotationWhenAttached(bool bShouldSnapRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322301)

Комментарий исходника

```
Sets bShouldSnapRotationWhenAttached, push model aware.
```

<a id="sym-1287879"></a>

## USceneComponent::SetShouldSnapScaleWhenAttached

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 214 · prototype

```
void USceneComponent::SetShouldSnapScaleWhenAttached(bool bShouldSnapScale)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322302)

Комментарий исходника

```
Sets bShouldSnapScaleWhenAttached, push model aware.
```

<a id="sym-1287880"></a>

## USceneComponent::GetLocalBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 251 · prototype

```
FBoxSphereBounds USceneComponent::GetLocalBounds() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322263)

Комментарий исходника

```
Get the current local bounds of the component
```

<a id="sym-1287881"></a>

## USceneComponent::ClearSkipUpdateOverlaps

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 254 · prototype

```
void USceneComponent::ClearSkipUpdateOverlaps()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322264)

Комментарий исходника

```
Clears the skip update overlaps flag. This should be called any time a change to state would prevent the result of UpdateOverlaps. For example attachment, changing collision settings, etc...
```

<a id="sym-1287882"></a>

## USceneComponent::ShouldSkipUpdateOverlaps

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 257 · function

```
bool USceneComponent::ShouldSkipUpdateOverlaps() const
```

AST · строки 257–260

```
259 Возвращает SkipUpdateOverlapsOptimEnabled == 1 && bSkipUpdateOverlaps
```

<a id="sym-1287883"></a>

## USceneComponent::GetShouldUpdatePhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 264 · prototype

```
bool USceneComponent::GetShouldUpdatePhysicsVolume() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288145)

Комментарий исходника

```
Gets whether or not the cached PhysicsVolume this component overlaps should be updated when the component is moved.
```

<a id="sym-1287884"></a>

## USceneComponent::SetShouldUpdatePhysicsVolume

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 268 · prototype

```
void USceneComponent::SetShouldUpdatePhysicsVolume(bool bInShouldUpdatePhysicsVolume)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322265)

Комментарий исходника

```
Sets whether or not the cached PhysicsVolume this component overlaps should be updated when the component is moved.
```

<a id="sym-1287885"></a>

## USceneComponent::CreateSpriteComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 325 · prototype

```
void USceneComponent::CreateSpriteComponent(class UTexture2D * SpriteTexture=nullptr)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322120)

Комментарий исходника

```
Creates the editor only component used to display the sprite
```

<a id="sym-1287886"></a>

## USceneComponent::CreateSpriteComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 326 · prototype

```
void USceneComponent::CreateSpriteComponent(class UTexture2D * SpriteTexture,bool bRegister)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322121)

<a id="sym-1287887"></a>

## USceneComponent::GetCurrentScopedMovement

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 334 · prototype

```
FScopedMovementUpdate * USceneComponent::GetCurrentScopedMovement() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288142)

Комментарий исходника

```
Returns the current scoped movement update, or NULL if there is none. @see FScopedMovementUpdate
```

<a id="sym-1287888"></a>

## USceneComponent::ProcessDeferredMovementGroup

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 341 · prototype

```
void USceneComponent::ProcessDeferredMovementGroup(const struct FDeferredComponentMoveData & MoveData)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322129)

Комментарий исходника

```
Process a single instance of a scoped movement. This is called from the world when we are flushing the 
deferred group movement queue.
@see UWorld::ProcessPendingGroupMoves
```

<a id="sym-1287889"></a>

## USceneComponent::IsGroupedComponentMovementEnabled

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 347 · prototype

```
bool USceneComponent::IsGroupedComponentMovementEnabled()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322130)

Комментарий исходника

```
@return true if grouped component movement can be used, set by s.GroupedComponentMovement.Enable
```

<a id="sym-1287890"></a>

## USceneComponent::BeginScopedMovementUpdate

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 353 · prototype

```
void USceneComponent::BeginScopedMovementUpdate(FScopedMovementUpdate & ScopedUpdate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322131)

<a id="sym-1287891"></a>

## USceneComponent::EndScopedMovementUpdate

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 354 · prototype

```
void USceneComponent::EndScopedMovementUpdate(FScopedMovementUpdate & ScopedUpdate)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322132)

<a id="sym-1287892"></a>

## USceneComponent::AttachToParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 357 · prototype

```
void USceneComponent::AttachToParent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322117)

Комментарий исходника

```
Internally called by OnRegister() or OnPreRegister() to handle parent attachement.
```

<a id="sym-1287893"></a>

## USceneComponent::SetRelativeRotationCache

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 370 · prototype

```
void USceneComponent::SetRelativeRotationCache(const FRotationConversionCache & InCache)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322180)

Комментарий исходника

```
Sets the RelativeRotationCache. Used to ensure component ends up with the same RelativeRotation after calling SetWorldTransform().
```

<a id="sym-1287894"></a>

## USceneComponent::GetRelativeRotationCache

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 373 · function

```
const FRotationConversionCache & USceneComponent::GetRelativeRotationCache() const
```

Границы Ctags · строки 373–373

```
373 Возвращает RelativeRotationCache
```

<a id="sym-1287895"></a>

## USceneComponent::GetOrCreateTransformHandle

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 381 · prototype

```
FTransformHandle & USceneComponent::GetOrCreateTransformHandle()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322247)

<a id="sym-1287896"></a>

## USceneComponent::OnRep_Transform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 386 · prototype

```
void USceneComponent::OnRep_Transform()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322248)

<a id="sym-1287897"></a>

## USceneComponent::OnRep_AttachParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 389 · prototype

```
void USceneComponent::OnRep_AttachParent()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322249)

<a id="sym-1287898"></a>

## USceneComponent::OnRep_AttachChildren

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 392 · prototype

```
void USceneComponent::OnRep_AttachChildren()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322251)

<a id="sym-1287899"></a>

## USceneComponent::OnRep_AttachSocketName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 395 · prototype

```
void USceneComponent::OnRep_AttachSocketName()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322250)

<a id="sym-1287900"></a>

## USceneComponent::OnRep_Visibility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 398 · prototype

```
void USceneComponent::OnRep_Visibility(bool OldValue)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322252)

<a id="sym-1287901"></a>

## USceneComponent::GetRelativeRotationFromWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 406 · prototype

```
FQuat USceneComponent::GetRelativeRotationFromWorld(const FQuat & WorldRotation)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322159)

Комментарий исходника

```
Convenience function to get the relative rotation from the passed in world rotation
@param WorldRotation  World rotation that we want to convert to relative to the components parent
@return Returns the relative rotation
```

<a id="sym-1287902"></a>

## USceneComponent::SetRelativeRotationExact

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 419 · prototype

```
void USceneComponent::SetRelativeRotationExact(FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322142)

Комментарий исходника

```
Set the rotation of the component relative to its parent and force RelativeRotation to be equal to new rotation.
This allows us to set and save Rotators with angles out side the normalized range, Note that doing so may break the 
RotatorCache so use with care.
@param NewRotation		New rotation of the component relative to its parent. We will force RelativeRotation to this value.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
```

<a id="sym-1287903"></a>

## USceneComponent::K2_SetRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 433 · prototype

```
void USceneComponent::K2_SetRelativeLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322271)

Комментарий исходника

```
Set the location of the component relative to its parent
@param NewLocation		New location of the component relative to its parent.		
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287904"></a>

## USceneComponent::SetRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 434 · prototype

```
void USceneComponent::SetRelativeLocation(FVector NewLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1289.md#sym-1288125)

<a id="sym-1287905"></a>

## USceneComponent::K2_SetRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 446 · prototype

```
void USceneComponent::K2_SetRelativeRotation(FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322272)

Комментарий исходника

```
Set the rotation of the component relative to its parent
@param NewRotation		New rotation of the component relative to its parent
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
```

<a id="sym-1287906"></a>

## USceneComponent::SetRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 447 · prototype

```
void USceneComponent::SetRelativeRotation(FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322143)

<a id="sym-1287907"></a>

## USceneComponent::SetRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 448 · prototype

```
void USceneComponent::SetRelativeRotation(const FQuat & NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1289.md#sym-1288126)

<a id="sym-1287908"></a>

## USceneComponent::K2_SetRelativeTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 460 · prototype

```
void USceneComponent::K2_SetRelativeTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322273)

Комментарий исходника

```
Set the transform of the component relative to its parent
@param NewTransform		New transform of the component relative to its parent.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
```

<a id="sym-1287909"></a>

## USceneComponent::SetRelativeTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 461 · prototype

```
void USceneComponent::SetRelativeTransform(const FTransform & NewTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322156)

<a id="sym-1287910"></a>

## USceneComponent::GetRelativeTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 465 · prototype

```
FTransform USceneComponent::GetRelativeTransform() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322157)

Комментарий исходника

```
Returns the transform of the component relative to its parent
```

<a id="sym-1287911"></a>

## USceneComponent::ResetRelativeTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 469 · prototype

```
void USceneComponent::ResetRelativeTransform()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322155)

Комментарий исходника

```
Reset the transform of the component relative to its parent. Sets relative location to zero, relative rotation to no rotation, and Scale to 1.
```

<a id="sym-1287912"></a>

## USceneComponent::SetRelativeScale3D

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 473 · prototype

```
void USceneComponent::SetRelativeScale3D(FVector NewScale3D)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322154)

Комментарий исходника

```
Set the non-uniform scale of the component relative to its parent
```

<a id="sym-1287913"></a>

## USceneComponent::K2_AddRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 487 · prototype

```
void USceneComponent::K2_AddRelativeLocation(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322274)

Комментарий исходника

```
Adds a delta to the translation of the component relative to its parent
@param DeltaLocation		Change in location of the component relative to its parent
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287914"></a>

## USceneComponent::AddRelativeLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 488 · prototype

```
void USceneComponent::AddRelativeLocation(FVector DeltaLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1289.md#sym-1288127)

<a id="sym-1287915"></a>

## USceneComponent::K2_AddRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 500 · prototype

```
void USceneComponent::K2_AddRelativeRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322275)

Комментарий исходника

```
Adds a delta the rotation of the component relative to its parent
@param DeltaRotation		Change in rotation of the component relative to is parent.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
```

<a id="sym-1287916"></a>

## USceneComponent::AddRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 501 · prototype

```
void USceneComponent::AddRelativeRotation(FRotator DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1289.md#sym-1288128)

<a id="sym-1287917"></a>

## USceneComponent::AddRelativeRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 502 · prototype

```
void USceneComponent::AddRelativeRotation(const FQuat & DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322144)

<a id="sym-1287918"></a>

## USceneComponent::K2_AddLocalOffset

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 516 · prototype

```
void USceneComponent::K2_AddLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322276)

Комментарий исходника

```
Adds a delta to the location of the component in its local reference frame
@param DeltaLocation		Change in location of the component in its local reference frame.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287919"></a>

## USceneComponent::AddLocalOffset

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 517 · prototype

```
void USceneComponent::AddLocalOffset(FVector DeltaLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322145)

<a id="sym-1287920"></a>

## USceneComponent::K2_AddLocalRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 529 · prototype

```
void USceneComponent::K2_AddLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322277)

Комментарий исходника

```
Adds a delta to the rotation of the component in its local reference frame
@param DeltaRotation		Change in rotation of the component in its local reference frame.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
```

<a id="sym-1287921"></a>

## USceneComponent::AddLocalRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 530 · prototype

```
void USceneComponent::AddLocalRotation(FRotator DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322146)

<a id="sym-1287922"></a>

## USceneComponent::AddLocalRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 531 · prototype

```
void USceneComponent::AddLocalRotation(const FQuat & DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322147)

<a id="sym-1287923"></a>

## USceneComponent::K2_AddLocalTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 545 · prototype

```
void USceneComponent::K2_AddLocalTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322278)

Комментарий исходника

```
Adds a delta to the transform of the component in its local reference frame. Scale is unchanged.
@param DeltaTransform	Change in transform of the component in its local reference frame. Scale is unchanged.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287924"></a>

## USceneComponent::AddLocalTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 546 · prototype

```
void USceneComponent::AddLocalTransform(const FTransform & DeltaTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322148)

<a id="sym-1287925"></a>

## USceneComponent::K2_SetWorldLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 560 · prototype

```
void USceneComponent::K2_SetWorldLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322279)

Комментарий исходника

```
Put this component at the specified location in world space. Updates relative location to achieve the final world location.
@param NewLocation		New location in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287926"></a>

## USceneComponent::SetWorldLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 561 · prototype

```
void USceneComponent::SetWorldLocation(FVector NewLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322158)

<a id="sym-1287927"></a>

## USceneComponent::K2_SetWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 574 · prototype

```
void USceneComponent::K2_SetWorldRotation(FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322280)

Комментарий исходника

```
Put this component at the specified rotation in world space. Updates relative rotation to achieve the final world rotation.
@param NewRotation		New rotation in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287928"></a>

## USceneComponent::SetWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 575 · prototype

```
void USceneComponent::SetWorldRotation(FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322161)

<a id="sym-1287929"></a>

## USceneComponent::SetWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 576 · prototype

```
void USceneComponent::SetWorldRotation(const FQuat & NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322160)

<a id="sym-1287930"></a>

## USceneComponent::SetWorldScale3D

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 583 · prototype

```
void USceneComponent::SetWorldScale3D(FVector NewScale)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322162)

Комментарий исходника

```
Set the relative scale of the component to put it at the supplied scale in world space.
@param NewScale		New scale in world space for this component.
```

<a id="sym-1287931"></a>

## USceneComponent::K2_SetWorldTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 597 · prototype

```
void USceneComponent::K2_SetWorldTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322281)

Комментарий исходника

```
Set the transform of the component in world space.
@param NewTransform		New transform in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287932"></a>

## USceneComponent::SetWorldTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 598 · prototype

```
void USceneComponent::SetWorldTransform(const FTransform & NewTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322163)

<a id="sym-1287933"></a>

## USceneComponent::K2_AddWorldOffset

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 612 · prototype

```
void USceneComponent::K2_AddWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322282)

Комментарий исходника

```
Adds a delta to the location of the component in world space.
@param DeltaLocation		Change in location in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287934"></a>

## USceneComponent::AddWorldOffset

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 613 · prototype

```
void USceneComponent::AddWorldOffset(FVector DeltaLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322149)

<a id="sym-1287935"></a>

## USceneComponent::K2_AddWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 626 · prototype

```
void USceneComponent::K2_AddWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322283)

Комментарий исходника

```
Adds a delta to the rotation of the component in world space.
@param DeltaRotation		Change in rotation in world space for the component.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination (currently not supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287936"></a>

## USceneComponent::AddWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 627 · prototype

```
void USceneComponent::AddWorldRotation(FRotator DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322150)

<a id="sym-1287937"></a>

## USceneComponent::AddWorldRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 628 · prototype

```
void USceneComponent::AddWorldRotation(const FQuat & DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322151)

<a id="sym-1287938"></a>

## USceneComponent::K2_AddWorldTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 642 · prototype

```
void USceneComponent::K2_AddWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322284)

Комментарий исходника

```
Adds a delta to the transform of the component in world space. Ignores scale and sets it to (1,1,1).
@param DeltaTransform	Change in transform in world space for the component. Scale is ignored.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287939"></a>

## USceneComponent::AddWorldTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 643 · prototype

```
void USceneComponent::AddWorldTransform(const FTransform & DeltaTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322152)

<a id="sym-1287940"></a>

## USceneComponent::K2_AddWorldTransformKeepScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 657 · prototype

```
void USceneComponent::K2_AddWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322285)

Комментарий исходника

```
Adds a delta to the transform of the component in world space. Scale is unchanged.
@param DeltaTransform	Change in transform in world space for the component. Scale is ignored since we preserve the original scale.
@param SweepHitResult	Hit result from any impact if sweep is true.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire sweep volume.
```

<a id="sym-1287941"></a>

## USceneComponent::AddWorldTransformKeepScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 658 · prototype

```
void USceneComponent::AddWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322153)

<a id="sym-1287942"></a>

## USceneComponent::K2_GetComponentLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 662 · prototype

```
FVector USceneComponent::K2_GetComponentLocation() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322172)

Комментарий исходника

```
Return location of the component, in world space
```

<a id="sym-1287943"></a>

## USceneComponent::K2_GetComponentRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 666 · prototype

```
FRotator USceneComponent::K2_GetComponentRotation() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322173)

Комментарий исходника

```
Returns rotation of the component, in world space.
```

<a id="sym-1287944"></a>

## USceneComponent::K2_GetComponentScale

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 670 · prototype

```
FVector USceneComponent::K2_GetComponentScale() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322174)

Комментарий исходника

```
Returns scale of the component, in world space.
```

<a id="sym-1287945"></a>

## USceneComponent::K2_GetComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 674 · prototype

```
FTransform USceneComponent::K2_GetComponentToWorld() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322168)

Комментарий исходника

```
Get the current component-to-world transform for this component
```

<a id="sym-1287946"></a>

## USceneComponent::GetForwardVector

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 678 · prototype

```
FVector USceneComponent::GetForwardVector() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322169)

Комментарий исходника

```
Get the forward (X) unit direction vector from this component, in world space.
```

<a id="sym-1287947"></a>

## USceneComponent::GetUpVector

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 682 · prototype

```
FVector USceneComponent::GetUpVector() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322171)

Комментарий исходника

```
Get the up (Z) unit direction vector from this component, in world space.
```

<a id="sym-1287948"></a>

## USceneComponent::GetRightVector

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 686 · prototype

```
FVector USceneComponent::GetRightVector() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322170)

Комментарий исходника

```
Get the right (Y) unit direction vector from this component, in world space.
```

<a id="sym-1287949"></a>

## USceneComponent::IsSimulatingPhysics

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 690 · prototype

```
bool USceneComponent::IsSimulatingPhysics(FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322222)

Комментарий исходника

```
Returns whether the specified body is currently using physics simulation
```

<a id="sym-1287950"></a>

## USceneComponent::IsAnySimulatingPhysics

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 694 · prototype

```
bool USceneComponent::IsAnySimulatingPhysics() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322223)

Комментарий исходника

```
Returns whether the specified body is currently using physics simulation
```

<a id="sym-1287951"></a>

## USceneComponent::GetAttachChildren

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 697 · prototype

```
const TArray<TObjectPtr<USceneComponent>> & USceneComponent::GetAttachChildren() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288120)

Комментарий исходника

```
Get the SceneComponents that are attached to this component.
```

<a id="sym-1287952"></a>

## USceneComponent::GetAttachParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 701 · prototype

```
USceneComponent * USceneComponent::GetAttachParent() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288121)

Комментарий исходника

```
Get the SceneComponent we are attached to.
```

<a id="sym-1287953"></a>

## USceneComponent::GetAttachSocketName

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 705 · prototype

```
FName USceneComponent::GetAttachSocketName() const
```

[Разбор связанной реализации](symbols-1289.md#sym-1288122)

Комментарий исходника

```
Get the socket we are attached to.
```

<a id="sym-1287954"></a>

## USceneComponent::GetParentComponents

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 709 · prototype

```
void USceneComponent::GetParentComponents(TArray<USceneComponent * > & Parents) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322175)

Комментарий исходника

```
Gets all attachment parent components up to and including the root component
```

<a id="sym-1287955"></a>

## USceneComponent::GetNumChildrenComponents

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 713 · prototype

```
int32 USceneComponent::GetNumChildrenComponents() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322176)

Комментарий исходника

```
Gets the number of attached children components
```

<a id="sym-1287956"></a>

## USceneComponent::GetChildComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 717 · prototype

```
USceneComponent * USceneComponent::GetChildComponent(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322177)

Комментарий исходника

```
Gets the attached child component at the specified location
```

<a id="sym-1287957"></a>

## USceneComponent::GetChildrenComponents

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 725 · prototype

```
void USceneComponent::GetChildrenComponents(bool bIncludeAllDescendants,TArray<USceneComponent * > & Children) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322178)

Комментарий исходника

```
Gets all components that are attached to this component, possibly recursively
@param bIncludeAllDescendants Whether to include all descendants in the list of children (i.e. grandchildren, great grandchildren, etc.)
@param Children The list of attached child components
```

<a id="sym-1287958"></a>

## USceneComponent::SetupAttachment

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 734 · prototype

```
void USceneComponent::SetupAttachment(USceneComponent * InParent,FName InSocketName=NAME_None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322181)

Комментарий исходника

```
Initializes desired Attach Parent and SocketName to be attached to when the component is registered.
Generally intended to be called from its Owning Actor's constructor and should be preferred over AttachToComponent when
a component is not registered.
@param  InParent				Parent to attach to.
@param  InSocketName			Optional socket to attach to on the parent.
```

<a id="sym-1287959"></a>

## USceneComponent::ConvertAttachLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 737 · prototype

```
void USceneComponent::ConvertAttachLocation(EAttachLocation::Type InAttachLocation,EAttachmentRule & InOutLocationRule,EAttachmentRule & InOutRotationRule,EAttachmentRule & InOutScaleRule)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322184)

Комментарий исходника

```
Backwards compatibility: Used to convert old-style EAttachLocation to new-style EAttachmentRules
```

<a id="sym-1287960"></a>

## USceneComponent::K2_AttachTo

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 742 · prototype

```
bool USceneComponent::K2_AttachTo(USceneComponent * InParent,FName InSocketName=NAME_None,EAttachLocation::Type AttachType=EAttachLocation::KeepRelativeOffset,bool bWeldSimulatedBodies=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322182)

Комментарий исходника

```
DEPRECATED - Use AttachToComponent() instead
```

<a id="sym-1287961"></a>

## USceneComponent::AttachToComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 752 · prototype

```
bool USceneComponent::AttachToComponent(USceneComponent * InParent,const FAttachmentTransformRules & AttachmentRules,FName InSocketName=NAME_None)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322185)

Комментарий исходника

```
Attach this component to another scene component, optionally at a named socket. It is valid to call this on components whether or not they have been Registered, however from
constructor or when not registered it is preferable to use SetupAttachment.
@param  Parent				Parent to attach to.
@param  AttachmentRules		How to handle transforms & welding when attaching.
@param  SocketName			Optional socket to attach to on the parent.
@return True if attachment is successful (or already attached to requested parent/socket), false if attachment is rejected and there is no change in AttachParent.
```

<a id="sym-1287962"></a>

## USceneComponent::K2_AttachToComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 765 · prototype

```
bool USceneComponent::K2_AttachToComponent(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule,bool bWeldSimulatedBodies)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322183)

Комментарий исходника

```
Attach this component to another scene component, optionally at a named socket. It is valid to call this on components whether or not they have been Registered.
@param  Parent					Parent to attach to.
@param  SocketName				Optional socket to attach to on the parent.
@param  LocationRule				How to handle translation when attaching.
@param  RotationRule				How to handle rotation when attaching.
@param  ScaleRule					How to handle scale when attaching.
@param  bWeldSimulatedBodies		Whether to weld together simulated physics bodies. This transfers the shapes in the welded object into the parent (if simulated), which can result in permanent changes that persist even after subsequently detaching.
@return True if attachment is successful (or already attached to requested parent/socket), false if attachment is rejected and there is no change in AttachParent.
```

<a id="sym-1287963"></a>

## USceneComponent::DetachFromParent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 770 · prototype

```
void USceneComponent::DetachFromParent(bool bMaintainWorldPosition=false,bool bCallModify=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322186)

Комментарий исходника

```
DEPRECATED - Use DetachFromComponent() instead
```

<a id="sym-1287964"></a>

## USceneComponent::K2_DetachFromComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 780 · prototype

```
void USceneComponent::K2_DetachFromComponent(EDetachmentRule LocationRule=EDetachmentRule::KeepRelative,EDetachmentRule RotationRule=EDetachmentRule::KeepRelative,EDetachmentRule ScaleRule=EDetachmentRule::KeepRelative,bool bCallModify=true)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322187)

Комментарий исходника

```
Detach this component from whatever it is attached to. Automatically unwelds components that are welded together (see AttachToComponent), though note that some effects of welding may not be undone.
@param LocationRule				How to handle translations when detaching.
@param RotationRule				How to handle rotation when detaching.
@param ScaleRule					How to handle scales when detaching.
@param bCallModify				If true, call Modify() on the component and the current attach parent component
```

<a id="sym-1287965"></a>

## USceneComponent::DetachFromComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 786 · prototype

```
void USceneComponent::DetachFromComponent(const FDetachmentTransformRules & DetachmentRules)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322188)

Комментарий исходника

```
Detach this component from whatever it is attached to. Automatically unwelds components that are welded together (See AttachToComponent), though note that some effects of welding may not be undone.
@param DetachmentRules			How to handle transforms & modification when detaching.
```

<a id="sym-1287966"></a>

## USceneComponent::GetAllSocketNames

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 793 · prototype

```
TArray<FName> USceneComponent::GetAllSocketNames() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322204)

Комментарий исходника

```
Gets the names of all the sockets on the component.
@return Get the names of all the sockets on the component.
```

<a id="sym-1287967"></a>

## USceneComponent::GetSocketTransform

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 801 · prototype

```
FTransform USceneComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322205)

Комментарий исходника

```
Get world-space socket transform.
@param InSocketName Name of the socket or the bone to get the transform 
@return Socket transform in world space if socket if found. Otherwise it will return component's transform in world space.
```

<a id="sym-1287968"></a>

## USceneComponent::GetSocketLocation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 809 · prototype

```
FVector USceneComponent::GetSocketLocation(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322206)

Комментарий исходника

```
Get world-space socket or bone location.
@param InSocketName Name of the socket or the bone to get the transform 
@return Socket transform in world space if socket is found. Otherwise it will return component's transform in world space.
```

<a id="sym-1287969"></a>

## USceneComponent::GetSocketRotation

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 817 · prototype

```
FRotator USceneComponent::GetSocketRotation(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322207)

Комментарий исходника

```
Get world-space socket or bone  FRotator rotation.
@param InSocketName Name of the socket or the bone to get the transform 
@return Socket transform in world space if socket if found. Otherwise it will return component's transform in world space.
```

<a id="sym-1287970"></a>

## USceneComponent::GetSocketQuaternion

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 825 · prototype

```
FQuat USceneComponent::GetSocketQuaternion(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322208)

Комментарий исходника

```
Get world-space socket or bone FQuat rotation.
@param InSocketName Name of the socket or the bone to get the transform 
@return Socket transform in world space if socket if found. Otherwise it will return component's transform in world space.
```

<a id="sym-1287971"></a>

## USceneComponent::DoesSocketExist

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 832 · prototype

```
bool USceneComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322209)

Комментарий исходника

```
Return true if socket with the given name exists
@param InSocketName Name of the socket or the bone to get the transform
```

<a id="sym-1287972"></a>

## USceneComponent::HasAnySockets

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 837 · prototype

```
bool USceneComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322210)

Комментарий исходника

```
Returns true if this component has any sockets
```

<a id="sym-1287973"></a>

## USceneComponent::QuerySupportedSockets

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 842 · prototype

```
void USceneComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322211)

Комментарий исходника

```
Get a list of sockets this component contains
```

<a id="sym-1287974"></a>

## USceneComponent::GetComponentVelocity

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 849 · prototype

```
FVector USceneComponent::GetComponentVelocity() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322212)

Комментарий исходника

```
Get velocity of the component: either ComponentVelocity, or the velocity of the physics body if simulating physics.
@return Velocity of the component
```

<a id="sym-1287975"></a>

## USceneComponent::IsVisible

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 853 · prototype

```
bool USceneComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322238)

Комментарий исходника

```
Returns true if this component is visible in the current context
```

<a id="sym-1287976"></a>

## USceneComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 869 · prototype

```
bool USceneComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322239)

Комментарий исходника

```
Returns full material property path and UObject owner property object
Path examples:
Material property path with array element and inner struct Materials[0].InnerStruct.Material
Material property path with array element Materials[0]
Simple material property path Materials

@param ElementIndex		- The element to access the material of.
@param OutOwner			- Property UObject owner.
@param OutPropertyPath	- Full material property path.
@param OutProperty		- Material Property.
@return true if that was successfully resolved and component has material
```

<a id="sym-1287977"></a>

## USceneComponent::OnVisibilityChanged

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 876 · prototype

```
void USceneComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322240)

Комментарий исходника

```
Overridable internal function to respond to changes in the visibility of the component.
```

<a id="sym-1287978"></a>

## USceneComponent::OnHiddenInGameChanged

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 881 · prototype

```
void USceneComponent::OnHiddenInGameChanged()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322242)

Комментарий исходника

```
Overridable internal function to respond to changes in the hidden in game value of the component.
```

<a id="sym-1287979"></a>

## USceneComponent::SetVisibility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 902 · prototype

```
void USceneComponent::SetVisibility(bool bNewVisibility,EVisibilityPropagation PropagateToChildren)
```

Комментарий исходника

```
Internal function to set visibility of the component. Enum controls propagation rules.
```

<a id="sym-1287980"></a>

## USceneComponent::SetHiddenInGame

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 907 · prototype

```
void USceneComponent::SetHiddenInGame(bool bNewHiddenInGame,EVisibilityPropagation PropagateToChildren)
```

Комментарий исходника

```
Internal function to set hidden in game for the component. Enum controls propagation rules.
```

<a id="sym-1287981"></a>

## USceneComponent::AppendDescendants

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 910 · prototype

```
void USceneComponent::AppendDescendants(TArray<USceneComponent * > & Children) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322179)

Комментарий исходника

```
Appends all descendants (recursively) of this scene component to the list of Children.  NOTE: It does NOT clear the list first.
```

<a id="sym-1287982"></a>

## USceneComponent::SetVisibility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 917 · function

```
void USceneComponent::SetVisibility(bool bNewVisibility,bool bPropagateToChildren=false)
```

Передаёт управление SetVisibility с аргументами bNewVisibility, bPropagateToChildren ? EVisibilityPropagation::Propagate : EVisibilityPropagation::DirtyOnly. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает SetVisibility(bNewVisibility, bPropagateToChildren ? EVisibilityPropagation::Propagate : EVisibilityPropagation::DirtyOnly)
```

<a id="sym-1287983"></a>

## USceneComponent::ToggleVisibility

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 926 · function

```
void USceneComponent::ToggleVisibility(bool bPropagateToChildren=false)
```

AST · строки 926–929

```
928 Вызывает SetVisibility(!GetVisibleFlag(), bPropagateToChildren)
```

<a id="sym-1287984"></a>

## USceneComponent::SetHiddenInGame

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 933 · function

```
void USceneComponent::SetHiddenInGame(bool NewHidden,bool bPropagateToChildren=false)
```

Передаёт управление SetHiddenInGame с аргументами NewHidden, bPropagateToChildren ? EVisibilityPropagation::Propagate : EVisibilityPropagation::DirtyOnly. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает SetHiddenInGame(NewHidden, bPropagateToChildren ? EVisibilityPropagation::Propagate : EVisibilityPropagation::DirtyOnly)
```

<a id="sym-1287985"></a>

## USceneComponent::IsTemporarilyHiddenInEditor

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 940 · function

```
bool USceneComponent::IsTemporarilyHiddenInEditor(const bool bIncludeParent) const
```

AST · строки 940–943

```
942 Возвращает bHiddenEdTemporary
```

<a id="sym-1287986"></a>

## USceneComponent::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 948 · prototype

```
void USceneComponent::SetIsTemporarilyHiddenInEditor(const bool bInIsHidden)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322244)

Комментарий исходника

```
Explicitly sets whether or not this component is hidden in the editor for the duration of the current editor session
@param bIsHidden	True if the component is hidden
```

<a id="sym-1287987"></a>

## USceneComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 952 · prototype

```
void USceneComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322257)

Комментарий исходника

```
~ Begin ActorComponent Interface
```

<a id="sym-1287988"></a>

## USceneComponent::OnPreRegister

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 953 · prototype

```
void USceneComponent::OnPreRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322118)

<a id="sym-1287989"></a>

## USceneComponent::OnRegister

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 954 · prototype

```
void USceneComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322119)

<a id="sym-1287990"></a>

## USceneComponent::OnUnregister

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 955 · prototype

```
void USceneComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322122)

<a id="sym-1287991"></a>

## USceneComponent::EndPlay

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 956 · prototype

```
void USceneComponent::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322123)

<a id="sym-1287992"></a>

## USceneComponent::ShouldCreateRenderState

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 957 · function

```
bool USceneComponent::ShouldCreateRenderState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 957–957

```
957 Возвращает true
```

<a id="sym-1287993"></a>

## USceneComponent::UpdateComponentToWorld

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 958 · function

```
void USceneComponent::UpdateComponentToWorld(EUpdateTransformFlags UpdateTransformFlags=EUpdateTransformFlags::None,ETeleportType Teleport=ETeleportType::None)
```

AST · строки 958–961

```
960 Вызывает UpdateComponentToWorldWithParent(GetAttachParent(), GetAttachSocketName(), UpdateTransformFlags, RelativeRotationCache.RotatorToQuat(GetRelativeRotation()), Teleport)
```

<a id="sym-1287994"></a>

## USceneComponent::DestroyComponent

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 962 · prototype

```
void USceneComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322133)

<a id="sym-1287995"></a>

## USceneComponent::OnComponentDestroyed

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 963 · prototype

```
void USceneComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322136)

<a id="sym-1287996"></a>

## USceneComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 964 · prototype

```
void USceneComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322245)

<a id="sym-1287997"></a>

## USceneComponent::GetComponentInstanceData

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 965 · prototype

```
TStructOnScope<FActorComponentInstanceData> USceneComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322201)

<a id="sym-1287998"></a>

## USceneComponent::GetStreamingBounds

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 967 · prototype

```
FBox USceneComponent::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322202)

<a id="sym-1287999"></a>

## USceneComponent::BeginDestroy

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 973 · prototype

```
void USceneComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322228)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1288000"></a>

## USceneComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Components/SceneComponent.h, строка 974 · prototype

```
bool USceneComponent::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322227)

