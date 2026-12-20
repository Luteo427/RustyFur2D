# Записи 265001–266000

[По модулям](README.md) · [Предыдущий том](symbols-0265.md) · [Следующий том](symbols-0267.md)

<a id="sym-265001"></a>

## UE::MeshPartition::APreviewSection::BeginDestroy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 47 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::BeginDestroy()
```

[Разбор связанной реализации](symbols-0263.md#sym-262913)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-265002"></a>

## UE::MeshPartition::APreviewSection::PostRegisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 51 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0263.md#sym-262915)

Комментарий исходника

```
AActor Implementation
```

<a id="sym-265003"></a>

## UE::MeshPartition::APreviewSection::PostUnregisterAllComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 52 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0263.md#sym-262914)

<a id="sym-265004"></a>

## UE::MeshPartition::APreviewSection::GetMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 55 · function

```
const TArray<TObjectPtr<UStaticMeshComponent>> & UE::MeshPartition::APreviewSection::GetMeshComponents() const
```

Границы Ctags · строки 55–55

```
55 Возвращает MeshComponents
```

<a id="sym-265005"></a>

## UE::MeshPartition::APreviewSection::AddMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 57 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::AddMesh(UStaticMesh * InStaticMesh,const FStaticMeshDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0263.md#sym-262917)

<a id="sym-265006"></a>

## UE::MeshPartition::APreviewSection::SetFarFieldMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 58 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetFarFieldMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262919)

<a id="sym-265007"></a>

## UE::MeshPartition::APreviewSection::AddCollisionComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 59 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::AddCollisionComponent(UMeshPartitionCollisionComponent * InCollisionComponent)
```

[Разбор связанной реализации](symbols-0263.md#sym-262918)

<a id="sym-265008"></a>

## UE::MeshPartition::APreviewSection::GetMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 60 · prototype

```
UE_API TArray<TObjectPtr<UStaticMesh>> UE::MeshPartition::APreviewSection::GetMeshes() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262916)

<a id="sym-265009"></a>

## UE::MeshPartition::APreviewSection::GetPreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 61 · prototype

```
UE_API TSharedPtr<const MeshPartition::FMeshData> UE::MeshPartition::APreviewSection::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262920)

<a id="sym-265010"></a>

## UE::MeshPartition::APreviewSection::GetPreviewMeshComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 62 · function

```
UPreviewMeshComponent * UE::MeshPartition::APreviewSection::GetPreviewMeshComponent() const
```

AST · строки 62–62

```
62 Возвращает PreviewMeshComponent
```

<a id="sym-265011"></a>

## UE::MeshPartition::APreviewSection::SetPreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 63 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetPreviewMesh(TSharedRef<const MeshPartition::FMeshData> InMeshData,const FName & InCollisionProfileName,const bool bInCanEverAffectNavigation)
```

[Разбор связанной реализации](symbols-0263.md#sym-262921)

<a id="sym-265012"></a>

## UE::MeshPartition::APreviewSection::GetParent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 65 · prototype

```
UE_API AMeshPartition * UE::MeshPartition::APreviewSection::GetParent() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262922)

<a id="sym-265013"></a>

## UE::MeshPartition::APreviewSection::SetParent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 66 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetParent(AMeshPartition * InMegaMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262923)

<a id="sym-265014"></a>

## UE::MeshPartition::APreviewSection::SetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 68 · prototype

```
void UE::MeshPartition::APreviewSection::SetMaterialInstance(UMaterialInstanceDynamic * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0263.md#sym-262928)

<a id="sym-265015"></a>

## UE::MeshPartition::APreviewSection::GetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 69 · function

```
UMaterialInstanceDynamic * UE::MeshPartition::APreviewSection::GetMaterialInstance() const
```

AST · строки 69–69

```
69 Возвращает MaterialInstance
```

<a id="sym-265016"></a>

## UE::MeshPartition::APreviewSection::SetChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 71 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetChannelData(TConstArrayView<uint8> InChannelTable,const FVector2f & InTexcoordDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262930)

<a id="sym-265017"></a>

## UE::MeshPartition::APreviewSection::GetChannelTable

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 72 · function

```
const TArray<uint8> & UE::MeshPartition::APreviewSection::GetChannelTable() const
```

Границы Ctags · строки 72–72

```
72 Возвращает ChannelTable
```

<a id="sym-265018"></a>

## UE::MeshPartition::APreviewSection::SetChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 73 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetChannelTexture(UTexture * InChannelTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262932)

<a id="sym-265019"></a>

## UE::MeshPartition::APreviewSection::GetChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 74 · function

```
UTexture * UE::MeshPartition::APreviewSection::GetChannelTexture() const
```

AST · строки 74–74

```
74 Возвращает ChannelTexture
```

<a id="sym-265020"></a>

## UE::MeshPartition::APreviewSection::SetChannelGenerationMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 76 · function

```
void UE::MeshPartition::APreviewSection::SetChannelGenerationMesh(const MeshPartition::FSectionChannelGenerationMeshData & InSection)
```

Выполняет присваивание SectionChannelMesh из InSection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в SectionChannelMesh значение InSection
```

<a id="sym-265021"></a>

## UE::MeshPartition::APreviewSection::GetChannelGenerationMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 77 · function

```
const MeshPartition::FSectionChannelGenerationMeshData & UE::MeshPartition::APreviewSection::GetChannelGenerationMesh() const
```

Границы Ctags · строки 77–77

```
77 Возвращает SectionChannelMesh
```

<a id="sym-265022"></a>

## UE::MeshPartition::APreviewSection::SetBuildPerfStats

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 79 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetBuildPerfStats(MeshPartition::FBuildPerfStats && InBuildPerfStats)
```

[Разбор связанной реализации](symbols-0263.md#sym-262924)

<a id="sym-265023"></a>

## UE::MeshPartition::APreviewSection::GetBuildPerfStats

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 80 · prototype

```
UE_API const MeshPartition::FBuildPerfStats & UE::MeshPartition::APreviewSection::GetBuildPerfStats() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262925)

<a id="sym-265024"></a>

## UE::MeshPartition::APreviewSection::SetIsTransformerPipelinePaused

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 82 · function

```
void UE::MeshPartition::APreviewSection::SetIsTransformerPipelinePaused(const bool bInIsPaused)
```

Выполняет присваивание bIsTransformerPipelinePaused из bInIsPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bIsTransformerPipelinePaused значение bInIsPaused
```

<a id="sym-265025"></a>

## UE::MeshPartition::APreviewSection::IsTransformerPipelinedPaused

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 83 · function

```
bool UE::MeshPartition::APreviewSection::IsTransformerPipelinedPaused() const
```

AST · строки 83–83

```
83 Возвращает bIsTransformerPipelinePaused
```

<a id="sym-265026"></a>

## UE::MeshPartition::APreviewSection::OnMeshPartitionDefinitionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 85 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::OnMeshPartitionDefinitionChanged(const UMeshPartitionDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262934)

<a id="sym-265027"></a>

## UE::MeshPartition::APreviewSection::OnMeshPartitionDefinitionModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 86 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::OnMeshPartitionDefinitionModified(const UMeshPartitionDefinition * InDefinition,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262936)

<a id="sym-265028"></a>

## UE::MeshPartition::APreviewSection::SetMaterialCacheTileCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 88 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetMaterialCacheTileCount(const FIntPoint & TileCount)
```

[Разбор связанной реализации](symbols-0263.md#sym-262933)

<a id="sym-265029"></a>

## UE::MeshPartition::APreviewSection::RecreateMaterialCacheTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 89 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::RecreateMaterialCacheTextures()
```

[Разбор связанной реализации](symbols-0263.md#sym-262937)

<a id="sym-265030"></a>

## UE::MeshPartition::APreviewSection::GetBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 91 · function

```
const TArray<TWeakObjectPtr<MeshPartition::UModifierComponent>> & UE::MeshPartition::APreviewSection::GetBaseModifiers() const
```

Границы Ctags · строки 91–91

```
91 Возвращает BaseModifiers
```

<a id="sym-265031"></a>

## UE::MeshPartition::APreviewSection::AddBaseModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 92 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::AddBaseModifier(const TWeakObjectPtr<MeshPartition::UModifierComponent> & InBaseModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262938)

<a id="sym-265032"></a>

## UE::MeshPartition::APreviewSection::RemoveBaseModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::RemoveBaseModifier(const TWeakObjectPtr<MeshPartition::UModifierComponent> & InBaseModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262939)

<a id="sym-265033"></a>

## UE::MeshPartition::APreviewSection::GetModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 95 · function

```
const TArray<TWeakObjectPtr<MeshPartition::UModifierComponent>> & UE::MeshPartition::APreviewSection::GetModifiers() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Modifiers
```

<a id="sym-265034"></a>

## UE::MeshPartition::APreviewSection::AddModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 96 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::AddModifier(const TWeakObjectPtr<MeshPartition::UModifierComponent> & InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262940)

<a id="sym-265035"></a>

## UE::MeshPartition::APreviewSection::GetPreviewMeshBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 98 · function

```
FBox UE::MeshPartition::APreviewSection::GetPreviewMeshBounds() const
```

AST · строки 98–98

```
98 Возвращает PreviewMeshBounds
```

<a id="sym-265036"></a>

## UE::MeshPartition::APreviewSection::GetMegaMeshEditorComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 100 · prototype

```
UE_API UMeshPartitionEditorComponent * UE::MeshPartition::APreviewSection::GetMegaMeshEditorComponent() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262941)

<a id="sym-265037"></a>

## UE::MeshPartition::APreviewSection::SetRuntimeVirtualTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 102 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::SetRuntimeVirtualTextures(const TArray<TObjectPtr<URuntimeVirtualTexture>> & InRVTs)
```

[Разбор связанной реализации](symbols-0263.md#sym-262942)

<a id="sym-265038"></a>

## UE::MeshPartition::APreviewSection::SetGroupRegistryKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 104 · function

```
void UE::MeshPartition::APreviewSection::SetGroupRegistryKey(const FGuid & InKey)
```

Выполняет присваивание GroupRegistryKey из InKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в GroupRegistryKey значение InKey
```

<a id="sym-265039"></a>

## UE::MeshPartition::APreviewSection::GetGroupRegistryKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 105 · function

```
FGuid UE::MeshPartition::APreviewSection::GetGroupRegistryKey() const
```

AST · строки 105–105

```
105 Возвращает GroupRegistryKey
```

<a id="sym-265040"></a>

## UE::MeshPartition::APreviewSection::ForAllPrimitiveComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 107 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::ForAllPrimitiveComponents(TFunctionRef<bool (UPrimitiveComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262946)

<a id="sym-265041"></a>

## UE::MeshPartition::APreviewSection::OnStaticMeshBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 109 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::OnStaticMeshBuild(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262943)

<a id="sym-265042"></a>

## UE::MeshPartition::APreviewSection::OnFarFieldStaticMeshBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 110 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::OnFarFieldStaticMeshBuild(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262944)

<a id="sym-265043"></a>

## UE::MeshPartition::APreviewSection::InvalidateRenderStates

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 111 · prototype

```
UE_API void UE::MeshPartition::APreviewSection::InvalidateRenderStates()
```

[Разбор связанной реализации](symbols-0263.md#sym-262926)

<a id="sym-265044"></a>

## UE::MeshPartition::APreviewSection::GetPreviewMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 113 · prototype

```
UE_API UMaterialInterface * UE::MeshPartition::APreviewSection::GetPreviewMaterial() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262945)

<a id="sym-265045"></a>

## UE::MeshPartition::FRVTTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRVTTransformer.h, строка 28 · prototype

```
UE_API bool UE::MeshPartition::FRVTTransformer::Execute(MeshPartition::UPreviewMeshComponent & InPreviewMeshComponent,const MeshPartition::UMeshPartitionDefinition * InDefinition,const MeshPartition::FCommonBuildVariant & InBuildVariant) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262962)

<a id="sym-265046"></a>

## UE::MeshPartition::FRVTTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRVTTransformer.h, строка 30 · prototype

```
UE_API bool UE::MeshPartition::FRVTTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262963)

<a id="sym-265047"></a>

## UE::MeshPartition::FRVTTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRVTTransformer.h, строка 32 · prototype

```
UE_API void UE::MeshPartition::FRVTTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262965)

<a id="sym-265048"></a>

## UE::MeshPartition::FRVTTransformer::SetRuntimeVirtualTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRVTTransformer.h, строка 35 · prototype

```
void UE::MeshPartition::FRVTTransformer::SetRuntimeVirtualTextures(const MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262966)

<a id="sym-265049"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::ComputeSectionResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 40 · prototype

```
UE_API FInt32Point UE::MeshPartition::FRectangleGeneratorUtils::ComputeSectionResolution(const FInt32Point MeshResolution,const int32 MaxTrianglesPerSection)
```

[Разбор связанной реализации](symbols-0263.md#sym-262970)

Комментарий исходника

```
Compute the canonical section for the spatial decomposition of the given mesh resolution (in quads).
A resolution of zero will be returned if any of the inputs are .leq. to zero.
Note: when the mesh is decomposed into sections, it may require some smaller sections to complete the 
decomposition (see comment in ComputeSectionInfos )
```

<a id="sym-265050"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::ComputeSectionInfos

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 47 · prototype

```
UE_API TArray<FSectionInfo> UE::MeshPartition::FRectangleGeneratorUtils::ComputeSectionInfos(const FInt32Point MeshResolution,const FInt32Point SectionsResolution)
```

Комментарий исходника

```
Compute the partitions of the the mesh based on the provided mesh resolution and optimal section resolution.
Note, in the case that the mesh resolution is not a multiple of the section resolution, the remainder sections will be smaller.
@return Array of FSectionInfo
```

<a id="sym-265051"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::SpawnBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 53 · prototype

```
UE_API TArray<MeshPartition::UMeshProviderModifier * > UE::MeshPartition::FRectangleGeneratorUtils::SpawnBaseModifiers(const TArray<FSectionInfo> & SectionInfos,const FVector & MeshSize,const FVector2d & MeshWorldOffset,const FTransform & ToWorld,const bool bRegisterModifers,UWorldPartition * WorldPartition,UMeshPartitionEditorComponent * MegaMeshEditorComponent,FSlowTask * SlowTask=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262972)

Комментарий исходника

```
Spawn in the world (and optionally register) base modifiers associated with the MegaMesh by means of the provided MegaMeshEditorComponent
@return Array of pointers to the MegaMesh MeshProviders corresponding to the base modifiers.
```

<a id="sym-265052"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::SpawnLocationVolumes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 58 · prototype

```
UE_API void UE::MeshPartition::FRectangleGeneratorUtils::SpawnLocationVolumes(const FVector & MeshSize,const FVector2d & MeshWorldOffset,const FInt32Point & LocationVolumesResolution,UWorld * const World,AMeshPartition * const MegaMesh,FSlowTask * SlowTask=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262968)

Комментарий исходника

```
Spawn location volumes in the world and attach them to the MegaMesh.  To be used by world partition.
```

<a id="sym-265053"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::CreateLocationVolume

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 60 · prototype

```
UE_API ALocationVolume * UE::MeshPartition::FRectangleGeneratorUtils::CreateLocationVolume(UWorld * const World,AMeshPartition * const MegaMesh,const FString & Label,const FBox & Bounds)
```

[Разбор связанной реализации](symbols-0263.md#sym-262967)

<a id="sym-265054"></a>

## UE::MeshPartition::FRectangleGeneratorUtils::GenerateSectionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 66 · prototype

```
UE_API void UE::MeshPartition::FRectangleGeneratorUtils::GenerateSectionMesh(Geometry::FDynamicMesh3 & Mesh,const FSectionInfo & SectionInfo,const FVector & MeshSize,TFunction<double (FVector2f)> & GetHeight)
```

Комментарий исходника

```
Create a height field rectangular mesh with the size and UVs specified by SectionInfo
If GetHeight references an unset TFunction, the mesh will be planar.
```

<a id="sym-265055"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::FMegaMeshGeneratorBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 76 · prototype

```
UE::MeshPartition::FMegaMeshGeneratorBase::FMegaMeshGeneratorBase()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265056"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::GetErrorText

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 79 · function

```
const FText & UE::MeshPartition::FMegaMeshGeneratorBase::GetErrorText() const
```

Границы Ctags · строки 79–79

```
79 Возвращает ErrorText
```

<a id="sym-265057"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::GetMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 82 · function

```
AMeshPartition * UE::MeshPartition::FMegaMeshGeneratorBase::GetMegaMesh() const
```

AST · строки 82–82

```
82 Возвращает MegaMesh
```

<a id="sym-265058"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::SaveActorPackages

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 87 · prototype

```
UE_API void UE::MeshPartition::FMegaMeshGeneratorBase::SaveActorPackages(const TArray<TWeakObjectPtr<AActor>> & InActorsToSave)
```

[Разбор связанной реализации](symbols-0263.md#sym-262975)

<a id="sym-265059"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::CancelAndWait

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::FMegaMeshGeneratorBase::CancelAndWait(UWorld * World)
```

[Разбор связанной реализации](symbols-0263.md#sym-262978)

Комментарий исходника

```
Cancel and block until all outstanding tasks are finished executing.
```

<a id="sym-265060"></a>

## UE::MeshPartition::FMegaMeshGeneratorBase::UnloadActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 92 · prototype

```
UE_API void UE::MeshPartition::FMegaMeshGeneratorBase::UnloadActors(const TArray<TWeakObjectPtr<AActor>> & InActorsToUnload,UWorld * World) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262976)

<a id="sym-265061"></a>

## UE::MeshPartition::FMegaMeshRectangleGenerator::FMegaMeshRectangleGenerator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 139 · function

```
UE::MeshPartition::FMegaMeshRectangleGenerator::FMegaMeshRectangleGenerator(const FMegaMeshRectangleGeneratorParams & InParams,UWorld & InWorld,FTransform InToWorld,AMeshPartition * InMegaMesh=nullptr)
```

AST · строки 139–144

```
140 Инициализирует — : World(&InWorld) , Params(InParams) , ToWorld(InToWorld) , ExistingMegaMesh(InMegaMesh)
144 Пустое тело функции.
```

<a id="sym-265062"></a>

## UE::MeshPartition::FMegaMeshRectangleGenerator::Generate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 152 · prototype

```
UE_API bool UE::MeshPartition::FMegaMeshRectangleGenerator::Generate(FPackageSourceControlHelper * InSourceControlHelper)
```

[Разбор связанной реализации](symbols-0263.md#sym-262984)

Комментарий исходника

```
Execute the Generate operation. If an FPackageSourceControlHelper is provided, newly created packages will also be added to source control.
Returns true if the operation succeeded, false otherwise.
Note: On failure, diagnostic error message can be retrieved with `GetErrorText`.
```

<a id="sym-265063"></a>

## UE::MeshPartition::FMegaMeshRectangleGenerator::FMegaMeshRectangleGenerator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 156 · prototype

```
UE_API UE::MeshPartition::FMegaMeshRectangleGenerator::FMegaMeshRectangleGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-265064"></a>

## UE::MeshPartition::FMegaMeshRectangleGenerator::LaunchBuildSectionTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRectangleGenerator.h, строка 160 · prototype

```
UE_API Tasks::FTask UE::MeshPartition::FMegaMeshRectangleGenerator::LaunchBuildSectionTask(const FSectionInfo & SectionInfo,Geometry::FDynamicMesh3 & Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-265065"></a>

## UE::MeshPartition::FRenderCaptureManager::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRenderingUtils.h, строка 15 · prototype

```
FRenderCaptureManager & UE::MeshPartition::FRenderCaptureManager::Get()
```

[Разбор связанной реализации](symbols-0263.md#sym-262986)

<a id="sym-265066"></a>

## UE::MeshPartition::FRenderCaptureManager::CaptureNextBatch

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRenderingUtils.h, строка 17 · prototype

```
void UE::MeshPartition::FRenderCaptureManager::CaptureNextBatch()
```

[Разбор связанной реализации](symbols-0263.md#sym-262988)

<a id="sym-265067"></a>

## UE::MeshPartition::FRenderCaptureManager::BeginCapture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRenderingUtils.h, строка 18 · prototype

```
void UE::MeshPartition::FRenderCaptureManager::BeginCapture(FRDGBuilder & InGraphBuilder)
```

[Разбор связанной реализации](symbols-0263.md#sym-262989)

<a id="sym-265068"></a>

## UE::MeshPartition::FRenderCaptureManager::EndCapture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRenderingUtils.h, строка 19 · prototype

```
void UE::MeshPartition::FRenderCaptureManager::EndCapture()
```

[Разбор связанной реализации](symbols-0263.md#sym-262990)

<a id="sym-265069"></a>

## UE::MeshPartition::URuntimeCellTransformer::PreTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRuntimeCellTransformer.h, строка 20 · prototype

```
void UE::MeshPartition::URuntimeCellTransformer::PreTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0263.md#sym-262992)

<a id="sym-265070"></a>

## UE::MeshPartition::URuntimeCellTransformer::Transform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRuntimeCellTransformer.h, строка 21 · prototype

```
void UE::MeshPartition::URuntimeCellTransformer::Transform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0263.md#sym-262993)

<a id="sym-265071"></a>

## UE::MeshPartition::URuntimeCellTransformer::PostTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionRuntimeCellTransformer.h, строка 22 · prototype

```
void UE::MeshPartition::URuntimeCellTransformer::PostTransform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0263.md#sym-262995)

<a id="sym-265072"></a>

## UE::MeshPartition::FSeparateWorldBuilder::~FSeparateWorldBuilder

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 19 · prototype

```
UE::MeshPartition::FSeparateWorldBuilder::~FSeparateWorldBuilder()
```

[Разбор связанной реализации](symbols-0264.md#sym-263017)

<a id="sym-265073"></a>

## UE::MeshPartition::FSeparateWorldBuilder::RequestCompiledSectionBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 22 · prototype

```
void UE::MeshPartition::FSeparateWorldBuilder::RequestCompiledSectionBuild(MeshPartition::ACompiledSection * InCompiledSection)
```

[Разбор связанной реализации](symbols-0264.md#sym-263014)

Комментарий исходника

```
Add a compiled section build request to the queue
```

<a id="sym-265074"></a>

## UE::MeshPartition::FSeparateWorldBuilder::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 25 · prototype

```
void UE::MeshPartition::FSeparateWorldBuilder::Tick()
```

[Разбор связанной реализации](symbols-0264.md#sym-263015)

Комментарий исходника

```
Execute queued compiled section builds
```

<a id="sym-265075"></a>

## UE::MeshPartition::FSeparateWorldBuilder::ClearRequests

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 28 · prototype

```
void UE::MeshPartition::FSeparateWorldBuilder::ClearRequests()
```

[Разбор связанной реализации](symbols-0264.md#sym-263016)

Комментарий исходника

```
Clears all pending compiled section builds requests.
```

<a id="sym-265076"></a>

## UE::MeshPartition::FSeparateWorldBuilder::FBuilderWorldScope::FBuilderWorldScope

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 38 · prototype

```
UE::MeshPartition::FSeparateWorldBuilder::FBuilderWorldScope::FBuilderWorldScope(FSeparateWorldBuilder & InOwner,const FString & InWorldPackageName)
```

[Разбор связанной реализации](symbols-0264.md#sym-263009)

<a id="sym-265077"></a>

## UE::MeshPartition::FSeparateWorldBuilder::FBuilderWorldScope::~FBuilderWorldScope

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 39 · prototype

```
UE::MeshPartition::FSeparateWorldBuilder::FBuilderWorldScope::~FBuilderWorldScope()
```

[Разбор связанной реализации](symbols-0264.md#sym-263010)

<a id="sym-265078"></a>

## UE::MeshPartition::FSeparateWorldBuilder::BuildCompiledSectionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSeparateWorldBuilder.h, строка 48 · prototype

```
void UE::MeshPartition::FSeparateWorldBuilder::BuildCompiledSectionMesh(MeshPartition::ACompiledSection * InCompiledSection,FName InBuildVariantName)
```

[Разбор связанной реализации](symbols-0264.md#sym-263011)

<a id="sym-265079"></a>

## UE::MeshPartition::FMeshSkirtTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSkirtTransformer.h, строка 26 · prototype

```
UE_API bool UE::MeshPartition::FMeshSkirtTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263018)

<a id="sym-265080"></a>

## UE::MeshPartition::FMeshSkirtTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSkirtTransformer.h, строка 28 · prototype

```
UE_API void UE::MeshPartition::FMeshSkirtTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263019)

<a id="sym-265081"></a>

## UE::MeshPartition::FStaticMeshTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionStaticMeshTransformer.h, строка 179 · prototype

```
UE_API bool UE::MeshPartition::FStaticMeshTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263024)

<a id="sym-265082"></a>

## UE::MeshPartition::FStaticMeshTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionStaticMeshTransformer.h, строка 181 · prototype

```
UE_API void UE::MeshPartition::FStaticMeshTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263028)

<a id="sym-265083"></a>

## UE::MeshPartition::FStaticMeshTransformer::CreateStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionStaticMeshTransformer.h, строка 184 · prototype

```
TArray<UStaticMesh * > UE::MeshPartition::FStaticMeshTransformer::CreateStaticMeshes(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263029)

<a id="sym-265084"></a>

## UE::MeshPartition::FStaticMeshTransformer::BuildStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionStaticMeshTransformer.h, строка 186 · prototype

```
void UE::MeshPartition::FStaticMeshTransformer::BuildStaticMesh(MeshPartition::FTransformerContext & InTransformerContext,UE::Tasks::TTask<TArray<UStaticMesh * >> & InCreateStaticMeshesTask,const int32 InTransformerUnitIndex) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263030)

<a id="sym-265085"></a>

## UE::MeshPartition::FStaticMeshTransformer::FinalizeStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionStaticMeshTransformer.h, строка 188 · prototype

```
void UE::MeshPartition::FStaticMeshTransformer::FinalizeStaticMeshes(MeshPartition::FTransformerContext & InTransformerContext,UE::Tasks::TTask<TArray<UStaticMesh * >> & InCreateStaticMeshesTask) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263031)

<a id="sym-265086"></a>

## UE::MeshPartition::FSubsectionTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSubsectionTransformer.h, строка 26 · prototype

```
UE_API bool UE::MeshPartition::FSubsectionTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263034)

<a id="sym-265087"></a>

## UE::MeshPartition::FSubsectionTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionSubsectionTransformer.h, строка 28 · prototype

```
UE_API void UE::MeshPartition::FSubsectionTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263035)

<a id="sym-265088"></a>

## UE::MeshPartition::FWPActorPropertiesTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWPActorPropertiesTransformer.h, строка 29 · prototype

```
UE_API bool UE::MeshPartition::FWPActorPropertiesTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263036)

<a id="sym-265089"></a>

## UE::MeshPartition::FWPActorPropertiesTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWPActorPropertiesTransformer.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::FWPActorPropertiesTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263038)

<a id="sym-265090"></a>

## UE::MeshPartition::FWPActorPropertiesTransformer::GetRuntimeGrid

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWPActorPropertiesTransformer.h, строка 33 · function

```
FName UE::MeshPartition::FWPActorPropertiesTransformer::GetRuntimeGrid() const
```

AST · строки 33–33

```
33 Возвращает RuntimeGrid
```

<a id="sym-265091"></a>

## UE::MeshPartition::FWPActorPropertiesTransformer::SetActorProperties

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWPActorPropertiesTransformer.h, строка 36 · prototype

```
void UE::MeshPartition::FWPActorPropertiesTransformer::SetActorProperties(const MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263039)

<a id="sym-265092"></a>

## UE::MeshPartition::WorldPartitionHelpers::ResolveGridFromPipeline

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 30 · prototype

```
MeshPartition::FGridSettings UE::MeshPartition::WorldPartitionHelpers::ResolveGridFromPipeline(const MeshPartition::FCompiledSectionBuildVariant & InBuildVariant,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263041)

Комментарий исходника

```
Resolves the WP grid for a build variant by scanning its transformer pipeline.
Finds the last FWPActorPropertiesTransformer, reads its RuntimeGrid name, and resolves
both the cell size and the 2D flag in a single pass.
Fallback: if the named grid is not found, tries the main grid (NAME_None).
Returns a default-constructed FGridSettings (CellSize=0, bIs2D=false) if no WP transformer is found or no grid resolves.
```

<a id="sym-265093"></a>

## UE::MeshPartition::WorldPartitionHelpers::EstimateGridCells

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 44 · prototype

```
TArray<FGridCellEstimate> UE::MeshPartition::WorldPartitionHelpers::EstimateGridCells(const FBox & InGroupBounds,const MeshPartition::FGridSettings & InGridSettings,const FTransform & InLocalToWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263042)

Комментарий исходника

```
Computes per-cell bounds from a bounding box and grid configuration, using the same snapping as BuildSections.
 Returns all cells that the bounds overlap (some may contain no actual geometry).
 When `InGridSettings.bIs2D` is true, all cells share `GridCellCoord.Z=0` and span the full Z extent of `InGroupBounds`.
 Pass the MeshPartition actor's LocalToWorld so cell coords align with the WP runtime grid when the actor is translated;
 pass FTransform::Identity for non world space aligned splits.
```

<a id="sym-265094"></a>

## UE::MeshPartition::WorldPartitionHelpers::LoadAllLevelInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 46 · prototype

```
TSet<ULevelStreaming * > UE::MeshPartition::WorldPartitionHelpers::LoadAllLevelInstances(UWorldPartition * WorldPartition,TSet<FWorldPartitionReference> & InOutActorRefs)
```

[Разбор связанной реализации](symbols-0264.md#sym-263044)

<a id="sym-265095"></a>

## UE::MeshPartition::WorldPartitionHelpers::LoadAllActorsFromStreamingLevels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 48 · prototype

```
void UE::MeshPartition::WorldPartitionHelpers::LoadAllActorsFromStreamingLevels(MeshPartition::FModifierGroup & InGroup,const AMeshPartition * InMegaMesh,UWorldPartition * WorldPartition,TSet<FWorldPartitionReference> & InOutActorRefs,TFunctionRef<void (AActor * Modifier,bool bIsInLevelInstance)> PerActorCallback,TFunctionRef<void (MeshPartition::UModifierComponent * Modifier,bool bIsInLevelInstance)> PerModifierCallback)
```

[Разбор связанной реализации](symbols-0264.md#sym-263045)

<a id="sym-265096"></a>

## UE::MeshPartition::WorldPartitionHelpers::LoadGroupModifiersViaWorldPartitionRef

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 56 · prototype

```
void UE::MeshPartition::WorldPartitionHelpers::LoadGroupModifiersViaWorldPartitionRef(MeshPartition::FModifierGroup & InGroup,UWorldPartition * InWorldPartition,TSet<FWorldPartitionReference> & OutActorRefs)
```

[Разбор связанной реализации](symbols-0264.md#sym-263046)

<a id="sym-265097"></a>

## UE::MeshPartition::WorldPartitionHelpers::LoadAllRelevantMegaMeshActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldPartitionHelpers.h, строка 58 · prototype

```
void UE::MeshPartition::WorldPartitionHelpers::LoadAllRelevantMegaMeshActors(MeshPartition::FModifierGroup & InGroup,const AMeshPartition * InMegaMesh,TSet<FWorldPartitionReference> & OutActorRefs,TFunctionRef<void (AActor * Modifier,bool bIsInLevelInstance)> PerActorCallback,TFunctionRef<void (MeshPartition::UModifierComponent * Modifier,bool bIsInLevelInstance)> PerModifierCallback)
```

[Разбор связанной реализации](symbols-0264.md#sym-263048)

<a id="sym-265098"></a>

## UE::MeshPartition::FCompiledSectionStatus::ToString

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 29 · prototype

```
FString UE::MeshPartition::FCompiledSectionStatus::ToString() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263070)

<a id="sym-265099"></a>

## UE::MeshPartition::FCompiledSectionStatus::GetDetailsString

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 30 · prototype

```
FString UE::MeshPartition::FCompiledSectionStatus::GetDetailsString(int32 CompiledSectionIndex,const FMeshPartitionUpdater & MeshPartitionUpdater,IAssetRegistry & AssetRegistry) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263071)

<a id="sym-265100"></a>

## UE::MeshPartition::FBuildVariantUpdater::FBuildVariantUpdater

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 39 · prototype

```
UE::MeshPartition::FBuildVariantUpdater::FBuildVariantUpdater(const FGuid & InBuildKey,const AMeshPartition * InMeshPartition,const UMeshPartitionDefinition & InMeshPartitionDefinition,const MeshPartition::FModifierGrouping & InTargetModifierGrouping,TSharedPtr<MeshPartition::FCachedDescriptors> InAllMeshPartitionDescriptors,IAssetRegistry & InAssetRegistry,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263054)

<a id="sym-265101"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetTargetGroupIndexFromModifierSetHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 66 · function

```
int32 UE::MeshPartition::FBuildVariantUpdater::GetTargetGroupIndexFromModifierSetHash(const FGuid & ModifierSetHash) const
```

Возвращает результат ModifierSetHashToTargetGroupIndex.FindRef с аргументами ModifierSetHash, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает ModifierSetHashToTargetGroupIndex.FindRef(ModifierSetHash, -1)
```

<a id="sym-265102"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetTargetModifierGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 67 · function

```
TConstArrayView<MeshPartition::FModifierGroup> UE::MeshPartition::FBuildVariantUpdater::GetTargetModifierGroups() const
```

Возвращает результат TargetGrouping.GetModifierGroups без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TargetGrouping.GetModifierGroups()
```

<a id="sym-265103"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetBuildVariantName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 69 · function

```
FName UE::MeshPartition::FBuildVariantUpdater::GetBuildVariantName() const
```

AST · строки 69–69

```
69 Возвращает BuildInfo.BuildVariantName
```

<a id="sym-265104"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetTargetGrouping

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 70 · function

```
const MeshPartition::FModifierGrouping & UE::MeshPartition::FBuildVariantUpdater::GetTargetGrouping() const
```

Границы Ctags · строки 70–70

```
70 Возвращает TargetGrouping
```

<a id="sym-265105"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetBuildInfo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 71 · function

```
const FCompiledSectionBuildInfo & UE::MeshPartition::FBuildVariantUpdater::GetBuildInfo() const
```

Границы Ctags · строки 71–71

```
71 Возвращает BuildInfo
```

<a id="sym-265106"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetMeshPartitionPath

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 72 · function

```
const FSoftObjectPath & UE::MeshPartition::FBuildVariantUpdater::GetMeshPartitionPath() const
```

Границы Ctags · строки 72–72

```
72 Возвращает BuildInfo.MegaMeshPath
```

<a id="sym-265107"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetGridSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 73 · function

```
const MeshPartition::FGridSettings & UE::MeshPartition::FBuildVariantUpdater::GetGridSettings() const
```

Границы Ctags · строки 73–73

```
73 Возвращает GridSettings
```

<a id="sym-265108"></a>

## UE::MeshPartition::FBuildVariantUpdater::HasReusableCompiledSectionsForGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 75 · prototype

```
bool UE::MeshPartition::FBuildVariantUpdater::HasReusableCompiledSectionsForGroup(int32 InGroupIndex,const FMeshPartitionUpdater & InMeshPartitionUpdater) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263055)

<a id="sym-265109"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetReusableCompiledSectionIndicesForGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 76 · function

```
const TMap<FIntVector,int32> & UE::MeshPartition::FBuildVariantUpdater::GetReusableCompiledSectionIndicesForGroup(int32 InGroupIndex) const
```

Возвращает результат индексирования ReusableCompiledSectionIndicesForGroup значением InGroupIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReusableCompiledSectionIndicesForGroup.

Границы Ctags · строки 76–76

```
76 Возвращает ReusableCompiledSectionIndicesForGroup[InGroupIndex]
```

<a id="sym-265110"></a>

## UE::MeshPartition::FBuildVariantUpdater::GetBaseModifiersNeedingCreation

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 78 · function

```
const TMap<FSoftObjectPath,MeshPartition::FModifierDesc> & UE::MeshPartition::FBuildVariantUpdater::GetBaseModifiersNeedingCreation() const
```

Границы Ctags · строки 78–78

```
78 Возвращает BaseModifiersNeedingCreation
```

<a id="sym-265111"></a>

## UE::MeshPartition::FMeshPartitionUpdater::FMeshPartitionUpdater

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 113 · prototype

```
UE::MeshPartition::FMeshPartitionUpdater::FMeshPartitionUpdater(const FGuid & InBuildKey,const AMeshPartition * InMeshPartition,const UMeshPartitionDefinition & InMeshPartitionDefinition,TSharedPtr<MeshPartition::FCachedDescriptors> InMeshPartitionAllCachedDescriptors,TConstArrayView<FName> InTargetBuildVariantNames,IAssetRegistry & InAssetRegistry,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263053)

<a id="sym-265112"></a>

## UE::MeshPartition::FMeshPartitionUpdater::GetBuildVariantUpdater

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 114 · function

```
const FBuildVariantUpdater * UE::MeshPartition::FMeshPartitionUpdater::GetBuildVariantUpdater(const FName & BuildVariantName) const
```

Возвращает результат BuildVariantUpdaters.Find с аргументами BuildVariantName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает BuildVariantUpdaters.Find(BuildVariantName)
```

<a id="sym-265113"></a>

## UE::MeshPartition::FMeshPartitionUpdater::ForAllBuildVariants

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 115 · prototype

```
void UE::MeshPartition::FMeshPartitionUpdater::ForAllBuildVariants(TFunctionRef<bool (const MeshPartition::FBuildVariantUpdater &)> InFunc) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263060)

<a id="sym-265114"></a>

## UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionDescriptor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 117 · function

```
const FCompiledSectionDescriptor * UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionDescriptor(int32 CompiledSectionIndex) const
```

AST · строки 117–117

```
117 Возвращает CompiledSections.IsValidIndex(CompiledSectionIndex) ? &CompiledSections[CompiledSectionIndex] : nullptr
```

<a id="sym-265115"></a>

## UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 118 · prototype

```
const FCompiledSectionStatus * UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionStatus(int32 CompiledSectionIndex) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263061)

<a id="sym-265116"></a>

## UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 119 · prototype

```
const FCompiledSectionStatus * UE::MeshPartition::FMeshPartitionUpdater::GetCompiledSectionStatus(const ACompiledSection * CompiledSection) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263062)

<a id="sym-265117"></a>

## UE::MeshPartition::FMeshPartitionUpdater::GetStatusSummary

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 121 · prototype

```
void UE::MeshPartition::FMeshPartitionUpdater::GetStatusSummary(FStatusSummary & InOutSummary) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263067)

<a id="sym-265118"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::FMeshPartitionWorldUpdater

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 146 · prototype

```
UE::MeshPartition::FMeshPartitionWorldUpdater::FMeshPartitionWorldUpdater(UWorld * InWorld,EUpdateMode InUpdateMode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263051)

Комментарий исходника

```
construct world updater for the specified world
```

<a id="sym-265119"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetUpdateMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 148 · function

```
EUpdateMode UE::MeshPartition::FMeshPartitionWorldUpdater::GetUpdateMode() const
```

AST · строки 148–148

```
148 Возвращает UpdateMode
```

<a id="sym-265120"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetBuildKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 149 · function

```
const FGuid & UE::MeshPartition::FMeshPartitionWorldUpdater::GetBuildKey() const
```

Границы Ctags · строки 149–149

```
149 Возвращает BuildKey
```

<a id="sym-265121"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::CreatePlaceholderActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 151 · prototype

```
int32 UE::MeshPartition::FMeshPartitionWorldUpdater::CreatePlaceholderActors(UWorld * InTargetWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263056)

<a id="sym-265122"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::RemovePlaceholderActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 152 · prototype

```
int32 UE::MeshPartition::FMeshPartitionWorldUpdater::RemovePlaceholderActors()
```

[Разбор связанной реализации](symbols-0264.md#sym-263059)

<a id="sym-265123"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetPlaceholderWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 153 · function

```
UWorld * UE::MeshPartition::FMeshPartitionWorldUpdater::GetPlaceholderWorld() const
```

Возвращает результат PlaceholdersAddedToWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает PlaceholdersAddedToWorld.Get()
```

<a id="sym-265124"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetMeshPartitionUpdaterFor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 155 · prototype

```
const FMeshPartitionUpdater * UE::MeshPartition::FMeshPartitionWorldUpdater::GetMeshPartitionUpdaterFor(const ACompiledSection * CompiledSection) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263063)

<a id="sym-265125"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetCompiledSectionStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 156 · prototype

```
const FCompiledSectionStatus * UE::MeshPartition::FMeshPartitionWorldUpdater::GetCompiledSectionStatus(const ACompiledSection * CompiledSection) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263064)

<a id="sym-265126"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::ReportStats

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 158 · prototype

```
void UE::MeshPartition::FMeshPartitionWorldUpdater::ReportStats() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263065)

<a id="sym-265127"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::GetStatusSummary

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 159 · prototype

```
void UE::MeshPartition::FMeshPartitionWorldUpdater::GetStatusSummary(FStatusSummary & InOutSummary) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263066)

<a id="sym-265128"></a>

## UE::MeshPartition::FMeshPartitionWorldUpdater::ReportSectionStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 160 · prototype

```
void UE::MeshPartition::FMeshPartitionWorldUpdater::ReportSectionStatus(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263068)

<a id="sym-265129"></a>

## UE::MeshPartition::FStatusSummary::SectionsUpToDate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 203 · function

```
int32 UE::MeshPartition::FStatusSummary::SectionsUpToDate()
```

AST · строки 203–203

```
203 Возвращает CompiledSections.Reuse
```

<a id="sym-265130"></a>

## UE::MeshPartition::FStatusSummary::SectionsOutOfDate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 206 · function

```
int32 UE::MeshPartition::FStatusSummary::SectionsOutOfDate()
```

AST · строки 206–206

```
206 Возвращает CompiledSections.PackageHashFails + CompiledSections.ClassHashFails
```

<a id="sym-265131"></a>

## UE::MeshPartition::FStatusSummary::GroupsMissing

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 209 · function

```
int32 UE::MeshPartition::FStatusSummary::GroupsMissing()
```

AST · строки 209–209

```
209 Возвращает CompiledSections.Missing
```

<a id="sym-265132"></a>

## UE::MeshPartition::FStatusSummary::CompiledSectionsToRemove

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionWorldUpdater.h, строка 212 · function

```
int32 UE::MeshPartition::FStatusSummary::CompiledSectionsToRemove()
```

AST · строки 212–212

```
212 Возвращает CompiledSections.Placeholders + CompiledSections.NonTargetVariant + CompiledSections.MismatchedModifiers + CompiledSections.Duplicates + CompiledSections.BuildVariantHashFails
```

<a id="sym-265133"></a>

## UE::MeshPartition::ICodeReusableModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/CodeReusableMeshPartitionModifierInterface.h, строка 40 · prototype

```
void UE::MeshPartition::ICodeReusableModifier::SetDisabledByCode(bool bDisabledIn)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-265134"></a>

## UE::MeshPartition::ICodeReusableModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/CodeReusableMeshPartitionModifierInterface.h, строка 45 · prototype

```
void UE::MeshPartition::ICodeReusableModifier::ResetForReuse()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-265135"></a>

## UE::MeshPartition::ICodeReusableModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/CodeReusableMeshPartitionModifierInterface.h, строка 51 · prototype

```
bool UE::MeshPartition::ICodeReusableModifier::IsUsed() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-265136"></a>

## UE::MeshPartition::UBooleanModifier::UBooleanModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 110 · prototype

```
UE_API UE::MeshPartition::UBooleanModifier::UBooleanModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263084)

<a id="sym-265137"></a>

## UE::MeshPartition::UBooleanModifier::UpdateFromMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 116 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::UpdateFromMesh()
```

[Разбор связанной реализации](symbols-0264.md#sym-263086)

Комментарий исходника

```
Updates internal mesh data from given detail panel inputs
```

<a id="sym-265138"></a>

## UE::MeshPartition::UBooleanModifier::ProcessMeshInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 119 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::ProcessMeshInstance(FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263090)

Комментарий исходника

```
MeshPartition::UMeshBasedModifierBase
```

<a id="sym-265139"></a>

## UE::MeshPartition::UBooleanModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 122 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UBooleanModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263087)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265140"></a>

## UE::MeshPartition::UBooleanModifier::IsContiguous

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 123 · function

```
bool UE::MeshPartition::UBooleanModifier::IsContiguous() const
```

Результат определяет оператор != для левого операнда BooleanOp и правого операнда EBooleanOperation::Trim.

AST · строки 123–123

```
123 Возвращает BooleanOp != EBooleanOperation::Trim
```

<a id="sym-265141"></a>

## UE::MeshPartition::UBooleanModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 124 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UBooleanModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263089)

<a id="sym-265142"></a>

## UE::MeshPartition::UBooleanModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 125 · prototype

```
UE_API FGuid UE::MeshPartition::UBooleanModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263094)

<a id="sym-265143"></a>

## UE::MeshPartition::UBooleanModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 126 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263095)

<a id="sym-265144"></a>

## UE::MeshPartition::UBooleanModifier::GetComplexity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 127 · prototype

```
UE_API double UE::MeshPartition::UBooleanModifier::GetComplexity() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263096)

<a id="sym-265145"></a>

## UE::MeshPartition::UBooleanModifier::SetExpandOperatorBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 134 · function

```
void UE::MeshPartition::UBooleanModifier::SetExpandOperatorBounds(const FVector3d & InExpandOperatorBounds)
```

Выполняет присваивание ExpandOperatorBounds из InExpandOperatorBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в ExpandOperatorBounds значение InExpandOperatorBounds
```

<a id="sym-265146"></a>

## UE::MeshPartition::UBooleanModifier::GetExpandOperatorBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 139 · function

```
const FVector3d & UE::MeshPartition::UBooleanModifier::GetExpandOperatorBounds() const
```

Границы Ctags · строки 139–139

```
139 Возвращает ExpandOperatorBounds
```

<a id="sym-265147"></a>

## UE::MeshPartition::UBooleanModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 142 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263085)

Комментарий исходника

```
UObject
```

<a id="sym-265148"></a>

## UE::MeshPartition::UBooleanModifier::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 143 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263092)

<a id="sym-265149"></a>

## UE::MeshPartition::UBooleanModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 145 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263093)

<a id="sym-265150"></a>

## UE::MeshPartition::UBooleanModifier::PostUpdateMeshInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 149 · prototype

```
UE_API void UE::MeshPartition::UBooleanModifier::PostUpdateMeshInstance(const FDynamicMesh3 & MeshInstanceData)
```

[Разбор связанной реализации](symbols-0264.md#sym-263091)

<a id="sym-265151"></a>

## UE::MeshPartition::UBooleanModifier::ComputeWorldExpandedBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 151 · prototype

```
UE_API FBox UE::MeshPartition::UBooleanModifier::ComputeWorldExpandedBounds(FVector ExpandAmount) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263088)

<a id="sym-265152"></a>

## UE::MeshPartition::UBooleanModifier::ShouldDrawSolidPreview

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionBooleanModifier.h, строка 153 · function

```
bool UE::MeshPartition::UBooleanModifier::ShouldDrawSolidPreview() const
```

AST · строки 153–163

```
155 Если (DrawSolidMesh == EMegaMeshBooleanModifierPreviewVisOptions::WhenTemporarilyDisabled)
157   Возвращает IsTemporarilyDisabledInEditor()
159 Иначе
161   Возвращает DrawSolidMesh == EMegaMeshBooleanModifierPreviewVisOptions::Always
```

<a id="sym-265153"></a>

## UE::MeshPartition::UEditableModifierBase::UEditableModifierBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 23 · function

```
UE::MeshPartition::UEditableModifierBase::UEditableModifierBase()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-265154"></a>

## UE::MeshPartition::UEditableModifierBase::SupportsToolEditing

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 26 · function

```
bool UE::MeshPartition::UEditableModifierBase::SupportsToolEditing() const
```

AST · строки 26–30

```
29 Возвращает GetMeshPartitionEditorComponent() != nullptr
```

<a id="sym-265155"></a>

## UE::MeshPartition::UEditableModifierBase::ApplyEditWithMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 33 · function

```
void UE::MeshPartition::UEditableModifierBase::ApplyEditWithMesh(const FDynamicMesh3 & UpdatedMesh)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-265156"></a>

## UE::MeshPartition::UEditableModifierBase::PrepareForEdit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 38 · function

```
void UE::MeshPartition::UEditableModifierBase::PrepareForEdit(FDynamicMesh3 & EditMesh) const
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-265157"></a>

## UE::MeshPartition::UEditableModifierBase::GetBoundsForEdit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 46 · function

```
TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UEditableModifierBase::GetBoundsForEdit() const
```

AST · строки 46–56

```
48 Объявляет — TArray<FBox> ModifierBounds = ComputeBounds();
49 Объявляет — TArray<Geometry::FOrientedBox3d> OrientedBounds;
50 Вызывает Algo::Transform(ModifierBounds, OrientedBounds, [](const FBox& Box) { Geometry::FOrientedBox3d OrientedBox(Box); // Boxes returned by ComputeBounds are in world space already and orienting them would cause them to be larger than they should be. return OrientedBox; })
55 Возвращает OrientedBounds
```

<a id="sym-265158"></a>

## UE::MeshPartition::UEditableModifierBase::GetBoundsForEdit::__anon4639e1a60102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionEditableModifierBase.h, строка 51 · function

```
UE::MeshPartition::UEditableModifierBase::GetBoundsForEdit::__anon4639e1a60102(const FBox& Box)
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — []
52 Объявляет — Geometry::FOrientedBox3d OrientedBox(Box);
53 Возвращает OrientedBox
```

<a id="sym-265159"></a>

## UE::MeshPartition::UInstancedPatchModifier::UInstancedPatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 32 · prototype

```
UE_API UE::MeshPartition::UInstancedPatchModifier::UInstancedPatchModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263104)

<a id="sym-265160"></a>

## UE::MeshPartition::UInstancedPatchModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 35 · prototype

```
UE_API void UE::MeshPartition::UInstancedPatchModifier::SetDisabledByCode(bool bDisabledByCode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263105)

Комментарий исходника

```
ICodeReusableModifier
```

<a id="sym-265161"></a>

## UE::MeshPartition::UInstancedPatchModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 36 · prototype

```
UE_API void UE::MeshPartition::UInstancedPatchModifier::ResetForReuse()
```

[Разбор связанной реализации](symbols-0264.md#sym-263106)

<a id="sym-265162"></a>

## UE::MeshPartition::UInstancedPatchModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 37 · prototype

```
UE_API bool UE::MeshPartition::UInstancedPatchModifier::IsUsed() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263107)

<a id="sym-265163"></a>

## UE::MeshPartition::UInstancedPatchModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 40 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UInstancedPatchModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263108)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265164"></a>

## UE::MeshPartition::UInstancedPatchModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 41 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UInstancedPatchModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263114)

<a id="sym-265165"></a>

## UE::MeshPartition::UInstancedPatchModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 42 · prototype

```
UE_API FGuid UE::MeshPartition::UInstancedPatchModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263117)

<a id="sym-265166"></a>

## UE::MeshPartition::UInstancedPatchModifier::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 43 · prototype

```
UE_API bool UE::MeshPartition::UInstancedPatchModifier::IsTemporarilyDisabledInEditor() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263118)

<a id="sym-265167"></a>

## UE::MeshPartition::UInstancedPatchModifier::AddInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 46 · prototype

```
UE_API void UE::MeshPartition::UInstancedPatchModifier::AddInstances(const TArray<FVector> & InNewInstances)
```

[Разбор связанной реализации](symbols-0264.md#sym-263110)

<a id="sym-265168"></a>

## UE::MeshPartition::UInstancedPatchModifier::ClearInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 47 · prototype

```
UE_API void UE::MeshPartition::UInstancedPatchModifier::ClearInstances()
```

[Разбор связанной реализации](symbols-0264.md#sym-263111)

<a id="sym-265169"></a>

## UE::MeshPartition::UInstancedPatchModifier::NumInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 48 · function

```
int32 UE::MeshPartition::UInstancedPatchModifier::NumInstances() const
```

Возвращает результат Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Instances.Num()
```

<a id="sym-265170"></a>

## UE::MeshPartition::UInstancedPatchModifier::GetInstanceWorldspaceLocation

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 54 · prototype

```
UE_API FVector UE::MeshPartition::UInstancedPatchModifier::GetInstanceWorldspaceLocation(int InInstanceID) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263112)

Комментарий исходника

```
@return Position of instance in worldspace
```

<a id="sym-265171"></a>

## UE::MeshPartition::UInstancedPatchModifier::GetInstanceWorldspaceBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 56 · prototype

```
UE_API FBox UE::MeshPartition::UInstancedPatchModifier::GetInstanceWorldspaceBounds(int InInstanceID) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263113)

Комментарий исходника

```
@return Bounds of instance in worldspace
```

<a id="sym-265172"></a>

## UE::MeshPartition::UInstancedPatchModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedPatchModifier.h, строка 58 · prototype

```
UE_API void UE::MeshPartition::UInstancedPatchModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263116)

<a id="sym-265173"></a>

## UE::MeshPartition::UInstancedProjectionModifier::UInstancedProjectionModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 53 · prototype

```
UE_API UE::MeshPartition::UInstancedProjectionModifier::UInstancedProjectionModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263126)

<a id="sym-265174"></a>

## UE::MeshPartition::UInstancedProjectionModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 56 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::SetDisabledByCode(bool bDisabledByCode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263147)

Комментарий исходника

```
ICodeReusableModifier
```

<a id="sym-265175"></a>

## UE::MeshPartition::UInstancedProjectionModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 57 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::ResetForReuse()
```

[Разбор связанной реализации](symbols-0264.md#sym-263148)

<a id="sym-265176"></a>

## UE::MeshPartition::UInstancedProjectionModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 58 · prototype

```
UE_API bool UE::MeshPartition::UInstancedProjectionModifier::IsUsed() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263149)

<a id="sym-265177"></a>

## UE::MeshPartition::UInstancedProjectionModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 61 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263128)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265178"></a>

## UE::MeshPartition::UInstancedProjectionModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 62 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263129)

<a id="sym-265179"></a>

## UE::MeshPartition::UInstancedProjectionModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 63 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UInstancedProjectionModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263137)

<a id="sym-265180"></a>

## UE::MeshPartition::UInstancedProjectionModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 64 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UInstancedProjectionModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263150)

<a id="sym-265181"></a>

## UE::MeshPartition::UInstancedProjectionModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 65 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263139)

<a id="sym-265182"></a>

## UE::MeshPartition::UInstancedProjectionModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 66 · prototype

```
UE_API FGuid UE::MeshPartition::UInstancedProjectionModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263152)

<a id="sym-265183"></a>

## UE::MeshPartition::UInstancedProjectionModifier::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 67 · prototype

```
UE_API bool UE::MeshPartition::UInstancedProjectionModifier::IsTemporarilyDisabledInEditor() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263153)

<a id="sym-265184"></a>

## UE::MeshPartition::UInstancedProjectionModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 70 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263127)

Комментарий исходника

```
UObject
```

<a id="sym-265185"></a>

## UE::MeshPartition::UInstancedProjectionModifier::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 72 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263130)

<a id="sym-265186"></a>

## UE::MeshPartition::UInstancedProjectionModifier::PostEditChangeChainProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 73 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263131)

<a id="sym-265187"></a>

## UE::MeshPartition::UInstancedProjectionModifier::AddInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 80 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::AddInstance(const MeshPartition::FInstancedProjectionModifierInstance & NewInstance,bool bUpdateCachedMesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263140)

Комментарий исходника

```
@param bUpdateCachedMesh If true, then any existing cached version of the provided mesh will be updated. This
  can be set to false when adding multiple instances in a row that share the same mesh, to avoid recreating
  the cached data each time.
```

<a id="sym-265188"></a>

## UE::MeshPartition::UInstancedProjectionModifier::ClearInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 81 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::ClearInstances()
```

[Разбор связанной реализации](symbols-0264.md#sym-263141)

<a id="sym-265189"></a>

## UE::MeshPartition::UInstancedProjectionModifier::NumInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 82 · function

```
int32 UE::MeshPartition::UInstancedProjectionModifier::NumInstances() const
```

Возвращает результат Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Instances.Num()
```

<a id="sym-265190"></a>

## UE::MeshPartition::UInstancedProjectionModifier::GetInstanceAtIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 83 · prototype

```
UE_API const MeshPartition::FInstancedProjectionModifierInstance * UE::MeshPartition::UInstancedProjectionModifier::GetInstanceAtIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263142)

<a id="sym-265191"></a>

## UE::MeshPartition::UInstancedProjectionModifier::CreateCachedData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 86 · prototype

```
UE_API bool UE::MeshPartition::UInstancedProjectionModifier::CreateCachedData(const UDynamicMesh * MeshKey,bool bUpdateIfExisting)
```

[Разбор связанной реализации](symbols-0264.md#sym-263143)

<a id="sym-265192"></a>

## UE::MeshPartition::UInstancedProjectionModifier::GetOrCreateMeshCopy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 87 · prototype

```
UE_API UDynamicMesh * UE::MeshPartition::UInstancedProjectionModifier::GetOrCreateMeshCopy(const UDynamicMesh * MeshKey)
```

[Разбор связанной реализации](symbols-0264.md#sym-263145)

<a id="sym-265193"></a>

## UE::MeshPartition::UInstancedProjectionModifier::OnCurveChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 89 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::OnCurveChanged(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263136)

<a id="sym-265194"></a>

## UE::MeshPartition::UInstancedProjectionModifier::AttachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::AttachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263132)

<a id="sym-265195"></a>

## UE::MeshPartition::UInstancedProjectionModifier::DetachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedProjectionModifier.h, строка 91 · prototype

```
UE_API void UE::MeshPartition::UInstancedProjectionModifier::DetachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263134)

<a id="sym-265196"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::UInstancedTexturePatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 20 · prototype

```
UE_API UE::MeshPartition::UInstancedTexturePatchModifier::UInstancedTexturePatchModifier()
```

[Разбор связанной реализации](symbols-0263.md#sym-262444)

<a id="sym-265197"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 23 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::SetDisabledByCode(bool bDisabledByCode)
```

[Разбор связанной реализации](symbols-0263.md#sym-262445)

Комментарий исходника

```
ICodeReusableModifier
```

<a id="sym-265198"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 24 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::ResetForReuse()
```

[Разбор связанной реализации](symbols-0263.md#sym-262446)

<a id="sym-265199"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 25 · prototype

```
UE_API bool UE::MeshPartition::UInstancedTexturePatchModifier::IsUsed() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262447)

<a id="sym-265200"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 28 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UInstancedTexturePatchModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262448)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265201"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 29 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UInstancedTexturePatchModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262449)

<a id="sym-265202"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 30 · prototype

```
UE_API FGuid UE::MeshPartition::UInstancedTexturePatchModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262452)

<a id="sym-265203"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 31 · prototype

```
UE_API bool UE::MeshPartition::UInstancedTexturePatchModifier::IsTemporarilyDisabledInEditor() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262453)

<a id="sym-265204"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 32 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262454)

<a id="sym-265205"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::AddInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 35 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::AddInstances(const TArray<FVector> & InNewInstances)
```

[Разбор связанной реализации](symbols-0263.md#sym-262455)

<a id="sym-265206"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::ClearInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 36 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::ClearInstances()
```

[Разбор связанной реализации](symbols-0263.md#sym-262456)

<a id="sym-265207"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::NumInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 37 · function

```
int32 UE::MeshPartition::UInstancedTexturePatchModifier::NumInstances() const
```

Возвращает результат Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Instances.Num()
```

<a id="sym-265208"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::GetInstanceWorldspaceTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 40 · prototype

```
UE_API FTransform UE::MeshPartition::UInstancedTexturePatchModifier::GetInstanceWorldspaceTransform(int InInstanceID) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262457)

<a id="sym-265209"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::GetInstanceWorldspaceBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 42 · prototype

```
UE_API FBox UE::MeshPartition::UInstancedTexturePatchModifier::GetInstanceWorldspaceBounds(int InInstanceID) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262458)

Комментарий исходника

```
@return Bounds of instance in worldspace
```

<a id="sym-265210"></a>

## UE::MeshPartition::UInstancedTexturePatchModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionInstancedTexturePatchModifier.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::UInstancedTexturePatchModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262459)

<a id="sym-265211"></a>

## UE::MeshPartition::ULatticeModifier::ULatticeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 23 · prototype

```
UE::MeshPartition::ULatticeModifier::ULatticeModifier()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265212"></a>

## UE::MeshPartition::ULatticeModifier::~ULatticeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 24 · prototype

```
UE::MeshPartition::ULatticeModifier::~ULatticeModifier()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265213"></a>

## UE::MeshPartition::ULatticeModifier::StoreLatticePoints

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 29 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::StoreLatticePoints(const TArray<FVector3d> & LatticePoints)
```

[Разбор связанной реализации](symbols-0264.md#sym-263172)

Комментарий исходника

```
ILatticeStateStorage
```

<a id="sym-265214"></a>

## UE::MeshPartition::ULatticeModifier::ReadLatticePoints

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 30 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::ReadLatticePoints(TArray<FVector3d> & LatticePoints) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263173)

<a id="sym-265215"></a>

## UE::MeshPartition::ULatticeModifier::StoreInterpolationType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::StoreInterpolationType(ELatticeInterpolationType Type)
```

[Разбор связанной реализации](symbols-0264.md#sym-263174)

<a id="sym-265216"></a>

## UE::MeshPartition::ULatticeModifier::ReadInterpolationType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 32 · prototype

```
UE_API ELatticeInterpolationType UE::MeshPartition::ULatticeModifier::ReadInterpolationType() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263175)

<a id="sym-265217"></a>

## UE::MeshPartition::ULatticeModifier::GetInitialBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 33 · prototype

```
UE_API Geometry::FAxisAlignedBox3d UE::MeshPartition::ULatticeModifier::GetInitialBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263176)

<a id="sym-265218"></a>

## UE::MeshPartition::ULatticeModifier::GetTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 34 · prototype

```
UE_API Geometry::FTransformSRT3d UE::MeshPartition::ULatticeModifier::GetTransform() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263177)

<a id="sym-265219"></a>

## UE::MeshPartition::ULatticeModifier::GetResolution

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 35 · prototype

```
UE_API Geometry::FVector3i UE::MeshPartition::ULatticeModifier::GetResolution() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263180)

<a id="sym-265220"></a>

## UE::MeshPartition::ULatticeModifier::InteractiveToolStarted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 36 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::InteractiveToolStarted()
```

[Разбор связанной реализации](symbols-0264.md#sym-263181)

<a id="sym-265221"></a>

## UE::MeshPartition::ULatticeModifier::InteractiveToolShutDown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 37 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::InteractiveToolShutDown()
```

[Разбор связанной реализации](symbols-0264.md#sym-263182)

<a id="sym-265222"></a>

## UE::MeshPartition::ULatticeModifier::PostInitProperties

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 41 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::PostInitProperties()
```

[Разбор связанной реализации](symbols-0264.md#sym-263163)

<a id="sym-265223"></a>

## UE::MeshPartition::ULatticeModifier::BeginDestroy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 42 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::BeginDestroy()
```

[Разбор связанной реализации](symbols-0264.md#sym-263164)

<a id="sym-265224"></a>

## UE::MeshPartition::ULatticeModifier::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 43 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263165)

<a id="sym-265225"></a>

## UE::MeshPartition::ULatticeModifier::PostEditChangeChainProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263166)

<a id="sym-265226"></a>

## UE::MeshPartition::ULatticeModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 48 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::ULatticeModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263167)

Комментарий исходника

```
UMegaMeshEditorActorComponent Implementation
```

<a id="sym-265227"></a>

## UE::MeshPartition::ULatticeModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 49 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::ULatticeModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263168)

<a id="sym-265228"></a>

## UE::MeshPartition::ULatticeModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 50 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263170)

<a id="sym-265229"></a>

## UE::MeshPartition::ULatticeModifier::PrepareForEdit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 53 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::PrepareForEdit(FDynamicMesh3 & EditMesh) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263171)

Комментарий исходника

```
MeshPartition::UEditableModifierBase
```

<a id="sym-265230"></a>

## UE::MeshPartition::ULatticeModifier::InitializeControlPoints

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 55 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::InitializeControlPoints()
```

[Разбор связанной реализации](symbols-0264.md#sym-263183)

<a id="sym-265231"></a>

## UE::MeshPartition::ULatticeModifier::ComputeLocalBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 57 · prototype

```
UE_API FBox UE::MeshPartition::ULatticeModifier::ComputeLocalBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263169)

<a id="sym-265232"></a>

## UE::MeshPartition::ULatticeModifier::ClearLattice

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::ClearLattice()
```

[Разбор связанной реализации](symbols-0264.md#sym-263178)

Комментарий исходника

```
Delete all lattice changes and reset to initial configuration
```

<a id="sym-265233"></a>

## UE::MeshPartition::ULatticeModifier::StartLatticeTool

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLatticeModifier.h, строка 94 · prototype

```
UE_API void UE::MeshPartition::ULatticeModifier::StartLatticeTool()
```

[Разбор связанной реализации](symbols-0264.md#sym-263179)

Комментарий исходника

```
Start the interactice lattice deformer tool. NOTE: Modeling Mode must be active for this to do anything
```

<a id="sym-265234"></a>

## UE::MeshPartition::ULevelInstanceAdapter::ULevelInstanceAdapter

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 25 · prototype

```
UE::MeshPartition::ULevelInstanceAdapter::ULevelInstanceAdapter()
```

[Разбор связанной реализации](symbols-0264.md#sym-263184)

<a id="sym-265235"></a>

## UE::MeshPartition::ULevelInstanceAdapter::~ULevelInstanceAdapter

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 26 · prototype

```
UE::MeshPartition::ULevelInstanceAdapter::~ULevelInstanceAdapter()
```

[Разбор связанной реализации](symbols-0264.md#sym-263185)

<a id="sym-265236"></a>

## UE::MeshPartition::ULevelInstanceAdapter::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 29 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263201)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-265237"></a>

## UE::MeshPartition::ULevelInstanceAdapter::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 30 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263202)

<a id="sym-265238"></a>

## UE::MeshPartition::ULevelInstanceAdapter::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 34 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::OnRegister()
```

[Разбор связанной реализации](symbols-0264.md#sym-263199)

Комментарий исходника

```
UActorComponent Implementation
```

<a id="sym-265239"></a>

## UE::MeshPartition::ULevelInstanceAdapter::OnComponentDestroyed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 35 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0264.md#sym-263200)

<a id="sym-265240"></a>

## UE::MeshPartition::ULevelInstanceAdapter::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 39 · prototype

```
TArray<FBox> UE::MeshPartition::ULevelInstanceAdapter::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263186)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265241"></a>

## UE::MeshPartition::ULevelInstanceAdapter::GetInteractiveProxies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 40 · prototype

```
TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::ULevelInstanceAdapter::GetInteractiveProxies()
```

[Разбор связанной реализации](symbols-0264.md#sym-263188)

<a id="sym-265242"></a>

## UE::MeshPartition::ULevelInstanceAdapter::OnChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 41 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::OnChanged(TConstArrayView<const FBox> InBoundingBoxes,EChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263189)

<a id="sym-265243"></a>

## UE::MeshPartition::ULevelInstanceAdapter::FixupModifiersInLevelInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 44 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::FixupModifiersInLevelInstance()
```

[Разбор связанной реализации](symbols-0264.md#sym-263196)

<a id="sym-265244"></a>

## UE::MeshPartition::ULevelInstanceAdapter::FixupModifierInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 45 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::FixupModifierInstance(MeshPartition::UModifierComponent * InModifier)
```

[Разбор связанной реализации](symbols-0264.md#sym-263198)

<a id="sym-265245"></a>

## UE::MeshPartition::ULevelInstanceAdapter::OnLevelAdded

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 52 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0264.md#sym-263194)

Комментарий исходника

```
Called by the engine when a new level is added to the world.
The adapter will check if this new level is owned by the level instance and uses this to know
when the level instance is ready and streamed in.
```

<a id="sym-265246"></a>

## UE::MeshPartition::ULevelInstanceAdapter::OnLoadedActorAddedToLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 59 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::OnLoadedActorAddedToLevel(AActor & InActor)
```

[Разбор связанной реализации](symbols-0264.md#sym-263195)

Комментарий исходника

```
In the case of a LevelInstance with streaming enabled, it is not sufficient to depend on LevelAdded.
Each actor is loaded into the level instance independently through a sub-worldpartition so the only
reliable way to fixup modifiers in those actors is individually as they stream in.
```

<a id="sym-265247"></a>

## UE::MeshPartition::ULevelInstanceAdapter::GetOwningLevelInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 62 · prototype

```
ILevelInstanceInterface * UE::MeshPartition::ULevelInstanceAdapter::GetOwningLevelInstance() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263191)

Комментарий исходника

```
Returns the owning level instance actor, or null if this component was incorrectly attached to a non-levelinstance.
```

<a id="sym-265248"></a>

## UE::MeshPartition::ULevelInstanceAdapter::ForEachModifierInLevelInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionLevelInstanceAdapter.h, строка 64 · prototype

```
void UE::MeshPartition::ULevelInstanceAdapter::ForEachModifierInLevelInstance(TFunctionRef<void (MeshPartition::UModifierComponent *)> InOp) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263192)

<a id="sym-265249"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::__anonc30e18f80102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 32 · function

```
UE::MeshPartition::FAsyncMeshInstanceData::__anonc30e18f80102(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — []
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMeshInstanceData::BuildAABBTree)
34 Возвращает Geometry::FDynamicMeshAABBTree3(&InMesh)
```

<a id="sym-265250"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::__anonc30e18f80202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 37 · function

```
UE::MeshPartition::FAsyncMeshInstanceData::__anonc30e18f80202(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — []
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMeshInstanceData::ComputeMeshHash)
40 Объявляет — MeshPartition::Utils::FHashArchive HashArchive;
41 Обновляет HashArchive операцией += с InMesh
42 Возвращает HashArchive.GetGuidFromHash()
```

<a id="sym-265251"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::FAsyncMeshInstanceData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 29 · function

```
UE::MeshPartition::FAsyncMeshInstanceData::FAsyncMeshInstanceData(FDynamicMesh3 InMesh)
```

AST · строки 29–45

```
30 Инициализирует — : Mesh(MakeShared<FDynamicMesh3>(MoveTemp(InMesh))) , AABBTree(Mesh, [](const FDynamicMesh3& InMesh) { TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMeshInstanceData::BuildAABBTree); return Geometry::FDynamicMeshAABBTree3(&InMesh); }) , MeshHash(Mesh, [](const FDynamicMesh3& InMesh) { TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncMeshInstanceData::ComputeMeshHash); MeshPartition::Utils::FHashArchive HashArchive; HashArchive += InMesh; return HashArchive.GetGuidFromHash(); })
44 Пустое тело функции.
```

<a id="sym-265252"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::GetBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 47 · function

```
UE::Geometry::FAxisAlignedBox3d UE::MeshPartition::FAsyncMeshInstanceData::GetBounds() const
```

AST · строки 47–54

```
49 Если (AABBTree.IsCompleted())
51   Возвращает AABBTree.GetResult().GetBoundingBox()
53 Возвращает Mesh->GetBounds(/* bParallel = */ true)
```

<a id="sym-265253"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::GetAsyncInitTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 56 · function

```
UE::Tasks::FTask UE::MeshPartition::FAsyncMeshInstanceData::GetAsyncInitTask() const
```

Возвращает результат AABBTree.GetAsyncInitTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает AABBTree.GetAsyncInitTask()
```

<a id="sym-265254"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::GetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 61 · function

```
const FDynamicMesh3 & UE::MeshPartition::FAsyncMeshInstanceData::GetMesh() const
```

Границы Ctags · строки 61–64

```
63 Возвращает *Mesh
```

<a id="sym-265255"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::GetAABBTree

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 66 · function

```
const UE::Geometry::FDynamicMeshAABBTree3 & UE::MeshPartition::FAsyncMeshInstanceData::GetAABBTree() const
```

Возвращает результат AABBTree.GetResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–69

```
68 Возвращает AABBTree.GetResult()
```

<a id="sym-265256"></a>

## UE::MeshPartition::FAsyncMeshInstanceData::GetHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 71 · function

```
const FGuid & UE::MeshPartition::FAsyncMeshInstanceData::GetHash() const
```

Возвращает результат MeshHash.GetResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–74

```
73 Возвращает MeshHash.GetResult()
```

<a id="sym-265257"></a>

## UE::MeshPartition::UMeshBasedModifierBase::UMeshBasedModifierBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 113 · prototype

```
UE::MeshPartition::UMeshBasedModifierBase::UMeshBasedModifierBase()
```

[Разбор связанной реализации](symbols-0264.md#sym-263203)

<a id="sym-265258"></a>

## UE::MeshPartition::UMeshBasedModifierBase::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 116 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263205)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265259"></a>

## UE::MeshPartition::UMeshBasedModifierBase::GetAsyncPrepareResourcesTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 117 · function

```
UE_API UE::Tasks::FTask UE::MeshPartition::UMeshBasedModifierBase::GetAsyncPrepareResourcesTask() const
```

Возвращает результат MeshInstance->GetAsyncInitTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–117

```
117 Возвращает MeshInstance->GetAsyncInitTask()
```

<a id="sym-265260"></a>

## UE::MeshPartition::UMeshBasedModifierBase::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 120 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263204)

Комментарий исходника

```
UObject
```

<a id="sym-265261"></a>

## UE::MeshPartition::UMeshBasedModifierBase::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 121 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263206)

<a id="sym-265262"></a>

## UE::MeshPartition::UMeshBasedModifierBase::PostEditUndo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 122 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0264.md#sym-263207)

<a id="sym-265263"></a>

## UE::MeshPartition::UMeshBasedModifierBase::SetMeshComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 124 · prototype

```
UE_API bool UE::MeshPartition::UMeshBasedModifierBase::SetMeshComponent(UDynamicMeshComponent * DynamicMeshComponent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263215)

<a id="sym-265264"></a>

## UE::MeshPartition::UMeshBasedModifierBase::SetMeshSourceMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 126 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::SetMeshSourceMode(const MeshPartition::EModifierMeshSourceMode InModifierMeshSourceMode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263216)

<a id="sym-265265"></a>

## UE::MeshPartition::UMeshBasedModifierBase::GetMeshSourceMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 127 · prototype

```
UE_API MeshPartition::EModifierMeshSourceMode UE::MeshPartition::UMeshBasedModifierBase::GetMeshSourceMode() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263217)

<a id="sym-265266"></a>

## UE::MeshPartition::UMeshBasedModifierBase::SetStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 129 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::SetStaticMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263218)

<a id="sym-265267"></a>

## UE::MeshPartition::UMeshBasedModifierBase::GetStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 130 · prototype

```
UE_API UStaticMesh * UE::MeshPartition::UMeshBasedModifierBase::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263219)

<a id="sym-265268"></a>

## UE::MeshPartition::UMeshBasedModifierBase::CopyDynamicMeshComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 134 · prototype

```
UE_API bool UE::MeshPartition::UMeshBasedModifierBase::CopyDynamicMeshComponent(const UDynamicMeshComponent * MeshComponent,bool bWantAttributes,FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263208)

<a id="sym-265269"></a>

## UE::MeshPartition::UMeshBasedModifierBase::CopyStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 136 · prototype

```
UE_API bool UE::MeshPartition::UMeshBasedModifierBase::CopyStaticMesh(const UStaticMesh * StaticMesh,EMeshLODIdentifier DesiredLOD,bool bWantAttributes,FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263210)

<a id="sym-265270"></a>

## UE::MeshPartition::UMeshBasedModifierBase::BP_SetStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 147 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::BP_SetStaticMesh(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0264.md#sym-263211)

<a id="sym-265271"></a>

## UE::MeshPartition::UMeshBasedModifierBase::OnDynamicMeshChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 167 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::OnDynamicMeshChanged(UDynamicMeshComponent *)
```

[Разбор связанной реализации](symbols-0264.md#sym-263212)

<a id="sym-265272"></a>

## UE::MeshPartition::UMeshBasedModifierBase::GetDesiredLOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 169 · prototype

```
UE_API EMeshLODIdentifier UE::MeshPartition::UMeshBasedModifierBase::GetDesiredLOD() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263213)

<a id="sym-265273"></a>

## UE::MeshPartition::UMeshBasedModifierBase::UpdateMeshInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 173 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::UpdateMeshInstance()
```

[Разбор связанной реализации](symbols-0264.md#sym-263214)

<a id="sym-265274"></a>

## UE::MeshPartition::UMeshBasedModifierBase::ProcessMeshInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 178 · function

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::ProcessMeshInstance(FDynamicMesh3 & InstanceDataOut)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-265275"></a>

## UE::MeshPartition::UMeshBasedModifierBase::PostUpdateMeshInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 181 · function

```
void UE::MeshPartition::UMeshBasedModifierBase::PostUpdateMeshInstance(const FDynamicMesh3 &)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-265276"></a>

## UE::MeshPartition::UMeshBasedModifierBase::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshBasedModifierBase.h, строка 183 · prototype

```
UE_API void UE::MeshPartition::UMeshBasedModifierBase::GatherDependencies(MeshPartition::IDependencyInterface & DependencyContext) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263220)

<a id="sym-265277"></a>

## UE::MeshPartition::UMeshProjectModifier::UMeshProjectModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 25 · prototype

```
UE_API UE::MeshPartition::UMeshProjectModifier::UMeshProjectModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263226)

<a id="sym-265278"></a>

## UE::MeshPartition::UMeshProjectModifier::UpdateFromMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::UpdateFromMesh()
```

[Разбор связанной реализации](symbols-0264.md#sym-263227)

Комментарий исходника

```
Updates internal mesh data from given detail panel inputs
```

<a id="sym-265279"></a>

## UE::MeshPartition::UMeshProjectModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 34 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263238)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265280"></a>

## UE::MeshPartition::UMeshProjectModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 35 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263239)

<a id="sym-265281"></a>

## UE::MeshPartition::UMeshProjectModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 36 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UMeshProjectModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263228)

<a id="sym-265282"></a>

## UE::MeshPartition::UMeshProjectModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 37 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UMeshProjectModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263229)

<a id="sym-265283"></a>

## UE::MeshPartition::UMeshProjectModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 38 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263236)

<a id="sym-265284"></a>

## UE::MeshPartition::UMeshProjectModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 39 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263247)

<a id="sym-265285"></a>

## UE::MeshPartition::UMeshProjectModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 40 · prototype

```
UE_API FGuid UE::MeshPartition::UMeshProjectModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263248)

<a id="sym-265286"></a>

## UE::MeshPartition::UMeshProjectModifier::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263240)

<a id="sym-265287"></a>

## UE::MeshPartition::UMeshProjectModifier::PostEditChangeChainProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 45 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263241)

<a id="sym-265288"></a>

## UE::MeshPartition::UMeshProjectModifier::FFalloffParams::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 49 · prototype

```
void UE::MeshPartition::UMeshProjectModifier::FFalloffParams::Initialize(const MeshPartition::FProjectModifierFalloffSettings & Settings)
```

[Разбор связанной реализации](symbols-0264.md#sym-263249)

<a id="sym-265289"></a>

## UE::MeshPartition::UMeshProjectModifier::FWeightEntryParams::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 59 · prototype

```
void UE::MeshPartition::UMeshProjectModifier::FWeightEntryParams::Initialize(const FProjectModifierWeightEntry & Entry)
```

[Разбор связанной реализации](symbols-0264.md#sym-263250)

<a id="sym-265290"></a>

## UE::MeshPartition::UMeshProjectModifier::FProjectOntoMeshOptionalParams::FProjectOntoMeshOptionalParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 76 · function

```
UE::MeshPartition::UMeshProjectModifier::FProjectOntoMeshOptionalParams::FProjectOntoMeshOptionalParams()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-265291"></a>

## UE::MeshPartition::UMeshProjectModifier::ProjectOntoMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 85 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::ProjectOntoMesh(MeshPartition::FMeshView & MeshView,const FTransform3d & MegameshTransform,const FDynamicMesh3 & ProjectionMesh,const FTransform & ProjectionMeshToWorld,const Geometry::FDynamicMeshAABBTree3 & ProjectionMeshSpatial,const FTransform & ProjectionTransform,const Geometry::FAxisAlignedBox3d & ProjectionSpaceBounds,const FProjectOntoMeshOptionalParams & OptionalParams=FProjectOntoMeshOptionalParams ())
```

[Разбор связанной реализации](symbols-0264.md#sym-263232)

<a id="sym-265292"></a>

## UE::MeshPartition::UMeshProjectModifier::GetProjectionTransformAndBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::GetProjectionTransformAndBounds(FTransform & ProjectionTransformOut,Geometry::FAxisAlignedBox3d & ProjectionSpaceBoundsOut) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263237)

<a id="sym-265293"></a>

## UE::MeshPartition::UMeshProjectModifier::OnCurveChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 96 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::OnCurveChanged(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263242)

<a id="sym-265294"></a>

## UE::MeshPartition::UMeshProjectModifier::AttachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 97 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::AttachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263243)

<a id="sym-265295"></a>

## UE::MeshPartition::UMeshProjectModifier::DetachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProjectModifier.h, строка 98 · prototype

```
UE_API void UE::MeshPartition::UMeshProjectModifier::DetachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263245)

<a id="sym-265296"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-265297"></a>

## UE::MeshPartition::UMeshProviderModifier::UMeshProviderModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 33 · prototype

```
UE_API UE::MeshPartition::UMeshProviderModifier::UMeshProviderModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263254)

<a id="sym-265298"></a>

## UE::MeshPartition::UMeshProviderModifier::GetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 38 · prototype

```
UE_API const FDynamicMesh3 * UE::MeshPartition::UMeshProviderModifier::GetMesh() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263261)

Комментарий исходника

```
Gets the internal mesh.
```

<a id="sym-265299"></a>

## UE::MeshPartition::UMeshProviderModifier::SetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::SetMesh(FDynamicMesh3 && InDynamicMesh,bool bEmitChange=false)
```

[Разбор связанной реализации](symbols-0264.md#sym-263264)

Комментарий исходника

```
Sets the internal mesh.
@param bEmitChange If true, an undo/redo transaction is issued for the operation.
```

<a id="sym-265300"></a>

## UE::MeshPartition::UMeshProviderModifier::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 49 · prototype

```
UE::MeshPartition::UMeshProviderModifier::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreviewSectionReassignment,UMeshProviderModifier *,MeshPartition::APreviewSection * Section)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewSectionReassignment,UMeshProviderModifier *,MeshPartition::APreviewSection * Section). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-265301"></a>

## UE::MeshPartition::UMeshProviderModifier::OnPreviewSectionReassignment

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 50 · function

```
FOnPreviewSectionReassignment & UE::MeshPartition::UMeshProviderModifier::OnPreviewSectionReassignment()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnPreviewSectionReassignmentDelegate
```

<a id="sym-265302"></a>

## UE::MeshPartition::UMeshProviderModifier::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 53 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::OnRegister()
```

[Разбор связанной реализации](symbols-0264.md#sym-263255)

Комментарий исходника

```
UActorComponent Implementation
```

<a id="sym-265303"></a>

## UE::MeshPartition::UMeshProviderModifier::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 57 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0264.md#sym-263256)

Комментарий исходника

```
UObject, needed to fixup missing RF_Transactional flags
```

<a id="sym-265304"></a>

## UE::MeshPartition::UMeshProviderModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 60 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263257)

Комментарий исходника

```
MeshPartition::UModifierComponent Implementation
```

<a id="sym-265305"></a>

## UE::MeshPartition::UMeshProviderModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 61 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263258)

<a id="sym-265306"></a>

## UE::MeshPartition::UMeshProviderModifier::SetPreviewSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 62 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::SetPreviewSection(MeshPartition::APreviewSection * InPreviewSection)
```

[Разбор связанной реализации](symbols-0264.md#sym-263259)

<a id="sym-265307"></a>

## UE::MeshPartition::UMeshProviderModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 63 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UMeshProviderModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263260)

<a id="sym-265308"></a>

## UE::MeshPartition::UMeshProviderModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 64 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UMeshProviderModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263262)

<a id="sym-265309"></a>

## UE::MeshPartition::UMeshProviderModifier::GetComplexity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 65 · prototype

```
UE_API double UE::MeshPartition::UMeshProviderModifier::GetComplexity() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263266)

<a id="sym-265310"></a>

## UE::MeshPartition::UMeshProviderModifier::SetIsTemporarilyHiddenInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 66 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::SetIsTemporarilyHiddenInEditor(const bool bInIsHidden)
```

[Разбор связанной реализации](symbols-0264.md#sym-263267)

<a id="sym-265311"></a>

## UE::MeshPartition::UMeshProviderModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 67 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263270)

<a id="sym-265312"></a>

## UE::MeshPartition::UMeshProviderModifier::IsBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 68 · function

```
bool UE::MeshPartition::UMeshProviderModifier::IsBase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-265313"></a>

## UE::MeshPartition::UMeshProviderModifier::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 72 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::SetMaterial(int32 InElementIndex,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0264.md#sym-263268)

Комментарий исходника

```
Used to forward SetMaterial to the internal dynamic mesh.
```

<a id="sym-265314"></a>

## UE::MeshPartition::UMeshProviderModifier::OnDynamicMeshChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 76 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::OnDynamicMeshChanged()
```

[Разбор связанной реализации](symbols-0264.md#sym-263269)

Комментарий исходника

```
Called when the internal dynamic mesh changed. Will call MeshPartition::UModifierComponent::OnChanged.
```

<a id="sym-265315"></a>

## UE::MeshPartition::UMeshProviderModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionMeshProvider.h, строка 77 · prototype

```
UE_API void UE::MeshPartition::UMeshProviderModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263271)

<a id="sym-265316"></a>

## UE::MeshPartition::UNoiseModifier::UNoiseModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 71 · prototype

```
UE_API UE::MeshPartition::UNoiseModifier::UNoiseModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263283)

<a id="sym-265317"></a>

## UE::MeshPartition::UNoiseModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 74 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UNoiseModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263285)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265318"></a>

## UE::MeshPartition::UNoiseModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 75 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UNoiseModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263286)

<a id="sym-265319"></a>

## UE::MeshPartition::UNoiseModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 77 · prototype

```
UE_API void UE::MeshPartition::UNoiseModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263287)

<a id="sym-265320"></a>

## UE::MeshPartition::UNoiseModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 78 · prototype

```
UE_API FGuid UE::MeshPartition::UNoiseModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263288)

<a id="sym-265321"></a>

## UE::MeshPartition::UNoiseModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 81 · prototype

```
UE_API void UE::MeshPartition::UNoiseModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263284)

Комментарий исходника

```
UObject
```

<a id="sym-265322"></a>

## UE::MeshPartition::UNoiseModifier::GetLocalCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionNoiseModifier.h, строка 84 · function

```
Geometry::FAxisAlignedBox3d UE::MeshPartition::UNoiseModifier::GetLocalCoverage() const
```

Возвращает результат Geometry::FAxisAlignedBox3d с аргументами -UnscaledCoverage / 2., UnscaledCoverage / 2.. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Geometry::FAxisAlignedBox3d(-UnscaledCoverage / 2., UnscaledCoverage / 2.)
```

<a id="sym-265323"></a>

## UE::MeshPartition::UPatchModifier::UPatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 32 · prototype

```
UE_API UE::MeshPartition::UPatchModifier::UPatchModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263294)

<a id="sym-265324"></a>

## UE::MeshPartition::UPatchModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 35 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UPatchModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263296)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265325"></a>

## UE::MeshPartition::UPatchModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 36 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UPatchModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263302)

<a id="sym-265326"></a>

## UE::MeshPartition::UPatchModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 37 · prototype

```
UE_API FGuid UE::MeshPartition::UPatchModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263303)

<a id="sym-265327"></a>

## UE::MeshPartition::UPatchModifier::SetRadius

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 41 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0264.md#sym-263297)

<a id="sym-265328"></a>

## UE::MeshPartition::UPatchModifier::SetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 42 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::SetFalloff(float InFalloff)
```

[Разбор связанной реализации](symbols-0264.md#sym-263298)

<a id="sym-265329"></a>

## UE::MeshPartition::UPatchModifier::SetMaxZDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 43 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::SetMaxZDistance(float InMaxZDistance)
```

[Разбор связанной реализации](symbols-0264.md#sym-263299)

<a id="sym-265330"></a>

## UE::MeshPartition::UPatchModifier::SetWriteToWeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::SetWriteToWeightChannel(bool bInWriteToWeightChannel)
```

[Разбор связанной реализации](symbols-0264.md#sym-263300)

<a id="sym-265331"></a>

## UE::MeshPartition::UPatchModifier::SetWeightChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 45 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::SetWeightChannelName(FName InWeightChannelName)
```

[Разбор связанной реализации](symbols-0264.md#sym-263301)

<a id="sym-265332"></a>

## UE::MeshPartition::UPatchModifier::GetRadius

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 47 · function

```
float UE::MeshPartition::UPatchModifier::GetRadius() const
```

AST · строки 47–47

```
47 Возвращает Radius
```

<a id="sym-265333"></a>

## UE::MeshPartition::UPatchModifier::GetFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 48 · function

```
float UE::MeshPartition::UPatchModifier::GetFalloff() const
```

AST · строки 48–48

```
48 Возвращает Falloff
```

<a id="sym-265334"></a>

## UE::MeshPartition::UPatchModifier::GetMaxZDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 49 · function

```
float UE::MeshPartition::UPatchModifier::GetMaxZDistance() const
```

AST · строки 49–49

```
49 Возвращает MaxZDistance
```

<a id="sym-265335"></a>

## UE::MeshPartition::UPatchModifier::ShouldWriteToWeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 50 · function

```
bool UE::MeshPartition::UPatchModifier::ShouldWriteToWeightChannel() const
```

AST · строки 50–50

```
50 Возвращает bWriteToWeightChannel
```

<a id="sym-265336"></a>

## UE::MeshPartition::UPatchModifier::GetWeightChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 51 · function

```
FName UE::MeshPartition::UPatchModifier::GetWeightChannelName() const
```

Возвращает результат WeightChannelName.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает WeightChannelName.GetName()
```

<a id="sym-265337"></a>

## UE::MeshPartition::UPatchModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 54 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263295)

Комментарий исходника

```
UObject
```

<a id="sym-265338"></a>

## UE::MeshPartition::UPatchModifier::FSettings::FSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 60 · function

```
UE::MeshPartition::UPatchModifier::FSettings::FSettings()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-265339"></a>

## UE::MeshPartition::UPatchModifier::FSettings::FSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 61 · function

```
UE::MeshPartition::UPatchModifier::FSettings::FSettings(const UPatchModifier & Patch)
```

AST · строки 61–67

```
62 Инициализирует — : Radius(Patch.Radius) , Falloff(Patch.Falloff) , MaxZDistance(Patch.MaxZDistance) , bWriteToWeightChannel(Patch.bWriteToWeightChannel) , WeightChannelName(Patch.WeightChannelName.GetName())
67 Пустое тело функции.
```

<a id="sym-265340"></a>

## UE::MeshPartition::UPatchModifier::ApplyDeformation

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 75 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::ApplyDeformation(const FSettings & Settings,MeshPartition::FMeshView & InMeshView,const FVector & Location)
```

[Разбор связанной реализации](symbols-0264.md#sym-263304)

<a id="sym-265341"></a>

## UE::MeshPartition::UPatchModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionPatchModifier.h, строка 78 · prototype

```
UE_API void UE::MeshPartition::UPatchModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263305)

<a id="sym-265342"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::UProjectMeshLayersModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 94 · prototype

```
UE_API UE::MeshPartition::UProjectMeshLayersModifier::UProjectMeshLayersModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263319)

<a id="sym-265343"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 97 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::SetDisabledByCode(bool bDisabledIn)
```

[Разбор связанной реализации](symbols-0264.md#sym-263377)

Комментарий исходника

```
ICodeReusableModifier
```

<a id="sym-265344"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 98 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::ResetForReuse()
```

[Разбор связанной реализации](symbols-0264.md#sym-263378)

<a id="sym-265345"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 99 · prototype

```
UE_API bool UE::MeshPartition::UProjectMeshLayersModifier::IsUsed() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263379)

<a id="sym-265346"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 102 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UProjectMeshLayersModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263349)

Комментарий исходника

```
MeshPartition::UModifierComponent implementation
```

<a id="sym-265347"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 103 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UProjectMeshLayersModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263357)

<a id="sym-265348"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 104 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263370)

<a id="sym-265349"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 105 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263369)

<a id="sym-265350"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 106 · prototype

```
UE_API FGuid UE::MeshPartition::UProjectMeshLayersModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263374)

<a id="sym-265351"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 107 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263358)

<a id="sym-265352"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 108 · prototype

```
UE_API bool UE::MeshPartition::UProjectMeshLayersModifier::IsTemporarilyDisabledInEditor() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263375)

<a id="sym-265353"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetAsyncPrepareResourcesTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 109 · prototype

```
UE_API UE::Tasks::FTask UE::MeshPartition::UProjectMeshLayersModifier::GetAsyncPrepareResourcesTask() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263376)

<a id="sym-265354"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 112 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263320)

Комментарий исходника

```
UObject
```

<a id="sym-265355"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 113 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0264.md#sym-263321)

<a id="sym-265356"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::PostEditImport

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 114 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::PostEditImport()
```

[Разбор связанной реализации](symbols-0264.md#sym-263322)

<a id="sym-265357"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ApplyEditWithMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 117 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::ApplyEditWithMesh(const FDynamicMesh3 & UpdatedMesh)
```

Комментарий исходника

```
MeshPartition::UEditableModifierBase implementation
```

<a id="sym-265358"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::PrepareForEdit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 118 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::PrepareForEdit(FDynamicMesh3 & EditMesh) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263339)

<a id="sym-265359"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetBoundsForEdit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 119 · prototype

```
UE_API TArray<Geometry::FOrientedBox3d> UE::MeshPartition::UProjectMeshLayersModifier::GetBoundsForEdit() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263348)

<a id="sym-265360"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::HasSculptLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 122 · function

```
bool UE::MeshPartition::UProjectMeshLayersModifier::HasSculptLayers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-265361"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::NumLockedBaseSculptLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 126 · function

```
int32 UE::MeshPartition::UProjectMeshLayersModifier::NumLockedBaseSculptLayers() const
```

AST · строки 126–129

```
128 Возвращает 1
```

<a id="sym-265362"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetSculptLayerMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 132 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::SetSculptLayerMesh(const FDynamicMesh3 & Mesh,bool bTransact)
```

Комментарий исходника

```
Call to directly set the sculpt layer mesh. Cached/dependent data will be automatically updated as well.
```

<a id="sym-265363"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetChannelEntries

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 134 · function

```
TArray<FSculptLayerModifierWeightAttributeEntry> UE::MeshPartition::UProjectMeshLayersModifier::GetChannelEntries() const
```

AST · строки 134–134

```
134 Возвращает AttributeWeightChannels
```

<a id="sym-265364"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetChannelEntries

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 137 · function

```
void UE::MeshPartition::UProjectMeshLayersModifier::SetChannelEntries(const TArray<FSculptLayerModifierWeightAttributeEntry> & EntriesIn)
```

Выполняет присваивание AttributeWeightChannels из EntriesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в AttributeWeightChannels значение EntriesIn
```

<a id="sym-265365"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetClosestPointProjection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 140 · function

```
void UE::MeshPartition::UProjectMeshLayersModifier::SetClosestPointProjection(double MaxDistance)
```

AST · строки 140–144

```
142 Записывает в ProjectMethod значение ESculptLayerProjectMethod::ClosestPoints
143 Записывает в MaxClosestPointDistance значение MaxDistance
```

<a id="sym-265366"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetEditVolumeExtents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 148 · function

```
void UE::MeshPartition::UProjectMeshLayersModifier::SetEditVolumeExtents(const FVector3d & EditExtentsIn)
```

Выполняет присваивание EditVolumeExtents из EditExtentsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в EditVolumeExtents значение EditExtentsIn
```

<a id="sym-265367"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 151 · prototype

```
UE_API FName UE::MeshPartition::UProjectMeshLayersModifier::GetLayerName(const int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263332)

Комментарий исходника

```
Return the name of the sculpt layer at the provided index
```

<a id="sym-265368"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 154 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::SetLayerName(const int32 InLayerIndex,const FName InName)
```

[Разбор связанной реализации](symbols-0264.md#sym-263335)

Комментарий исходника

```
Sets the name of the layer at the provided index to the provided name
```

<a id="sym-265369"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::SetLayerWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 157 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::SetLayerWeight(const int32 InLayerIndex,const double InWeight,const EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263334)

Комментарий исходника

```
Sets the weight of the layer at the provided index to the provided weight
```

<a id="sym-265370"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetActiveLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 160 · function

```
int32 UE::MeshPartition::UProjectMeshLayersModifier::GetActiveLayer() const
```

AST · строки 160–160

```
160 Возвращает ActiveLayer
```

<a id="sym-265371"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 162 · prototype

```
UE::MeshPartition::UProjectMeshLayersModifier::DECLARE_MULTICAST_DELEGATE(OnMeshLayersModifierPanelRequestRebuild)
```

Явное объявление · строки 162–162

```
Объявляет многоадресный делегат. Аргументы объявления — (OnMeshLayersModifierPanelRequestRebuild). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-265372"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ClearMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 171 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::ClearMesh()
```

[Разбор связанной реализации](symbols-0264.md#sym-263337)

Комментарий исходника

```
Clear the sculpt mesh entirely
```

<a id="sym-265373"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 174 · prototype

```
UE_API FTransform UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionTransform() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263371)

Комментарий исходника

```
Get the transform of the projection operator
```

<a id="sym-265374"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 176 · prototype

```
UE_API Geometry::FAxisAlignedBox3d UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionBounds(const Geometry::FAxisAlignedBox3d & InputBounds,const FTransform & InProjectionTransform) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263372)

Комментарий исходника

```
Get the bounds of the projection operator, in projection space, from InputBounds in mesh space
```

<a id="sym-265375"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionEditBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 178 · prototype

```
UE_API Geometry::FAxisAlignedBox3d UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionEditBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263373)

Комментарий исходника

```
Get the bounds of the current edit extents, in projection space
```

<a id="sym-265376"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::OnMeshObjectChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 180 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::OnMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

[Разбор связанной реализации](symbols-0264.md#sym-263327)

Комментарий исходника

```
Called whenever internal MeshObject is modified, fires OnMeshChanged and OnMeshVerticesChanged above
```

<a id="sym-265377"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::BuildCachedData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 182 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::BuildCachedData()
```

[Разбор связанной реализации](symbols-0264.md#sym-263323)

Комментарий исходника

```
Build the AABB tree and the mesh copy for the current sculpt mesh
```

<a id="sym-265378"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ComputeMaxLayerOffsets

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 184 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::ComputeMaxLayerOffsets()
```

[Разбор связанной реализации](symbols-0264.md#sym-263324)

Комментарий исходника

```
Find the maximum offset values in each layer, to help quickly compute bounding boxes
```

<a id="sym-265379"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionMeshNumLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 186 · prototype

```
UE_API int32 UE::MeshPartition::UProjectMeshLayersModifier::GetProjectionMeshNumLayers() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263351)

Комментарий исходника

```
Get the number of sculpt layers on the current sculpt mesh
```

<a id="sym-265380"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 189 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::OnRegister()
```

[Разбор связанной реализации](symbols-0264.md#sym-263353)

Комментарий исходника

```
UActorComponent override to rebuild cached data as needed -- for example, across e.g. blueprint re-running construction scripts
```

<a id="sym-265381"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::ApplyMeshUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 193 · prototype

```
UE_API void UE::MeshPartition::UProjectMeshLayersModifier::ApplyMeshUpdate()
```

[Разбор связанной реализации](symbols-0264.md#sym-263326)

<a id="sym-265382"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetActiveWeightChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 222 · prototype

```
UE_API TArray<FSculptLayerModifierWeightAttributeEntry> UE::MeshPartition::UProjectMeshLayersModifier::GetActiveWeightChannels() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263355)

Комментарий исходника

```
Helper to get the 'active' weight channels that will actually be used by the modifier (e.g., w/ disabled channels filtered out)
```

<a id="sym-265383"></a>

## UE::MeshPartition::UProjectMeshLayersModifier::GetActiveLayerWeights

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 234 · prototype

```
UE_API TConstArrayView<double> UE::MeshPartition::UProjectMeshLayersModifier::GetActiveLayerWeights() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263350)

Комментарий исходника

```
Return a view of the active layer weights -- i.e., SourceLayerWeights if bUseSourceLayerWeights, or LayerWeights otherwise
```

<a id="sym-265384"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionProjectSculptLayersModifier.h, строка 289 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSculptLayersModifier,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-265385"></a>

## UE::MeshPartition::URemeshModifierBase::URemeshModifierBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 39 · prototype

```
UE::MeshPartition::URemeshModifierBase::URemeshModifierBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265386"></a>

## UE::MeshPartition::URemeshModifierBase::~URemeshModifierBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 40 · prototype

```
UE::MeshPartition::URemeshModifierBase::~URemeshModifierBase()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265387"></a>

## UE::MeshPartition::URemeshModifierBase::GetCurrentOperation

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 48 · function

```
ERemeshModifierOperation UE::MeshPartition::URemeshModifierBase::GetCurrentOperation() const
```

AST · строки 48–48

```
48 Возвращает CurrentOperation
```

<a id="sym-265388"></a>

## UE::MeshPartition::URemeshModifierBase::SetCurrentOperation

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 49 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetCurrentOperation(const ERemeshModifierOperation InOperation)
```

[Разбор связанной реализации](symbols-0264.md#sym-263380)

<a id="sym-265389"></a>

## UE::MeshPartition::URemeshModifierBase::GetBoundaryMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 55 · function

```
EMegaMeshRemeshModifierBoundaryMode UE::MeshPartition::URemeshModifierBase::GetBoundaryMode() const
```

AST · строки 55–55

```
55 Возвращает BoundaryMode
```

<a id="sym-265390"></a>

## UE::MeshPartition::URemeshModifierBase::SetBoundaryMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 56 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetBoundaryMode(const EMegaMeshRemeshModifierBoundaryMode InMode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263381)

<a id="sym-265391"></a>

## UE::MeshPartition::URemeshModifierBase::GetDisallowUnsafeBoundaryEdits

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 58 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetDisallowUnsafeBoundaryEdits() const
```

AST · строки 58–58

```
58 Возвращает bDisallowUnsafeBoundaryEdits
```

<a id="sym-265392"></a>

## UE::MeshPartition::URemeshModifierBase::SetDisallowUnsafeBoundaryEdits

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 59 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetDisallowUnsafeBoundaryEdits(const bool bDisallow)
```

[Разбор связанной реализации](symbols-0264.md#sym-263382)

<a id="sym-265393"></a>

## UE::MeshPartition::URemeshModifierBase::GetTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 61 · function

```
float UE::MeshPartition::URemeshModifierBase::GetTargetEdgeLength() const
```

AST · строки 61–61

```
61 Возвращает TargetEdgeLength
```

<a id="sym-265394"></a>

## UE::MeshPartition::URemeshModifierBase::SetTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 62 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetTargetEdgeLength(const float InLength)
```

[Разбор связанной реализации](symbols-0264.md#sym-263383)

<a id="sym-265395"></a>

## UE::MeshPartition::URemeshModifierBase::GetRemeshIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 64 · function

```
int32 UE::MeshPartition::URemeshModifierBase::GetRemeshIterations() const
```

AST · строки 64–64

```
64 Возвращает RemeshIterations
```

<a id="sym-265396"></a>

## UE::MeshPartition::URemeshModifierBase::SetRemeshIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 65 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetRemeshIterations(const int32 InIterations)
```

[Разбор связанной реализации](symbols-0264.md#sym-263384)

<a id="sym-265397"></a>

## UE::MeshPartition::URemeshModifierBase::GetSmoothingStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 67 · function

```
float UE::MeshPartition::URemeshModifierBase::GetSmoothingStrength() const
```

AST · строки 67–67

```
67 Возвращает SmoothingStrength
```

<a id="sym-265398"></a>

## UE::MeshPartition::URemeshModifierBase::SetSmoothingStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 68 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetSmoothingStrength(const float InStrength)
```

[Разбор связанной реализации](symbols-0264.md#sym-263385)

<a id="sym-265399"></a>

## UE::MeshPartition::URemeshModifierBase::GetSmoothingType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 70 · function

```
ERemeshSmoothingType UE::MeshPartition::URemeshModifierBase::GetSmoothingType() const
```

AST · строки 70–70

```
70 Возвращает SmoothingType
```

<a id="sym-265400"></a>

## UE::MeshPartition::URemeshModifierBase::SetSmoothingType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 71 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetSmoothingType(const ERemeshSmoothingType InType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263386)

<a id="sym-265401"></a>

## UE::MeshPartition::URemeshModifierBase::GetPreserveNormalSeams

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 73 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetPreserveNormalSeams() const
```

AST · строки 73–73

```
73 Возвращает bPreserveNormalSeams
```

<a id="sym-265402"></a>

## UE::MeshPartition::URemeshModifierBase::SetPreserveNormalSeams

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 74 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetPreserveNormalSeams(const bool bPreserve)
```

[Разбор связанной реализации](symbols-0264.md#sym-263387)

<a id="sym-265403"></a>

## UE::MeshPartition::URemeshModifierBase::GetSharpEdgeAngleThreshold

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 76 · function

```
float UE::MeshPartition::URemeshModifierBase::GetSharpEdgeAngleThreshold() const
```

AST · строки 76–76

```
76 Возвращает SharpEdgeAngleThreshold
```

<a id="sym-265404"></a>

## UE::MeshPartition::URemeshModifierBase::SetSharpEdgeAngleThreshold

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 77 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetSharpEdgeAngleThreshold(const float InThreshold)
```

[Разбор связанной реализации](symbols-0264.md#sym-263388)

<a id="sym-265405"></a>

## UE::MeshPartition::URemeshModifierBase::GetProjectToInputMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 79 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetProjectToInputMesh() const
```

AST · строки 79–79

```
79 Возвращает bProjectToInputMesh
```

<a id="sym-265406"></a>

## UE::MeshPartition::URemeshModifierBase::SetProjectToInputMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 80 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetProjectToInputMesh(const bool bProject)
```

[Разбор связанной реализации](symbols-0264.md#sym-263389)

<a id="sym-265407"></a>

## UE::MeshPartition::URemeshModifierBase::GetTessellationMethod

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 86 · function

```
EMegaMeshRemeshModifierTessellateMethod UE::MeshPartition::URemeshModifierBase::GetTessellationMethod() const
```

AST · строки 86–86

```
86 Возвращает TessellationMethod
```

<a id="sym-265408"></a>

## UE::MeshPartition::URemeshModifierBase::SetTessellationMethod

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 87 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetTessellationMethod(const EMegaMeshRemeshModifierTessellateMethod InMethod)
```

[Разбор связанной реализации](symbols-0264.md#sym-263390)

<a id="sym-265409"></a>

## UE::MeshPartition::URemeshModifierBase::GetUseTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 89 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetUseTargetEdgeLength() const
```

AST · строки 89–89

```
89 Возвращает bUseTargetEdgeLength
```

<a id="sym-265410"></a>

## UE::MeshPartition::URemeshModifierBase::SetUseTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetUseTargetEdgeLength(const bool bUse)
```

[Разбор связанной реализации](symbols-0264.md#sym-263391)

<a id="sym-265411"></a>

## UE::MeshPartition::URemeshModifierBase::GetTessellationTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 92 · function

```
float UE::MeshPartition::URemeshModifierBase::GetTessellationTargetEdgeLength() const
```

AST · строки 92–92

```
92 Возвращает TessellationTargetEdgeLength
```

<a id="sym-265412"></a>

## UE::MeshPartition::URemeshModifierBase::SetTessellationTargetEdgeLength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 93 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetTessellationTargetEdgeLength(const float InLength)
```

[Разбор связанной реализации](symbols-0264.md#sym-263392)

<a id="sym-265413"></a>

## UE::MeshPartition::URemeshModifierBase::GetTessellationLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 95 · function

```
int32 UE::MeshPartition::URemeshModifierBase::GetTessellationLevel() const
```

AST · строки 95–95

```
95 Возвращает TessellationLevel
```

<a id="sym-265414"></a>

## UE::MeshPartition::URemeshModifierBase::SetTessellationLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 96 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetTessellationLevel(const int32 InLevel)
```

[Разбор связанной реализации](symbols-0264.md#sym-263393)

<a id="sym-265415"></a>

## UE::MeshPartition::URemeshModifierBase::GetMaxTessellationLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 98 · function

```
int32 UE::MeshPartition::URemeshModifierBase::GetMaxTessellationLevel() const
```

AST · строки 98–98

```
98 Возвращает MaxTessellationLevel
```

<a id="sym-265416"></a>

## UE::MeshPartition::URemeshModifierBase::SetMaxTessellationLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 99 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetMaxTessellationLevel(const int32 InMaxLevel)
```

[Разбор связанной реализации](symbols-0264.md#sym-263394)

<a id="sym-265417"></a>

## UE::MeshPartition::URemeshModifierBase::GetPostProcessingIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 101 · function

```
int32 UE::MeshPartition::URemeshModifierBase::GetPostProcessingIterations() const
```

AST · строки 101–101

```
101 Возвращает PostProcessingIterations
```

<a id="sym-265418"></a>

## UE::MeshPartition::URemeshModifierBase::SetPostProcessingIterations

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 102 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetPostProcessingIterations(const int32 InIterations)
```

[Разбор связанной реализации](symbols-0264.md#sym-263395)

<a id="sym-265419"></a>

## UE::MeshPartition::URemeshModifierBase::GetVertexSmoothing

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 104 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetVertexSmoothing() const
```

AST · строки 104–104

```
104 Возвращает bVertexSmoothing
```

<a id="sym-265420"></a>

## UE::MeshPartition::URemeshModifierBase::SetVertexSmoothing

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 105 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetVertexSmoothing(const bool bSmoothing)
```

[Разбор связанной реализации](symbols-0264.md#sym-263396)

<a id="sym-265421"></a>

## UE::MeshPartition::URemeshModifierBase::GetTessellateSmoothingStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 107 · function

```
float UE::MeshPartition::URemeshModifierBase::GetTessellateSmoothingStrength() const
```

AST · строки 107–107

```
107 Возвращает TessellateSmoothingStrength
```

<a id="sym-265422"></a>

## UE::MeshPartition::URemeshModifierBase::SetTessellateSmoothingStrength

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 108 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetTessellateSmoothingStrength(const float InStrength)
```

[Разбор связанной реализации](symbols-0264.md#sym-263397)

<a id="sym-265423"></a>

## UE::MeshPartition::URemeshModifierBase::GetResampleUVs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 110 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetResampleUVs() const
```

AST · строки 110–110

```
110 Возвращает bResampleUVs
```

<a id="sym-265424"></a>

## UE::MeshPartition::URemeshModifierBase::SetResampleUVs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 111 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetResampleUVs(const bool bResample)
```

[Разбор связанной реализации](symbols-0264.md#sym-263398)

<a id="sym-265425"></a>

## UE::MeshPartition::URemeshModifierBase::GetEdgeFlips

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 113 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetEdgeFlips() const
```

AST · строки 113–113

```
113 Возвращает bEdgeFlips
```

<a id="sym-265426"></a>

## UE::MeshPartition::URemeshModifierBase::SetEdgeFlips

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 114 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetEdgeFlips(const bool bFlips)
```

[Разбор связанной реализации](symbols-0264.md#sym-263399)

<a id="sym-265427"></a>

## UE::MeshPartition::URemeshModifierBase::GetUseDensityWeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 120 · function

```
bool UE::MeshPartition::URemeshModifierBase::GetUseDensityWeightChannel() const
```

AST · строки 120–120

```
120 Возвращает bUseDensityWeightChannel
```

<a id="sym-265428"></a>

## UE::MeshPartition::URemeshModifierBase::SetUseDensityWeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 121 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetUseDensityWeightChannel(const bool bUse)
```

[Разбор связанной реализации](symbols-0264.md#sym-263400)

<a id="sym-265429"></a>

## UE::MeshPartition::URemeshModifierBase::GetDensityWeightChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 123 · function

```
const FChannelName & UE::MeshPartition::URemeshModifierBase::GetDensityWeightChannelName() const
```

Границы Ctags · строки 123–123

```
123 Возвращает DensityWeightChannelName
```

<a id="sym-265430"></a>

## UE::MeshPartition::URemeshModifierBase::SetDensityWeightChannelName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 124 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetDensityWeightChannelName(const FChannelName & InName)
```

[Разбор связанной реализации](symbols-0264.md#sym-263401)

<a id="sym-265431"></a>

## UE::MeshPartition::URemeshModifierBase::GetRelativeDensity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 126 · function

```
float UE::MeshPartition::URemeshModifierBase::GetRelativeDensity() const
```

AST · строки 126–126

```
126 Возвращает RelativeDensity
```

<a id="sym-265432"></a>

## UE::MeshPartition::URemeshModifierBase::SetRelativeDensity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 127 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::SetRelativeDensity(const float InDensity)
```

[Разбор связанной реализации](symbols-0264.md#sym-263402)

<a id="sym-265433"></a>

## UE::MeshPartition::URemeshModifierBase::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 131 · prototype

```
UE_API void UE::MeshPartition::URemeshModifierBase::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263403)

<a id="sym-265434"></a>

## UE::MeshPartition::URemeshModifier::URemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 287 · prototype

```
UE_API UE::MeshPartition::URemeshModifier::URemeshModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263404)

<a id="sym-265435"></a>

## UE::MeshPartition::URemeshModifier::~URemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 288 · prototype

```
UE::MeshPartition::URemeshModifier::~URemeshModifier()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265436"></a>

## UE::MeshPartition::URemeshModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 291 · prototype

```
UE_API void UE::MeshPartition::URemeshModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263405)

Комментарий исходника

```
UObject
```

<a id="sym-265437"></a>

## UE::MeshPartition::URemeshModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 293 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::URemeshModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263409)

<a id="sym-265438"></a>

## UE::MeshPartition::URemeshModifier::SetUnscaledCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 295 · prototype

```
UE_API void UE::MeshPartition::URemeshModifier::SetUnscaledCoverage(const FVector3d & InUnscaledCoverage)
```

[Разбор связанной реализации](symbols-0264.md#sym-263407)

<a id="sym-265439"></a>

## UE::MeshPartition::URemeshModifier::GetUnscaledCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 296 · prototype

```
UE_API FVector3d UE::MeshPartition::URemeshModifier::GetUnscaledCoverage() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263408)

<a id="sym-265440"></a>

## UE::MeshPartition::URemeshModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 301 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::URemeshModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263410)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265441"></a>

## UE::MeshPartition::URemeshModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 302 · prototype

```
UE_API void UE::MeshPartition::URemeshModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263412)

<a id="sym-265442"></a>

## UE::MeshPartition::URemeshModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 303 · prototype

```
UE_API FGuid UE::MeshPartition::URemeshModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263413)

<a id="sym-265443"></a>

## UE::MeshPartition::URemeshModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 304 · prototype

```
UE_API void UE::MeshPartition::URemeshModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263411)

<a id="sym-265444"></a>

## UE::MeshPartition::URemeshModifier::GetLocalCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionRemeshModifier.h, строка 306 · prototype

```
UE_API Geometry::FAxisAlignedBox3d UE::MeshPartition::URemeshModifier::GetLocalCoverage() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263406)

<a id="sym-265445"></a>

## UE::MeshPartition::FSimpleWriteModifier_ChannelValues::FSimpleWriteModifier_ChannelValues

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 30 · prototype

```
UE::MeshPartition::FSimpleWriteModifier_ChannelValues::FSimpleWriteModifier_ChannelValues()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265446"></a>

## UE::MeshPartition::FSimpleWriteModifier_ChannelValues::FSimpleWriteModifier_ChannelValues

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 31 · function

```
UE::MeshPartition::FSimpleWriteModifier_ChannelValues::FSimpleWriteModifier_ChannelValues(const FName & NameIn,const TArray<float> & ValuesIn)
```

AST · строки 31–34

```
32 Инициализирует — : Name(NameIn) , Values(ValuesIn)
34 Пустое тело функции.
```

<a id="sym-265447"></a>

## UE::MeshPartition::USimpleWriteModifier::USimpleWriteModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 55 · prototype

```
UE::MeshPartition::USimpleWriteModifier::USimpleWriteModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263421)

<a id="sym-265448"></a>

## UE::MeshPartition::USimpleWriteModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 58 · prototype

```
TArray<FBox> UE::MeshPartition::USimpleWriteModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263422)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265449"></a>

## UE::MeshPartition::USimpleWriteModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 59 · prototype

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::USimpleWriteModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263423)

<a id="sym-265450"></a>

## UE::MeshPartition::USimpleWriteModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 60 · prototype

```
FGuid UE::MeshPartition::USimpleWriteModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263432)

<a id="sym-265451"></a>

## UE::MeshPartition::USimpleWriteModifier::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 61 · prototype

```
bool UE::MeshPartition::USimpleWriteModifier::IsTemporarilyDisabledInEditor() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263433)

<a id="sym-265452"></a>

## UE::MeshPartition::USimpleWriteModifier::SetDisabledByCode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 64 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::SetDisabledByCode(bool bDisabledIn)
```

[Разбор связанной реализации](symbols-0264.md#sym-263425)

Комментарий исходника

```
ICodeReusableModifier
```

<a id="sym-265453"></a>

## UE::MeshPartition::USimpleWriteModifier::ResetForReuse

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 65 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::ResetForReuse()
```

[Разбор связанной реализации](symbols-0264.md#sym-263426)

<a id="sym-265454"></a>

## UE::MeshPartition::USimpleWriteModifier::IsUsed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 66 · prototype

```
bool UE::MeshPartition::USimpleWriteModifier::IsUsed() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263427)

<a id="sym-265455"></a>

## UE::MeshPartition::USimpleWriteModifier::ReinitializePoints

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 68 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::ReinitializePoints(const TArray<FVector3d> & SourcePositions,const TArray<FVector3d> * DestPositions,const TArray<TPair<FName,TArray<float>>> & WeightChannelValues)
```

[Разбор связанной реализации](symbols-0264.md#sym-263428)

<a id="sym-265456"></a>

## UE::MeshPartition::USimpleWriteModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 74 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263424)

<a id="sym-265457"></a>

## UE::MeshPartition::USimpleWriteModifier::ClearPoints

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 77 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::ClearPoints()
```

[Разбор связанной реализации](symbols-0264.md#sym-263430)

<a id="sym-265458"></a>

## UE::MeshPartition::USimpleWriteModifier::ResetCachedData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSimpleWriteModifier.h, строка 78 · prototype

```
void UE::MeshPartition::USimpleWriteModifier::ResetCachedData()
```

[Разбор связанной реализации](symbols-0264.md#sym-263431)

<a id="sym-265459"></a>

## UE::MeshPartition::FSplineDelegateHelper::FSplineDelegateHelper

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 23 · function

```
UE::MeshPartition::FSplineDelegateHelper::FSplineDelegateHelper(UObject * InOwner,FOnSplineChanged InCallback)
```

AST · строки 23–27

```
24 Инициализирует — : Owner(InOwner) , Callback(MoveTemp(InCallback))
26 Пустое тело функции.
```

<a id="sym-265460"></a>

## UE::MeshPartition::FSplineDelegateHelper::~FSplineDelegateHelper

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 29 · function

```
UE::MeshPartition::FSplineDelegateHelper::~FSplineDelegateHelper()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Unregister()
```

<a id="sym-265461"></a>

## UE::MeshPartition::FSplineDelegateHelper::Register

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 35 · function

```
void UE::MeshPartition::FSplineDelegateHelper::Register(USplineComponent * Spline)
```

AST · строки 35–66

```
37 Вызывает Unregister()
39 Если (!Spline)
41   Завершает вызов без значения
44 Записывает в RegisteredSpline значение Spline
46 Записывает в OnTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddWeakLambda(Owner, [this](UObject* Object, const FTransactionObjectEvent& Transaction) { if (Object == RegisteredSpline.Get() && Transaction.GetEventType() == ETransactionObjectEventType::UndoRedo) { Callback(); } })
55 Записывает в OnChangedHandle значение Spline->GetOnSplineChanged().AddWeakLambda(Owner, [this]() { Callback(); })
61 Записывает в OnTransformUpdatedHandle значение Spline->TransformUpdated.AddWeakLambda(Owner, [this](USceneComponent*, EUpdateTransformFlags, ETeleportType) { Callback(); })
```

<a id="sym-265462"></a>

## UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 48 · function

```
UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680102(UObject* Object, const FTransactionObjectEvent& Transaction)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [this]
49 Если (Object == RegisteredSpline.Get() && Transaction.GetEventType() == ETransactionObjectEventType::UndoRedo)
51   Вызывает Callback()
```

<a id="sym-265463"></a>

## UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 57 · function

```
UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680202()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Вызывает Callback()
```

<a id="sym-265464"></a>

## UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 63 · function

```
UE::MeshPartition::FSplineDelegateHelper::Register::__anona331f7680302(USceneComponent*, EUpdateTransformFlags, ETeleportType)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Вызывает Callback()
```

<a id="sym-265465"></a>

## UE::MeshPartition::FSplineDelegateHelper::Unregister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineDelegateHelper.h, строка 69 · function

```
void UE::MeshPartition::FSplineDelegateHelper::Unregister()
```

AST · строки 69–96

```
71 Если (OnTransactedHandle.IsValid())
73   Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnTransactedHandle)
74   Вызывает OnTransactedHandle.Reset()
77 Если (OnChangedHandle.IsValid())
79   Если (USplineComponent* const Spline = RegisteredSpline.Get())
81     Вызывает Spline->GetOnSplineChanged().Remove(OnChangedHandle)
83   Вызывает OnChangedHandle.Reset()
86 Если (OnTransformUpdatedHandle.IsValid())
88   Если (USplineComponent* const Spline = RegisteredSpline.Get())
90     Вызывает Spline->TransformUpdated.Remove(OnTransformUpdatedHandle)
92   Вызывает OnTransformUpdatedHandle.Reset()
95 Вызывает RegisteredSpline.Reset()
```

<a id="sym-265466"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 32 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-265467"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 33 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMeshOperator)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-265468"></a>

## UE::MeshPartition::ENUM_CLASS_FLAGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 63 · prototype

```
UE::MeshPartition::ENUM_CLASS_FLAGS(ESplineModifierWriteMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-265469"></a>

## UE::MeshPartition::USplineModifier::USplineModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 126 · prototype

```
UE_API UE::MeshPartition::USplineModifier::USplineModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263444)

<a id="sym-265470"></a>

## UE::MeshPartition::USplineModifier::~USplineModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 127 · prototype

```
UE_API UE::MeshPartition::USplineModifier::~USplineModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263445)

<a id="sym-265471"></a>

## UE::MeshPartition::USplineModifier::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 130 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263446)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-265472"></a>

## UE::MeshPartition::USplineModifier::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 131 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263447)

<a id="sym-265473"></a>

## UE::MeshPartition::USplineModifier::PostEditUndo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 132 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::PostEditUndo()
```

[Разбор связанной реализации](symbols-0264.md#sym-263448)

<a id="sym-265474"></a>

## UE::MeshPartition::USplineModifier::PostLoad

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 133 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0264.md#sym-263449)

<a id="sym-265475"></a>

## UE::MeshPartition::USplineModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 137 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263450)

Комментарий исходника

```
MeshPartition::UModifierComponent Implementation
```

<a id="sym-265476"></a>

## UE::MeshPartition::USplineModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 138 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263451)

<a id="sym-265477"></a>

## UE::MeshPartition::USplineModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 139 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::USplineModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263461)

<a id="sym-265478"></a>

## UE::MeshPartition::USplineModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 140 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::USplineModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263467)

<a id="sym-265479"></a>

## UE::MeshPartition::USplineModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 141 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263471)

<a id="sym-265480"></a>

## UE::MeshPartition::USplineModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 142 · prototype

```
UE_API FGuid UE::MeshPartition::USplineModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263472)

<a id="sym-265481"></a>

## UE::MeshPartition::USplineModifier::IsContiguous

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 143 · prototype

```
UE_API bool UE::MeshPartition::USplineModifier::IsContiguous() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263473)

<a id="sym-265482"></a>

## UE::MeshPartition::USplineModifier::UpdateSplineData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 148 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::UpdateSplineData()
```

[Разбор связанной реализации](symbols-0264.md#sym-263456)

Комментарий исходника

```
Rebuild modifier state based on the spline. Note: Use if anything seems weird or out of date!
```

<a id="sym-265483"></a>

## UE::MeshPartition::USplineModifier::SetSplineComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 150 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetSplineComponent(USplineComponent * InSplineComponent,bool bUpdate=true)
```

[Разбор связанной реализации](symbols-0264.md#sym-263453)

<a id="sym-265484"></a>

## UE::MeshPartition::USplineModifier::GetSplineComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 151 · prototype

```
UE_API USplineComponent * UE::MeshPartition::USplineModifier::GetSplineComponent() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263460)

<a id="sym-265485"></a>

## UE::MeshPartition::USplineModifier::BP_SetSplineComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 154 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::BP_SetSplineComponent(USplineComponent * InSplineComponent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263454)

<a id="sym-265486"></a>

## UE::MeshPartition::USplineModifier::SetProjectedSplineCurve

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 156 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetProjectedSplineCurve(FInterpCurveVector && NewProjectedCurve) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263455)

<a id="sym-265487"></a>

## UE::MeshPartition::USplineModifier::GetMaxZDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 158 · function

```
float UE::MeshPartition::USplineModifier::GetMaxZDistance() const
```

AST · строки 158–161

```
160 Возвращает MaxZDistance
```

<a id="sym-265488"></a>

## UE::MeshPartition::USplineModifier::SetMaxZDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 162 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetMaxZDistance(float InMaxZDistance)
```

[Разбор связанной реализации](symbols-0264.md#sym-263474)

<a id="sym-265489"></a>

## UE::MeshPartition::USplineModifier::SetUseNearestSplineFrameForDisplacement

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 164 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetUseNearestSplineFrameForDisplacement(bool InUseNearestSplineFrameForDisplacement)
```

[Разбор связанной реализации](symbols-0264.md#sym-263475)

<a id="sym-265490"></a>

## UE::MeshPartition::USplineModifier::GetFalloffDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 166 · function

```
float UE::MeshPartition::USplineModifier::GetFalloffDistance() const
```

AST · строки 166–169

```
168 Возвращает FalloffDistance
```

<a id="sym-265491"></a>

## UE::MeshPartition::USplineModifier::SetFalloffDistance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 170 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetFalloffDistance(float InFalloffDistance)
```

[Разбор связанной реализации](symbols-0264.md#sym-263476)

<a id="sym-265492"></a>

## UE::MeshPartition::USplineModifier::GetSplinePolygonErrorTolerance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 172 · function

```
float UE::MeshPartition::USplineModifier::GetSplinePolygonErrorTolerance() const
```

AST · строки 172–175

```
174 Возвращает SplinePolygonErrorTolerance
```

<a id="sym-265493"></a>

## UE::MeshPartition::USplineModifier::SetSplinePolygonErrorTolerance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 176 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetSplinePolygonErrorTolerance(float InSplinePolygonErrorTolerance)
```

[Разбор связанной реализации](symbols-0264.md#sym-263477)

<a id="sym-265494"></a>

## UE::MeshPartition::USplineModifier::GetMeshedInteriorNumTriTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 178 · function

```
double UE::MeshPartition::USplineModifier::GetMeshedInteriorNumTriTarget() const
```

AST · строки 178–181

```
180 Возвращает MeshedInteriorNumTriTarget
```

<a id="sym-265495"></a>

## UE::MeshPartition::USplineModifier::SetMeshedInteriorNumTriTarget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 182 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetMeshedInteriorNumTriTarget(double InMeshedInteriorNumTriTarget)
```

[Разбор связанной реализации](symbols-0264.md#sym-263478)

<a id="sym-265496"></a>

## UE::MeshPartition::USplineModifier::GetFalloffBoundsMultiplier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 184 · function

```
float UE::MeshPartition::USplineModifier::GetFalloffBoundsMultiplier() const
```

AST · строки 184–187

```
186 Возвращает FalloffBoundsMultiplier
```

<a id="sym-265497"></a>

## UE::MeshPartition::USplineModifier::SetFalloffBoundsMultiplier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 188 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetFalloffBoundsMultiplier(float InFalloffBoundsMultiplier)
```

[Разбор связанной реализации](symbols-0264.md#sym-263479)

<a id="sym-265498"></a>

## UE::MeshPartition::USplineModifier::GetInteriorSmoothMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 190 · function

```
ESplineModifierInteriorSmoothMode UE::MeshPartition::USplineModifier::GetInteriorSmoothMode() const
```

AST · строки 190–193

```
192 Возвращает InteriorSmoothMode
```

<a id="sym-265499"></a>

## UE::MeshPartition::USplineModifier::SetInteriorSmoothMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 194 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetInteriorSmoothMode(ESplineModifierInteriorSmoothMode InInteriorSmoothMode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263480)

<a id="sym-265500"></a>

## UE::MeshPartition::USplineModifier::GetMaxProjectionHeightExtent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 196 · function

```
float UE::MeshPartition::USplineModifier::GetMaxProjectionHeightExtent() const
```

AST · строки 196–199

```
198 Возвращает MaxProjectionHeightExtent
```

<a id="sym-265501"></a>

## UE::MeshPartition::USplineModifier::SetMaxProjectionHeightExtent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 200 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetMaxProjectionHeightExtent(float InMaxProjectionHeightExtent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263481)

<a id="sym-265502"></a>

## UE::MeshPartition::USplineModifier::SetMeshClosedInterior

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 202 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetMeshClosedInterior(bool InbMeshClosedInterior)
```

[Разбор связанной реализации](symbols-0264.md#sym-263482)

<a id="sym-265503"></a>

## UE::MeshPartition::USplineModifier::SetUseSplineScaleForFalloff

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 204 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetUseSplineScaleForFalloff(bool bInUseSplineScaleForFalloff)
```

[Разбор связанной реализации](symbols-0264.md#sym-263483)

<a id="sym-265504"></a>

## UE::MeshPartition::USplineModifier::GetExpandBoundsBySplineScale

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 206 · function

```
bool UE::MeshPartition::USplineModifier::GetExpandBoundsBySplineScale() const
```

AST · строки 206–209

```
208 Возвращает bExpandBoundsBySplineScale
```

<a id="sym-265505"></a>

## UE::MeshPartition::USplineModifier::SetExpandBoundsBySplineScale

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 210 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::SetExpandBoundsBySplineScale(bool bInExpandBoundsBySplineScale)
```

[Разбор связанной реализации](symbols-0264.md#sym-263484)

<a id="sym-265506"></a>

## UE::MeshPartition::USplineModifier::UpdateWhenEdgeFalloffChanges

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 395 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::UpdateWhenEdgeFalloffChanges(UCurveBase * Curve,EPropertyChangeType::Type)
```

[Разбор связанной реализации](symbols-0264.md#sym-263452)

<a id="sym-265507"></a>

## UE::MeshPartition::USplineModifier::ComputeLocalBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 397 · prototype

```
UE_API FBox UE::MeshPartition::USplineModifier::ComputeLocalBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263468)

<a id="sym-265508"></a>

## UE::MeshPartition::USplineModifier::ShouldFillInterior

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 399 · prototype

```
UE_API bool UE::MeshPartition::USplineModifier::ShouldFillInterior() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263459)

<a id="sym-265509"></a>

## UE::MeshPartition::USplineModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineModifier.h, строка 401 · prototype

```
UE_API void UE::MeshPartition::USplineModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263466)

<a id="sym-265510"></a>

## UE::MeshPartition::USplineRemeshModifier::USplineRemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 26 · prototype

```
UE_API UE::MeshPartition::USplineRemeshModifier::USplineRemeshModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263509)

<a id="sym-265511"></a>

## UE::MeshPartition::USplineRemeshModifier::~USplineRemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 27 · prototype

```
UE::MeshPartition::USplineRemeshModifier::~USplineRemeshModifier()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265512"></a>

## UE::MeshPartition::USplineRemeshModifier::UpdateSplineData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::UpdateSplineData()
```

[Разбор связанной реализации](symbols-0264.md#sym-263513)

Комментарий исходника

```
Rebuild modifier state based on the spline. Note: Use if anything seems weird or out of date!
```

<a id="sym-265513"></a>

## UE::MeshPartition::USplineRemeshModifier::SetSplineComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 33 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::SetSplineComponent(USplineComponent *,bool bUpdate=true)
```

[Разбор связанной реализации](symbols-0264.md#sym-263512)

<a id="sym-265514"></a>

## UE::MeshPartition::USplineRemeshModifier::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 37 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263507)

<a id="sym-265515"></a>

## UE::MeshPartition::USplineRemeshModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 39 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263510)

<a id="sym-265516"></a>

## UE::MeshPartition::USplineRemeshModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 40 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263511)

<a id="sym-265517"></a>

## UE::MeshPartition::USplineRemeshModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 42 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::USplineRemeshModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263515)

<a id="sym-265518"></a>

## UE::MeshPartition::USplineRemeshModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 43 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::USplineRemeshModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263518)

<a id="sym-265519"></a>

## UE::MeshPartition::USplineRemeshModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 44 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263520)

<a id="sym-265520"></a>

## UE::MeshPartition::USplineRemeshModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 45 · prototype

```
UE_API FGuid UE::MeshPartition::USplineRemeshModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263521)

<a id="sym-265521"></a>

## UE::MeshPartition::USplineRemeshModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 46 · prototype

```
UE_API void UE::MeshPartition::USplineRemeshModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263517)

<a id="sym-265522"></a>

## UE::MeshPartition::USplineRemeshModifier::GetSplineComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 48 · prototype

```
UE_API USplineComponent * UE::MeshPartition::USplineRemeshModifier::GetSplineComponent() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263514)

<a id="sym-265523"></a>

## UE::MeshPartition::USplineRemeshModifier::ComputeLocalBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionSplineRemeshModifier.h, строка 49 · prototype

```
UE_API FBox UE::MeshPartition::USplineRemeshModifier::ComputeLocalBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263519)

<a id="sym-265524"></a>

## UE::MeshPartition::UTexturePatchEntry::SetTextureAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 112 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetTextureAsset(UTexture2D * InTextureAsset)
```

[Разбор связанной реализации](symbols-0264.md#sym-263604)

<a id="sym-265525"></a>

## UE::MeshPartition::UTexturePatchEntry::GetTextureAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 113 · prototype

```
UTexture2D * UE::MeshPartition::UTexturePatchEntry::GetTextureAsset() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263605)

<a id="sym-265526"></a>

## UE::MeshPartition::UTexturePatchEntry::SetTextureChannelIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 115 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetTextureChannelIndex(const int32 InTextureChannelIndex)
```

[Разбор связанной реализации](symbols-0264.md#sym-263606)

<a id="sym-265527"></a>

## UE::MeshPartition::UTexturePatchEntry::GetTextureChannelIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 116 · prototype

```
int32 UE::MeshPartition::UTexturePatchEntry::GetTextureChannelIndex() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263607)

<a id="sym-265528"></a>

## UE::MeshPartition::UTexturePatchEntry::SetAlphaBlendingMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 118 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetAlphaBlendingMode(const MeshPartition::ETexturePatchAlphaMode InTexturePatchAlphaMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-265529"></a>

## UE::MeshPartition::UTexturePatchEntry::GetAlphaBlendingMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 119 · prototype

```
ETexturePatchAlphaMode UE::MeshPartition::UTexturePatchEntry::GetAlphaBlendingMode() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263609)

<a id="sym-265530"></a>

## UE::MeshPartition::UTexturePatchEntry::SetTexturePatchBlendMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 121 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetTexturePatchBlendMode(const MeshPartition::ETexturePatchBlendMode InTexturePatchBlendMode)
```

[Разбор связанной реализации](symbols-0264.md#sym-263610)

<a id="sym-265531"></a>

## UE::MeshPartition::UTexturePatchEntry::GetTexturePatchBlendMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 122 · prototype

```
ETexturePatchBlendMode UE::MeshPartition::UTexturePatchEntry::GetTexturePatchBlendMode() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263611)

<a id="sym-265532"></a>

## UE::MeshPartition::UTexturePatchEntry::SetUseValueCurve

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 124 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetUseValueCurve(const bool bInUseValueCurve)
```

[Разбор связанной реализации](symbols-0264.md#sym-263612)

<a id="sym-265533"></a>

## UE::MeshPartition::UTexturePatchEntry::GetUseValueCurve

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 125 · prototype

```
bool UE::MeshPartition::UTexturePatchEntry::GetUseValueCurve() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263613)

<a id="sym-265534"></a>

## UE::MeshPartition::UTexturePatchEntry::SetValueCurve

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 127 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::SetValueCurve(UCurveFloat * InValueCurve)
```

[Разбор связанной реализации](symbols-0264.md#sym-263614)

<a id="sym-265535"></a>

## UE::MeshPartition::UTexturePatchEntry::GetValueCurve

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 128 · prototype

```
UCurveFloat * UE::MeshPartition::UTexturePatchEntry::GetValueCurve() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263615)

<a id="sym-265536"></a>

## UE::MeshPartition::UTexturePatchEntry::TriggerModifierUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 236 · function

```
void UE::MeshPartition::UTexturePatchEntry::TriggerModifierUpdate()
```

AST · строки 236–245

```
238 Объявляет — MeshPartition::UModifierComponent* OwningModifier = Cast<MeshPartition::UModifierComponent>(GetOuter());
239 Если (OwningModifier == nullptr)
241   Завершает вызов без значения
244 Вызывает OwningModifier->OnChanged(OwningModifier->ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-265537"></a>

## UE::MeshPartition::UTexturePatchEntry::OnCurveChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 247 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::OnCurveChanged(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0264.md#sym-263618)

<a id="sym-265538"></a>

## UE::MeshPartition::UTexturePatchEntry::AttachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 248 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::AttachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263616)

<a id="sym-265539"></a>

## UE::MeshPartition::UTexturePatchEntry::DetachCurveListeners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 249 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::DetachCurveListeners()
```

[Разбор связанной реализации](symbols-0264.md#sym-263617)

<a id="sym-265540"></a>

## UE::MeshPartition::UTexturePatchEntry::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 252 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263619)

Комментарий исходника

```
UObject
```

<a id="sym-265541"></a>

## UE::MeshPartition::UTexturePatchEntry::PostEditChangeChainProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 253 · prototype

```
void UE::MeshPartition::UTexturePatchEntry::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263620)

<a id="sym-265542"></a>

## UE::MeshPartition::UTexturePatchHeightEntry::GetMegaMeshDefinitionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 294 · prototype

```
TArray<FName> UE::MeshPartition::UTexturePatchHeightEntry::GetMegaMeshDefinitionChannels() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263590)

<a id="sym-265543"></a>

## UE::MeshPartition::UTexturePatchWeightEntry::CopyFalloffSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 309 · prototype

```
void UE::MeshPartition::UTexturePatchWeightEntry::CopyFalloffSettings()
```

[Разбор связанной реализации](symbols-0264.md#sym-263591)

Комментарий исходника

```
Copy all falloff settings from the displacement channel to all weight channels.
```

<a id="sym-265544"></a>

## UE::MeshPartition::UTexturePatchWeightEntry::GetMegaMeshDefinitionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 352 · prototype

```
TArray<FName> UE::MeshPartition::UTexturePatchWeightEntry::GetMegaMeshDefinitionChannels() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263592)

<a id="sym-265545"></a>

## UE::MeshPartition::UTexturePatchModifier::UTexturePatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 368 · prototype

```
UE_API UE::MeshPartition::UTexturePatchModifier::UTexturePatchModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263593)

<a id="sym-265546"></a>

## UE::MeshPartition::UTexturePatchModifier::GetUnscaledCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 378 · function

```
FVector2D UE::MeshPartition::UTexturePatchModifier::GetUnscaledCoverage() const
```

Возвращает результат FVector2D с аргументами UnscaledPatchCoverage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает FVector2D(UnscaledPatchCoverage)
```

<a id="sym-265547"></a>

## UE::MeshPartition::UTexturePatchModifier::SetUnscaledCoverage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 385 · prototype

```
void UE::MeshPartition::UTexturePatchModifier::SetUnscaledCoverage(const FVector2D Coverage)
```

[Разбор связанной реализации](symbols-0264.md#sym-263594)

Комментарий исходника

```
Set the patch coverage (see GetUnscaledCoverage for description).
```

<a id="sym-265548"></a>

## UE::MeshPartition::UTexturePatchModifier::SetApplyComponentZScale

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 387 · prototype

```
void UE::MeshPartition::UTexturePatchModifier::SetApplyComponentZScale(const bool bInApplyComponentZScale)
```

[Разбор связанной реализации](symbols-0264.md#sym-263595)

<a id="sym-265549"></a>

## UE::MeshPartition::UTexturePatchModifier::GetApplyComponentZScale

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 388 · prototype

```
bool UE::MeshPartition::UTexturePatchModifier::GetApplyComponentZScale() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263596)

<a id="sym-265550"></a>

## UE::MeshPartition::UTexturePatchModifier::SetHeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 390 · prototype

```
void UE::MeshPartition::UTexturePatchModifier::SetHeightChannel(UTexturePatchHeightEntry * InHeightEntry)
```

Реализация для этой записи пока не установлена.

<a id="sym-265551"></a>

## UE::MeshPartition::UTexturePatchModifier::GetHeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 391 · prototype

```
UTexturePatchHeightEntry * UE::MeshPartition::UTexturePatchModifier::GetHeightChannel() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263598)

<a id="sym-265552"></a>

## UE::MeshPartition::UTexturePatchModifier::SetAdaptiveTessellationMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 393 · prototype

```
void UE::MeshPartition::UTexturePatchModifier::SetAdaptiveTessellationMode(const ETexturePatchTessellationMode InTessellationMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-265553"></a>

## UE::MeshPartition::UTexturePatchModifier::GetAdaptiveTesselationMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 394 · prototype

```
ETexturePatchTessellationMode UE::MeshPartition::UTexturePatchModifier::GetAdaptiveTesselationMode() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263600)

<a id="sym-265554"></a>

## UE::MeshPartition::UTexturePatchModifier::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 397 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::InitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263602)

Комментарий исходника

```
MeshPartition::UModifierComponent
```

<a id="sym-265555"></a>

## UE::MeshPartition::UTexturePatchModifier::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 398 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UninitializeModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263603)

<a id="sym-265556"></a>

## UE::MeshPartition::UTexturePatchModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 399 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UTexturePatchModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263621)

<a id="sym-265557"></a>

## UE::MeshPartition::UTexturePatchModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 400 · prototype

```
UE_API TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UTexturePatchModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263626)

<a id="sym-265558"></a>

## UE::MeshPartition::UTexturePatchModifier::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 401 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263637)

<a id="sym-265559"></a>

## UE::MeshPartition::UTexturePatchModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 402 · prototype

```
UE_API FGuid UE::MeshPartition::UTexturePatchModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263634)

<a id="sym-265560"></a>

## UE::MeshPartition::UTexturePatchModifier::GetAsyncPrepareResourcesTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 403 · prototype

```
UE_API Tasks::FTask UE::MeshPartition::UTexturePatchModifier::GetAsyncPrepareResourcesTask() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263635)

<a id="sym-265561"></a>

## UE::MeshPartition::UTexturePatchModifier::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 406 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0264.md#sym-263601)

Комментарий исходника

```
UObject
```

<a id="sym-265562"></a>

## UE::MeshPartition::UTexturePatchModifier::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 408 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0264.md#sym-263622)

<a id="sym-265563"></a>

## UE::MeshPartition::UTexturePatchModifier::PostEditChangeChainProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 409 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263623)

<a id="sym-265564"></a>

## UE::MeshPartition::UTexturePatchModifier::PostEditUndo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 410 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::PostEditUndo()
```

[Разбор связанной реализации](symbols-0264.md#sym-263624)

<a id="sym-265565"></a>

## UE::MeshPartition::UTexturePatchModifier::TriggerUpdate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 412 · function

```
void UE::MeshPartition::UTexturePatchModifier::TriggerUpdate()
```

AST · строки 412–415

```
414 Вызывает OnChanged(ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-265566"></a>

## UE::MeshPartition::UTexturePatchModifier::OnInnerObjectModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 417 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::OnInnerObjectModified(const FPropertyChangedEvent & InnerPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0264.md#sym-263625)

<a id="sym-265567"></a>

## UE::MeshPartition::UTexturePatchModifier::MatchWeightFalloffsToHeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 470 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::MatchWeightFalloffsToHeight()
```

[Разбор связанной реализации](symbols-0264.md#sym-263639)

Комментарий исходника

```
Copy falloff settings from height channel to all weight layers
```

<a id="sym-265568"></a>

## UE::MeshPartition::UTexturePatchModifier::MatchWeightAlphaBlendToHeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 476 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::MatchWeightAlphaBlendToHeight()
```

[Разбор связанной реализации](symbols-0264.md#sym-263640)

Комментарий исходника

```
Copy alpha blend settings from height channel to all weight layers
```

<a id="sym-265569"></a>

## UE::MeshPartition::UTexturePatchModifier::MatchWeightCurveToHeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 482 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::MatchWeightCurveToHeight()
```

[Разбор связанной реализации](symbols-0264.md#sym-263641)

Комментарий исходника

```
Copy curve settings from height channel to all weight layers
```

<a id="sym-265570"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateFromTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 489 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateFromTexture()
```

[Разбор связанной реализации](symbols-0264.md#sym-263638)

Комментарий исходника

```
Trigger reading data from all texture asset again. This automatically
 happens if the texture asset, channel, or the "use alpha" flag is changed.
```

<a id="sym-265571"></a>

## UE::MeshPartition::UTexturePatchModifier::HasScalarField

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 550 · prototype

```
UE_API bool UE::MeshPartition::UTexturePatchModifier::HasScalarField() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263642)

<a id="sym-265572"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateAllTextureData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 552 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateAllTextureData()
```

[Разбор связанной реализации](symbols-0264.md#sym-263643)

<a id="sym-265573"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateHeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 553 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateHeightChannel()
```

[Разбор связанной реализации](symbols-0264.md#sym-263644)

<a id="sym-265574"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateWeightChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 554 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateWeightChannel(int32 Index)
```

[Разбор связанной реализации](symbols-0264.md#sym-263645)

<a id="sym-265575"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateChannelData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 555 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateChannelData(const UTexturePatchEntry * Channel)
```

[Разбор связанной реализации](symbols-0264.md#sym-263646)

<a id="sym-265576"></a>

## UE::MeshPartition::UTexturePatchModifier::UpdateDisplacementMap

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 556 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::UpdateDisplacementMap()
```

[Разбор связанной реализации](symbols-0264.md#sym-263647)

<a id="sym-265577"></a>

## UE::MeshPartition::UTexturePatchModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionTexturePatchModifier.h, строка 558 · prototype

```
UE_API void UE::MeshPartition::UTexturePatchModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263629)

<a id="sym-265578"></a>

## UE::MeshPartition::UWeightUtilityModifier::UWeightUtilityModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionWeightUtilityModifier.h, строка 27 · prototype

```
UE_API UE::MeshPartition::UWeightUtilityModifier::UWeightUtilityModifier()
```

[Разбор связанной реализации](symbols-0264.md#sym-263653)

<a id="sym-265579"></a>

## UE::MeshPartition::UWeightUtilityModifier::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionWeightUtilityModifier.h, строка 30 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UWeightUtilityModifier::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263654)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-265580"></a>

## UE::MeshPartition::UWeightUtilityModifier::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionWeightUtilityModifier.h, строка 31 · prototype

```
UE_API TSharedPtr<const UE::MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UWeightUtilityModifier::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-265581"></a>

## UE::MeshPartition::UWeightUtilityModifier::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionWeightUtilityModifier.h, строка 32 · prototype

```
UE_API FGuid UE::MeshPartition::UWeightUtilityModifier::GetCodeVersionKey() const
```

[Разбор связанной реализации](symbols-0264.md#sym-263657)

<a id="sym-265582"></a>

## UE::MeshPartition::UWeightUtilityModifier::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Modifiers/MeshPartitionWeightUtilityModifier.h, строка 39 · prototype

```
UE_API void UE::MeshPartition::UWeightUtilityModifier::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0264.md#sym-263659)

<a id="sym-265583"></a>

## UE::MeshPartition::TestUtils::ShouldUpdateReferenceAssets

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 34 · prototype

```
bool UE::MeshPartition::TestUtils::ShouldUpdateReferenceAssets()
```

[Разбор связанной реализации](symbols-0265.md#sym-264183)

<a id="sym-265584"></a>

## UE::MeshPartition::TestUtils::CreateTestMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 39 · prototype

```
AMeshPartition * UE::MeshPartition::TestUtils::CreateTestMesh(UWorld * InWorld,int InWidth,int InHeight,int InWidthVertexCount,int InHeightVertexCount)
```

[Разбор связанной реализации](symbols-0265.md#sym-264184)

Комментарий исходника

```
Helper utility that creates a single base modifier plane mesh with specified worldspace width/height and vertex counts.
```

<a id="sym-265585"></a>

## UE::MeshPartition::TestUtils::CreateRectangleModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 53 · prototype

```
AActor * UE::MeshPartition::TestUtils::CreateRectangleModifier(UMeshPartitionEditorComponent * MeshPartitionEditorComponent,const double Width,const double Height,const int32 WidthVertexCount,const int32 HeightVertexCount,TArray<FBox> & OutBounds,const FTransform & Transform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0265.md#sym-264185)

Комментарий исходника

```
Creates a rectangular mesh modifier with specified complexity and transform

@param MeshPartitionEditorComponent	Component for affected MeshPartition
@param Width							Width of rectangle
@param Height							Height of rectangle
@param WidthVertexCount				Number of vertices along width of the rectangle
@param HeightVertexCount				Number of vertices along height of the rectangle
@param OutBounds						Array to store the resulting bounding box
@param Transform						World transform to apply to the modifier (defaults to identity)
@return								Pointer to the created actor
```

<a id="sym-265586"></a>

## UE::MeshPartition::TestUtils::CreatePatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 65 · prototype

```
UPatchModifier * UE::MeshPartition::TestUtils::CreatePatchModifier(AActor * PatchActor,AMeshPartition * MeshPartition,const FVector & ModifierWorldLocation,const float Priority=0.0)
```

[Разбор связанной реализации](symbols-0265.md#sym-264186)

Комментарий исходника

```
Creates Patch Modifier with specified world location and build priority

@param PatchActor				Modifier Actor
@param MeshPartition				Affected MeshPartition by modifier
@param ModifierWorldLocation		Location of the modifier actor
@param Priority					Build priority (Default = 0.0)
@return							Pointer to the created UPatchModifier
```

<a id="sym-265587"></a>

## UE::MeshPartition::TestUtils::CreateRemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 76 · prototype

```
URemeshModifier * UE::MeshPartition::TestUtils::CreateRemeshModifier(AActor * Actor,AMeshPartition * MeshPartition,const FVector & ModifierWorldLocation,const FVector3d & UnscaledCoverage)
```

[Разбор связанной реализации](symbols-0265.md#sym-264187)

Комментарий исходника

```
Creates Remesh modifier with specified Location and UnscaledCoverage property

@param Actor						Modifier's actor
@param MeshPartition				Affected MeshPartition
@param ModifierWorldLocation		Location of the modifier
@param UnscaledCoverage			Remesh Modifier's Unscaled Coverage property (Bounding box)
@return							Returns RemeshModifier
```

<a id="sym-265588"></a>

## UE::MeshPartition::TestUtils::CreateTestMeshSectioned

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 81 · prototype

```
AMeshPartition * UE::MeshPartition::TestUtils::CreateTestMeshSectioned(UWorld * InWorld,int InSectionCountX,int InSectionCountY,int InSectionWidth,int InSectionHeight,int InSectionWidthVertexCount,int InSectionHeightVertexCount)
```

[Разбор связанной реализации](symbols-0265.md#sym-264188)

Комментарий исходника

```
Helper utility that creates a multiple base modifier plane meshes with specified worldspace width/height and vertex counts.
```

<a id="sym-265589"></a>

## UE::MeshPartition::TestUtils::LoadMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 86 · prototype

```
bool UE::MeshPartition::TestUtils::LoadMeshes(TArray<TObjectPtr<UStaticMesh>> & OutMeshes,TArrayView<const TSoftObjectPtr<UStaticMesh>> InSoftPointers)
```

[Разбор связанной реализации](symbols-0265.md#sym-264189)

Комментарий исходника

```
Helper utility to load a bunch of soft object pointers to static meshes so we can test against their vertex data.
```

<a id="sym-265590"></a>

## UE::MeshPartition::TestUtils::LoadWorldPartitionRegion

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 95 · prototype

```
bool UE::MeshPartition::TestUtils::LoadWorldPartitionRegion(UWorld * InWorld,const FVector & InWorldBoxExtent=FVector (10000))
```

[Разбор связанной реализации](symbols-0265.md#sym-264190)

Комментарий исходника

```
Loads a region of partitioned world.

@param InWorld World pointer.
@param InWorldBoxExtent FVector extent for WorldBox that is to be loaded, defaults to 10k if unspecified.
@return true if the region was loaded successfully.
```

<a id="sym-265591"></a>

## UE::MeshPartition::TestUtils::CompareMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 101 · function

```
bool UE::MeshPartition::TestUtils::CompareMesh(const UStaticMesh * InExpected,const MeshType * InActual)
```

AST · строки 101–169

```
103 Если (InExpected == nullptr || !InExpected->IsMeshDescriptionValid(0))
105   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Failed to load expected mesh data")
106   Возвращает false
108 Объявляет — const FMeshDescription* ExpectedMeshDescription = InExpected->GetMeshDescription(0);
109 Вызывает check(ExpectedMeshDescription != nullptr)
111 Объявляет — const FVertexArray& ExpectedVertices = ExpectedMeshDescription->Vertices();
113 Если (ExpectedVertices.Num() != InActual->VertexCount())
115   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Vertex counts do not match between actual and expected mesh. Actual %d, Expected: %d", InActual->VertexCount(), ExpectedVertices.Num())
116   Возвращает false
119 Объявляет — TArray<FVector3f> ExpectedPositions;
120 Вызывает ExpectedPositions.Reserve(ExpectedVertices.Num())
121 Перебор — for (const FVertexID& VertexID : ExpectedVertices.GetElementIDs())
123   Объявляет — const int32 VertexIndex = VertexID.GetValue();
124   Вызывает ExpectedPositions.Add(ExpectedMeshDescription->GetVertexPosition(VertexID))
127 Объявляет — TArray<FVector3f> ActualPositions;
128 Вызывает ActualPositions.Reserve(InActual->VertexCount())
129 Перебор — for (int VertexID : InActual->VertexIndicesItr())
131   Вызывает ActualPositions.Add(FVector3f(InActual->GetVertex(VertexID)))
134 Объявляет — auto SortPredicate = [](const FVector3f& LHS, const FVector3f& RHS) { if (LHS.X < RHS.X) { return true; } else if (LHS.X == RHS.X) { if (LHS.Y < RHS.Y) { return true; } else if (LHS.Y == RHS.Y) { return LHS.Z < RHS.Z; } } return false; };
154 Вызывает Algo::Sort(ExpectedPositions, SortPredicate)
155 Вызывает Algo::Sort(ActualPositions, SortPredicate)
157 Цикл — for (int VertexIndex = 0; VertexIndex < ActualPositions.Num(); ++VertexIndex)
159   Объявляет — const FVector3f ActualPosition = ActualPositions[VertexIndex];
160   Объявляет — const FVector3f ExpectedPosition = ExpectedPositions[VertexIndex];
161   Если (!ActualPosition.Equals(ExpectedPosition, 1.e-2f))
163     Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Expected vertex position and actual vertex position differ: Actual %ls, Expected %ls", *ActualPosition.ToString(), *ExpectedPosition.ToString())
164     Возвращает false
168 Возвращает true
```

<a id="sym-265592"></a>

## UE::MeshPartition::TestUtils::CompareMesh::__anon803bfcf10102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 135 · function

```
UE::MeshPartition::TestUtils::CompareMesh::__anon803bfcf10102(const FVector3f& LHS, const FVector3f& RHS)
```

Лямбда AST · строки 135–152

```
134 Захват лямбды — []
136 Если (LHS.X < RHS.X)
138   Возвращает true
140 Иначе
140   Если (LHS.X == RHS.X)
142     Если (LHS.Y < RHS.Y)
144       Возвращает true
146     Иначе
146       Если (LHS.Y == RHS.Y)
148         Возвращает LHS.Z < RHS.Z
151 Возвращает false
```

<a id="sym-265593"></a>

## UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 179 · prototype

```
bool UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth(const UMeshPartitionEditorComponent * InMeshPartitionComponent,const TArray<FString> & InGroundTruthPaths,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0265.md#sym-264191)

Комментарий исходника

```
Helper function that validates generated mesh against ground truth mesh

@param InMeshPartitionComponent		MeshPartitionEditorComponent of an existing MeshPartition
@param InGroundTruthPaths			Array of paths for ground truth meshes
@param OutErrorMessage				Error message, if failure was found
@return								True if validation passed, False if there was a failure
```

<a id="sym-265594"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 191 · prototype

```
bool UE::MeshPartition::TestUtils::CreateOrUpdateReference(const UMeshPartitionEditorComponent * MeshPartitionComponent,const FString & ReferencePackage,const TArray<FString> & ReferenceMeshNames,const FString & TestName)
```

[Разбор связанной реализации](symbols-0265.md#sym-264193)

Комментарий исходника

```
Helper function that creates or updates the ground truth mesh using the generated mesh

@param MeshPartitionComponent		MeshPartitionEditorComponent of an existing MeshPartition
@param ReferencePackage				Package containing the reference meshes
@param ReferenceMeshNames			Array of names for reference meshes stored in the package
@param TestName						Name of the test this function is being called from for logging purposes.
@return								True if ground truth creation/update was successful, False if there was a failure
```

<a id="sym-265595"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 203 · function

```
UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride(const TCHAR * InName,const TCHAR * NewValue,const EConsoleVariableFlags SetBy=ECVF_SetByTemp)
```

AST · строки 203–216

```
204 Инициализирует — : CVar(IConsoleManager::Get().FindConsoleVariable(InName)) , SetByPriority(SetBy)
207 Если (CVar)
209   Записывает в OriginalValue значение CVar->GetString()
210   Вызывает CVar->Set(NewValue, SetBy)
212 Иначе
214   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "FScopedCVarOverride: CVar '%ls' not found.", InName)
```

<a id="sym-265596"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::~FScopedCVarOverride

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 218 · function

```
UE::MeshPartition::TestUtils::FScopedCVarOverride::~FScopedCVarOverride()
```

AST · строки 218–224

```
220 Если (CVar)
222   Вызывает CVar->Set(*OriginalValue, SetByPriority)
```

<a id="sym-265597"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 227 · prototype

```
UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride(const FScopedCVarOverride &)
```

Явное объявление · строки 227–227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-265598"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 228 · prototype

```
FScopedCVarOverride & UE::MeshPartition::TestUtils::FScopedCVarOverride::operator =(const FScopedCVarOverride &)
```

Явное объявление · строки 228–228

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-265599"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 229 · prototype

```
UE::MeshPartition::TestUtils::FScopedCVarOverride::FScopedCVarOverride(FScopedCVarOverride &&)
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-265600"></a>

## UE::MeshPartition::TestUtils::FScopedCVarOverride::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/Test/MeshPartitionTestUtils.h, строка 230 · prototype

```
FScopedCVarOverride & UE::MeshPartition::TestUtils::FScopedCVarOverride::operator =(FScopedCVarOverride &&)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-265601"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 40 · prototype

```
ENUM_RANGE_BY_COUNT(UE::MeshPartition::EMeshPartitionReuseMode,UE::MeshPartition::EMeshPartitionReuseMode::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

Комментарий исходника

```
ENUM_RANGE_BY_COUNT defines a symbol that needs to be declared in the global namespace.
```

<a id="sym-265602"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::FModifierGroupTask::FModifierGroupTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 120 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::FModifierGroupTask::FModifierGroupTask(UE::MeshPartition::FModifierGroup && InModifierGroup,const MeshPartition::FBuilderSettings & InBuilderSettings,const MeshPartition::FCompiledSectionBuildInfo & InBuildInfo,const MeshPartition::FCompiledSectionBuildVariant & InBuildVariant,UMeshPartitionEditorComponent * InMeshPartitionEditorComponent,UWorldPartitionMeshPartitionBuilder & InWorldPartitionMeshPartitionBuilder,TArrayView<const FCompiledSectionDescriptor> InOldCompiledSectionDescriptors)
```

AST · строки 120–128

```
121 Инициализирует — : ModifierGroup(MoveTemp(InModifierGroup)) , BuilderSettings(InBuilderSettings) , BuildInfo(InBuildInfo) , BuildVariant(InBuildVariant) , MeshPartitionEditorComponent(InMeshPartitionEditorComponent) , WorldPartitionMeshPartitionBuilder(InWorldPartitionMeshPartitionBuilder) , OldCompiledSectionDescriptors(InOldCompiledSectionDescriptors)
128 Пустое тело функции.
```

<a id="sym-265603"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::FModifierGroupTask::FModifierGroupTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 130 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::FModifierGroupTask::FModifierGroupTask(const UE::MeshPartition::FModifierGroup & InModifierGroup,const MeshPartition::FBuilderSettings & InBuilderSettings,const MeshPartition::FCompiledSectionBuildInfo & InBuildInfo,const MeshPartition::FCompiledSectionBuildVariant & InBuildVariant,UMeshPartitionEditorComponent * InMeshPartitionEditorComponent,UWorldPartitionMeshPartitionBuilder & InWorldPartitionMeshPartitionBuilder,TArrayView<const FCompiledSectionDescriptor> InOldCompiledSectionDescriptors)
```

AST · строки 130–138

```
131 Инициализирует — : ModifierGroup(InModifierGroup) , BuilderSettings(InBuilderSettings) , BuildInfo(InBuildInfo) , BuildVariant(InBuildVariant) , MeshPartitionEditorComponent(InMeshPartitionEditorComponent) , WorldPartitionMeshPartitionBuilder(InWorldPartitionMeshPartitionBuilder) , OldCompiledSectionDescriptors(InOldCompiledSectionDescriptors)
138 Пустое тело функции.
```

<a id="sym-265604"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RequiresCommandletRendering

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 143 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-265605"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GetLoadingMode

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 144 · function

```
ELoadingMode UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GetLoadingMode() const
```

AST · строки 144–144

```
144 Возвращает ELoadingMode::Custom
```

<a id="sym-265606"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::PreRun

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 145 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0265.md#sym-264272)

<a id="sym-265607"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 146 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & InPackageHelper)
```

[Разбор связанной реализации](symbols-0265.md#sym-264273)

<a id="sym-265608"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanProcessNonPartitionedWorlds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 147 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-265609"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanBuildMeshPartitions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 150 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanBuildMeshPartitions(const UWorld * InWorld,FName InBuildOption)
```

[Разбор связанной реализации](symbols-0265.md#sym-264277)

<a id="sym-265610"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 151 · prototype

```
EEditorBuildResult UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions(UWorld * InWorld,EMeshPartitionReuseMode ReuseMode)
```

[Разбор связанной реализации](symbols-0265.md#sym-264278)

<a id="sym-265611"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 157 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition(const AMeshPartition * InMeshPartition,const FGuid & BuildKey,UE::MeshPartition::FModifierDescriptorCache & DescriptorCache,FSourceControlHelper & InSourceControlHelper)
```

Комментарий исходника

```
Build a MeshPartition
```

<a id="sym-265612"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 166 · prototype

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks(TIndirectArray<FModifierGroupTask> & InModifierGroupTasks,UWorld * InWorld,const AMeshPartition * InMeshPartition,FSourceControlHelper & InSourceControlHelper)
```

[Разбор связанной реализации](symbols-0265.md#sym-264283)

Комментарий исходника

```
Executes and manages all modifier group tasks upon completion.
@Param InModifierGroupTasks The modifier group tasks to execute.
@param InWorld The current world.
@param InMeshPartition The AMeshPartition the modifiers belong to.
@param InSourceControlHelper A helper for saving and source control operations.
```

<a id="sym-265613"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 173 · prototype

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors(const AMeshPartition * InMeshPartition,FModifierGroupTask & InModifierGroupTask)
```

[Разбор связанной реализации](symbols-0265.md#sym-264288)

Комментарий исходника

```
Loads the modifier owners. Populating the lookup table and refcounting the loaded modifier owners.
@param InMeshPartition The AMeshPartition the modifiers belong to.
@param InModifierGroupTask The ModifierGroupTask that needs processing.
```

<a id="sym-265614"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::AssignSectionToPlatformDataLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 175 · prototype

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::AssignSectionToPlatformDataLayers(MeshPartition::ACompiledSection * InCompiledSection) const
```

[Разбор связанной реализации](symbols-0265.md#sym-264291)

<a id="sym-265615"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 183 · prototype

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes(FModifierGroupTask & InOutTask,IAssetRegistry & AssetRegistry)
```

[Разбор связанной реализации](symbols-0265.md#sym-264280)

Комментарий исходника

```
Gather the set of all package dependencies from the modifiers in the ModifierGroup.
@param AssetRegistry the asset registry we use to track recursive dependencies.  Must be up to date before calling this function for correct results.
@param ModifierGroup the modifier group to gather dependencies from
@return An array of package names for packages containing dependencies of the modifier group, sorted in a deterministic order.
```

<a id="sym-265616"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 191 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages(const TArray<UPackage * > & PackagesToSave,FSourceControlHelper & InSourceControlHelper)
```

[Разбор связанной реализации](symbols-0265.md#sym-264292)

Комментарий исходника

```
Helper to save a package.
@param PackagesToSave The package to save.
@param InSourceControlHelper A helper for saving and source control operations.
@return
```

<a id="sym-265617"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 199 · prototype

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage(UWorld * InWorld,FSourceControlHelper & InSourceControlHelper,FModifierGroupTask & InModifierGroupTask)
```

[Разбор связанной реализации](symbols-0265.md#sym-264294)

Комментарий исходника

```
Waits for all compilable before saving and cleaning resources if memory is needed and the resources are not needed anymore.
@param InWorld The current world.
@param InSourceControlHelper A helper for saving and source control operations.
@param InModifierGroupTask The ModifierGroupTask that needs saving.
```

<a id="sym-265618"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SubmitToSourceControl

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/WorldPartitionMeshPartitionBuilder.h, строка 201 · prototype

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SubmitToSourceControl(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0265.md#sym-264296)

<a id="sym-265619"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogMegaMeshEditorUI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-265620"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 42 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::StartupModule()
```

AST · строки 42–60

```
44 Вызывает FMegaMeshEditorUIStyle::Initialize()
46 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMegaMeshEditorUIModule::OnPostEngineInit)
48 Записывает в bHasRegisteredTabSpawners значение false
49 Вызывает RegisterTabSpawners(nullptr)
51 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
52 Записывает в ScalabilityMenuExtender значение MakeShared<FExtender>()
54 Вызывает ScalabilityMenuExtender->AddMenuExtension("PerformanceAndScalability", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FMegaMeshEditorUIModule::AddScalabilitySubMenu))
59 Вызывает LevelEditorModule.GetMenuExtensibilityManager()->AddExtender(ScalabilityMenuExtender)
```

<a id="sym-265621"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 62 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::ShutdownModule()
```

AST · строки 62–86

```
64 Если (ScalabilityMenuExtender.IsValid())
66   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
67   Вызывает LevelEditorModule.GetMenuExtensibilityManager()->RemoveExtender(ScalabilityMenuExtender)
70 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
72 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
73 Если (PropertyEditorModule)
75   Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
77     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
79   Перебор — for (FName PropertyName : PropertiesToUnregisterOnShutdown)
81     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(PropertyName)
85 Вызывает UnregisterTabSpawners()
```

<a id="sym-265622"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::OnPostEngineInit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 88 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::OnPostEngineInit()
```

Передаёт управление RegisterPropertyEditorCategories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RegisterPropertyEditorCategories()
```

<a id="sym-265623"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::RegisterPropertyEditorCategories

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 93 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::RegisterPropertyEditorCategories()
```

AST · строки 93–163

```
95 Объявляет — static const FName PropertyEditor("PropertyEditor");
96 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
98 Вызывает PropertyModule.RegisterCustomClassLayout("ProjectMeshLayersModifier", FOnGetDetailCustomizationInstance::CreateStatic(&FMegaMeshProjectSculptLayersModifierDetails::MakeInstance))
100 Вызывает ClassesToUnregisterOnShutdown.Add(MeshPartition::UProjectMeshLayersModifier::StaticClass()->GetFName())
102 Вызывает PropertyModule.RegisterCustomClassLayout("TexturePatchModifier", FOnGetDetailCustomizationInstance::CreateStatic(&FMegaMeshTexturePatchDetails::MakeInstance))
104 Вызывает ClassesToUnregisterOnShutdown.Add(MeshPartition::UTexturePatchModifier::StaticClass()->GetFName())
106 Вызывает PropertyModule.RegisterCustomClassLayout("SplineModifier", FOnGetDetailCustomizationInstance::CreateStatic(&FSplineSoftObjectPointerDetails::MakeInstance))
108 Вызывает ClassesToUnregisterOnShutdown.Add(MeshPartition::USplineModifier::StaticClass()->GetFName())
110 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(MeshPartition::FChannelName::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance))
112 Вызывает PropertiesToUnregisterOnShutdown.Add(MeshPartition::FChannelName::StaticStruct()->GetFName())
114 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(MeshPartition::FPriorityLayerName::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance))
116 Вызывает PropertiesToUnregisterOnShutdown.Add(MeshPartition::FPriorityLayerName::StaticStruct()->GetFName())
121 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("ModifierComponent", "MeshPartition", LOCTEXT("MeshPartition", "Mesh Partition"));
123 Вызывает Section->AddCategory("Modifier")
124 Вызывает Section->AddCategory("ModifierSettings")
125 Вызывает Section->AddCategory("Advanced")
126 Вызывает Section->AddCategory("Visualization")
127 Вызывает Section->AddCategory("Extent")
128 Вызывает Section->AddCategory("Transform")
129 Вызывает Section->AddCategory("Tags")
131 Вызывает Section->AddCategory("AdaptiveTessellation")
132 Вызывает Section->AddCategory("AlphaBlending")
133 Вызывает Section->AddCategory("AttributeWeights")
134 Вызывает Section->AddCategory("Boolean")
135 Вызывает Section->AddCategory("Channels")
136 Вызывает Section->AddCategory("Coverage")
137 Вызывает Section->AddCategory("CurveAdjustment")
138 Вызывает Section->AddCategory("DensityWeightChannel")
139 Вызывает Section->AddCategory("EdgeFalloff")
140 Вызывает Section->AddCategory("Falloff")
141 Вызывает Section->AddCategory("HeightDisplacement")
142 Вызывает Section->AddCategory("Instance")
143 Вызывает Section->AddCategory("Interior")
144 Вызывает Section->AddCategory("Interpolation")
145 Вызывает Section->AddCategory("Lattice")
146 Вызывает Section->AddCategory("Mesh")
147 Вызывает Section->AddCategory("MeshLayers")
148 Вызывает Section->AddCategory("Noise")
149 Вызывает Section->AddCategory("NoiseTransform")
150 Вызывает Section->AddCategory("Patch")
151 Вызывает Section->AddCategory("Profile")
152 Вызывает Section->AddCategory("Projection")
153 Вызывает Section->AddCategory("Remesh")
154 Вызывает Section->AddCategory("RemeshOperation")
155 Вызывает Section->AddCategory("Settings")
156 Вызывает Section->AddCategory("Spline")
157 Вызывает Section->AddCategory("Tessellate")
158 Вызывает Section->AddCategory("Visualize")
159 Вызывает Section->AddCategory("Weight")
160 Вызывает Section->AddCategory("WeightAttribute")
161 Вызывает Section->AddCategory("WeightChannels")
```

<a id="sym-265624"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::RegisterTabSpawners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 165 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

AST · строки 165–185

```
167 Если (bHasRegisteredTabSpawners)
169   Вызывает UnregisterTabSpawners()
172 Объявляет — FTabSpawnerEntry& MegaMeshSettingsSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner("MeshPartitionOutliner", FOnSpawnTab::CreateRaw(this, &FMegaMeshEditorUIModule::MakeMegaMeshSettingsTab)) .SetDisplayName(LOCTEXT("MeshPartitionEditorMeshPartitionOutlinerTitle", "Mesh Partition Outliner")) .SetTooltipText(LOCTEXT("MeshPartitionEditorMeshPartitionOutlinerTooltipText", "Open the Mesh Partition Outliner tab, which allows control over Mesh Partition processing layers and modifier visuals.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsMiscCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.LandscapeComponent"));
179 Если (WorkspaceGroup.IsValid())
181   Вызывает MegaMeshSettingsSpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
184 Записывает в bHasRegisteredTabSpawners значение true
```

<a id="sym-265625"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::UnregisterTabSpawners

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 187 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::UnregisterTabSpawners()
```

AST · строки 187–192

```
189 Записывает в bHasRegisteredTabSpawners значение false
191 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("MeshPartitionOutliner")
```

<a id="sym-265626"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::MakeMegaMeshSettingsTab

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 194 · function

```
TSharedRef<SDockTab> UE::MeshPartition::FMegaMeshEditorUIModule::MakeMegaMeshSettingsTab(const FSpawnTabArgs &)
```

AST · строки 194–200

```
196 Объявляет — TSharedRef<SDockTab> WidgetReflectorTab = SNew(SDockTab) .TabRole(NomadTab);
198 Вызывает WidgetReflectorTab->SetContent(GetMegaMeshSettings(WidgetReflectorTab))
199 Возвращает WidgetReflectorTab
```

<a id="sym-265627"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::GetMegaMeshSettings

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 202 · function

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::GetMegaMeshSettings(const TSharedRef<SDockTab> & InParentTab)
```

AST · строки 202–213

```
204 Объявляет — TSharedPtr<SMegaMeshSettingsWidget> MegaMeshSettings = MegaMeshSettingsPtr.Pin();
206 Если (!MegaMeshSettings.IsValid())
208   Записывает в MegaMeshSettings значение SNew(SMegaMeshSettingsWidget)
209   Записывает в MegaMeshSettingsPtr значение MegaMeshSettings
212 Возвращает MegaMeshSettings.ToSharedRef()
```

<a id="sym-265628"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::AddScalabilitySubMenu

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 215 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::AddScalabilitySubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 215–220

```
217 Вызывает InMenuBuilder.AddSubMenu(LOCTEXT("MegaMeshScalability", "Mesh Partition Scalability"), LOCTEXT("MegaMeshScalability_Tooltip", "Mesh Partition Scalability settings"), FNewMenuDelegate::CreateRaw(this, &FMegaMeshEditorUIModule::FillScalabilitySubmenu))
```

<a id="sym-265629"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::FillScalabilitySubmenu

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 222 · function

```
void UE::MeshPartition::FMegaMeshEditorUIModule::FillScalabilitySubmenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 222–245

```
224 Вызывает InMenuBuilder.BeginSection(NAME_None, LOCTEXT("MegaMeshPreviewSectionScalabilitySettings", "Preview Section Simplification"))
226 Вызывает InMenuBuilder.AddWidget(CreateEnablePreviewSectionSimplificationWidget(), LOCTEXT("MegaMeshScalabilityEnablePreviewSectionSimplification", "Enable"), true, true, LOCTEXT("MegaMeshScalabilityEnablePreviewSectionSimplification_Tooltip", "Enables PreviewSection Simplification."))
232 Вызывает InMenuBuilder.AddWidget(CreatePreviewSectionSimplificationEdgeLengthWidget(), LOCTEXT("MegaMeshScalabilityPreviewSectionSimplificationEdgeLength", "Edge Length"), true, true, LOCTEXT("MegaMeshScalabilityPreviewSectionSimplificationEdgeLength_Tooltip", "Target Edge Length after simplification."))
238 Вызывает InMenuBuilder.AddWidget(CreatePreviewSectionSimplificationMinVertexNumberWidget(), LOCTEXT("MegaMeshScalabilityPreviewSectionSimplificationMinVertexNumber", "Min Vertex Number"), true, true, LOCTEXT("MegaMeshScalabilityPreviewSectionSimplificationMinVertexNumber_Tooltip", "Min Vertex Number needed for the simplification to affect preview sections."))
244 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-265630"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 247 · function

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget()
```

AST · строки 247–268

```
249 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SCheckBox) .IsChecked_Lambda([]() { return CVarMegaMeshEnablePreviewSimplification->GetBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](const ECheckBoxState NewState) { const bool bEnabled = NewState == ECheckBoxState::Checked; CVarMegaMeshEnablePreviewSimplification->Set(bEnabled); }) ] ]
```

<a id="sym-265631"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget::__anona7c544510102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 258 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget::__anona7c544510102()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — []
259 Возвращает CVarMegaMeshEnablePreviewSimplification->GetBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-265632"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget::__anona7c544510202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 262 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreateEnablePreviewSectionSimplificationWidget::__anona7c544510202(const ECheckBoxState NewState)
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — []
263 Объявляет — const bool bEnabled = NewState == ECheckBoxState::Checked;
264 Вызывает CVarMegaMeshEnablePreviewSimplification->Set(bEnabled)
```

<a id="sym-265633"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 270 · function

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget()
```

AST · строки 270–303

```
272 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) .IsEnabled_Lambda([]() { return CVarMegaMeshEnablePreviewSimplification->GetBool(); }) [ SNew(SBorder) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) //todo(luc.eygasier): define these values somewhere, probably project settings. .MinSliderValue(0.1) .MaxSliderValue(100) .Value_Lambda([]() { return CVarMegaMeshPreviewSimplificationEdgeLength->GetFloat(); }) .OnValueChanged_Lambda([](const float NewValue) { CVarMegaMeshPreviewSimplificationEdgeLength->Set(NewValue); }) ] ] ]
```

<a id="sym-265634"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 279 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510302()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — []
280 Возвращает CVarMegaMeshEnablePreviewSimplification->GetBool()
```

<a id="sym-265635"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 293 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510402()
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — []
294 Возвращает CVarMegaMeshPreviewSimplificationEdgeLength->GetFloat()
```

<a id="sym-265636"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 297 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationEdgeLengthWidget::__anona7c544510502(const float NewValue)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Вызывает CVarMegaMeshPreviewSimplificationEdgeLength->Set(NewValue)
```

<a id="sym-265637"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 305 · function

```
TSharedRef<SWidget> UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget()
```

AST · строки 305–338

```
307 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) .IsEnabled_Lambda([]() { return CVarMegaMeshEnablePreviewSimplification->GetBool(); }) [ SNew(SBorder) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<int32>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) //todo(luc.eygasier): define these values somewhere, probably project settings. .MinSliderValue(1) .MaxSliderValue(5000000) .Value_Lambda([]() { return CVarMegaMeshPreviewSimplificationMinVertexNumber->GetInt(); }) .OnValueChanged_Lambda([](const int32 NewValue) { CVarMegaMeshPreviewSimplificationMinVertexNumber->Set(NewValue); }) ] ] ]
```

<a id="sym-265638"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 314 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510602()
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — []
315 Возвращает CVarMegaMeshEnablePreviewSimplification->GetBool()
```

<a id="sym-265639"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 328 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510702()
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Возвращает CVarMegaMeshPreviewSimplificationMinVertexNumber->GetInt()
```

<a id="sym-265640"></a>

## UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIModule.cpp, строка 332 · function

```
UE::MeshPartition::FMegaMeshEditorUIModule::CreatePreviewSectionSimplificationMinVertexNumberWidget::__anona7c544510802(const int32 NewValue)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — []
333 Вызывает CVarMegaMeshPreviewSimplificationMinVertexNumber->Set(NewValue)
```

<a id="sym-265641"></a>

## FMegaMeshEditorUIStyle::InContent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 25 · function

```
FString FMegaMeshEditorUIStyle::InContent(const FString & InRelativePath,const ANSICHAR * InExtension)
```

AST · строки 25–29

```
27 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MeshPartition"))->GetContentDir();
28 Возвращает (ContentDir / InRelativePath) + InExtension
```

<a id="sym-265642"></a>

## FMegaMeshEditorUIStyle::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 31 · function

```
void FMegaMeshEditorUIStyle::Initialize()
```

AST · строки 31–38

```
33 Если (!StyleInstance.IsValid())
35   Записывает в StyleInstance значение Create()
36   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-265643"></a>

## FMegaMeshEditorUIStyle::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 40 · function

```
void FMegaMeshEditorUIStyle::Shutdown()
```

AST · строки 40–45

```
42 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
43 Вызывает ensure(StyleInstance.IsUnique())
44 Вызывает StyleInstance.Reset()
```

<a id="sym-265644"></a>

## FMegaMeshEditorUIStyle::GetStyleSetName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 47 · function

```
FName FMegaMeshEditorUIStyle::GetStyleSetName()
```

AST · строки 47–51

```
49 Объявляет — static FName StyleSetName(TEXT("MegaMeshEditorUIStyle"));
50 Возвращает StyleSetName
```

<a id="sym-265645"></a>

## FMegaMeshEditorUIStyle::Create

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 60 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FSlateStyleSet> FMegaMeshEditorUIStyle::Create()
```

AST · строки 60–167

```
62 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet(GetStyleSetName()));
63 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("MeshPartition"))->GetContentDir())
64 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
66 Вызывает Style->Set("MeshPartition.ViewportToolBar", new SVG_PLUGIN_BRUSH("Icons/ModelingSphere", Icon16x16))
68 Вызывает Style->Set("MeshPartitionDefinition", new SVG_PLUGIN_BRUSH("Icons/ModelingSphere", Icon16x16))
71 Объявляет — static const FCheckBoxStyle VisibilityToggleStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(SVG_PLUGIN_BRUSH("Icons/NoVisibility", Icon20x20)) .SetUncheckedHoveredImage(SVG_PLUGIN_BRUSH("Icons/NoVisibility", Icon20x20)) .SetUncheckedPressedImage(SVG_PLUGIN_BRUSH("Icons/NoVisibility", Icon20x20)) .SetCheckedImage(SVG_PLUGIN_BRUSH("Icons/Visibility", Icon20x20)) .SetCheckedHoveredImage(SVG_PLUGIN_BRUSH("Icons/Visibility", Icon20x20)) .SetCheckedPressedImage(SVG_PLUGIN_BRUSH("Icons/Visibility", Icon20x20));
79 Вызывает Style->Set("VisibilityToggleStyle", VisibilityToggleStyle)
81 Объявляет — FSlateColor SelectorColor = FAppStyle::GetSlateColor("SelectorColor");
82 Объявляет — FSlateColor SelectionColor = FAppStyle::GetSlateColor("SelectionColor");
83 Объявляет — FSlateColor SelectionColor_Inactive = FAppStyle::GetSlateColor("SelectionColor_Inactive");
84 Объявляет — FSlateColor SelectionColor_Pressed = FAppStyle::GetSlateColor("SelectionColor_Pressed");
86 Вызывает Style->Set("AutoVisibleIcon16x", new SVG_PLUGIN_BRUSH("Icons/visible_secondary", Icon16x16))
87 Вызывает Style->Set("AutoVisibleHighlightIcon16x", new SVG_PLUGIN_BRUSH("Icons/visible_secondary", Icon16x16))
88 Вызывает Style->Set("VisibleIcon16x", new SVG_PLUGIN_BRUSH("Icons/visible", Icon16x16))
89 Вызывает Style->Set("VisibleHighlightIcon16x", new SVG_PLUGIN_BRUSH("Icons/visible", Icon16x16))
90 Вызывает Style->Set("NotVisibleIcon16x", new SVG_PLUGIN_BRUSH("Icons/hidden", Icon16x16))
91 Вызывает Style->Set("NotVisibleHighlightIcon16x", new SVG_PLUGIN_BRUSH("Icons/hidden", Icon16x16))
93 Вызывает Style->Set("BuildToHeader", new SVG_PLUGIN_BRUSH("Icons/BuildToHeader", Icon16x16))
94 Вызывает Style->Set("BoundingBoxHeader", new SVG_PLUGIN_BRUSH("Icons/ModifierBounds_16", Icon16x16))
96 Вызывает Style->Set("VisibleAutoColor", FSlateColor(FLinearColor::Yellow))
97 Вызывает Style->Set("VisibleColor", FSlateColor(FLinearColor::Green))
98 Вызывает Style->Set("HiddenColor", FSlateColor(FLinearColor::Red))
100 Вызывает Style->Set("BlackBorderFillBrush", new FSlateColorBrush(FStyleColors::Panel))
101 Вызывает Style->Set("BuildCostToolTipTitle", new FSlateColorBrush(FStyleColors::Header))
103 Вызывает Style->Set("BuildCostLow", new SVG_PLUGIN_BRUSH("Icons/BuildCostLow", Icon16x16))
104 Вызывает Style->Set("BuildCostMedium", new SVG_PLUGIN_BRUSH("Icons/BuildCostMedium", Icon16x16))
105 Вызывает Style->Set("BuildCostHigh", new SVG_PLUGIN_BRUSH("Icons/BuildCostHigh", Icon16x16))
106 Вызывает Style->Set("BuildCostAggregate", new SVG_PLUGIN_BRUSH("Icons/BuildTo_Circle", Icon16x16))
108 Объявляет — auto SetModifierIcon = [&Style](const FName PropertyName, const FString& RelativePath) { const FString PropertyNameStr = PropertyName.ToString(); const FName ClassIconName("ClassIcon." + PropertyNameStr); const FName ClassThumbnailName("ClassThumbnail." + PropertyNameStr); Style->Set(PropertyName, new SVG_PLUGIN_BRUSH(RelativePath, Icon16x16)); Style->Set(ClassIconName, new SVG_PLUGIN_BRUSH(RelativePath, Icon16x16)); Style->Set(ClassThumbnailName, new SVG_PLUGIN_BRUSH(RelativePath, Icon64x64)); };
118 Вызывает SetModifierIcon("BooleanModifier", "Icons/ModifierBoolean_16")
119 Вызывает SetModifierIcon("NoiseModifier", "Icons/ModifierNoise_16")
120 Вызывает SetModifierIcon("PatchModifier", "Icons/ModifierPatch_16")
121 Вызывает SetModifierIcon("InstancedPatchModifier", "Icons/ModifierPatchInstance_16")
122 Вызывает SetModifierIcon("SplineModifier", "Icons/ModifierPath_16")
123 Вызывает SetModifierIcon("MeshProjectModifier", "Icons/ModifierProjection_16")
124 Вызывает SetModifierIcon("RemeshModifier", "Icons/ModifierRemesh_16")
125 Вызывает SetModifierIcon("ProjectMeshLayersModifier", "Icons/ModifierSculpt_16")
126 Вызывает SetModifierIcon("TexturePatchModifier", "Icons/ModifierTexturePatch_16")
127 Вызывает SetModifierIcon("LatticeModifier", "Icons/ModifierLattice_16")
132 Вызывает Style->Set("BuildTo_Disabled", new SVG_PLUGIN_BRUSH("Icons/BuildTo_CircleHidden", Icon16x16))
133 Вызывает Style->Set("BuildTo_Target", new SVG_PLUGIN_BRUSH("Icons/BuildTo_Circle", Icon16x16))
134 Вызывает Style->Set("BuildTo_Layer_Auto", new SVG_PLUGIN_BRUSH("Icons/BuildTo_UpDown_Slim", Icon16x16))
135 Вызывает Style->Set("BuildTo_Layer_Targeted", new SVG_PLUGIN_BRUSH("Icons/BuildTo_CircleDown", Icon16x16))
136 Вызывает Style->Set("BuildTo_Modifier_Auto", new SVG_PLUGIN_BRUSH("Icons/BuildTo_UpDown_Slim", Icon16x16))
137 Вызывает Style->Set("BuildTo_Modifier_Targeted", new SVG_PLUGIN_BRUSH("Icons/BuildTo_CircleDown_Slim", Icon16x16))
143 Объявляет — FToolBarStyle FilterToolBar = FToolBarStyle(FAppStyle::GetWidgetStyle<FToolBarStyle>("SlimToolBar")) .SetBackground(FSlateNoResource()) .SetLabelPadding(FMargin(0)) .SetComboButtonPadding(FMargin(0)) .SetBlockPadding(FMargin(3, 0)) .SetIndentedBlockPadding(FMargin(0)) .SetBackgroundPadding(FMargin(0)) .SetButtonPadding(FMargin(0)) .SetCheckBoxPadding(FMargin(0)) .SetSeparatorBrush(FSlateNoResource()) .SetSeparatorPadding(FMargin(0));
155 Вызывает Style->Set("OutlinerToolbar", FilterToolBar)
157 Вызывает Style->Set("OutlinerButton", FButtonStyle(FAppStyle::GetWidgetStyle<FButtonStyle>("Button")) .SetNormal(FSlateNoResource()) .SetHovered(BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, SelectionColor)) .SetPressed(BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, SelectionColor_Pressed)) .SetDisabled(FSlateNoResource()) .SetNormalPadding(FMargin(0, 0)) .SetPressedPadding(FMargin(0, 0)) )
166 Возвращает Style
```

<a id="sym-265646"></a>

## FMegaMeshEditorUIStyle::Create::__anon716c371c0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 109 · function

```
FMegaMeshEditorUIStyle::Create::__anon716c371c0102(const FName PropertyName, const FString& RelativePath)
```

Лямбда AST · строки 109–116

```
108 Захват лямбды — [&Style]
110 Объявляет — const FString PropertyNameStr = PropertyName.ToString();
111 Объявляет — const FName ClassIconName("ClassIcon." + PropertyNameStr);
112 Объявляет — const FName ClassThumbnailName("ClassThumbnail." + PropertyNameStr);
113 Вызывает Style->Set(PropertyName, new SVG_PLUGIN_BRUSH(RelativePath, Icon16x16))
114 Вызывает Style->Set(ClassIconName, new SVG_PLUGIN_BRUSH(RelativePath, Icon16x16))
115 Вызывает Style->Set(ClassThumbnailName, new SVG_PLUGIN_BRUSH(RelativePath, Icon64x64))
```

<a id="sym-265647"></a>

## FMegaMeshEditorUIStyle::ReloadTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 170 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMegaMeshEditorUIStyle::ReloadTextures()
```

AST · строки 170–176

```
172 Если (FSlateApplication::IsInitialized())
174   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-265648"></a>

## FMegaMeshEditorUIStyle::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.cpp, строка 178 · function

```
TSharedRef<ISlateStyle> FMegaMeshEditorUIStyle::Get()
```

Возвращает результат StyleInstance.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает StyleInstance.ToSharedRef()
```

<a id="sym-265649"></a>

## FMegaMeshEditorUIStyle::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 12 · prototype

```
void FMegaMeshEditorUIStyle::Initialize()
```

[Разбор связанной реализации](symbols-0266.md#sym-265642)

<a id="sym-265650"></a>

## FMegaMeshEditorUIStyle::Shutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 13 · prototype

```
void FMegaMeshEditorUIStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0266.md#sym-265643)

<a id="sym-265651"></a>

## FMegaMeshEditorUIStyle::ReloadTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 16 · prototype

```
void FMegaMeshEditorUIStyle::ReloadTextures()
```

Комментарий исходника

```
Reloads textures used by slate renderer
```

<a id="sym-265652"></a>

## FMegaMeshEditorUIStyle::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 19 · prototype

```
TSharedRef<ISlateStyle> FMegaMeshEditorUIStyle::Get()
```

[Разбор связанной реализации](symbols-0266.md#sym-265648)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-265653"></a>

## FMegaMeshEditorUIStyle::GetStyleSetName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 21 · prototype

```
FName FMegaMeshEditorUIStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0266.md#sym-265644)

<a id="sym-265654"></a>

## FMegaMeshEditorUIStyle::Create

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 24 · prototype

```
TSharedRef<class FSlateStyleSet> FMegaMeshEditorUIStyle::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-265655"></a>

## FMegaMeshEditorUIStyle::InContent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionEditorUIStyle.h, строка 25 · prototype

```
FString FMegaMeshEditorUIStyle::InContent(const FString & InRelativePath,const ANSICHAR * InExtension)
```

[Разбор связанной реализации](symbols-0266.md#sym-265641)

<a id="sym-265656"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::FMegaMeshProjectSculptLayersModifierDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 36 · function

```
UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::FMegaMeshProjectSculptLayersModifierDetails()
```

AST · строки 36–37

```
37 Инициализирует — : Controller(MakeShared<FSculptLayersModifiersController>())
37 Пустое тело функции.
```

<a id="sym-265657"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 39 · function

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMegaMeshProjectSculptLayersModifierDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MakeShareable(new FMegaMeshProjectSculptLayersModifierDetails)
```

<a id="sym-265658"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::~FMegaMeshProjectSculptLayersModifierDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 44 · function

```
UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::~FMegaMeshProjectSculptLayersModifierDetails()
```

AST · строки 44–50

```
46 Если (Modifier.IsValid())
48   Вызывает Modifier.Get()->OnMeshLayersPanelRequestRebuild.Remove(ModifierUpdatesHandle)
```

<a id="sym-265659"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 52 · function

```
void UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–81

```
54 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
55 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
56 Вызывает check(ObjectsBeingCustomized.Num() > 0)
57 Объявляет — MeshPartition::UProjectMeshLayersModifier* SLModifier = Cast<MeshPartition::UProjectMeshLayersModifier>(ObjectsBeingCustomized[0]);
58 Записывает в Modifier значение SLModifier
59 Вызывает Controller->SetProperties(SLModifier)
61 Объявляет — TSharedPtr<IPropertyHandle> LayerWeightsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(MeshPartition::UProjectMeshLayersModifier, LayerWeights), MeshPartition::UProjectMeshLayersModifier::StaticClass());
62 Вызывает ensure(LayerWeightsHandle->IsValidHandle())
64 Операция — DetailBuilder.EditDefaultProperty(LayerWeightsHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ SNew(SMeshLayersStack, Controller) .InAllowAddRemove(false) .InAllowReordering(false) ]
74 Объявляет — TWeakPtr<IMeshLayersController> WeakController = Controller;
75 Записывает в ModifierUpdatesHandle значение Modifier.Get()->OnMeshLayersPanelRequestRebuild.AddLambda([WeakController]() { if (TSharedPtr<IMeshLayersController> PinnedController = WeakController.Pin()) { PinnedController->RefreshLayersStackView(); } })
```

<a id="sym-265660"></a>

## UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails::__anon856b52940102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 75 · function

```
UE::MeshPartition::FMegaMeshProjectSculptLayersModifierDetails::CustomizeDetails::__anon856b52940102()
```

Лямбда AST · строки 75–80

```
75 Захват лямбды — [WeakController]
76 Если (TSharedPtr<IMeshLayersController> PinnedController = WeakController.Pin())
78   Вызывает PinnedController->RefreshLayersStackView()
```

<a id="sym-265661"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 87 · function

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FMegaMeshTexturePatchDetails::MakeInstance()
```

AST · строки 87–90

```
89 Возвращает MakeShareable(new FMegaMeshTexturePatchDetails())
```

<a id="sym-265662"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 94 · function

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 94–102

```
96 Вызывает ReparentHeightDisplacement(DetailBuilder)
97 Вызывает AddWeightChannelCopyButtons(DetailBuilder)
98 Вызывает AddTessellationCheckbox(DetailBuilder)
100 Вызывает DetailBuilder.GetDetailsViewSharedPtr()->InvalidateCachedState()
101 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-265663"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::ReparentHeightDisplacement

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 105 · function

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::ReparentHeightDisplacement(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 105–208

```
127 Объявляет — TSharedRef<IPropertyHandle> HeightChannelHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchModifier, HeightChannel));
130 Объявляет — IDetailCategoryBuilder& HeightCategory = DetailBuilder.EditCategory("HeightDisplacement");
133 Вызывает DetailBuilder.HideProperty(HeightChannelHandle)
135 Объявляет — UObject* HeightChannelObject = nullptr;
136 Вызывает HeightChannelHandle->GetValue(HeightChannelObject)
139 Если (HeightChannelObject)
142   Объявляет — TMap<FName, IDetailGroup*> CreatedGroups;
145   Объявляет — const TArray<FName> PriorityProperties = { GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchHeightEntry, TextureAsset), GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchHeightEntry, TextureChannelIndex) };
149   Объявляет — FName TextureAssetName = GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchHeightEntry, TextureAsset);
151   Перебор — for (const FName& PriotityPropertyName : PriorityProperties)
153     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = DetailBuilder.AddObjectPropertyData({ HeightChannelObject }, PriotityPropertyName);
154     Если (ChildHandle)
156       Вызывает HeightCategory.AddProperty(ChildHandle)
161   Цикл — for (TFieldIterator<FProperty> PropIt(HeightChannelObject->GetClass()); PropIt; ++PropIt)
163     Объявляет — FProperty* ChildProperty = *PropIt;
165     Если (!ensure(ChildProperty))
167       Переходит к следующей итерации — continue;
170     Если (PriorityProperties.Contains(ChildProperty->GetFName()))
173       Переходит к следующей итерации — continue;
176     Если (ChildProperty->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst))
178       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = DetailBuilder.AddObjectPropertyData({ HeightChannelObject }, ChildProperty->GetFName());
180       Если (!ChildHandle)
182         Переходит к следующей итерации — continue;
185       Объявляет — const FName InnerCategoryName = FObjectEditorUtils::GetCategoryFName(ChildProperty);
187       Если (InnerCategoryName.IsNone())
189         Вызывает HeightCategory.AddProperty(ChildHandle)
191       Иначе
194         Объявляет — IDetailGroup* InnerGroup = CreatedGroups.FindRef(InnerCategoryName);
196         Если (!InnerGroup)
198           Объявляет — FText InnerCategoryDisplay = FText::FromName(InnerCategoryName);
199           Записывает в InnerGroup значение &HeightCategory.AddGroup(InnerCategoryName, InnerCategoryDisplay)
200           Вызывает CreatedGroups.Add(InnerCategoryName, InnerGroup)
203         Вызывает InnerGroup->AddPropertyRow(ChildHandle.ToSharedRef())
```

<a id="sym-265664"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 210 · function

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 210–276

```
213 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
214 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
216 Если (ObjectsBeingCustomized.Num() == 1)
218   Если (MeshPartition::UTexturePatchModifier* Modifier = Cast<MeshPartition::UTexturePatchModifier>(ObjectsBeingCustomized[0].Get()))
220     Объявляет — IDetailCategoryBuilder& WeightChannelCategory = DetailBuilder.EditCategory("WeightChannels");
222     Вызывает WeightChannelCategory.AddProperty(GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchModifier, WeightChannels))
224     Операция — WeightChannelCategory.AddCustomRow(FText::FromString("CopyHeightSettingsButtons")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Copy from Height Channel")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(FText::FromString("Falloff")) .OnClicked_Lambda([Modifier]() { Modifier->MatchWeightFalloffsToHeight(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(FText::FromString("Alpha Blend")) .OnClicked_Lambda([Modifier]() { Modifier->MatchWeightAlphaBlendToHeight(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(FText::FromString("Curve")) .OnClicked_Lambda([Modifier]() { Modifier->MatchWeightCurveToHeight(); return FReply::Handled(); }) ] ]
```

<a id="sym-265665"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 242 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940202()
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [Modifier]
243 Вызывает Modifier->MatchWeightFalloffsToHeight()
244 Возвращает FReply::Handled()
```

<a id="sym-265666"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 255 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940302()
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [Modifier]
256 Вызывает Modifier->MatchWeightAlphaBlendToHeight()
257 Возвращает FReply::Handled()
```

<a id="sym-265667"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 268 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddWeightChannelCopyButtons::__anon856b52940402()
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [Modifier]
269 Вызывает Modifier->MatchWeightCurveToHeight()
270 Возвращает FReply::Handled()
```

<a id="sym-265668"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 279 · function

```
void UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 279–367

```
282 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
283 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
285 Если (ObjectsBeingCustomized.Num() == 1)
287   Если (MeshPartition::UTexturePatchModifier* Modifier = Cast<MeshPartition::UTexturePatchModifier>(ObjectsBeingCustomized[0].Get()))
289     Объявляет — IDetailCategoryBuilder& TessellationCategory = DetailBuilder.EditCategory("AdaptiveTessellation");
291     Записывает в TessellationModeProperty значение DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(MeshPartition::UTexturePatchModifier, TessellationMode))
294     Вызывает DetailBuilder.HideProperty(TessellationModeProperty)
296     Объявляет — std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type TessellationMode = 0;
297     Вызывает TessellationModeProperty->GetValue(TessellationMode)
298     Записывает в bTessellationFast значение static_cast<MeshPartition::ETexturePatchTessellationMode>(TessellationMode) == MeshPartition::ETexturePatchTessellationMode::AdaptiveFast
300     Если (TessellationModeProperty && TessellationModeProperty->IsValidHandle())
302       Операция — TessellationCategory.AddCustomRow(FText::FromString("AdaptiveTessellationCheckbox")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Enable")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(CheckBoxTessellation, SCheckBox) .IsChecked_Lambda([this]() { std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type TessellationMode = 0; TessellationModeProperty->GetValue(TessellationMode); return static_cast<MeshPartition::ETexturePatchTessellationMode>(TessellationMode) != MeshPartition::ETexturePatchTessellationMode::NonAdaptive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { MeshPartition::ETexturePatchTessellationMode Mode = MeshPartition::ETexturePatchTessellationMode::NonAdaptive; if (State == ECheckBoxState::Checked) { Mode = (CheckBoxTessellationFast.IsValid() && CheckBoxTessellationFast->IsChecked()) ? MeshPartition::ETexturePatchTessellationMode::AdaptiveFast : MeshPartition::ETexturePatchTessellationMode::Adaptive; } TessellationModeProperty->SetValue(static_cast<std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type>(Mode)); if (CheckBoxTessellationFast.IsValid()) { CheckBoxTessellationFast->SetEnabled(Mode != MeshPartition::ETexturePatchTessellationMode::NonAdaptive); } }) ]
336       Операция — TessellationCategory.AddCustomRow(FText::FromString("AdaptiveTessellationFastCheckbox")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Fast Mode")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(CheckBoxTessellationFast, SCheckBox) .IsChecked_Lambda([this]() { return bTessellationFast ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bTessellationFast = (State == ECheckBoxState::Checked); MeshPartition::ETexturePatchTessellationMode Mode = MeshPartition::ETexturePatchTessellationMode::NonAdaptive; if (CheckBoxTessellation.IsValid() && CheckBoxTessellation->IsChecked()) { Mode = bTessellationFast ? MeshPartition::ETexturePatchTessellationMode::AdaptiveFast : MeshPartition::ETexturePatchTessellationMode::Adaptive; } TessellationModeProperty->SetValue(static_cast<std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type>(Mode)); }) ]
```

<a id="sym-265669"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 313 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940502()
```

Лямбда AST · строки 313–317

```
312 Захват лямбды — [this]
314 Объявляет — std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type TessellationMode = 0;
315 Вызывает TessellationModeProperty->GetValue(TessellationMode)
316 Возвращает static_cast<MeshPartition::ETexturePatchTessellationMode>(TessellationMode) != MeshPartition::ETexturePatchTessellationMode::NonAdaptive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-265670"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 319 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940602(ECheckBoxState State)
```

Лямбда AST · строки 319–333

```
318 Захват лямбды — [this]
320 Объявляет — MeshPartition::ETexturePatchTessellationMode Mode = MeshPartition::ETexturePatchTessellationMode::NonAdaptive;
321 Если (State == ECheckBoxState::Checked)
323   Записывает в Mode значение (CheckBoxTessellationFast.IsValid() && CheckBoxTessellationFast->IsChecked()) ? MeshPartition::ETexturePatchTessellationMode::AdaptiveFast : MeshPartition::ETexturePatchTessellationMode::Adaptive
327 Вызывает TessellationModeProperty->SetValue(static_cast<std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type>(Mode))
329 Если (CheckBoxTessellationFast.IsValid())
331   Вызывает CheckBoxTessellationFast->SetEnabled(Mode != MeshPartition::ETexturePatchTessellationMode::NonAdaptive)
```

<a id="sym-265671"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 347 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940702()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Возвращает bTessellationFast ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-265672"></a>

## UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 351 · function

```
UE::MeshPartition::FMegaMeshTexturePatchDetails::AddTessellationCheckbox::__anon856b52940802(ECheckBoxState State)
```

Лямбда AST · строки 351–362

```
350 Захват лямбды — [this]
352 Записывает в bTessellationFast значение (State == ECheckBoxState::Checked)
354 Объявляет — MeshPartition::ETexturePatchTessellationMode Mode = MeshPartition::ETexturePatchTessellationMode::NonAdaptive;
355 Если (CheckBoxTessellation.IsValid() && CheckBoxTessellation->IsChecked())
357   Записывает в Mode значение bTessellationFast ? MeshPartition::ETexturePatchTessellationMode::AdaptiveFast : MeshPartition::ETexturePatchTessellationMode::Adaptive
361 Вызывает TessellationModeProperty->SetValue(static_cast<std::underlying_type<MeshPartition::ETexturePatchTessellationMode>::type>(Mode))
```

<a id="sym-265673"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 370 · function

```
TSharedRef<IDetailCustomization> UE::MeshPartition::FSplineSoftObjectPointerDetails::MakeInstance()
```

AST · строки 370–373

```
372 Возвращает MakeShareable(new FSplineSoftObjectPointerDetails())
```

<a id="sym-265674"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::CustomizeDetails

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 375 · function

```
void UE::MeshPartition::FSplineSoftObjectPointerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 375–447

```
377 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
378 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
379 Вызывает check(ObjectsBeingCustomized.Num() > 0)
381 Если (MeshPartition::USplineModifier* const SplineModifierObject = Cast<MeshPartition::USplineModifier>(ObjectsBeingCustomized[0]))
383   Записывает в SplineModifier значение SplineModifierObject
385   Если (const AActor* const Owner = SplineModifierObject->GetOwner())
387     Объявляет — TArray<USplineComponent*> ActorSplines;
388     Вызывает Owner->GetComponents(ActorSplines, /*bIncludeFromChildActors = */ false)
390     Вызывает SplineNames.Reset()
391     Вызывает Splines.Reset()
392     Записывает в SelectedName значение nullptr
393     Перебор — for (USplineComponent* SplineComponent : ActorSplines)
395       Вызывает Splines.Add(SplineComponent)
396       Вызывает SplineNames.Add(MakeShared<FString>(SplineComponent->GetName()))
398       Если (const USplineComponent* const ModifierSplineComponent = SplineModifier->GetSplineComponent())
400         Если (SplineComponent->GetName() == ModifierSplineComponent->GetName())
402           Записывает в SelectedName значение SplineNames.Last()
407   Иначе
409     Объявляет — const bool bIsTemplate = (SplineModifierObject->IsTemplate() || SplineModifierObject->HasAnyFlags(RF_ArchetypeObject));
411     Если (bIsTemplate)
413       Если (const UBlueprintGeneratedClass* const BPGC = SplineModifierObject->GetTypedOuter<UBlueprintGeneratedClass>())
415         Вызывает SplineNames.Reset()
416         Вызывает Splines.Reset()
417         Записывает в SelectedName значение nullptr
419         Цикл — for (const UBlueprintGeneratedClass* BPGCAncestor = BPGC; BPGCAncestor; BPGCAncestor = Cast<UBlueprintGeneratedClass>(BPGCAncestor->GetSuperClass()))
421           Объявляет — const TArray<USCS_Node*>& BlueprintNodes = BPGCAncestor->SimpleConstructionScript->GetAllNodes();
423           Перебор — for (const USCS_Node* const BPNode : BlueprintNodes)
425             Если (BPNode->ComponentClass && BPNode->ComponentClass->IsChildOf(USplineComponent::StaticClass()))
427               Вызывает SplineNames.Add(MakeShared<FString>(BPNode->GetVariableName().ToString()))
428               Вызывает Splines.Add(nullptr)
430               Если (SplineModifier->TemplateSplineComponentName == BPNode->GetVariableName().ToString())
432                 Записывает в SelectedName значение SplineNames.Last()
441   Вызывает AddComboBox(DetailBuilder)
444   Объявляет — const TSharedRef<IPropertyHandle> SoftSplineProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(MeshPartition::USplineModifier, SplinePtr));
445   Вызывает DetailBuilder.HideProperty(SoftSplineProp)
```

<a id="sym-265675"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 449 · function

```
void UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 449–521

```
451 Если (!ensure(SplineModifier.IsValid()))
453   Завершает вызов без значения
456 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
457 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
458 Вызывает check(ObjectsBeingCustomized.Num() > 0)
460 Объявляет — TSharedRef<IPropertyHandle> SplineProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(MeshPartition::USplineModifier, SplinePtr));
461 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("Spline");
462 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("SplineComponentRowLabel", "Spline Components")) .NameContent() [ SplineProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&SplineNames) .InitiallySelectedItem(SelectedName) [ SNew(STextBlock) .Text_Lambda([this]() { if (SelectedName.IsValid()) { return FText::FromString(*SelectedName); } else { return LOCTEXT("NoSelectedSplineComponentText", "<None>"); } }) ] .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NewSelectedName, ESelectInfo::Type SelectInfo) { if (!NewSelectedName.IsValid()) { return; } bool bFound = false; for (const TWeakObjectPtr<USplineComponent> SplineComponent : Splines) { if (const TStrongObjectPtr<USplineComponent> PinnedSplineComponent = SplineComponent.Pin()) { if (PinnedSplineComponent->GetName() == *NewSelectedName && SplineModifier.IsValid()) { SplineModifier->Modify(); SplineModifier->SetSplineComponent(PinnedSplineComponent.Get()); bFound = true; } } } SelectedName = NewSelectedName; if (!bFound) { SplineModifier->Modify(); SplineModifier->TemplateSplineComponentName = *SelectedName; } }) .OnGenerateWidget_Lambda([this](TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(InItem.IsValid() ? *InItem : FString())); }) ]
```

<a id="sym-265676"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 475 · function

```
UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940902()
```

Лямбда AST · строки 475–484

```
474 Захват лямбды — [this]
476 Если (SelectedName.IsValid())
478   Возвращает FText::FromString(*SelectedName)
480 Иначе
482   Возвращает LOCTEXT("NoSelectedSplineComponentText", "<None>")
```

<a id="sym-265677"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 487 · function

```
UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940a02(TSharedPtr<FString> NewSelectedName, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 487–513

```
486 Захват лямбды — [this]
488 Если (!NewSelectedName.IsValid())
490   Завершает вызов без значения
493 Объявляет — bool bFound = false;
494 Перебор — for (const TWeakObjectPtr<USplineComponent> SplineComponent : Splines)
496   Если (const TStrongObjectPtr<USplineComponent> PinnedSplineComponent = SplineComponent.Pin())
498     Если (PinnedSplineComponent->GetName() == *NewSelectedName && SplineModifier.IsValid())
500       Вызывает SplineModifier->Modify()
501       Вызывает SplineModifier->SetSplineComponent(PinnedSplineComponent.Get())
502       Записывает в bFound значение true
506 Записывает в SelectedName значение NewSelectedName
508 Если (!bFound)
510   Вызывает SplineModifier->Modify()
511   Записывает в SplineModifier->TemplateSplineComponentName значение *SelectedName
```

<a id="sym-265678"></a>

## UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionModifiersCustomizations.cpp, строка 515 · function

```
UE::MeshPartition::FSplineSoftObjectPointerDetails::AddComboBox::__anon856b52940b02(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 515–518

```
514 Захват лямбды — [this]
516 Возвращает SNew(STextBlock) .Text(FText::FromString(InItem.IsValid() ? *InItem : FString()))
```

<a id="sym-265679"></a>

## UE::MeshPartition::UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 56 · function

```
FString UE::MeshPartition::UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey(FName LayerID,const AMeshPartition & MegaMeshOwner)
```

AST · строки 56–59

```
58 Возвращает FString(LayerID.ToString() + FString::FromInt(MegaMeshOwner.GetUniqueID()))
```

<a id="sym-265680"></a>

## UE::MeshPartition::UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 61 · function

```
FString UE::MeshPartition::UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey(int32 LayerIndex,const AMeshPartition & MegaMeshOwner)
```

AST · строки 61–64

```
63 Возвращает "Layer_" + FString::FromInt(LayerIndex) + "_M" + FString::FromInt(MegaMeshOwner.GetUniqueID())
```

<a id="sym-265681"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PreRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 67 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::PreRegister(Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 67–93

```
70 Если (UMeshPartitionEditorSubsystem* EditorSubsystem = UMeshPartitionEditorSubsystem::Get())
72   Вызывает EditorSubsystem->OnMegaMeshChanged().AddUObject(this, &UMegaMeshTedsFactory::OnMegaMeshChanged)
75 Объявляет — using namespace Editor::DataStorage;
76 Записывает в MegaMeshTable значение InvalidTableHandle
77 Записывает в MegaMeshDefinitionTable значение InvalidTableHandle
78 Записывает в MegaMeshDefinitionLayerTable значение InvalidTableHandle
79 Записывает в MegaMeshModifierTable значение InvalidTableHandle
81 Записывает в DefinitionLayerQueryRO значение InvalidQueryHandle
82 Записывает в DefinitionLayerQueryRW значение InvalidQueryHandle
83 Записывает в DefinitionQuery значение InvalidQueryHandle
84 Записывает в MegaMeshQuery значение InvalidQueryHandle
85 Записывает в MegaMeshQueryRW значение InvalidQueryHandle
86 Записывает в UnresolvedRetrievalQuery значение InvalidQueryHandle
87 Записывает в ActiveLayerQuery значение InvalidQueryHandle
88 Записывает в BoundsFilterObjectQuery значение InvalidQueryHandle
90 Ветка препроцессора — #if WITH_EDITOR
91   Вызывает FEditorDelegates::MapChange.AddUObject(this, &UMegaMeshTedsFactory::CleanMegaMeshRows)
```

<a id="sym-265682"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 95 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::PostRegister(Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 95–183

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Если (UTedsOutlinerWidgetFactory* Factory = DataStorage.FindFactory<UTedsOutlinerWidgetFactory>())
100     Вызывает Factory->RegisterExternalFilterProvider( FName("MeshPartition"), [](TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>>& Filters, Editor::DataStorage::ICoreProvider* DataStorage) { using namespace Editor::DataStorage; using namespace Editor::DataStorage::Queries; using namespace UE::Editor::Outliner; TSharedRef<FFilterCategory> MeshPartitionCategory = MakeShared<FFilterCategory>( LOCTEXT("MeshPartitionFilterCategory", "Mesh Partition"), LOCTEXT("MeshPartitionFilterCategoryTooltip", "Mesh Partition Filters") ); Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionFilter"), LOCTEXT("MeshPartitionFilterName", "Mesh Partition"), LOCTEXT("MeshPartitionFilterTooltip", "Show only Mesh Partition objects"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { return Context.CurrentTableHasColumns<FIsMegaMeshObjectTag>() || Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>() || Context.CurrentTableHasColumns<FIsMegaMeshDefinitionLayerTag>(); }) )); Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionBaseModifierFilter"), LOCTEXT("MeshPartitionBaseModifierFilterName", "Mesh Partition Base Modifiers"), LOCTEXT("MeshPartitionBaseModifierFilterTooltip", "Show only non-base Mesh Partition modifiers"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { if (Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>()) { return !Context.CurrentTableHasColumns<FMegaMeshNotHiddenInOutlinerTag>(); } return true; }) )); Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionBuiltSectionFilter"), LOCTEXT("MeshPartitionBuiltSectionFilterName", "Mesh Partition Built Sections"), LOCTEXT("MeshPartitionBuiltSectionFilterTooltip", "Hide preview and compiled Mesh Partition sections"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { if (DataStorage) { if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { return !Actor->IsA<APreviewSection>() && !Actor->IsA<ACompiledSection>() && !Actor->IsA<AInteractiveSection>(); } } if (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid()) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle) { UClass* NativeClass = ActorDescInstance->GetActorNativeClass(); if (ensure(NativeClass)) { return !NativeClass->IsChildOf<ACompiledSection>(); } } } } return true; }) )); } )
```

<a id="sym-265683"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 103 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102(TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>>& Filters, Editor::DataStorage::ICoreProvider* DataStorage)
```

Лямбда AST · строки 103–179

```
102 Захват лямбды — []
104 Объявляет — using namespace Editor::DataStorage;
105 Объявляет — using namespace Editor::DataStorage::Queries;
106 Объявляет — using namespace UE::Editor::Outliner;
108 Объявляет — TSharedRef<FFilterCategory> MeshPartitionCategory = MakeShared<FFilterCategory>( LOCTEXT("MeshPartitionFilterCategory", "Mesh Partition"), LOCTEXT("MeshPartitionFilterCategoryTooltip", "Mesh Partition Filters") );
113 Вызывает Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionFilter"), LOCTEXT("MeshPartitionFilterName", "Mesh Partition"), LOCTEXT("MeshPartitionFilterTooltip", "Show only Mesh Partition objects"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { return Context.CurrentTableHasColumns<FIsMegaMeshObjectTag>() || Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>() || Context.CurrentTableHasColumns<FIsMegaMeshDefinitionLayerTag>(); }) ))
127 Вызывает Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionBaseModifierFilter"), LOCTEXT("MeshPartitionBaseModifierFilterName", "Mesh Partition Base Modifiers"), LOCTEXT("MeshPartitionBaseModifierFilterTooltip", "Show only non-base Mesh Partition modifiers"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { if (Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>()) { return !Context.CurrentTableHasColumns<FMegaMeshNotHiddenInOutlinerTag>(); } return true; }) ))
143 Вызывает Filters.Add(MakeShared<FTedsOutlinerFilter>( FName("MeshPartitionBuiltSectionFilter"), LOCTEXT("MeshPartitionBuiltSectionFilterName", "Mesh Partition Built Sections"), LOCTEXT("MeshPartitionBuiltSectionFilterTooltip", "Hide preview and compiled Mesh Partition sections"), FName(), MeshPartitionCategory, BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { if (DataStorage) { if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { return !Actor->IsA<APreviewSection>() && !Actor->IsA<ACompiledSection>() && !Actor->IsA<AInteractiveSection>(); } } if (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid()) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle) { UClass* NativeClass = ActorDescInstance->GetActorNativeClass(); if (ensure(NativeClass)) { return !NativeClass->IsChildOf<ACompiledSection>(); } } } } return true; }) ))
```

<a id="sym-265684"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 120 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0202(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — []
121 Возвращает Context.CurrentTableHasColumns<FIsMegaMeshObjectTag>() || Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>() || Context.CurrentTableHasColumns<FIsMegaMeshDefinitionLayerTag>()
```

<a id="sym-265685"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 134 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0302(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — []
135 Если (Context.CurrentTableHasColumns<FIsMegaMeshModifierTag>())
137   Возвращает !Context.CurrentTableHasColumns<FMegaMeshNotHiddenInOutlinerTag>()
139 Возвращает true
```

<a id="sym-265686"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 150 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::PostRegister::__anon7d109dee0102::__anon7d109dee0402(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 150–177

```
149 Захват лямбды — [DataStorage]
151 Если (DataStorage)
153   Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow()))
156     Если (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
158       Возвращает !Actor->IsA<APreviewSection>() && !Actor->IsA<ACompiledSection>() && !Actor->IsA<AInteractiveSection>()
163   Если (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid())
166     Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle)
168       Объявляет — UClass* NativeClass = ActorDescInstance->GetActorNativeClass();
169       Если (ensure(NativeClass))
171         Возвращает !NativeClass->IsChildOf<ACompiledSection>()
176 Возвращает true
```

<a id="sym-265687"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterTables

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 185 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::RegisterTables(Editor::DataStorage::ICoreProvider & DataStorage,Editor::DataStorage::ICompatibilityProvider & CompatibilityDataStorage)
```

AST · строки 185–218

```
188 Объявляет — using namespace Editor::DataStorage;
190 Записывает в MegaMeshTable значение DataStorage.RegisterTable< FTypedElementUObjectColumn, FIsMegaMeshObjectTag, FMegaMeshRowParentColumn, FMegaMeshDrawBoundsColumn, FMegaMeshBuildToStatus, FMegaMeshTimingStatistics>( UMegaMeshEditorUISubsystem::Local::SceneMegaMeshesTableName, FTableRegistrationOptions{ .SourceTable = DataStorage.FindTable(FName(TEXT("Editor_StandardActorTable"))) })
196 Записывает в MegaMeshDefinitionTable значение DataStorage.RegisterTable<FTypedElementUObjectColumn, FIsMegaMeshDefinitionObjectTag>( UMegaMeshEditorUISubsystem::Local::SceneMegaMeshDefinitionTableName, FTableRegistrationOptions{ .SourceTable = DataStorage.FindTable(FName(TEXT("Editor_StandardUObjectTable"))) })
200 Записывает в MegaMeshModifierTable значение DataStorage.RegisterTable< FTypedElementUObjectColumn, FTypedElementLabelColumn, FTypedElementLabelHashColumn, FIsMegaMeshModifierTag, FMegaMeshLayerNameColumn, FMegaMeshRowParentColumn, FMegaMeshReferenceColumn, FMegaMeshModifierTiming, FMegaMeshPriorityColumn, FMegaMeshBuildUpToThisLayerColumn, FMegaMeshModifierSortColumn, FParentActorRefColumn>( UMegaMeshEditorUISubsystem::Local::SceneMegaMeshesModifiersTableName, FTableRegistrationOptions{ .SourceTable = DataStorage.FindTable(FName(TEXT("Editor_StandardUObjectTable"))) })
208 Записывает в MegaMeshDefinitionLayerTable значение DataStorage.RegisterTable< FTypedElementRowReferenceColumn, FIsMegaMeshDefinitionLayerTag, FTypedElementLabelColumn, FTypedElementLabelHashColumn, FMegaMeshRowParentColumn, FMegaMeshPriorityColumn, FMegaMeshLayerNameColumn, FMegaMeshDrawBoundsColumn, FMegaMeshBuildUpToThisLayerColumn, FMegaMeshModifierTiming >(UMegaMeshEditorUISubsystem::Local::LayerVisibilityTableName)
215 Вызывает CompatibilityDataStorage.RegisterTypeTableAssociation(AMeshPartition::StaticClass(), MegaMeshTable)
216 Вызывает CompatibilityDataStorage.RegisterTypeTableAssociation(UMeshPartitionDefinition::StaticClass(), MegaMeshDefinitionTable)
217 Вызывает CompatibilityDataStorage.RegisterTypeTableAssociation(MeshPartition::UModifierComponent::StaticClass(), MegaMeshModifierTable)
```

<a id="sym-265688"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterHierarchies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 220 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 220–228

```
222 Объявляет — using namespace Editor::DataStorage;
224 Объявляет — FHierarchyRegistrationParams Params;
225 Записывает в Params.Name значение UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy
227 Записывает в MegaMeshHierarchy значение DataStorage.RegisterHierarchy(Params)
```

<a id="sym-265689"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAdd

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 235 · function

```
void UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAdd(IQueryContext & Context,RowHandle Row,FTypedElementUObjectColumn & Object,FMegaMeshReferenceColumn & MeshReference,FMegaMeshLayerNameColumn & LayerNameColumn)
```

AST · строки 235–280

```
237 Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr)
239   Объявляет — TWeakObjectPtr<AMeshPartition> MegaMeshInstance = MeshReference.Mesh;
241   Если (MegaMeshInstance.IsValid())
243     Объявляет — FString LayerName = Modifier->GetType().ToString();
244     Вызывает ensure(LayerNameColumn.Name == Modifier->GetType())
246     Объявляет — FString LayerKey = UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey(LayerNameColumn.Name, *MegaMeshInstance);
248     Объявляет — RowHandle LayerRow = Context.LookupMappedRow(UMegaMeshEditorUISubsystem::Local::MegaMeshMappingDomain, FMapKeyView(LayerKey));
249     Если (Context.IsRowAvailable(LayerRow))
251       Вызывает Context.AddColumn<FMegaMeshRowParentColumn>(Row, FMegaMeshRowParentColumn{ .Parent = LayerRow })
252       Вызывает Context.SetParentRow(Row, LayerRow)
254       Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
257       Если (Context.HasColumn<FIsMegaMeshActiveInOutlinerTag>(LayerRow))
259         Вызывает Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(Row)
262       Объявляет — FQueryResult Result2 = Context.RunSubquery(1, LayerRow, CreateSubqueryCallbackBinding([Row](ISubqueryContext& SubContext, RowHandle SubqueryRow, FTypedElementRowReferenceColumn& RefRow, FMegaMeshRowParentColumn& MegaMeshChildren) { MegaMeshChildren.ChildrenSet.Add(Row, 0); SubContext.AddColumns<FTypedElementSyncBackToWorldTag>(SubqueryRow); }));
270     Иначе
272       Вызывает Context.AddColumn(Row, FUnresolvedMegaMeshLayer { .LayerName = MoveTemp(LayerName), .Layer = LayerNameColumn.Name })
```

<a id="sym-265690"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAdd::__anon7d109dee0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 264 · function

```
UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAdd::__anon7d109dee0502(ISubqueryContext& SubContext, RowHandle SubqueryRow, FTypedElementRowReferenceColumn& RefRow, FMegaMeshRowParentColumn& MegaMeshChildren)
```

Лямбда AST · строки 264–267

```
262 Захват лямбды — [Row]
265 Вызывает MegaMeshChildren.ChildrenSet.Add(Row, 0)
266 Вызывает SubContext.AddColumns<FTypedElementSyncBackToWorldTag>(SubqueryRow)
```

<a id="sym-265691"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 282 · function

```
void UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval(IQueryContext & Context,RowHandle Row,FTypedElementUObjectColumn & Object,FMegaMeshReferenceColumn & MeshReference,FMegaMeshLayerNameColumn & LayerNameColumn,FMegaMeshRowParentColumn & Parent)
```

AST · строки 282–336

```
284 Если (!Context.IsRowAvailable(Parent.Parent))
286   Завершает вызов без значения
289 Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr)
291   Объявляет — RowHandle LayerRow = Parent.Parent;
292   Объявляет — FMegaMeshRowParentColumn LayerHierarchyColumn;
294   Объявляет — FQueryResult Result2 = Context.RunSubquery(1, LayerRow, CreateSubqueryCallbackBinding([&LayerHierarchyColumn](ISubqueryContext& Context, RowHandle SubqueryRow, FTypedElementRowReferenceColumn& RefRow, FMegaMeshRowParentColumn& MegaMeshChildren, FMegaMeshLayerNameColumn& LayerNameColumn) { LayerHierarchyColumn = MegaMeshChildren; }));
300   Объявляет — int32 ModifierPriority;
301   Вызывает LayerHierarchyColumn.ChildrenSet.RemoveAndCopyValue(Row, ModifierPriority)
302   Записывает в Parent.Parent значение InvalidRowHandle
303   Вызывает Context.SetParentRow(Row, InvalidRowHandle)
304   Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
306   Если (LayerHierarchyColumn.ChildrenSet.IsEmpty())
308     Объявляет — RowHandle MeshRow = LayerHierarchyColumn.Parent;
309     Если (Context.IsRowAvailable(MeshRow))
311       Объявляет — FMegaMeshRowParentColumn MeshHierarchyColumn;
313       Объявляет — FQueryResult Result = Context.RunSubquery(0, MeshRow, CreateSubqueryCallbackBinding([&MeshHierarchyColumn](ISubqueryContext& Context, RowHandle SubqueryRow, FTypedElementUObjectColumn& MegaMeshObject, FMegaMeshRowParentColumn& MegaMeshChildren) { MeshHierarchyColumn = MegaMeshChildren; }));
319       Объявляет — int32 LayerPriority;
320       Вызывает MeshHierarchyColumn.ChildrenSet.RemoveAndCopyValue(LayerRow, LayerPriority)
322       Вызывает Context.AddColumn<FMegaMeshRowParentColumn>(MeshRow, MoveTemp(MeshHierarchyColumn))
323       Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(MeshRow)
326     Вызывает Context.RemoveRow(LayerRow)
328   Иначе
330     Вызывает Context.AddColumn<FMegaMeshRowParentColumn>(LayerRow, MoveTemp(LayerHierarchyColumn))
331     Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(LayerRow)
```

<a id="sym-265692"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval::__anon7d109dee0602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 296 · function

```
UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval::__anon7d109dee0602(ISubqueryContext& Context, RowHandle SubqueryRow, FTypedElementRowReferenceColumn& RefRow, FMegaMeshRowParentColumn& MegaMeshChildren, FMegaMeshLayerNameColumn& LayerNameColumn)
```

Лямбда AST · строки 296–298

```
294 Захват лямбды — [&LayerHierarchyColumn]
297 Записывает в LayerHierarchyColumn значение MegaMeshChildren
```

<a id="sym-265693"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval::__anon7d109dee0702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 315 · function

```
UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerRemoval::__anon7d109dee0702(ISubqueryContext& Context, RowHandle SubqueryRow, FTypedElementUObjectColumn& MegaMeshObject, FMegaMeshRowParentColumn& MegaMeshChildren)
```

Лямбда AST · строки 315–317

```
313 Захват лямбды — [&MeshHierarchyColumn]
316 Записывает в MeshHierarchyColumn значение MegaMeshChildren
```

<a id="sym-265694"></a>

## UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAddAndRemoval

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 339 · function

```
void UE::MeshPartition::LocalQueryLogic::HandlePotentialLayerAddAndRemoval(IQueryContext & Context,RowHandle Row,FTypedElementUObjectColumn & Object,FMegaMeshReferenceColumn & MeshReference,FMegaMeshLayerNameColumn & LayerNameColumn,FMegaMeshRowParentColumn & Parent)
```

AST · строки 339–345

```
341 Вызывает LocalQueryLogic::HandlePotentialLayerRemoval(Context, Row, Object, MeshReference, LayerNameColumn, Parent)
342 Вызывает LocalQueryLogic::HandlePotentialLayerAdd(Context, Row, Object, MeshReference, LayerNameColumn)
344 Вызывает Context.RemoveColumns<FMegaMeshLayerUpdatedTag>(Row)
```

<a id="sym-265695"></a>

## UE::MeshPartition::LocalQueryLogic::HandleMegaMeshActivationInOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 347 · function

```
void UE::MeshPartition::LocalQueryLogic::HandleMegaMeshActivationInOutliner(IQueryContext & Context,RowHandle Row,FTypedElementUObjectColumn & Object,FMegaMeshRowParentColumn & Parent)
```

AST · строки 347–350

```
349 Вызывает Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(Parent.Children)
```

<a id="sym-265696"></a>

## UE::MeshPartition::LocalQueryLogic::HandleMegaMeshDeactivationInOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 353 · function

```
void UE::MeshPartition::LocalQueryLogic::HandleMegaMeshDeactivationInOutliner(IQueryContext & Context,RowHandle Row,FTypedElementUObjectColumn & Object,FMegaMeshRowParentColumn & Parent)
```

AST · строки 353–356

```
355 Вызывает Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(Parent.Children)
```

<a id="sym-265697"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 360 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries(Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 360–816

```
362 Объявляет — using namespace Editor::DataStorage;
363 Объявляет — using namespace Editor::DataStorage::Queries;
366 Записывает в DefinitionLayerQueryRO значение DataStorage.RegisterQuery(Select() .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .ReadOnly<FTypedElementRowReferenceColumn, FMegaMeshRowParentColumn, FMegaMeshLayerNameColumn, FMegaMeshPriorityColumn>() .Where() .All<FIsMegaMeshDefinitionLayerTag>() .Compile() )
374 Записывает в DefinitionLayerQueryRW значение DataStorage.RegisterQuery(Select() .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .ReadWrite<FTypedElementRowReferenceColumn, FMegaMeshRowParentColumn, FMegaMeshLayerNameColumn, FMegaMeshPriorityColumn>() .Where() .All<FIsMegaMeshDefinitionLayerTag>() .Compile() )
382 Записывает в DefinitionQuery значение DataStorage.RegisterQuery(Select() .ReadOnly<FTypedElementUObjectColumn>() .Where() .All<FIsMegaMeshDefinitionObjectTag>() .Compile() )
389 Записывает в MegaMeshQuery значение DataStorage.RegisterQuery(Select() .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .ReadOnly<FTypedElementUObjectColumn, FMegaMeshRowParentColumn>() .Where() .All<FIsMegaMeshObjectTag>() .Compile() )
397 Записывает в MegaMeshQueryRW значение DataStorage.RegisterQuery(Select() .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .ReadWrite<FTypedElementUObjectColumn, FMegaMeshRowParentColumn>() .Where() .All<FIsMegaMeshObjectTag>() .Compile() )
405 Записывает в UnresolvedRetrievalQuery значение DataStorage.RegisterQuery( Select() .Where() .All<FIsMegaMeshModifierTag, FUnresolvedMegaMeshLayer>() .Compile())
411 Записывает в MegaMeshModifierQueryRW значение DataStorage.RegisterQuery(Select() .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .ReadWrite<FTypedElementUObjectColumn, FMegaMeshReferenceColumn, FMegaMeshRowParentColumn, FMegaMeshModifierTiming>() .Where() .All<FIsMegaMeshModifierTag>() .Compile())
418 Записывает в ActiveLayerQuery значение DataStorage.RegisterQuery( Select() .Where() .All<FIsMegaMeshDefinitionLayerTag, FMegaMeshActiveLayerTag>() .Compile())
424 Записывает в BoundsFilterObjectQuery значение DataStorage.RegisterQuery( Select() .Where() .All<FMegaMeshBoundsFilterSourceTag, FTypedElementUObjectColumn>() .Compile())
431 Вызывает DataStorage.RegisterQuery( Select( TEXT("Create needed layers when modifier is created."), FObserver::OnAdd<FMegaMeshLayerUpdatedTag>(), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshReferenceColumn& MeshReference, FMegaMeshLayerNameColumn& LayerNameColumn, FMegaMeshRowParentColumn& Parent) { LocalQueryLogic::HandlePotentialLayerAddAndRemoval(Context, Row, Object, MeshReference, LayerNameColumn, Parent); }) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshModifierTag>() .DependsOn() .SubQuery(MegaMeshQueryRW) .SubQuery(DefinitionLayerQueryRW) .Compile() )
448 Вызывает DataStorage.RegisterQuery( Select( TEXT("Ensure the build to settings are reset when a megamesh is added."), FObserver::OnAdd<FIsMegaMeshObjectTag>(), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshBuildToStatus& BuildToStatus) { // This is the same value the Builder uses... TODO: Makes sure these are kept in sync in case the builder changes constexpr uint32 UngroupedLayerIndex = TNumericLimits<uint32>::Max(); BuildToStatus.LayerBuildToIndex = UngroupedLayerIndex; BuildToStatus.ModiferToBuildTo = InvalidRowHandle; }) .Where() .All<FIsMegaMeshObjectTag>() .DependsOn() .Compile() )
466 Вызывает DataStorage.RegisterQuery( Select( TEXT("Activate Sublayers of a selected megamesh in the outliner"), FObserver::OnAdd<FIsMegaMeshActiveInOutlinerTag>(), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshRowParentColumn& Parent) { TArray<RowHandle> RowsToProcess; Parent.ChildrenSet.GetKeys(RowsToProcess); for (RowHandle ProcessRow : RowsToProcess) { Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } for (RowHandle Child : RowsToProcess) { FQueryResult Result = Context.RunSubquery(0, Child, CreateSubqueryCallbackBinding([](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children) { TArray<RowHandle> ChildrenRowsToProcess; Children.ChildrenSet.GetKeys(ChildrenRowsToProcess); for (RowHandle ProcessRow : ChildrenRowsToProcess) { Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } })); } }) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshObjectTag>() .DependsOn() .SubQuery(DefinitionLayerQueryRW) .Compile() )
499 Вызывает DataStorage.RegisterQuery( Select( TEXT("Activate Sublayers of a selected megamesh in the outliner"), FObserver::OnRemove<FIsMegaMeshActiveInOutlinerTag>(), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshRowParentColumn& Parent) { TArray<RowHandle> RowsToProcess; Parent.ChildrenSet.GetKeys(RowsToProcess); for (RowHandle ProcessRow : RowsToProcess) { Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } for (RowHandle Child : RowsToProcess) { FQueryResult Result = Context.RunSubquery(0, Child, CreateSubqueryCallbackBinding([](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children) { TArray<RowHandle> ChildrenRowsToProcess; Children.ChildrenSet.GetKeys(ChildrenRowsToProcess); for (RowHandle ProcessRow : ChildrenRowsToProcess) { Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } })); } }) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshObjectTag>() .DependsOn() .SubQuery(DefinitionLayerQueryRW) .Compile() )
532 Вызывает DataStorage.OnUpdateCompleted().AddUObject(this, &UMegaMeshTedsFactory::ResolveLayerRows)
533 Вызывает DataStorage.OnUpdateCompleted().AddUObject(this, &UMegaMeshTedsFactory::ResolveBoundsFiltering)
534 Вызывает DataStorage.OnUpdateCompleted().AddUObject(this, &UMegaMeshTedsFactory::GenerateModifierSortKeys)
537 Вызывает DataStorage.RegisterQuery( Select( TEXT("Update the Build To info in the Builder"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshBuildToStatus& BuildToStatus) { if (AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(Object.Object); MegaMeshInstance != nullptr) { UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshInstance->GetMeshPartitionComponent()); if (EditorComponent == nullptr) { return; } if (Context.IsRowAvailable(BuildToStatus.ModiferToBuildTo)) { FQueryResult Result = Context.RunSubquery(0, BuildToStatus.ModiferToBuildTo, CreateSubqueryCallbackBinding([EditorComponent](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& Object) { if (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr) { EditorComponent->SetBuildModifierFilterFunction(MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*Modifier, true)); } })); } else { EditorComponent->SetBuildModifierFilterFunction(MeshPartition::FilterHelpers::FilterModifiersByIndexToBuild(BuildToStatus.LayerBuildToIndex, true)); } EditorComponent->ForceRebuildAllSections(MeshPartition::EChangeType::TransientChange); } }) .Where() .All<FIsMegaMeshObjectTag, FTypedElementSyncBackToWorldTag>() .DependsOn() .SubQuery(MegaMeshModifierQueryRW) .Compile() )
576 Вызывает DataStorage.RegisterQuery( Select( TEXT("Update Mega Mesh Modifier Entries if Required, Phase 1"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshReferenceColumn& MeshReference, FTypedElementLabelColumn& Label, FMegaMeshLayerNameColumn& LayerName, FMegaMeshRowParentColumn& Parent, FMegaMeshPriorityColumn& ModifierPriority, FParentActorRefColumn& ParentActorRef) { if (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr) { Label.Label = Modifier->GetName(); bool bNeedsLayerUpdates = false; if (Modifier->GetType() != LayerName.Name) { bNeedsLayerUpdates = true; LayerName.Name = Modifier->GetType(); } // If modifier is assigned a controlling Mega Mesh, add tag indicating that state if (AMeshPartition* MegaMeshInstance = Modifier->GetAffectedMeshPartition(); MegaMeshInstance != MeshReference.Mesh) { bNeedsLayerUpdates = true; MeshReference.Mesh = MegaMeshInstance; } if (!Modifier->IsBase()) { Context.AddColumns<FMegaMeshNotHiddenInOutlinerTag>(Row); } if (bNeedsLayerUpdates && !Modifier->IsBase()) { Context.AddColumns<FMegaMeshLayerUpdatedTag>(Row); } ParentActorRef.ParentActor = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier->GetOwner())); ModifierPriority.Priority = Modifier->GetPriority(); bShouldUpdateModifierSortKeys.store(true); bShouldResolveBoundsFiltering.store(true); } } ) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FTypedElementSyncFromWorldTag, FIsMegaMeshModifierTag>() .Compile() )
628 Вызывает DataStorage.RegisterQuery( Select( TEXT("Update Mega Mesh Layer Timings"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FMegaMeshRowParentColumn& Parent, FMegaMeshModifierTiming& Timing) { Timing.InstanceCount = 0; Timing.TotalTime = 0; Timing.MinTime = 0; Timing.MaxTime = 0; for (TPair<RowHandle, int> ModifierRow : Parent.ChildrenSet) { FQueryResult Result = Context.RunSubquery(0, ModifierRow.Key, CreateSubqueryCallbackBinding([&Timing](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn) { Timing.MaxTime = FMath::Max(Timing.MaxTime, TimingColumn.MaxTime); })); } }) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshDefinitionLayerTag, FIsMegaMeshActiveInOutlinerTag>() .DependsOn() .SubQuery(MegaMeshModifierQueryRW) .Compile() )
658 Вызывает DataStorage.RegisterQuery( Select( TEXT("Update Mega Mesh Modifier Timings"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshRowParentColumn& Parent, FMegaMeshTimingStatistics& Statistics) { if (AMeshPartition* MegaMesh = Cast<AMeshPartition>(Object.Object); MegaMesh != nullptr) { if (UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent()); EditorComponent != nullptr) { TMap<FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> PerModifierTimings; auto MergePerfTiming = [&PerModifierTimings](const MeshPartition::FBuildPerfStats& Stats) { for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> Stat : Stats.PerModifierTimings) { if (PerModifierTimings.Contains(Stat.Key)) { PerModifierTimings[Stat.Key].InstanceCount += Stat.Value.InstanceCount; PerModifierTimings[Stat.Key].TotalExecutionTime += Stat.Value.TotalExecutionTime; PerModifierTimings[Stat.Key].MinInstanceExecutionTime = FMath::Min(Stat.Value.MinInstanceExecutionTime, PerModifierTimings[Stat.Key].MinInstanceExecutionTime); PerModifierTimings[Stat.Key].MaxInstanceExecutionTime = FMath::Max(Stat.Value.MaxInstanceExecutionTime, PerModifierTimings[Stat.Key].MaxInstanceExecutionTime); } else { PerModifierTimings.Add(Stat); } } }; EditorComponent->ForAllPreviewSections([&MergePerfTiming](MeshPartition::APreviewSection* PreviewSection) { MergePerfTiming(PreviewSection->GetBuildPerfStats()); return true; }); if (PerModifierTimings.Num() > 0) { const double ModifierCount = PerModifierTimings.Num(); double Mean = 0; for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> ModifierStats : PerModifierTimings) { Mean += ModifierStats.Value.TotalExecutionTime; } Statistics.TotalTimeMean = Mean / ModifierCount; double StandardDeviation = 0; for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> ModifierStats : PerModifierTimings) { StandardDeviation += FMath::Square(ModifierStats.Value.TotalExecutionTime - Statistics.TotalTimeMean); } Statistics.TotalTimeStandardDeviation = FMath::Sqrt(StandardDeviation / ModifierCount); } FQueryResult Result = Context.RunSubquery(0, CreateSubqueryCallbackBinding([&PerModifierTimings, MegaMesh](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn) { FSoftObjectPath KeyPath(MegaMeshModifierObject.Object.Get()); if (PerModifierTimings.Contains(KeyPath)) { TimingColumn.InstanceCount = PerModifierTimings[KeyPath].InstanceCount; TimingColumn.TotalTime = PerModifierTimings[KeyPath].TotalExecutionTime; TimingColumn.MinTime = PerModifierTimings[KeyPath].MinInstanceExecutionTime; TimingColumn.MaxTime = PerModifierTimings[KeyPath].MaxInstanceExecutionTime; } else { TimingColumn.InstanceCount = 0; TimingColumn.TotalTime = 0.0; TimingColumn.MinTime = 0.0; TimingColumn.MaxTime = 0.0; } })); } } } ) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshObjectTag, FIsMegaMeshActiveInOutlinerTag>() .DependsOn() .SubQuery(MegaMeshModifierQueryRW) .Compile() )
744 Вызывает DataStorage.RegisterQuery( Select( TEXT("MegaMeshSubsystem: Sync visibility to World"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementRowReferenceColumn& RowRefColumn, FMegaMeshRowParentColumn& HierarchyColumn, FMegaMeshPriorityColumn& LayerIndex, FMegaMeshLayerNameColumn& LayerName, FMegaMeshDrawBoundsColumn& DrawBounds) { for (TPair<RowHandle, int> ChildModifierRow : HierarchyColumn.ChildrenSet) { FQueryResult DefinitionQueryResult = Context.RunSubquery(0, ChildModifierRow.Key, Queries::CreateSubqueryCallbackBinding([LayerName, DrawBounds](ISubqueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(ObjectColumn.Object.Get()); Modifier != nullptr) { Modifier->SetDrawBounds(DrawBounds.bEnabled); } })); } Context.RemoveColumns<FMegaMeshUpdatedTag>(Row); } ) .AccessesHierarchy(UMegaMeshEditorUISubsystem::Local::MegaMeshHierarchy) .Where() .All<FIsMegaMeshDefinitionLayerTag, FMegaMeshUpdatedTag>() .DependsOn() .SubQuery(MegaMeshModifierQueryRW) .Compile() )
773 Вызывает DataStorage.RegisterQuery( Select( TEXT("Recompute affected modifiers when our filter objects change."), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle BaseRow) { bShouldResolveBoundsFiltering.store(true); } ) .Where() .All<FTypedElementSyncFromWorldTag, FMegaMeshBoundsFilterSourceTag>() .Compile() )
788 Вызывает DataStorage.RegisterQuery( Select( TEXT("Recompute affected modifiers when our filter objects are added to."), FObserver::OnAdd<FMegaMeshBoundsFilterSourceTag>(), [this](IQueryContext& Context, RowHandle BaseRow) { bShouldResolveBoundsFiltering.store(true); } ) .Where() .Compile() )
801 Вызывает DataStorage.RegisterQuery( Select( TEXT("Recompute affected modifiers when our filter objects are removed from."), FObserver::OnRemove<FMegaMeshBoundsFilterSourceTag>(), [this](IQueryContext& Context, RowHandle BaseRow) { bShouldResolveBoundsFiltering.store(true); } ) .Where() .Compile() )
815 Вызывает Super::RegisterQueries(DataStorage)
```

<a id="sym-265698"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 436 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0802(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshReferenceColumn& MeshReference, FMegaMeshLayerNameColumn& LayerNameColumn, FMegaMeshRowParentColumn& Parent)
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — []
437 Вызывает LocalQueryLogic::HandlePotentialLayerAddAndRemoval(Context, Row, Object, MeshReference, LayerNameColumn, Parent)
```

<a id="sym-265699"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 453 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0902(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshBuildToStatus& BuildToStatus)
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — []
455 Объявляет — constexpr uint32 UngroupedLayerIndex = TNumericLimits<uint32>::Max();
457 Записывает в BuildToStatus.LayerBuildToIndex значение UngroupedLayerIndex
458 Записывает в BuildToStatus.ModiferToBuildTo значение InvalidRowHandle
```

<a id="sym-265700"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 471 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0a02(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshRowParentColumn& Parent)
```

Лямбда AST · строки 471–490

```
470 Захват лямбды — []
472 Объявляет — TArray<RowHandle> RowsToProcess;
473 Вызывает Parent.ChildrenSet.GetKeys(RowsToProcess)
474 Перебор — for (RowHandle ProcessRow : RowsToProcess)
476   Вызывает Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow)
478 Перебор — for (RowHandle Child : RowsToProcess)
480   Объявляет — FQueryResult Result = Context.RunSubquery(0, Child, CreateSubqueryCallbackBinding([](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children) { TArray<RowHandle> ChildrenRowsToProcess; Children.ChildrenSet.GetKeys(ChildrenRowsToProcess); for (RowHandle ProcessRow : ChildrenRowsToProcess) { Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } }));
```

<a id="sym-265701"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0a02::__anon7d109dee0b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 481 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0a02::__anon7d109dee0b02(ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children)
```

Лямбда AST · строки 481–488

```
480 Захват лямбды — []
482 Объявляет — TArray<RowHandle> ChildrenRowsToProcess;
483 Вызывает Children.ChildrenSet.GetKeys(ChildrenRowsToProcess)
484 Перебор — for (RowHandle ProcessRow : ChildrenRowsToProcess)
486   Вызывает Context.AddColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow)
```

<a id="sym-265702"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 504 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0c02(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshRowParentColumn& Parent)
```

Лямбда AST · строки 504–523

```
503 Захват лямбды — []
505 Объявляет — TArray<RowHandle> RowsToProcess;
506 Вызывает Parent.ChildrenSet.GetKeys(RowsToProcess)
507 Перебор — for (RowHandle ProcessRow : RowsToProcess)
509   Вызывает Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow)
511 Перебор — for (RowHandle Child : RowsToProcess)
513   Объявляет — FQueryResult Result = Context.RunSubquery(0, Child, CreateSubqueryCallbackBinding([](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children) { TArray<RowHandle> ChildrenRowsToProcess; Children.ChildrenSet.GetKeys(ChildrenRowsToProcess); for (RowHandle ProcessRow : ChildrenRowsToProcess) { Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow); } }));
```

<a id="sym-265703"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0c02::__anon7d109dee0d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 514 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0c02::__anon7d109dee0d02(ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementRowReferenceColumn& RowRef, const FMegaMeshRowParentColumn& Children)
```

Лямбда AST · строки 514–521

```
513 Захват лямбды — []
515 Объявляет — TArray<RowHandle> ChildrenRowsToProcess;
516 Вызывает Children.ChildrenSet.GetKeys(ChildrenRowsToProcess)
517 Перебор — for (RowHandle ProcessRow : ChildrenRowsToProcess)
519   Вызывает Context.RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ProcessRow)
```

<a id="sym-265704"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 542 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0e02(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FMegaMeshBuildToStatus& BuildToStatus)
```

Лямбда AST · строки 542–568

```
541 Захват лямбды — []
543 Если (AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(Object.Object); MegaMeshInstance != nullptr)
545   Объявляет — UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshInstance->GetMeshPartitionComponent());
546   Если (EditorComponent == nullptr)
548     Завершает вызов без значения
551   Если (Context.IsRowAvailable(BuildToStatus.ModiferToBuildTo))
553     Объявляет — FQueryResult Result = Context.RunSubquery(0, BuildToStatus.ModiferToBuildTo, CreateSubqueryCallbackBinding([EditorComponent](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& Object) { if (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr) { EditorComponent->SetBuildModifierFilterFunction(MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*Modifier, true)); } }));
562   Иначе
564     Вызывает EditorComponent->SetBuildModifierFilterFunction(MeshPartition::FilterHelpers::FilterModifiersByIndexToBuild(BuildToStatus.LayerBuildToIndex, true))
566   Вызывает EditorComponent->ForceRebuildAllSections(MeshPartition::EChangeType::TransientChange)
```

<a id="sym-265705"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0e02::__anon7d109dee0f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 555 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee0e02::__anon7d109dee0f02(ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 555–560

```
553 Захват лямбды — [EditorComponent]
556 Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr)
558   Вызывает EditorComponent->SetBuildModifierFilterFunction(MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(*Modifier, true))
```

<a id="sym-265706"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 582 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1002(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshReferenceColumn& MeshReference, FTypedElementLabelColumn& Label, FMegaMeshLayerNameColumn& LayerName, FMegaMeshRowParentColumn& Parent, FMegaMeshPriorityColumn& ModifierPriority, FParentActorRefColumn& ParentActorRef)
```

Лямбда AST · строки 582–620

```
580 Захват лямбды — [this]
583 Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object.Object); Modifier != nullptr)
585   Записывает в Label.Label значение Modifier->GetName()
587   Объявляет — bool bNeedsLayerUpdates = false;
589   Если (Modifier->GetType() != LayerName.Name)
591     Записывает в bNeedsLayerUpdates значение true
592     Записывает в LayerName.Name значение Modifier->GetType()
596   Если (AMeshPartition* MegaMeshInstance = Modifier->GetAffectedMeshPartition(); MegaMeshInstance != MeshReference.Mesh)
598     Записывает в bNeedsLayerUpdates значение true
599     Записывает в MeshReference.Mesh значение MegaMeshInstance
602   Если (!Modifier->IsBase())
604     Вызывает Context.AddColumns<FMegaMeshNotHiddenInOutlinerTag>(Row)
608   Если (bNeedsLayerUpdates && !Modifier->IsBase())
610     Вызывает Context.AddColumns<FMegaMeshLayerUpdatedTag>(Row)
613   Записывает в ParentActorRef.ParentActor значение Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier->GetOwner()))
615   Записывает в ModifierPriority.Priority значение Modifier->GetPriority()
617   Вызывает bShouldUpdateModifierSortKeys.store(true)
618   Вызывает bShouldResolveBoundsFiltering.store(true)
```

<a id="sym-265707"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 633 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1102(IQueryContext& Context, RowHandle Row, FMegaMeshRowParentColumn& Parent, FMegaMeshModifierTiming& Timing)
```

Лямбда AST · строки 633–649

```
632 Захват лямбды — []
634 Записывает в Timing.InstanceCount значение 0
635 Записывает в Timing.TotalTime значение 0
636 Записывает в Timing.MinTime значение 0
637 Записывает в Timing.MaxTime значение 0
639 Перебор — for (TPair<RowHandle, int> ModifierRow : Parent.ChildrenSet)
642   Объявляет — FQueryResult Result = Context.RunSubquery(0, ModifierRow.Key, CreateSubqueryCallbackBinding([&Timing](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn) { Timing.MaxTime = FMath::Max(Timing.MaxTime, TimingColumn.MaxTime); }));
```

<a id="sym-265708"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1102::__anon7d109dee1202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 644 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1102::__anon7d109dee1202(ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn)
```

Лямбда AST · строки 644–646

```
642 Захват лямбды — [&Timing]
645 Записывает в Timing.MaxTime значение FMath::Max(Timing.MaxTime, TimingColumn.MaxTime)
```

<a id="sym-265709"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 663 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, FMegaMeshRowParentColumn& Parent, FMegaMeshTimingStatistics& Statistics)
```

Лямбда AST · строки 663–734

```
662 Захват лямбды — []
664 Если (AMeshPartition* MegaMesh = Cast<AMeshPartition>(Object.Object); MegaMesh != nullptr)
666   Если (UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent()); EditorComponent != nullptr)
668     Объявляет — TMap<FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> PerModifierTimings;
670     Объявляет — auto MergePerfTiming = [&PerModifierTimings](const MeshPartition::FBuildPerfStats& Stats) { for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> Stat : Stats.PerModifierTimings) { if (PerModifierTimings.Contains(Stat.Key)) { PerModifierTimings[Stat.Key].InstanceCount += Stat.Value.InstanceCount; PerModifierTimings[Stat.Key].TotalExecutionTime += Stat.Value.TotalExecutionTime; PerModifierTimings[Stat.Key].MinInstanceExecutionTime = FMath::Min(Stat.Value.MinInstanceExecutionTime, PerModifierTimings[Stat.Key].MinInstanceExecutionTime); PerModifierTimings[Stat.Key].MaxInstanceExecutionTime = FMath::Max(Stat.Value.MaxInstanceExecutionTime, PerModifierTimings[Stat.Key].MaxInstanceExecutionTime); } else { PerModifierTimings.Add(Stat); } } };
688     Вызывает EditorComponent->ForAllPreviewSections([&MergePerfTiming](MeshPartition::APreviewSection* PreviewSection) { MergePerfTiming(PreviewSection->GetBuildPerfStats()); return true; })
694     Если (PerModifierTimings.Num() > 0)
696       Объявляет — const double ModifierCount = PerModifierTimings.Num();
697       Объявляет — double Mean = 0;
698       Перебор — for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> ModifierStats : PerModifierTimings)
700         Обновляет Mean операцией += с ModifierStats.Value.TotalExecutionTime
702       Записывает в Statistics.TotalTimeMean значение Mean / ModifierCount
704       Объявляет — double StandardDeviation = 0;
705       Перебор — for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> ModifierStats : PerModifierTimings)
707         Обновляет StandardDeviation операцией += с FMath::Square(ModifierStats.Value.TotalExecutionTime - Statistics.TotalTimeMean)
709       Записывает в Statistics.TotalTimeStandardDeviation значение FMath::Sqrt(StandardDeviation / ModifierCount)
712     Объявляет — FQueryResult Result = Context.RunSubquery(0, CreateSubqueryCallbackBinding([&PerModifierTimings, MegaMesh](ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn) { FSoftObjectPath KeyPath(MegaMeshModifierObject.Object.Get()); if (PerModifierTimings.Contains(KeyPath)) { TimingColumn.InstanceCount = PerModifierTimings[KeyPath].InstanceCount; TimingColumn.TotalTime = PerModifierTimings[KeyPath].TotalExecutionTime; TimingColumn.MinTime = PerModifierTimings[KeyPath].MinInstanceExecutionTime; TimingColumn.MaxTime = PerModifierTimings[KeyPath].MaxInstanceExecutionTime; } else { TimingColumn.InstanceCount = 0; TimingColumn.TotalTime = 0.0; TimingColumn.MinTime = 0.0; TimingColumn.MaxTime = 0.0; } }));
```

<a id="sym-265710"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 671 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1402(const MeshPartition::FBuildPerfStats& Stats)
```

Лямбда AST · строки 671–686

```
670 Захват лямбды — [&PerModifierTimings]
672 Перебор — for (TPair< FSoftObjectPath, MeshPartition::FPerModifierBuildPerfStats> Stat : Stats.PerModifierTimings)
674   Если (PerModifierTimings.Contains(Stat.Key))
676     Обновляет PerModifierTimings[Stat.Key].InstanceCount операцией += с Stat.Value.InstanceCount
677     Обновляет PerModifierTimings[Stat.Key].TotalExecutionTime операцией += с Stat.Value.TotalExecutionTime
678     Записывает в PerModifierTimings[Stat.Key].MinInstanceExecutionTime значение FMath::Min(Stat.Value.MinInstanceExecutionTime, PerModifierTimings[Stat.Key].MinInstanceExecutionTime)
679     Записывает в PerModifierTimings[Stat.Key].MaxInstanceExecutionTime значение FMath::Max(Stat.Value.MaxInstanceExecutionTime, PerModifierTimings[Stat.Key].MaxInstanceExecutionTime)
681   Иначе
683     Вызывает PerModifierTimings.Add(Stat)
```

<a id="sym-265711"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 689 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1502(MeshPartition::APreviewSection* PreviewSection)
```

Лямбда AST · строки 689–692

```
688 Захват лямбды — [&MergePerfTiming]
690 Вызывает MergePerfTiming(PreviewSection->GetBuildPerfStats())
691 Возвращает true
```

<a id="sym-265712"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 714 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1302::__anon7d109dee1602(ISubqueryContext& Context, RowHandle SubqueryRow, const FTypedElementUObjectColumn& MegaMeshModifierObject, const FMegaMeshReferenceColumn& MeshRefColumn, const FMegaMeshRowParentColumn&, FMegaMeshModifierTiming& TimingColumn)
```

Лямбда AST · строки 714–731

```
712 Захват лямбды — [&PerModifierTimings, MegaMesh]
715 Объявляет — FSoftObjectPath KeyPath(MegaMeshModifierObject.Object.Get());
717 Если (PerModifierTimings.Contains(KeyPath))
719   Записывает в TimingColumn.InstanceCount значение PerModifierTimings[KeyPath].InstanceCount
720   Записывает в TimingColumn.TotalTime значение PerModifierTimings[KeyPath].TotalExecutionTime
721   Записывает в TimingColumn.MinTime значение PerModifierTimings[KeyPath].MinInstanceExecutionTime
722   Записывает в TimingColumn.MaxTime значение PerModifierTimings[KeyPath].MaxInstanceExecutionTime
724 Иначе
726   Записывает в TimingColumn.InstanceCount значение 0
727   Записывает в TimingColumn.TotalTime значение 0.0
728   Записывает в TimingColumn.MinTime значение 0.0
729   Записывает в TimingColumn.MaxTime значение 0.0
```

<a id="sym-265713"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 750 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1702(IQueryContext& Context, RowHandle Row, FTypedElementRowReferenceColumn& RowRefColumn, FMegaMeshRowParentColumn& HierarchyColumn, FMegaMeshPriorityColumn& LayerIndex, FMegaMeshLayerNameColumn& LayerName, FMegaMeshDrawBoundsColumn& DrawBounds)
```

Лямбда AST · строки 750–763

```
749 Захват лямбды — []
751 Перебор — for (TPair<RowHandle, int> ChildModifierRow : HierarchyColumn.ChildrenSet)
753   Объявляет — FQueryResult DefinitionQueryResult = Context.RunSubquery(0, ChildModifierRow.Key, Queries::CreateSubqueryCallbackBinding([LayerName, DrawBounds](ISubqueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(ObjectColumn.Object.Get()); Modifier != nullptr) { Modifier->SetDrawBounds(DrawBounds.bEnabled); } }));
762 Вызывает Context.RemoveColumns<FMegaMeshUpdatedTag>(Row)
```

<a id="sym-265714"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1702::__anon7d109dee1802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 754 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1702::__anon7d109dee1802(ISubqueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 754–759

```
753 Захват лямбды — [LayerName, DrawBounds]
755 Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(ObjectColumn.Object.Get()); Modifier != nullptr)
757   Вызывает Modifier->SetDrawBounds(DrawBounds.bEnabled)
```

<a id="sym-265715"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 779 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1902(IQueryContext& Context, RowHandle BaseRow)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [this]
780 Вызывает bShouldResolveBoundsFiltering.store(true)
```

<a id="sym-265716"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 793 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1a02(IQueryContext& Context, RowHandle BaseRow)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [this]
794 Вызывает bShouldResolveBoundsFiltering.store(true)
```

<a id="sym-265717"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 806 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::RegisterQueries::__anon7d109dee1b02(IQueryContext& Context, RowHandle BaseRow)
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — [this]
807 Вызывает bShouldResolveBoundsFiltering.store(true)
```

<a id="sym-265718"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetConstructors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 818 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetConstructors(Editor::DataStorage::ICoreProvider & DataStorage,Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 818–890

```
821 Объявляет — using namespace Editor::DataStorage::Queries;
823 Объявляет — Editor::DataStorage::IUiProvider::FPurposeID DefaultOutlinerLabelID( Editor::DataStorage::IUiProvider::FPurposeInfo( "SceneOutliner", "RowLabel", NAME_None).GeneratePurposeID());
827 Объявляет — Editor::DataStorage::IUiProvider::FPurposeID DefaultOutlinerCellID( Editor::DataStorage::IUiProvider::FPurposeInfo( "SceneOutliner", "Cell", NAME_None).GeneratePurposeID());
831 Объявляет — Editor::DataStorage::IUiProvider::FPurposeID SceneOutlinerHeaderID( IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID());
834 Объявляет — Editor::DataStorage::IUiProvider::FPurposeInfo OutlinerPurpose( TEXT("MegaMesh"), TEXT("Outliner"), NAME_None, Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("MegaMeshOutlinerPurposeDesc", "Purpose for generic Mesh Partition Outliner uses"), DefaultOutlinerCellID);
840 Объявляет — Editor::DataStorage::IUiProvider::FPurposeInfo HeaderPurpose( TEXT("MegaMesh"), TEXT("OutlinerHeader"), NAME_None, Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("MegaMeshOutlinerHeaderPurposeDesc", "Purpose for generic Mesh Partition Outliner Header uses"), SceneOutlinerHeaderID);
846 Объявляет — Editor::DataStorage::IUiProvider::FPurposeInfo LayerNamePurpose( TEXT("MegaMesh"), TEXT("Outliner"), TEXT("LayerName"), Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("MegaMeshLayerNamePurposeDesc", "Purpose for displaying layer names"), DefaultOutlinerLabelID);
852 Объявляет — Editor::DataStorage::IUiProvider::FPurposeInfo BuildCostPurpose( TEXT("MegaMesh"), TEXT("Outliner"), TEXT("BuildCost"), Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("MegaMeshOutlinerModifierPurposeDesc", "Purpose for BuildCost widgets in the Mesh Partition Outliner"), OutlinerPurpose.GeneratePurposeID());
858 Вызывает DataStorageUi.RegisterWidgetPurpose(LayerNamePurpose)
859 Вызывает DataStorageUi.RegisterWidgetPurpose(OutlinerPurpose)
860 Вызывает DataStorageUi.RegisterWidgetPurpose(HeaderPurpose)
861 Вызывает DataStorageUi.RegisterWidgetPurpose(BuildCostPurpose)
863 Вызывает DataStorageUi.RegisterWidgetFactory<FNameWidgetHeaderConstructor>(DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
864 Вызывает DataStorageUi.RegisterWidgetFactory<FMeshPartitionTypeInfoHeaderConstructor>(DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FTypedElementClassTypeInfoColumn>())
865 Вызывает DataStorageUi.RegisterWidgetFactory<FMeshPartitionTypeInfoCellConstructor>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FTypedElementClassTypeInfoColumn>())
867 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshNameWidgetConstructorDelegator>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
868 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshLayerNameWidgetConstructor>(DataStorageUi.FindPurpose(LayerNamePurpose.GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FIsMegaMeshDefinitionLayerTag>())
869 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshModifierNameWidgetConstructor>(DataStorageUi.FindPurpose(LayerNamePurpose.GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FIsMegaMeshModifierTag>())
871 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshVisibilityWidgetHeaderConstructor>( DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FMegaMeshDrawBoundsColumn>())
873 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshVisibilityFlagWidget>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FMegaMeshDrawBoundsColumn>())
875 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshLayerBuildWidgetHeaderConstructor>( DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FMegaMeshBuildUpToThisLayerColumn>())
877 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshLayerBuildWidget>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FMegaMeshBuildUpToThisLayerColumn>())
879 Вызывает DataStorageUi.RegisterWidgetFactory<MeshPartition::FHierarchyWidget>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FMegaMeshRowParentColumn>())
880 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshBuildCostWidgetHeaderConstructor>( DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FMegaMeshModifierTiming>())
883 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshBuildCostWidgetConstructorDelegator>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FMegaMeshModifierTiming>())
884 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshBuildCostWidgetConstructor>(DataStorageUi.FindPurpose(BuildCostPurpose.GeneratePurposeID()), TColumn<FMegaMeshModifierTiming>() && TColumn<FIsMegaMeshModifierTag>())
885 Вызывает DataStorageUi.RegisterWidgetFactory<FMegaMeshBuildCostAggregateWidgetConstructor>(DataStorageUi.FindPurpose(BuildCostPurpose.GeneratePurposeID()), TColumn<FMegaMeshModifierTiming>() && TColumn<FIsMegaMeshDefinitionLayerTag>())
887 Вызывает DataStorageUi.RegisterWidgetFactory<FParentActorWidgetHeaderConstructor>(DataStorageUi.FindPurpose(HeaderPurpose.GeneratePurposeID()), TColumn<FParentActorRefColumn>())
888 Вызывает DataStorageUi.RegisterWidgetFactory<FParentActorWidgetConstructor>(DataStorageUi.FindPurpose(OutlinerPurpose.GeneratePurposeID()), TColumn<FParentActorRefColumn>())
```

<a id="sym-265719"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetPurposes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 892 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::RegisterWidgetPurposes(Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 892–894

```
893 Пустое тело функции.
```

<a id="sym-265720"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::PreShutdown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 896 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::PreShutdown(Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 896–915

```
898 Ветка препроцессора — #if WITH_EDITOR
899   Если (UTedsOutlinerWidgetFactory* Factory = DataStorage.FindFactory<UTedsOutlinerWidgetFactory>())
901     Вызывает Factory->UnregisterExternalFilterProvider(FName("MeshPartition"))
905 Если (UMeshPartitionEditorSubsystem* EditorSubsystem = UMeshPartitionEditorSubsystem::Get())
907   Вызывает EditorSubsystem->OnMegaMeshChanged().RemoveAll(this)
910 Вызывает DataStorage.OnUpdateCompleted().RemoveAll(this)
912 Ветка препроцессора — #if WITH_EDITOR
913   Вызывает FEditorDelegates::MapChange.RemoveAll(this)
```

<a id="sym-265721"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::OnMegaMeshChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 917 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::OnMegaMeshChanged(const FOnChangedEventInfo & Info)
```

Передаёт управление bShouldResolveBoundsFiltering.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает bShouldResolveBoundsFiltering.store(true)
```

<a id="sym-265722"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 922 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys()
```

AST · строки 922–992

```
924 Объявляет — using namespace UE::Editor::DataStorage;
926 Если (!bShouldUpdateModifierSortKeys.exchange(false))
928   Завершает вызов без значения
931 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
933 Объявляет — FRowHandleArray ModifierRows;
934 Вызывает DataStorage->RunQuery(MegaMeshModifierQueryRW, Queries::CreateDirectQueryCallbackBinding( [&ModifierRows](IDirectQueryContext& Context, const RowHandle* Rows) { ModifierRows.Append(FRowHandleArrayView(Rows, Context.GetRowCount(), FRowHandleArrayView::EFlags::IsUnique)); }))
940 Объявляет — TMap<TWeakObjectPtr<AMeshPartition>, TArray<RowHandle>> ModifiersPerMegaMesh;
942 Перебор — for (RowHandle ModifierRow : ModifierRows.GetRows())
944   Объявляет — FMegaMeshReferenceColumn* RefColumn = DataStorage->GetColumn<FMegaMeshReferenceColumn>(ModifierRow);
945   Если (RefColumn && RefColumn->Mesh.IsValid() )
947     Вызывает ModifiersPerMegaMesh.FindOrAdd(RefColumn->Mesh).Add(ModifierRow)
951 Перебор — for (TTuple< TWeakObjectPtr<AMeshPartition>, TArray<RowHandle> > MapEntry : ModifiersPerMegaMesh)
953   Объявляет — UMeshPartitionDefinition* Definition = MapEntry.Key.Get()->GetMeshPartitionDefinition();
955   Объявляет — TArray<FModifierDesc> ModifierDescriptors;
956   Объявляет — TMap<FSoftObjectPath, UModifierComponent*> DescriptorToModifier;
958   Перебор — for (RowHandle ModifierRow : MapEntry.Value)
960     Объявляет — FTypedElementUObjectColumn* Object = DataStorage->GetColumn<FTypedElementUObjectColumn>(ModifierRow);
961     Если (UModifierComponent* Modifier = Cast<UModifierComponent>(Object->Object); Modifier != nullptr)
963       Объявляет — FModifierDesc Descriptor(*Modifier);
964       Вызывает ModifierDescriptors.Add(Descriptor)
965       Вызывает DescriptorToModifier.Add(Descriptor.ModifierPath, Modifier)
969   Если (Definition)
971     Вызывает SortModifierDescriptors(Definition->GetModifierTypePriorities(), ModifierDescriptors)
973   Иначе
975     Вызывает SortModifierDescriptors(TConstArrayView<FName>(), ModifierDescriptors)
978   Объявляет — TArray<FModifierDesc>::TConstIterator Iterator = ModifierDescriptors.CreateConstIterator();
979   Цикл с условием — while (Iterator)
981     Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(*DescriptorToModifier.Find(Iterator->ModifierPath)));
983     Объявляет — FMegaMeshModifierSortColumn* SortColumn = DataStorage->GetColumn<FMegaMeshModifierSortColumn>(ModifierRow);
984     Если (SortColumn)
986       Записывает в SortColumn->SortKey значение Iterator.GetIndex()
988     Операция — Iterator++
```

<a id="sym-265723"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys::__anon7d109dee1c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 936 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::GenerateModifierSortKeys::__anon7d109dee1c02(IDirectQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [&ModifierRows]
937 Вызывает ModifierRows.Append(FRowHandleArrayView(Rows, Context.GetRowCount(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-265724"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 994 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering()
```

AST · строки 994–1095

```
996 Объявляет — using namespace Editor::DataStorage;
997 Объявляет — using namespace Editor::DataStorage::Queries;
999 Если (!bShouldResolveBoundsFiltering.exchange(false))
1001   Завершает вызов без значения
1004 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1007 Объявляет — TArray<RowHandle> MegaMeshRows;
1008 Объявляет — TArray<RowHandle> ModifierRows;
1009 Объявляет — RowHandle BoundsFilterObjectRow = InvalidRowHandle;
1011 Вызывает DataStorage->RunQuery(MegaMeshQuery, CreateDirectQueryCallbackBinding( [&MegaMeshRows](IDirectQueryContext& Context, RowHandle Row) { MegaMeshRows.Add(Row); }) )
1019 Вызывает DataStorage->RunQuery(MegaMeshModifierQueryRW, CreateDirectQueryCallbackBinding( [&ModifierRows](IDirectQueryContext& Context, RowHandle Row) { ModifierRows.Add(Row); }) )
1027 Перебор — for (RowHandle ModifierRow : ModifierRows)
1029   Вызывает DataStorage->RemoveColumns<FMegaMeshAffectsFilterBounds>(ModifierRow)
1032 Вызывает DataStorage->RunQuery(BoundsFilterObjectQuery, CreateDirectQueryCallbackBinding( [&BoundsFilterObjectRow](IDirectQueryContext& Context, RowHandle Row) { BoundsFilterObjectRow = Row; }) )
1040 Объявляет — FBox TargetBounds;
1041 Объявляет — bool bHasBounds = false;
1043 Если (BoundsFilterObjectRow != InvalidRowHandle)
1045   Объявляет — FTypedElementUObjectColumn* ObjCol = DataStorage->GetColumn<FTypedElementUObjectColumn>(BoundsFilterObjectRow);
1046   Если (ObjCol)
1048     Если (AActor* Actor = Cast<AActor>(ObjCol->Object); Actor != nullptr)
1050       Записывает в TargetBounds значение Actor->GetComponentsBoundingBox()
1051       Записывает в bHasBounds значение true
1057 Если (bHasBounds)
1059   Перебор — for (RowHandle MegaMeshRow : MegaMeshRows)
1061     Объявляет — FTypedElementUObjectColumn* ObjectCol = DataStorage->GetColumn<FTypedElementUObjectColumn>(MegaMeshRow);
1062     Если (!ObjectCol)
1064       Переходит к следующей итерации — continue;
1066     Если (AMeshPartition* MegaMesh = Cast<AMeshPartition>(ObjectCol->Object); MegaMesh != nullptr)
1068       Объявляет — UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent());
1069       Если (!EditorComponent)
1071         Переходит к следующей итерации — continue;
1074       Объявляет — TArray<UModifierComponent*> AffectingModifiers;
1075       Объявляет — TArray<FBox> BoundsToCheck;
1076       Вызывает BoundsToCheck.Add(TargetBounds)
1077       Вызывает EditorComponent->GetModifiersAffectingBounds(AffectingModifiers, BoundsToCheck)
1079       Перебор — for (UModifierComponent* Modifier : AffectingModifiers)
1081         Если (Modifier->IsBase())
1083           Переходит к следующей итерации — continue;
1086         Объявляет — RowHandle ModifierRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Modifier));
1087         Если (ModifierRow != InvalidRowHandle)
1089           Вызывает DataStorage->AddColumn<FMegaMeshAffectsFilterBounds>(ModifierRow)
```

<a id="sym-265725"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1014 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1d02(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 1014–1016

```
1013 Захват лямбды — [&MegaMeshRows]
1015 Вызывает MegaMeshRows.Add(Row)
```

<a id="sym-265726"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1022 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1e02(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — [&ModifierRows]
1023 Вызывает ModifierRows.Add(Row)
```

<a id="sym-265727"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1035 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveBoundsFiltering::__anon7d109dee1f02(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [&BoundsFilterObjectRow]
1036 Записывает в BoundsFilterObjectRow значение Row
```

<a id="sym-265728"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1097 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows()
```

AST · строки 1097–1281

```
1099 Объявляет — using namespace Editor::DataStorage;
1100 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1102 Объявляет — FRowHandleArray UnresolvedRows;
1104 Вызывает DataStorage->RunQuery(UnresolvedRetrievalQuery, Queries::CreateDirectQueryCallbackBinding( [&UnresolvedRows](IDirectQueryContext& Context, const RowHandle* Rows) { UnresolvedRows.Append(FRowHandleArrayView(Rows, Context.GetRowCount(), FRowHandleArrayView::EFlags::IsUnique)); }))
1111 Объявляет — constexpr uint32 UngroupedLayerIndex = TNumericLimits<uint32>::Max();
1113 Перебор — for (RowHandle ComponentRow : UnresolvedRows.GetRows())
1115   Если (const FUnresolvedMegaMeshLayer* UnresolvedLayer = DataStorage->GetColumn<FUnresolvedMegaMeshLayer>(ComponentRow))
1117     Объявляет — FString LayerKey = "";
1118     Объявляет — RowHandle ParentRow = InvalidRowHandle;
1119     Объявляет — FName LayerName = UnresolvedLayer->Layer;
1120     Объявляет — uint32 LayerStackIndex = 0;
1122     Если (FTypedElementUObjectColumn* Object = DataStorage->GetColumn<FTypedElementUObjectColumn>(ComponentRow))
1124       Если (MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(Object->Object); Modifier != nullptr)
1126         Если (FMegaMeshReferenceColumn* MeshRef = DataStorage->GetColumn<FMegaMeshReferenceColumn>(ComponentRow))
1128           Объявляет — TWeakObjectPtr<AMeshPartition> MegaMeshInstance = MeshRef->Mesh;
1130           Если (MegaMeshInstance.IsValid())
1132             Записывает в ParentRow значение DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(MegaMeshInstance.Get()))
1133             Если (!DataStorage->IsRowAvailable(ParentRow))
1136               Переходит к следующей итерации — continue;
1141             Объявляет — const UMeshPartitionEditorComponent* const EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshInstance->GetMeshPartitionComponent());
1142             Записывает в LayerStackIndex значение EditorComponent ? EditorComponent->GetModifierLayerIndex(UnresolvedLayer->Layer) : UngroupedLayerIndex
1144             Если (LayerStackIndex == UngroupedLayerIndex)
1146               Записывает в LayerName значение TEXT("Unassigned Modifiers")
1148             Записывает в LayerKey значение UMegaMeshEditorUISubsystem::Local::GenerateLayerMapKey(LayerStackIndex, *MegaMeshInstance)
1157     Объявляет — RowHandle LayerRow = DataStorage->LookupMappedRow(UMegaMeshEditorUISubsystem::Local::MegaMeshMappingDomain, FMapKeyView(LayerKey));
1158     Если (DataStorage->IsRowAvailable(LayerRow))
1162     Иначе
1162       Если (LayerRow != InvalidRowHandle)
1168         Переходит к следующей итерации — continue;
1170       Иначе
1175         Записывает в LayerRow значение DataStorage->AddRow(MegaMeshDefinitionLayerTable)
1177         Вызывает DataStorage->AddColumn(LayerRow, FTypedElementLabelColumn{ .Label = LayerName.ToString() })
1178         Вызывает DataStorage->AddColumn(LayerRow, FMegaMeshLayerNameColumn{ .Name = LayerName })
1179         Вызывает DataStorage->AddColumn(LayerRow, FTypedElementRowReferenceColumn{ .Row = ParentRow })
1180         Вызывает DataStorage->AddColumn(LayerRow, FMegaMeshRowParentColumn{ .Parent = ParentRow })
1181         Вызывает DataStorage->SetParentRow(MegaMeshHierarchy, LayerRow, ParentRow)
1182         Вызывает DataStorage->AddColumn(LayerRow, FMegaMeshPriorityColumn{ .Priority = LayerStackIndex })
1183         Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(LayerRow)
1185         Если (DataStorage->HasColumns<FIsMegaMeshActiveInOutlinerTag>(ParentRow))
1187           Вызывает DataStorage->AddColumns<FIsMegaMeshActiveInOutlinerTag>(LayerRow)
1193         Объявляет — FMegaMeshRowParentColumn* MeshHierarchyData = DataStorage->GetColumn< FMegaMeshRowParentColumn>(ParentRow);
1194         Если (MeshHierarchyData != nullptr)
1196           Вызывает MeshHierarchyData->ChildrenSet.Add(LayerRow, 0)
1197           Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(ParentRow)
1201         Объявляет — FTedsOutlinerContextMenuColumn PlaceholderSection;
1203         Если (LayerStackIndex != UngroupedLayerIndex)
1205           Записывает в PlaceholderSection.OnCreateContextMenu значение MakeShared<FTedsOutlinerContextMenuDelegate>()
1206           Вызывает PlaceholderSection.OnCreateContextMenu->BindLambda([LayerRow, LayerName](UToolMenu* ToolMenu, SSceneOutliner& SceneOutliner) { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (DataStorage == nullptr) { return; } FToolMenuSection& Section = ToolMenu->AddSection("Layer Actions", LOCTEXT("LayerActionsTitle", "Layer Actions")); Section.AddMenuEntry ( "LayerActionMakeActiveLayer", LOCTEXT("LayerActionMakeActive_Title", "Make Layer Active"), LOCTEXT("LayerActionMakeActive_ToolTip", "Make the selected layer active, assign newly created modifiers with place modifier tool to this layer."), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([LayerRow, LayerName, DataStorage]() { const UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>(); if (!Factory) { return; } RowHandle PreviousActiveLayer = InvalidRowHandle; DataStorage->RunQuery(Factory->ActiveLayerQuery, Queries::CreateDirectQueryCallbackBinding( [&PreviousActiveLayer](IDirectQueryContext& Context, const RowHandle Row) { ensure(PreviousActiveLayer == InvalidRowHandle); PreviousActiveLayer = Row; })); if (PreviousActiveLayer != InvalidRowHandle) { DataStorage->RemoveColumn<FMegaMeshActiveLayerTag>(PreviousActiveLayer); } DataStorage->AddColumns<FMegaMeshActiveLayerTag>(LayerRow); }), FCanExecuteAction::CreateLambda([LayerRow, LayerName, DataStorage]() -> bool { return !DataStorage->HasColumns<FMegaMeshActiveLayerTag>(LayerRow); }) ) ); })
1254           Вызывает DataStorage->AddColumn(LayerRow, MoveTemp(PlaceholderSection))
1259         Вызывает DataStorage->MapRow(UMegaMeshEditorUISubsystem::Local::MegaMeshMappingDomain, FMapKey(LayerKey), LayerRow)
1262     Вызывает DataStorage->AddColumn(ComponentRow, FTypedElementRowReferenceColumn{ .Row = LayerRow })
1264     Если (DataStorage->HasColumns<FIsMegaMeshActiveInOutlinerTag>(LayerRow))
1266       Вызывает DataStorage->AddColumns<FIsMegaMeshActiveInOutlinerTag>(ComponentRow)
1269     Объявляет — FMegaMeshRowParentColumn* LayerHierarchyData = DataStorage->GetColumn< FMegaMeshRowParentColumn>(LayerRow);
1270     Если (LayerHierarchyData != nullptr)
1272       Вызывает LayerHierarchyData->ChildrenSet.Add(ComponentRow, 0)
1274     Вызывает DataStorage->AddColumn(ComponentRow, FMegaMeshRowParentColumn{ .Parent = LayerRow })
1275     Вызывает DataStorage->SetParentRow(MegaMeshHierarchy, ComponentRow, LayerRow)
1276     Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(ComponentRow)
1277     Вызывает DataStorage->RemoveColumns<FUnresolvedMegaMeshLayer>(ComponentRow)
```

<a id="sym-265729"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1106 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2002(IDirectQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 1106–1108

```
1105 Захват лямбды — [&UnresolvedRows]
1107 Вызывает UnresolvedRows.Append(FRowHandleArrayView(Rows, Context.GetRowCount(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-265730"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1207 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102(UToolMenu* ToolMenu, SSceneOutliner& SceneOutliner)
```

Лямбда AST · строки 1207–1252

```
1206 Захват лямбды — [LayerRow, LayerName]
1208 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1209 Если (DataStorage == nullptr)
1211   Завершает вызов без значения
1214 Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("Layer Actions", LOCTEXT("LayerActionsTitle", "Layer Actions"));
1215 Вызывает Section.AddMenuEntry ( "LayerActionMakeActiveLayer", LOCTEXT("LayerActionMakeActive_Title", "Make Layer Active"), LOCTEXT("LayerActionMakeActive_ToolTip", "Make the selected layer active, assign newly created modifiers with place modifier tool to this layer."), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([LayerRow, LayerName, DataStorage]() { const UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>(); if (!Factory) { return; } RowHandle PreviousActiveLayer = InvalidRowHandle; DataStorage->RunQuery(Factory->ActiveLayerQuery, Queries::CreateDirectQueryCallbackBinding( [&PreviousActiveLayer](IDirectQueryContext& Context, const RowHandle Row) { ensure(PreviousActiveLayer == InvalidRowHandle); PreviousActiveLayer = Row; })); if (PreviousActiveLayer != InvalidRowHandle) { DataStorage->RemoveColumn<FMegaMeshActiveLayerTag>(PreviousActiveLayer); } DataStorage->AddColumns<FMegaMeshActiveLayerTag>(LayerRow); }), FCanExecuteAction::CreateLambda([LayerRow, LayerName, DataStorage]() -> bool { return !DataStorage->HasColumns<FMegaMeshActiveLayerTag>(LayerRow); }) ) )
```

<a id="sym-265731"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1224 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2202()
```

Лямбда AST · строки 1224–1244

```
1223 Захват лямбды — [LayerRow, LayerName, DataStorage]
1225 Объявляет — const UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>();
1226 Если (!Factory)
1228   Завершает вызов без значения
1231 Объявляет — RowHandle PreviousActiveLayer = InvalidRowHandle;
1232 Вызывает DataStorage->RunQuery(Factory->ActiveLayerQuery, Queries::CreateDirectQueryCallbackBinding( [&PreviousActiveLayer](IDirectQueryContext& Context, const RowHandle Row) { ensure(PreviousActiveLayer == InvalidRowHandle); PreviousActiveLayer = Row; }))
1239 Если (PreviousActiveLayer != InvalidRowHandle)
1241   Вызывает DataStorage->RemoveColumn<FMegaMeshActiveLayerTag>(PreviousActiveLayer)
1243 Вызывает DataStorage->AddColumns<FMegaMeshActiveLayerTag>(LayerRow)
```

<a id="sym-265732"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2202::__anon7d109dee2302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1234 · function

```
UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2202::__anon7d109dee2302(IDirectQueryContext& Context, const RowHandle Row)
```

Лямбда AST · строки 1234–1237

```
1233 Захват лямбды — [&PreviousActiveLayer]
1235 Вызывает ensure(PreviousActiveLayer == InvalidRowHandle)
1236 Записывает в PreviousActiveLayer значение Row
```

<a id="sym-265733"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1247 · function

```
bool UE::MeshPartition::UMegaMeshTedsFactory::ResolveLayerRows::__anon7d109dee2102::__anon7d109dee2402()
```

Лямбда AST · строки 1247–1249

```
1246 Захват лямбды — [LayerRow, LayerName, DataStorage]
1248 Возвращает !DataStorage->HasColumns<FMegaMeshActiveLayerTag>(LayerRow)
```

<a id="sym-265734"></a>

## UE::MeshPartition::UMegaMeshTedsFactory::CleanMegaMeshRows

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionTedsFactory.cpp, строка 1283 · function

```
void UE::MeshPartition::UMegaMeshTedsFactory::CleanMegaMeshRows(uint32 MapFlags)
```

AST · строки 1283–1289

```
1285 Объявляет — using namespace Editor::DataStorage;
1286 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1288 Вызывает DataStorage->RemoveAllRowsWith<FIsMegaMeshDefinitionLayerTag>()
```

<a id="sym-265735"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance()
```

Границы Ctags · строки 19–22

```
21 Возвращает MakeShared<UE::MeshPartition::FToggleableConstraintNameCustomization>()
```

<a id="sym-265736"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 24 · function

```
void UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Границы Ctags · строки 24–147

```
26 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = StructHandle->GetChildHandle(TEXT("Name"));
27 Если (!ensure(NameHandle))
29   Завершает вызов без значения
32 Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(NameHandle.ToSharedRef());
36 Объявляет — TSharedPtr<SWidget> DefaultNameWidget, DefaultValueWidget;
37 Вызывает Row.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget)
40 Объявляет — TSharedPtr<SHorizontalBox> ValueContent;
41 Операция — Row.CustomWidget() .NameContent() [ // Use the name for the struct, not the channel property, so that user can rename it // if they want. StructHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(ValueContent, SHorizontalBox) ]
54 Объявляет — TSharedPtr<bool> ConstrainToDefinition = MakeShared<bool>();
56 Операция — ValueContent->AddSlot() [ DefaultValueWidget.ToSharedRef() ]
61 Вызывает DefaultValueWidget->SetVisibility(MakeAttributeLambda([ConstrainToDefinition]()->EVisibility { return *ConstrainToDefinition ? EVisibility::Collapsed : EVisibility::Visible; }))
67 Операция — ValueContent->AddSlot() [ SAssignNew(ComboBox, SSearchableComboBox) [ SNew(STextBlock) .Text_Lambda([NameHandle]()->FText { FName NameOut; NameHandle->GetValue(NameOut); return FText::FromName(NameOut); }) .Font(CustomizationUtils.GetRegularFont()) ] .Visibility_Lambda([ConstrainToDefinition]()->EVisibility { return *ConstrainToDefinition ? EVisibility::Visible : EVisibility::Collapsed; }) .OptionsSource(&ChannelOptions) .OnComboBoxOpening(FOnComboBoxOpening::CreateSPLambda(StructHandle, [StructHandle, this]() { bool bCurrentNameIsValidOption; ReinitializeOptions(StructHandle, bCurrentNameIsValidOption); })) // Gets called to generate each of the dropdown entries .OnGenerateWidget(SSearchableComboBox::FOnGenerateWidget::CreateSPLambda(StructHandle, [](TSharedPtr<FString> InComboString) ->TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromString(*InComboString)); })) .OnSelectionChanged(SSearchableComboBox::FOnSelectionChanged::CreateSPLambda(StructHandle, [NameHandle](TSharedPtr<FString> InSelectedItem, ESelectInfo::Type SelectInfo) { // Ignore programmatic selection changes; only write back on // genuine user input from the dropdown. if (SelectInfo == ESelectInfo::Direct) { return; } FName NewName(**InSelectedItem); NameHandle->SetValue(NewName); })) .SearchVisibility(EVisibility::Visible) ]
114 Операция — ValueContent->AddSlot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(4, 2)) .ToolTipText(LOCTEXT("ConstrainToDefinitionTooltip", "Constrain options to ones defined in the Mesh Partition Definition.")) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([ConstrainToDefinition](const ECheckBoxState NewState) { *ConstrainToDefinition = NewState == ECheckBoxState::Checked; }) .IsChecked_Lambda([ConstrainToDefinition]() -> ECheckBoxState { return *ConstrainToDefinition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(SImage) .Image(FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("MeshPartitionDefinition"))) ] ] ]
144 Объявляет — bool bCurrentNameIsValidOption = false;
145 Вызывает ReinitializeOptions(StructHandle, bCurrentNameIsValidOption)
146 Записывает в *ConstrainToDefinition значение bCurrentNameIsValidOption
```

<a id="sym-265737"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 62 · function

```
EVisibility UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0102()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [ConstrainToDefinition]
63 Возвращает *ConstrainToDefinition ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-265738"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 73 · function

```
FText UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0202()
```

Лямбда AST · строки 73–77

```
72 Захват лямбды — [NameHandle]
74 Объявляет — FName NameOut;
75 Вызывает NameHandle->GetValue(NameOut)
76 Возвращает FText::FromName(NameOut)
```

<a id="sym-265739"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 81 · function

```
EVisibility UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0302()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [ConstrainToDefinition]
82 Возвращает *ConstrainToDefinition ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-265740"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 86 · function

```
UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0402()
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [StructHandle, this]
87 Объявляет — bool bCurrentNameIsValidOption;
88 Вызывает ReinitializeOptions(StructHandle, bCurrentNameIsValidOption)
```

<a id="sym-265741"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 93 · function

```
TSharedRef<SWidget> UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0502(TSharedPtr<FString> InComboString)
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — []
94 Возвращает SNew(STextBlock) .Text(FText::FromString(*InComboString))
```

<a id="sym-265742"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 100 · function

```
UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0602(TSharedPtr<FString> InSelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 100–109

```
99 Захват лямбды — [NameHandle]
103 Если (SelectInfo == ESelectInfo::Direct)
105   Завершает вызов без значения
107 Объявляет — FName NewName(**InSelectedItem);
108 Вызывает NameHandle->SetValue(NewName)
```

<a id="sym-265743"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 123 · function

```
UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0702(const ECheckBoxState NewState)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [ConstrainToDefinition]
124 Записывает в *ConstrainToDefinition значение NewState == ECheckBoxState::Checked
```

<a id="sym-265744"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 127 · function

```
ECheckBoxState UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren::__anonbc32eabb0802()
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [ConstrainToDefinition]
128 Возвращает *ConstrainToDefinition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-265745"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 149 · function

```
void UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions(TSharedRef<IPropertyHandle> StructHandle,bool & bCurrentNameIsValidOption)
```

Границы Ctags · строки 149–208

```
151 Записывает в bCurrentNameIsValidOption значение false
153 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = StructHandle->GetChildHandle(TEXT("Name"));
154 Если (!ensure(NameHandle))
156   Завершает вызов без значения
159 Объявляет — FName CurrentName;
160 Объявляет — const FPropertyAccess::Result GetValueResult = NameHandle->GetValue(CurrentName);
166 Если (GetValueResult == FPropertyAccess::MultipleValues)
168   Если (ComboBox)
170     Вызывает ComboBox->RefreshOptions()
172   Завершает вызов без значения
176 Записывает в bCurrentNameIsValidOption значение CurrentName.IsNone()
179 Вызывает ChannelOptions.Reset()
180 Объявляет — FString GetOptionsFunctionName = StructHandle->GetProperty()->GetMetaData("GetOptions");
181 Если (ensureMsgf(!GetOptionsFunctionName.IsEmpty(), TEXT("Need a GetOptions MetaData tag on a " "FToggleableConstraintNameCustomization pointing to a function that gives valid options.")))
184   Объявляет — TArray<UObject*> OuterObjects;
185   Вызывает StructHandle->GetOuterObjects(OuterObjects)
187   Объявляет — TArray<FString> OptionStrings;
188   Вызывает PropertyEditorUtils::GetPropertyOptions(OuterObjects, GetOptionsFunctionName, OptionStrings, nullptr)
189   Вызывает Algo::Transform(OptionStrings, ChannelOptions, [](const FString& Str) { return MakeShared<FString>(Str); })
193 Если (ComboBox)
195   Вызывает ComboBox->RefreshOptions()
196   Объявляет — FString CurrentNameString = CurrentName.ToString();
197   Объявляет — TSharedPtr<FString>* ExistingOption = ChannelOptions.FindByPredicate([CurrentNameString](TSharedPtr<FString> String) { return String && *String == CurrentNameString; });
198   Если (ExistingOption)
200     Записывает в bCurrentNameIsValidOption значение true
201     Вызывает ComboBox->SetSelectedItem(*ExistingOption, ESelectInfo::Direct)
203   Иначе
205     Вызывает ComboBox->SetSelectedItem(MakeShared<FString>(CurrentNameString), ESelectInfo::Direct)
```

<a id="sym-265746"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions::__anonbc32eabb0902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 189 · function

```
UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions::__anonbc32eabb0902(const FString& Str)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает MakeShared<FString>(Str)
```

<a id="sym-265747"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions::__anonbc32eabb0a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.cpp, строка 197 · function

```
UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions::__anonbc32eabb0a02(TSharedPtr<FString> String)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [CurrentNameString]
197 Возвращает String && *String == CurrentNameString
```

<a id="sym-265748"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MeshPartition::FToggleableConstraintNameCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0266.md#sym-265735)

<a id="sym-265749"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeHeader

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.h, строка 24 · function

```
void UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–27

```
27 Пустое тело функции.
```

<a id="sym-265750"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.h, строка 29 · prototype

```
void UE::MeshPartition::FToggleableConstraintNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0266.md#sym-265736)

<a id="sym-265751"></a>

## UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/MeshPartitionToggleableConstraintNameCustomization.h, строка 37 · prototype

```
void UE::MeshPartition::FToggleableConstraintNameCustomization::ReinitializeOptions(TSharedRef<IPropertyHandle> StructHandle,bool & bCurrentNameIsValidOption)
```

[Разбор связанной реализации](symbols-0266.md#sym-265745)

<a id="sym-265752"></a>

## UE::MeshPartition::FSculptLayersModifiersController::FSculptLayersModifiersController

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 13 · function

```
UE::MeshPartition::FSculptLayersModifiersController::FSculptLayersModifiersController()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-265753"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 15 · function

```
FName UE::MeshPartition::FSculptLayersModifiersController::GetLayerName(const int32 InLayerIndex) const
```

AST · строки 15–24

```
18 Если (!ensure(Properties))
20   Возвращает NAME_None
23 Возвращает Properties->GetLayerName(InLayerIndex)
```

<a id="sym-265754"></a>

## UE::MeshPartition::FSculptLayersModifiersController::SetLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 26 · function

```
void UE::MeshPartition::FSculptLayersModifiersController::SetLayerName(const int32 InLayerIndex,const FName InName) const
```

AST · строки 26–35

```
29 Если (!ensure(Properties))
31   Завершает вызов без значения
34 Вызывает Properties->SetLayerName(InLayerIndex, InName)
```

<a id="sym-265755"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetLayerWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 37 · function

```
double UE::MeshPartition::FSculptLayersModifiersController::GetLayerWeight(const int32 InLayerIndex) const
```

AST · строки 37–53

```
40 Если (!ensure(Properties))
42   Возвращает 0.0
46 Если (!Properties->LayerWeights.IsValidIndex(InLayerIndex))
48   Вызывает UE_LOGF(LogMegaMeshEditorUI, Warning, "Sculpt Layer not found. Invalid index: %d.", InLayerIndex)
49   Возвращает INDEX_NONE
52 Возвращает Properties->LayerWeights[InLayerIndex]
```

<a id="sym-265756"></a>

## UE::MeshPartition::FSculptLayersModifiersController::SetLayerWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 55 · function

```
void UE::MeshPartition::FSculptLayersModifiersController::SetLayerWeight(const int32 InLayerIndex,const double InWeight,const EPropertyChangeType::Type ChangeType) const
```

AST · строки 55–64

```
58 Если (!ensure(Properties))
60   Завершает вызов без значения
63 Вызывает Properties->SetLayerWeight(InLayerIndex, InWeight, ChangeType)
```

<a id="sym-265757"></a>

## UE::MeshPartition::FSculptLayersModifiersController::GetNumMeshLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 66 · function

```
int32 UE::MeshPartition::FSculptLayersModifiersController::GetNumMeshLayers() const
```

AST · строки 66–73

```
68 Если (!ensure(Properties))
70   Возвращает INDEX_NONE
72 Возвращает Properties->LayerWeights.Num()
```

<a id="sym-265758"></a>

## UE::MeshPartition::FSculptLayersModifiersController::RefreshLayersStackView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/SculptLayersModifierController.cpp, строка 75 · function

```
void UE::MeshPartition::FSculptLayersModifiersController::RefreshLayersStackView() const
```

AST · строки 75–81

```
77 Если (LayersStackView.IsValid())
79   Вызывает LayersStackView->RefreshStackView()
```

<a id="sym-265759"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::FMegaMeshBuildCostWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 30 · function

```
UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::FMegaMeshBuildCostWidgetHeaderConstructor()
```

AST · строки 30–33

```
31 Инициализирует — : Super(StaticStruct())
32 Пустое тело функции.
```

<a id="sym-265760"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 35 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 35–49

```
39 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
45 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Scalability"))) .ToolTipText(LOCTEXT("MegaMeshBuildCostWidgetHeader", "Build Cost"))
```

<a id="sym-265761"></a>

## UE::MeshPartition::MegaMeshBuildCostWidgetLocals::GetColorForTime

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 57 · function

```
FColor UE::MeshPartition::MegaMeshBuildCostWidgetLocals::GetColorForTime(double Time,const FMegaMeshTimingStatistics & AggregateStatistics)
```

AST · строки 57–77

```
59 Объявляет — FColor Color;
62 Если (Time > (AggregateStatistics.TotalTimeMean + 2.0 * AggregateStatistics.TotalTimeStandardDeviation))
64   Записывает в Color значение FColor(162, 49, 49)
67 Иначе
67   Если (Time > (AggregateStatistics.TotalTimeMean + AggregateStatistics.TotalTimeStandardDeviation))
69     Записывает в Color значение FColor(189, 155, 68)
72   Иначе
74     Записывает в Color значение FColor(57, 136, 75)
76 Возвращает Color
```

<a id="sym-265762"></a>

## UE::MeshPartition::MegaMeshBuildCostWidgetLocals::GetBrushForTime

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 79 · function

```
const FSlateBrush * UE::MeshPartition::MegaMeshBuildCostWidgetLocals::GetBrushForTime(double Time,const FMegaMeshTimingStatistics & AggregateStatistics)
```

AST · строки 79–82

```
81 Возвращает FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildCostAggregate"))
```

<a id="sym-265763"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::FMegaMeshBuildCostWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 89 · function

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::FMegaMeshBuildCostWidgetConstructorDelegator()
```

AST · строки 89–92

```
90 Инициализирует — : Super(StaticStruct())
91 Пустое тело функции.
```

<a id="sym-265764"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 94 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 94–138

```
100 Если (DataStorage->IsRowAvailable(TargetRow))
102   Объявляет — Editor::DataStorage::IUiProvider::FWidgetConstructorPtr OutWidgetConstructorPtr;
104   Объявляет — auto AssignWidgetToColumn = [&OutWidgetConstructorPtr](Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutWidgetConstructorPtr = WidgetConstructor; return false; };
112   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> RowColumns;
113   Вызывает DataStorage->ListColumns(TargetRow, [&RowColumns](const UScriptStruct& ColumnType) { RowColumns.Emplace(&ColumnType); return true; })
119   Объявляет — const UE::Editor::DataStorage::IUiProvider::FPurposeID PurposeID = UE::Editor::DataStorage::IUiProvider::FPurposeInfo("MegaMesh", "Outliner", "BuildCost").GeneratePurposeID();
120   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(PurposeID), UE::Editor::DataStorage::IUiProvider::EMatchApproach::LongestMatch, RowColumns, Arguments, AssignWidgetToColumn)
123   Если (OutWidgetConstructorPtr)
125     Объявляет — TSharedPtr<SWidget> Widget = DataStorageUi->ConstructWidget(WidgetRow, *OutWidgetConstructorPtr, Arguments);
127     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
137 Возвращает SNew(SBox)
```

<a id="sym-265765"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget::__anonbfeb3ee00102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 105 · function

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget::__anonbfeb3ee00102(Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [&OutWidgetConstructorPtr]
106 Записывает в OutWidgetConstructorPtr значение WidgetConstructor
107 Возвращает false
```

<a id="sym-265766"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget::__anonbfeb3ee00202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 114 · function

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget::__anonbfeb3ee00202(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [&RowColumns]
115 Вызывает RowColumns.Emplace(&ColumnType)
116 Возвращает true
```

<a id="sym-265767"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::FMegaMeshBuildCostWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 144 · function

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::FMegaMeshBuildCostWidgetConstructor()
```

AST · строки 144–147

```
145 Инициализирует — : Super(StaticStruct())
146 Пустое тело функции.
```

<a id="sym-265768"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 149 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 149–165

```
156 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshBuildCostWidget, TargetRow, WidgetRow) .UseAggregateView(false) .ToolTip(SNew(SBuildStatsToolTip).DataStorage(DataStorage).TargetRow(TargetRow)) ]
```

<a id="sym-265769"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 172 · function

```
void UE::MeshPartition::SMegaMeshBuildCostWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 172–210

```
174 Записывает в TargetRow значение InTargetRow
175 Записывает в WidgetRow значение InWidgetRow
177 Объявляет — bool bUseAggregateView = InArgs._UseAggregateView.Get();
179 Если (!bUseAggregateView)
181   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SMegaMeshBuildCostWidget::GetLabel) .ColorAndOpacity(this, &SMegaMeshBuildCostWidget::GetColor) ] ]
194 Иначе
196   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(this, &SMegaMeshBuildCostWidget::GetAggregateImageBrush) .ColorAndOpacity(this, &SMegaMeshBuildCostWidget::GetAggregateColor) ] ]
```

<a id="sym-265770"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 212 · function

```
FText UE::MeshPartition::SMegaMeshBuildCostWidget::GetLabel() const
```

AST · строки 212–228

```
214 Объявляет — UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
215 Объявляет — FNumberFormattingOptions Options;
216 Записывает в Options.MinimumFractionalDigits значение 3
218 Если (DataStorage)
220   Объявляет — FMegaMeshModifierTiming* TimingData = DataStorage->GetColumn<FMegaMeshModifierTiming>(TargetRow);
221   Если (TimingData)
223     Возвращает FText::AsNumber(TimingData->TotalTime, &Options)
227 Возвращает LOCTEXT("MegaMeshLayerNameLabel", "N/A")
```

<a id="sym-265771"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 230 · function

```
FSlateColor UE::MeshPartition::SMegaMeshBuildCostWidget::GetColor() const
```

AST · строки 230–255

```
232 Объявляет — FColor Color = FColor::Green;
233 Объявляет — using namespace UE::Editor::DataStorage;
234 Объявляет — UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
235 Если (DataStorage)
237   Объявляет — FMegaMeshReferenceColumn* MegaMeshRef = DataStorage->GetColumn<FMegaMeshReferenceColumn>(TargetRow);
238   Если (!MegaMeshRef || !MegaMeshRef->Mesh.IsValid())
240     Возвращает FSlateColor()
243   Объявляет — AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(MegaMeshRef->Mesh.Get());
244   Объявляет — RowHandle MegaMeshRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(MegaMeshInstance));
246   Объявляет — FMegaMeshTimingStatistics* TimingStats = DataStorage->GetColumn<FMegaMeshTimingStatistics>(MegaMeshRow);
247   Объявляет — FMegaMeshModifierTiming* TimingData = DataStorage->GetColumn<FMegaMeshModifierTiming>(TargetRow);
248   Если (TimingData && TimingStats)
250     Записывает в Color значение MegaMeshBuildCostWidgetLocals::GetColorForTime(TimingData->TotalTime, *TimingStats)
254 Возвращает FSlateColor(Color)
```

<a id="sym-265772"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateImageBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 257 · function

```
const FSlateBrush * UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateImageBrush() const
```

AST · строки 257–282

```
259 Объявляет — using namespace UE::Editor::DataStorage;
260 Объявляет — UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
261 Если (DataStorage)
263   Объявляет — FMegaMeshReferenceColumn* MegaMeshRef = DataStorage->GetColumn<FMegaMeshReferenceColumn>(TargetRow);
264   Если (!MegaMeshRef || !MegaMeshRef->Mesh.IsValid())
266     Возвращает nullptr
269   Объявляет — AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(MegaMeshRef->Mesh.Get());
270   Объявляет — RowHandle MegaMeshRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(MegaMeshInstance));
272   Объявляет — FMegaMeshTimingStatistics* TimingStats = DataStorage->GetColumn<FMegaMeshTimingStatistics>(MegaMeshRow);
273   Объявляет — FMegaMeshModifierTiming* TimingData = DataStorage->GetColumn<FMegaMeshModifierTiming>(TargetRow);
274   Если (TimingData && TimingStats)
276     Возвращает MegaMeshBuildCostWidgetLocals::GetBrushForTime(TimingData->MaxTime, *TimingStats)
280 Вызывает ensure(false)
281 Возвращает nullptr
```

<a id="sym-265773"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 284 · function

```
FSlateColor UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateColor() const
```

AST · строки 284–309

```
286 Объявляет — FColor Color = FColor::Green;
287 Объявляет — using namespace UE::Editor::DataStorage;
288 Объявляет — UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
289 Если (DataStorage)
291   Объявляет — FMegaMeshReferenceColumn* MegaMeshRef = DataStorage->GetColumn<FMegaMeshReferenceColumn>(TargetRow);
292   Если (!MegaMeshRef || !MegaMeshRef->Mesh.IsValid())
294     Возвращает FSlateColor()
297   Объявляет — AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(MegaMeshRef->Mesh.Get());
298   Объявляет — RowHandle MegaMeshRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(MegaMeshInstance));
300   Объявляет — FMegaMeshTimingStatistics* TimingStats = DataStorage->GetColumn<FMegaMeshTimingStatistics>(MegaMeshRow);
301   Объявляет — FMegaMeshModifierTiming* TimingData = DataStorage->GetColumn<FMegaMeshModifierTiming>(TargetRow);
302   Если (TimingData && TimingStats)
304     Записывает в Color значение MegaMeshBuildCostWidgetLocals::GetColorForTime(TimingData->MaxTime, *TimingStats)
308 Возвращает FSlateColor(Color)
```

<a id="sym-265774"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 311 · function

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorage()
```

AST · строки 311–315

```
313 Объявляет — using namespace UE::Editor::DataStorage;
314 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-265775"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 317 · function

```
UE::Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageUI()
```

AST · строки 317–321

```
319 Объявляет — using namespace UE::Editor::DataStorage;
320 Возвращает GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
```

<a id="sym-265776"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 323 · function

```
UE::Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageCompatibility()
```

AST · строки 323–327

```
325 Объявляет — using namespace UE::Editor::DataStorage;
326 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-265777"></a>

## UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::FMegaMeshBuildCostAggregateWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 334 · function

```
UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::FMegaMeshBuildCostAggregateWidgetConstructor()
```

AST · строки 334–337

```
335 Инициализирует — : Super(StaticStruct())
336 Пустое тело функции.
```

<a id="sym-265778"></a>

## UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 339 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 339–355

```
346 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshBuildCostWidget, TargetRow, WidgetRow) .UseAggregateView(true) ]
```

<a id="sym-265779"></a>

## UE::MeshPartition::SBuildStatsToolTip::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 362 · function

```
void UE::MeshPartition::SBuildStatsToolTip::Construct(const FArguments & InArgs)
```

AST · строки 362–370

```
364 Записывает в TargetRowHandle значение InArgs._TargetRow
365 Записывает в DataStorage значение InArgs._DataStorage
367 Вызывает SToolTip::Construct( SToolTip::FArguments() .TextMargin(0.f))
```

<a id="sym-265780"></a>

## UE::MeshPartition::SBuildStatsToolTip::IsEmpty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 373 · function

```
bool UE::MeshPartition::SBuildStatsToolTip::IsEmpty() const
```

AST · строки 373–376

```
375 Возвращает !DataStorage || !DataStorage->IsRowAvailable(TargetRowHandle)
```

<a id="sym-265781"></a>

## UE::MeshPartition::SBuildStatsToolTip::OnOpening

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 378 · function

```
void UE::MeshPartition::SBuildStatsToolTip::OnOpening()
```

AST · строки 378–517

```
380 Объявляет — using namespace UE::Editor::DataStorage;
381 Объявляет — FNumberFormattingOptions OptionsFloating;
382 Записывает в OptionsFloating.MinimumFractionalDigits значение 3
384 Объявляет — FNumberFormattingOptions Options;
385 Вызывает Options.SetRoundingMode(ERoundingMode::ToZero)
386 Записывает в Options.MaximumFractionalDigits значение 0
388 Объявляет — TSharedPtr<SBox> ToolTipBox = SNew(SBox) .Padding(2);
391 Объявляет — TSharedPtr<SVerticalBox> ToolTipWidget = SNew(SVerticalBox);
396 Если (DataStorage)
398   Объявляет — FMegaMeshReferenceColumn* MegaMeshRef = DataStorage->GetColumn<FMegaMeshReferenceColumn>(TargetRowHandle);
399   Если (!MegaMeshRef || !MegaMeshRef->Mesh.IsValid())
401     Завершает вызов без значения
403   Объявляет — AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(MegaMeshRef->Mesh.Get());
404   Объявляет — RowHandle MegaMeshRow = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(MegaMeshInstance));
406   Объявляет — FMegaMeshTimingStatistics* TimingStats = DataStorage->GetColumn<FMegaMeshTimingStatistics>(MegaMeshRow);
407   Объявляет — FMegaMeshModifierTiming* TimingData = DataStorage->GetColumn<FMegaMeshModifierTiming>(TargetRowHandle);
408   Если (TimingData && TimingStats)
410     Операция — ToolTipWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .Padding(3,5) .BorderImage(FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildCostToolTipTitle"))) [ SNew(STextBlock) .Text(LOCTEXT("BuildCostWidgetToolTipTitle", "Build Time Statistics:")) ] ]
422     Операция — ToolTipWidget->AddSlot() .Padding(8,3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(200) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("BuildCostWidgetToolTip_InstanceCount", "Sections Modified")) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(TimingData->InstanceCount, &Options)) ] ]
444     Операция — ToolTipWidget->AddSlot() .Padding(8, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(200) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("BuildCostWidgetToolTip_TotalTime", "Total Time (s)")) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(TimingData->TotalTime, &OptionsFloating)) .ColorAndOpacity(this, &SBuildStatsToolTip::GetColor, TimingData->TotalTime, *TimingStats) ] ]
467     Операция — ToolTipWidget->AddSlot() .Padding(8, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(200) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("BuildCostWidgetToolTip_MaxTime", "Max Instance Time (s)")) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(TimingData->MaxTime, &OptionsFloating)) .ColorAndOpacity(this, &SBuildStatsToolTip::GetColor, TimingData->MaxTime, *TimingStats) ] ]
490     Операция — ToolTipWidget->AddSlot() .Padding(8, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(200) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("BuildCostWidgetToolTip_MinTime", "Min Instance Time (s)")) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(TimingData->MinTime, &OptionsFloating)) .ColorAndOpacity(this, &SBuildStatsToolTip::GetColor, TimingData->MinTime, *TimingStats) ] ]
515 Вызывает ToolTipBox->SetContent(ToolTipWidget.ToSharedRef())
516 Вызывает SetContentWidget(ToolTipBox.ToSharedRef())
```

<a id="sym-265782"></a>

## UE::MeshPartition::SBuildStatsToolTip::GetColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 519 · function

```
FSlateColor UE::MeshPartition::SBuildStatsToolTip::GetColor(double Time,FMegaMeshTimingStatistics TimingStats) const
```

AST · строки 519–522

```
521 Возвращает FSlateColor(MegaMeshBuildCostWidgetLocals::GetColorForTime(Time, TimingStats))
```

<a id="sym-265783"></a>

## UE::MeshPartition::SBuildStatsToolTip::IsInteractive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 525 · function

```
bool UE::MeshPartition::SBuildStatsToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 525–528

```
527 Возвращает false
```

<a id="sym-265784"></a>

## UE::MeshPartition::SBuildStatsToolTip::OnClosed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.cpp, строка 530 · function

```
void UE::MeshPartition::SBuildStatsToolTip::OnClosed()
```

Передаёт управление ResetContentWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает ResetContentWidget()
```

<a id="sym-265785"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::FMegaMeshBuildCostWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 30 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::FMegaMeshBuildCostWidgetHeaderConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265759)

<a id="sym-265786"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::~FMegaMeshBuildCostWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 31 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::~FMegaMeshBuildCostWidgetHeaderConstructor()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265787"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 33 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265760)

<a id="sym-265788"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::FMegaMeshBuildCostWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 49 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::FMegaMeshBuildCostWidgetConstructorDelegator()
```

[Разбор связанной реализации](symbols-0266.md#sym-265763)

<a id="sym-265789"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::~FMegaMeshBuildCostWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 50 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::~FMegaMeshBuildCostWidgetConstructorDelegator()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265790"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetConstructorDelegator::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265764)

<a id="sym-265791"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::FMegaMeshBuildCostWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 69 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::FMegaMeshBuildCostWidgetConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265767)

<a id="sym-265792"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::~FMegaMeshBuildCostWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 70 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::~FMegaMeshBuildCostWidgetConstructor()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265793"></a>

## UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 72 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265768)

<a id="sym-265794"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 89 · function

```
UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_BEGIN_ARGS(SMegaMeshBuildCostWidget)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-265795"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_ATTRIBUTE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 90 · prototype

```
UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_ATTRIBUTE(bool,UseAggregateView)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-265796"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 91 · prototype

```
UE::MeshPartition::SMegaMeshBuildCostWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-265797"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 99 · prototype

```
FText UE::MeshPartition::SMegaMeshBuildCostWidget::GetLabel() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265770)

<a id="sym-265798"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 100 · prototype

```
FSlateColor UE::MeshPartition::SMegaMeshBuildCostWidget::GetColor() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265771)

<a id="sym-265799"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateImageBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 102 · prototype

```
const FSlateBrush * UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateImageBrush() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265772)

<a id="sym-265800"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 103 · prototype

```
FSlateColor UE::MeshPartition::SMegaMeshBuildCostWidget::GetAggregateColor() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265773)

<a id="sym-265801"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 110 · prototype

```
UE::Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0266.md#sym-265774)

<a id="sym-265802"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 111 · prototype

```
UE::Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0266.md#sym-265775)

<a id="sym-265803"></a>

## UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 112 · prototype

```
UE::Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshBuildCostWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0266.md#sym-265776)

<a id="sym-265804"></a>

## UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::FMegaMeshBuildCostAggregateWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 121 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::FMegaMeshBuildCostAggregateWidgetConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265777)

<a id="sym-265805"></a>

## UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::~FMegaMeshBuildCostAggregateWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 122 · prototype

```
UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::~FMegaMeshBuildCostAggregateWidgetConstructor()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265806"></a>

## UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 124 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshBuildCostAggregateWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265778)

<a id="sym-265807"></a>

## UE::MeshPartition::SBuildStatsToolTip::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 138 · function

```
UE::MeshPartition::SBuildStatsToolTip::SLATE_BEGIN_ARGS(SBuildStatsToolTip)
```

AST · строки 138–142

```
139 Инициализирует — : _TargetRow(UE::Editor::DataStorage::InvalidRowHandle) , _DataStorage(nullptr)
141 Пустое тело функции.
```

<a id="sym-265808"></a>

## UE::MeshPartition::SBuildStatsToolTip::SLATE_ARGUMENT

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 144 · prototype

```
UE::MeshPartition::SBuildStatsToolTip::SLATE_ARGUMENT(UE::Editor::DataStorage::RowHandle,TargetRow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-265809"></a>

## UE::MeshPartition::SBuildStatsToolTip::GetColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 151 · prototype

```
FSlateColor UE::MeshPartition::SBuildStatsToolTip::GetColor(double Time,FMegaMeshTimingStatistics TimingStats) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265782)

<a id="sym-265810"></a>

## UE::MeshPartition::SBuildStatsToolTip::IsEmpty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 154 · prototype

```
bool UE::MeshPartition::SBuildStatsToolTip::IsEmpty() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265780)

Комментарий исходника

```
IToolTip interface
```

<a id="sym-265811"></a>

## UE::MeshPartition::SBuildStatsToolTip::OnOpening

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 155 · prototype

```
void UE::MeshPartition::SBuildStatsToolTip::OnOpening()
```

[Разбор связанной реализации](symbols-0266.md#sym-265781)

<a id="sym-265812"></a>

## UE::MeshPartition::SBuildStatsToolTip::IsInteractive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 156 · prototype

```
bool UE::MeshPartition::SBuildStatsToolTip::IsInteractive() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265783)

<a id="sym-265813"></a>

## UE::MeshPartition::SBuildStatsToolTip::OnClosed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionBuildCostWidget.h, строка 157 · prototype

```
void UE::MeshPartition::SBuildStatsToolTip::OnClosed()
```

[Разбор связанной реализации](symbols-0266.md#sym-265784)

<a id="sym-265814"></a>

## UE::MeshPartition::FHierarchyWidget::FHierarchyWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 35 · function

```
UE::MeshPartition::FHierarchyWidget::FHierarchyWidget()
```

AST · строки 35–38

```
36 Инициализирует — : Super(StaticStruct())
37 Пустое тело функции.
```

<a id="sym-265815"></a>

## UE::MeshPartition::FHierarchyWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 40 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FHierarchyWidget::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 40–53

```
45 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(MeshPartition::SHierarchyWidget, TargetRow, WidgetRow) .ToolTipText(LOCTEXT("MegaMeshVisibilityToggleTooltip", "Toggles the visibility.")) ]
```

<a id="sym-265816"></a>

## UE::MeshPartition::SHierarchyWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 59 · function

```
void UE::MeshPartition::SHierarchyWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 59–105

```
61 Записывает в TargetRow значение InTargetRow
62 Записывает в WidgetRow значение InWidgetRow
64 Объявляет — FNumberFormattingOptions Options;
65 Записывает в Options.UseGrouping значение false
66 Объявляет — FText ParentString;
68 Объявляет — using namespace Editor::DataStorage;
69 Если (ICoreProvider* DataStorage = GetDataStorage())
71   Объявляет — FMegaMeshRowParentColumn* HierarchyColumn = DataStorage->GetColumn<FMegaMeshRowParentColumn>(TargetRow);
72   Если (HierarchyColumn)
74     Записывает в ParentString значение FText::AsNumber(HierarchyColumn->Parent, &Options)
78 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("SMegaMeshHierarchyWidget_Parent", "Parent: {0}"), ParentString)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SMegaMeshHierarchyWidget_Children", "Children")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ChildrenListView,SListView< TSharedPtr<FText> >) .ListItemsSource(&ChildrenLabels) .OnGenerateRow(this, &SHierarchyWidget::GenerateItemRow) ] ]
```

<a id="sym-265817"></a>

## UE::MeshPartition::SHierarchyWidget::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 107 · function

```
void UE::MeshPartition::SHierarchyWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 107–127

```
109 Вызывает ChildrenLabels.Empty()
110 Объявляет — FNumberFormattingOptions Options;
111 Записывает в Options.UseGrouping значение false
113 Объявляет — using namespace Editor::DataStorage;
114 Если (ICoreProvider* DataStorage = GetDataStorage())
116   Объявляет — FMegaMeshRowParentColumn* HierarchyColumn = DataStorage->GetColumn<FMegaMeshRowParentColumn>(TargetRow);
117   Если (HierarchyColumn)
119     Перебор — for (TTuple<RowHandle, int32> Child : HierarchyColumn->ChildrenSet)
121       Вызывает ChildrenLabels.Add(MakeShared<FText>(FText::AsNumber(Child.Key, &Options)))
126 Вызывает ChildrenListView->RequestListRefresh()
```

<a id="sym-265818"></a>

## UE::MeshPartition::SHierarchyWidget::GenerateItemRow

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 130 · function

```
TSharedRef<ITableRow> UE::MeshPartition::SHierarchyWidget::GenerateItemRow(TSharedPtr<FText> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 130–145

```
132 Если (Entry.IsValid())
134   Возвращает SNew(STableRow<TSharedPtr<FText>>, OwnerTable) [ SNew(STextBlock) .Text(*Entry) ]
140 Иначе
142   Возвращает SNew(STableRow<TSharedPtr<FText>>, OwnerTable)
```

<a id="sym-265819"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 147 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorage()
```

AST · строки 147–151

```
149 Объявляет — using namespace Editor::DataStorage;
150 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-265820"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 153 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorageUI()
```

AST · строки 153–157

```
155 Объявляет — using namespace Editor::DataStorage;
156 Возвращает GetMutableDataStorageFeature<ICoreProvider>(UiFeatureName)
```

<a id="sym-265821"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.cpp, строка 159 · function

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorageCompatibility()
```

AST · строки 159–163

```
161 Объявляет — using namespace Editor::DataStorage;
162 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-265822"></a>

## UE::MeshPartition::FHierarchyWidget::FHierarchyWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 33 · prototype

```
UE_API UE::MeshPartition::FHierarchyWidget::FHierarchyWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265814)

<a id="sym-265823"></a>

## UE::MeshPartition::FHierarchyWidget::~FHierarchyWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 34 · prototype

```
UE::MeshPartition::FHierarchyWidget::~FHierarchyWidget()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265824"></a>

## UE::MeshPartition::FHierarchyWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 36 · prototype

```
UE_API TSharedPtr<SWidget> UE::MeshPartition::FHierarchyWidget::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265815)

<a id="sym-265825"></a>

## UE::MeshPartition::SHierarchyWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 53 · function

```
UE::MeshPartition::SHierarchyWidget::SLATE_BEGIN_ARGS(MeshPartition::SHierarchyWidget)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-265826"></a>

## UE::MeshPartition::SHierarchyWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 54 · prototype

```
UE::MeshPartition::SHierarchyWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-265827"></a>

## UE::MeshPartition::SHierarchyWidget::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 59 · prototype

```
UE_API void UE::MeshPartition::SHierarchyWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0266.md#sym-265817)

<a id="sym-265828"></a>

## UE::MeshPartition::SHierarchyWidget::GenerateItemRow

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 69 · prototype

```
UE_API TSharedRef<ITableRow> UE::MeshPartition::SHierarchyWidget::GenerateItemRow(TSharedPtr<FText> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265818)

<a id="sym-265829"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 72 · prototype

```
UE_API Editor::DataStorage::ICoreProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0266.md#sym-265819)

<a id="sym-265830"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 73 · prototype

```
UE_API Editor::DataStorage::ICoreProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0266.md#sym-265820)

<a id="sym-265831"></a>

## UE::MeshPartition::SHierarchyWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionHierarchyWidget.h, строка 74 · prototype

```
UE_API Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SHierarchyWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0266.md#sym-265821)

<a id="sym-265832"></a>

## UE::MeshPartition::MegaMeshLayerBuildWidgetLocals::GetBuildStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 45 · function

```
FMegaMeshBuildToStatus * UE::MeshPartition::MegaMeshLayerBuildWidgetLocals::GetBuildStatus(RowHandle TargetRow,RowHandle * MegaMeshRowOut=nullptr,RowHandle * LayerRowOut=nullptr,RowHandle * ModifierRowOut=nullptr)
```

AST · строки 45–98

```
47 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
49   Объявляет — RowHandle MegaMeshRow = InvalidRowHandle;
50   Объявляет — RowHandle LayerRow = InvalidRowHandle;
51   Объявляет — RowHandle ModifierRow = InvalidRowHandle;
52   Если (DataStorage->HasColumns<FIsMegaMeshDefinitionLayerTag>(TargetRow))
54     Записывает в LayerRow значение TargetRow
55     Объявляет — FMegaMeshRowParentColumn* LayerHierarchyColumn = DataStorage->GetColumn<FMegaMeshRowParentColumn>(TargetRow);
56     Если (LayerHierarchyColumn)
58       Записывает в MegaMeshRow значение LayerHierarchyColumn->Parent
61   Если (DataStorage->HasColumns<FIsMegaMeshModifierTag>(TargetRow))
63     Записывает в ModifierRow значение TargetRow
64     Объявляет — FMegaMeshRowParentColumn* ModifierHierarchyColumn = DataStorage->GetColumn<FMegaMeshRowParentColumn>(TargetRow);
65     Если (ModifierHierarchyColumn)
67       Записывает в LayerRow значение ModifierHierarchyColumn->Parent
68       Объявляет — FMegaMeshRowParentColumn* LayerHierarchyColumn = DataStorage->GetColumn<FMegaMeshRowParentColumn>(LayerRow);
69       Если (LayerHierarchyColumn)
71         Записывает в MegaMeshRow значение LayerHierarchyColumn->Parent
76   Если (!DataStorage->IsRowAvailable(MegaMeshRow))
78     Возвращает nullptr
81   Если (MegaMeshRowOut)
83     Записывает в *MegaMeshRowOut значение MegaMeshRow
85   Если (LayerRowOut && DataStorage->IsRowAvailable(LayerRow))
87     Записывает в *LayerRowOut значение LayerRow
89   Если (ModifierRowOut && DataStorage->IsRowAvailable(ModifierRow))
91     Записывает в *ModifierRowOut значение ModifierRow
94   Возвращает DataStorage->GetColumn<FMegaMeshBuildToStatus>(MegaMeshRow)
97 Возвращает nullptr
```

<a id="sym-265833"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::FMegaMeshLayerBuildWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 106 · function

```
UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::FMegaMeshLayerBuildWidgetHeaderConstructor()
```

AST · строки 106–109

```
107 Инициализирует — : Super(StaticStruct())
108 Пустое тело функции.
```

<a id="sym-265834"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 111 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 111–125

```
115 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
121 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildToHeader"))) .ToolTipText(LOCTEXT("MegaMeshLayerBuildWidgetHeader", "Build To"))
```

<a id="sym-265835"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidget::FMegaMeshLayerBuildWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 131 · function

```
UE::MeshPartition::FMegaMeshLayerBuildWidget::FMegaMeshLayerBuildWidget()
```

AST · строки 131–134

```
132 Инициализирует — : Super(StaticStruct())
133 Пустое тело функции.
```

<a id="sym-265836"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 136 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerBuildWidget::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 136–149

```
141 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshLayerBuildWidget, TargetRow, WidgetRow) .ToolTipText(LOCTEXT("MegaMeshVisibilityToggleTooltip", "Toggles the visibility.")) ]
```

<a id="sym-265837"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 155 · function

```
void UE::MeshPartition::SMegaMeshLayerBuildWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 155–190

```
157 Записывает в TargetRow значение InTargetRow
158 Записывает в WidgetRow значение InWidgetRow
160 Вызывает SImage::Construct( SImage::FArguments() .IsEnabled(this, &SMegaMeshLayerBuildWidget::IsEnabled) .ColorAndOpacity(this, &SMegaMeshLayerBuildWidget::GetForegroundColor) .Image(this, &SMegaMeshLayerBuildWidget::GetBrush) )
167 Объявляет — static const FName NAME_AutoVisibleHoveredBrush = TEXT("AutoVisibleHighlightIcon16x");
168 Объявляет — static const FName NAME_AutoVisibleNotHoveredBrush = TEXT("AutoVisibleIcon16x");
169 Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("VisibleHighlightIcon16x");
170 Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("VisibleIcon16x");
171 Объявляет — static const FName NAME_NotVisibleHoveredBrush = TEXT("NotVisibleHighlightIcon16x");
172 Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("NotVisibleIcon16x");
174 Записывает в AutoVisibleHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_AutoVisibleHoveredBrush)
175 Записывает в AutoVisibleNotHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_AutoVisibleNotHoveredBrush)
177 Записывает в VisibleHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_VisibleHoveredBrush)
178 Записывает в VisibleNotHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_VisibleNotHoveredBrush)
180 Записывает в NotVisibleHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_NotVisibleHoveredBrush)
181 Записывает в NotVisibleNotHoveredBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(NAME_NotVisibleNotHoveredBrush)
183 Записывает в DisabledBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Disabled"))
184 Записывает в TargetBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Target"))
185 Записывает в LayerBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Layer_Targeted"))
186 Записывает в LayerAutoBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Layer_Auto"))
187 Записывает в ModifierBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Modifier_Targeted"))
188 Записывает в ModifierAutoBuildToBrush значение FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BuildTo_Modifier_Auto"))
```

<a id="sym-265838"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::HandleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 192 · function

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::HandleClick()
```

AST · строки 192–205

```
194 Если (!IsEnabled())
196   Возвращает FReply::Unhandled()
200 Вызывает UndoTransaction.Reset(new FScopedTransaction(LOCTEXT("SetMegaMeshLayerVisibility", "Set Layer Visibility")))
202 Вызывает SetIsVisible(true)
204 Возвращает FReply::Handled()
```

<a id="sym-265839"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDoubleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 207 · function

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает HandleClick()
```

<a id="sym-265840"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 213 · function

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 213–221

```
215 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
217   Возвращает FReply::Unhandled()
220 Возвращает HandleClick()
```

<a id="sym-265841"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonUp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 224 · function

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 224–233

```
226 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
228   Вызывает UndoTransaction.Reset()
229   Возвращает FReply::Handled()
232 Возвращает FReply::Unhandled()
```

<a id="sym-265842"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseCaptureLost

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 236 · function

```
void UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает UndoTransaction.Reset()
```

<a id="sym-265843"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 242 · function

```
const FSlateBrush * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBrush() const
```

AST · строки 242–266

```
244 Если (IsHovered())
246   Возвращает TargetBuildToBrush
248 Иначе
249   Объявляет — BuildCondition Status = GetBuildConditionForRow();
250   Выбор ветви — switch (Status)
252     Ветка BuildCondition::NotBuilt
253       Возвращает DisabledBuildToBrush
254     Ветка BuildCondition::LayerAutoBuilt
255       Возвращает LayerAutoBuildToBrush
256     Ветка BuildCondition::LayerTargetedForBuild
257       Возвращает LayerBuildToBrush
258     Ветка BuildCondition::ModifierTargetedForBuild
259       Возвращает ModifierBuildToBrush
260     Ветка BuildCondition::ModifierAutoBuilt
261       Возвращает ModifierAutoBuildToBrush
265 Возвращает nullptr
```

<a id="sym-265844"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetForegroundColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 268 · function

```
FSlateColor UE::MeshPartition::SMegaMeshLayerBuildWidget::GetForegroundColor() const
```

AST · строки 268–280

```
270 Объявляет — const bool bIsHovered = IsHovered();
272 Если (bIsHovered)
274   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
276 Иначе
278   Возвращает FAppStyle::Get().GetSlateColor("Colors.Foreground")
```

<a id="sym-265845"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBuildConditionForRow

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 282 · function

```
SMegaMeshLayerBuildWidget::BuildCondition UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBuildConditionForRow() const
```

AST · строки 282–366

```
284 Объявляет — using namespace Editor::DataStorage;
286 Объявляет — BuildCondition Status = BuildCondition::NotBuilt;
289 Если (ICoreProvider* DataStorage = GetDataStorage())
291   Объявляет — RowHandle MegaMeshRow = InvalidRowHandle;
292   Объявляет — RowHandle LayerRow = InvalidRowHandle;
293   Объявляет — RowHandle ModifierRow = InvalidRowHandle;
295   Объявляет — TConstArrayView<const FName> Layers;
297   Объявляет — FMegaMeshBuildToStatus* BuildToStatus = MegaMeshLayerBuildWidgetLocals::GetBuildStatus(TargetRow, &MegaMeshRow, &LayerRow, &ModifierRow);
299   Если (BuildToStatus)
301     Объявляет — bool bIsLayerRow = (LayerRow != InvalidRowHandle);
302     Объявляет — bool bIsModifierRow = (ModifierRow != InvalidRowHandle);
303     Объявляет — bool bIsTargetingALayer = !DataStorage->IsRowAvailable(BuildToStatus->ModiferToBuildTo);
304     Объявляет — bool bIsTargetingAModifier = !bIsTargetingALayer;
307     Объявляет — FTypedElementUObjectColumn* MegaMeshObjectCol = DataStorage->GetColumn<FTypedElementUObjectColumn>(MegaMeshRow);
308     Если (AMeshPartition* MegaMeshInstance = Cast<AMeshPartition>(MegaMeshObjectCol->Object); MegaMeshInstance != nullptr)
310       Объявляет — UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMeshInstance->GetMeshPartitionComponent());
311       Если (UMeshPartitionDefinition* Definition = EditorComponent->GetMegaMeshDefinition(); Definition)
313         Записывает в Layers значение Definition->GetModifierTypePriorities()
317     Объявляет — FMegaMeshPriorityColumn* LayerPriority = nullptr;
318     Объявляет — FMegaMeshPriorityColumn* ModifierPriority = nullptr;
320     Если (bIsLayerRow)
322       Записывает в LayerPriority значение DataStorage->GetColumn<FMegaMeshPriorityColumn>(LayerRow)
323       Если (LayerPriority)
325         Если (bIsTargetingALayer)
327           Записывает в Status значение BuildToStatus->LayerBuildToIndex > LayerPriority->Priority ? BuildCondition::LayerAutoBuilt : BuildCondition::NotBuilt
328           Записывает в Status значение BuildToStatus->LayerBuildToIndex == LayerPriority->Priority ? BuildCondition::LayerTargetedForBuild : Status
330         Иначе
332           Записывает в Status значение BuildToStatus->LayerBuildToIndex > LayerPriority->Priority ? BuildCondition::LayerAutoBuilt : BuildCondition::NotBuilt
337     Если (bIsModifierRow && bIsTargetingAModifier)
339       Если (ModifierRow != BuildToStatus->ModiferToBuildTo)
342         Объявляет — FTypedElementUObjectColumn* TestModifierObjectCol = DataStorage->GetColumn<FTypedElementUObjectColumn>(ModifierRow);
343         Объявляет — FTypedElementUObjectColumn* BuildToModifierObjectCol = DataStorage->GetColumn<FTypedElementUObjectColumn>(BuildToStatus->ModiferToBuildTo);
345         Объявляет — MeshPartition::UModifierComponent* TestModifier = Cast<MeshPartition::UModifierComponent>(TestModifierObjectCol->Object);
346         Объявляет — MeshPartition::UModifierComponent* BuildToModifier = Cast<MeshPartition::UModifierComponent>(BuildToModifierObjectCol->Object);
348         Записывает в Status значение MeshPartition::FModifierGroup::ShouldApplyModifierBefore(Layers, MeshPartition::FModifierDesc(*TestModifier), MeshPartition::FModifierDesc(*BuildToModifier)) ? BuildCondition::ModifierAutoBuilt : BuildCondition::NotBuilt
352       Иначе
354         Записывает в Status значение BuildCondition::ModifierTargetedForBuild
358     Если (bIsModifierRow && bIsTargetingALayer && (Status & BuildCondition::Layer))
360       Записывает в Status значение BuildCondition::ModifierAutoBuilt
365 Возвращает Status
```

<a id="sym-265846"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::SetIsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 369 · function

```
void UE::MeshPartition::SMegaMeshLayerBuildWidget::SetIsVisible(const bool bVisible)
```

AST · строки 369–404

```
372 Объявляет — constexpr uint32 UngroupedLayerIndex = TNumericLimits<uint32>::Max();
374 Объявляет — using namespace Editor::DataStorage;
375 Если (ICoreProvider* DataStorage = GetDataStorage())
377   Объявляет — RowHandle MegaMeshRow = InvalidRowHandle;
378   Объявляет — RowHandle LayerRow = InvalidRowHandle;
379   Объявляет — RowHandle ModifierRow = InvalidRowHandle;
381   Объявляет — FMegaMeshBuildToStatus* BuildToStatus = MegaMeshLayerBuildWidgetLocals::GetBuildStatus(TargetRow, &MegaMeshRow, &LayerRow, &ModifierRow);
383   Если (BuildToStatus)
385     Записывает в BuildToStatus->LayerBuildToIndex значение UngroupedLayerIndex
386     Записывает в BuildToStatus->ModiferToBuildTo значение InvalidRowHandle
387     Если (ModifierRow != InvalidRowHandle)
389       Записывает в BuildToStatus->ModiferToBuildTo значение ModifierRow
392     Если (LayerRow != InvalidRowHandle)
394       Объявляет — FMegaMeshPriorityColumn* LayerPriority = DataStorage->GetColumn<FMegaMeshPriorityColumn>(LayerRow);
395       Если (LayerPriority)
397         Записывает в BuildToStatus->LayerBuildToIndex значение LayerPriority->Priority
402   Вызывает DataStorage->AddColumns<FTypedElementSyncBackToWorldTag>(MegaMeshRow)
```

<a id="sym-265847"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetTreeItem

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 406 · function

```
FSceneOutlinerTreeItemPtr UE::MeshPartition::SMegaMeshLayerBuildWidget::GetTreeItem(RowHandle InRow) const
```

AST · строки 406–428

```
408 Объявляет — using namespace Editor::DataStorage;
409 Объявляет — ICoreProvider* DataStorage = GetDataStorage();
410 Если (!DataStorage)
412   Возвращает nullptr
415 Объявляет — const FSceneOutlinerColumn* TEDSOutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(WidgetRow);
416 Если (!TEDSOutlinerColumn)
418   Возвращает nullptr
421 Объявляет — TSharedPtr<ISceneOutliner> Outliner = TEDSOutlinerColumn->Outliner.IsValid() ? TEDSOutlinerColumn->Outliner.Pin() : nullptr;
422 Если (!Outliner.IsValid())
424   Возвращает nullptr
427 Возвращает Editor::Outliner::Helpers::GetTreeItemFromRowHandle(DataStorage, Outliner.ToSharedRef(), InRow)
```

<a id="sym-265848"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 430 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorage()
```

AST · строки 430–434

```
432 Объявляет — using namespace Editor::DataStorage;
433 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-265849"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 436 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageUI()
```

AST · строки 436–440

```
438 Объявляет — using namespace Editor::DataStorage;
439 Возвращает GetMutableDataStorageFeature<ICoreProvider>(UiFeatureName)
```

<a id="sym-265850"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.cpp, строка 442 · function

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageCompatibility()
```

AST · строки 442–446

```
444 Объявляет — using namespace Editor::DataStorage;
445 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-265851"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::FMegaMeshLayerBuildWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 29 · prototype

```
UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::FMegaMeshLayerBuildWidgetHeaderConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265833)

<a id="sym-265852"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::~FMegaMeshLayerBuildWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 30 · prototype

```
UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::~FMegaMeshLayerBuildWidgetHeaderConstructor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265853"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerBuildWidgetHeaderConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265834)

<a id="sym-265854"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidget::FMegaMeshLayerBuildWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 49 · prototype

```
UE::MeshPartition::FMegaMeshLayerBuildWidget::FMegaMeshLayerBuildWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265835)

<a id="sym-265855"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidget::~FMegaMeshLayerBuildWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 50 · prototype

```
UE::MeshPartition::FMegaMeshLayerBuildWidget::~FMegaMeshLayerBuildWidget()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265856"></a>

## UE::MeshPartition::FMegaMeshLayerBuildWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerBuildWidget::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265836)

<a id="sym-265857"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 83 · function

```
UE::MeshPartition::SMegaMeshLayerBuildWidget::SLATE_BEGIN_ARGS(SMegaMeshLayerBuildWidget)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-265858"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 84 · prototype

```
UE::MeshPartition::SMegaMeshLayerBuildWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-265859"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::IsEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 92 · function

```
bool UE::MeshPartition::SMegaMeshLayerBuildWidget::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-265860"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 95 · prototype

```
const FSlateBrush * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265843)

Комментарий исходника

```
Get the brush for this widget
```

<a id="sym-265861"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::HandleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 97 · prototype

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::HandleClick()
```

[Разбор связанной реализации](symbols-0266.md#sym-265838)

<a id="sym-265862"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDoubleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 99 · prototype

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265839)

<a id="sym-265863"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 102 · prototype

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265840)

Комментарий исходника

```
Called when the mouse button is pressed down on this widget
```

<a id="sym-265864"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonUp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 105 · prototype

```
FReply UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265841)

Комментарий исходника

```
Process a mouse up message
```

<a id="sym-265865"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseCaptureLost

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 108 · prototype

```
void UE::MeshPartition::SMegaMeshLayerBuildWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265842)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-265866"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetForegroundColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 110 · prototype

```
FSlateColor UE::MeshPartition::SMegaMeshLayerBuildWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265844)

<a id="sym-265867"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::SetIsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 113 · prototype

```
void UE::MeshPartition::SMegaMeshLayerBuildWidget::SetIsVisible(const bool bVisible)
```

[Разбор связанной реализации](symbols-0266.md#sym-265846)

Комментарий исходника

```
Set the item this widget is responsible for to be hidden or shown
```

<a id="sym-265868"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBuildConditionForRow

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 137 · prototype

```
BuildCondition UE::MeshPartition::SMegaMeshLayerBuildWidget::GetBuildConditionForRow() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265845)

<a id="sym-265869"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetTreeItem

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 139 · prototype

```
FSceneOutlinerTreeItemPtr UE::MeshPartition::SMegaMeshLayerBuildWidget::GetTreeItem(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265847)

<a id="sym-265870"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 141 · prototype

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0266.md#sym-265848)

<a id="sym-265871"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 142 · prototype

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0266.md#sym-265849)

<a id="sym-265872"></a>

## UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerBuildWidget.h, строка 143 · prototype

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshLayerBuildWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0266.md#sym-265850)

<a id="sym-265873"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::FNameWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 60 · function

```
UE::MeshPartition::FNameWidgetHeaderConstructor::FNameWidgetHeaderConstructor()
```

AST · строки 60–63

```
61 Инициализирует — : Super(StaticStruct())
62 Пустое тело функции.
```

<a id="sym-265874"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 65 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FNameWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 65–72

```
70 Возвращает SNew(STextBlock) .Text(LOCTEXT("NameWidget_Header", "Modifier"))
```

<a id="sym-265875"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 74 · function

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FNameWidgetHeaderConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 74–82

```
79 Объявляет — TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> Sorters;
80 Вызывает Sorters.Add(MakeShared<FMegaMeshNameWidgetSorter>())
81 Возвращает Sorters
```

<a id="sym-265876"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::FMeshPartitionTypeInfoHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 88 · function

```
UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::FMeshPartitionTypeInfoHeaderConstructor()
```

AST · строки 88–91

```
89 Инициализирует — : Super(StaticStruct())
90 Пустое тело функции.
```

<a id="sym-265877"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 93 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 93–99

```
97 Возвращает SNew(STextBlock) .Text(LOCTEXT("TypeInfoWidget_Header", "Type"))
```

<a id="sym-265878"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 101 · function

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 101–107

```
106 Возвращает {}
```

<a id="sym-265879"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::FMeshPartitionTypeInfoCellConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 113 · function

```
UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::FMeshPartitionTypeInfoCellConstructor()
```

AST · строки 113–116

```
114 Инициализирует — : Super(StaticStruct())
115 Пустое тело функции.
```

<a id="sym-265880"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 118 · function

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 118–124

```
123 Возвращает {}
```

<a id="sym-265881"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::FMegaMeshNameWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 130 · function

```
UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::FMegaMeshNameWidgetConstructorDelegator()
```

AST · строки 130–133

```
131 Инициализирует — : Super(StaticStruct())
132 Пустое тело функции.
```

<a id="sym-265882"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 135 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 135–179

```
141 Если (DataStorage->IsRowAvailable(TargetRow))
143   Объявляет — Editor::DataStorage::IUiProvider::FWidgetConstructorPtr OutWidgetConstructorPtr;
145   Объявляет — auto AssignWidgetToColumn = [&OutWidgetConstructorPtr](Editor::DataStorage::IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutWidgetConstructorPtr = Constructor; return false; };
153   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> RowColumns;
154   Вызывает DataStorage->ListColumns(TargetRow, [&RowColumns](const UScriptStruct& ColumnType) { RowColumns.Emplace(&ColumnType); return true; })
160   Объявляет — const Editor::DataStorage::IUiProvider::FPurposeID PurposeID = Editor::DataStorage::IUiProvider::FPurposeInfo("MegaMesh", "Outliner", "LayerName").GeneratePurposeID();
161   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(PurposeID), Editor::DataStorage::IUiProvider::EMatchApproach::LongestMatch, RowColumns, Arguments, AssignWidgetToColumn)
164   Если (OutWidgetConstructorPtr)
166     Объявляет — TSharedPtr<SWidget> Widget = DataStorageUi->ConstructWidget(WidgetRow, *OutWidgetConstructorPtr, Arguments);
168     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
178 Возвращает SNew(SBox)
```

<a id="sym-265883"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget::__anon1337d0150102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 146 · function

```
UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget::__anon1337d0150102(Editor::DataStorage::IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [&OutWidgetConstructorPtr]
147 Записывает в OutWidgetConstructorPtr значение Constructor
148 Возвращает false
```

<a id="sym-265884"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget::__anon1337d0150202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 155 · function

```
UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget::__anon1337d0150202(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [&RowColumns]
156 Вызывает RowColumns.Emplace(&ColumnType)
157 Возвращает true
```

<a id="sym-265885"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::GetSortType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 185 · function

```
Editor::DataStorage::FColumnSorterInterface::ESortType UE::MeshPartition::FMegaMeshNameWidgetSorter::GetSortType() const
```

AST · строки 185–188

```
187 Возвращает Editor::DataStorage::FColumnSorterInterface::ESortType::FixedSize64
```

<a id="sym-265886"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::GetShortName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 190 · function

```
FText UE::MeshPartition::FMegaMeshNameWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "FMegaMeshNameWidgetSorter", "Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает LOCTEXT("FMegaMeshNameWidgetSorter", "Sorter")
```

<a id="sym-265887"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::Compare

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 195 · function

```
int32 UE::MeshPartition::FMegaMeshNameWidgetSorter::Compare(const Editor::DataStorage::ICoreProvider & Storage,Editor::DataStorage::RowHandle Left,Editor::DataStorage::RowHandle Right) const
```

AST · строки 195–198

```
197 Возвращает 0
```

<a id="sym-265888"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::CalculatePrefix

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 200 · function

```
Editor::DataStorage::FPrefixInfo UE::MeshPartition::FMegaMeshNameWidgetSorter::CalculatePrefix(const Editor::DataStorage::ICoreProvider & Storage,Editor::DataStorage::RowHandle Row,uint32 ByteIndex) const
```

AST · строки 200–229

```
202 Объявляет — Editor::DataStorage::FPrefixInfo Prefix;
204 Записывает в Prefix.bHasRemainingBytes значение ByteIndex < 8
206 Объявляет — bool HasSortKey = Storage.HasColumns<FMegaMeshModifierSortColumn>(Row);
207 Если (!HasSortKey)
209   Объявляет — bool HasPriority = Storage.HasColumns<FMegaMeshPriorityColumn>(Row);
210   Если (!HasPriority)
212     Записывает в Prefix.Prefix значение 0
214   Иначе
216     Объявляет — uint32 Priority = Storage.GetColumn<FMegaMeshPriorityColumn>(Row)->Priority;
217     Записывает в Prefix.Prefix значение Priority
220 Иначе
222   Объявляет — uint32 Priority = Storage.GetColumn<FMegaMeshModifierSortColumn>(Row)->SortKey;
223   Записывает в Prefix.Prefix значение Priority
228 Возвращает Prefix
```

<a id="sym-265889"></a>

## UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::FMegaMeshLayerNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 235 · function

```
UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::FMegaMeshLayerNameWidgetConstructor()
```

AST · строки 235–238

```
236 Инициализирует — : Super(StaticStruct())
237 Пустое тело функции.
```

<a id="sym-265890"></a>

## UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 240 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 240–258

```
246 Объявляет — FTypedElementLabelColumn* LabelCol = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow);
247 Объявляет — FText Label = LabelCol != nullptr ? FText::FromString(LabelCol->Label) : LOCTEXT("MegaMeshLayerNameWidget_NoLabel", "NO LABEL");
250 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshLayerNameWidget, TargetRow, WidgetRow) .Label(Label) ]
```

<a id="sym-265891"></a>

## UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::FMegaMeshModifierNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 265 · function

```
UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::FMegaMeshModifierNameWidgetConstructor()
```

AST · строки 265–268

```
266 Инициализирует — : Super(StaticStruct())
267 Пустое тело функции.
```

<a id="sym-265892"></a>

## UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 270 · function

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 270–288

```
276 Объявляет — FTypedElementLabelColumn* LabelCol = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow);
277 Объявляет — FText Label = LabelCol != nullptr ? FText::FromString(LabelCol->Label) : LOCTEXT("MegaMeshLayerNameWidget_NoLabel", "NO LABEL");
280 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshLayerNameWidget, TargetRow, WidgetRow) .Label(Label) ]
```

<a id="sym-265893"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 294 · function

```
void UE::MeshPartition::SMegaMeshLayerNameWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 294–319

```
296 Записывает в TargetRow значение InTargetRow
297 Записывает в WidgetRow значение InWidgetRow
299 Записывает в Label значение InArgs._Label
301 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SImage) .Visibility(this, &SMegaMeshLayerNameWidget::GetIconVisibility) .Image(this, &SMegaMeshLayerNameWidget::GetBrush) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(Label) ] ]
```

<a id="sym-265894"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetIconVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 323 · function

```
EVisibility UE::MeshPartition::SMegaMeshLayerNameWidget::GetIconVisibility() const
```

AST · строки 323–341

```
325 Объявляет — Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
326 Если (DataStorage)
328   Объявляет — bool bIsLayer = DataStorage->HasColumns<FIsMegaMeshDefinitionLayerTag>(TargetRow);
329   Если (bIsLayer)
331     Объявляет — bool bIsActive = DataStorage->HasColumns<FMegaMeshActiveLayerTag>(TargetRow);
332     Возвращает bIsActive ? EVisibility::Visible : EVisibility::Hidden
334   Иначе
336     Возвращает EVisibility::Visible
340 Возвращает EVisibility::Hidden
```

<a id="sym-265895"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 343 · function

```
const FSlateBrush * UE::MeshPartition::SMegaMeshLayerNameWidget::GetBrush() const
```

AST · строки 343–366

```
345 Объявляет — Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage();
346 Если (DataStorage)
348   Объявляет — bool bIsLayer = DataStorage->HasColumns<FIsMegaMeshDefinitionLayerTag>(TargetRow);
349   Если (bIsLayer)
351     Объявляет — static const FName ActiveIcon = TEXT("Icons.Star");
352     Объявляет — const FSlateBrush* ActiveIconBrush = FAppStyle::Get().GetBrush(ActiveIcon);
353     Возвращает ActiveIconBrush
355   Иначе
357     Если (DataStorage->HasColumns<FTypedElementClassTypeInfoColumn>(TargetRow))
359       Объявляет — FTypedElementClassTypeInfoColumn* TypeInfo = DataStorage->GetColumn<FTypedElementClassTypeInfoColumn>(TargetRow);
360       Объявляет — const FSlateBrush* ModifierIconBrush = FMegaMeshEditorUIStyle::Get()->GetBrush(FName(TypeInfo->TypeInfo.Get()->GetAuthoredName()));
361       Возвращает ModifierIconBrush
365 Возвращает nullptr
```

<a id="sym-265896"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 368 · function

```
FText UE::MeshPartition::SMegaMeshLayerNameWidget::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "MegaMeshLayerNameLabel", "Foo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает LOCTEXT("MegaMeshLayerNameLabel", "Foo")
```

<a id="sym-265897"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 373 · function

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorage()
```

AST · строки 373–377

```
375 Объявляет — using namespace Editor::DataStorage;
376 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-265898"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 379 · function

```
Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageUI()
```

AST · строки 379–383

```
381 Объявляет — using namespace Editor::DataStorage;
382 Возвращает GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
```

<a id="sym-265899"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.cpp, строка 385 · function

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageCompatibility()
```

AST · строки 385–389

```
387 Объявляет — using namespace Editor::DataStorage;
388 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-265900"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::FNameWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 31 · prototype

```
UE::MeshPartition::FNameWidgetHeaderConstructor::FNameWidgetHeaderConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265873)

<a id="sym-265901"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::~FNameWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 32 · prototype

```
UE::MeshPartition::FNameWidgetHeaderConstructor::~FNameWidgetHeaderConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265902"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 34 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FNameWidgetHeaderConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-265903"></a>

## UE::MeshPartition::FNameWidgetHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 41 · prototype

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FNameWidgetHeaderConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265875)

<a id="sym-265904"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::FMeshPartitionTypeInfoHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 57 · prototype

```
UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::FMeshPartitionTypeInfoHeaderConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265876)

<a id="sym-265905"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::~FMeshPartitionTypeInfoHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 58 · prototype

```
UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::~FMeshPartitionTypeInfoHeaderConstructor()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265906"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 60 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-265907"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 67 · prototype

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FMeshPartitionTypeInfoHeaderConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265878)

<a id="sym-265908"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::FMeshPartitionTypeInfoCellConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 81 · prototype

```
UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::FMeshPartitionTypeInfoCellConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265879)

<a id="sym-265909"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::~FMeshPartitionTypeInfoCellConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 82 · prototype

```
UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::~FMeshPartitionTypeInfoCellConstructor()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265910"></a>

## UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::ConstructColumnSorters

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 84 · prototype

```
TArray<TSharedPtr<const Editor::DataStorage::FColumnSorterInterface>> UE::MeshPartition::FMeshPartitionTypeInfoCellConstructor::ConstructColumnSorters(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265880)

<a id="sym-265911"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::GetSortType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 92 · prototype

```
ESortType UE::MeshPartition::FMegaMeshNameWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265885)

<a id="sym-265912"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::GetShortName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 93 · prototype

```
FText UE::MeshPartition::FMegaMeshNameWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265886)

<a id="sym-265913"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::Compare

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 94 · prototype

```
int32 UE::MeshPartition::FMegaMeshNameWidgetSorter::Compare(const Editor::DataStorage::ICoreProvider & Storage,Editor::DataStorage::RowHandle Left,Editor::DataStorage::RowHandle Right) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265887)

<a id="sym-265914"></a>

## UE::MeshPartition::FMegaMeshNameWidgetSorter::CalculatePrefix

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 95 · prototype

```
Editor::DataStorage::FPrefixInfo UE::MeshPartition::FMegaMeshNameWidgetSorter::CalculatePrefix(const Editor::DataStorage::ICoreProvider & Storage,Editor::DataStorage::RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0266.md#sym-265888)

<a id="sym-265915"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::FMegaMeshNameWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 105 · prototype

```
UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::FMegaMeshNameWidgetConstructorDelegator()
```

[Разбор связанной реализации](symbols-0266.md#sym-265881)

<a id="sym-265916"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::~FMegaMeshNameWidgetConstructorDelegator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 106 · prototype

```
UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::~FMegaMeshNameWidgetConstructorDelegator()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265917"></a>

## UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 108 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshNameWidgetConstructorDelegator::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265882)

<a id="sym-265918"></a>

## UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::FMegaMeshLayerNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 124 · prototype

```
UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::FMegaMeshLayerNameWidgetConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265889)

<a id="sym-265919"></a>

## UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::~FMegaMeshLayerNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 125 · prototype

```
UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::~FMegaMeshLayerNameWidgetConstructor()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265920"></a>

## UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 127 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshLayerNameWidgetConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265890)

<a id="sym-265921"></a>

## UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::FMegaMeshModifierNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 143 · prototype

```
UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::FMegaMeshModifierNameWidgetConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265891)

<a id="sym-265922"></a>

## UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::~FMegaMeshModifierNameWidgetConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 144 · prototype

```
UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::~FMegaMeshModifierNameWidgetConstructor()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265923"></a>

## UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 146 · prototype

```
TSharedPtr<SWidget> UE::MeshPartition::FMegaMeshModifierNameWidgetConstructor::CreateWidget(Editor::DataStorage::ICoreProvider * DataStorage,Editor::DataStorage::IUiProvider * DataStorageUi,Editor::DataStorage::RowHandle TargetRow,Editor::DataStorage::RowHandle WidgetRow,const Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265892)

<a id="sym-265924"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 163 · function

```
UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_BEGIN_ARGS(SMegaMeshLayerNameWidget)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-265925"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_ATTRIBUTE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 164 · prototype

```
UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_ATTRIBUTE(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-265926"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 165 · prototype

```
UE::MeshPartition::SMegaMeshLayerNameWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-265927"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetIconVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 172 · prototype

```
EVisibility UE::MeshPartition::SMegaMeshLayerNameWidget::GetIconVisibility() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265894)

<a id="sym-265928"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 173 · prototype

```
const FSlateBrush * UE::MeshPartition::SMegaMeshLayerNameWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265895)

<a id="sym-265929"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 174 · prototype

```
FText UE::MeshPartition::SMegaMeshLayerNameWidget::GetLabel() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265896)

<a id="sym-265930"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 183 · prototype

```
Editor::DataStorage::ICoreProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0266.md#sym-265897)

<a id="sym-265931"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 184 · prototype

```
Editor::DataStorage::IUiProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0266.md#sym-265898)

<a id="sym-265932"></a>

## UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerNameWidget.h, строка 185 · prototype

```
Editor::DataStorage::ICompatibilityProvider * UE::MeshPartition::SMegaMeshLayerNameWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0266.md#sym-265899)

<a id="sym-265933"></a>

## FMegaMeshVisibilityWidgetHeaderConstructor::FMegaMeshVisibilityWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 28 · function

```
FMegaMeshVisibilityWidgetHeaderConstructor::FMegaMeshVisibilityWidgetHeaderConstructor()
```

AST · строки 28–31

```
29 Инициализирует — : Super(StaticStruct())
30 Пустое тело функции.
```

<a id="sym-265934"></a>

## FMegaMeshVisibilityWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 33 · function

```
TSharedPtr<SWidget> FMegaMeshVisibilityWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 33–47

```
37 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
43 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BoundingBoxHeader"))) .ToolTipText(LOCTEXT("MegaMeshVisibilityWidgetHeader", "Bounding Box Visibility"))
```

<a id="sym-265935"></a>

## FMegaMeshVisibilityFlagWidget::FMegaMeshVisibilityFlagWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 53 · function

```
FMegaMeshVisibilityFlagWidget::FMegaMeshVisibilityFlagWidget()
```

AST · строки 53–56

```
54 Инициализирует — : Super(StaticStruct())
55 Пустое тело функции.
```

<a id="sym-265936"></a>

## FMegaMeshVisibilityFlagWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 58 · function

```
TSharedPtr<SWidget> FMegaMeshVisibilityFlagWidget::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 58–71

```
63 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SMegaMeshVisibilityWidget, TargetRow, WidgetRow) .ToolTipText(LOCTEXT("MegaMeshVisibilityToggleTooltip", "Toggles the visibility.")) ]
```

<a id="sym-265937"></a>

## SMegaMeshVisibilityWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 77 · function

```
void SMegaMeshVisibilityWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 77–101

```
79 Записывает в TargetRow значение InTargetRow
80 Записывает в WidgetRow значение InWidgetRow
82 Вызывает SImage::Construct( SImage::FArguments() .IsEnabled(this, &SMegaMeshVisibilityWidget::IsEnabled) .ColorAndOpacity(this, &SMegaMeshVisibilityWidget::GetForegroundColor) .Image(this, &SMegaMeshVisibilityWidget::GetBrush) )
90 Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("Level.VisibleHighlightIcon16x");
91 Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("Level.VisibleIcon16x");
92 Объявляет — static const FName NAME_NotVisibleHoveredBrush = TEXT("Level.NotVisibleHighlightIcon16x");
93 Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("Level.NotVisibleIcon16x");
95 Записывает в VisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleHoveredBrush)
96 Записывает в VisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleNotHoveredBrush)
98 Записывает в NotVisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleHoveredBrush)
99 Записывает в NotVisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleNotHoveredBrush)
```

<a id="sym-265938"></a>

## SMegaMeshVisibilityWidget::HandleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 103 · function

```
FReply SMegaMeshVisibilityWidget::HandleClick()
```

AST · строки 103–118

```
105 Если (!IsEnabled())
107   Возвращает FReply::Unhandled()
111 Вызывает UndoTransaction.Reset(new FScopedTransaction(LOCTEXT("SetMegaMeshLayerVisibility", "Set Layer Visibility")))
113 Объявляет — const bool bVisible = !IsVisible();
115 Вызывает SetIsVisible(bVisible)
117 Возвращает FReply::Handled()
```

<a id="sym-265939"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonDoubleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 120 · function

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает HandleClick()
```

<a id="sym-265940"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonDown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 126 · function

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 126–134

```
128 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
130   Возвращает FReply::Unhandled()
133 Возвращает HandleClick()
```

<a id="sym-265941"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonUp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 137 · function

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 137–146

```
139 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
141   Вызывает UndoTransaction.Reset()
142   Возвращает FReply::Handled()
145 Возвращает FReply::Unhandled()
```

<a id="sym-265942"></a>

## SMegaMeshVisibilityWidget::OnMouseCaptureLost

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 149 · function

```
void SMegaMeshVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает UndoTransaction.Reset()
```

<a id="sym-265943"></a>

## SMegaMeshVisibilityWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 155 · function

```
const FSlateBrush * SMegaMeshVisibilityWidget::GetBrush() const
```

AST · строки 155–165

```
157 Если (IsVisible())
159   Возвращает IsHovered() ? VisibleHoveredBrush : VisibleNotHoveredBrush
161 Иначе
163   Возвращает IsHovered() ? NotVisibleHoveredBrush : NotVisibleNotHoveredBrush
```

<a id="sym-265944"></a>

## SMegaMeshVisibilityWidget::GetForegroundColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 167 · function

```
FSlateColor SMegaMeshVisibilityWidget::GetForegroundColor() const
```

AST · строки 167–177

```
169 Объявляет — const bool bIsHovered = IsHovered();
171 Если (bIsHovered)
173   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
176 Возвращает FSlateColor::UseForeground()
```

<a id="sym-265945"></a>

## SMegaMeshVisibilityWidget::IsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 180 · function

```
bool SMegaMeshVisibilityWidget::IsVisible() const
```

AST · строки 180–193

```
182 Объявляет — using namespace UE::Editor::DataStorage;
183 Если (ICoreProvider* DataStorage = GetDataStorage())
185   Объявляет — UE::MeshPartition::FMegaMeshDrawBoundsColumn* DrawBoundsColumn = DataStorage->GetColumn<UE::MeshPartition::FMegaMeshDrawBoundsColumn>(TargetRow);
186   Если (DrawBoundsColumn)
188     Возвращает DrawBoundsColumn->bEnabled
192 Возвращает true
```

<a id="sym-265946"></a>

## SMegaMeshVisibilityWidget::SetIsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 196 · function

```
void SMegaMeshVisibilityWidget::SetIsVisible(const bool bVisible)
```

AST · строки 196–208

```
198 Объявляет — using namespace UE::Editor::DataStorage;
199 Если (ICoreProvider* DataStorage = GetDataStorage())
201   Объявляет — UE::MeshPartition::FMegaMeshDrawBoundsColumn* DrawBoundsColumn = DataStorage->GetColumn<UE::MeshPartition::FMegaMeshDrawBoundsColumn>(TargetRow);
202   Если (DrawBoundsColumn)
204     Записывает в DrawBoundsColumn->bEnabled значение bVisible
206   Вызывает DataStorage->AddColumn<UE::MeshPartition::FMegaMeshUpdatedTag>(TargetRow)
```

<a id="sym-265947"></a>

## SMegaMeshVisibilityWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 210 · function

```
UE::Editor::DataStorage::ICoreProvider * SMegaMeshVisibilityWidget::GetDataStorage()
```

AST · строки 210–214

```
212 Объявляет — using namespace UE::Editor::DataStorage;
213 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-265948"></a>

## SMegaMeshVisibilityWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 216 · function

```
UE::Editor::DataStorage::ICoreProvider * SMegaMeshVisibilityWidget::GetDataStorageUI()
```

AST · строки 216–220

```
218 Объявляет — using namespace UE::Editor::DataStorage;
219 Возвращает GetMutableDataStorageFeature<ICoreProvider>(UiFeatureName)
```

<a id="sym-265949"></a>

## SMegaMeshVisibilityWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.cpp, строка 222 · function

```
UE::Editor::DataStorage::ICompatibilityProvider * SMegaMeshVisibilityWidget::GetDataStorageCompatibility()
```

AST · строки 222–226

```
224 Объявляет — using namespace UE::Editor::DataStorage;
225 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-265950"></a>

## FMegaMeshVisibilityWidgetHeaderConstructor::FMegaMeshVisibilityWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 24 · prototype

```
FMegaMeshVisibilityWidgetHeaderConstructor::FMegaMeshVisibilityWidgetHeaderConstructor()
```

[Разбор связанной реализации](symbols-0266.md#sym-265933)

<a id="sym-265951"></a>

## FMegaMeshVisibilityWidgetHeaderConstructor::~FMegaMeshVisibilityWidgetHeaderConstructor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 25 · prototype

```
FMegaMeshVisibilityWidgetHeaderConstructor::~FMegaMeshVisibilityWidgetHeaderConstructor()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265952"></a>

## FMegaMeshVisibilityWidgetHeaderConstructor::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 27 · prototype

```
TSharedPtr<SWidget> FMegaMeshVisibilityWidgetHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265934)

<a id="sym-265953"></a>

## FMegaMeshVisibilityFlagWidget::FMegaMeshVisibilityFlagWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 43 · prototype

```
FMegaMeshVisibilityFlagWidget::FMegaMeshVisibilityFlagWidget()
```

[Разбор связанной реализации](symbols-0266.md#sym-265935)

<a id="sym-265954"></a>

## FMegaMeshVisibilityFlagWidget::~FMegaMeshVisibilityFlagWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 44 · prototype

```
FMegaMeshVisibilityFlagWidget::~FMegaMeshVisibilityFlagWidget()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-265955"></a>

## FMegaMeshVisibilityFlagWidget::CreateWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 46 · prototype

```
TSharedPtr<SWidget> FMegaMeshVisibilityFlagWidget::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0266.md#sym-265936)

<a id="sym-265956"></a>

## SMegaMeshVisibilityWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 63 · function

```
SMegaMeshVisibilityWidget::SLATE_BEGIN_ARGS(SMegaMeshVisibilityWidget)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-265957"></a>

## SMegaMeshVisibilityWidget::SLATE_END_ARGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 64 · prototype

```
SMegaMeshVisibilityWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-265958"></a>

## SMegaMeshVisibilityWidget::IsEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 72 · function

```
bool SMegaMeshVisibilityWidget::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-265959"></a>

## SMegaMeshVisibilityWidget::GetBrush

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 75 · prototype

```
const FSlateBrush * SMegaMeshVisibilityWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265943)

Комментарий исходника

```
Get the brush for this widget
```

<a id="sym-265960"></a>

## SMegaMeshVisibilityWidget::HandleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 77 · prototype

```
FReply SMegaMeshVisibilityWidget::HandleClick()
```

[Разбор связанной реализации](symbols-0266.md#sym-265938)

<a id="sym-265961"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonDoubleClick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 79 · prototype

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265939)

<a id="sym-265962"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonDown

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 82 · prototype

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265940)

Комментарий исходника

```
Called when the mouse button is pressed down on this widget
```

<a id="sym-265963"></a>

## SMegaMeshVisibilityWidget::OnMouseButtonUp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 85 · prototype

```
FReply SMegaMeshVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265941)

Комментарий исходника

```
Process a mouse up message
```

<a id="sym-265964"></a>

## SMegaMeshVisibilityWidget::OnMouseCaptureLost

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 88 · prototype

```
void SMegaMeshVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0266.md#sym-265942)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-265965"></a>

## SMegaMeshVisibilityWidget::GetForegroundColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 90 · prototype

```
FSlateColor SMegaMeshVisibilityWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265944)

<a id="sym-265966"></a>

## SMegaMeshVisibilityWidget::IsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 93 · prototype

```
bool SMegaMeshVisibilityWidget::IsVisible() const
```

[Разбор связанной реализации](symbols-0266.md#sym-265945)

Комментарий исходника

```
Check if the TargetRow Object is Visible
```

<a id="sym-265967"></a>

## SMegaMeshVisibilityWidget::SetIsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 96 · prototype

```
void SMegaMeshVisibilityWidget::SetIsVisible(const bool bVisible)
```

[Разбор связанной реализации](symbols-0266.md#sym-265946)

Комментарий исходника

```
Set the item this widget is responsible for to be hidden or shown
```

<a id="sym-265968"></a>

## SMegaMeshVisibilityWidget::GetDataStorage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 112 · prototype

```
UE::Editor::DataStorage::ICoreProvider * SMegaMeshVisibilityWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0266.md#sym-265947)

<a id="sym-265969"></a>

## SMegaMeshVisibilityWidget::GetDataStorageUI

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 113 · prototype

```
UE::Editor::DataStorage::ICoreProvider * SMegaMeshVisibilityWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0266.md#sym-265948)

<a id="sym-265970"></a>

## SMegaMeshVisibilityWidget::GetDataStorageCompatibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionLayerVisibilityWidget.h, строка 114 · prototype

```
UE::Editor::DataStorage::ICompatibilityProvider * SMegaMeshVisibilityWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0266.md#sym-265949)

<a id="sym-265971"></a>

## UFilterSettings::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 82 · function

```
void UFilterSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 82–87

```
84 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
86 Вызывает OnModified.Broadcast(this, PropertyChangedEvent.Property)
```

<a id="sym-265972"></a>

## UE::MeshPartition::SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 95 · function

```
UE::MeshPartition::SLATE_IMPLEMENT_WIDGET(SMegaMeshSettingsWidget)
```

Границы Ctags · строки 95–99

```
97 Пустое тело функции.
```

<a id="sym-265973"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::SMegaMeshSettingsWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 101 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::SMegaMeshSettingsWidget()
```

AST · строки 101–105

```
103 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &SMegaMeshSettingsWidget::OnLevelSelectionChanged)
104 Вызывает USelection::SelectObjectEvent.AddRaw(this, &SMegaMeshSettingsWidget::OnLevelSelectionChanged)
```

<a id="sym-265974"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::~SMegaMeshSettingsWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 107 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::~SMegaMeshSettingsWidget()
```

AST · строки 107–111

```
109 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
110 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
```

<a id="sym-265975"></a>

## UE::MeshPartition::SMegaMeshSettingsWidgetLocals::MakeDetailsView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 115 · function

```
TSharedRef<IDetailsView> UE::MeshPartition::SMegaMeshSettingsWidgetLocals::MakeDetailsView()
```

AST · строки 115–137

```
117 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
119 Объявляет — FDetailsViewArgs DetailsViewArgs;
120 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::ObjectsUseNameArea
121 Записывает в DetailsViewArgs.bShowObjectLabel значение true
122 Записывает в DetailsViewArgs.bAllowSearch значение true
123 Записывает в DetailsViewArgs.bHideSelectionTip значение true
124 Записывает в DetailsViewArgs.bShowCustomFilterOption значение true
125 Записывает в DetailsViewArgs.bShowSectionSelector значение false
126 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение true
127 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
128 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение true
129 Записывает в DetailsViewArgs.bShowOptions значение false
130 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
131 Вызывает DetailsViewArgs.InitialSections.Add(FName(TEXT("MeshPartition")))
134 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
136 Возвращает DetailsView
```

<a id="sym-265976"></a>

## UE::MeshPartition::SMegaMeshSettingsWidgetLocals::MakeFilterDetailsView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 139 · function

```
TSharedRef<IDetailsView> UE::MeshPartition::SMegaMeshSettingsWidgetLocals::MakeFilterDetailsView()
```

AST · строки 139–158

```
141 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
143 Объявляет — FDetailsViewArgs DetailsViewArgs;
144 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
145 Записывает в DetailsViewArgs.bAllowSearch значение false
146 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
147 Записывает в DetailsViewArgs.bShowSectionSelector значение false
148 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
149 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
150 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
151 Записывает в DetailsViewArgs.bShowOptions значение false
152 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
155 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
157 Возвращает DetailsView
```

<a id="sym-265977"></a>

## UE::MeshPartition::SMegaMeshSettingsWidgetLocals::GetModifierFromOutlinerItem

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 160 · function

```
UActorComponent * UE::MeshPartition::SMegaMeshSettingsWidgetLocals::GetModifierFromOutlinerItem(ISceneOutlinerTreeItem & TreeItemRef)
```

AST · строки 160–176

```
162 Объявляет — using namespace Editor::Outliner;
163 Объявляет — using namespace Editor::DataStorage;
165 Если (FTedsOutlinerTreeItem* TEDSItem = TreeItemRef.CastTo<FTedsOutlinerTreeItem>())
167   Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
168   Если (TEDSItem->IsValid() && Storage)
170     Объявляет — const FTypedElementUObjectColumn* RawObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(TEDSItem->GetRowHandle());
171     Возвращает RawObjectColumn ? Cast<UActorComponent>(RawObjectColumn->Object) : nullptr
175 Возвращает nullptr
```

<a id="sym-265978"></a>

## UE::MeshPartition::SMegaMeshSettingsWidgetLocals::GenerateDefinitionPathString

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 178 · function

```
FText UE::MeshPartition::SMegaMeshSettingsWidgetLocals::GenerateDefinitionPathString(UMeshPartitionDefinition * Definition)
```

AST · строки 178–205

```
180 Если (Definition)
182   Объявляет — FString Path = Definition->GetPathName();
183   Объявляет — TArray<FString> PathParts;
184   Вызывает Path.ParseIntoArray(PathParts, TEXT("/"))
185   Объявляет — FString TruncatedPath = "..";
186   Цикл — for (int Index = FMath::Max(0, PathParts.Num() - 2); Index < PathParts.Num(); Index++)
188     Если (Index == PathParts.Num() - 1)
190       Объявляет — FString AssetName;
191       Вызывает PathParts[Index].Split(".", &AssetName, nullptr)
192       Вызывает TruncatedPath.PathAppend(*AssetName, AssetName.Len())
194     Иначе
196       Вызывает TruncatedPath.PathAppend(*PathParts[Index], PathParts[Index].Len())
199   Возвращает FText::FromString(TruncatedPath)
201 Иначе
203   Возвращает LOCTEXT("MegaMeshSettingsWidget_NoDefinition", "No Definition Assigned")
```

<a id="sym-265979"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::AddReferencedObjects

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 208 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами FilterSettings. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Collector.AddReferencedObject(FilterSettings)
```

<a id="sym-265980"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Construct

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 213 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::Construct(const FArguments & InArgs)
```

AST · строки 213–396

```
215 Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("Level.VisibleHighlightIcon16x");
219 Объявляет — FSlimHorizontalToolBarBuilder Toolbar(nullptr, FMultiBoxCustomization::None);
220 Вызывает Toolbar.SetStyle(&FMegaMeshEditorUIStyle::Get().Get(), "OutlinerToolbar")
222 Записывает в PreviousBoundsFilterActor значение nullptr
223 Записывает в FilterSettings значение NewObject<UFilterSettings>()
224 Вызывает FilterSettings->GetOnModified().AddSP(this, &SMegaMeshSettingsWidget::OnFilterSettingsModified)
225 Записывает в DetailsView значение SMegaMeshSettingsWidgetLocals::MakeDetailsView()
226 Записывает в FilterDetailsView значение SMegaMeshSettingsWidgetLocals::MakeFilterDetailsView()
228 Если (FilterSettings)
230   Вызывает FilterDetailsView->SetObject(FilterSettings)
233 Вызывает Toolbar.AddComboButton( FUIAction(), FOnGetContent::CreateLambda( [this]() { FMenuBuilder Menu(true, nullptr); Menu.AddMenuEntry(LOCTEXT("SMegaMeshSettingsWidget_FindInContentBrowser", "Find in Content Browser"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.TabIcon"), FUIAction( FExecuteAction::CreateRaw(this, &SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser), FCanExecuteAction::CreateRaw(this, &SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser) )); return Menu.MakeWidget(); }), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true )
256 Вызывает OnMegaMeshSelectorOpening()
258 Объявляет — bool bUseHierarchyViewer = CVarMeshPartitionOutlinerEnableTedsHierarchyWidget->GetBool();
260 Объявляет — TSharedPtr<SWidget> OutlinerWidget;
261 Объявляет — using namespace Editor::DataStorage;
262 Если (ICoreProvider* DataStorage = GetDataStorage())
264   Если (!AreEditorDataStorageFeaturesEnabled())
266     Записывает в OutlinerWidget значение SNew(STextBlock) .Text(LOCTEXT("TEDSPluginNotEnabledText", "You need to enable the Typed Element Data Storage plugin to see the table viewer!"))
269   Иначе
271     Если (!bUseHierarchyViewer)
273       Записывает в OutlinerWidget значение Outliner = CreateOutlinerWidget().ToSharedPtr()
275     Иначе
277       Записывает в OutlinerWidget значение HierarchyViewer = CreateHierarchyWidget().ToSharedPtr()
282 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FMegaMeshEditorUIStyle::Get()->GetBrush(TEXT("BlackBorderFillBrush"))) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(5,2,5,7) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) [ SAssignNew(MegaMeshSelector, SComboBox<TSharedPtr<FMegaMeshEntry>>) .OptionsSource(&MegaMeshList) .InitiallySelectedItem(ActiveMegaMesh) .OnSelectionChanged(this, &SMegaMeshSettingsWidget::OnComboBoxSelectionChanged) .OnGenerateWidget(this, &SMegaMeshSettingsWidget::GenerateMegaMeshEntry) .OnComboBoxOpening(this, &SMegaMeshSettingsWidget::OnMegaMeshSelectorOpening) .ToolTipText(LOCTEXT("SMegaMeshSettingsWidget_SelectMegaMeshTooltip", "Select which Mesh Partition Actor and its modifiers to view.")) [ SNew(STextBlock) .Text(this, &SMegaMeshSettingsWidget::GetActiveMegaMeshLabel) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SButton) .OnClicked(this, &SMegaMeshSettingsWidget::OnMegaMeshSelectClicked) .ButtonStyle(&FMegaMeshEditorUIStyle::Get()->GetWidgetStyle<FButtonStyle>("OutlinerButton")) .IsEnabled(this, &SMegaMeshSettingsWidget::IsActiveMegaMesh) .ToolTipText(LOCTEXT("SMegaMeshSettingsWidget_SelectInEditorMegaMeshButtonTooltip","Select this Mesh Partition in Editor.")) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.SelectInViewport")) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0,0,10,0) [ SAssignNew(DefinitionPath, STextBlock) .Text(this, &SMegaMeshSettingsWidget::GetActiveDefinitionLabel) .Justification(ETextJustify::InvariantLeft) .ToolTipText(LOCTEXT("SMegaMeshSettingsWidget_DefinitionTooltip", "Currently assigned Mesh Partition definition asset, if available.")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) [ Toolbar.MakeWidget() ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda([bUseHierarchyViewer]() -> EVisibility { return bUseHierarchyViewer ? EVisibility::Visible : EVisibility::Collapsed; }) [ FilterDetailsView.ToSharedRef() ] ] +SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() [ OutlinerWidget.IsValid() ? OutlinerWidget.ToSharedRef() : SNew(SBorder) ] + SSplitter::Slot() [ SNew(SBox) .Padding(0,5) [ DetailsView.ToSharedRef() ] ] ] ] ]
```

<a id="sym-265981"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Construct::__anon10b2df280102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 237 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::Construct::__anon10b2df280102()
```

Лямбда AST · строки 237–249

```
236 Захват лямбды — [this]
238 Объявляет — FMenuBuilder Menu(true, nullptr);
240 Вызывает Menu.AddMenuEntry(LOCTEXT("SMegaMeshSettingsWidget_FindInContentBrowser", "Find in Content Browser"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.TabIcon"), FUIAction( FExecuteAction::CreateRaw(this, &SMegaMeshSettingsWidget::OpenDefinitionInContentBrowser), FCanExecuteAction::CreateRaw(this, &SMegaMeshSettingsWidget::CanOpenDefinitionInContentBrowser) ))
248 Возвращает Menu.MakeWidget()
```

<a id="sym-265982"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Construct::__anon10b2df280202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 368 · function

```
EVisibility UE::MeshPartition::SMegaMeshSettingsWidget::Construct::__anon10b2df280202()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [bUseHierarchyViewer]
369 Возвращает bUseHierarchyViewer ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-265983"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnFilterSettingsModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 398 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OnFilterSettingsModified(UObject *,FProperty *)
```

AST · строки 398–427

```
400 Объявляет — using namespace Editor::DataStorage;
401 Объявляет — using namespace Editor::Outliner;
403 Если (FilterSettings)
405   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); Storage != nullptr)
407     Если (PreviousBoundsFilterActor.IsValid())
409       Объявляет — RowHandle Row = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(PreviousBoundsFilterActor.Get()));
410       Если (Row != InvalidRowHandle)
412         Вызывает Storage->RemoveColumn<FMegaMeshBoundsFilterSourceTag>(Row)
416     Если (FilterSettings->BoundsFilterActor.LoadSynchronous())
418       Объявляет — RowHandle Row = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(FilterSettings->BoundsFilterActor.Get()));
419       Если (Row != InvalidRowHandle)
421         Вызывает Storage->AddColumn<FMegaMeshBoundsFilterSourceTag>(Row)
423       Записывает в PreviousBoundsFilterActor значение FilterSettings->BoundsFilterActor.LoadSynchronous()
```

<a id="sym-265984"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 429 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 429–456

```
431 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
434 Если (!ActiveMegaMesh)
436   Вызывает RebuildMegaMeshSelectionList()
437   Если (MegaMeshList.Num() > 0)
439     Записывает в ActiveMegaMesh значение MegaMeshList[0]
440     Вызывает MegaMeshSelector->SetSelectedItem(ActiveMegaMesh)
444 Если (ActiveMegaMesh)
446   Если (ActiveMegaMesh->MegaMesh.IsValid())
448     Записывает в ActiveMegaMesh->Definition значение ActiveMegaMesh->MegaMesh.Pin()->GetMeshPartitionDefinition()
450   Иначе
452     Записывает в ActiveMegaMesh значение nullptr
```

<a id="sym-265985"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 459 · function

```
TSharedRef<SSceneOutliner> UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner(const FSceneOutlinerInitializationOptions & InInitOptions,const Editor::Outliner::FTedsOutlinerParams & InInitTedsOptions) const
```

AST · строки 459–492

```
461 Объявляет — using namespace Editor::DataStorage;
462 Объявляет — using namespace Editor::Outliner;
464 Вызывает ensureMsgf(AreEditorDataStorageFeaturesEnabled(), TEXT("Unable to initialize the Teds-Outliner before TEDS itself is initialized."))
466 Объявляет — FSceneOutlinerInitializationOptions InitOptions(InInitOptions);
467 Объявляет — FTedsOutlinerParams InitTedsOptions(InInitTedsOptions);
469 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([&InitTedsOptions](SSceneOutliner* Outliner) { InitTedsOptions.SceneOutliner = Outliner; return new FTedsOutlinerMode(InitTedsOptions); })
475 Ветка препроцессора — #if 0
477   Если (InInitTedsOptions.bShowRowHandleColumn)
479     Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerRowHandleColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 2, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FSceneOutlinerRowHandleColumn(InSceneOutliner)); })))
488 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10))
490 Объявляет — TSharedRef<SSceneOutliner> TedsOutlinerShared = SNew(SSceneOutliner, InitOptions);
491 Возвращает TedsOutlinerShared
```

<a id="sym-265986"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner::__anon10b2df280302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 470 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutliner::__anon10b2df280302(SSceneOutliner* Outliner)
```

Лямбда AST · строки 470–474

```
469 Захват лямбды — [&InitTedsOptions]
471 Записывает в InitTedsOptions.SceneOutliner значение Outliner
473 Возвращает new FTedsOutlinerMode(InitTedsOptions)
```

<a id="sym-265987"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 494 · function

```
TSharedRef<SSceneOutliner> UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget()
```

AST · строки 494–615

```
496 Объявляет — using namespace Editor;
498 Объявляет — using namespace DataStorage::Queries;
499 Объявляет — using namespace Editor::Outliner;
501 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
504 Объявляет — DataStorage::FQueryDescription OutlinerQueryDescription = Select() .Where( ( (TColumn<FIsMegaMeshModifierTag>() && TColumn<FMegaMeshNotHiddenInOutlinerTag>()) || TColumn<FIsMegaMeshDefinitionLayerTag>()) && TColumn<FIsMegaMeshActiveInOutlinerTag>() ) .Compile();
509 Объявляет — FMetaData GenericMetaData = FMetaData();
510 Вызывает GenericMetaData.AddOrSetMutableData("bAllowSorting", false)
511 Вызывает GenericMetaData.AddOrSetMutableData("bColumnInitialSortIsAscending", false)
513 Объявляет — const FTedsOutlinerColumnDescription ColumnDescription ({ FTypedElementLabelColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct(), FMegaMeshDrawBoundsColumn::StaticStruct(), FMegaMeshBuildUpToThisLayerColumn::StaticStruct(), FMegaMeshModifierTiming::StaticStruct(), FParentActorRefColumn::StaticStruct() }, GenericMetaData);
522 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
523 Записывает в InitOptions.bShowHeaderRow значение true
524 Записывает в InitOptions.FilterBarOptions.bHasFilterBar значение true
525 Записывает в InitOptions.bShowTransient значение true
526 Записывает в InitOptions.OutlinerIdentifier значение "MegaMeshOutliner"
527 Записывает в InitOptions.PrimaryColumnName значение FName(FTypedElementLabelColumn::StaticStruct()->GetDisplayNameText().ToString())
530 Объявляет — FTedsOutlinerParams Params(nullptr);
531 Записывает в Params.QueryDescription значение OutlinerQueryDescription
532 Записывает в Params.bShowRowHandleColumn значение false
533 Записывает в Params.ColumnDescription значение ColumnDescription
534 Записывает в Params.CellWidgetPurpose значение IUiProvider::FPurposeInfo(TEXT("MegaMesh"), TEXT("Outliner"), NAME_None).GeneratePurposeID()
535 Записывает в Params.LabelWidgetPurpose значение IUiProvider::FPurposeInfo(TEXT("MegaMesh"), TEXT("Outliner"), TEXT("LayerName")).GeneratePurposeID()
536 Записывает в Params.HeaderWidgetPurpose значение IUiProvider::FPurposeInfo(TEXT("MegaMesh"), TEXT("OutlinerHeader"), NAME_None).GeneratePurposeID()
538 Объявляет — const FTedsOutlinerHierarchyData::FGetParentRowHandle RowHandleGetter = FTedsOutlinerHierarchyData::FGetParentRowHandle::CreateLambda([](const void* InColumnData) { if (const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn*>(InColumnData)) { return ParentColumn->Parent; } return InvalidRowHandle; });
547 Объявляет — const FTedsOutlinerHierarchyData::FGetChildrenRowsHandles ChildrenRowHandlesGetter = FTedsOutlinerHierarchyData::FGetChildrenRowsHandles::CreateLambda([](void* InColumnData) { struct MegaMeshOutlinerSorter { MegaMeshOutlinerSorter(TMap<RowHandle, int32> OrderingMap) : Ordering(OrderingMap) {} bool operator()(const RowHandle& A, const RowHandle& B) const { return Ordering[A] < Ordering[B]; } TMap<RowHandle, int32> Ordering; }; if (FMegaMeshRowParentColumn* ParentColumn = static_cast<FMegaMeshRowParentColumn*>(InColumnData)) { ParentColumn->Children.Reset(ParentColumn->ChildrenSet.Num()); for (TTuple<RowHandle, int32> Handle : ParentColumn->ChildrenSet) { ParentColumn->Children.Emplace(Handle.Key); } ParentColumn->Children.Sort<MegaMeshOutlinerSorter>(MegaMeshOutlinerSorter(ParentColumn->ChildrenSet)); return TArrayView<RowHandle>(ParentColumn->Children); } return TArrayView<RowHandle>(); });
578 Объявляет — const FTedsOutlinerHierarchyData::FSetParentRowHandle RowHandleSetter = FTedsOutlinerHierarchyData::FSetParentRowHandle::CreateLambda([](void* InColumnData, RowHandle InRowHandle) { if (FMegaMeshRowParentColumn* ParentColumn = static_cast<FMegaMeshRowParentColumn*>(InColumnData)) { ParentColumn->Parent = InRowHandle; } });
587 Записывает в Params.HierarchyData значение MakeShared<FTedsOutlinerLegacyHierarchyInterface>(FTedsOutlinerHierarchyData(FMegaMeshRowParentColumn::StaticStruct(), RowHandleGetter, RowHandleSetter, ChildrenRowHandlesGetter))
589 Объявляет — const FLevelEditorModule* const LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
590 Если (LevelEditorModule)
592   Если (auto LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin())
594     Записывает в Params.SelectionSet значение LevelEditor->GetMutableElementSelectionSet()
598 Объявляет — TSharedRef<SSceneOutliner> TEDSOutlinerShared = CreateOutliner(InitOptions, Params);
600 Объявляет — DataStorage::RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, DataStorage::FMapKey(TEDSOutlinerShared->GetOutlinerIdentifier()));
602 Если (FTedsOutlinerSelectionChangeColumn* SelectionChangeColumn = Storage->GetColumn<FTedsOutlinerSelectionChangeColumn>(OutlinerRow))
604   Если (!SelectionChangeColumn->OnSelectionChanged)
606     Записывает в SelectionChangeColumn->OnSelectionChanged значение MakeShared<UE::Editor::Outliner::FOnTedsOutlinerSelectionChanged>()
608   Вызывает SelectionChangeColumn->OnSelectionChanged->AddLambda([this](ESelectInfo::Type SelectionType) { OnOutlinerSelectionChanged(SelectionType); })
614 Возвращает TEDSOutlinerShared
```

<a id="sym-265988"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 539 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280402(const void* InColumnData)
```

Лямбда AST · строки 539–545

```
538 Захват лямбды — []
540 Если (const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn*>(InColumnData))
542   Возвращает ParentColumn->Parent
544 Возвращает InvalidRowHandle
```

<a id="sym-265989"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 548 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502(void* InColumnData)
```

Лямбда AST · строки 548–576

```
547 Захват лямбды — []
549 Операция — struct MegaMeshOutlinerSorter { MegaMeshOutlinerSorter(TMap<RowHandle, int32> OrderingMap) : Ordering(OrderingMap) {} bool operator()(const RowHandle& A, const RowHandle& B) const { return Ordering[A] < Ordering[B]; } TMap<RowHandle, int32> Ordering; }
564 Если (FMegaMeshRowParentColumn* ParentColumn = static_cast<FMegaMeshRowParentColumn*>(InColumnData))
566   Вызывает ParentColumn->Children.Reset(ParentColumn->ChildrenSet.Num())
567   Перебор — for (TTuple<RowHandle, int32> Handle : ParentColumn->ChildrenSet)
569     Вызывает ParentColumn->Children.Emplace(Handle.Key)
571   Вызывает ParentColumn->Children.Sort<MegaMeshOutlinerSorter>(MegaMeshOutlinerSorter(ParentColumn->ChildrenSet))
572   Возвращает TArrayView<RowHandle>(ParentColumn->Children)
575 Возвращает TArrayView<RowHandle>()
```

<a id="sym-265990"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502::MegaMeshOutlinerSorter::MegaMeshOutlinerSorter

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 551 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502::MegaMeshOutlinerSorter::MegaMeshOutlinerSorter(TMap<RowHandle,int32> OrderingMap)
```

AST · строки 551–553

```
552 Инициализирует — : Ordering(OrderingMap)
553 Пустое тело функции.
```

<a id="sym-265991"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502::MegaMeshOutlinerSorter::operator ()

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 555 · function

```
bool UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280502::MegaMeshOutlinerSorter::operator ()(const RowHandle & A,const RowHandle & B) const
```

AST · строки 555–558

```
557 Возвращает Ordering[A] < Ordering[B]
```

<a id="sym-265992"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 580 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280602(void* InColumnData, RowHandle InRowHandle)
```

Лямбда AST · строки 580–585

```
578 Захват лямбды — []
581 Если (FMegaMeshRowParentColumn* ParentColumn = static_cast<FMegaMeshRowParentColumn*>(InColumnData))
583   Записывает в ParentColumn->Parent значение InRowHandle
```

<a id="sym-265993"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 609 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateOutlinerWidget::__anon10b2df280702(ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — [this]
610 Вызывает OnOutlinerSelectionChanged(SelectionType)
```

<a id="sym-265994"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 617 · function

```
TSharedRef<UE::Editor::DataStorage::STedsCompositeHierarchyViewer> UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget()
```

AST · строки 617–713

```
620 Объявляет — using namespace Editor;
622 Объявляет — using namespace DataStorage::Queries;
623 Объявляет — using namespace Editor::Outliner;
625 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
627 Объявляет — DataStorage::FQueryDescription OutlinerQueryDescription = Select() .Where(((TColumn<FIsMegaMeshModifierTag>() && TColumn<FMegaMeshNotHiddenInOutlinerTag>()) || TColumn<FIsMegaMeshDefinitionLayerTag>()) && TColumn<FIsMegaMeshActiveInOutlinerTag>()) .Compile();
632 Объявляет — TSharedRef<QueryStack::FQueryNode> ReferenceQueryNode = MakeShared<QueryStack::FQueryNode>(*Storage, OutlinerQueryDescription);
634 Объявляет — TSharedPtr<QueryStack::IRowNode> FinalNode = nullptr;
636 Если (ReferenceQueryNode->GetQuery() != InvalidQueryHandle)
638   Записывает в FinalNode значение MakeShared<QueryStack::FRowQueryResultsNode>(*Storage, ReferenceQueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
642 Иначе
644   Записывает в FinalNode значение MakeShared<QueryStack::FRowArrayNode>(FRowHandleArray())
646 Объявляет — UMegaMeshTedsFactory* Factory = Storage->FindFactory<UMegaMeshTedsFactory>();
647 Объявляет — TSharedPtr<FHierarchyViewerData> HierarchyData = MakeShared<FHierarchyViewerData>(*Storage, Factory->MegaMeshHierarchy);
648 Объявляет — IUiProvider::FPurposeID CellWidgetPurpose = IUiProvider::FPurposeInfo(TEXT("MegaMesh"), TEXT("Outliner"), NAME_None).GeneratePurposeID();
649 Объявляет — IUiProvider::FPurposeID HeaderWidgetPurpose = IUiProvider::FPurposeInfo(TEXT("MegaMesh"), TEXT("OutlinerHeader"), NAME_None).GeneratePurposeID();
650 Объявляет — TSharedPtr<FMetaData> GenericMetaData = MakeShared<FMetaData>();
651 Вызывает GenericMetaData->AddOrSetMutableData("bAllowSorting", false)
652 Вызывает GenericMetaData->AddOrSetMutableData("bColumnInitialSortIsAscending", false)
654 Объявляет — TSharedPtr<FColumnMetaData> TypeInfoColumnMetaData = MakeShared<FColumnMetaData>(FTypedElementClassTypeInfoColumn::StaticStruct(), FColumnMetaData::EFlags::None);
655 Вызывает TypeInfoColumnMetaData->AddOrSetMutableData("bColumnDisableSorting", true)
657 Объявляет — TSharedPtr<FFilterCategory> MeshPartitionFilterCategory = MakeShared<FFilterCategory>( LOCTEXT("MeshPartitionFilterCategory","Mesh Partition"), LOCTEXT("MeshPartitionFilterCategory_Tooltip","Filters related to the Mesh Partition") );
662 Объявляет — TArray<TSharedPtr<DataStorage::FTedsFilter>> Filters;
665 Объявляет — TConstQueryFunction<bool> FilterQuery = BuildConstQueryFunction<bool>([](TConstQueryContext<CurrentTableInfo> Context) { if (Context.CurrentTableHasColumns<FMegaMeshAffectsFilterBounds>()) { return true; } return false; });
675 Вызывает Filters.Add(MakeShared<DataStorage::FTedsFilter>( FName(TEXT("ActorBoundsFilter")), LOCTEXT("ActorBoundsFilter", "Filter By Actor Bounds"), LOCTEXT("ActorBoundsFilter_Tooltip", "Use the selected Actor's bonuds to filter only those modifiers affecting that region."), FName(), MeshPartitionFilterCategory, MoveTemp(FilterQuery) ))
686 Объявляет — TSharedPtr<STedsCompositeHierarchyViewer> ReferenceView = SNew(STedsCompositeHierarchyViewer, HierarchyData) .HierarchyViewerArgs(SHierarchyViewer::FArguments() .AllNodeProvider(FinalNode) .Columns({ FTypedElementLabelColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct(), FMegaMeshDrawBoundsColumn::StaticStruct(), FMegaMeshBuildUpToThisLayerColumn::StaticStruct(), FMegaMeshModifierTiming::StaticStruct(), FParentActorRefColumn::StaticStruct() }) .GenericMetaData(GenericMetaData) .ColumnMetaData({TypeInfoColumnMetaData}) .CellWidgetPurpose(CellWidgetPurpose) .HeaderWidgetPurpose(HeaderWidgetPurpose) .PrimaryColumn(FTypedElementLabelColumn::StaticStruct()) .OnSelectionChanged_Lambda([this](RowHandle Row, ESelectInfo::Type SelectInfo) { OnOutlinerSelectionChanged(SelectInfo); }) .EmptyRowsMessage(LOCTEXT("MegaMeshSettings_NoRows", "No modifiers found for this Mesh Partition instance."))) .Filters(Filters) ;
710 Вызывает ReferenceView->ExpandAll()
712 Возвращает ReferenceView.ToSharedRef()
```

<a id="sym-265995"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget::__anon10b2df280802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 667 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget::__anon10b2df280802(TConstQueryContext<CurrentTableInfo> Context)
```

Лямбда AST · строки 667–673

```
666 Захват лямбды — []
668 Если (Context.CurrentTableHasColumns<FMegaMeshAffectsFilterBounds>())
670   Возвращает true
672 Возвращает false
```

<a id="sym-265996"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget::__anon10b2df280902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 703 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::CreateHierarchyWidget::__anon10b2df280902(RowHandle Row, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — [this]
704 Вызывает OnOutlinerSelectionChanged(SelectInfo)
```

<a id="sym-265997"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::OnComboBoxSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 715 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::OnComboBoxSelectionChanged(TSharedPtr<FMegaMeshEntry> InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 715–741

```
717 Объявляет — using namespace Editor::DataStorage;
718 Если (ICoreProvider* DataStorage = GetDataStorage())
720   Если (ActiveMegaMesh && InNewSelection != ActiveMegaMesh)
722     Вызывает DataStorage->RemoveColumns<FIsMegaMeshActiveInOutlinerTag>(ActiveMegaMesh->MegaMeshRow)
725   Если (InNewSelection)
727     Записывает в ActiveMegaMesh значение InNewSelection
728     Вызывает DataStorage->AddColumns<FIsMegaMeshActiveInOutlinerTag>(ActiveMegaMesh->MegaMeshRow)
730     Если (ActiveMegaMesh->MegaMesh.IsValid())
732       Записывает в ActiveMegaMesh->Definition значение ActiveMegaMesh->MegaMesh.Pin()->GetMeshPartitionDefinition()
735     Завершает вызов без значения
739 Вызывает DefinitionPath->SetText(LOCTEXT("MegaMeshSettingsWidget_NoMegaMesh", "No Mesh Partition Selected"))
740 Вызывает ActiveMegaMesh.Reset()
```

<a id="sym-265998"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::GenerateMegaMeshEntry

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 743 · function

```
TSharedRef<SWidget> UE::MeshPartition::SMegaMeshSettingsWidget::GenerateMegaMeshEntry(TSharedPtr<FMegaMeshEntry> InItem)
```

AST · строки 743–755

```
745 Если (InItem)
747   Возвращает SNew(STextBlock) .Text(FText::FromString(InItem->MegaMeshLabel))
750 Иначе
752   Возвращает SNew(STextBlock) .Text(LOCTEXT("MegaMeshSettingsWidget_InvalidMegaMeshRef", "Invalid Mesh Partition Reference"))
```

<a id="sym-265999"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 757 · function

```
void UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList()
```

AST · строки 757–834

```
759 Объявляет — TArray<TSharedPtr<FMegaMeshEntry>> MegaMeshListTemp;
761 Объявляет — using namespace Editor::DataStorage;
762 Если (ICoreProvider* DataStorage = GetDataStorage())
764   Если (UMegaMeshTedsFactory* Factory = DataStorage->FindFactory<UMegaMeshTedsFactory>(); Factory)
766     Вызывает DataStorage->RunQuery(Factory->MegaMeshQuery, Queries::CreateDirectQueryCallbackBinding( [this, &MegaMeshListTemp](IDirectQueryContext& Context, const RowHandle Row, const FTypedElementUObjectColumn& ObjectRef) { TSharedPtr<FMegaMeshEntry> Entry = MakeShared<FMegaMeshEntry>(); Entry->MegaMesh = Cast<AMeshPartition>(ObjectRef.Object); Entry->MegaMeshRow = Row; if (Entry->MegaMesh.IsValid()) { Entry->MegaMeshLabel = Entry->MegaMesh.Pin()->GetName(); } MegaMeshListTemp.Add(Entry); }))
782 Вызывает MegaMeshListTemp.Sort([](const TSharedPtr<FMegaMeshEntry>& A, const TSharedPtr<FMegaMeshEntry>& B) { if (A.IsValid() && B.IsValid()) { return A->MegaMeshLabel.Compare(B->MegaMeshLabel) < 0; } else { return A.IsValid() ? true : false; } })
794 Если (!Algo::Compare(MegaMeshListTemp, MegaMeshList, [](const TSharedPtr<FMegaMeshEntry>& A, const TSharedPtr<FMegaMeshEntry>& B) { if (A.IsValid() && B.IsValid()) { return A->MegaMeshRow == B->MegaMeshRow; } else { return false; } }))
806   Объявляет — RowHandle LastSelectedMegaMeshRow = InvalidRowHandle;
807   Если (ActiveMegaMesh)
809     Записывает в LastSelectedMegaMeshRow значение ActiveMegaMesh->MegaMeshRow
812   Записывает в MegaMeshList значение MoveTemp(MegaMeshListTemp)
814   Если (MegaMeshSelector)
816     Вызывает MegaMeshSelector->RefreshOptions()
817     Вызывает ActiveMegaMesh.Reset()
818     Если (LastSelectedMegaMeshRow != InvalidRowHandle)
820       Объявляет — TSharedPtr<FMegaMeshEntry>* Entry = MegaMeshList.FindByPredicate([LastSelectedMegaMeshRow](const TSharedPtr<FMegaMeshEntry>& Entry) { return Entry->MegaMeshRow == LastSelectedMegaMeshRow; });
824       Если (Entry)
826         Записывает в ActiveMegaMesh значение *Entry
830     Вызывает MegaMeshSelector->SetSelectedItem(ActiveMegaMesh)
```

<a id="sym-266000"></a>

## UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditorUI/Private/UI/MeshPartitionSettingsWidget.cpp, строка 768 · function

```
UE::MeshPartition::SMegaMeshSettingsWidget::RebuildMegaMeshSelectionList::__anon10b2df280a02(IDirectQueryContext& Context, const RowHandle Row, const FTypedElementUObjectColumn& ObjectRef)
```

Лямбда AST · строки 768–778

```
767 Захват лямбды — [this, &MegaMeshListTemp]
769 Объявляет — TSharedPtr<FMegaMeshEntry> Entry = MakeShared<FMegaMeshEntry>();
770 Записывает в Entry->MegaMesh значение Cast<AMeshPartition>(ObjectRef.Object)
771 Записывает в Entry->MegaMeshRow значение Row
772 Если (Entry->MegaMesh.IsValid())
774   Записывает в Entry->MegaMeshLabel значение Entry->MegaMesh.Pin()->GetName()
776 Вызывает MegaMeshListTemp.Add(Entry)
```

