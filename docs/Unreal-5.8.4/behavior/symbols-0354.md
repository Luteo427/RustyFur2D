# Записи 353001–354000

[По модулям](README.md) · [Предыдущий том](symbols-0353.md) · [Следующий том](symbols-0355.md)

<a id="sym-353001"></a>

## FVirtualHeightfieldMeshIndexBuffer::GetIndexCount

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 57 · function

```
int32 FVirtualHeightfieldMeshIndexBuffer::GetIndexCount() const
```

AST · строки 57–57

```
57 Возвращает NumIndices
```

<a id="sym-353002"></a>

## FVirtualHeightfieldMeshVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 69 · prototype

```
FVirtualHeightfieldMeshVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FVirtualHeightfieldMeshVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-353003"></a>

## FVirtualHeightfieldMeshVertexFactory::FVirtualHeightfieldMeshVertexFactory

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 72 · prototype

```
FVirtualHeightfieldMeshVertexFactory::FVirtualHeightfieldMeshVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,const FVirtualHeightfieldMeshVertexFactoryParameters & InParams)
```

[Разбор связанной реализации](symbols-0353.md#sym-352992)

<a id="sym-353004"></a>

## FVirtualHeightfieldMeshVertexFactory::~FVirtualHeightfieldMeshVertexFactory

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 74 · prototype

```
FVirtualHeightfieldMeshVertexFactory::~FVirtualHeightfieldMeshVertexFactory()
```

[Разбор связанной реализации](symbols-0353.md#sym-352993)

<a id="sym-353005"></a>

## FVirtualHeightfieldMeshVertexFactory::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 76 · prototype

```
void FVirtualHeightfieldMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0353.md#sym-352994)

<a id="sym-353006"></a>

## FVirtualHeightfieldMeshVertexFactory::ReleaseRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 77 · prototype

```
void FVirtualHeightfieldMeshVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0353.md#sym-352995)

<a id="sym-353007"></a>

## FVirtualHeightfieldMeshVertexFactory::ShouldCompilePermutation

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 79 · prototype

```
bool FVirtualHeightfieldMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0353.md#sym-352996)

<a id="sym-353008"></a>

## FVirtualHeightfieldMeshVertexFactory::ModifyCompilationEnvironment

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 80 · prototype

```
void FVirtualHeightfieldMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0353.md#sym-352997)

<a id="sym-353009"></a>

## FVirtualHeightfieldMeshVertexFactory::ValidateCompiledResult

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 81 · prototype

```
void FVirtualHeightfieldMeshVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0353.md#sym-352998)

<a id="sym-353010"></a>

## FVirtualHeightfieldMeshVertexFactory::GetIndexBuffer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 83 · function

```
FIndexBuffer const * FVirtualHeightfieldMeshVertexFactory::GetIndexBuffer() const
```

AST · строки 83–83

```
83 Возвращает IndexBuffer
```

<a id="sym-353011"></a>

## VirtualHeightfieldMesh::DownsampleMinMaxAndCopy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxRender.h, строка 17 · prototype

```
void VirtualHeightfieldMesh::DownsampleMinMaxAndCopy(FRDGBuilder & GraphBuilder,FRDGTexture * SrcTexture,FIntPoint SrcSize,FRDGTextureUAV * DstTexture,FIntPoint DstCoord)
```

[Разбор связанной реализации](symbols-0353.md#sym-352849)

Комментарий исходника

```
Utility funtion to downsample a height texture and then pack and write the MinMax values to a texel in the destination texture.
SrcTexture is expected to by G16 and DstTexture is expected to be RGBA8 packed as 16 bit min and max split across the 8 bit channels.
```

<a id="sym-353012"></a>

## VirtualHeightfieldMesh::GenerateMinMaxTextureMips

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxRender.h, строка 20 · prototype

```
void VirtualHeightfieldMesh::GenerateMinMaxTextureMips(FRDGBuilder & GraphBuilder,FRDGTexture * Texture,FIntPoint SrcSize,int32 NumMips)
```

[Разбор связанной реализации](symbols-0353.md#sym-352850)

Комментарий исходника

```
Utility function to generate all additional mips from mip0 for a MinMax height texture already packed in RGBA8.
```

<a id="sym-353013"></a>

## UHeightfieldMinMaxTexture::BuildTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxTexture.h, строка 65 · prototype

```
UE_API void UHeightfieldMinMaxTexture::BuildTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

[Разбор связанной реализации](symbols-0353.md#sym-352853)

Комментарий исходника

```
Creates a new UTexture2D and stores it in the contained Texture.
```

<a id="sym-353014"></a>

## UHeightfieldMinMaxTexture::RebuildMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxTexture.h, строка 71 · prototype

```
UE_API void UHeightfieldMinMaxTexture::RebuildMinMaxTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

[Разбор связанной реализации](symbols-0353.md#sym-352854)

Комментарий исходника

```
Rebuild the contents of Texture using the passed in build description.
```

<a id="sym-353015"></a>

## UHeightfieldMinMaxTexture::RebuildLodBiasTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxTexture.h, строка 73 · prototype

```
UE_API void UHeightfieldMinMaxTexture::RebuildLodBiasTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

[Разбор связанной реализации](symbols-0353.md#sym-352855)

Комментарий исходника

```
Rebuild the contents of LodBiasTexture from the MinMaxTexture.
```

<a id="sym-353016"></a>

## UHeightfieldMinMaxTexture::RebuildCPUTextureData

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxTexture.h, строка 75 · prototype

```
UE_API void UHeightfieldMinMaxTexture::RebuildCPUTextureData()
```

[Разбор связанной реализации](symbols-0353.md#sym-352856)

Комментарий исходника

```
Rebuild the contents of TextureData for the specified number of CPU mip levels.
```

<a id="sym-353017"></a>

## UHeightfieldMinMaxTexture::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/HeightfieldMinMaxTexture.h, строка 78 · prototype

```
UE_API void UHeightfieldMinMaxTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352852)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-353018"></a>

## AVirtualHeightfieldMesh::NeedsLoadForServer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshActor.h, строка 26 · function

```
bool AVirtualHeightfieldMesh::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-353019"></a>

## UVirtualHeightfieldMeshComponent::GetHiddenInEditor

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 89 · function

```
bool UVirtualHeightfieldMeshComponent::GetHiddenInEditor() const
```

AST · строки 89–89

```
89 Возвращает bHiddenInEditor
```

<a id="sym-353020"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTextureVolume

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 92 · prototype

```
UE_API ARuntimeVirtualTextureVolume * UVirtualHeightfieldMeshComponent::GetVirtualTextureVolume() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352879)

Комментарий исходника

```
Get the associated runtime virtual texture volume. Can return nullptr if the volume is from an unloaded level.
```

<a id="sym-353021"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTextureTransform

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 94 · prototype

```
UE_API FTransform UVirtualHeightfieldMeshComponent::GetVirtualTextureTransform() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352881)

Комментарий исходника

```
Get the associated runtime virtual texture transform including any texel snap offset.
```

<a id="sym-353022"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 96 · prototype

```
UE_API URuntimeVirtualTexture * UVirtualHeightfieldMeshComponent::GetVirtualTexture() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352880)

Комментарий исходника

```
Get the associated runtime virtual texture.
```

<a id="sym-353023"></a>

## UVirtualHeightfieldMeshComponent::IsMinMaxTextureEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 99 · prototype

```
UE_API bool UVirtualHeightfieldMeshComponent::IsMinMaxTextureEnabled() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352890)

Комментарий исходника

```
Returns true if a MinMax height texture is relevant for this virtual texture type.
```

<a id="sym-353024"></a>

## UVirtualHeightfieldMeshComponent::GetMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 101 · function

```
UHeightfieldMinMaxTexture * UVirtualHeightfieldMeshComponent::GetMinMaxTexture() const
```

AST · строки 101–101

```
101 Возвращает MinMaxTexture
```

<a id="sym-353025"></a>

## UVirtualHeightfieldMeshComponent::GetNumMinMaxTextureBuildLevels

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 103 · function

```
int32 UVirtualHeightfieldMeshComponent::GetNumMinMaxTextureBuildLevels()
```

AST · строки 103–103

```
103 Возвращает NumMinMaxTextureBuildLevels
```

<a id="sym-353026"></a>

## UVirtualHeightfieldMeshComponent::SetMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 107 · function

```
void UVirtualHeightfieldMeshComponent::SetMinMaxTexture(UHeightfieldMinMaxTexture * InTexture)
```

Выполняет присваивание MinMaxTexture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в MinMaxTexture значение InTexture
```

<a id="sym-353027"></a>

## UVirtualHeightfieldMeshComponent::InitializeMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 109 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::InitializeMinMaxTexture(uint32 InSizeX,uint32 InSizeY,uint32 InNumMips,uint8 * InData)
```

[Разбор связанной реализации](symbols-0353.md#sym-352891)

Комментарий исходника

```
Initialize the MinMax height texture with the passed in size and data.
```

<a id="sym-353028"></a>

## UVirtualHeightfieldMeshComponent::GetMaterial

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 112 · function

```
UMaterialInterface * UVirtualHeightfieldMeshComponent::GetMaterial() const
```

AST · строки 112–112

```
112 Возвращает Material
```

<a id="sym-353029"></a>

## UVirtualHeightfieldMeshComponent::GetLod0ScreenSize

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 113 · function

```
float UVirtualHeightfieldMeshComponent::GetLod0ScreenSize() const
```

AST · строки 113–113

```
113 Возвращает Lod0ScreenSize
```

<a id="sym-353030"></a>

## UVirtualHeightfieldMeshComponent::GetLod0Distribution

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 114 · function

```
float UVirtualHeightfieldMeshComponent::GetLod0Distribution() const
```

AST · строки 114–114

```
114 Возвращает Lod0Distribution
```

<a id="sym-353031"></a>

## UVirtualHeightfieldMeshComponent::GetLodDistribution

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 115 · function

```
float UVirtualHeightfieldMeshComponent::GetLodDistribution() const
```

AST · строки 115–115

```
115 Возвращает LodDistribution
```

<a id="sym-353032"></a>

## UVirtualHeightfieldMeshComponent::GetLodBiasScale

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 116 · function

```
float UVirtualHeightfieldMeshComponent::GetLodBiasScale() const
```

AST · строки 116–116

```
116 Возвращает LodBiasScale
```

<a id="sym-353033"></a>

## UVirtualHeightfieldMeshComponent::GetNumForceLoadLods

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 117 · function

```
int32 UVirtualHeightfieldMeshComponent::GetNumForceLoadLods() const
```

AST · строки 117–117

```
117 Возвращает NumForceLoadLods
```

<a id="sym-353034"></a>

## UVirtualHeightfieldMeshComponent::GetNumOcclusionLods

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 118 · function

```
int32 UVirtualHeightfieldMeshComponent::GetNumOcclusionLods() const
```

AST · строки 118–118

```
118 Возвращает NumOcclusionLods
```

<a id="sym-353035"></a>

## UVirtualHeightfieldMeshComponent::GatherHideFlags

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 123 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::GatherHideFlags(bool & InOutHidePrimitivesInEditor,bool & InOutHidePrimitivesInGame) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352887)

Комментарий исходника

```
Function used by the VirtualTexture delegate to retrieve our HidePrimitives flags.
```

<a id="sym-353036"></a>

## UVirtualHeightfieldMeshComponent::OnVirtualTextureTransformUpdate

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 126 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::OnVirtualTextureTransformUpdate(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0353.md#sym-352888)

Комментарий исходника

```
Handles when the transform is updated on the associated VirtualTexture.
```

<a id="sym-353037"></a>

## UVirtualHeightfieldMeshComponent::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 130 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352889)

<a id="sym-353038"></a>

## UVirtualHeightfieldMeshComponent::OnRegister

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 135 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0353.md#sym-352876)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-353039"></a>

## UVirtualHeightfieldMeshComponent::OnUnregister

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 136 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0353.md#sym-352877)

<a id="sym-353040"></a>

## UVirtualHeightfieldMeshComponent::ApplyWorldOffset

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 137 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-0353.md#sym-352878)

<a id="sym-353041"></a>

## UVirtualHeightfieldMeshComponent::IsVisible

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 141 · prototype

```
UE_API bool UVirtualHeightfieldMeshComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352882)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-353042"></a>

## UVirtualHeightfieldMeshComponent::CalcBounds

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 142 · prototype

```
UE_API FBoxSphereBounds UVirtualHeightfieldMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352883)

<a id="sym-353043"></a>

## UVirtualHeightfieldMeshComponent::CreateSceneProxy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 146 · prototype

```
UE_API FPrimitiveSceneProxy * UVirtualHeightfieldMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0353.md#sym-352884)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-353044"></a>

## UVirtualHeightfieldMeshComponent::SupportsStaticLighting

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 147 · function

```
bool UVirtualHeightfieldMeshComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–147

```
147 Возвращает true
```

<a id="sym-353045"></a>

## UVirtualHeightfieldMeshComponent::SetMaterial

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 148 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0353.md#sym-352885)

<a id="sym-353046"></a>

## UVirtualHeightfieldMeshComponent::GetMaterial

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 149 · function

```
UMaterialInterface * UVirtualHeightfieldMeshComponent::GetMaterial(int32 Index) const
```

AST · строки 149–149

```
149 Возвращает Material
```

<a id="sym-353047"></a>

## UVirtualHeightfieldMeshComponent::GetUsedMaterials

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 150 · prototype

```
UE_API void UVirtualHeightfieldMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352886)

<a id="sym-353048"></a>

## UVirtualHeightfieldMeshComponent::SupportsWorldPositionOffsetVelocity

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshComponent.h, строка 151 · function

```
bool UVirtualHeightfieldMeshComponent::SupportsWorldPositionOffsetVelocity() const
```

AST · строки 151–151

```
151 Возвращает bWorldPositionOffsetVelocity
```

<a id="sym-353049"></a>

## FVirtualHeightfieldMeshModule::StartupModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshModule.h, строка 12 · prototype

```
void FVirtualHeightfieldMeshModule::StartupModule()
```

[Разбор связанной реализации](symbols-0353.md#sym-352897)

Комментарий исходника

```
~ Begin IModuleInterface Interface.
```

<a id="sym-353050"></a>

## FVirtualHeightfieldMeshModule::ShutdownModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Public/VirtualHeightfieldMeshModule.h, строка 13 · prototype

```
void FVirtualHeightfieldMeshModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0353.md#sym-352898)

<a id="sym-353051"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetSupportedClass

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.cpp, строка 9 · function

```
UClass * FAssetTypeActions_HeightfieldMinMaxTexture::GetSupportedClass() const
```

Возвращает результат UHeightfieldMinMaxTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UHeightfieldMinMaxTexture::StaticClass()
```

<a id="sym-353052"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetName

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.cpp, строка 14 · function

```
FText FAssetTypeActions_HeightfieldMinMaxTexture::GetName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_HeightfieldMinMaxTextureBuilder", "Heightfield MinMax Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("AssetTypeActions_HeightfieldMinMaxTextureBuilder", "Heightfield MinMax Texture")
```

<a id="sym-353053"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetTypeColor

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.cpp, строка 19 · function

```
FColor FAssetTypeActions_HeightfieldMinMaxTexture::GetTypeColor() const
```

Возвращает результат FColor с аргументами 128, 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(128, 128, 128)
```

<a id="sym-353054"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetCategories

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.cpp, строка 24 · function

```
uint32 FAssetTypeActions_HeightfieldMinMaxTexture::GetCategories()
```

AST · строки 24–27

```
26 Возвращает EAssetTypeCategories::Textures
```

<a id="sym-353055"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::FAssetTypeActions_HeightfieldMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.h, строка 13 · function

```
FAssetTypeActions_HeightfieldMinMaxTexture::FAssetTypeActions_HeightfieldMinMaxTexture()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-353056"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetSupportedClass

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.h, строка 17 · prototype

```
UClass * FAssetTypeActions_HeightfieldMinMaxTexture::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353051)

Комментарий исходника

```
~ Begin IAssetTypeActions Interface.
```

<a id="sym-353057"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetName

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.h, строка 18 · prototype

```
FText FAssetTypeActions_HeightfieldMinMaxTexture::GetName() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353052)

<a id="sym-353058"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetTypeColor

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.h, строка 19 · prototype

```
FColor FAssetTypeActions_HeightfieldMinMaxTexture::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353053)

<a id="sym-353059"></a>

## FAssetTypeActions_HeightfieldMinMaxTexture::GetCategories

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureAssetTypeActions.h, строка 20 · prototype

```
uint32 FAssetTypeActions_HeightfieldMinMaxTexture::GetCategories()
```

[Разбор связанной реализации](symbols-0354.md#sym-353054)

<a id="sym-353060"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::FMinMaxTileRenderResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 26 · function

```
__anon041e9c7d0111::FMinMaxTileRenderResources::FMinMaxTileRenderResources(int32 InTileSize,int32 InNumTilesX,int32 InNumTilesY,int32 InNumMips)
```

AST · строки 26–37

```
27 Инициализирует — : TileSize(InTileSize) , NumTilesX(InNumTilesX) , NumTilesY(InNumTilesY) , NumMips(InNumMips) , NumFinalTexels(0)
33 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
35   Обновляет NumFinalTexels операцией += с FMath::Max(NumTilesX >> MipLevel, 1) * FMath::Max(NumTilesY >> MipLevel, 1)
```

<a id="sym-353061"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 40 · function

```
void __anon041e9c7d0111::FMinMaxTileRenderResources::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 40–63

```
42 Объявляет — FPooledRenderTargetDesc TileRenderTargetDesc = FPooledRenderTargetDesc::Create2DDesc( FIntPoint(TileSize, TileSize), PF_G16, FClearValueBinding::None, TexCreate_None, TexCreate_ShaderResource, false);
44 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, TileRenderTargetDesc, TileRenderTarget, TEXT("TileTarget"))
46 Объявляет — FPooledRenderTargetDesc FinalRenderTargetDesc = FPooledRenderTargetDesc::Create2DDesc( FIntPoint(NumTilesX, NumTilesY), PF_R8G8B8A8, FClearValueBinding::None, TexCreate_None, TexCreate_UAV | TexCreate_ShaderResource | TexCreate_RenderTargetable, false, NumMips);
48 Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, FinalRenderTargetDesc, FinalRenderTarget, TEXT("FinalTarget"))
50 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
52   Объявляет — const int32 SizeX = FMath::Max(NumTilesX >> MipLevel, 1);
53   Объявляет — const int32 SizeY = FMath::Max(NumTilesY >> MipLevel, 1);
55   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FMinMaxTileRenderResources_StagingTextures"), SizeX, SizeY, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::CPUReadback);
59   Вызывает StagingTextures.Add(RHICmdList.CreateTexture(Desc))
62 Записывает в Fence значение RHICreateGPUFence(TEXT("Runtime Virtual Texture Build"))
```

<a id="sym-353062"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::ReleaseRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 65 · function

```
void __anon041e9c7d0111::FMinMaxTileRenderResources::ReleaseRHI()
```

AST · строки 65–76

```
67 Вызывает TileRenderTarget.SafeRelease()
68 Вызывает FinalRenderTarget.SafeRelease()
70 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
72   Вызывает StagingTextures[MipLevel].SafeRelease()
75 Вызывает Fence.SafeRelease()
```

<a id="sym-353063"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::GetNumFinalTexels

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 79 · function

```
int32 __anon041e9c7d0111::FMinMaxTileRenderResources::GetNumFinalTexels() const
```

AST · строки 79–79

```
79 Возвращает NumFinalTexels
```

<a id="sym-353064"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::GetTileRenderTarget

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 80 · function

```
TRefCountPtr<IPooledRenderTarget> __anon041e9c7d0111::FMinMaxTileRenderResources::GetTileRenderTarget() const
```

AST · строки 80–80

```
80 Возвращает TileRenderTarget
```

<a id="sym-353065"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::GetFinalRenderTarget

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 81 · function

```
TRefCountPtr<IPooledRenderTarget> __anon041e9c7d0111::FMinMaxTileRenderResources::GetFinalRenderTarget() const
```

AST · строки 81–81

```
81 Возвращает FinalRenderTarget
```

<a id="sym-353066"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::GetStagingTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 82 · function

```
FTextureRHIRef __anon041e9c7d0111::FMinMaxTileRenderResources::GetStagingTexture(int32 InMipLevel) const
```

Возвращает результат индексирования StagingTextures значением InMipLevel. Проверка допустимости индекса внутри оператора [] зависит от типа StagingTextures.

AST · строки 82–82

```
82 Возвращает StagingTextures[InMipLevel]
```

<a id="sym-353067"></a>

## __anon041e9c7d0111::FMinMaxTileRenderResources::GetFence

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 83 · function

```
FRHIGPUFence * __anon041e9c7d0111::FMinMaxTileRenderResources::GetFence() const
```

AST · строки 83–83

```
83 Возвращает Fence
```

<a id="sym-353068"></a>

## VirtualHeightfieldMesh::HasMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 101 · function

```
bool VirtualHeightfieldMesh::HasMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent)
```

AST · строки 101–114

```
103 Если (InComponent == nullptr || !InComponent->IsMinMaxTextureEnabled() || InComponent->GetMinMaxTexture() == nullptr)
105   Возвращает false
108 Если (InComponent->GetVirtualTextureVolume() == nullptr || InComponent->GetVirtualTextureVolume()->VirtualTextureComponent == nullptr)
110   Возвращает false
113 Возвращает true
```

<a id="sym-353069"></a>

## VirtualHeightfieldMesh::BuildMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 116 · function

```
bool VirtualHeightfieldMesh::BuildMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent)
```

AST · строки 116–300

```
118 Если (!HasMinMaxHeightTexture(InComponent))
120   Возвращает true
123 Объявляет — ARuntimeVirtualTextureVolume* VirtualTextureVolume = InComponent->GetVirtualTextureVolume();
124 Объявляет — URuntimeVirtualTextureComponent* VirtualTextureComponent = VirtualTextureVolume != nullptr ? ToRawPtr(VirtualTextureVolume->VirtualTextureComponent) : nullptr;
126 Если (VirtualTextureComponent == nullptr)
128   Возвращает false
131 Объявляет — FSceneInterface* Scene = VirtualTextureComponent->GetScene();
132 Объявляет — const FTransform Transform = VirtualTextureComponent->GetComponentTransform();
133 Объявляет — const FBox Bounds = VirtualTextureComponent->Bounds.GetBox();
135 Объявляет — URuntimeVirtualTexture* VirtualTexture = InComponent->GetVirtualTexture();
136 Объявляет — const int32 RuntimeVirtualTextureId = VirtualTexture->GetUniqueID();
138 Объявляет — FVTProducerDescription VTDesc;
139 Вызывает VirtualTexture->GetProducerDescription(VTDesc, URuntimeVirtualTexture::FInitSettings(), Transform)
141 Объявляет — const int32 TileSize = VTDesc.TileSize;
142 Объявляет — const int32 MaxLevel = VTDesc.MaxLevel;
145 Объявляет — const int32 NumBuildLevels = InComponent->GetNumMinMaxTextureBuildLevels();
146 Объявляет — const int32 IncLevels = NumBuildLevels == 0 ? 0 : FMath::Max(NumBuildLevels - MaxLevel - 1, 0);
147 Объявляет — const int32 DecLevels = NumBuildLevels == 0 ? 0 : FMath::Max(MaxLevel - NumBuildLevels + 1, 0);
148 Объявляет — const int32 NumTilesX = ((VTDesc.WidthInBlocks * VTDesc.BlockWidthInTiles) << IncLevels) >> DecLevels;
149 Объявляет — const int32 NumTilesY = ((VTDesc.WidthInBlocks * VTDesc.BlockWidthInTiles) << IncLevels) >> DecLevels;
150 Объявляет — const int32 NumMips = (int32)FMath::CeilLogTwo(FMath::Max(NumTilesX, NumTilesY)) + 1;
153 Объявляет — FMinMaxTileRenderResources RenderTileResources(TileSize, NumTilesX, NumTilesY, NumMips);
154 Вызывает BeginInitResource(&RenderTileResources)
157 Объявляет — const float TaskWorkRender = NumTilesX * NumTilesY;
158 Объявляет — const float TaskWorkDownsample = 2;
159 Объявляет — const float TaskWorkBuildBulkData = 2;
160 Объявляет — FScopedSlowTask Task(TaskWorkRender + TaskWorkDownsample + TaskWorkBuildBulkData, FText::AsCultureInvariant(InComponent->GetMinMaxTexture()->GetName()));
161 Вызывает Task.MakeDialog(true)
164 Объявляет — TArray64<uint8> FinalPixels;
165 Вызывает FinalPixels.SetNumUninitialized(RenderTileResources.GetNumFinalTexels() * 4)
168 Цикл — for (int32 TileY = 0; TileY < NumTilesY && !Task.ShouldCancel(); TileY++)
170   Цикл — for (int32 TileX = 0; TileX < NumTilesX; TileX++)
173     Вызывает Task.EnterProgressFrame()
175     Объявляет — const FBox2D UVRange = FBox2D( FVector2D((float)TileX / (float)NumTilesX, (float)TileY / (float)NumTilesY), FVector2D((float)(TileX + 1) / (float)NumTilesX, (float)(TileY + 1) / (float)NumTilesY));
181     Объявляет — const FVector StreamingWorldPos = Transform.TransformPosition(FVector(UVRange.GetCenter(), 0.5f));
182     Вызывает IStreamingManager::Get().Tick(0.f)
183     Вызывает IStreamingManager::Get().AddViewLocation(StreamingWorldPos)
184     Вызывает IStreamingManager::Get().StreamAllResources(0)
186     Вызывает ENQUEUE_RENDER_COMMAND(MinMaxTextureTileCommand)([ Scene, RuntimeVirtualTextureId, &RenderTileResources, Transform, Bounds, UVRange, TileX, TileY, TileSize, MaxLevel, MipLevel = 0](FRHICommandListImmediate& RHICmdList) { // Rendering one page at a time, but could batch here? FRDGBuilder GraphBuilder(RHICmdList); FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene)); RuntimeVirtualTexture::FRenderPageBatchDesc Desc; Desc.SceneRenderer = RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer(); Desc.RuntimeVirtualTextureId = RuntimeVirtualTextureId; Desc.UVToWorld = Transform; Desc.WorldBounds = Bounds; Desc.MaterialType = ERuntimeVirtualTextureMaterialType::WorldHeight; Desc.MaxLevel = MaxLevel; Desc.bClearTextures = true; Desc.bIsThumbnails = false; Desc.FixedColor = FLinearColor::Transparent; Desc.NumPageDescs = 1; Desc.Targets[0].PooledRenderTarget = RenderTileResources.GetTileRenderTarget(); Desc.Targets[1].PooledRenderTarget = nullptr; Desc.Targets[2].PooledRenderTarget = nullptr; Desc.PageDescs[0].DestRect[0] = FIntRect(0, 0, TileSize, TileSize); Desc.PageDescs[0].DestRect[1] = FIntRect(); Desc.PageDescs[0].DestRect[2] = FIntRect(); Desc.PageDescs[0].UVRange = UVRange; Desc.PageDescs[0].vLevel = MipLevel; RenderPages(GraphBuilder, Desc); // Downsample page to texel in output FRDGTextureRef SrcTexture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetTileRenderTarget()); FRDGTextureRef DstTexture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetFinalRenderTarget()); FRDGTextureUAVRef DstTextureUAV = GraphBuilder.CreateUAV(DstTexture); DownsampleMinMaxAndCopy(GraphBuilder, SrcTexture, FIntPoint(TileSize, TileSize), DstTextureUAV, FIntPoint(TileX, TileY)); GraphBuilder.Execute(); })
232 Если (!Task.ShouldCancel())
234   Вызывает Task.EnterProgressFrame(TaskWorkDownsample)
236   Вызывает ENQUEUE_RENDER_COMMAND(MinMaxTextureTileCommand)([&RenderTileResources, &FinalPixels, NumTilesX, NumTilesY, NumMips](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); FRDGTextureRef Texture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetFinalRenderTarget()); GraphBuilder.SetTextureAccessFinal(Texture, ERHIAccess::CopySrc); GenerateMinMaxTextureMips(GraphBuilder, Texture, FIntPoint(NumTilesX, NumTilesY), NumMips); GraphBuilder.Execute(); for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++) { FRHICopyTextureInfo CopyInfo; CopyInfo.Size = FIntVector(RenderTileResources.GetStagingTexture(MipLevel)->GetSizeXYZ()); CopyInfo.SourceMipIndex = MipLevel; CopyInfo.DestMipIndex = 0; RHICmdList.Transition(FRHITransitionInfo(RenderTileResources.GetStagingTexture(MipLevel), ERHIAccess::Unknown, ERHIAccess::CopyDest)); RHICmdList.CopyTexture(RenderTileResources.GetFinalRenderTarget()->GetRHI(), RenderTileResources.GetStagingTexture(MipLevel), CopyInfo); } RHICmdList.WriteGPUFence(RenderTileResources.GetFence()); uint8* WritePtr = FinalPixels.GetData(); for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++) { void* TilePixels = nullptr; int32 OutWidth, OutHeight; RHICmdList.MapStagingSurface(RenderTileResources.GetStagingTexture(MipLevel), RenderTileResources.GetFence(), TilePixels, OutWidth, OutHeight); check(TilePixels != nullptr); int32 Width = RenderTileResources.GetStagingTexture(MipLevel)->GetSizeXY().Y; uint8* ReadPtr = (uint8*)TilePixels; for (int32 Y = 0; Y < OutHeight; ++Y) { FMemory::Memcpy(WritePtr, ReadPtr, Width * 4); WritePtr += Width * 4; ReadPtr += OutWidth * 4; } RHICmdList.UnmapStagingSurface(RenderTileResources.GetStagingTexture(MipLevel)); } check(WritePtr - FinalPixels.GetData() == FinalPixels.Num()); })
283   Вызывает FlushRenderingCommands()
286 Вызывает BeginReleaseResource(&RenderTileResources)
287 Вызывает FlushRenderingCommands()
289 Если (Task.ShouldCancel())
291   Возвращает false
295 Вызывает Task.EnterProgressFrame(TaskWorkBuildBulkData)
297 Вызывает InComponent->InitializeMinMaxTexture(NumTilesX, NumTilesY, NumMips, FinalPixels.GetData())
299 Возвращает true
```

<a id="sym-353070"></a>

## VirtualHeightfieldMesh::BuildMinMaxHeightTexture::__anon041e9c7d0202

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 192 · function

```
VirtualHeightfieldMesh::BuildMinMaxHeightTexture::__anon041e9c7d0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 192–227

```
186 Захват лямбды — [ Scene, RuntimeVirtualTextureId, &RenderTileResources, Transform, Bounds, UVRange, TileX, TileY, TileSize, MaxLevel, MipLevel = 0]
194 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
195 Объявляет — FScenePrimitiveRenderingContextScopeHelper RenderingScope(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, *Scene));
197 Объявляет — RuntimeVirtualTexture::FRenderPageBatchDesc Desc;
198 Записывает в Desc.SceneRenderer значение RenderingScope.ScenePrimitiveRenderingContext->GetSceneRenderer()
199 Записывает в Desc.RuntimeVirtualTextureId значение RuntimeVirtualTextureId
200 Записывает в Desc.UVToWorld значение Transform
201 Записывает в Desc.WorldBounds значение Bounds
202 Записывает в Desc.MaterialType значение ERuntimeVirtualTextureMaterialType::WorldHeight
203 Записывает в Desc.MaxLevel значение MaxLevel
204 Записывает в Desc.bClearTextures значение true
205 Записывает в Desc.bIsThumbnails значение false
206 Записывает в Desc.FixedColor значение FLinearColor::Transparent
207 Записывает в Desc.NumPageDescs значение 1
208 Записывает в Desc.Targets[0].PooledRenderTarget значение RenderTileResources.GetTileRenderTarget()
209 Записывает в Desc.Targets[1].PooledRenderTarget значение nullptr
210 Записывает в Desc.Targets[2].PooledRenderTarget значение nullptr
211 Записывает в Desc.PageDescs[0].DestRect[0] значение FIntRect(0, 0, TileSize, TileSize)
212 Записывает в Desc.PageDescs[0].DestRect[1] значение FIntRect()
213 Записывает в Desc.PageDescs[0].DestRect[2] значение FIntRect()
214 Записывает в Desc.PageDescs[0].UVRange значение UVRange
215 Записывает в Desc.PageDescs[0].vLevel значение MipLevel
217 Вызывает RenderPages(GraphBuilder, Desc)
220 Объявляет — FRDGTextureRef SrcTexture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetTileRenderTarget());
221 Объявляет — FRDGTextureRef DstTexture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetFinalRenderTarget());
222 Объявляет — FRDGTextureUAVRef DstTextureUAV = GraphBuilder.CreateUAV(DstTexture);
224 Вызывает DownsampleMinMaxAndCopy(GraphBuilder, SrcTexture, FIntPoint(TileSize, TileSize), DstTextureUAV, FIntPoint(TileX, TileY))
226 Вызывает GraphBuilder.Execute()
```

<a id="sym-353071"></a>

## VirtualHeightfieldMesh::BuildMinMaxHeightTexture::__anon041e9c7d0302

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.cpp, строка 237 · function

```
VirtualHeightfieldMesh::BuildMinMaxHeightTexture::__anon041e9c7d0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 237–281

```
236 Захват лямбды — [&RenderTileResources, &FinalPixels, NumTilesX, NumTilesY, NumMips]
238 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
240 Объявляет — FRDGTextureRef Texture = GraphBuilder.RegisterExternalTexture(RenderTileResources.GetFinalRenderTarget());
241 Вызывает GraphBuilder.SetTextureAccessFinal(Texture, ERHIAccess::CopySrc)
243 Вызывает GenerateMinMaxTextureMips(GraphBuilder, Texture, FIntPoint(NumTilesX, NumTilesY), NumMips)
245 Вызывает GraphBuilder.Execute()
247 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
249   Объявляет — FRHICopyTextureInfo CopyInfo;
250   Записывает в CopyInfo.Size значение FIntVector(RenderTileResources.GetStagingTexture(MipLevel)->GetSizeXYZ())
251   Записывает в CopyInfo.SourceMipIndex значение MipLevel
252   Записывает в CopyInfo.DestMipIndex значение 0
254   Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTileResources.GetStagingTexture(MipLevel), ERHIAccess::Unknown, ERHIAccess::CopyDest))
255   Вызывает RHICmdList.CopyTexture(RenderTileResources.GetFinalRenderTarget()->GetRHI(), RenderTileResources.GetStagingTexture(MipLevel), CopyInfo)
258 Вызывает RHICmdList.WriteGPUFence(RenderTileResources.GetFence())
260 Объявляет — uint8* WritePtr = FinalPixels.GetData();
261 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; MipLevel++)
263   Объявляет — void* TilePixels = nullptr;
264   Объявляет — int32 OutWidth, OutHeight;
265   Вызывает RHICmdList.MapStagingSurface(RenderTileResources.GetStagingTexture(MipLevel), RenderTileResources.GetFence(), TilePixels, OutWidth, OutHeight)
266   Вызывает check(TilePixels != nullptr)
268   Объявляет — int32 Width = RenderTileResources.GetStagingTexture(MipLevel)->GetSizeXY().Y;
269   Объявляет — uint8* ReadPtr = (uint8*)TilePixels;
270   Цикл — for (int32 Y = 0; Y < OutHeight; ++Y)
272     Вызывает FMemory::Memcpy(WritePtr, ReadPtr, Width * 4)
273     Обновляет WritePtr операцией += с Width * 4
274     Обновляет ReadPtr операцией += с OutWidth * 4
277   Вызывает RHICmdList.UnmapStagingSurface(RenderTileResources.GetStagingTexture(MipLevel))
280 Вызывает check(WritePtr - FinalPixels.GetData() == FinalPixels.Num())
```

<a id="sym-353072"></a>

## VirtualHeightfieldMesh::HasMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.h, строка 11 · prototype

```
bool VirtualHeightfieldMesh::HasMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0354.md#sym-353068)

Комментарий исходника

```
Returns true if the component has a MinMax height texture.
```

<a id="sym-353073"></a>

## VirtualHeightfieldMesh::BuildMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureBuild.h, строка 14 · prototype

```
bool VirtualHeightfieldMesh::BuildMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0354.md#sym-353069)

Комментарий исходника

```
Build the MinMax height texture.
```

<a id="sym-353074"></a>

## UHeightfieldMinMaxTextureFactory::UHeightfieldMinMaxTextureFactory

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureFactory.cpp, строка 9 · function

```
UHeightfieldMinMaxTextureFactory::UHeightfieldMinMaxTextureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UHeightfieldMinMaxTexture::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение false
16 Записывает в bEditorImport значение false
```

<a id="sym-353075"></a>

## UHeightfieldMinMaxTextureFactory::FactoryCreateNew

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureFactory.cpp, строка 19 · function

```
UObject * UHeightfieldMinMaxTextureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–22

```
21 Возвращает NewObject<UHeightfieldMinMaxTexture>(InParent, Class, Name, Flags)
```

<a id="sym-353076"></a>

## UHeightfieldMinMaxTextureFactory::ShouldShowInNewMenu

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureFactory.h, строка 15 · function

```
bool UHeightfieldMinMaxTextureFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–15

```
15 Возвращает false
```

<a id="sym-353077"></a>

## UHeightfieldMinMaxTextureFactory::FactoryCreateNew

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureFactory.h, строка 16 · prototype

```
UObject * UHeightfieldMinMaxTextureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0354.md#sym-353075)

<a id="sym-353078"></a>

## UHeightfieldMinMaxTextureThumbnailRenderer::UHeightfieldMinMaxTextureThumbnailRenderer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureThumbnailRenderer.cpp, строка 10 · function

```
UHeightfieldMinMaxTextureThumbnailRenderer::UHeightfieldMinMaxTextureThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-353079"></a>

## UHeightfieldMinMaxTextureThumbnailRenderer::CanVisualizeAsset

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureThumbnailRenderer.cpp, строка 15 · function

```
bool UHeightfieldMinMaxTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 15–25

```
17 Если (UHeightfieldMinMaxTexture* MinMaxTextureBuilder = Cast<UHeightfieldMinMaxTexture>(Object))
19   Если (UTexture2D* Texture = MinMaxTextureBuilder->Texture.Get())
21     Возвращает UTextureThumbnailRenderer::CanVisualizeAsset(Texture)
24 Возвращает false
```

<a id="sym-353080"></a>

## UHeightfieldMinMaxTextureThumbnailRenderer::Draw

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureThumbnailRenderer.cpp, строка 27 · function

```
void UHeightfieldMinMaxTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 27–36

```
29 Если (UHeightfieldMinMaxTexture* MinMaxTextureBuilder = Cast<UHeightfieldMinMaxTexture>(Object))
31   Если (UTexture2D* Texture = MinMaxTextureBuilder->Texture)
33     Вызывает UTextureThumbnailRenderer::Draw(Texture, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-353081"></a>

## UHeightfieldMinMaxTextureThumbnailRenderer::CanVisualizeAsset

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureThumbnailRenderer.h, строка 14 · prototype

```
bool UHeightfieldMinMaxTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0354.md#sym-353079)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-353082"></a>

## UHeightfieldMinMaxTextureThumbnailRenderer::Draw

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/HeightfieldMinMaxTextureThumbnailRenderer.h, строка 15 · prototype

```
void UHeightfieldMinMaxTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0354.md#sym-353080)

<a id="sym-353083"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::FVirtualHeightfieldMeshComponentDetailsCustomization

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 26 · function

```
FVirtualHeightfieldMeshComponentDetailsCustomization::FVirtualHeightfieldMeshComponentDetailsCustomization()
```

AST · строки 26–29

```
27 Инициализирует — : AssetThumbnail(MakeShared<FAssetThumbnail>(nullptr, 64, 64, UThumbnailManager::Get().GetSharedThumbnailPool()))
28 Пустое тело функции.
```

<a id="sym-353084"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::MakeInstance

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FVirtualHeightfieldMeshComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVirtualHeightfieldMeshComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable(new FVirtualHeightfieldMeshComponentDetailsCustomization)
```

<a id="sym-353085"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::CustomizeDetails

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 36 · function

```
void FVirtualHeightfieldMeshComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 36–115

```
39 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
40 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
41 Если (ObjectsBeingCustomized.Num() > 1)
43   Завершает вызов без значения
45 Записывает в VirtualHeightfieldMeshComponent значение Cast<UVirtualHeightfieldMeshComponent>(ObjectsBeingCustomized[0].Get())
46 Если (VirtualHeightfieldMeshComponent == nullptr)
48   Завершает вызов без значения
52 Объявляет — TSharedRef<IPropertyHandle> VirtualTextureThumbnailPropertyHandle = DetailBuilder.GetProperty(TEXT("VirtualTextureThumbnail"));
53 Операция — DetailBuilder.EditDefaultProperty(VirtualTextureThumbnailPropertyHandle)->CustomWidget() .ValueContent() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride(64) .HeightOverride(64) [ AssetThumbnail->MakeThumbnailWidget(FAssetThumbnailConfig()) ] ] ]
70 Вызывает RefreshThumbnail()
71 Вызывает DetailBuilder.GetProperty(FName(TEXT("VirtualTexture")))->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FVirtualHeightfieldMeshComponentDetailsCustomization::RefreshThumbnail))
74 Объявляет — TSharedRef<IPropertyHandle> CopyBoundsPropertyHandle = DetailBuilder.GetProperty(TEXT("bCopyBoundsButton"));
75 Операция — DetailBuilder.EditDefaultProperty(CopyBoundsPropertyHandle)->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_CopyBounds", "Copy Bounds")) .ToolTipText(LOCTEXT("Button_CopyBounds_Tooltip", "Copy the full bounds from the Virtual Texture volume.")) ] .ValueContent() .MaxDesiredWidth(125.f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2) .Text(LOCTEXT("Button_CopyBounds", "Copy Bounds")) .OnClicked(this, &FVirtualHeightfieldMeshComponentDetailsCustomization::SetBounds) ]
95 Объявляет — TSharedRef<IPropertyHandle> BuildMinMaxTexturePropertyHandle = DetailBuilder.GetProperty(TEXT("bBuildMinMaxTextureButton"));
96 Операция — DetailBuilder.EditDefaultProperty(BuildMinMaxTexturePropertyHandle)->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_BuildMinMaxTexture", "Build MinMax Texture")) .ToolTipText(LOCTEXT("Button_BuildMinMaxTexture_Tooltip", "Build the MinMax height texture")) ] .ValueContent() .MaxDesiredWidth(125.f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2) .Text(LOCTEXT("Button_Build", "Build")) .OnClicked(this, &FVirtualHeightfieldMeshComponentDetailsCustomization::BuildMinMaxTexture) .IsEnabled(this, &FVirtualHeightfieldMeshComponentDetailsCustomization::IsMinMaxTextureEnabled) ]
```

<a id="sym-353086"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::RefreshThumbnail

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 117 · function

```
void FVirtualHeightfieldMeshComponentDetailsCustomization::RefreshThumbnail()
```

AST · строки 117–120

```
119 Вызывает AssetThumbnail->SetAsset(VirtualHeightfieldMeshComponent->GetVirtualTexture())
```

<a id="sym-353087"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::SetBounds

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 122 · function

```
FReply FVirtualHeightfieldMeshComponentDetailsCustomization::SetBounds()
```

AST · строки 122–140

```
124 Объявляет — ARuntimeVirtualTextureVolume* VirtualTextureVolume = VirtualHeightfieldMeshComponent->GetVirtualTextureVolume();
125 Если (VirtualTextureVolume != nullptr)
127   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_SetBounds", "Set VirtualHeightfieldMeshComponent Bounds"));
129   Объявляет — AActor* Owner = VirtualHeightfieldMeshComponent->GetOwner();
130   Вызывает Owner->Modify()
131   Вызывает Owner->SetActorTransform(VirtualTextureVolume->GetTransform())
132   Вызывает Owner->PostEditMove(true)
135   Вызывает GEditor->NoteSelectionChange(false)
137   Возвращает FReply::Handled()
139 Возвращает FReply::Unhandled()
```

<a id="sym-353088"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::IsMinMaxTextureEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 142 · function

```
bool FVirtualHeightfieldMeshComponentDetailsCustomization::IsMinMaxTextureEnabled() const
```

Возвращает результат VirtualHeightfieldMeshComponent->IsMinMaxTextureEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает VirtualHeightfieldMeshComponent->IsMinMaxTextureEnabled()
```

<a id="sym-353089"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::BuildMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.cpp, строка 147 · function

```
FReply FVirtualHeightfieldMeshComponentDetailsCustomization::BuildMinMaxTexture()
```

AST · строки 147–182

```
150 Объявляет — UHeightfieldMinMaxTexture* CreatedTexture = nullptr;
151 Если (VirtualHeightfieldMeshComponent->GetMinMaxTexture() == nullptr)
153   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
155   Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(VirtualHeightfieldMeshComponent->GetVirtualTexture()->GetPathName());
156   Объявляет — const FString DefaultName = FPackageName::GetShortName(VirtualHeightfieldMeshComponent->GetVirtualTexture()->GetName() + TEXT("_MinMax"));
158   Объявляет — UFactory* Factory = NewObject<UHeightfieldMinMaxTextureFactory>();
159   Объявляет — UObject* Object = AssetToolsModule.Get().CreateAssetWithDialog(DefaultName, DefaultPath, UHeightfieldMinMaxTexture::StaticClass(), Factory);
160   Записывает в CreatedTexture значение Cast<UHeightfieldMinMaxTexture>(Object)
164 Объявляет — bool bOK = false;
165 Если (VirtualHeightfieldMeshComponent->GetMinMaxTexture() != nullptr || CreatedTexture != nullptr)
167   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_BuildMinMaxTexture", "Build MinMax Texture"));
169   Если (CreatedTexture != nullptr)
171     Вызывает VirtualHeightfieldMeshComponent->Modify()
172     Вызывает VirtualHeightfieldMeshComponent->SetMinMaxTexture(CreatedTexture)
175   Если (VirtualHeightfieldMesh::BuildMinMaxHeightTexture(VirtualHeightfieldMeshComponent))
177     Записывает в bOK значение true
181 Возвращает bOK ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-353090"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::MakeInstance

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FVirtualHeightfieldMeshComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0354.md#sym-353084)

<a id="sym-353091"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::FVirtualHeightfieldMeshComponentDetailsCustomization

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 16 · prototype

```
FVirtualHeightfieldMeshComponentDetailsCustomization::FVirtualHeightfieldMeshComponentDetailsCustomization()
```

[Разбор связанной реализации](symbols-0354.md#sym-353083)

<a id="sym-353092"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::RefreshThumbnail

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 19 · prototype

```
void FVirtualHeightfieldMeshComponentDetailsCustomization::RefreshThumbnail()
```

[Разбор связанной реализации](symbols-0354.md#sym-353086)

Комментарий исходника

```
Callback for updating virtual texture thumbnail.
```

<a id="sym-353093"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::SetBounds

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 22 · prototype

```
FReply FVirtualHeightfieldMeshComponentDetailsCustomization::SetBounds()
```

[Разбор связанной реализации](symbols-0354.md#sym-353087)

Комментарий исходника

```
Callback for Set Bounds button
```

<a id="sym-353094"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::IsMinMaxTextureEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 25 · prototype

```
bool FVirtualHeightfieldMeshComponentDetailsCustomization::IsMinMaxTextureEnabled() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353088)

Комментарий исходника

```
Returns true if MinMax texture build button is enabled
```

<a id="sym-353095"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::BuildMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 27 · prototype

```
FReply FVirtualHeightfieldMeshComponentDetailsCustomization::BuildMinMaxTexture()
```

[Разбор связанной реализации](symbols-0354.md#sym-353089)

Комментарий исходника

```
Callback for Build MinMax Texture button
```

<a id="sym-353096"></a>

## FVirtualHeightfieldMeshComponentDetailsCustomization::CustomizeDetails

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshDetailsCustomization.h, строка 30 · prototype

```
void FVirtualHeightfieldMeshComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0354.md#sym-353085)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-353097"></a>

## FVirtualHeightfieldMeshEditorModule::StartupModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 17 · prototype

```
void FVirtualHeightfieldMeshEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353102)

Комментарий исходника

```
~ Begin IModuleInterface Interface.
```

<a id="sym-353098"></a>

## FVirtualHeightfieldMeshEditorModule::ShutdownModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 18 · prototype

```
void FVirtualHeightfieldMeshEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353103)

<a id="sym-353099"></a>

## FVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 22 · prototype

```
bool FVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353104)

Комментарий исходника

```
~ Begin IVirtualHeightfieldMeshEditorModule Interface.
```

<a id="sym-353100"></a>

## FVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 23 · prototype

```
bool FVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353105)

<a id="sym-353101"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FVirtualHeightfieldMeshEditorModule,VirtualHeightfieldMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-353102"></a>

## FVirtualHeightfieldMeshEditorModule::StartupModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 29 · function

```
void FVirtualHeightfieldMeshEditorModule::StartupModule()
```

AST · строки 29–38

```
31 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
32 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(new FAssetTypeActions_HeightfieldMinMaxTexture))
34 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Вызывает PropertyModule.RegisterCustomClassLayout("VirtualHeightfieldMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FVirtualHeightfieldMeshComponentDetailsCustomization::MakeInstance))
37 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UHeightfieldMinMaxTexture::StaticClass(), UHeightfieldMinMaxTextureThumbnailRenderer::StaticClass())
```

<a id="sym-353103"></a>

## FVirtualHeightfieldMeshEditorModule::ShutdownModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 40 · function

```
void FVirtualHeightfieldMeshEditorModule::ShutdownModule()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-353104"></a>

## FVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 44 · function

```
bool FVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent) const
```

Возвращает результат VirtualHeightfieldMesh::HasMinMaxHeightTexture с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает VirtualHeightfieldMesh::HasMinMaxHeightTexture(InComponent)
```

<a id="sym-353105"></a>

## FVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/VirtualHeightfieldMeshEditorModule.cpp, строка 49 · function

```
bool FVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture(UVirtualHeightfieldMeshComponent * InComponent) const
```

Возвращает результат VirtualHeightfieldMesh::BuildMinMaxHeightTexture с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает VirtualHeightfieldMesh::BuildMinMaxHeightTexture(InComponent)
```

<a id="sym-353106"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionVirtualHeightfieldMeshBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-353107"></a>

## UWorldPartitionVirtualHeightfieldMeshBuilder::UWorldPartitionVirtualHeightfieldMeshBuilder

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.cpp, строка 17 · function

```
UWorldPartitionVirtualHeightfieldMeshBuilder::UWorldPartitionVirtualHeightfieldMeshBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-353108"></a>

## UWorldPartitionVirtualHeightfieldMeshBuilder::RunInternal

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.cpp, строка 22 · function

```
bool UWorldPartitionVirtualHeightfieldMeshBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 22–71

```
26 Объявляет — TSet<UObject*> ModifiedObjects;
27 Цикл — for (TObjectIterator<UVirtualHeightfieldMeshComponent> It(RF_ClassDefaultObject, false, EInternalObjectFlags::Garbage); It; ++It)
29   Если (It->GetWorld() == World)
31     Если (VirtualHeightfieldMesh::HasMinMaxHeightTexture(*It) && VirtualHeightfieldMesh::BuildMinMaxHeightTexture(*It))
33       Вызывает ModifiedObjects.Add(It->GetMinMaxTexture())
39 Перебор — for (UObject* ModifiedObject : ModifiedObjects)
41   Объявляет — UObject* Outer = ModifiedObject->GetOuter();
42   Объявляет — UPackage* Package = Cast<UPackage>(Outer);
44   Если (Package != nullptr && Package->IsDirty())
46     Если (!PackageHelper.Checkout(Package))
48       Вызывает UE_LOGF(LogWorldPartitionVirtualHeightfieldMeshBuilder, Error, "Error checking out package %ls.", *Package->GetName())
49       Возвращает false
52     Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
53     Объявляет — FSavePackageArgs SaveArgs;
54     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
55     Записывает в SaveArgs.SaveFlags значение SAVE_None
56     Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
58       Вызывает UE_LOGF(LogWorldPartitionVirtualHeightfieldMeshBuilder, Error, "Error saving package %ls.", *Package->GetName())
59       Возвращает false
62     Если (!PackageHelper.AddToSourceControl(Package))
64       Вызывает UE_LOGF(LogWorldPartitionVirtualHeightfieldMeshBuilder, Error, "Error adding package %ls to revision control.", *Package->GetName())
65       Возвращает false
70 Возвращает true
```

<a id="sym-353109"></a>

## UWorldPartitionVirtualHeightfieldMeshBuilder::RequiresCommandletRendering

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.h, строка 15 · function

```
bool UWorldPartitionVirtualHeightfieldMeshBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-353110"></a>

## UWorldPartitionVirtualHeightfieldMeshBuilder::GetLoadingMode

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.h, строка 16 · function

```
ELoadingMode UWorldPartitionVirtualHeightfieldMeshBuilder::GetLoadingMode() const
```

AST · строки 16–16

```
16 Возвращает ELoadingMode::EntireWorld
```

<a id="sym-353111"></a>

## UWorldPartitionVirtualHeightfieldMeshBuilder::RunInternal

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Private/WorldPartitionVirtualHeightfieldMeshBuilder.h, строка 18 · prototype

```
bool UWorldPartitionVirtualHeightfieldMeshBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0354.md#sym-353108)

<a id="sym-353112"></a>

## IVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Public/VirtualHeightfieldMeshEditorModule.h, строка 12 · prototype

```
bool IVirtualHeightfieldMeshEditorModule::HasMinMaxHeightTexture(class UVirtualHeightfieldMeshComponent * InComponent) const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-353113"></a>

## IVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMeshEditor/Public/VirtualHeightfieldMeshEditorModule.h, строка 14 · prototype

```
bool IVirtualHeightfieldMeshEditorModule::BuildMinMaxHeightTexture(class UVirtualHeightfieldMeshComponent * InComponent) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-353114"></a>

## LedWallCalibration::FWallPanel::SortByUVs

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 49 · function

```
void LedWallCalibration::FWallPanel::SortByUVs()
```

AST · строки 49–80

```
51 Объявляет — TArray<int32, TInlineAllocator<4>> Indexes = { 0, 1, 2, 3 };
53 Вызывает Indexes.Sort([&](const int32& IdxA, const int32& IdxB) -> bool { // This row factor should be ok because we're sorting UVs that are not expected to go over 1.0. constexpr float UVYFactor = 100.0f; const float ValueA = UVs[IdxA].X + UVYFactor * UVs[IdxA].Y; const float ValueB = UVs[IdxB].X + UVYFactor * UVs[IdxB].Y; return ValueA < ValueB; })
64 Объявляет — FVector VerticesCopy[4];
65 Объявляет — FVector2f UVsCopy[4];
67 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
69   Записывает в VerticesCopy[Idx] значение Vertices[Idx]
70   Записывает в UVsCopy[Idx] значение UVs[Idx]
73 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
75   Объявляет — const int32 SortedIdx = Indexes[Idx];
77   Записывает в Vertices[Idx] значение VerticesCopy[SortedIdx]
78   Записывает в UVs[Idx] значение UVsCopy[SortedIdx]
```

<a id="sym-353115"></a>

## LedWallCalibration::FWallPanel::SortByUVs::__anon0cfdab100102

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 54 · function

```
bool LedWallCalibration::FWallPanel::SortByUVs::__anon0cfdab100102(const int32& IdxA, const int32& IdxB)
```

Лямбда AST · строки 54–62

```
53 Захват лямбды — [&]
56 Объявляет — constexpr float UVYFactor = 100.0f;
58 Объявляет — const float ValueA = UVs[IdxA].X + UVYFactor * UVs[IdxA].Y;
59 Объявляет — const float ValueB = UVs[IdxB].X + UVYFactor * UVs[IdxB].Y;
61 Возвращает ValueA < ValueB
```

<a id="sym-353116"></a>

## LedWallCalibration::FWallPanel::HasSimilarUVs

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 89 · function

```
bool LedWallCalibration::FWallPanel::HasSimilarUVs(const FWallPanel & Other) const
```

AST · строки 89–103

```
91 Цикл — for (int32 UVIdx = 0; UVIdx < 4; ++UVIdx)
93   Цикл — for (int32 ComponentIdx = 0; ComponentIdx < 2; ++ComponentIdx)
95     Если (!FMath::IsNearlyEqual(UVs[UVIdx].Component(ComponentIdx), Other.UVs[UVIdx].Component(ComponentIdx), 0.001f))
97       Возвращает false
102 Возвращает true
```

<a id="sym-353117"></a>

## LedWallCalibration::SortWallPanelsInRowsAndColumns

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 117 · function

```
void LedWallCalibration::SortWallPanelsInRowsAndColumns(TArray<FWallPanel> & InOutWallPanels)
```

AST · строки 117–164

```
120 Вызывает InOutWallPanels.Sort([&](const FWallPanel& PanelA, const FWallPanel& PanelB) -> bool { // This row factor should be ok because we're sorting UVs that are not expected to go over 1.0. constexpr float UVYFactor = 100.0f; const float ValueA = PanelA.UVs[FWallPanel::TopLeftIdx].X + UVYFactor * PanelA.UVs[FWallPanel::TopLeftIdx].Y; const float ValueB = PanelB.UVs[FWallPanel::TopLeftIdx].X + UVYFactor * PanelB.UVs[FWallPanel::TopLeftIdx].Y; return ValueA < ValueB; })
132 Объявляет — int32 NumColumns = 1;
134 Цикл — for (int32 PanelIdx = 1; PanelIdx < InOutWallPanels.Num(); ++PanelIdx)
136   Объявляет — const float UVx[2] = { InOutWallPanels[PanelIdx - 1].UVs[FWallPanel::TopLeftIdx].X, InOutWallPanels[PanelIdx - 0].UVs[FWallPanel::TopLeftIdx].X };
141   Если ((UVx[1] < UVx[0]) || FMath::IsNearlyEqual(UVx[1], UVx[0]))
143     Выходит из ближайшего цикла или switch — break;
146   Операция — NumColumns++
150 Объявляет — int32 Row = 0;
151 Объявляет — int32 Col = 0;
153 Перебор — for (FWallPanel& Panel : InOutWallPanels)
155   Записывает в Panel.Row значение Row
156   Записывает в Panel.Col значение Col
158   Если (++Col == NumColumns)
160     Записывает в Col значение 0
161     Операция — Row++
```

<a id="sym-353118"></a>

## LedWallCalibration::SortWallPanelsInRowsAndColumns::__anon0cfdab100202

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 121 · function

```
bool LedWallCalibration::SortWallPanelsInRowsAndColumns::__anon0cfdab100202(const FWallPanel& PanelA, const FWallPanel& PanelB)
```

Лямбда AST · строки 121–129

```
120 Захват лямбды — [&]
123 Объявляет — constexpr float UVYFactor = 100.0f;
125 Объявляет — const float ValueA = PanelA.UVs[FWallPanel::TopLeftIdx].X + UVYFactor * PanelA.UVs[FWallPanel::TopLeftIdx].Y;
126 Объявляет — const float ValueB = PanelB.UVs[FWallPanel::TopLeftIdx].X + UVYFactor * PanelB.UVs[FWallPanel::TopLeftIdx].Y;
128 Возвращает ValueA < ValueB
```

<a id="sym-353119"></a>

## LedWallCalibration::FindWallPanelsFromMeshDescription

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 172 · function

```
void LedWallCalibration::FindWallPanelsFromMeshDescription(TArray<FWallPanel> & OutWallPanels,FMeshDescription * MeshDescription)
```

AST · строки 172–258

```
175 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
178 Объявляет — const TVertexAttributesRef<const FVector3f> VertexPositions = MeshDescription->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
181 Объявляет — const TVertexInstanceAttributesRef<const FVector2f> VertexInstanceUVs = MeshDescription->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
184 Перебор — for (const FTriangleID& TriangleElementId : MeshDescription->Triangles().GetElementIDs())
187   Объявляет — const FVertexInstanceID& VI0 = MeshDescription->GetTriangleVertexInstance(TriangleElementId, 0);
188   Объявляет — const FVertexInstanceID& VI1 = MeshDescription->GetTriangleVertexInstance(TriangleElementId, 1);
189   Объявляет — const FVertexInstanceID& VI2 = MeshDescription->GetTriangleVertexInstance(TriangleElementId, 2);
192   Объявляет — const FVertexID& V0 = MeshDescription->GetVertexInstanceVertex(VI0);
193   Объявляет — const FVertexID& V1 = MeshDescription->GetVertexInstanceVertex(VI1);
194   Объявляет — const FVertexID& V2 = MeshDescription->GetVertexInstanceVertex(VI2);
196   Объявляет — FWallPanel WallPanel;
198   Записывает в WallPanel.Vertices[0] значение (FVector)VertexPositions[V0]
199   Записывает в WallPanel.Vertices[1] значение (FVector)VertexPositions[V1]
200   Записывает в WallPanel.Vertices[2] значение (FVector)VertexPositions[V2]
202   Записывает в WallPanel.UVs[0] значение VertexInstanceUVs[VI0]
203   Записывает в WallPanel.UVs[1] значение VertexInstanceUVs[VI1]
204   Записывает в WallPanel.UVs[2] значение VertexInstanceUVs[VI2]
209   Объявляет — const float DistanceUV01 = FVector2f::Distance(WallPanel.UVs[0], WallPanel.UVs[1]);
210   Объявляет — const float DistanceUV02 = FVector2f::Distance(WallPanel.UVs[0], WallPanel.UVs[2]);
211   Объявляет — const float DistanceUV12 = FVector2f::Distance(WallPanel.UVs[1], WallPanel.UVs[2]);
213   Объявляет — const float DistanceMax = FMath::Max(DistanceUV01, FMath::Max(DistanceUV02, DistanceUV12));
215   Если (FMath::IsNearlyEqual(DistanceMax, DistanceUV01))
217     Объявляет — const FVector2f& OriginUV = WallPanel.UVs[2];
218     Объявляет — const FVector& Origin3d = WallPanel.Vertices[2];
220     Записывает в WallPanel.UVs[3] значение OriginUV + (WallPanel.UVs[0] - OriginUV) + (WallPanel.UVs[1] - OriginUV)
221     Записывает в WallPanel.Vertices[3] значение Origin3d + (WallPanel.Vertices[0] - Origin3d) + (WallPanel.Vertices[1] - Origin3d)
223   Иначе
223     Если (FMath::IsNearlyEqual(DistanceMax, DistanceUV02))
225       Объявляет — const FVector2f& OriginUV = WallPanel.UVs[1];
226       Объявляет — const FVector& Origin3d = WallPanel.Vertices[1];
228       Записывает в WallPanel.UVs[3] значение OriginUV + (WallPanel.UVs[0] - OriginUV) + (WallPanel.UVs[2] - OriginUV)
229       Записывает в WallPanel.Vertices[3] значение Origin3d + (WallPanel.Vertices[0] - Origin3d) + (WallPanel.Vertices[2] - Origin3d)
231     Иначе
233       Объявляет — const FVector2f& OriginUV = WallPanel.UVs[0];
234       Объявляет — const FVector& Origin3d = WallPanel.Vertices[0];
236       Записывает в WallPanel.UVs[3] значение OriginUV + (WallPanel.UVs[1] - OriginUV) + (WallPanel.UVs[2] - OriginUV)
237       Записывает в WallPanel.Vertices[3] значение Origin3d + (WallPanel.Vertices[1] - Origin3d) + (WallPanel.Vertices[2] - Origin3d)
240   Вызывает WallPanel.SortByUVs()
242   Объявляет — bool bIsNewWallPanel = true;
244   Перебор — for (FWallPanel& ExistingWallPanel : OutWallPanels)
246     Если (WallPanel.HasSimilarUVs(ExistingWallPanel))
248       Записывает в bIsNewWallPanel значение false
249       Выходит из ближайшего цикла или switch — break;
253   Если (bIsNewWallPanel)
255     Вызывает OutWallPanels.Add(WallPanel)
```

<a id="sym-353120"></a>

## LedWallCalibration::GetArucoDictionariesRef

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 279 · function

```
const TArray<FArucoDictionaryInfo> & LedWallCalibration::GetArucoDictionariesRef()
```

Границы Ctags · строки 279–303

```
281 Объявляет — static TArray<FArucoDictionaryInfo> Dictionaries = { BUILD_ARUCO_INFO(DICT_4X4_50), BUILD_ARUCO_INFO(DICT_4X4_100), BUILD_ARUCO_INFO(DICT_4X4_250), BUILD_ARUCO_INFO(DICT_4X4_1000), BUILD_ARUCO_INFO(DICT_5X5_50), BUILD_ARUCO_INFO(DICT_5X5_100), BUILD_ARUCO_INFO(DICT_5X5_250), BUILD_ARUCO_INFO(DICT_5X5_1000), BUILD_ARUCO_INFO(DICT_6X6_50), BUILD_ARUCO_INFO(DICT_6X6_100), BUILD_ARUCO_INFO(DICT_6X6_250), BUILD_ARUCO_INFO(DICT_6X6_1000), BUILD_ARUCO_INFO(DICT_7X7_50), BUILD_ARUCO_INFO(DICT_7X7_100), BUILD_ARUCO_INFO(DICT_7X7_250), BUILD_ARUCO_INFO(DICT_7X7_1000), BUILD_ARUCO_INFO(DICT_ARUCO_ORIGINAL), };
302 Возвращает Dictionaries
```

<a id="sym-353121"></a>

## FLedWallCalibration::GetTypedParentComponent

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 307 · function

```
USceneComponent * FLedWallCalibration::GetTypedParentComponent(const USceneComponent * InComponent,const UClass * InParentClass)
```

AST · строки 307–440

```
309 Если (!InComponent || !InParentClass)
311   Возвращает nullptr
314 Если (USceneComponent* ParentComponent = InComponent->GetAttachParent())
316   Возвращает ParentComponent->IsA(InParentClass) ? ParentComponent : nullptr
321 Объявляет — UBlueprintGeneratedClass* BPGeneratedClass = InComponent->GetTypedOuter<UBlueprintGeneratedClass>();
323 Если (!BPGeneratedClass)
325   Возвращает nullptr
328 Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintClasses;
330 Вызывает UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(BPGeneratedClass, BlueprintClasses)
332 Перебор — for (const UBlueprintGeneratedClass* BPGClass : BlueprintClasses)
334   Если (!BPGClass->SimpleConstructionScript)
336     Переходит к следующей итерации — continue;
339   Объявляет — const TArray<USCS_Node*> CDONodes = BPGClass->SimpleConstructionScript->GetAllNodes();
341   Перебор — for (const USCS_Node* Node : CDONodes)
343     Перебор — for (const USCS_Node* ChildNode : Node->ChildNodes)
345       Объявляет — const UActorComponent* CDOComponent = ChildNode->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(BPGeneratedClass));
349       Если (CDOComponent == InComponent)
351         Объявляет — USceneComponent* ParentComponent = Cast<USceneComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(BPGeneratedClass)));
354         Если (ParentComponent && ParentComponent->IsA(InParentClass))
356           Возвращает ParentComponent
359         Возвращает nullptr
369 Объявляет — FName ExpectedParentVariableName(NAME_None);
371 Объявляет — bool bFoundExpectedParentVariableName = false;
373 Перебор — for (const UBlueprintGeneratedClass* BPGClass : BlueprintClasses)
375   Если (!BPGClass->SimpleConstructionScript)
377     Переходит к следующей итерации — continue;
380   Объявляет — const TArray<USCS_Node*> CDONodes = BPGClass->SimpleConstructionScript->GetAllNodes();
382   Перебор — for (const USCS_Node* Node : CDONodes)
384     Объявляет — const UActorComponent* NodeCDOComponent = Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(BPGeneratedClass));
387     Если (NodeCDOComponent == InComponent)
389       Записывает в ExpectedParentVariableName значение Node->ParentComponentOrVariableName
390       Записывает в bFoundExpectedParentVariableName значение true
391       Выходит из ближайшего цикла или switch — break;
395   Если (bFoundExpectedParentVariableName)
397     Выходит из ближайшего цикла или switch — break;
401 Если (!bFoundExpectedParentVariableName || (ExpectedParentVariableName == NAME_None))
403   Возвращает nullptr
409 Перебор — for (const UBlueprintGeneratedClass* BPGClass : BlueprintClasses)
411   Если (!BPGClass->SimpleConstructionScript)
413     Переходит к следующей итерации — continue;
416   Объявляет — const TArray<USCS_Node*> CDONodes = BPGClass->SimpleConstructionScript->GetAllNodes();
418   Перебор — for (const USCS_Node* Node : CDONodes)
420     Объявляет — USceneComponent* NodeCDOComponent = Cast<USceneComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(BPGeneratedClass)));
423     Если (NodeCDOComponent == InComponent)
425       Переходит к следующей итерации — continue;
428     Если (NodeCDOComponent && NodeCDOComponent->IsA(InParentClass))
430       Если (Node->GetVariableName() == ExpectedParentVariableName)
432         Возвращает NodeCDOComponent
439 Возвращает nullptr
```

<a id="sym-353122"></a>

## FLedWallCalibration::GenerateArucosForCalibrationPoint

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibration.cpp, строка 442 · function

```
bool FLedWallCalibration::GenerateArucosForCalibrationPoint(UCalibrationPointComponent * CalibrationPoint,const FLedWallArucoGenerationOptions & Options,int32 & OutNextMarkerId,cv::Mat & OutMat)
```

AST · строки 442–721

```
448 Ветка препроцессора — #if WITH_OPENCV && WITH_EDITORONLY_DATA
452   Объявляет — using namespace LedWallCalibration;
454   Если (!CalibrationPoint)
456     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Invalid CalibrationPointComponent.")
457     Возвращает false
461   Объявляет — const UStaticMeshComponent* ParentMeshComponent = GetTypedParentComponent<UStaticMeshComponent>(CalibrationPoint);
463   Если (!ParentMeshComponent)
465     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Calibration point did not have a static mesh component parent.  " "This is required because the calibration points must stay with the mesh in case the mesh gets moved." )
469     Возвращает false
472   Объявляет — const UStaticMesh* StaticMesh = ParentMeshComponent->GetStaticMesh();
474   Если (!StaticMesh)
476     Вызывает UE_LOGF(LogLedWallCalibration, Error, "ParentMeshComponent did not have a StaticMesh in it.")
477     Возвращает false
480   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
482   Если (!MeshDescription)
484     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Mesh did not have a valid Mesh Description")
485     Возвращает false
489   Объявляет — TArray<FWallPanel> WallPanels;
491   Вызывает FindWallPanelsFromMeshDescription(WallPanels, MeshDescription)
493   Если (MeshDescription->Triangles().Num() % 2)
495     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Odd. The number of triangles (%d) was expected to be an even number.", MeshDescription->Triangles().Num() )
499     Возвращает false
502   Объявляет — const int32 ExpectedNumPanels = MeshDescription->Triangles().Num() / 2;
504   Если (WallPanels.Num() != ExpectedNumPanels)
506     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Panel detection failed because its detected amount (%d) does not equal half the number of triangles (%d)", WallPanels.Num(), ExpectedNumPanels )
511     Возвращает false
514   Вызывает SortWallPanelsInRowsAndColumns(WallPanels)
518   Если (Options.TextureWidth < 1 || Options.TextureHeight < 1)
520     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Invalid texture dimensions of %d x %d", Options.TextureWidth, Options.TextureHeight )
525     Возвращает false
528   Объявляет — cv::Mat ArucosMat(cv::Size(Options.TextureWidth, Options.TextureHeight), CV_8UC1, cv::Scalar(0));
531   Объявляет — const FString DesiredDictionaryName = Options.ArucoDictionaryAsString();
533   Объявляет — FArucoDictionaryInfo DictionaryInfo;
535   Перебор — for (const FArucoDictionaryInfo& DictInfo : GetArucoDictionariesRef())
537     Если (DictInfo.Name == DesiredDictionaryName)
539       Записывает в DictionaryInfo значение DictInfo
540       Выходит из ближайшего цикла или switch — break;
544   Если (DictionaryInfo.Dict.empty())
546     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Invalid Aruco dictionary")
547     Возвращает false
550   Объявляет — int32 MarkerId = Options.MarkerId;
552   Если (MarkerId < 1)
554     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Invalid starting Marker Id (%d)", MarkerId )
558     Возвращает false
563   Объявляет — const int32 NumAvailableSymbols = DictionaryInfo.Dict->bytesList.rows - MarkerId + 1;
565   Если (NumAvailableSymbols < WallPanels.Num())
567     Вызывает UE_LOGF(LogLedWallCalibration, Error, "Not enough symbols in Aruco dictionary. The number of detected panels is %d, " "but the number of symbols after and including the starting marked id #%d is %d", WallPanels.Num(), MarkerId, NumAvailableSymbols )
573     Возвращает false
577   Ветка препроцессора — #if WITH_EDITOR
578     Вызывает CalibrationPoint->Modify()
582   Вызывает CalibrationPoint->SetRelativeTransform(FTransform::Identity)
585   Вызывает CalibrationPoint->SubPoints.Empty()
588   Объявляет — TArray<FString, TInlineAllocator<4>> CornerNames;
590   Вызывает CornerNames.AddDefaulted(4)
592   Записывает в CornerNames[FWallPanel::TopLeftIdx] значение TEXT("TL")
593   Записывает в CornerNames[FWallPanel::TopRightIdx] значение TEXT("TR")
594   Записывает в CornerNames[FWallPanel::BottomLeftIdx] значение TEXT("BL")
595   Записывает в CornerNames[FWallPanel::BottomRightIdx] значение TEXT("BR")
598   Перебор — for (FWallPanel& WallPanel : WallPanels)
600     Если ((Options.PlaceModulus > 1) && ((WallPanel.Row + WallPanel.Col) % Options.PlaceModulus))
602       Переходит к следующей итерации — continue;
605     Объявляет — const int32 PanelWidthPixels = int32(FMath::RoundHalfFromZero(ArucosMat.cols * (WallPanel.UVs[FWallPanel::BottomRightIdx].X - WallPanel.UVs[FWallPanel::TopLeftIdx].X)));
608     Объявляет — const int32 PanelHeightPixels = int32(FMath::RoundHalfFromZero(ArucosMat.rows * (WallPanel.UVs[FWallPanel::BottomRightIdx].Y - WallPanel.UVs[FWallPanel::TopLeftIdx].Y)));
611     Если (PanelWidthPixels < 1 || PanelHeightPixels < 1)
613       Вызывает UE_LOGF(LogLedWallCalibration, Warning, "Skipping invalid panel dimensions of %d x %d", PanelWidthPixels, PanelHeightPixels )
618       Переходит к следующей итерации — continue;
621     Объявляет — const int32 MarkerBits = DictionaryInfo.Dict->markerSize;
622     Объявляет — const int32 TotalBits = MarkerBits + 2;
624     Если (MarkerBits % 2)
626       Вызывает UE_LOGF(LogLedWallCalibration, Warning, "MarkerBits (%d) was not an even number, so the marker won't be perfectly centered", MarkerBits )
631     Объявляет — const float WidthPixelsPerBitFloat = float(PanelWidthPixels) / float(TotalBits);
632     Объявляет — const int32 WidthPixelsPerBit = FMath::RoundHalfFromZero(WidthPixelsPerBitFloat);
634     Объявляет — const float HeightPixelsPerBitFloat = float(PanelHeightPixels) / float(TotalBits);
635     Объявляет — const int32 HeightPixelsPerBit = FMath::RoundHalfFromZero(HeightPixelsPerBitFloat);
639     Объявляет — const int32 MarkerPixelsPerBit = FMath::Min(WidthPixelsPerBit, HeightPixelsPerBit);
641     Объявляет — const int32 MarkerSidePixels = MarkerPixelsPerBit * MarkerBits;
642     Объявляет — const int32 MarkerBorderWidthBits = 1;
645     Объявляет — cv::Mat ArucoMat;
646     Вызывает cv::aruco::drawMarker(DictionaryInfo.Dict, MarkerId, MarkerSidePixels, ArucoMat, MarkerBorderWidthBits)
649     Объявляет — cv::Mat PanelMat(cv::Size(PanelWidthPixels, PanelHeightPixels), CV_8UC1, cv::Scalar(255));
653     Объявляет — const FIntPoint ArucoPixelsTL( (PanelWidthPixels - MarkerSidePixels) / 2, (PanelHeightPixels - MarkerSidePixels) / 2 );
658     Вызывает ArucoMat.copyTo(PanelMat(cv::Rect(ArucoPixelsTL[0], ArucoPixelsTL[1], MarkerSidePixels, MarkerSidePixels)))
662     Объявляет — const int32 LeftPixel = int32(FMath::RoundHalfFromZero(ArucosMat.cols * WallPanel.UVs[FWallPanel::TopLeftIdx].X));
663     Объявляет — const int32 TopPixel = int32(FMath::RoundHalfFromZero(ArucosMat.rows * WallPanel.UVs[FWallPanel::TopLeftIdx].Y));
665     Вызывает PanelMat.copyTo(ArucosMat(cv::Rect(LeftPixel, TopPixel, PanelMat.cols, PanelMat.rows)))
673     Объявляет — const FIntPoint ArucoPixelsBR = ArucoPixelsTL + FIntPoint(ArucoMat.cols, ArucoMat.rows);
675     Объявляет — FVector2D ArucoInPanelUVs[4];
677     Записывает в ArucoInPanelUVs[FWallPanel::TopLeftIdx] значение FVector2D(float(ArucoPixelsTL.X) / PanelMat.cols, float(ArucoPixelsTL.Y) / PanelMat.rows)
678     Записывает в ArucoInPanelUVs[FWallPanel::TopRightIdx] значение FVector2D(float(ArucoPixelsBR.X) / PanelMat.cols, float(ArucoPixelsTL.Y) / PanelMat.rows)
679     Записывает в ArucoInPanelUVs[FWallPanel::BottomLeftIdx] значение FVector2D(float(ArucoPixelsTL.X) / PanelMat.cols, float(ArucoPixelsBR.Y) / PanelMat.rows)
680     Записывает в ArucoInPanelUVs[FWallPanel::BottomRightIdx] значение FVector2D(float(ArucoPixelsBR.X) / PanelMat.cols, float(ArucoPixelsBR.Y) / PanelMat.rows)
682     Объявляет — TArray<FString, TInlineAllocator<4>> PointNames;
684     Перебор — for (FString& CornerName : CornerNames)
686       Вызывает PointNames.Add(FString::Printf(TEXT("%s-%d-%s"), *DictionaryInfo.Name, MarkerId, *CornerName))
689     Вызывает check(PointNames.Num() == 4)
691     Объявляет — const FVector PanelVectorX(WallPanel.Vertices[FWallPanel::TopRightIdx] - WallPanel.Vertices[FWallPanel::TopLeftIdx]);
692     Объявляет — const FVector PanelVectorY(WallPanel.Vertices[FWallPanel::BottomLeftIdx] - WallPanel.Vertices[FWallPanel::TopLeftIdx]);
694     Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
696       Объявляет — const FVector ArucoCorner = WallPanel.Vertices[FWallPanel::TopLeftIdx] + ArucoInPanelUVs[Idx].X * PanelVectorX + ArucoInPanelUVs[Idx].Y * PanelVectorY;
699       Вызывает CalibrationPoint->SubPoints.Add(PointNames[Idx], ArucoCorner)
704     Операция — MarkerId++
708   Вызывает CalibrationPoint->RebuildVertices()
710   Записывает в OutNextMarkerId значение MarkerId
712   Записывает в OutMat значение ArucosMat
714   Возвращает true
715   Ветка препроцессора — #else
717     Вызывает UE_LOGF(LogLedWallCalibration, Error, "OpenCV is required for Aruco support")
718     Возвращает false
```

<a id="sym-353123"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibrationLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLedWallCalibration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353124"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibrationModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogLedWallCalibration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353125"></a>

## FLedWallCalibrationModule::StartupModule

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibrationModule.cpp, строка 14 · function

```
void FLedWallCalibrationModule::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-353126"></a>

## FLedWallCalibrationModule::ShutdownModule

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Private/LedWallCalibrationModule.cpp, строка 18 · function

```
void FLedWallCalibrationModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-353127"></a>

## FLedWallArucoGenerationOptions::ArucoDictionaryAsString

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Public/LedWallArucoGenerationOptions.h, строка 50 · function

```
FString FLedWallArucoGenerationOptions::ArucoDictionaryAsString() const
```

AST · строки 50–60

```
52 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/OpenCVHelper.EArucoDictionary"), EFindObjectFlags::ExactClass);
53 Вызывает check(EnumPtr)
55 Ветка препроцессора — #if WITH_EDITOR
56   Возвращает EnumPtr->GetDisplayNameTextByIndex(static_cast<uint8>(ArucoDictionary)).ToString()
57   Ветка препроцессора — #else
58     Возвращает EnumPtr->GetNameStringByIndex(static_cast<uint8>(ArucoDictionary))
```

<a id="sym-353128"></a>

## FLedWallCalibration::GenerateArucosForCalibrationPoint

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Public/LedWallCalibration.h, строка 35 · prototype

```
bool FLedWallCalibration::GenerateArucosForCalibrationPoint(UCalibrationPointComponent * CalibrationPoint,const FLedWallArucoGenerationOptions & Options,int32 & OutNextMarkerId,cv::Mat & OutMat)
```

[Разбор связанной реализации](symbols-0354.md#sym-353122)

Комментарий исходника

```
Populates calibration points and generates a texture with Aruco markers. It finds the CalibrationPointComponent's parent,
which is expected to be a StaticMeshComponent, and finds the led panels in it (it expects its triangles to have 3 corners of
any given panel. It then generates an Aruco marker for each detected panel and populates its named calibration point corners.

@param InCalibrationPoint The calibration point that will be populated.
@param InOptions The options for Aruco generation.
@param OutNextMarkerId If you re-run this function for another mesh, use OutNextMarkerId in the input options.
@param OutMat The generated OpenCV Mat with the Aruco markers.

@return True if successful
```

<a id="sym-353129"></a>

## FLedWallCalibration::GetTypedParentComponent

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Public/LedWallCalibration.h, строка 50 · prototype

```
USceneComponent * FLedWallCalibration::GetTypedParentComponent(const USceneComponent * InComponent,const UClass * InParentClass)
```

[Разбор связанной реализации](symbols-0354.md#sym-353121)

Комментарий исходника

```
Finds the parent component of the given component.

@param InComponent Component that we are looking the parent for.
@param ParentClass Parent class to search for.

@return The found component that InComponent is parented to.
```

<a id="sym-353130"></a>

## FLedWallCalibration::GetTypedParentComponent

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibration/Public/LedWallCalibration.h, строка 60 · function

```
T * FLedWallCalibration::GetTypedParentComponent(const USceneComponent * InComponent)
```

AST · строки 60–63

```
62 Возвращает (T*)GetTypedParentComponent(InComponent, T::StaticClass())
```

<a id="sym-353131"></a>

## FCalibrationPointArucosForWallDetailsRow::GetSearchString

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.cpp, строка 44 · function

```
FText FCalibrationPointArucosForWallDetailsRow::GetSearchString() const
```

Возвращает результат LOCTEXT с аргументами "CreateArucos", "Create Arucos". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LOCTEXT("CreateArucos", "Create Arucos")
```

<a id="sym-353132"></a>

## FCalibrationPointArucosForWallDetailsRow::IsAdvanced

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.cpp, строка 49 · function

```
bool FCalibrationPointArucosForWallDetailsRow::IsAdvanced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-353133"></a>

## FCalibrationPointArucosForWallDetailsRow::CreateArucos

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.cpp, строка 54 · function

```
void FCalibrationPointArucosForWallDetailsRow::CreateArucos(const TArray<TWeakObjectPtr<UCalibrationPointComponent>> & SelectedCalibrationPointComponents)
```

AST · строки 54–247

```
57 Ветка препроцессора — #if WITH_OPENCV
59   Если (!SelectedCalibrationPointComponents.Num())
61     Завершает вызов без значения
65   Объявляет — UCalibrationPointComponent* CalibrationPoint = SelectedCalibrationPointComponents[0].Get();
67   Объявляет — TSharedPtr<TStructOnScope<FLedWallArucoGenerationOptions>> ArucoGenerationOptions = MakeShared<TStructOnScope<FLedWallArucoGenerationOptions>>();
70   Вызывает ArucoGenerationOptions->InitializeAs<FLedWallArucoGenerationOptions>()
72   Объявляет — FLedWallArucoGenerationOptions& Options = *ArucoGenerationOptions->Get();
77   Записывает в Options.MarkerId значение PreviousNextMarkerId
80   Записывает в Options.ArucoDictionary значение PreviousArucoDictionaryUsed
83   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
85   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
86   Объявляет — FDetailsViewArgs DetailArgs;
88   Записывает в DetailArgs.bAllowSearch значение false
89   Записывает в DetailArgs.bShowScrollBar значение true
91   Объявляет — TSharedPtr<IStructureDetailsView> ArucoGenerationOptionsDetailsView = PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, ArucoGenerationOptions);
94   Объявляет — TSharedRef<SCustomDialog> OptionsWindow = SNew(SCustomDialog) .Title(LOCTEXT("ArucoGenerationOptions", "Aruco Generation Options")) .Content() [ ArucoGenerationOptionsDetailsView->GetWidget().ToSharedRef() ] .Buttons ({ SCustomDialog::FButton(LOCTEXT("Ok", "Ok")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")), });
107   Объявляет — const int32 PressedButtonIdx = OptionsWindow->ShowModal();
109   Если (PressedButtonIdx != 0)
111     Завершает вызов без значения
114   Объявляет — cv::Mat ArucoMat;
116   Ветка препроцессора — #if WITH_EDITOR
117     Объявляет — FScopedTransaction Transaction(LOCTEXT("GenerateArucoMarkers", "Generate Aruco Markers"));
120   Объявляет — const bool bGeneratedArucos = FLedWallCalibration::GenerateArucosForCalibrationPoint( CalibrationPoint, Options, PreviousNextMarkerId, ArucoMat );
127   Если (!bGeneratedArucos)
129     Объявляет — const FText Message = LOCTEXT("ErrorWhenGeneratingArucos", "There was an error when generatic the Aruco markers for this mesh.\n" "Please read the Output Log for more details." );
134     Объявляет — const FText Title = LOCTEXT("ArucoGenerationError", "Aruco Generation Error");
136     Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
138     Завершает вызов без значения
141   Записывает в PreviousArucoDictionaryUsed значение Options.ArucoDictionary
143   Ветка препроцессора — #if WITH_EDITOR
145     Если (UBlueprintGeneratedClass* BPGC = CalibrationPoint->GetTypedOuter<UBlueprintGeneratedClass>())
147       Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(BPGC))
149         Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
156   Объявляет — const UStaticMeshComponent* ParentMesh = FLedWallCalibration::GetTypedParentComponent<UStaticMeshComponent>(CalibrationPoint);
157   Объявляет — FString ParentMeshName;
159   Если (ParentMesh)
161     Записывает в ParentMeshName значение ParentMesh->GetName()
166     Объявляет — const FString GenVariable(TEXT("_GEN_VARIABLE"));
168     Если (ParentMeshName.EndsWith(GenVariable))
170       Записывает в ParentMeshName значение ParentMeshName.LeftChop(GenVariable.Len())
173   Иначе
175     Записывает в ParentMeshName значение TEXT("Mesh")
178   Объявляет — const FString NewNameSuggestion = FString::Printf( TEXT("T_%s_%s_%dx%d_mk%d-%d"), *ParentMeshName, *Options.ArucoDictionaryAsString(), Options.TextureWidth, Options.TextureHeight, Options.MarkerId, PreviousNextMarkerId-1 );
188   Объявляет — FString PackageName = FString(TEXT("/Game/Textures/")) + NewNameSuggestion;
189   Объявляет — FString Name;
191   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
192   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, Name)
194   Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("SaveArucoTextureForMesh", "Choose New Aruco Texture Location")) .DefaultAssetPath(FText::FromString(PackageName));
199   Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
202     Объявляет — FString UserPackageName = PickAssetPathWidget->GetFullAssetPath().ToString();
203     Объявляет — FName TextureName(*FPackageName::GetLongPackageAssetName(UserPackageName));
206     Если (TextureName == NAME_None)
209       Записывает в UserPackageName значение PackageName
210       Записывает в TextureName значение *Name
214     Если (ArucoMat.channels() == 1)
216       Вызывает cv::cvtColor(ArucoMat, ArucoMat, cv::COLOR_GRAY2RGBA)
219     Объявляет — UTexture* ArucoTexture = FOpenCVHelper::TextureFromCvMat(ArucoMat, &UserPackageName, &TextureName);
221     Если (!ArucoTexture)
223       Объявляет — const FText Message = LOCTEXT("ErrorWhenSavingArucoTexture", "There was an error when saving the texture with the Aruco markers.");
224       Объявляет — const FText Title = LOCTEXT("ArucoTextureGenerationError", "Aruco Texture Generation Error");
225       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
227       Завершает вызов без значения
230     Вызывает FAssetRegistryModule::AssetCreated(ArucoTexture)
231     Вызывает ArucoTexture->MarkPackageDirty()
235   Объявляет — const FString Message = FString::Printf(TEXT( "Generated Aruco calibration points and texture using dictionary '%s'.\n" "\n" "If generating markers for another mesh in the wall, start from marker Id #%d."), *Options.ArucoDictionaryAsString(), PreviousNextMarkerId );
243   Объявляет — const FText Title = LOCTEXT("ArucosGenerated", "Arucos Generated");
244   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Message), Title)
```

<a id="sym-353134"></a>

## FCalibrationPointArucosForWallDetailsRow::CustomizeRow

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.cpp, строка 249 · function

```
void FCalibrationPointArucosForWallDetailsRow::CustomizeRow(FDetailWidgetRow & WidgetRow,const TArray<TWeakObjectPtr<UObject>> & SelectedObjectsList)
```

AST · строки 249–285

```
253 Объявляет — TArray<TWeakObjectPtr<UCalibrationPointComponent>> SelectedCalibrationPointComponents;
255 Перебор — for (auto& Object : SelectedObjectsList)
257   Если (UCalibrationPointComponent* CalibrationComponent = Cast<UCalibrationPointComponent>(Object.Get()))
259     Вызывает SelectedCalibrationPointComponents.Add(TWeakObjectPtr<UCalibrationPointComponent>(CalibrationComponent))
263 Операция — WidgetRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LedWall", "LED Walls")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ArucosForWallTooltip", "Finds parent mesh (or all meshes in actor if no parent mesh) and tries to add calibration points for the panels.")) .OnClicked_Lambda([&, SelectedCalibrationPointComponents]() { CreateArucos(SelectedCalibrationPointComponents); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Text(GetSearchString()) ] ]
```

<a id="sym-353135"></a>

## FCalibrationPointArucosForWallDetailsRow::CustomizeRow::__anonc829bdfe0102

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.cpp, строка 275 · function

```
FCalibrationPointArucosForWallDetailsRow::CustomizeRow::__anonc829bdfe0102()
```

Лямбда AST · строки 275–278

```
274 Захват лямбды — [&, SelectedCalibrationPointComponents]
276 Вызывает CreateArucos(SelectedCalibrationPointComponents)
277 Возвращает FReply::Handled()
```

<a id="sym-353136"></a>

## FCalibrationPointArucosForWallDetailsRow::GetSearchString

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.h, строка 15 · prototype

```
FText FCalibrationPointArucosForWallDetailsRow::GetSearchString() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353131)

Комментарий исходника

```
~ Begin ICalibrationPointComponentDetailsRow interface
```

<a id="sym-353137"></a>

## FCalibrationPointArucosForWallDetailsRow::IsAdvanced

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.h, строка 16 · prototype

```
bool FCalibrationPointArucosForWallDetailsRow::IsAdvanced() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353132)

<a id="sym-353138"></a>

## FCalibrationPointArucosForWallDetailsRow::CustomizeRow

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.h, строка 17 · prototype

```
void FCalibrationPointArucosForWallDetailsRow::CustomizeRow(FDetailWidgetRow & WidgetRow,const TArray<TWeakObjectPtr<UObject>> & SelectedObjectsList)
```

[Разбор связанной реализации](symbols-0354.md#sym-353134)

<a id="sym-353139"></a>

## FCalibrationPointArucosForWallDetailsRow::CreateArucos

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/CalibrationPointArucosForWallDetailsRow.h, строка 23 · prototype

```
void FCalibrationPointArucosForWallDetailsRow::CreateArucos(const TArray<TWeakObjectPtr<UCalibrationPointComponent>> & SelectedCalibrationPointComponents)
```

[Разбор связанной реализации](symbols-0354.md#sym-353133)

Комментарий исходника

```
Finds the panel locations and adds calibration subpoints named after aruco markers to represent them
```

<a id="sym-353140"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/LedWallCalibrationEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLedWallCalibrationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353141"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/LedWallCalibrationEditorModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogLedWallCalibrationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353142"></a>

## FLedWallCalibrationEditorModule::StartupModule

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/LedWallCalibrationEditorModule.cpp, строка 18 · function

```
void FLedWallCalibrationEditorModule::StartupModule()
```

AST · строки 18–31

```
20 Ветка препроцессора — #if WITH_OPENCV
21   Если (FApp::CanEverRender())
23     Записывает в CalibrationPointArucosForWallDetailsRow значение MakeShared<FCalibrationPointArucosForWallDetailsRow>()
25     Объявляет — FCameraCalibrationCoreEditorModule& CameraCalibrationCoreEditorModule = FModuleManager::Get().LoadModuleChecked<FCameraCalibrationCoreEditorModule>("CameraCalibrationCoreEditor");
28     Вызывает CameraCalibrationCoreEditorModule.RegisterCalibrationPointDetailsRow(CalibrationPointArucosForWallDetailsRow)
```

<a id="sym-353143"></a>

## FLedWallCalibrationEditorModule::ShutdownModule

Plugins/Experimental/VirtualProduction/LedWallCalibration/Source/LedWallCalibrationEditor/Private/LedWallCalibrationEditorModule.cpp, строка 33 · function

```
void FLedWallCalibrationEditorModule::ShutdownModule()
```

AST · строки 33–44

```
35 Ветка препроцессора — #if WITH_OPENCV
36   Если (FApp::CanEverRender())
38     Объявляет — FCameraCalibrationCoreEditorModule& CameraCalibrationCoreEditorModule = FModuleManager::Get().LoadModuleChecked<FCameraCalibrationCoreEditorModule>("CameraCalibrationCoreEditor");
41     Вызывает CameraCalibrationCoreEditorModule.UnregisterCalibrationPointDetailsRow(CalibrationPointArucosForWallDetailsRow)
```

<a id="sym-353144"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogVPRoles)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353145"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPRoles,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353146"></a>

## UVirtualProductionRolesSubsystem::Initialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 20 · function

```
void UVirtualProductionRolesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 20–33

```
22 Записывает в CommandLineRoles значение MakePimpl<FGameplayTagContainer>()
23 Вызывает ImportCurrentRolesFromCommandLine()
24 Вызывает ImportCurrentRolesFromDeprecatedSetting()
26 Вызывает AddRoleSource(DefaultVPRolesFileName)
29 Вызывает ImportRoleSourcesFromVPSettings()
32 Вызывает GetMutableDefault<UVPSettings>()->RolesGetter.BindUObject(this, &UVirtualProductionRolesSubsystem::GetRolesContainer_Private)
```

<a id="sym-353147"></a>

## UVirtualProductionRolesSubsystem::Deinitialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 35 · function

```
void UVirtualProductionRolesSubsystem::Deinitialize()
```

AST · строки 35–42

```
37 Если (UVPSettings* VPSettings = GetMutableDefault<UVPSettings>())
40   Вызывает VPSettings->RolesGetter.BindStatic(&UVirtualProductionRolesSubsystem::GetRolesContainerFallback)
```

<a id="sym-353148"></a>

## UVirtualProductionRolesSubsystem::GetActiveRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 44 · function

```
TArray<FString> UVirtualProductionRolesSubsystem::GetActiveRoles() const
```

AST · строки 44–49

```
46 Объявляет — TArray<FString> Roles;
47 Вызывает Algo::Transform(GetRolesContainer_Private(), Roles, [](const FGameplayTag& Tag) { return Tag.ToString(); })
48 Возвращает Roles
```

<a id="sym-353149"></a>

## UVirtualProductionRolesSubsystem::GetActiveRoles::__anon9e1eca990102

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 47 · function

```
UVirtualProductionRolesSubsystem::GetActiveRoles::__anon9e1eca990102(const FGameplayTag& Tag)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает Tag.ToString()
```

<a id="sym-353150"></a>

## UVirtualProductionRolesSubsystem::HasActiveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 51 · function

```
bool UVirtualProductionRolesSubsystem::HasActiveRole(const FString & Role) const
```

AST · строки 51–60

```
53 Объявляет — constexpr bool bErrorWhenNotFound = false;
54 Объявляет — const FGameplayTag Tag = UGameplayTagsManager::Get().RequestGameplayTag(*Role, bErrorWhenNotFound);
55 Если (Tag.IsValid())
57   Возвращает GetRolesContainer_Private().HasTag(Tag)
59 Возвращает false
```

<a id="sym-353151"></a>

## UVirtualProductionRolesSubsystem::GetActiveRolesString

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 62 · function

```
FString UVirtualProductionRolesSubsystem::GetActiveRolesString() const
```

AST · строки 62–65

```
64 Возвращает GetRolesContainer_Private().ToStringSimple()
```

<a id="sym-353152"></a>

## UVirtualProductionRolesSubsystem::SetActiveRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 67 · function

```
void UVirtualProductionRolesSubsystem::SetActiveRoles(const TArray<FString> & Roles)
```

AST · строки 67–89

```
69 Объявляет — FGameplayTagContainer Container;
71 Перебор — for (const FString& Role : Roles)
73   Объявляет — constexpr bool bErrorIfNotFound = false;
74   Объявляет — FGameplayTag Tag = FGameplayTag::RequestGameplayTag(*Role, bErrorIfNotFound);
75   Если (Tag.IsValid())
77     Вызывает Container.AddTag(Tag)
79   Иначе
81     Вызывает UE_LOGF(LogVPRoles, Error, "Role %ls doesn't exist.", *Role)
86 Записывает в GetMutableDefault<UVPRolesUserSettings>()->Roles значение MoveTemp(Container)
88 Вызывает BroadcastRolesChanged()
```

<a id="sym-353153"></a>

## UVirtualProductionRolesSubsystem::GetAllRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 91 · function

```
TArray<FString> UVirtualProductionRolesSubsystem::GetAllRoles() const
```

AST · строки 91–111

```
93 Ветка препроцессора — #if WITH_EDITOR
95   Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Roles;
96   Перебор — for (FName RoleSource : GetRoleSources())
98     Вызывает UGameplayTagsManager::Get().GetAllTagsFromSource(RoleSource, Roles)
101   Объявляет — TArray<FString> ReturnedRoles;
102   Вызывает ReturnedRoles.Reserve(Roles.Num())
103   Вызывает Algo::TransformIf(Roles, ReturnedRoles, [](const TSharedPtr<FGameplayTagNode>& Node){ return Node.IsValid(); }, [](const TSharedPtr<FGameplayTagNode>& Node){ return Node->GetCompleteTagString(); })
107   Возвращает ReturnedRoles
108   Ветка препроцессора — #else
109     Возвращает GetDefault<UVPRolesUserSettings>()->CachedRoles
```

<a id="sym-353154"></a>

## UVirtualProductionRolesSubsystem::GetAllRoles::__anon9e1eca990202

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 104 · function

```
UVirtualProductionRolesSubsystem::GetAllRoles::__anon9e1eca990202(const TSharedPtr<FGameplayTagNode>& Node)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает Node.IsValid()
```

<a id="sym-353155"></a>

## UVirtualProductionRolesSubsystem::GetAllRoles::__anon9e1eca990302

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 105 · function

```
UVirtualProductionRolesSubsystem::GetAllRoles::__anon9e1eca990302(const TSharedPtr<FGameplayTagNode>& Node)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает Node->GetCompleteTagString()
```

<a id="sym-353156"></a>

## UVirtualProductionRolesSubsystem::AddRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 114 · function

```
bool UVirtualProductionRolesSubsystem::AddRole(const FString & RoleName)
```

AST · строки 114–119

```
116 Объявляет — const bool bResult = IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(RoleName, TEXT("VPRole"), DefaultVPRolesFileName);
117 Вызывает BroadcastRolesChanged()
118 Возвращает bResult
```

<a id="sym-353157"></a>

## UVirtualProductionRolesSubsystem::RemoveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 121 · function

```
bool UVirtualProductionRolesSubsystem::RemoveRole(const FString & RoleName)
```

AST · строки 121–130

```
123 Объявляет — bool bResult = false;
124 Если (const TSharedPtr<FGameplayTagNode> Node = UGameplayTagsManager::Get().FindTagNode(*RoleName))
126   Записывает в bResult значение IGameplayTagsEditorModule::Get().DeleteTagFromINI(Node)
127   Вызывает BroadcastRolesChanged()
129 Возвращает bResult
```

<a id="sym-353158"></a>

## UVirtualProductionRolesSubsystem::IsUsingCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 134 · function

```
bool UVirtualProductionRolesSubsystem::IsUsingCommandLineRoles() const
```

AST · строки 134–137

```
136 Возвращает bUseCommandLineRoles
```

<a id="sym-353159"></a>

## UVirtualProductionRolesSubsystem::HasCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 139 · function

```
bool UVirtualProductionRolesSubsystem::HasCommandLineRoles() const
```

AST · строки 139–142

```
141 Возвращает bHasCommandLineRoles
```

<a id="sym-353160"></a>

## UVirtualProductionRolesSubsystem::UseCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 144 · function

```
void UVirtualProductionRolesSubsystem::UseCommandLineRoles(bool bInUseCommandLineRoles)
```

AST · строки 144–151

```
146 Если (bHasCommandLineRoles)
148   Записывает в bUseCommandLineRoles значение bInUseCommandLineRoles
149   Вызывает BroadcastRolesChanged()
```

<a id="sym-353161"></a>

## UVirtualProductionRolesSubsystem::GetRoleSources

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 153 · function

```
const TSet<FName> & UVirtualProductionRolesSubsystem::GetRoleSources() const
```

Границы Ctags · строки 153–156

```
155 Возвращает GetDefault<UVPRolesUserSettings>()->RoleSources
```

<a id="sym-353162"></a>

## UVirtualProductionRolesSubsystem::GetDefaultRoleSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 158 · function

```
FName UVirtualProductionRolesSubsystem::GetDefaultRoleSource() const
```

AST · строки 158–161

```
160 Возвращает DefaultVPRolesFileName
```

<a id="sym-353163"></a>

## UVirtualProductionRolesSubsystem::HasActiveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 163 · function

```
bool UVirtualProductionRolesSubsystem::HasActiveRole(const FGameplayTag & Role) const
```

AST · строки 163–166

```
165 Возвращает GetRolesContainer_Private().HasTag(Role)
```

<a id="sym-353164"></a>

## UVirtualProductionRolesSubsystem::ImportCurrentRolesFromDeprecatedSetting

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 168 · function

```
void UVirtualProductionRolesSubsystem::ImportCurrentRolesFromDeprecatedSetting()
```

AST · строки 168–174

```
170 Объявляет — UVPSettings* DeprecatedSettings = GetMutableDefault<UVPSettings>();
171 Вызывает GetMutableDefault<UVPRolesUserSettings>()->Roles.AppendTags(DeprecatedSettings->Roles)
172 Вызывает DeprecatedSettings->Roles.Reset()
173 Вызывает DeprecatedSettings->SaveConfig()
```

<a id="sym-353165"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainer_Private

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 176 · function

```
const FGameplayTagContainer & UVirtualProductionRolesSubsystem::GetRolesContainer_Private() const
```

Границы Ctags · строки 176–184

```
178 Если (bUseCommandLineRoles)
180   Возвращает *CommandLineRoles
183 Возвращает GetMutableDefault<UVPRolesUserSettings>()->Roles
```

<a id="sym-353166"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainerFallback

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 186 · function

```
const FGameplayTagContainer & UVirtualProductionRolesSubsystem::GetRolesContainerFallback()
```

Границы Ctags · строки 186–190

```
188 Объявляет — static const FGameplayTagContainer FallbackGetterContainer;
189 Возвращает FallbackGetterContainer
```

<a id="sym-353167"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainerPtr

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 192 · function

```
FGameplayTagContainer * UVirtualProductionRolesSubsystem::GetRolesContainerPtr(EGetRolesPtrSource Source)
```

AST · строки 192–202

```
194 Если (Source == EGetRolesPtrSource::Settings)
196   Возвращает &GetMutableDefault<UVPRolesUserSettings>()->Roles
198 Иначе
200   Возвращает CommandLineRoles.Get()
```

<a id="sym-353168"></a>

## UVirtualProductionRolesSubsystem::ImportRoleSourcesFromVPSettings

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 204 · function

```
void UVirtualProductionRolesSubsystem::ImportRoleSourcesFromVPSettings()
```

AST · строки 204–221

```
206 Ветка препроцессора — #if WITH_EDITOR
207   Объявляет — const UVPSettings* VPSettings = GetDefault<UVPSettings>();
208   Перебор — for (const FGameplayTag& Tag : VPSettings->Roles)
210     Объявляет — FString DevComment;
211     Объявляет — FName TagSource;
212     Объявляет — bool bIsTagExplicit;
213     Объявляет — bool bIsRestrictedTag;
214     Объявляет — bool bAllowNonRestrictedChildren;
215     Если (UGameplayTagsManager::Get().GetTagEditorData(Tag.GetTagName(), DevComment, TagSource, bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren))
217       Вызывает AddRoleSource(TagSource)
```

<a id="sym-353169"></a>

## UVirtualProductionRolesSubsystem::ImportCurrentRolesFromCommandLine

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 223 · function

```
bool UVirtualProductionRolesSubsystem::ImportCurrentRolesFromCommandLine()
```

AST · строки 223–250

```
225 Объявляет — FString ComandlineRoles;
227 Если (FParse::Value(FCommandLine::Get(), TEXT("-VPRole="), ComandlineRoles))
229   Записывает в bHasCommandLineRoles значение true
230   Записывает в bUseCommandLineRoles значение true
232   Объявляет — TArray<FString> RoleList;
233   Вызывает ComandlineRoles.ParseIntoArray(RoleList, TEXT("|"), true)
235   Перебор — for (const FString& Role : RoleList)
237     Объявляет — FGameplayTag Tag = FGameplayTag::RequestGameplayTag(*Role, false);
238     Если (Tag.IsValid())
240       Вызывает CommandLineRoles->AddTag(Tag)
242     Иначе
244       Вызывает UE_LOGF(LogVPRoles, Error, "Role %ls doesn't exist.", *Role)
247   Возвращает true
249 Возвращает false
```

<a id="sym-353170"></a>

## UVirtualProductionRolesSubsystem::BroadcastRolesChanged

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 252 · function

```
void UVirtualProductionRolesSubsystem::BroadcastRolesChanged() const
```

AST с фрагментами · строки 252–274

```
254 Ветка препроцессора — #if WITH_EDITOR
255   Записывает в GetMutableDefault<UVPRolesUserSettings>()->CachedRoles значение GetAllRoles()
257   Если (GEditor)
260     Вызывает GetMutableDefault<UVPRolesUserSettings>()->SaveConfig()
264 Объявляет — const TArray<FString> Roles = GetActiveRoles();
265 Вызывает OnRolesChangedNative.Broadcast(Roles)
266 Вызывает OnRolesChangedBP.Broadcast(Roles)
268 Ветка препроцессора — #if WITH_EDITOR
269   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Trigger a broadcast on the old system. GetMutableDefault<UVPSettings>()->OnRolesChanged.Broadcast();
272   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-353171"></a>

## UVirtualProductionRolesSubsystem::AddRoleSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Private/VPRolesSubsystem.cpp, строка 276 · function

```
void UVirtualProductionRolesSubsystem::AddRoleSource(FName TagSource)
```

AST · строки 276–279

```
278 Вызывает GetMutableDefault<UVPRolesUserSettings>()->RoleSources.Add(TagSource)
```

<a id="sym-353172"></a>

## UVirtualProductionRolesSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 25 · prototype

```
UVirtualProductionRolesSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnRolesChanged,const TArray<FString> &,EnabledRoles)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRolesChanged,const TArray<FString> &,EnabledRoles). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-353173"></a>

## UVirtualProductionRolesSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 26 · prototype

```
UVirtualProductionRolesSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRolesChangedNative,const TArray<FString> &)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRolesChangedNative,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-353174"></a>

## UVirtualProductionRolesSubsystem::Initialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 30 · prototype

```
void UVirtualProductionRolesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0354.md#sym-353146)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-353175"></a>

## UVirtualProductionRolesSubsystem::Deinitialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 31 · prototype

```
void UVirtualProductionRolesSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0354.md#sym-353147)

<a id="sym-353176"></a>

## UVirtualProductionRolesSubsystem::GetActiveRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 39 · prototype

```
TArray<FString> UVirtualProductionRolesSubsystem::GetActiveRoles() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353148)

Комментарий исходника

```
Get the currently active Virtual Production roles.
@return The names of the current virtual production roles.
```

<a id="sym-353177"></a>

## UVirtualProductionRolesSubsystem::HasActiveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 45 · prototype

```
bool UVirtualProductionRolesSubsystem::HasActiveRole(const FString & Role) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353150)

Комментарий исходника

```
@return Whether a role is currently active.
```

<a id="sym-353178"></a>

## UVirtualProductionRolesSubsystem::GetActiveRolesString

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 51 · prototype

```
FString UVirtualProductionRolesSubsystem::GetActiveRolesString() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353151)

Комментарий исходника

```
@return the currently active Virtual Production roles as a comma separated string representation.
```

<a id="sym-353179"></a>

## UVirtualProductionRolesSubsystem::SetActiveRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 60 · prototype

```
void UVirtualProductionRolesSubsystem::SetActiveRoles(const TArray<FString> & Roles)
```

[Разбор связанной реализации](symbols-0354.md#sym-353152)

Комментарий исходника

```
Set the current Virtual Production roles.
@param Roles the list of roles to set as active.
@note The roles must already have been added either through the UI or through AddRole.
@note This will clear the previous current roles.
```

<a id="sym-353180"></a>

## UVirtualProductionRolesSubsystem::GetAllRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 67 · prototype

```
TArray<FString> UVirtualProductionRolesSubsystem::GetAllRoles() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353153)

Комментарий исходника

```
Get all available roles that can be set as current.
@return The available roles.
```

<a id="sym-353181"></a>

## UVirtualProductionRolesSubsystem::AddRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 77 · prototype

```
bool UVirtualProductionRolesSubsystem::AddRole(const FString & RoleName)
```

[Разбор связанной реализации](symbols-0354.md#sym-353156)

Комментарий исходника

```
Add a new virtual production role.
@param RoleName the name of the role to add.
@return Whether the operation succeeded.
@note This will attempt to modify the underlying VProles.ini file so it must be checked out or made writable or the operation will fail.
```

<a id="sym-353182"></a>

## UVirtualProductionRolesSubsystem::RemoveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 86 · prototype

```
bool UVirtualProductionRolesSubsystem::RemoveRole(const FString & RoleName)
```

[Разбор связанной реализации](symbols-0354.md#sym-353157)

Комментарий исходника

```
Remove a virtual production role.
@param RoleName the name of the role to remove.
@return Whether the operation succeeded.
@note This will attempt to modify the underlying VProles.ini file so it must be checked out or made writable or the operation will fail.
```

<a id="sym-353183"></a>

## UVirtualProductionRolesSubsystem::OnRolesChanged

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 92 · function

```
FOnRolesChangedNative & UVirtualProductionRolesSubsystem::OnRolesChanged()
```

Границы Ctags · строки 92–95

```
94 Возвращает OnRolesChangedNative
```

<a id="sym-353184"></a>

## UVirtualProductionRolesSubsystem::IsUsingCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 100 · prototype

```
bool UVirtualProductionRolesSubsystem::IsUsingCommandLineRoles() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353158)

Комментарий исходника

```
@return Whether we are using the roles passed in command line if any.
```

<a id="sym-353185"></a>

## UVirtualProductionRolesSubsystem::HasCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 105 · prototype

```
bool UVirtualProductionRolesSubsystem::HasCommandLineRoles() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353159)

Комментарий исходника

```
@return Whether roles were passed through the command line.
```

<a id="sym-353186"></a>

## UVirtualProductionRolesSubsystem::UseCommandLineRoles

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 110 · prototype

```
void UVirtualProductionRolesSubsystem::UseCommandLineRoles(bool bUseCommandLineRoles)
```

[Разбор связанной реализации](symbols-0354.md#sym-353160)

Комментарий исходника

```
Set whether the command line roles should be used if any were specified.
```

<a id="sym-353187"></a>

## UVirtualProductionRolesSubsystem::GetRoleSources

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 115 · prototype

```
const TSet<FName> & UVirtualProductionRolesSubsystem::GetRoleSources() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353161)

Комментарий исходника

```
@return The list of sources that provide VP roles.
```

<a id="sym-353188"></a>

## UVirtualProductionRolesSubsystem::GetDefaultRoleSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 120 · prototype

```
FName UVirtualProductionRolesSubsystem::GetDefaultRoleSource() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353162)

Комментарий исходника

```
@return The name of the default VP role ini file.
```

<a id="sym-353189"></a>

## UVirtualProductionRolesSubsystem::HasActiveRole

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 125 · prototype

```
bool UVirtualProductionRolesSubsystem::HasActiveRole(const FGameplayTag & Role) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353163)

Комментарий исходника

```
@return Whether a role is currently active.
```

<a id="sym-353190"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainer_Private

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 131 · prototype

```
const FGameplayTagContainer & UVirtualProductionRolesSubsystem::GetRolesContainer_Private() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353165)

Комментарий исходника

```
Get the roles container, either from the command line or from the VP Roles settings.
@note New code should not use this method, it is only provided for backwards compatibility.
```

<a id="sym-353191"></a>

## UVirtualProductionRolesSubsystem::BroadcastRolesChanged

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 141 · prototype

```
void UVirtualProductionRolesSubsystem::BroadcastRolesChanged() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353170)

Комментарий исходника

```
Save roles to the VP Role config file and trigger a broadcast on the OnRolesChanged delegates.
```

<a id="sym-353192"></a>

## UVirtualProductionRolesSubsystem::AddRoleSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 143 · prototype

```
void UVirtualProductionRolesSubsystem::AddRoleSource(FName TagSource)
```

[Разбор связанной реализации](symbols-0354.md#sym-353171)

Комментарий исходника

```
Add a role source to the VP Roles settings. Used to keep track of which config files provided VP Roles.
```

<a id="sym-353193"></a>

## UVirtualProductionRolesSubsystem::ImportCurrentRolesFromCommandLine

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 145 · prototype

```
bool UVirtualProductionRolesSubsystem::ImportCurrentRolesFromCommandLine()
```

[Разбор связанной реализации](symbols-0354.md#sym-353169)

Комментарий исходника

```
Parses command line roles.
```

<a id="sym-353194"></a>

## UVirtualProductionRolesSubsystem::ImportCurrentRolesFromDeprecatedSetting

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 147 · prototype

```
void UVirtualProductionRolesSubsystem::ImportCurrentRolesFromDeprecatedSetting()
```

[Разбор связанной реализации](symbols-0354.md#sym-353164)

Комментарий исходника

```
Imports VP Roles from the VP Settings.
```

<a id="sym-353195"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainerFallback

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 149 · prototype

```
const FGameplayTagContainer & UVirtualProductionRolesSubsystem::GetRolesContainerFallback()
```

[Разбор связанной реализации](symbols-0354.md#sym-353166)

Комментарий исходника

```
Fallback handler that returns an empty tag container.
```

<a id="sym-353196"></a>

## UVirtualProductionRolesSubsystem::GetRolesContainerPtr

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 156 · prototype

```
FGameplayTagContainer * UVirtualProductionRolesSubsystem::GetRolesContainerPtr(EGetRolesPtrSource Source)
```

[Разбор связанной реализации](symbols-0354.md#sym-353167)

Комментарий исходника

```
Get a pointer to the roles gameplay tag container
```

<a id="sym-353197"></a>

## UVirtualProductionRolesSubsystem::ImportRoleSourcesFromVPSettings

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRoles/Public/VPRolesSubsystem.h, строка 158 · prototype

```
void UVirtualProductionRolesSubsystem::ImportRoleSourcesFromVPSettings()
```

[Разбор связанной реализации](symbols-0354.md#sym-353168)

Комментарий исходника

```
Gather all gameplay tag sources from the tags that were imported from the VP settings.
```

<a id="sym-353198"></a>

## UE::Private::VPRolesEditor::OnFilterTag

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 30 · function

```
SGameplayTagWidget::ETagFilterResult UE::Private::VPRolesEditor::OnFilterTag(const TSharedPtr<FGameplayTagNode> & InGameplayTagNode)
```

AST · строки 30–53

```
32 Если (GEngine)
34   Объявляет — const TSet<FName>& TagSources = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>()->GetRoleSources();
36   Объявляет — FString DevComment;
37   Объявляет — FName TagSource;
38   Объявляет — bool bIsExplicit = false;
39   Объявляет — bool bIsRestricted = false;
40   Объявляет — bool bAllowNonRestrictedChildren = false;
42   Объявляет — static const FString VPRoleComment = TEXT("VPRole");
44   Вызывает UGameplayTagsManager::Get().GetTagEditorData(InGameplayTagNode->GetCompleteTagName(), DevComment, TagSource, bIsExplicit, bIsRestricted, bAllowNonRestrictedChildren)
46   Если ((TagSources.Contains(TagSource) || DevComment == VPRoleComment))
48     Возвращает SGameplayTagWidget::ETagFilterResult::IncludeTag
52 Возвращает SGameplayTagWidget::ETagFilterResult::ExcludeTag
```

<a id="sym-353199"></a>

## FVPRolesEditorModule::StartupModule

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 57 · function

```
void FVPRolesEditorModule::StartupModule()
```

AST · строки 57–61

```
59 Вызывает FVPRolesEditorStyle::Initialize()
60 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FVPRolesEditorModule::ExtendLevelEditorToolbar)
```

<a id="sym-353200"></a>

## FVPRolesEditorModule::ShutdownModule

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 63 · function

```
void FVPRolesEditorModule::ShutdownModule()
```

AST · строки 63–67

```
65 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
66 Вызывает FVPRolesEditorStyle::Shutdown()
```

<a id="sym-353201"></a>

## FVPRolesEditorModule::ExtendLevelEditorToolbar

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 69 · function

```
void FVPRolesEditorModule::ExtendLevelEditorToolbar()
```

AST · строки 69–91

```
71 Если (UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>())
73   Если (UGameplayTagsSettings* GameplayTagsSettings = GetMutableDefault<UGameplayTagsSettings>())
75     Записывает в GameplayTagsSettings->ImportTagsFromConfig значение true
78   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
80   Объявляет — FToolMenuEntry VPRolesEntry = FToolMenuEntry::InitComboButton( "VPRolesMenu", FUIAction(), FOnGetContent::CreateRaw(this, &FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu), LOCTEXT("LevelEditorToolbarVPRolesButtonLabel", "VP Roles"), LOCTEXT("LevelEditorToolbarVPRolesButtonTooltip", "Edit VP Roles"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Role"));
88   Записывает в VPRolesEntry.StyleNameOverride значение "CalloutToolbar"
89   Вызывает Menu->FindOrAddSection("VPRoles").AddEntry(VPRolesEntry)
```

<a id="sym-353202"></a>

## FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 93 · function

```
TSharedRef<SWidget> FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu()
```

AST · строки 93–147

```
95 Записывает в bShowAddRoleTextBox значение false
96 Объявляет — UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
97 Если (!RolesSubsystem)
99   Возвращает SNullWidget::NullWidget
102 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
103 Объявляет — TSharedPtr<FUICommandList> CommandBindings = LevelEditorModule.GetGlobalLevelEditorActions();
105 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = false;
106 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, CommandBindings);
108 Объявляет — constexpr bool bNoIndent = false;
109 Объявляет — constexpr bool bSearchable = false;
110 Объявляет — static const FName NoExtensionHook = NAME_None;
113 Вызывает MenuBuilder.BeginSection(NoExtensionHook, LOCTEXT("ModifyRolesSection", "Modify Roles"))
114 Объявляет — FMenuEntryParams MenuEntryParams;
116 Объявляет — FUIAction AddRoleAction;
117 Записывает в AddRoleAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { if (TSharedPtr<SWidget> AddRoleWidget = AddRoleEditableBoxWeakPtr.Pin()) { bShowAddRoleTextBox = true; FSlateApplication::Get().SetKeyboardFocus(AddRoleWidget); } return; })
127 Записывает в AddRoleAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([this, RolesSubsystem]() { return !bShowAddRoleTextBox && !RolesSubsystem->IsUsingCommandLineRoles(); })
132 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AddRoleEntry", "Add Role"), LOCTEXT("AddRoleToolTip", "Add a new virtual production role."), FSlateIcon(FVPRolesEditorStyle::Get().GetStyleSetName(), "VPRolesEditor.AddRole"), AddRoleAction)
137 Вызывает MenuBuilder.EndSection()
141 Вызывает MenuBuilder.BeginSection(NoExtensionHook, LOCTEXT("RolesSection", "Roles"))
142 Вызывает MenuBuilder.AddWidget(GenerateGameplayTagWidget(), FText::GetEmpty(), bNoIndent, bSearchable)
143 Вызывает MenuBuilder.EndSection()
146 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-353203"></a>

## FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu::__anon570271fe0102

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 118 · function

```
FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu::__anon570271fe0102()
```

Лямбда AST · строки 118–125

```
117 Захват лямбды — [this]
119 Если (TSharedPtr<SWidget> AddRoleWidget = AddRoleEditableBoxWeakPtr.Pin())
121   Записывает в bShowAddRoleTextBox значение true
122   Вызывает FSlateApplication::Get().SetKeyboardFocus(AddRoleWidget)
124 Завершает вызов без значения
```

<a id="sym-353204"></a>

## FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu::__anon570271fe0202

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 128 · function

```
FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu::__anon570271fe0202()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this, RolesSubsystem]
129 Возвращает !bShowAddRoleTextBox && !RolesSubsystem->IsUsingCommandLineRoles()
```

<a id="sym-353205"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 149 · function

```
TSharedRef<SWidget> FVPRolesEditorModule::GenerateGameplayTagWidget()
```

AST · строки 149–287

```
151 Объявляет — UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
152 Если (!RolesSubsystem)
154   Возвращает SNullWidget::NullWidget
157 Если (DefaultTagSourceConfigName.IsEmpty())
159   Записывает в DefaultTagSourceConfigName значение RolesSubsystem->GetDefaultRoleSource().ToString()
162 Объявляет — static FSlateColorBrush TransparentBrush{ FLinearColor::Transparent };
164 Объявляет — TArray<SGameplayTagWidget::FEditableGameplayTagContainerDatum> EditableContainers;
165 Объявляет — FGameplayTagContainer* ContainerPtr = RolesSubsystem->GetRolesContainerPtr(UVirtualProductionRolesSubsystem::EGetRolesPtrSource::Settings);
166 Вызывает EditableContainers.Emplace(nullptr, ContainerPtr)
168 Объявляет — TArray<SGameplayTagWidget::FEditableGameplayTagContainerDatum> CommandLineEditableContainers;
169 Объявляет — FGameplayTagContainer* CommandLineContainerPtr = RolesSubsystem->GetRolesContainerPtr(UVirtualProductionRolesSubsystem::EGetRolesPtrSource::CommandLine);
170 Вызывает CommandLineEditableContainers.Emplace(nullptr, CommandLineContainerPtr)
172 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(8.f, 0.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.f) .AutoHeight() [ SNew(SBorder) .Visibility_Lambda([RolesSubsystem]() { return RolesSubsystem->HasCommandLineRoles() ? EVisibility::Visible : EVisibility::Collapsed; }) .Padding(FMargin(6.f, 4.f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([RolesSubsystem](){ return RolesSubsystem->IsUsingCommandLineRoles() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([RolesSubsystem, this](ECheckBoxState CheckBoxState) { RolesSubsystem->UseCommandLineRoles(CheckBoxState == ECheckBoxState::Checked ? true : false); }) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("UseCommandLineRolesLabel", "Use command line roles")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda( [RolesSubsystem, this](){ return !bShowAddRoleTextBox || RolesSubsystem->IsUsingCommandLineRoles() ? EVisibility::Collapsed : EVisibility::Visible; }) +SHorizontalBox::Slot() .AutoWidth() [ // To match the padding of the gameplay tag list. SNew(SImage) .Image(FAppStyle::GetBrush("TreeArrow_Collapsed")) .Visibility(EVisibility::Hidden) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsEnabled(false) ] +SHorizontalBox::Slot() .Padding(0.f) [ SAssignNew(AddRoleEditableBoxWeakPtr, SEditableTextBox) .IsReadOnly_Lambda([RolesSubsystem](){ return RolesSubsystem->IsUsingCommandLineRoles(); }) .ClearKeyboardFocusOnCommit(false) .HintText(LOCTEXT("GameplayTagWidget_AddRole", "Add Role")) .OnTextChanged_Raw(this, &FVPRolesEditorModule::OnAddTagTextChanged) .OnTextCommitted_Raw( this, &FVPRolesEditorModule::OnSubmitNewTag) ] ] + SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SNew(SBox) .MinDesiredWidth(200.f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([RolesSubsystem]() { return RolesSubsystem->IsUsingCommandLineRoles() ? 1 : 0; }) +SWidgetSwitcher::Slot() [ SNew(SGameplayTagWidget, EditableContainers) .Padding(0.f) .OnFilterTag_Static(&UE::Private::VPRolesEditor::OnFilterTag) .ForceHideAddNewTag(true) .ForceHideAddNewTagSource(true) .ForceHideTagTreeControls(true) .GameplayTagUIMode(EGameplayTagUIMode::HybridMode) .MaxHeight(0) // Height of 0 means the height is not limited. .BackgroundBrush(&TransparentBrush) .TagTreeViewBackgroundBrush(&TransparentBrush) .OnTagChanged_Lambda([RolesSubsystem]{ RolesSubsystem->BroadcastRolesChanged(); }) ] +SWidgetSwitcher::Slot() [ SNew(SGameplayTagWidget, CommandLineEditableContainers) .Padding(0.f) .OnFilterTag_Static(&UE::Private::VPRolesEditor::OnFilterTag) .ForceHideAddNewTag(true) .ForceHideAddNewTagSource(true) .ForceHideTagTreeControls(true) .GameplayTagUIMode(EGameplayTagUIMode::SelectionMode) .MaxHeight(0) // Height of 0 means the height is not limited. .BackgroundBrush(&TransparentBrush) .TagTreeViewBackgroundBrush(&TransparentBrush) .ReadOnly(true) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSettingsEditorCheckoutNotice) .Visibility_Raw(this, &FVPRolesEditorModule::DetermineFileWatcherWidgetVisibility) .ConfigFilePath(RolesSubsystem->GetDefaultRoleSource().ToString()) ] ]
```

<a id="sym-353206"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0302

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 182 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0302()
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [RolesSubsystem]
182 Возвращает RolesSubsystem->HasCommandLineRoles() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-353207"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0402

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 192 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0402()
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [RolesSubsystem]
192 Возвращает RolesSubsystem->IsUsingCommandLineRoles() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-353208"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0502

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 194 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0502(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [RolesSubsystem, this]
195 Вызывает RolesSubsystem->UseCommandLineRoles(CheckBoxState == ECheckBoxState::Checked ? true : false)
```

<a id="sym-353209"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0602

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 211 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0602()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [RolesSubsystem, this]
211 Возвращает !bShowAddRoleTextBox || RolesSubsystem->IsUsingCommandLineRoles() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-353210"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0702

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 230 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0702()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [RolesSubsystem]
230 Возвращает RolesSubsystem->IsUsingCommandLineRoles()
```

<a id="sym-353211"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0802

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 246 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0802()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [RolesSubsystem]
247 Возвращает RolesSubsystem->IsUsingCommandLineRoles() ? 1 : 0
```

<a id="sym-353212"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0902

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 261 · function

```
FVPRolesEditorModule::GenerateGameplayTagWidget::__anon570271fe0902
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [RolesSubsystem]
261 Вызывает RolesSubsystem->BroadcastRolesChanged()
```

<a id="sym-353213"></a>

## FVPRolesEditorModule::OnAddTagTextChanged

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 289 · function

```
void FVPRolesEditorModule::OnAddTagTextChanged(const FText & Text)
```

AST · строки 289–312

```
291 Если (const TSharedPtr<SEditableTextBox> AddTagEditableBox = AddRoleEditableBoxWeakPtr.Pin())
293   Объявляет — const FString TagName = Text.ToString();
294   Объявляет — FText ErrorMsg;
296   Если (Text.IsEmpty())
298     Вызывает AddTagEditableBox->SetError(FText::GetEmpty())
299     Завершает вызов без значения
302   Если (!UGameplayTagsManager::Get().IsValidGameplayTagString(TagName, &ErrorMsg))
304     Объявляет — FText MessageTitle(LOCTEXT("InvalidTag", "Invalid Tag"));
305     Вызывает AddTagEditableBox->SetError(ErrorMsg)
307   Иначе
309     Вызывает AddTagEditableBox->SetError(FText::GetEmpty())
```

<a id="sym-353214"></a>

## FVPRolesEditorModule::DetermineFileWatcherWidgetVisibility

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 314 · function

```
EVisibility FVPRolesEditorModule::DetermineFileWatcherWidgetVisibility() const
```

AST · строки 314–317

```
316 Возвращает CanModifyTagSource() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-353215"></a>

## FVPRolesEditorModule::CanModifyTagSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 319 · function

```
bool FVPRolesEditorModule::CanModifyTagSource() const
```

AST · строки 319–330

```
321 Если (!DefaultTagSourceConfigName.IsEmpty())
323   Возвращает !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*DefaultTagSourceConfigName)
325 Иначе
327   Вызывает ensureMsgf(false, TEXT("File %s should already exist."), *DefaultTagSourceConfigName)
328   Возвращает false
```

<a id="sym-353216"></a>

## FVPRolesEditorModule::OnSubmitNewTag

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorModule.cpp, строка 332 · function

```
void FVPRolesEditorModule::OnSubmitNewTag(const FText & CommittedText,ETextCommit::Type CommitType)
```

AST · строки 332–413

```
334 Если (!GEngine)
336   Завершает вызов без значения
339 Объявляет — const TSharedPtr<SEditableTextBox> AddTagEditableBox = AddRoleEditableBoxWeakPtr.Pin();
340 Если (!AddTagEditableBox)
342   Завершает вызов без значения
345 Если (const UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>())
347   Если (CommitType == ETextCommit::Type::OnEnter)
349     Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
352     Если (Manager.ShouldImportTagsFromINI() == false)
354       Завершает вызов без значения
357     Объявляет — const FText TagNameAsText = CommittedText;
358     Объявляет — const FString TagName = TagNameAsText.ToString();
360     Если (TagName.IsEmpty())
362       Завершает вызов без значения
365     Если (DefaultTagSourceConfigName.IsEmpty())
367       Завершает вызов без значения
372     Объявляет — FText ErrorMsg;
373     Если (!Manager.IsValidGameplayTagString(TagName, &ErrorMsg))
375       Вызывает AddTagEditableBox->SetError(ErrorMsg)
376       Завершает вызов без значения
379     Объявляет — bool bCanAddTag = false;
380     Если (!CanModifyTagSource())
382       Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SaveAsDefaultsIsReadOnlyMessage", "The ini file for these settings is not currently writable. Would you like to make it writable?")) == EAppReturnType::Yes)
384         Записывает в bCanAddTag значение SettingsHelpers::MakeWritable(DefaultTagSourceConfigName, true)
387     Иначе
389       Записывает в bCanAddTag значение true
390       Вызывает AddTagEditableBox->SetText(FText::GetEmpty())
393     Если (bCanAddTag)
395       Если (IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(TagName, FString(), *DefaultTagSourceConfigName))
397         Если (TSharedPtr<FGameplayTagNode> Node = Manager.FindTagNode(*TagName))
399           Вызывает RolesSubsystem->BroadcastRolesChanged()
403       Записывает в bShowAddRoleTextBox значение false
407   Если (CommitType == ETextCommit::Type::OnUserMovedFocus)
409     Записывает в bShowAddRoleTextBox значение false
410     Вызывает AddTagEditableBox->SetText(FText::GetEmpty())
```

<a id="sym-353217"></a>

## FVPRolesEditorStyle::Initialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.cpp, строка 14 · function

```
void FVPRolesEditorStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-353218"></a>

## FVPRolesEditorStyle::Shutdown

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.cpp, строка 23 · function

```
void FVPRolesEditorStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-353219"></a>

## FVPRolesEditorStyle::GetStyleSetName

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.cpp, строка 30 · function

```
FName FVPRolesEditorStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName StyleSetName(TEXT("VPRolesEditorStyle"));
33 Возвращает StyleSetName
```

<a id="sym-353220"></a>

## FVPRolesEditorStyle::Create

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.cpp, строка 41 · function

```
TSharedRef<FSlateStyleSet> FVPRolesEditorStyle::Create()
```

AST · строки 41–51

```
43 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>(FVPRolesEditorStyle::GetStyleSetName());
44 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("VirtualProductionUtilities")->GetBaseDir() / TEXT("Resources"))
46 Объявляет — FSlateBrush AddRoleBrush = *FAppStyle::Get().GetBrush("Icons.Plus");
47 Записывает в AddRoleBrush.TintColor значение FStyleColors::AccentGreen
49 Вызывает Style->Set("VPRolesEditor.AddRole", new FSlateBrush(AddRoleBrush))
50 Возвращает Style
```

<a id="sym-353221"></a>

## FVPRolesEditorStyle::Get

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.cpp, строка 53 · function

```
const ISlateStyle & FVPRolesEditorStyle::Get()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static const FVPRolesEditorStyle Inst;
56 Возвращает *StyleInstance
```

<a id="sym-353222"></a>

## FVPRolesEditorStyle::Initialize

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.h, строка 12 · prototype

```
void FVPRolesEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0354.md#sym-353217)

Комментарий исходника

```
Initialize the style.
```

<a id="sym-353223"></a>

## FVPRolesEditorStyle::Shutdown

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.h, строка 14 · prototype

```
void FVPRolesEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0354.md#sym-353218)

Комментарий исходника

```
Unregister the style.
```

<a id="sym-353224"></a>

## FVPRolesEditorStyle::Get

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.h, строка 16 · prototype

```
const ISlateStyle & FVPRolesEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0354.md#sym-353221)

Комментарий исходника

```
The Slate style set for VP Roles
```

<a id="sym-353225"></a>

## FVPRolesEditorStyle::GetStyleSetName

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.h, строка 18 · prototype

```
FName FVPRolesEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0354.md#sym-353219)

Комментарий исходника

```
Get the style set name.
```

<a id="sym-353226"></a>

## FVPRolesEditorStyle::Create

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Private/VPRolesEditorStyle.h, строка 22 · prototype

```
TSharedRef<class FSlateStyleSet> FVPRolesEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0354.md#sym-353220)

Комментарий исходника

```
Initializes the singleton and sets the buttons used by the vp roles widget.
```

<a id="sym-353227"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPRolesEditor,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353228"></a>

## FVPRolesEditorModule::StartupModule

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 18 · prototype

```
void FVPRolesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353199)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-353229"></a>

## FVPRolesEditorModule::ShutdownModule

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 19 · prototype

```
void FVPRolesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353200)

<a id="sym-353230"></a>

## FVPRolesEditorModule::ExtendLevelEditorToolbar

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 24 · prototype

```
void FVPRolesEditorModule::ExtendLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0354.md#sym-353201)

Комментарий исходника

```
Core delegate handler for extending the level editor toolbar.
```

<a id="sym-353231"></a>

## FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 27 · prototype

```
TSharedRef<SWidget> FVPRolesEditorModule::GenerateVPRolesLevelEditorToolbarMenu()
```

[Разбор связанной реализации](symbols-0354.md#sym-353202)

Комментарий исходника

```
Generates the toolbar button widget.
```

<a id="sym-353232"></a>

## FVPRolesEditorModule::GenerateGameplayTagWidget

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 30 · prototype

```
TSharedRef<SWidget> FVPRolesEditorModule::GenerateGameplayTagWidget()
```

[Разбор связанной реализации](symbols-0354.md#sym-353205)

Комментарий исходника

```
Generate the gameplay tag widget.
```

<a id="sym-353233"></a>

## FVPRolesEditorModule::OnSubmitNewTag

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 33 · prototype

```
void FVPRolesEditorModule::OnSubmitNewTag(const FText & CommittedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0354.md#sym-353216)

Комментарий исходника

```
Callback for when a new tag is added
```

<a id="sym-353234"></a>

## FVPRolesEditorModule::OnAddTagTextChanged

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 36 · prototype

```
void FVPRolesEditorModule::OnAddTagTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0354.md#sym-353213)

Комментарий исходника

```
Callback for when the add tag textbox's text changed.
```

<a id="sym-353235"></a>

## FVPRolesEditorModule::DetermineFileWatcherWidgetVisibility

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 39 · prototype

```
EVisibility FVPRolesEditorModule::DetermineFileWatcherWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353214)

Комментарий исходника

```
Whether the file watcher widget should be shown for the default tag source config file.
```

<a id="sym-353236"></a>

## FVPRolesEditorModule::CanModifyTagSource

Plugins/Experimental/VirtualProduction/VPRoles/Source/VPRolesEditor/Public/VPRolesEditorModule.h, строка 42 · prototype

```
bool FVPRolesEditorModule::CanModifyTagSource() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353215)

Комментарий исходника

```
Whether the default VP role tag source can be modified.
```

<a id="sym-353237"></a>

## UVPSettings::GetRoles

Plugins/Experimental/VirtualProduction/VPSettings/Source/Private/VPSettings.cpp, строка 5 · function

```
const FGameplayTagContainer & UVPSettings::GetRoles() const
```

Границы Ctags · строки 5–14

```
7 Объявляет — static const FGameplayTagContainer EmptyContainer;
8 Если (ensure(RolesGetter.IsBound()))
10   Возвращает RolesGetter.Execute()
13 Возвращает EmptyContainer
```

<a id="sym-353238"></a>

## UVPSettings::GetVPSettings

Plugins/Experimental/VirtualProduction/VPSettings/Source/Private/VPSettings.cpp, строка 16 · function

```
UVPSettings * UVPSettings::GetVPSettings()
```

AST · строки 16–19

```
18 Возвращает GetMutableDefault<UVPSettings>()
```

<a id="sym-353239"></a>

## UVPSettings::GetRoles

Plugins/Experimental/VirtualProduction/VPSettings/Source/Public/VPSettings.h, строка 20 · prototype

```
const FGameplayTagContainer & UVPSettings::GetRoles() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353237)

<a id="sym-353240"></a>

## UVPSettings::GetVPSettings

Plugins/Experimental/VirtualProduction/VPSettings/Source/Public/VPSettings.h, строка 47 · prototype

```
UVPSettings * UVPSettings::GetVPSettings()
```

[Разбор связанной реализации](symbols-0354.md#sym-353238)

<a id="sym-353241"></a>

## UVPSettings::DECLARE_DELEGATE_RetVal

Plugins/Experimental/VirtualProduction/VPSettings/Source/Public/VPSettings.h, строка 74 · prototype

```
UVPSettings::DECLARE_DELEGATE_RetVal(const FGameplayTagContainer &,FOnGetRoles)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (const FGameplayTagContainer &,FOnGetRoles). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-353242"></a>

## FVPBookmarkViewportData::FVPBookmarkViewportData

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 15 · function

```
FVPBookmarkViewportData::FVPBookmarkViewportData()
```

AST · строки 15–21

```
16 Инициализирует — : JumpToOffsetLocation(FVector::ZeroVector) , LookRotation(FRotator::ZeroRotator) , OrthoZoom(0.f) , bFlattenRotation(false)
20 Пустое тело функции.
```

<a id="sym-353243"></a>

## UVPBookmark::SetActive

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 24 · function

```
void UVPBookmark::SetActive(bool bInActive)
```

AST · строки 24–37

```
26 Если (bIsActive != bInActive)
28   Записывает в bIsActive значение bInActive
29   Если (AActor* OwnedActorPtr = OwnedActor.Get())
31     Если (OwnedActorPtr->GetClass()->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
33       Вызывает IVPBookmarkProvider::Execute_OnBookmarkActivation(OwnedActorPtr, this, bIsActive)
```

<a id="sym-353244"></a>

## UVPBookmark::GetBookmarkIndex

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 40 · function

```
int32 UVPBookmark::GetBookmarkIndex() const
```

AST · строки 40–52

```
42 Объявляет — int32 Result = INDEX_NONE;
43 Если (UWorld* World = GetWorld())
45   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
47     Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
48     Вызывает Bookmarks.Find(const_cast<UVPBookmark*>(this), Result)
51 Возвращает Result
```

<a id="sym-353245"></a>

## UVPBookmark::GetAssociatedBookmarkActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 55 · function

```
AActor * UVPBookmark::GetAssociatedBookmarkActor() const
```

Возвращает результат OwnedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает OwnedActor.Get()
```

<a id="sym-353246"></a>

## UVPBookmark::GetDisplayName

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 61 · function

```
FText UVPBookmark::GetDisplayName() const
```

AST · строки 61–67

```
63 Возвращает FText::Format(LOCTEXT("BookmarkDisplayNameFormat", "({0}) {1}") , FText::AsNumber(GetBookmarkIndex()) , FText::FromString(CreationContext.DisplayName) )
```

<a id="sym-353247"></a>

## UVPBookmark::PostInitProperties

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 70 · function

```
void UVPBookmark::PostInitProperties()
```

AST · строки 70–91

```
72 Вызывает Super::PostInitProperties()
74 Если (!HasAnyFlags(RF_ClassDefaultObject))
76   Ветка препроцессора — #if WITH_EDITOR
77     Если (GEngine)
80       Если (!OwnedActor.IsValid())
82         Записывает в OnLevelActorAddedHandle значение GEngine->OnLevelActorAdded().AddUObject(this, &UVPBookmark::OnLevelActorAdded)
85       Записывает в OnLevelActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddUObject(this, &UVPBookmark::OnLevelActorDeleted)
89   Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated().Broadcast(this)
```

<a id="sym-353248"></a>

## UVPBookmark::PostLoad

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 94 · function

```
void UVPBookmark::PostLoad()
```

AST · строки 94–106

```
96 Вызывает Super::PostLoad()
98 Если (!HasAnyFlags(RF_ClassDefaultObject))
101   Если (OwnedActor.IsNull())
103     Вызывает RemoveBookmark()
```

<a id="sym-353249"></a>

## UVPBookmark::BeginDestroy

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 109 · function

```
void UVPBookmark::BeginDestroy()
```

AST · строки 109–125

```
111 Если (!HasAnyFlags(RF_ClassDefaultObject))
113   Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed().Broadcast(this)
115   Ветка препроцессора — #if WITH_EDITOR
116     Если (GEngine)
118       Вызывает GEngine->OnLevelActorAdded().Remove(OnLevelActorAddedHandle)
119       Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
124 Вызывает Super::BeginDestroy()
```

<a id="sym-353250"></a>

## UVPBookmark::OnCleared

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 128 · function

```
void UVPBookmark::OnCleared()
```

AST · строки 128–156

```
130 Если (bIsActive)
132   Вызывает SetActive(false)
134 Если (AActor* OwnedActorPtr = OwnedActor.Get())
136   Если (!OwnedActorPtr->IsPendingKillPending() && !OwnedActorPtr->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
138     Если (UWorld* World = OwnedActorPtr->GetWorld())
140       Если (World->IsEditorWorld() && !World->IsPlayInEditor())
142         Вызывает World->EditorDestroyActor(OwnedActorPtr, true)
144       Иначе
146         Вызывает World->DestroyActor(OwnedActorPtr)
152 Если (!HasAnyFlags(RF_ClassDefaultObject))
154   Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared().Broadcast(this)
```

<a id="sym-353251"></a>

## UVPBookmark::BookmarkChanged

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 159 · function

```
void UVPBookmark::BookmarkChanged(AActor * OwnedActorPtr)
```

AST · строки 159–166

```
161 Вызывает check(OwnedActorPtr)
162 Если (OwnedActorPtr->GetClass()->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
164   Вызывает IVPBookmarkProvider::Execute_OnBookmarkChanged(OwnedActorPtr, this)
```

<a id="sym-353252"></a>

## UVPBookmark::RemoveBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 169 · function

```
void UVPBookmark::RemoveBookmark()
```

AST · строки 169–187

```
171 Если (UWorld* World = GetWorld())
173   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
175     Объявляет — int32 BookmarkIndex = INDEX_NONE;
176     Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
177     Если (Bookmarks.Find(const_cast<UVPBookmark*>(this), BookmarkIndex))
179       Вызывает WorldSettings->ClearBookmark(BookmarkIndex)
181     Иначе
183       Вызывает MarkAsGarbage()
```

<a id="sym-353253"></a>

## UVPBookmark::OnLevelActorAdded

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 190 · function

```
void UVPBookmark::OnLevelActorAdded(AActor * NewActor)
```

AST · строки 190–202

```
192 Ветка препроцессора — #if WITH_EDITOR
193   Если (NewActor == OwnedActor.Get())
195     Вызывает BookmarkChanged(NewActor)
197     Вызывает check(GEngine)
198     Вызывает GEngine->OnLevelActorAdded().Remove(OnLevelActorAddedHandle)
199     Вызывает OnLevelActorAddedHandle.Reset()
```

<a id="sym-353254"></a>

## UVPBookmark::OnLevelActorDeleted

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmark.cpp, строка 205 · function

```
void UVPBookmark::OnLevelActorDeleted(AActor * DeletedActor)
```

AST · строки 205–217

```
207 Ветка препроцессора — #if WITH_EDITOR
208   Если (DeletedActor == OwnedActor.Get())
210     Вызывает RemoveBookmark()
212     Вызывает check(GEngine)
213     Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
214     Вызывает OnLevelActorDeletedHandle.Reset()
```

<a id="sym-353255"></a>

## UVPBookmarkBlueprintLibrary::FindVPBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkBlueprintLibrary.cpp, строка 14 · function

```
UVPBookmark * UVPBookmarkBlueprintLibrary::FindVPBookmark(const AActor * Actor)
```

AST · строки 14–39

```
16 Объявляет — UVPBookmark* Result = nullptr;
17 Если (Actor)
19   Если (UWorld* World = Actor->GetWorld())
21     Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
23       Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
24       Перебор — for (UBookmarkBase* Base : Bookmarks)
26         Если (UVPBookmark* VPBookmark = Cast<UVPBookmark>(Base))
28           Если (VPBookmark->OwnedActor.Get() == Actor)
30             Записывает в Result значение VPBookmark
31             Выходит из ближайшего цикла или switch — break;
38 Возвращает Result
```

<a id="sym-353256"></a>

## UVPBookmarkBlueprintLibrary::GetAllVPBookmarkActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkBlueprintLibrary.cpp, строка 42 · function

```
void UVPBookmarkBlueprintLibrary::GetAllVPBookmarkActors(const UObject * WorldContextObject,TArray<AActor * > & OutActors)
```

AST · строки 42–69

```
44 Вызывает OutActors.Reset()
46 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
47 Если (World)
49   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
50   Если (WorldSettings != nullptr)
52     Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
53     Вызывает OutActors.Reset(Bookmarks.Num())
54     Перебор — for (UBookmarkBase* Base : Bookmarks)
56       Если (UVPBookmark* Bookmark = Cast<UVPBookmark>(Base))
58         Если (AActor* Actor = Bookmark->OwnedActor.Get())
60           Если (IsValid(Bookmark) && IsValid(Actor))
62             Вызывает OutActors.Add(Actor)
```

<a id="sym-353257"></a>

## UVPBookmarkBlueprintLibrary::GetAllVPBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkBlueprintLibrary.cpp, строка 72 · function

```
void UVPBookmarkBlueprintLibrary::GetAllVPBookmark(const UObject * WorldContextObject,TArray<UVPBookmark * > & OutBookmarks)
```

AST · строки 72–96

```
74 Вызывает OutBookmarks.Reset()
76 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
77 Если (World)
79   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
80   Если (WorldSettings != nullptr)
82     Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
83     Вызывает OutBookmarks.Reset(Bookmarks.Num())
84     Перебор — for (UBookmarkBase* Base : Bookmarks)
86       Если (UVPBookmark* Bookmark = Cast<UVPBookmark>(Base))
88         Если (IsValid(Bookmark))
90           Вызывает OutBookmarks.Add(Bookmark)
```

<a id="sym-353258"></a>

## UVPBookmarkBlueprintLibrary::CreateVPBookmarkName

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkBlueprintLibrary.cpp, строка 99 · function

```
bool UVPBookmarkBlueprintLibrary::CreateVPBookmarkName(AActor * Bookmark,const FString & FormatString,FString & GeneratedNumber,FString & GeneratedLetter)
```

AST · строки 99–154

```
101 Если (Bookmark == nullptr)
103   Вызывает UE_LOGF(LogVPBookmark, Error, "UVPBookmarkBlueprintLibrary::CreateVPBookmarkName - No actor provided")
104   Возвращает false
107 Если (!Bookmark->GetClass()->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
109   Вызывает UE_LOGF(LogVPBookmark, Warning, "UVPBookmarkBlueprintLibrary::CreateVPBookmarkName - Actor '%ls' doesn't implement IVPBookmarkProvider", *(Bookmark->GetClass()->GetName()))
110   Возвращает false
116 Объявляет — static const int32 InitialBookmarkIndex = 0;
117 Объявляет — static FString NoPlaceholders(FormatString);
118 Записывает в NoPlaceholders значение NoPlaceholders.Replace(TEXT("%l"), TEXT(""))
119 Записывает в NoPlaceholders значение NoPlaceholders.Replace(TEXT("%n"), TEXT(""))
120 Вызывает NoPlaceholders.RemoveSpacesInline()
122 Если (!NoPlaceholders.IsEmpty())
124   Объявляет — int32 HighestBookmarkIndex = InitialBookmarkIndex;
125   Объявляет — int32 NumBookmarks = 0;
128   Цикл — for (TActorIterator<AActor> It(Bookmark->GetWorld()); It; ++It)
130     Объявляет — const AActor* CurrentBookmark = *It;
131     Если (CurrentBookmark != Bookmark && CurrentBookmark->GetClass() == Bookmark->GetClass() && !CurrentBookmark->IsTemplate())
133       Операция — ++NumBookmarks
142   Записывает в GeneratedNumber значение *FString::FromInt(++NumBookmarks)
143   Записывает в GeneratedLetter значение *FString::Chr(NumBookmarks + 64)
144   Объявляет — FString NewLabel = FormatString.Replace(TEXT("%n"), *GeneratedNumber);
145   Записывает в NewLabel значение NewLabel.Replace(TEXT("%l"), *GeneratedLetter)
147   Ветка препроцессора — #if WITH_EDITOR
148     Вызывает Bookmark->SetActorLabel(NewLabel, false)
151   Возвращает true
153 Возвращает false
```

<a id="sym-353259"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkLifecycleDelegates.cpp, строка 6 · function

```
FVPBookmarkLifecycleDelegates::FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated()
```

Границы Ctags · строки 6–10

```
8 Объявляет — static FVPBookmarkLifecycleDelegate OnBookmarkCreated;
9 Возвращает OnBookmarkCreated
```

<a id="sym-353260"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkLifecycleDelegates.cpp, строка 13 · function

```
FVPBookmarkLifecycleDelegates::FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FVPBookmarkLifecycleDelegate OnBookmarkDestroyed;
16 Возвращает OnBookmarkDestroyed
```

<a id="sym-353261"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkLifecycleDelegates.cpp, строка 20 · function

```
FVPBookmarkLifecycleDelegates::FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FVPBookmarkLifecycleDelegate OnBookmarkCleared;
23 Возвращает OnBookmarkCleared
```

<a id="sym-353262"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogVPBookmark)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353263"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Private/VPBookmarkModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPBookmark,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353264"></a>

## IVPBookmarkProvider::OnBookmarkActivation

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/IVPBookmarkProvider.h, строка 26 · prototype

```
void IVPBookmarkProvider::OnBookmarkActivation(UVPBookmark * Bookmark,bool bActivate)
```

Явное объявление · строки 26–26

```
26 Событие IVPBookmarkProvider::OnBookmarkActivation допускает переопределение в Blueprint. Нативная точка реализации — OnBookmarkActivation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353265"></a>

## IVPBookmarkProvider::OnBookmarkChanged

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/IVPBookmarkProvider.h, строка 29 · prototype

```
void IVPBookmarkProvider::OnBookmarkChanged(UVPBookmark * Bookmark)
```

Явное объявление · строки 29–29

```
29 Событие IVPBookmarkProvider::OnBookmarkChanged допускает переопределение в Blueprint. Нативная точка реализации — OnBookmarkChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353266"></a>

## IVPBookmarkProvider::UpdateBookmarkSplineMeshIndicator

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/IVPBookmarkProvider.h, строка 32 · prototype

```
void IVPBookmarkProvider::UpdateBookmarkSplineMeshIndicator()
```

Явное объявление · строки 32–32

```
32 Событие IVPBookmarkProvider::UpdateBookmarkSplineMeshIndicator допускает переопределение в Blueprint. Нативная точка реализации — UpdateBookmarkSplineMeshIndicator_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353267"></a>

## IVPBookmarkProvider::HideBookmarkSplineMeshIndicator

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/IVPBookmarkProvider.h, строка 35 · prototype

```
void IVPBookmarkProvider::HideBookmarkSplineMeshIndicator()
```

Явное объявление · строки 35–35

```
35 Событие IVPBookmarkProvider::HideBookmarkSplineMeshIndicator допускает переопределение в Blueprint. Нативная точка реализации — HideBookmarkSplineMeshIndicator_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353268"></a>

## IVPBookmarkProvider::GenerateBookmarkName

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/IVPBookmarkProvider.h, строка 38 · prototype

```
void IVPBookmarkProvider::GenerateBookmarkName()
```

Явное объявление · строки 38–38

```
38 Событие IVPBookmarkProvider::GenerateBookmarkName допускает переопределение в Blueprint. Нативная точка реализации — GenerateBookmarkName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353269"></a>

## FVPBookmarkViewportData::FVPBookmarkViewportData

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 20 · prototype

```
FVPBookmarkViewportData::FVPBookmarkViewportData()
```

[Разбор связанной реализации](symbols-0354.md#sym-353242)

<a id="sym-353270"></a>

## UVPBookmark::IsActive

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 65 · function

```
bool UVPBookmark::IsActive() const
```

AST · строки 65–65

```
65 Возвращает bIsActive
```

<a id="sym-353271"></a>

## UVPBookmark::SetActive

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 67 · prototype

```
void UVPBookmark::SetActive(bool bInActive)
```

[Разбор связанной реализации](symbols-0354.md#sym-353243)

<a id="sym-353272"></a>

## UVPBookmark::GetBookmarkIndex

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 70 · prototype

```
int32 UVPBookmark::GetBookmarkIndex() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353244)

<a id="sym-353273"></a>

## UVPBookmark::GetAssociatedBookmarkActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 73 · prototype

```
AActor * UVPBookmark::GetAssociatedBookmarkActor() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353245)

<a id="sym-353274"></a>

## UVPBookmark::GetDisplayName

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 76 · prototype

```
FText UVPBookmark::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353246)

<a id="sym-353275"></a>

## UVPBookmark::PostInitProperties

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 81 · prototype

```
void UVPBookmark::PostInitProperties()
```

[Разбор связанной реализации](symbols-0354.md#sym-353247)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-353276"></a>

## UVPBookmark::PostLoad

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 82 · prototype

```
void UVPBookmark::PostLoad()
```

[Разбор связанной реализации](symbols-0354.md#sym-353248)

<a id="sym-353277"></a>

## UVPBookmark::BeginDestroy

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 83 · prototype

```
void UVPBookmark::BeginDestroy()
```

[Разбор связанной реализации](symbols-0354.md#sym-353249)

<a id="sym-353278"></a>

## UVPBookmark::OnCleared

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 87 · prototype

```
void UVPBookmark::OnCleared()
```

[Разбор связанной реализации](symbols-0354.md#sym-353250)

Комментарий исходника

```
~ Begin UBookmarkBase Interface
```

<a id="sym-353279"></a>

## UVPBookmark::BookmarkChanged

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 91 · prototype

```
void UVPBookmark::BookmarkChanged(AActor * OwnerPtr)
```

[Разбор связанной реализации](symbols-0354.md#sym-353251)

<a id="sym-353280"></a>

## UVPBookmark::RemoveBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 92 · prototype

```
void UVPBookmark::RemoveBookmark()
```

[Разбор связанной реализации](symbols-0354.md#sym-353252)

<a id="sym-353281"></a>

## UVPBookmark::OnLevelActorAdded

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 94 · prototype

```
void UVPBookmark::OnLevelActorAdded(AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353253)

<a id="sym-353282"></a>

## UVPBookmark::OnLevelActorDeleted

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmark.h, строка 95 · prototype

```
void UVPBookmark::OnLevelActorDeleted(AActor * DeletedActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353254)

<a id="sym-353283"></a>

## UVPBookmarkBlueprintLibrary::FindVPBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkBlueprintLibrary.h, строка 21 · prototype

```
UVPBookmark * UVPBookmarkBlueprintLibrary::FindVPBookmark(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353255)

<a id="sym-353284"></a>

## UVPBookmarkBlueprintLibrary::GetAllVPBookmarkActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkBlueprintLibrary.h, строка 24 · prototype

```
void UVPBookmarkBlueprintLibrary::GetAllVPBookmarkActors(const UObject * WorldContextObject,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0354.md#sym-353256)

<a id="sym-353285"></a>

## UVPBookmarkBlueprintLibrary::GetAllVPBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkBlueprintLibrary.h, строка 27 · prototype

```
void UVPBookmarkBlueprintLibrary::GetAllVPBookmark(const UObject * WorldContextObject,TArray<UVPBookmark * > & OutBookmarks)
```

[Разбор связанной реализации](symbols-0354.md#sym-353257)

<a id="sym-353286"></a>

## UVPBookmarkBlueprintLibrary::CreateVPBookmarkName

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkBlueprintLibrary.h, строка 30 · prototype

```
bool UVPBookmarkBlueprintLibrary::CreateVPBookmarkName(AActor * Bookmark,const FString & FormatString,FString & GeneratedNumber,FString & GeneratedLetter)
```

[Разбор связанной реализации](symbols-0354.md#sym-353258)

<a id="sym-353287"></a>

## FVPBookmarkLifecycleDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkLifecycleDelegates.h, строка 14 · prototype

```
FVPBookmarkLifecycleDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FVPBookmarkLifecycleDelegate,UVPBookmark *)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FVPBookmarkLifecycleDelegate,UVPBookmark *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-353288"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkLifecycleDelegates.h, строка 16 · prototype

```
FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated()
```

[Разбор связанной реализации](symbols-0354.md#sym-353259)

<a id="sym-353289"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkLifecycleDelegates.h, строка 17 · prototype

```
FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed()
```

[Разбор связанной реализации](symbols-0354.md#sym-353260)

<a id="sym-353290"></a>

## FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmark/Public/VPBookmarkLifecycleDelegates.h, строка 18 · prototype

```
FVPBookmarkLifecycleDelegate & FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared()
```

[Разбор связанной реализации](symbols-0354.md#sym-353261)

<a id="sym-353291"></a>

## VPBookmarkList::BookmarkUtilsGetUsableViewportClient

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 24 · function

```
FEditorViewportClient * VPBookmarkList::BookmarkUtilsGetUsableViewportClient()
```

AST · строки 24–29

```
26 Возвращает GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient : GLastKeyLevelEditingViewportClient ? GLastKeyLevelEditingViewportClient : nullptr
```

<a id="sym-353292"></a>

## VPBookmarkList::SVPBookmarkCategoryListView::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 38 · function

```
VPBookmarkList::SVPBookmarkCategoryListView::SLATE_BEGIN_ARGS(SVPBookmarkCategoryListView)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-353293"></a>

## VPBookmarkList::SVPBookmarkCategoryListView::SLATE_ARGUMENT

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 39 · function

```
VPBookmarkList::SVPBookmarkCategoryListView::SLATE_ARGUMENT(FName,Category)
```

Границы Ctags · строки 39–71

```
45 Записывает в Category значение InArgs._Category
47 Операция — ChildSlot [ SAssignNew(ExpandableArea, SExpandableArea) .BorderImage(this, &SVPBookmarkCategoryListView::GetBackgroundImage) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BodyBorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .HeaderContent() [ SNew(STextBlock) .Text(FText::FromName(Category)) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SAssignNew(BookmarkListView, SListView<TWeakObjectPtr<UVPBookmark>>) .ListItemsSource(&Bookmarks) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SVPBookmarkCategoryListView::GenerateBookmarkRow) .OnSelectionChanged(this, &SVPBookmarkCategoryListView::OnBookmarkSelected) .AllowOverscroll(EAllowOverscroll::No) ] ]
```

<a id="sym-353294"></a>

## VPBookmarkList::SVPBookmarkCategoryListView::GenerateBookmarkRow

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 75 · function

```
TSharedRef<ITableRow> VPBookmarkList::SVPBookmarkCategoryListView::GenerateBookmarkRow(TWeakObjectPtr<UVPBookmark> Bookmark,const TSharedRef<STableViewBase> & TableView)
```

AST · строки 75–84

```
77 Объявляет — const FText DisplayName = Bookmark.IsValid() ? Bookmark->GetDisplayName() : LOCTEXT("InvalidBookmark", "<Invalid>");
78 Возвращает SNew(STableRow<TWeakObjectPtr<UVPBookmark>>, TableView) .Content() [ SNew(STextBlock) .Text(DisplayName) ]
```

<a id="sym-353295"></a>

## VPBookmarkList::SVPBookmarkCategoryListView::GetBackgroundImage

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 87 · function

```
const FSlateBrush * VPBookmarkList::SVPBookmarkCategoryListView::GetBackgroundImage() const
```

AST · строки 87–97

```
89 Если (IsHovered())
91   Возвращает (ExpandableArea.IsValid() && ExpandableArea->IsExpanded()) ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
93 Иначе
95   Возвращает (ExpandableArea.IsValid() && ExpandableArea->IsExpanded()) ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-353296"></a>

## VPBookmarkList::SVPBookmarkCategoryListView::OnBookmarkSelected

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 100 · function

```
void VPBookmarkList::SVPBookmarkCategoryListView::OnBookmarkSelected(TWeakObjectPtr<UVPBookmark> Selected,ESelectInfo::Type SelectionType)
```

AST · строки 100–107

```
102 Объявляет — TSharedPtr<SVPBookmarkListView> OwnerShrPtr = OwnerBookmarkListView.Pin();
103 Если (OwnerShrPtr.IsValid())
105   Вызывает OwnerShrPtr->OnBookmarkSelected(SharedThis<SVPBookmarkCategoryListView>(this), Selected, SelectionType)
```

<a id="sym-353297"></a>

## SVPBookmarkListView::~SVPBookmarkListView

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 120 · function

```
SVPBookmarkListView::~SVPBookmarkListView()
```

AST · строки 120–126

```
122 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared().RemoveAll(this)
123 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed().RemoveAll(this)
124 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated().RemoveAll(this)
125 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
```

<a id="sym-353298"></a>

## SVPBookmarkListView::Construct

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 129 · function

```
void SVPBookmarkListView::Construct(const FArguments & InArgs)
```

AST · строки 129–149

```
131 Записывает в bInSelection значение false
133 Вызывает FEditorDelegates::MapChange.AddSP(this, &SVPBookmarkListView::OnMapChanged)
134 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCreated().AddSP(this, &SVPBookmarkListView::OnBookmarkListModified)
135 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkDestroyed().AddSP(this, &SVPBookmarkListView::OnBookmarkListModified)
136 Вызывает FVPBookmarkLifecycleDelegates::GetOnBookmarkCleared().AddSP(this, &SVPBookmarkListView::OnBookmarkListModified)
138 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(BookmarkCategoryContainer, SScrollBox) ] ]
148 Вызывает PopulateBookmarks()
```

<a id="sym-353299"></a>

## SVPBookmarkListView::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 152 · function

```
void SVPBookmarkListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 152–160

```
154 Если (bBookmarkListViewDirty)
156   Вызывает PopulateBookmarks()
159 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-353300"></a>

## SVPBookmarkListView::OnMapChanged

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 163 · function

```
void SVPBookmarkListView::OnMapChanged(uint32 MapChangeFlags)
```

Выполняет присваивание bBookmarkListViewDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в bBookmarkListViewDirty значение true
```

<a id="sym-353301"></a>

## SVPBookmarkListView::PopulateBookmarks

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 169 · function

```
void SVPBookmarkListView::PopulateBookmarks()
```

AST · строки 169–234

```
171 Записывает в bBookmarkListViewDirty значение false
173 Объявляет — TArray<TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView>> OldBookmarkCategories = BookmarkCategories;
174 Перебор — for (TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> Category : BookmarkCategories)
176   Вызывает Category->Bookmarks.Reset()
179 Если (FEditorViewportClient* Client = VPBookmarkList::BookmarkUtilsGetUsableViewportClient())
181   Если (UWorld* World = Client->GetWorld())
183     Объявляет — TArray<UVPBookmark*> Components;
184     Вызывает UVPBookmarkBlueprintLibrary::GetAllVPBookmark(World, Components)
187     Если (UVPBookmark* SelectedPtr = SelectedBookmark.Get())
189       Если (!Components.Contains(SelectedPtr))
191         Вызывает GEditor->SelectActor(SelectedPtr->OwnedActor.Get(), /*bSelected=*/false, /*bNotify=*/false)
192         Вызывает SelectedBookmark.Reset()
196     Перебор — for(UVPBookmark* Component : Components)
199       Объявляет — bool bFound = false;
200       Перебор — for(TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> Category : BookmarkCategories)
202         Если (Category->Category == Component->CreationContext.CategoryName)
204           Вызывает Category->Bookmarks.Emplace(Component)
205           Записывает в bFound значение true
206           Вызывает OldBookmarkCategories.RemoveSwap(Category)
207           Выходит из ближайшего цикла или switch — break;
212       Если (!bFound)
214         Объявляет — TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> Category;
215         Операция — BookmarkCategoryContainer->AddSlot() [ SAssignNew(Category, VPBookmarkList::SVPBookmarkCategoryListView) .Category(Component->CreationContext.CategoryName) ]
220         Записывает в Category->OwnerBookmarkListView значение SharedThis<SVPBookmarkListView>(this)
221         Вызывает BookmarkCategories.Add(Category)
223         Вызывает Category->Bookmarks.Emplace(Component)
229 Перебор — for (TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> Category : OldBookmarkCategories)
231   Вызывает BookmarkCategories.Remove(Category)
232   Вызывает BookmarkCategoryContainer->RemoveSlot(Category.ToSharedRef())
```

<a id="sym-353302"></a>

## SVPBookmarkListView::OnBookmarkListModified

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 237 · function

```
void SVPBookmarkListView::OnBookmarkListModified(UVPBookmark * Bookmark)
```

Выполняет присваивание bBookmarkListViewDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в bBookmarkListViewDirty значение true
```

<a id="sym-353303"></a>

## SVPBookmarkListView::OnBookmarkSelected

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 243 · function

```
void SVPBookmarkListView::OnBookmarkSelected(TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> BookmarkCategory,TWeakObjectPtr<UVPBookmark> Selected,ESelectInfo::Type SelectionType)
```

AST · строки 243–271

```
245 Если (bInSelection)
247   Завершает вызов без значения
249 Объявляет — TGuardValue<bool> Tmp(bInSelection, true);
251 Перебор — for (TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> Category : BookmarkCategories)
253   Если (Category != BookmarkCategory)
255     Вызывает Category->BookmarkListView->ClearSelection()
259 Если (UVPBookmark* SelectedPtr = SelectedBookmark.Get())
261   Вызывает GEditor->SelectActor(SelectedPtr->OwnedActor.Get(), /*bSelected=*/false, /*bNotify=*/false)
264 Если (UVPBookmark* SelectedPtr = Selected.Get())
266   Вызывает GEditor->SelectActor(SelectedPtr->OwnedActor.Get(), /*bSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
267   Вызывает IBookmarkTypeTools::Get().JumpToBookmark(SelectedPtr->GetBookmarkIndex(), nullptr, VPBookmarkList::BookmarkUtilsGetUsableViewportClient())
270 Записывает в SelectedBookmark значение Selected
```

<a id="sym-353304"></a>

## SVPBookmarkListView::GetSelectedBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/SVPBookmarkListView.cpp, строка 274 · function

```
TWeakObjectPtr<UVPBookmark> SVPBookmarkListView::GetSelectedBookmark()
```

AST · строки 274–277

```
276 Возвращает SelectedBookmark
```

<a id="sym-353305"></a>

## BookmarkLibrary::GetUsableViewportClient

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorBlueprintLibrary.cpp, строка 24 · function

```
FLevelEditorViewportClient * BookmarkLibrary::GetUsableViewportClient()
```

AST · строки 24–29

```
26 Возвращает GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient : GLastKeyLevelEditingViewportClient ? GLastKeyLevelEditingViewportClient : nullptr
```

<a id="sym-353306"></a>

## UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorBlueprintLibrary.cpp, строка 33 · function

```
bool UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditor(const UVPBookmark * Bookmark)
```

AST · строки 33–45

```
35 Если (Bookmark)
37   Возвращает JumpToBookmarkInLevelEditorByIndex(Bookmark->GetBookmarkIndex())
39 Иначе
41   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::ActivateBookmarkInLevelEditor - Invalid component")
44 Возвращает false
```

<a id="sym-353307"></a>

## UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditorByIndex

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorBlueprintLibrary.cpp, строка 48 · function

```
bool UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditorByIndex(const int32 BookmarkIndex)
```

AST · строки 48–80

```
50 Объявляет — FEditorViewportClient* Client = BookmarkLibrary::GetUsableViewportClient();
51 Если (Client == nullptr)
53   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::ActivateBookmarkInLevelEditorByIndex - Unable to get viewport client")
54   Возвращает false
57 Объявляет — UWorld* World = Client->GetWorld();
58 Если (World == nullptr)
60   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::ActivateBookmarkInLevelEditorByIndex - Unable to get world")
61   Возвращает false
64 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
65 Если (WorldSettings == nullptr)
67   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::ActivateBookmarkInLevelEditorByIndex - Unable to get world settings")
68   Возвращает false
71 Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
72 Если (!Bookmarks.IsValidIndex(BookmarkIndex) || Bookmarks[BookmarkIndex] == nullptr)
74   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::ActivateBookmarkInLevelEditorByIndex - Invalid bookmark index %d", BookmarkIndex)
75   Возвращает false
78 Вызывает IBookmarkTypeTools::Get().JumpToBookmark(BookmarkIndex, nullptr, Client)
79 Возвращает true
```

<a id="sym-353308"></a>

## UVPBookmarkEditorBlueprintLibrary::AddBookmarkAtCurrentLevelEditorPosition

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorBlueprintLibrary.cpp, строка 83 · function

```
AActor * UVPBookmarkEditorBlueprintLibrary::AddBookmarkAtCurrentLevelEditorPosition(const TSubclassOf<AActor> ActorClass,const FVPBookmarkCreationContext CreationContext,const FVector Offset,const bool bFlattenRotation)
```

AST · строки 83–113

```
85 Если (ActorClass.Get() == nullptr)
87   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::AddBookmarkAtCurrentLevelEditorPosition - Invalid actor class")
88   Возвращает nullptr
91 Объявляет — FEditorViewportClient* Client = BookmarkLibrary::GetUsableViewportClient();
92 Если (Client == nullptr)
94   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::AddBookmarkAtCurrentLevelEditorPosition - Unable to get viewport client")
95   Возвращает nullptr
98 Объявляет — UWorld* World = Client->GetWorld();
99 Если (World == nullptr)
101   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::AddBookmarkAtCurrentLevelEditorPosition - Unable to get world")
102   Возвращает nullptr
105 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
106 Если (WorldSettings == nullptr)
108   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkEditorLibrary::AddBookmarkAtCurrentLevelEditorPosition - Unable to get world settings")
109   Возвращает nullptr
112 Возвращает FVPBookmarkTypeActions::SpawnBookmark(*Client, ActorClass, CreationContext, Offset, bFlattenRotation)
```

<a id="sym-353309"></a>

## UVPBookmarkEditorBlueprintLibrary::GetAllActorsClassThamImplementsVPBookmarkInterface

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorBlueprintLibrary.cpp, строка 116 · function

```
void UVPBookmarkEditorBlueprintLibrary::GetAllActorsClassThamImplementsVPBookmarkInterface(TArray<TSubclassOf<AActor>> & OutActorClasses)
```

AST · строки 116–130

```
118 Вызывает OutActorClasses.Reset()
120 Объявляет — TArray<UClass*> Classes;
121 Вызывает GetDerivedClasses(AActor::StaticClass(), Classes)
123 Перебор — for (UClass* Class : Classes)
125   Если (Class->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
127     Вызывает OutActorClasses.Add(Class)
```

<a id="sym-353310"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.cpp, строка 10 · prototype

```
LLM_DEFINE_TAG(VirtualProduction_VPBookmarkEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-353311"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogVPBookmarkEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353312"></a>

## FVPBookmarkEditorModule::StartupModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.cpp, строка 14 · function

```
void FVPBookmarkEditorModule::StartupModule()
```

AST · строки 14–20

```
16 Вызывает LLM_SCOPE_BYTAG(VirtualProduction_VPBookmarkEditor)
18 Записывает в BookmarkTypeActions значение MakeShared<FVPBookmarkTypeActions>()
19 Вызывает IBookmarkTypeTools::Get().RegisterBookmarkTypeActions(BookmarkTypeActions.ToSharedRef())
```

<a id="sym-353313"></a>

## FVPBookmarkEditorModule::ShutdownModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.cpp, строка 23 · function

```
void FVPBookmarkEditorModule::ShutdownModule()
```

AST · строки 23–29

```
25 Вызывает LLM_SCOPE_BYTAG(VirtualProduction_VPBookmarkEditor)
27 Вызывает IBookmarkTypeTools::Get().UnregisterBookmarkTypeActions(BookmarkTypeActions.ToSharedRef())
28 Вызывает BookmarkTypeActions.Reset()
```

<a id="sym-353314"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPBookmarkEditor,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353315"></a>

## FVPBookmarkEditorModule::StartupModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.h, строка 19 · prototype

```
void FVPBookmarkEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353312)

<a id="sym-353316"></a>

## FVPBookmarkEditorModule::ShutdownModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkEditorModule.h, строка 20 · prototype

```
void FVPBookmarkEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353313)

<a id="sym-353317"></a>

## VPBookmark::GetViewportWorldInteraction

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UViewportWorldInteraction * VPBookmark::GetViewportWorldInteraction()
```

AST · строки 24–35

```
26 Если (UEditorWorldExtensionManager* ExtensionManager = GEditor->GetEditorWorldExtensionsManager())
28   Вызывает check(GEditor)
29   Если (UEditorWorldExtensionCollection* Collection = ExtensionManager->GetEditorWorldExtensions(GEditor->GetEditorWorldContext().World()))
31     Возвращает Cast<UViewportWorldInteraction>(Collection->FindExtension(UViewportWorldInteraction::StaticClass()))
34 Возвращает nullptr
```

<a id="sym-353318"></a>

## VPBookmark::GetEditorViewportTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 39 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTransform VPBookmark::GetEditorViewportTransform(FEditorViewportClient & InViewportClient)
```

AST · строки 39–49

```
41 Объявляет — FRotator ViewportRotation = FRotator::ZeroRotator;
42 Если (!InViewportClient.IsOrtho())
44   Записывает в ViewportRotation значение InViewportClient.GetViewRotation()
46 Объявляет — const FVector ViewportLocation = InViewportClient.GetViewLocation();
48 Возвращает FTransform(ViewportRotation, ViewportLocation, FVector::OneVector)
```

<a id="sym-353319"></a>

## FVPBookmarkTypeActions::ActivateBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 53 · function

```
void FVPBookmarkTypeActions::ActivateBookmark(UVPBookmark * InBookmark,FEditorViewportClient & InViewportClient)
```

AST с фрагментами · строки 53–108

```
55 Если (AActor* BookmarkActorPtr = InBookmark->OwnedActor.Get())
57   Объявляет — FViewportCameraTransform& Transform = InViewportClient.GetViewTransform();
58   Объявляет — const FTransform& ActorTransform = BookmarkActorPtr->GetTransform();
59   Объявляет — const FRotator ActorRotation = ActorTransform.Rotator();
60   Объявляет — const FVector ActorLocation = ActorTransform.GetLocation();
63   Объявляет — FVector Offset = FVector(0, 0, 0);
67   Объявляет — bool bIsRotationSet = false;
68   Объявляет — FRotator UseRotation = ActorRotation;
69   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
88   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Transform.SetLocation(ActorLocation - Offset);
92   Если (!bIsRotationSet)
94     Если (InBookmark->CachedViewportData.bFlattenRotation)
96       Записывает в UseRotation.Pitch значение InBookmark->CachedViewportData.LookRotation.Pitch
97       Записывает в UseRotation.Roll значение InBookmark->CachedViewportData.LookRotation.Roll
99     Вызывает Transform.SetRotation(UseRotation)
102   Вызывает Transform.SetOrthoZoom(InBookmark->CachedViewportData.OrthoZoom)
104   Записывает в LastActiveBookmark значение InBookmark
105   Вызывает InBookmark->SetActive(true)
106   Вызывает OnBookmarkActivated.Broadcast(InBookmark)
```

<a id="sym-353320"></a>

## FVPBookmarkTypeActions::DeactivateBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 111 · function

```
void FVPBookmarkTypeActions::DeactivateBookmark(UVPBookmark * Bookmark,FEditorViewportClient & Client)
```

AST · строки 111–120

```
113 Если (Bookmark->IsActive())
115   Записывает в LastActiveBookmark значение nullptr
117   Вызывает Bookmark->SetActive(false)
118   Вызывает OnBookmarkDeactivated.Broadcast(Bookmark)
```

<a id="sym-353321"></a>

## FVPBookmarkTypeActions::GetBookmarkClass

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 123 · function

```
TSubclassOf<UBookmarkBase> FVPBookmarkTypeActions::GetBookmarkClass()
```

Возвращает результат UVPBookmark::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает UVPBookmark::StaticClass()
```

<a id="sym-353322"></a>

## FVPBookmarkTypeActions::InitFromViewport

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 129 · function

```
void FVPBookmarkTypeActions::InitFromViewport(UBookmarkBase * InBookmark,FEditorViewportClient & InViewportClient)
```

AST с фрагментами · строки 129–201

```
131 Если (UVPBookmark* VPBookmark = Cast<UVPBookmark>(InBookmark))
133   Если (AActor* BookmarkActorPtr = VPBookmark->OwnedActor.Get())
135     Вызывает BookmarkActorPtr->Modify()
137     Объявляет — FTransform HeadTransform = VPBookmark::GetEditorViewportTransform(InViewportClient);
138     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
157     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FRotator SpawnRotation = HeadTransform.Rotator();
160     Записывает в VPBookmark->CachedViewportData.LookRotation значение SpawnRotation
163     Если (VPBookmark->CachedViewportData.bFlattenRotation)
165       Записывает в SpawnRotation.Pitch значение 0
166       Записывает в SpawnRotation.Roll значение 0
167       Вызывает HeadTransform.SetRotation(FQuat(SpawnRotation))
170     Объявляет — FVector SpawnLocation = HeadTransform.GetLocation() + HeadTransform.TransformVector(VPBookmark->CachedViewportData.JumpToOffsetLocation);
171     Вызывает BookmarkActorPtr->SetActorLocationAndRotation(SpawnLocation, SpawnRotation)
174     Объявляет — const FViewportCameraTransform& Transform = InViewportClient.GetViewTransform();
175     Записывает в VPBookmark->CachedViewportData.OrthoZoom значение Transform.GetOrthoZoom()
177   Иначе
180     Объявляет — int32 BookmarkIndex = INDEX_NONE;
181     Если (const UWorld* World = InViewportClient.GetWorld())
183       Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
185         Записывает в BookmarkIndex значение WorldSettings->GetBookmarks().Find(VPBookmark)
186         Вызывает WorldSettings->ClearBookmark(BookmarkIndex)
187         Записывает в VPBookmark значение nullptr
191     Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "FVPBookmarkTypeActions::InitFromViewport has no valid component Bookmark: %ls Index: %d)", *GetPathNameSafe(VPBookmark), BookmarkIndex)
195   Если (VPBookmark && VPBookmark->IsActive())
197     Вызывает DeactivateBookmark(VPBookmark, InViewportClient)
198     Вызывает ActivateBookmark(VPBookmark, InViewportClient)
```

<a id="sym-353323"></a>

## FVPBookmarkTypeActions::JumpToBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 204 · function

```
void FVPBookmarkTypeActions::JumpToBookmark(class UBookmarkBase * InBookmark,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,class FEditorViewportClient & InViewportClient)
```

AST · строки 204–215

```
206 Если (UVPBookmark* Bookmark = LastActiveBookmark.Get())
208   Вызывает DeactivateBookmark(Bookmark, InViewportClient)
211 Если (UVPBookmark* Bookmark = Cast<UVPBookmark>(InBookmark))
213   Вызывает ActivateBookmark(Bookmark, InViewportClient)
```

<a id="sym-353324"></a>

## FVPBookmarkTypeActions::SpawnBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.cpp, строка 218 · function

```
AActor * FVPBookmarkTypeActions::SpawnBookmark(FEditorViewportClient & InViewportClient,const TSubclassOf<AActor> InActorClass,const FVPBookmarkCreationContext & InCreationContext,const FVector & InOffset,const bool bInFlattenRotation)
```

AST · строки 218–289

```
220 Если (InActorClass.Get() == nullptr)
222   Вызывает UE_LOGF(LogVPBookmarkEditor, Error, "VPBookmarkTypeActions::SpawnBookmark - Invalid class")
223   Возвращает nullptr
226 Если (!InActorClass.Get()->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
228   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkTypeActions::SpawnBookmark - The class '%ls' doesn't implement IVPBookmarkProvider", *(InActorClass.Get()->GetName()))
229   Возвращает nullptr
232 Объявляет — UWorld* World = InViewportClient.GetWorld();
233 Если (World == nullptr)
235   Вызывает UE_LOGF(LogVPBookmarkEditor, Error, "VPBookmarkTypeActions::SpawnBookmark - Unable to get world")
236   Возвращает nullptr
239 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
240 Если (WorldSettings == nullptr)
242   Вызывает UE_LOGF(LogVPBookmarkEditor, Error, "VPBookmarkTypeActions::SpawnBookmark - Unable to get world settings")
243   Возвращает nullptr
247 Объявляет — UVPBookmark* NewBookmark = Cast<UVPBookmark>(WorldSettings->AddBookmark(UVPBookmark::StaticClass(), true));
248 Если (NewBookmark == nullptr)
250   Вызывает UE_LOGF(LogVPBookmarkEditor, Warning, "VPBookmarkTypeActions::SpawnBookmark - Unable to add bookmark")
251   Возвращает nullptr
253 Вызывает NewBookmark->Modify()
256 Объявляет — FActorSpawnParameters SpawnInfo;
257 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
258 Объявляет — AActor* SpawnedActor = World->SpawnActor<AActor>(InActorClass.Get(), SpawnInfo);
259 Если (SpawnedActor == nullptr)
261   Вызывает UE_LOGF(LogVPBookmarkEditor, Error, "VPBookmarkTypeActions::SpawnBookmark - Unable to spawn the actor")
262   Вызывает WorldSettings->ClearBookmark(NewBookmark->GetBookmarkIndex())
263   Возвращает nullptr
265 Вызывает SpawnedActor->Modify()
268 Вызывает SpawnedActor->SetFolderPath(TEXT("Bookmark"))
271 Записывает в NewBookmark->OwnedActor значение SpawnedActor
272 Записывает в NewBookmark->CachedViewportData.JumpToOffsetLocation значение InOffset
273 Записывает в NewBookmark->CachedViewportData.bFlattenRotation значение bInFlattenRotation
274 Записывает в NewBookmark->CreationContext значение InCreationContext
275 Если (NewBookmark->CreationContext.CategoryName.IsNone())
277   Записывает в NewBookmark->CreationContext.CategoryName значение InActorClass.Get()->GetFName()
280 Объявляет — FVPBookmarkEditorModule& LayersModule = FModuleManager::LoadModuleChecked<FVPBookmarkEditorModule>(TEXT("VPBookmarkEditor"));
281 Вызывает LayersModule.BookmarkTypeActions->InitFromViewport(NewBookmark, InViewportClient)
283 Если (SpawnedActor->GetClass()->ImplementsInterface(UVPBookmarkProvider::StaticClass()))
285   Вызывает IVPBookmarkProvider::Execute_OnBookmarkChanged(SpawnedActor, NewBookmark)
288 Возвращает SpawnedActor
```

<a id="sym-353325"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FVPBookmarkActivated,UVPBookmark *)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FVPBookmarkActivated,UVPBookmark *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-353326"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FVPBookmarkDeactivated,UVPBookmark *)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FVPBookmarkDeactivated,UVPBookmark *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-353327"></a>

## FVPBookmarkTypeActions::ActivateBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 28 · prototype

```
void FVPBookmarkTypeActions::ActivateBookmark(UVPBookmark * Bookmark,FEditorViewportClient & Client)
```

[Разбор связанной реализации](symbols-0354.md#sym-353319)

<a id="sym-353328"></a>

## FVPBookmarkTypeActions::DeactivateBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 29 · prototype

```
void FVPBookmarkTypeActions::DeactivateBookmark(UVPBookmark * Bookmark,FEditorViewportClient & Client)
```

[Разбор связанной реализации](symbols-0354.md#sym-353320)

<a id="sym-353329"></a>

## FVPBookmarkTypeActions::GetBookmarkClass

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 32 · prototype

```
TSubclassOf<UBookmarkBase> FVPBookmarkTypeActions::GetBookmarkClass()
```

[Разбор связанной реализации](symbols-0354.md#sym-353321)

<a id="sym-353330"></a>

## FVPBookmarkTypeActions::InitFromViewport

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 33 · prototype

```
void FVPBookmarkTypeActions::InitFromViewport(UBookmarkBase * InBookmark,FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-0354.md#sym-353322)

<a id="sym-353331"></a>

## FVPBookmarkTypeActions::JumpToBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 34 · prototype

```
void FVPBookmarkTypeActions::JumpToBookmark(UBookmarkBase * Bookmark,const TSharedPtr<FBookmarkBaseJumpToSettings> InSettings,FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-0354.md#sym-353323)

<a id="sym-353332"></a>

## FVPBookmarkTypeActions::SpawnBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Private/VPBookmarkTypeActions.h, строка 36 · prototype

```
AActor * FVPBookmarkTypeActions::SpawnBookmark(FEditorViewportClient & InViewportClient,const TSubclassOf<AActor> InActorClass,const FVPBookmarkCreationContext & InCreationContext,const FVector & InOffset,const bool bInFlattenRotation)
```

[Разбор связанной реализации](symbols-0354.md#sym-353324)

<a id="sym-353333"></a>

## SVPBookmarkListView::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 30 · function

```
SVPBookmarkListView::SLATE_BEGIN_ARGS(SVPBookmarkListView)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-353334"></a>

## SVPBookmarkListView::SLATE_END_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 31 · prototype

```
SVPBookmarkListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-353335"></a>

## SVPBookmarkListView::~SVPBookmarkListView

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 34 · prototype

```
SVPBookmarkListView::~SVPBookmarkListView()
```

[Разбор связанной реализации](symbols-0354.md#sym-353297)

<a id="sym-353336"></a>

## SVPBookmarkListView::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 37 · prototype

```
void SVPBookmarkListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0354.md#sym-353299)

<a id="sym-353337"></a>

## SVPBookmarkListView::OnMapChanged

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 39 · prototype

```
void SVPBookmarkListView::OnMapChanged(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0354.md#sym-353300)

<a id="sym-353338"></a>

## SVPBookmarkListView::PopulateBookmarks

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 40 · prototype

```
void SVPBookmarkListView::PopulateBookmarks()
```

[Разбор связанной реализации](symbols-0354.md#sym-353301)

<a id="sym-353339"></a>

## SVPBookmarkListView::OnBookmarkListModified

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 42 · prototype

```
void SVPBookmarkListView::OnBookmarkListModified(UVPBookmark * Bookmark)
```

[Разбор связанной реализации](symbols-0354.md#sym-353302)

<a id="sym-353340"></a>

## SVPBookmarkListView::OnBookmarkSelected

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 43 · prototype

```
void SVPBookmarkListView::OnBookmarkSelected(TSharedPtr<VPBookmarkList::SVPBookmarkCategoryListView> BookmarkCategory,TWeakObjectPtr<UVPBookmark> Selected,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0354.md#sym-353303)

<a id="sym-353341"></a>

## SVPBookmarkListView::GetSelectedBookmark

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/SVPBookmarkListView.h, строка 45 · prototype

```
TWeakObjectPtr<UVPBookmark> SVPBookmarkListView::GetSelectedBookmark()
```

[Разбор связанной реализации](symbols-0354.md#sym-353304)

<a id="sym-353342"></a>

## UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/VPBookmarkEditorBlueprintLibrary.h, строка 22 · prototype

```
bool UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditor(const UVPBookmark * Bookmark)
```

[Разбор связанной реализации](symbols-0354.md#sym-353306)

<a id="sym-353343"></a>

## UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditorByIndex

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/VPBookmarkEditorBlueprintLibrary.h, строка 25 · prototype

```
bool UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditorByIndex(const int32 BookmarkIndex)
```

[Разбор связанной реализации](symbols-0354.md#sym-353307)

<a id="sym-353344"></a>

## UVPBookmarkEditorBlueprintLibrary::AddBookmarkAtCurrentLevelEditorPosition

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/VPBookmarkEditorBlueprintLibrary.h, строка 28 · prototype

```
AActor * UVPBookmarkEditorBlueprintLibrary::AddBookmarkAtCurrentLevelEditorPosition(const TSubclassOf<AActor> ActorClass,const FVPBookmarkCreationContext CreationContext,const FVector Offset,const bool bFlattenRotation=true)
```

[Разбор связанной реализации](symbols-0354.md#sym-353308)

<a id="sym-353345"></a>

## UVPBookmarkEditorBlueprintLibrary::GetAllActorsClassThamImplementsVPBookmarkInterface

Plugins/Experimental/VirtualProductionUtilities/Source/VPBookmarkEditor/Public/VPBookmarkEditorBlueprintLibrary.h, строка 31 · prototype

```
void UVPBookmarkEditorBlueprintLibrary::GetAllActorsClassThamImplementsVPBookmarkInterface(TArray<TSubclassOf<AActor>> & OutActorClasses)
```

[Разбор связанной реализации](symbols-0354.md#sym-353309)

<a id="sym-353346"></a>

## AVPBookmarkActor::AVPBookmarkActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 22 · function

```
AVPBookmarkActor::AVPBookmarkActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–144

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в PrimaryActorTick.bCanEverTick значение true
26 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
30 Записывает в BookmarkMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("BookmarkMesh"))
31 Вызывает SetRootComponent(BookmarkMeshComponent)
33 Если (!IsRunningCommandlet())
35   Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> MeshFinder(*GetDefault<UVPBookmarkSettings>()->BookmarkMeshPath.ToString());
36   Если (MeshFinder.Succeeded())
38     Записывает в BookmarkStaticMesh значение MeshFinder.Object
40   Иначе
42     Вызывает UE_LOGF(LogVPUtilities, Warning, "Failed to load bookmark spline: %ls", *GetDefault<UVPBookmarkSettings>()->BookmarkMeshPath.ToString())
47 Вызывает BookmarkMeshComponent->SetStaticMesh(BookmarkStaticMesh)
49 Если (!IsRunningCommandlet())
51   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaterialFinder(*GetDefault<UVPBookmarkSettings>()->BookmarkMaterialPath.ToString());
53   Если (MaterialFinder.Succeeded())
55     Записывает в BookmarkMaterial значение MaterialFinder.Object
57   Иначе
59     Вызывает UE_LOGF(LogVPUtilities, Warning, "Failed to load bookmark material: %ls", *GetDefault<UVPBookmarkSettings>()->BookmarkMaterialPath.ToString())
63 Цикл — for (int32 i = 0; i < BookmarkMeshComponent->GetNumMaterials(); i++)
65   Вызывает BookmarkMeshComponent->SetMaterial(i, BookmarkMaterial)
68 Записывает в BookmarkColor значение FLinearColor(0.817708f, 0.107659f, 0.230336f)
71 Записывает в SplineMeshComponent значение CreateDefaultSubobject<USplineMeshComponent>(TEXT("SplineMesh"))
72 Вызывает SplineMeshComponent->SetMobility(EComponentMobility::Movable)
73 Вызывает SplineMeshComponent->SetupAttachment(BookmarkMeshComponent)
74 Вызывает SplineMeshComponent->SetVisibility(false)
76 Если (!IsRunningCommandlet())
78   Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> SplineMeshFinder(*GetDefault<UVPBookmarkSettings>()->BookmarkSplineMeshPath.ToString());
80   Если (SplineMeshFinder.Succeeded())
82     Записывает в SplineStaticMesh значение SplineMeshFinder.Object
84   Иначе
86     Вызывает UE_LOGF(LogVPUtilities, Warning, "Failed to load bookmark material: %ls", *GetDefault<UVPBookmarkSettings>()->BookmarkSplineMeshPath.ToString())
90 Вызывает SplineMeshComponent->SetStaticMesh(SplineStaticMesh)
92 Если (!IsRunningCommandlet())
94   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> SplineMaterialFinder(*GetDefault<UVPBookmarkSettings>()->BookmarkSplineMeshMaterialPath.ToString());
96   Если (SplineMaterialFinder.Succeeded())
98     Записывает в SplineMaterialInstance значение SplineMaterialFinder.Object
100   Иначе
102     Вызывает UE_LOGF(LogVPUtilities, Warning, "Failed to load bookmark spline material: %ls", *GetDefault<UVPBookmarkSettings>()->BookmarkSplineMeshMaterialPath.ToString())
106 Вызывает SplineMeshComponent->SetMaterial(0, SplineMaterialInstance)
109 Записывает в NameTextRenderComponent значение CreateDefaultSubobject<UTextRenderComponent>(TEXT("NameTextRender"))
110 Вызывает NameTextRenderComponent->SetupAttachment(BookmarkMeshComponent)
111 Вызывает NameTextRenderComponent->SetWorldSize(36)
112 Вызывает NameTextRenderComponent->AddRelativeLocation(FVector(0.f, 0.f, 70.f))
113 Записывает в NameTextRenderComponent->HorizontalAlignment значение EHorizTextAligment(EHTA_Center)
115 Если (!IsRunningCommandlet())
117   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> LabelMaterialFinder(*GetDefault<UVPBookmarkSettings>()->BookmarkLabelMaterialPath.ToString());
119   Если (LabelMaterialFinder.Succeeded())
121     Записывает в LabelMaterialInstance значение LabelMaterialFinder.Object
123   Иначе
125     Вызывает UE_LOGF(LogVPUtilities, Warning, "Failed to load bookmark spline material: %ls", *GetDefault<UVPBookmarkSettings>()->BookmarkLabelMaterialPath.ToString())
129 Вызывает NameTextRenderComponent->SetMaterial(0, LabelMaterialInstance)
131 Записывает в CameraComponent значение CreateDefaultSubobject<UCineCameraComponent>(TEXT("Camera"))
132 Вызывает CameraComponent->SetupAttachment(BookmarkMeshComponent)
133 Вызывает CameraComponent->SetVisibility(false, true)
134 Вызывает CameraComponent->SetVisibleFlag(false)
135 Ветка препроцессора — #if WITH_EDITOR
136   Вызывает CameraComponent->SetCameraMesh(nullptr)
139 Записывает в SceneCaptureComponent значение CreateDefaultSubobject<UCineCaptureComponent2D>(TEXT("SceneCapture"))
140 Вызывает SceneCaptureComponent->SetupAttachment(CameraComponent)
141 Записывает в SceneCaptureComponent->bCaptureEveryFrame значение false
142 Записывает в SceneCaptureComponent->bCaptureOnMovement значение false
```

<a id="sym-353347"></a>

## AVPBookmarkActor::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 146 · function

```
void AVPBookmarkActor::Tick(float DeltaSeconds)
```

AST · строки 146–161

```
148 Вызывает Super::Tick(DeltaSeconds)
150 Вызывает NameTextRenderComponent->SetWorldRotation(FRotator(0.f, 0.f, 0.f))
151 Записывает в BookmarkRotation значение GetActorRotation()
152 Вызывает BookmarkMeshComponent->SetWorldRotation(FRotator(0.f,BookmarkRotation.Yaw,0.f))
154 Ветка препроцессора — #if WITH_EDITOR
155   Если (GIsEditor)
157     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
158     Вызывает EditorTick(DeltaSeconds)
```

<a id="sym-353348"></a>

## AVPBookmarkActor::CaptureSnapshot

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 163 · function

```
void AVPBookmarkActor::CaptureSnapshot()
```

AST · строки 163–212

```
165 Ветка препроцессора — #if WITH_EDITOR
166   Если (!SceneCaptureComponent->TextureTarget)
168     Вызывает UE_LOGF(LogVPUtilities, Verbose, "Creating transient texture target")
169     Объявляет — UTextureRenderTarget2D* NewRenderTarget2D = NewObject<UTextureRenderTarget2D>();
170     Записывает в NewRenderTarget2D->RenderTargetFormat значение RTF_RGBA8_SRGB
172     Объявляет — int32 Width, Height;
173     Если (CameraComponent->AspectRatio >= 1.)
175       Записывает в Width значение SceneCaptureComponent->RenderTargetHighestDimension
176       Записывает в Height значение FMath::Max( Width / CameraComponent->AspectRatio, 1)
178     Иначе
180       Записывает в Height значение SceneCaptureComponent->RenderTargetHighestDimension
181       Записывает в Width значение FMath::Max( Height * CameraComponent->AspectRatio, 1)
183     Вызывает NewRenderTarget2D->InitAutoFormat(Width, Height)
184     Вызывает NewRenderTarget2D->UpdateResourceImmediate(true)
186     Записывает в SceneCaptureComponent->TextureTarget значение NewRenderTarget2D
188   Если (!SnapshotTexture)
190     Вызывает UE_LOGF(LogVPUtilities, Verbose, "Creating transient snapshot texture")
191     Записывает в SnapshotTexture значение UTexture2D::CreateTransient(SceneCaptureComponent->TextureTarget->SizeX, SceneCaptureComponent->TextureTarget->SizeY, EPixelFormat::PF_B8G8R8A8)
194   Если (SceneCaptureComponent->TextureTarget)
196     Если (!SceneCaptureComponent->TextureTarget->GameThread_GetRenderTargetResource())
198       Вызывает UE_LOGF(LogVPUtilities, Warning, "Unable to get render target resource")
199       Завершает вызов без значения
201     Вызывает SceneCaptureComponent->CaptureScene()
204   Объявляет — FText ErrorMessage;
205   Если (!SceneCaptureComponent->TextureTarget->UpdateTexture(SnapshotTexture, /*InFlags = */static_cast<EConstructTextureFlags>(CTF_Default | CTF_ForceOpaque), /*InAlphaOverride = */nullptr, /*InOnTextureChangingDelegate = */[](UTexture*) {}, &ErrorMessage))
207     Вызывает FMessageLog("VPBookmarkActor").Warning(ErrorMessage)
208     Завершает вызов без значения
```

<a id="sym-353349"></a>

## AVPBookmarkActor::CaptureSnapshot::__anondd3b42a80102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 205 · function

```
AVPBookmarkActor::CaptureSnapshot::__anondd3b42a80102(UTexture*)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Пустое тело функции.
```

<a id="sym-353350"></a>

## AVPBookmarkActor::UpdateTimestamp

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 214 · function

```
void AVPBookmarkActor::UpdateTimestamp()
```

AST · строки 214–217

```
216 Записывает в Timestamp значение FDateTime::UtcNow()
```

<a id="sym-353351"></a>

## AVPBookmarkActor::OnBookmarkActivation_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 222 · function

```
void AVPBookmarkActor::OnBookmarkActivation_Implementation(UVPBookmark * BookmarkOut,bool bIsActive)
```

Передаёт управление UE_LOGF с аргументами LogVPUtilities, Display, "Bookmark Created". Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает UE_LOGF(LogVPUtilities, Display, "Bookmark Created")
```

<a id="sym-353352"></a>

## AVPBookmarkActor::OnBookmarkChanged_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 227 · function

```
void AVPBookmarkActor::OnBookmarkChanged_Implementation(UVPBookmark * BookmarkOut)
```

AST · строки 227–237

```
229 Объявляет — AActor* BookmarkActor = BookmarkOut->GetAssociatedBookmarkActor();
230 Объявляет — IVPBookmarkProvider* BookmarkInterface = Cast<IVPBookmarkProvider>(BookmarkActor);
231 Если (BookmarkInterface)
233   Вызывает BookmarkInterface->Execute_GenerateBookmarkName(BookmarkActor)
235 Записывает в BookmarkObject значение BookmarkOut
236 Вызывает UE_LOGF(LogVPUtilities, Display, "Bookmark Updated")
```

<a id="sym-353353"></a>

## AVPBookmarkActor::UpdateBookmarkSplineMeshIndicator_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 239 · function

```
void AVPBookmarkActor::UpdateBookmarkSplineMeshIndicator_Implementation()
```

Передаёт управление UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd с аргументами SplineMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd(SplineMeshComponent)
```

<a id="sym-353354"></a>

## AVPBookmarkActor::HideBookmarkSplineMeshIndicator_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 244 · function

```
void AVPBookmarkActor::HideBookmarkSplineMeshIndicator_Implementation()
```

Передаёт управление UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable с аргументами SplineMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable(SplineMeshComponent)
```

<a id="sym-353355"></a>

## AVPBookmarkActor::GenerateBookmarkName_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 249 · function

```
void AVPBookmarkActor::GenerateBookmarkName_Implementation()
```

AST · строки 249–256

```
251 Объявляет — FString GeneratedNumber;
252 Объявляет — FString GeneratedLetter;
253 Вызывает UVPBookmarkBlueprintLibrary::CreateVPBookmarkName(this, FString("Bookmark %n"), GeneratedNumber, GeneratedLetter)
255 Вызывает NameTextRenderComponent->SetText(FText::AsCultureInvariant(GeneratedNumber))
```

<a id="sym-353356"></a>

## AVPBookmarkActor::OnActorDroppedFromCarry_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 260 · function

```
void AVPBookmarkActor::OnActorDroppedFromCarry_Implementation()
```

AST · строки 260–263

```
262 Вызывает UE_LOGF(LogVPUtilities, Display, "Bookmark %ls dropped from carry by VR Interactor", *this->GetName())
```

<a id="sym-353357"></a>

## AVPBookmarkActor::OnActorSelectedForTransform_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 265 · function

```
void AVPBookmarkActor::OnActorSelectedForTransform_Implementation()
```

AST · строки 265–268

```
267 Вызывает UE_LOGF(LogVPUtilities, Display, "Bookmark %ls selected by VR Interactor", *this->GetName())
```

<a id="sym-353358"></a>

## AVPBookmarkActor::OnActorDroppedFromTransform_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 270 · function

```
void AVPBookmarkActor::OnActorDroppedFromTransform_Implementation()
```

AST · строки 270–273

```
272 Вызывает UE_LOGF(LogVPUtilities, Display, "Bookmark %ls dropped from transform dragging by VR Interactor", *this->GetName())
```

<a id="sym-353359"></a>

## AVPBookmarkActor::UpdateBookmarkColor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 276 · function

```
void AVPBookmarkActor::UpdateBookmarkColor(FLinearColor Color)
```

AST · строки 276–303

```
278 Если (BookmarkMeshComponent && BookmarkMeshComponent->GetStaticMesh() != nullptr)
280   Объявляет — UMaterialInterface* Material = BookmarkMeshComponent->GetMaterial(0);
282   Если (BookmarkMaterial != nullptr)
284     Если (Material && !Material->IsA<UMaterialInstanceDynamic>())
286       Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, DynamicMaterial, TEXT("BookmarkMaterial"))
288       Вызывает DynamicMaterial->ClearParameterValues()
289       Вызывает DynamicMaterial->SetVectorParameterValue(TEXT("UserColor"), Color)
291       Цикл — for (int32 i = 0; i < BookmarkMeshComponent->GetNumMaterials(); i++)
293         Вызывает BookmarkMeshComponent->SetMaterial(i, DynamicMaterial)
296     Иначе
298       Записывает в DynamicMaterial значение Cast<UMaterialInstanceDynamic>(Material)
299       Вызывает DynamicMaterial->SetVectorParameterValue(TEXT("UserColor"), Color)
```

<a id="sym-353360"></a>

## AVPBookmarkActor::PostEditChangeProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 305 · function

```
void AVPBookmarkActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 305–313

```
307 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
309 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AVPBookmarkActor, BookmarkColor))
311   Вызывает AVPBookmarkActor::UpdateBookmarkColor(BookmarkColor)
```

<a id="sym-353361"></a>

## AVPBookmarkActor::PostRegisterAllComponents

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPBookmarkActor.cpp, строка 316 · function

```
void AVPBookmarkActor::PostRegisterAllComponents()
```

AST · строки 316–321

```
318 Вызывает Super::PostRegisterAllComponents()
320 Вызывает AVPBookmarkActor::UpdateBookmarkColor(BookmarkColor)
```

<a id="sym-353362"></a>

## AFullScreenUserWidgetActor::AFullScreenUserWidgetActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 12 · function

```
AFullScreenUserWidgetActor::AFullScreenUserWidgetActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bEditorDisplayRequested(false)
18 Записывает в ScreenUserWidget значение CreateDefaultSubobject<UViewportWidgetOverlay>(TEXT("ScreenUserWidget"))
20 Записывает в PrimaryActorTick.bCanEverTick значение true
21 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
22 Записывает в bAllowTickBeforeBeginPlay значение true
23 Вызывает SetActorTickEnabled(true)
24 Вызывает SetHidden(false)
```

<a id="sym-353363"></a>

## AFullScreenUserWidgetActor::PostInitializeComponents

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 27 · function

```
void AFullScreenUserWidgetActor::PostInitializeComponents()
```

AST · строки 27–34

```
29 Вызывает Super::PostInitializeComponents()
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в bEditorDisplayRequested значение true
```

<a id="sym-353364"></a>

## AFullScreenUserWidgetActor::PostLoad

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 36 · function

```
void AFullScreenUserWidgetActor::PostLoad()
```

AST · строки 36–43

```
38 Вызывает Super::PostLoad()
40 Ветка препроцессора — #if WITH_EDITOR
41   Записывает в bEditorDisplayRequested значение true
```

<a id="sym-353365"></a>

## AFullScreenUserWidgetActor::PostActorCreated

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 45 · function

```
void AFullScreenUserWidgetActor::PostActorCreated()
```

AST · строки 45–52

```
47 Вызывает Super::PostActorCreated()
49 Ветка препроцессора — #if WITH_EDITOR
50   Записывает в bEditorDisplayRequested значение true
```

<a id="sym-353366"></a>

## AFullScreenUserWidgetActor::Destroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 54 · function

```
void AFullScreenUserWidgetActor::Destroyed()
```

AST · строки 54–61

```
56 Если (ScreenUserWidget)
58   Вызывает ScreenUserWidget->Hide()
60 Вызывает Super::Destroyed()
```

<a id="sym-353367"></a>

## AFullScreenUserWidgetActor::BeginPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 63 · function

```
void AFullScreenUserWidgetActor::BeginPlay()
```

AST · строки 63–68

```
65 Вызывает RequestGameDisplay()
67 Вызывает Super::BeginPlay()
```

<a id="sym-353368"></a>

## AFullScreenUserWidgetActor::EndPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 70 · function

```
void AFullScreenUserWidgetActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 70–82

```
72 Вызывает Super::EndPlay(EndPlayReason)
74 Если (ScreenUserWidget)
76   Объявляет — UWorld* ActorWorld = GetWorld();
77   Если (ActorWorld && (ActorWorld->WorldType == EWorldType::Game || ActorWorld->WorldType == EWorldType::PIE))
79     Вызывает ScreenUserWidget->Hide()
```

<a id="sym-353369"></a>

## AFullScreenUserWidgetActor::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 84 · function

```
void AFullScreenUserWidgetActor::Tick(float DeltaSeconds)
```

AST · строки 84–100

```
86 Вызывает Super::Tick(DeltaSeconds)
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (bEditorDisplayRequested)
91     Записывает в bEditorDisplayRequested значение false
92     Вызывает RequestEditorDisplay()
96 Если (ScreenUserWidget)
98   Вызывает ScreenUserWidget->Tick(DeltaSeconds)
```

<a id="sym-353370"></a>

## AFullScreenUserWidgetActor::RequestEditorDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 102 · function

```
void AFullScreenUserWidgetActor::RequestEditorDisplay()
```

AST · строки 102–111

```
104 Ветка препроцессора — #if WITH_EDITOR
105   Объявляет — UWorld* ActorWorld = GetWorld();
106   Если (ScreenUserWidget && ActorWorld && ActorWorld->WorldType == EWorldType::Editor)
108     Вызывает ScreenUserWidget->Display(ActorWorld)
```

<a id="sym-353371"></a>

## AFullScreenUserWidgetActor::RequestGameDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 113 · function

```
void AFullScreenUserWidgetActor::RequestGameDisplay()
```

AST · строки 113–120

```
115 Объявляет — UWorld* ActorWorld = GetWorld();
116 Если (ScreenUserWidget && ActorWorld && (ActorWorld->WorldType == EWorldType::Game || ActorWorld->WorldType == EWorldType::PIE))
118   Вызывает ScreenUserWidget->Display(ActorWorld)
```

<a id="sym-353372"></a>

## AFullScreenUserWidgetActor::GetUserWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPFullScreenUserWidgetActor.cpp, строка 122 · function

```
UUserWidget * AFullScreenUserWidgetActor::GetUserWidget() const
```

AST · строки 122–129

```
124 Если (ScreenUserWidget)
126   Возвращает ScreenUserWidget->GetWidget()
128 Возвращает nullptr
```

<a id="sym-353373"></a>

## AVPRootActor::AVPRootActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 25 · function

```
AVPRootActor::AVPRootActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–84

```
26 Инициализирует — : Super(ObjectInitializer) , bAreComponentsVisible(true) #if WITH_EDITOR , bReentrantPostEditMove(false)
32 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
34 Записывает в RealWorldSceneRepresentation значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("RealWorldRepresentation"))
35 Если (RealWorldSceneRepresentation)
37   Записывает в RealWorldSceneRepresentation->bHiddenInGame значение false
38   Вызывает RealWorldSceneRepresentation->SetupAttachment(RootComponent)
41 Ветка препроцессора — #if WITH_EDITOR
42   Операция — struct FConstructorStatics { FName ID_Sprite; FText NAME_Sprite; FColor SceneBaseColor; FVector SceneBaseSize; FConstructorStatics() : ID_Sprite(TEXT("VPRootActor")) , NAME_Sprite(LOCTEXT("RootSpriteInfo", "VP Root Actor")) , SceneBaseColor(100, 255, 255, 255) , SceneBaseSize(600.0f, 600.0f, 400.0f) { } }
56   Объявляет — static FConstructorStatics ConstructorStatics;
58   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
59   Если (SpriteComponent)
61     Объявляет — ConstructorHelpers::FObjectFinderOptional<UTexture2D> RootTextureObject = TEXT("/VirtualProductionUtilities/Icons/S_VPRootActor");
63     Записывает в SpriteComponent->Sprite значение RootTextureObject.Get()
64     Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
65     Записывает в SpriteComponent->bHiddenInGame значение false
66     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Sprite
67     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Sprite
68     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
69     Вызывает SpriteComponent->SetupAttachment(RootComponent)
72   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("Arrow"))
73   Если (ArrowComponent)
75     Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
76     Записывает в ArrowComponent->bTreatAsASprite значение true
77     Записывает в ArrowComponent->bHiddenInGame значение false
78     Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Sprite
79     Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Sprite
80     Записывает в ArrowComponent->bIsScreenSizeScaled значение true
81     Вызывает ArrowComponent->SetupAttachment(RootComponent)
```

<a id="sym-353374"></a>

## AVPRootActor::AVPRootActor::FConstructorStatics::FConstructorStatics

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 48 · function

```
AVPRootActor::AVPRootActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 48–54

```
49 Инициализирует — : ID_Sprite(TEXT("VPRootActor")) , NAME_Sprite(LOCTEXT("RootSpriteInfo", "VP Root Actor")) , SceneBaseColor(100, 255, 255, 255) , SceneBaseSize(600.0f, 600.0f, 400.0f)
53 Пустое тело функции.
```

<a id="sym-353375"></a>

## AVPRootActor::BeginPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 87 · function

```
void AVPRootActor::BeginPlay()
```

AST · строки 87–96

```
89 Если (IsRunningGame())
91   Записывает в bAreComponentsVisible значение false
93 Вызывает SetComponentsVisibility(bAreComponentsVisible)
95 Вызывает Super::BeginPlay()
```

<a id="sym-353376"></a>

## VPRootActor::GetFirstActor_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 102 · function

```
T * VPRootActor::GetFirstActor_Implementation(const AVPRootActor * RootActor)
```

AST · строки 102–121

```
104 Если (USceneComponent* SceneComponent = RootActor->GetRootComponent())
106   Объявляет — TArray<USceneComponent*> ChildComponents;
107   Вызывает SceneComponent->GetChildrenComponents(true, ChildComponents)
108   Перебор — for (USceneComponent* ChildComponent : ChildComponents)
110     Если (AActor* ChildActor = ChildComponent->GetOwner())
112       Если (T* CineCameraActor = Cast<T>(ChildActor))
114         Возвращает CineCameraActor
120 Возвращает nullptr
```

<a id="sym-353377"></a>

## AVPRootActor::GetCineCameraActor_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 125 · function

```
ACineCameraActor * AVPRootActor::GetCineCameraActor_Implementation() const
```

AST · строки 125–133

```
127 Если (CinematicCamera != nullptr)
129   Возвращает CinematicCamera
132 Возвращает VPRootActor::GetFirstActor_Implementation<ACineCameraActor>(this)
```

<a id="sym-353378"></a>

## AVPRootActor::ToggleComponentsVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 137 · function

```
void AVPRootActor::ToggleComponentsVisibility()
```

AST · строки 137–142

```
139 Вызывает Modify()
140 Записывает в bAreComponentsVisible значение !bAreComponentsVisible
141 Вызывает SetComponentsVisibility(bAreComponentsVisible)
```

<a id="sym-353379"></a>

## AVPRootActor::MoveLevelToRootActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 145 · function

```
void AVPRootActor::MoveLevelToRootActor()
```

AST · строки 145–168

```
147 Объявляет — ULevel* OwningLevel = GetLevel();
148 Объявляет — UWorld* OwningWorld = GetWorld();
149 Объявляет — ULevelStreaming* OwningStreamingLevel = nullptr;
150 Если (OwningWorld && OwningLevel)
152   Объявляет — ULevelStreaming *const * FoundItem = OwningWorld->GetStreamingLevels().FindByPredicate([OwningLevel](ULevelStreaming* InItem) { return InItem && InItem->GetLoadedLevel() == OwningLevel; });
153   Если (FoundItem)
155     Записывает в OwningStreamingLevel значение *FoundItem
159 Если (OwningStreamingLevel)
161   Объявляет — FVector ActorLocation = GetActorLocation();
162   Объявляет — FRotator ActorRotation = GetActorRotation();
163   Записывает в ActorRotation.Pitch значение 0
164   Записывает в ActorRotation.Roll значение 0
165   Вызывает FLevelUtils::SetEditorTransform(OwningStreamingLevel, FTransform(ActorRotation, ActorLocation))
166   Вызывает SetActorLocationAndRotation(ActorLocation, ActorRotation, false)
```

<a id="sym-353380"></a>

## AVPRootActor::MoveLevelToRootActor::__anonf282b5f60102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 152 · function

```
AVPRootActor::MoveLevelToRootActor::__anonf282b5f60102(ULevelStreaming* InItem)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [OwningLevel]
152 Возвращает InItem && InItem->GetLoadedLevel() == OwningLevel
```

<a id="sym-353381"></a>

## AVPRootActor::CheckForErrors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 171 · function

```
void AVPRootActor::CheckForErrors()
```

AST · строки 171–181

```
173 Вызывает Super::CheckForErrors()
175 Если (GetCineCameraActor() == nullptr)
177   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_CinematicCameraNull", "The Root Actor has doesn't have a Cinematic Camera Actor set.")))
```

<a id="sym-353382"></a>

## AVPRootActor::PostEditChangeChainProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 184 · function

```
void AVPRootActor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 184–197

```
186 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
188 Если (bMoveLevelWithActor && !bReentrantPostEditMove)
190   Если (PropertyChangedEvent.Property->GetFName() == USceneComponent::GetRelativeLocationPropertyName() || PropertyChangedEvent.Property->GetFName() == USceneComponent::GetRelativeRotationPropertyName())
193     Объявляет — TGuardValue<bool> Tmp(bReentrantPostEditMove, true);
194     Вызывает MoveLevelToRootActor()
```

<a id="sym-353383"></a>

## AVPRootActor::PostEditMove

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 200 · function

```
void AVPRootActor::PostEditMove(bool bFinished)
```

AST · строки 200–209

```
202 Вызывает Super::PostEditMove(bFinished)
204 Если (bMoveLevelWithActor && !bReentrantPostEditMove && bFinished)
206   Объявляет — TGuardValue<bool> Tmp(bReentrantPostEditMove, true);
207   Вызывает MoveLevelToRootActor()
```

<a id="sym-353384"></a>

## AVPRootActor::SetComponentsVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPRootActor.cpp, строка 213 · function

```
void AVPRootActor::SetComponentsVisibility(bool bVisible)
```

AST · строки 213–230

```
215 Если (RealWorldSceneRepresentation)
217   Вызывает RealWorldSceneRepresentation->SetVisibility(bVisible, true)
220 Ветка препроцессора — #if WITH_EDITOR
221   Если (SpriteComponent)
223     Вызывает SpriteComponent->SetVisibility(bVisible, true)
225   Если (ArrowComponent)
227     Вызывает ArrowComponent->SetVisibility(bVisible, true)
```

<a id="sym-353385"></a>

## AVPViewportTickableActorBase::AVPViewportTickableActorBase

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 7 · function

```
AVPViewportTickableActorBase::AVPViewportTickableActorBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–16

```
8 Инициализирует — : Super(ObjectInitializer) , ViewportTickType(EVPViewportTickableFlags::Game | EVPViewportTickableFlags::Editor)
11 Записывает в PrimaryActorTick.bCanEverTick значение true
12 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
13 Вызывает SetActorTickEnabled(true)
15 Вызывает SetActorHiddenInGame(true)
```

<a id="sym-353386"></a>

## AVPViewportTickableActorBase::ShouldTickIfViewportsOnly

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 19 · function

```
bool AVPViewportTickableActorBase::ShouldTickIfViewportsOnly() const
```

AST · строки 19–38

```
21 Если (UWorld* World = GetWorld())
23   Выбор ветви — switch (World->WorldType)
25     Ветка EWorldType::Game
26     Ветка EWorldType::GameRPC
27     Ветка EWorldType::PIE
28       Возвращает static_cast<uint8>(ViewportTickType & EVPViewportTickableFlags::Game) != 0
29     Ветка EWorldType::Editor
30       Возвращает static_cast<uint8>(ViewportTickType & EVPViewportTickableFlags::Editor) != 0
31     Ветка EWorldType::EditorPreview
32       Возвращает static_cast<uint8>(ViewportTickType & EVPViewportTickableFlags::EditorPreview) != 0
33     Ветка EWorldType::GamePreview
34       Возвращает static_cast<uint8>(ViewportTickType & EVPViewportTickableFlags::GamePreview) != 0
37 Возвращает false
```

<a id="sym-353387"></a>

## AVPViewportTickableActorBase::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 41 · function

```
void AVPViewportTickableActorBase::Tick(float DeltaSeconds)
```

AST · строки 41–52

```
43 Вызывает Super::Tick(DeltaSeconds)
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (GIsEditor)
48     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
49     Вызывает EditorTick(DeltaSeconds)
```

<a id="sym-353388"></a>

## AVPViewportTickableActorBase::Destroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 55 · function

```
void AVPViewportTickableActorBase::Destroyed()
```

AST · строки 55–66

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (GIsEditor)
60     Объявляет — FEditorScriptExecutionGuard ScriptGuard;
61     Вызывает EditorDestroyed()
65 Вызывает Super::Destroyed()
```

<a id="sym-353389"></a>

## AVPViewportTickableActorBase::EditorLockLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 68 · function

```
void AVPViewportTickableActorBase::EditorLockLocation(bool bSetLockLocation)
```

AST · строки 68–73

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Записывает в bLockLocation значение bSetLockLocation
```

<a id="sym-353390"></a>

## AVPViewportTickableActorBase::EditorTick_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 75 · function

```
void AVPViewportTickableActorBase::EditorTick_Implementation(float DeltaSeconds)
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-353391"></a>

## AVPViewportTickableActorBase::EditorDestroyed_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Actors/VPViewportTickableActorBase.cpp, строка 80 · function

```
void AVPViewportTickableActorBase::EditorDestroyed_Implementation()
```

AST · строки 80–83

```
81 Пустое тело функции.
```

<a id="sym-353392"></a>

## VPBlueprintLibrary::GetViewPortClient

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 28 · function

```
FLevelEditorViewportClient * VPBlueprintLibrary::GetViewPortClient()
```

AST · строки 28–33

```
30 Возвращает GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient : GLastKeyLevelEditingViewportClient ? GLastKeyLevelEditingViewportClient : nullptr
```

<a id="sym-353393"></a>

## VPBlueprintLibrary::GetViewportWorldInteraction

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 36 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UViewportWorldInteraction * VPBlueprintLibrary::GetViewportWorldInteraction(FString & FailMessage)
```

AST · строки 36–59

```
38 Если (FLevelEditorViewportClient* Client = GetViewPortClient())
40   Объявляет — UViewportWorldInteraction* ViewportWorldInteraction = nullptr;
42   Если (UEditorWorldExtensionManager* ExtensionManager = GEditor->GetEditorWorldExtensionsManager())
44     Вызывает check(GEditor)
45     Если (UEditorWorldExtensionCollection* Collection = ExtensionManager->GetEditorWorldExtensions(GEditor->GetEditorWorldContext().World()))
47       Записывает в ViewportWorldInteraction значение Cast<UViewportWorldInteraction>(Collection->FindExtension(UViewportWorldInteraction::StaticClass()))
49       Если (ViewportWorldInteraction != nullptr)
51         Возвращает ViewportWorldInteraction
57 Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPBlueprintLibrary::GetViewportWorldInteraction - Failed to get VPI. %ls", *FailMessage)
58 Возвращает nullptr
```

<a id="sym-353394"></a>

## UVPBlueprintLibrary::Refresh3DEditorViewport

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 64 · function

```
void UVPBlueprintLibrary::Refresh3DEditorViewport()
```

AST · строки 64–72

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Если (FLevelEditorViewportClient* VP = VPBlueprintLibrary::GetViewPortClient())
69     Вызывает VP->Invalidate(true)
```

<a id="sym-353395"></a>

## UVPBlueprintLibrary::SpawnVPTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 74 · function

```
AVPViewportTickableActorBase * UVPBlueprintLibrary::SpawnVPTickableActor(UObject * ContextObject,const TSubclassOf<AVPViewportTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

AST · строки 74–93

```
76 Если (ActorClass.Get() == nullptr)
78   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPBlueprintLibrary::SpawnVPTickableActor - The ActorClass is invalid")
79   Возвращает nullptr
82 Объявляет — UWorld* World = ContextObject ? ContextObject->GetWorld() : nullptr;
83 Если (World == nullptr)
85   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPBlueprintLibrary::SpawnVPTickableActor - The ContextObject is invalid.")
86   Возвращает nullptr
89 Объявляет — FActorSpawnParameters SpawnParams;
90 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
91 Объявляет — AVPViewportTickableActorBase* NewActor = World->SpawnActor<AVPViewportTickableActorBase>(ActorClass.Get(), Location, Rotation, SpawnParams);
92 Возвращает NewActor
```

<a id="sym-353396"></a>

## UVPBlueprintLibrary::SpawnBookmarkAtCurrentLevelEditorPosition

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 96 · function

```
AActor * UVPBlueprintLibrary::SpawnBookmarkAtCurrentLevelEditorPosition(const TSubclassOf<AActor> ActorClass,const FVPBookmarkCreationContext CreationContext,const FVector Offset,const bool bFlattenRotation)
```

AST · строки 96–103

```
98 Объявляет — AActor* Result = nullptr;
99 Ветка препроцессора — #if WITH_EDITOR
100   Записывает в Result значение UVPBookmarkEditorBlueprintLibrary::AddBookmarkAtCurrentLevelEditorPosition(ActorClass, CreationContext, Offset, bFlattenRotation)
102 Возвращает Result
```

<a id="sym-353397"></a>

## UVPBlueprintLibrary::JumpToBookmarkInLevelEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 105 · function

```
bool UVPBlueprintLibrary::JumpToBookmarkInLevelEditor(const UVPBookmark * Bookmark)
```

AST · строки 105–112

```
107 Объявляет — bool bResult = false;
108 Ветка препроцессора — #if WITH_EDITOR
109   Записывает в bResult значение UVPBookmarkEditorBlueprintLibrary::JumpToBookmarkInLevelEditor(Bookmark)
111 Возвращает bResult
```

<a id="sym-353398"></a>

## UVPBlueprintLibrary::GetVirtualProductionRole

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 115 · function

```
FGameplayTagContainer UVPBlueprintLibrary::GetVirtualProductionRole()
```

AST с фрагментами · строки 115–122

```
117 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We can't depend upon the VP Roles subsystem because it will introduce a circular dependency so we have to // depend upon the deprecated method. return GetDefault<UVPSettings>()->GetRoles();
121 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-353399"></a>

## UVPBlueprintLibrary::GetEditorViewportTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 125 · function

```
FTransform UVPBlueprintLibrary::GetEditorViewportTransform()
```

AST · строки 125–144

```
127 Ветка препроцессора — #if WITH_EDITOR
128   Если (FLevelEditorViewportClient* Client = VPBlueprintLibrary::GetViewPortClient())
130     Объявляет — FRotator ViewportRotation(0, 0, 0);
131     Объявляет — FVector ViewportLocation(0, 0, 0);
133     Если (!Client->IsOrtho())
135       Записывает в ViewportRotation значение Client->GetViewRotation()
138     Записывает в ViewportLocation значение Client->GetViewLocation()
139     Возвращает FTransform(ViewportRotation, ViewportLocation, FVector::OneVector)
143 Возвращает FTransform()
```

<a id="sym-353400"></a>

## UVPBlueprintLibrary::GetEditorVRHeadTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 147 · function

```
FTransform UVPBlueprintLibrary::GetEditorVRHeadTransform()
```

AST с фрагментами · строки 147–160

```
149 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
150 Ветка препроцессора — #if WITH_EDITOR
151   Объявляет — FString ErrorText(TEXT("Head Transform will be invalid."));
152   Если (const UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
154     Возвращает VPI->GetHeadTransform()
157 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FTransform::Identity;
```

<a id="sym-353401"></a>

## UVPBlueprintLibrary::GetEditorVRRoomTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 163 · function

```
FTransform UVPBlueprintLibrary::GetEditorVRRoomTransform()
```

AST с фрагментами · строки 163–176

```
165 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
166 Ветка препроцессора — #if WITH_EDITOR
167   Объявляет — FString ErrorText(TEXT("Room Transform will be invalid."));
168   Если (const UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
170     Возвращает VPI->GetRoomTransform()
173 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FTransform::Identity;
```

<a id="sym-353402"></a>

## UVPBlueprintLibrary::SetGrabSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 179 · function

```
void UVPBlueprintLibrary::SetGrabSpeed(const float Speed)
```

AST · строки 179–183

```
181 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("VI.DragScale"));
182 Вызывает CVar->Set(Speed)
```

<a id="sym-353403"></a>

## UVPBlueprintLibrary::IsVREditorModeActive

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 186 · function

```
bool UVPBlueprintLibrary::IsVREditorModeActive()
```

AST с фрагментами · строки 186–198

```
188 Ветка препроцессора — #if WITH_EDITOR
189   Если (IVREditorModule::IsAvailable())
191     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IVREditorModule::Get().IsVREditorModeActive();
193     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
197 Возвращает false
```

<a id="sym-353404"></a>

## UVPBlueprintLibrary::GetVREditorLaserHoverLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 201 · function

```
FVector UVPBlueprintLibrary::GetVREditorLaserHoverLocation()
```

AST с фрагментами · строки 201–228

```
203 Ветка препроцессора — #if WITH_EDITOR
204   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("VR laser hit location will be invalid."));
206   Если (const UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
208     Объявляет — const TArray<UViewportInteractor*> Interactors = VPI->GetInteractors();
210     Перебор — for (UViewportInteractor* Interactor : Interactors)
212       Если (UVREditorInteractor* EdInteractor = Cast<UVREditorInteractor>(Interactor))
214         Если (EdInteractor->GetControllerType() == EControllerType::Laser)
219           Возвращает EdInteractor->GetInteractorData().LastHoverLocationOverUI
224   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
227 Возвращает FVector(0)
```

<a id="sym-353405"></a>

## UVPBlueprintLibrary::GetLeftInteractorLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 230 · function

```
FVector UVPBlueprintLibrary::GetLeftInteractorLocation()
```

AST с фрагментами · строки 230–257

```
232 Ветка препроцессора — #if WITH_EDITOR
233   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("VR interactor location will be invalid."));
235   Если (const UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
237     Объявляет — const TArray<UViewportInteractor*> Interactors = VPI->GetInteractors();
239     Перебор — for (UViewportInteractor* Interactor : Interactors)
241       Если (UVREditorInteractor* EdInteractor = Cast<UVREditorInteractor>(Interactor))
243         Если (EdInteractor->GetControllerType() == EControllerType::Laser)
245           Объявляет — const FVector InteractorLocation = EdInteractor->GetInteractorData().Transform.GetLocation();
246           Вызывает UE_LOGF(LogVPUtilities, Verbose , "%ls", *InteractorLocation.ToString())
248           Возвращает InteractorLocation
253   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
256 Возвращает FVector(0)
```

<a id="sym-353406"></a>

## UVPBlueprintLibrary::EditorUndo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 259 · function

```
bool UVPBlueprintLibrary::EditorUndo()
```

AST с фрагментами · строки 259–273

```
261 Ветка препроцессора — #if WITH_EDITOR
262   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("Undo did not execute."));
264   Если (UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
266     Вызывает VPI->Undo()
267     Возвращает true
269   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
272 Возвращает false
```

<a id="sym-353407"></a>

## UVPBlueprintLibrary::EditorRedo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 276 · function

```
bool UVPBlueprintLibrary::EditorRedo()
```

AST с фрагментами · строки 276–290

```
278 Ветка препроцессора — #if WITH_EDITOR
279   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("Redo did not execute."));
281   Если (UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
283     Вызывает VPI->Redo()
284     Возвращает true
286   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
289 Возвращает false
```

<a id="sym-353408"></a>

## UVPBlueprintLibrary::EditorDeleteSelectedObjects

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 293 · function

```
bool UVPBlueprintLibrary::EditorDeleteSelectedObjects()
```

AST с фрагментами · строки 293–307

```
295 Ветка препроцессора — #if WITH_EDITOR
296   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("Delete did not execute."));
298   Если (UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
300     Вызывает VPI->DeleteSelectedObjects()
301     Возвращает true
303   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
306 Возвращает false
```

<a id="sym-353409"></a>

## UVPBlueprintLibrary::EditorDuplicate

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 309 · function

```
bool UVPBlueprintLibrary::EditorDuplicate()
```

AST с фрагментами · строки 309–323

```
311 Ветка препроцессора — #if WITH_EDITOR
312   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ErrorText(TEXT("Duplicate did not execute."));
314   Если (UViewportWorldInteraction* VPI = VPBlueprintLibrary::GetViewportWorldInteraction(ErrorText))
316     Вызывает VPI->Duplicate()
317     Возвращает true
319   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
322 Возвращает false
```

<a id="sym-353410"></a>

## UVPBlueprintLibrary::GetEditorWorld

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 325 · function

```
UWorld * UVPBlueprintLibrary::GetEditorWorld()
```

AST · строки 325–336

```
327 Объявляет — UWorld* World = nullptr;
328 Ветка препроцессора — #if WITH_EDITOR
329   Если (UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>())
331     Записывает в World значение UnrealEditorSubsystem->GetEditorWorld()
335 Возвращает World
```

<a id="sym-353411"></a>

## UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 338 · function

```
void UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd(USplineMeshComponent * SplineMesh)
```

AST с фрагментами · строки 338–348

```
340 Вызывает SplineMesh->SetVisibility(true)
341 Объявляет — const FTransform SplineTransform = SplineMesh->GetComponentTransform();
345 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: XR Creative Framework relevant? SplineMesh->SetEndPosition(SplineTransform.InverseTransformPosition(IsVREditorModeActive() ? GetLeftInteractorLocation(): GetEditorViewportTransform().TransformPosition(FVector(80, 0, -20))));
347 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-353412"></a>

## UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 350 · function

```
void UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable(USplineMeshComponent * SplineMesh)
```

Передаёт управление SplineMesh->SetVisibility с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает SplineMesh->SetVisibility(false)
```

<a id="sym-353413"></a>

## UVPBlueprintLibrary::SortActorsByName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 355 · function

```
void UVPBlueprintLibrary::SortActorsByName(TArray<AActor * > & Actors,bool Ascending)
```

AST · строки 355–366

```
357 Вызывает Algo::Sort(Actors, [](const AActor* A, const AActor* B) { return UE::ComparisonUtility::CompareNaturalOrder(A->GetActorNameOrLabel(), B->GetActorNameOrLabel()) < 0; })
362 Если (!Ascending)
364   Вызывает Algo::Reverse(Actors)
```

<a id="sym-353414"></a>

## UVPBlueprintLibrary::SortActorsByName::__anonc27c84340102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 358 · function

```
UVPBlueprintLibrary::SortActorsByName::__anonc27c84340102(const AActor* A, const AActor* B)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — []
359 Возвращает UE::ComparisonUtility::CompareNaturalOrder(A->GetActorNameOrLabel(), B->GetActorNameOrLabel()) < 0
```

<a id="sym-353415"></a>

## UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 368 · function

```
void UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp(TArray<AVPBookmarkActor * > & Actors,bool Ascending)
```

AST · строки 368–379

```
370 Вызывает Algo::Sort(Actors, [](const AVPBookmarkActor* A, const AVPBookmarkActor* B) { return A->Timestamp < B->Timestamp; })
375 Если (!Ascending)
377   Вызывает Algo::Reverse(Actors)
```

<a id="sym-353416"></a>

## UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp::__anonc27c84340202

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPBlueprintLibrary.cpp, строка 371 · function

```
UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp::__anonc27c84340202(const AVPBookmarkActor* A, const AVPBookmarkActor* B)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — []
372 Возвращает A->Timestamp < B->Timestamp
```

<a id="sym-353417"></a>

## FVPCameraRigSpawnParams::FVPCameraRigSpawnParams

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVPCameraRigSpawnParams::FVPCameraRigSpawnParams()
```

AST · строки 20–25

```
21 Инициализирует — : bUseWorldSpace(true) , bUseFirstPointAsSpawnLocation(false) , LinearApproximationMode(EVPCameraRigSpawnLinearApproximationMode::None) , LinearApproximationParam(1.f)
25 Пустое тело функции.
```

<a id="sym-353418"></a>

## UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 28 · function

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints(UObject * WorldContextObject,const TArray<FTransform> & Points,ESplinePointType::Type InterpType)
```

AST · строки 28–82

```
30 Объявляет — UWorld* World = WorldContextObject ? WorldContextObject->GetWorld() : nullptr;
31 Если (World == nullptr)
33   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints - Unable to get world")
34   Возвращает nullptr
37 Если (Points.Num() <= 1)
39   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints - Too few points")
40   Возвращает nullptr
44 Объявляет — const FTransform& Origin = Points[0];
45 Объявляет — const FTransform OriginInverse = Origin.Inverse();
46 Объявляет — const int32 NumPoints = Points.Num();
47 Объявляет — const float Base = static_cast<float>(NumPoints - 1);
49 Объявляет — ACameraRig_Rail* DollyTrack = World->SpawnActorDeferred<ACameraRig_Rail>(ACameraRig_Rail::StaticClass(), Origin, nullptr, nullptr, ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
51 Объявляет — USplineComponent* SplineComponent = DollyTrack->GetRailSplineComponent();
52 Вызывает SplineComponent->ClearSplinePoints(false)
54 Объявляет — const FVector ArriveTangent = FVector::ZeroVector;
55 Объявляет — const FVector LeaveTangent = FVector::ZeroVector;
56 Цикл — for (int32 i = 0; i < NumPoints; ++i)
58   Объявляет — FTransform LocalTransform = OriginInverse * Points[i];
60   Объявляет — FSplinePoint NewPoint( static_cast<float>(i) / Base, LocalTransform.GetLocation(), ArriveTangent, LeaveTangent, LocalTransform.GetRotation().Rotator(), LocalTransform.GetScale3D(), InterpType );
70   Объявляет — const bool bUpdateSpline = false;
71   Вызывает SplineComponent->AddPoint(NewPoint, bUpdateSpline)
74 Вызывает SplineComponent->UpdateSpline()
81 Возвращает Cast<ACameraRig_Rail>(UGameplayStatics::FinishSpawningActor(DollyTrack, Points[0]))
```

<a id="sym-353419"></a>

## UVPCameraBlueprintLibrary::SpawnDollyTrackFromPointsSmooth

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 85 · function

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnDollyTrackFromPointsSmooth(UObject * WorldContextObject,const TArray<FTransform> & Points,ESplinePointType::Type InterpType)
```

AST · строки 85–135

```
87 Объявляет — ACameraRig_Rail* DollyTrack = SpawnDollyTrackFromPoints(WorldContextObject, Points, InterpType);
89 Если (DollyTrack != nullptr)
91   Объявляет — USplineComponent* SplineComponent = DollyTrack->GetRailSplineComponent();
93   Объявляет — const int32 Substeps = SplineComponent->ReparamStepsPerSegment;
94   Объявляет — const int32 NumPoints = Points.Num();
95   Объявляет — const float Base = static_cast<float>(NumPoints * Substeps - 1);
97   Записывает в SplineComponent->ReparamStepsPerSegment значение 1
101   Объявляет — TArray<FSplinePoint> SplinePoints;
102   Вызывает SplinePoints.Reserve(Points.Num())
104   Объявляет — int32 CurPoint = 0;
105   Цикл — for (int32 i = 0; i < NumPoints; ++i)
107     Цикл — for (int32 j = 0; j < Substeps; ++j, ++CurPoint)
109       Объявляет — const float Step = static_cast<float>(CurPoint);
110       Объявляет — const float DistanceAlongPoint = (Step) / Base;
111       Объявляет — FTransform LocalTransform = SplineComponent->GetTransformAtDistanceAlongSpline(DistanceAlongPoint, ESplineCoordinateSpace::Local, /* bUseScale= */true);
113       Операция — new (SplinePoints) FSplinePoint( Step / Base, LocalTransform.GetLocation(), /* InArriveTangent= */ FVector::ZeroVector, /* InLeaveTangent= */ FVector::ZeroVector, LocalTransform.GetRotation().Rotator(), LocalTransform.GetScale3D(), InterpType )
125   Вызывает SplineComponent->ClearSplinePoints(false)
126   Вызывает SplineComponent->AddPoints(SplinePoints, /* bUpdateSpline= */ true)
134 Возвращает DollyTrack
```

<a id="sym-353420"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 138 · function

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints(UObject * WorldContextObject,const FTransform & RigTransform,const TArray<FVector> & Points,const FVPCameraRigSpawnParams & Params)
```

AST · строки 138–206

```
140 Объявляет — ACameraRig_Rail* CameraRig = nullptr;
142 Объявляет — UWorld* World = WorldContextObject ? WorldContextObject->GetWorld() : nullptr;
143 Если (World == nullptr)
145   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints - Unable to get world")
146   Возвращает CameraRig
149 Если (Points.Num() <= 1)
151   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints - Too few points")
152   Возвращает CameraRig
155 Объявляет — FActorSpawnParameters SpawnParams;
156 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
158 Объявляет — FTransform UseTransform = Params.bUseFirstPointAsSpawnLocation ? FTransform(Points[0]) : RigTransform;
159 Объявляет — ACameraRig_Rail* LocalCameraRig = World->SpawnActor<ACameraRig_Rail>(ACameraRig_Rail::StaticClass(), UseTransform, SpawnParams);
161 Если (LocalCameraRig == nullptr)
163   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints - Failed to spawn camera rig")
164   Возвращает CameraRig
167 Записывает в CameraRig значение LocalCameraRig
169 Объявляет — USplineComponent* SplineComponent = CameraRig->GetRailSplineComponent();
170 Если (SplineComponent == nullptr)
172   Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints - Failed to get Spline")
173   Возвращает CameraRig
176 Объявляет — const ESplineCoordinateSpace::Type CoordinateSpace = Params.bUseWorldSpace ? ESplineCoordinateSpace::World : ESplineCoordinateSpace::Local;
177 Вызывает SplineComponent->SetSplinePoints(Points, CoordinateSpace)
179 Если (Params.LinearApproximationMode != EVPCameraRigSpawnLinearApproximationMode::None)
181   Объявляет — const FSplineCurves CachedLegacySplineData = SplineComponent->GetSplineCurves();
182   Объявляет — TArray<FSplinePositionLinearApproximation> OutPoints;
183   Объявляет — float Density = Params.LinearApproximationParam;
185   Если (Params.LinearApproximationMode == EVPCameraRigSpawnLinearApproximationMode::IntegrationStep)
188     Записывает в Density значение FMath::CeilToFloat(1.f / (CachedLegacySplineData.GetSplineLength() / FMath::Max(KINDA_SMALL_NUMBER, Density)))
191   Вызывает FSplinePositionLinearApproximation::Build(CachedLegacySplineData, OutPoints, Density)
193   Объявляет — TArray<FVector> NewPoints;
194   Вызывает NewPoints.Reserve(OutPoints.Num())
195   Перебор — for (const FSplinePositionLinearApproximation& ApproxPoint : OutPoints)
197     Вызывает NewPoints.Add(ApproxPoint.Position)
202   Вызывает SplineComponent->SetSplinePoints(NewPoints, ESplineCoordinateSpace::Local)
205 Возвращает CameraRig
```

<a id="sym-353421"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 209 · function

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromActors(UObject * WorldContextObject,const FTransform & RigTransform,const TArray<AActor * > & Actors,const FVPCameraRigSpawnParams & Params)
```

AST · строки 209–220

```
211 Объявляет — TArray<FVector> Points;
212 Вызывает Points.Reserve(Actors.Num())
214 Перебор — for (const AActor* Actor : Actors)
216   Вызывает Points.Emplace(Actor->GetTransform().GetLocation())
219 Возвращает SpawnCameraRigFromPoints(WorldContextObject, RigTransform, Points, Params)
```

<a id="sym-353422"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromSelectedActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPCameraBlueprintLibrary.cpp, строка 223 · function

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromSelectedActors(UObject * WorldContextObject,const FTransform & RigTransform,const FVPCameraRigSpawnParams & Params)
```

AST · строки 223–245

```
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (GEditor != nullptr)
228     Объявляет — TArray<AActor*> SelectedActors;
229     Вызывает SelectedActors.Reserve(GEditor->GetSelectedActorCount())
231     Цикл — for (auto It = GEditor->GetSelectedActorIterator(); It; ++It)
233       Если (AActor* Actor = Cast<AActor>(*It))
235         Вызывает SelectedActors.Emplace(Actor)
239     Возвращает SpawnCameraRigFromActors(WorldContextObject, RigTransform, SelectedActors, Params)
243 Вызывает UE_LOGF(LogVPUtilities, Warning, "UVPCameraBlueprintLibrary::SpawnCameraRigFromSelectedActors - Only callable from editor")
244 Возвращает nullptr
```

<a id="sym-353423"></a>

## UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPRenderingBlueprintLibrary.cpp, строка 18 · function

```
void UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType(FSceneViewExtensionIsActiveFunctor & OutIsActiveFunction,bool bPIE,bool bSIE,bool bEditorActive,bool bGamePrimary)
```

AST · строки 18–92

```
25 Записывает в OutIsActiveFunction.IsActiveFunction значение [=]( const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { if (!Context.Viewport) { return TOptional<bool>(); } #if WITH_EDITOR if (GIsEditor && GEditor) { // Activate the SVE if it is a PIE viewport. if (bPIE) { if (Context.Viewport->IsPlayInEditorViewport()) { return TOptional<bool>(true); } } // Activate the SVE if it is the active Editor viewport. if (bEditorActive) { if (GEditor->GetActiveViewport() == Context.Viewport) { return TOptional<bool>(true); } } // Activate the SVE if it is a SIE viewport if (bSIE && GEditor->bIsSimulatingInEditor) { if (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"))) { TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin(); if (LevelEditor.IsValid()) { for (TSharedPtr<SLevelViewport>& AssetViewport : LevelEditor->GetViewports()) { if (AssetViewport->HasPlayInEditorViewport() && (AssetViewport->GetActiveViewport() == Context.Viewport)) { return TOptional<bool>(true); } } } } } } #endif // WITH_EDITOR // Activate the SVE if it is the game's primary viewport. if (bGamePrimary) { if (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine)) { if (GameEngine->SceneViewport.IsValid() && (GameEngine->SceneViewport.Get() == Context.Viewport)) { return TOptional<bool>(true); } } } // If our viewport did not meet any of the criteria to activate the SVE, emit no opinion. return TOptional<bool>(); }
```

<a id="sym-353424"></a>

## UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType::__anonbff177920102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Libraries/VPRenderingBlueprintLibrary.cpp, строка 28 · function

```
UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType::__anonbff177920102( const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context)
```

Лямбда AST · строки 28–91

```
25 Захват лямбды — [=]
29 Если (!Context.Viewport)
31   Возвращает TOptional<bool>()
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (GIsEditor && GEditor)
38     Если (bPIE)
40       Если (Context.Viewport->IsPlayInEditorViewport())
42         Возвращает TOptional<bool>(true)
47     Если (bEditorActive)
49       Если (GEditor->GetActiveViewport() == Context.Viewport)
51         Возвращает TOptional<bool>(true)
56     Если (bSIE && GEditor->bIsSimulatingInEditor)
58       Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
60         Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
62         Если (LevelEditor.IsValid())
64           Перебор — for (TSharedPtr<SLevelViewport>& AssetViewport : LevelEditor->GetViewports())
66             Если (AssetViewport->HasPlayInEditorViewport() && (AssetViewport->GetActiveViewport() == Context.Viewport))
68               Возвращает TOptional<bool>(true)
78 Если (bGamePrimary)
80   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
82     Если (GameEngine->SceneViewport.IsValid() && (GameEngine->SceneViewport.Get() == Context.Viewport))
84       Возвращает TOptional<bool>(true)
90 Возвращает TOptional<bool>()
```

<a id="sym-353425"></a>

## AVPGameMode::ChoosePlayerStart_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPGameMode.cpp, строка 11 · function

```
AActor * AVPGameMode::ChoosePlayerStart_Implementation(AController * Player)
```

AST · строки 11–40

```
13 Записывает в RootActor значение nullptr
15 Объявляет — AWorldSettings* WorldSetting = GetWorld() ? GetWorld()->GetWorldSettings() : nullptr;
16 Если (WorldSetting)
18   Объявляет — UVPWorldAssetUserData* UserData = CastChecked<UVPWorldAssetUserData>(WorldSetting->GetAssetUserDataOfClass(UVPWorldAssetUserData::StaticClass()), ECastCheckedType::NullAllowed);
19   Если (UserData)
21     Записывает в RootActor значение UserData->LastSelectedRootActor.Get()
25 Если (RootActor == nullptr)
27   Если (TActorIterator<AVPRootActor> It(GetWorld()); It)
29     Записывает в RootActor значение *It
33 Объявляет — AActor* Result = RootActor;
34 Если (Result == nullptr)
36   Записывает в Result значение Super::ChoosePlayerStart_Implementation(Player)
39 Возвращает Result
```

<a id="sym-353426"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPUtilitiesModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogVPUtilities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353427"></a>

## UE::VPUtilities::Private::EvaluateRole

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPUtilitiesModule.cpp, строка 19 · function

```
bool UE::VPUtilities::Private::EvaluateRole(const FGameplayTagContainer & Container)
```

AST · строки 19–35

```
21 Объявляет — UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
22 Если (!VPRolesSubsystem)
24   Возвращает false
27 Цикл — for (auto It = Container.CreateConstIterator(); It; ++It)
29   Если (VPRolesSubsystem->HasActiveRole(*It))
31     Возвращает true
34 Возвращает false
```

<a id="sym-353428"></a>

## FVPUtilitiesModule::StartupModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPUtilitiesModule.cpp, строка 45 · function

```
void FVPUtilitiesModule::StartupModule()
```

AST · строки 45–49

```
47 Вызывает UE::ConcertClient::VPRoleEvaluator().BindStatic( &UE::VPUtilities::Private::EvaluateRole )
```

<a id="sym-353429"></a>

## FVPUtilitiesModule::ShutdownModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPUtilitiesModule.cpp, строка 51 · function

```
void FVPUtilitiesModule::ShutdownModule()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-353430"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/VPUtilitiesModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPUtilities,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353431"></a>

## UVPAssetThumbnailWrapperWidget::SetEditorThumbnailResolution

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 16 · function

```
void UVPAssetThumbnailWrapperWidget::SetEditorThumbnailResolution(const FIntPoint & NewResolution)
```

AST · строки 16–24

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Если (AssetWidget)
21     Вызывает ExactCast<UAssetThumbnailWidget>(AssetWidget)->SetResolution(NewResolution)
```

<a id="sym-353432"></a>

## UVPAssetThumbnailWrapperWidget::GetEditorThumbnailResolution

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 26 · function

```
FIntPoint UVPAssetThumbnailWrapperWidget::GetEditorThumbnailResolution() const
```

AST · строки 26–35

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Если (AssetWidget)
31     Возвращает ExactCast<UAssetThumbnailWidget>(AssetWidget)->GetResolution()
34 Возвращает FIntPoint::ZeroValue
```

<a id="sym-353433"></a>

## UVPAssetThumbnailWrapperWidget::GetEditorAssetWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 37 · function

```
UObject * UVPAssetThumbnailWrapperWidget::GetEditorAssetWidget() const
```

AST · строки 37–44

```
39 Ветка препроцессора — #if WITH_EDITOR
40   Возвращает AssetWidget
41   Ветка препроцессора — #else
42     Возвращает nullptr
```

<a id="sym-353434"></a>

## UVPAssetThumbnailWrapperWidget::SetAsset

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 46 · function

```
void UVPAssetThumbnailWrapperWidget::SetAsset(const FAssetData & AssetData)
```

AST · строки 46–54

```
48 Ветка препроцессора — #if WITH_EDITOR
49   Если (AssetWidget)
51     Вызывает ExactCast<UAssetThumbnailWidget>(AssetWidget)->SetAsset(AssetData)
```

<a id="sym-353435"></a>

## UVPAssetThumbnailWrapperWidget::SetAssetByObject

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 56 · function

```
void UVPAssetThumbnailWrapperWidget::SetAssetByObject(UObject * Object)
```

AST · строки 56–64

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Если (AssetWidget)
61     Вызывает ExactCast<UAssetThumbnailWidget>(AssetWidget)->SetAssetByObject(Object)
```

<a id="sym-353436"></a>

## UVPAssetThumbnailWrapperWidget::SetFallbackBrush

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 66 · function

```
void UVPAssetThumbnailWrapperWidget::SetFallbackBrush(const FSlateBrush & NewFallbackBrush)
```

AST · строки 66–70

```
68 Записывает в FallbackBrush значение NewFallbackBrush
69 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-353437"></a>

## UVPAssetThumbnailWrapperWidget::SetDisplayMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 72 · function

```
void UVPAssetThumbnailWrapperWidget::SetDisplayMode(EAssetThumbnailDisplayMode Mode)
```

AST · строки 72–78

```
74 Ветка препроцессора — #if WITH_EDITOR
75   Записывает в DisplayMode значение Mode
76   Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-353438"></a>

## UVPAssetThumbnailWrapperWidget::SynchronizeProperties

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 80 · function

```
void UVPAssetThumbnailWrapperWidget::SynchronizeProperties()
```

AST · строки 80–90

```
82 Вызывает Super::SynchronizeProperties()
83 Ветка препроцессора — #if WITH_EDITOR
84   Если (AssetWidget)
86     Вызывает ExactCast<UAssetThumbnailWidget>(AssetWidget)->SynchronizeProperties()
89 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-353439"></a>

## UVPAssetThumbnailWrapperWidget::ReleaseSlateResources

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 92 · function

```
void UVPAssetThumbnailWrapperWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 92–105

```
94 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (AssetWidget)
99     Вызывает ExactCast<UAssetThumbnailWidget>(AssetWidget)->ReleaseSlateResources(bReleaseChildren)
100     Записывает в AssetWidget значение nullptr
103 Вызывает Fallback.Reset()
104 Вызывает Content.Reset()
```

<a id="sym-353440"></a>

## UVPAssetThumbnailWrapperWidget::RebuildWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 107 · function

```
TSharedRef<SWidget> UVPAssetThumbnailWrapperWidget::RebuildWidget()
```

AST с фрагментами · строки 107–128

```
109 Ветка препроцессора — #if WITH_EDITOR
110   Записывает в AssetWidget значение NewObject<UAssetThumbnailWidget>(this)
113 Записывает в Content значение SNew(SWidgetSwitcher) .WidgetIndex(0)
115 Ветка препроцессора — #if WITH_EDITOR
116   Операция — +SWidgetSwitcher::Slot() [ ExactCast<UAssetThumbnailWidget>(AssetWidget)->RebuildWidget() ]
121 Операция — +SWidgetSwitcher::Slot() [ SAssignNew(Fallback, SImage) ]
126 Вызывает UpdateNativeAssetThumbnailWidget()
127 Возвращает Content.ToSharedRef()
```

<a id="sym-353441"></a>

## UVPAssetThumbnailWrapperWidget::GetPaletteCategory

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 131 · function

```
const FText UVPAssetThumbnailWrapperWidget::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "VirtualProduction", "Virtual Production". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает LOCTEXT("VirtualProduction", "Virtual Production")
```

<a id="sym-353442"></a>

## UVPAssetThumbnailWrapperWidget::UpdateNativeAssetThumbnailWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Private/Widgets/VPAssetThumbnailWrapperWidget.cpp, строка 137 · function

```
void UVPAssetThumbnailWrapperWidget::UpdateNativeAssetThumbnailWidget()
```

AST · строки 137–144

```
139 Вызывает Fallback->SetImage(&FallbackBrush)
141 Ветка препроцессора — #if WITH_EDITOR
142   Вызывает Content->SetActiveWidgetIndex(static_cast<int32>(DisplayMode))
```

<a id="sym-353443"></a>

## AVPBookmarkActor::AVPBookmarkActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 28 · prototype

```
AVPBookmarkActor::AVPBookmarkActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0354.md#sym-353346)

<a id="sym-353444"></a>

## AVPBookmarkActor::UpdateBookmarkColor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 80 · prototype

```
void AVPBookmarkActor::UpdateBookmarkColor(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0354.md#sym-353359)

Комментарий исходника

```
Update the mesh color and BookmarkColor variable. Intended for use with multiuser initialization
```

<a id="sym-353445"></a>

## AVPBookmarkActor::CaptureSnapshot

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 90 · prototype

```
void AVPBookmarkActor::CaptureSnapshot()
```

[Разбор связанной реализации](symbols-0354.md#sym-353348)

Комментарий исходника

```
Update SnapshotTexture captured via SceneCaptureComponent
```

<a id="sym-353446"></a>

## AVPBookmarkActor::UpdateTimestamp

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 94 · prototype

```
void AVPBookmarkActor::UpdateTimestamp()
```

[Разбор связанной реализации](symbols-0354.md#sym-353350)

Комментарий исходника

```
Update Timestamp property with current time
```

<a id="sym-353447"></a>

## AVPBookmarkActor::OnBookmarkActivation_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 99 · prototype

```
void AVPBookmarkActor::OnBookmarkActivation_Implementation(UVPBookmark * Bookmark,bool bActivate)
```

[Разбор связанной реализации](symbols-0354.md#sym-353351)

<a id="sym-353448"></a>

## AVPBookmarkActor::OnBookmarkChanged_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 102 · prototype

```
void AVPBookmarkActor::OnBookmarkChanged_Implementation(UVPBookmark * Bookmark)
```

[Разбор связанной реализации](symbols-0354.md#sym-353352)

<a id="sym-353449"></a>

## AVPBookmarkActor::UpdateBookmarkSplineMeshIndicator_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 105 · prototype

```
void AVPBookmarkActor::UpdateBookmarkSplineMeshIndicator_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353353)

<a id="sym-353450"></a>

## AVPBookmarkActor::HideBookmarkSplineMeshIndicator_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 108 · prototype

```
void AVPBookmarkActor::HideBookmarkSplineMeshIndicator_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353354)

<a id="sym-353451"></a>

## AVPBookmarkActor::GenerateBookmarkName_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 111 · prototype

```
void AVPBookmarkActor::GenerateBookmarkName_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353355)

<a id="sym-353452"></a>

## AVPBookmarkActor::OnActorDroppedFromCarry_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 117 · prototype

```
void AVPBookmarkActor::OnActorDroppedFromCarry_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353356)

<a id="sym-353453"></a>

## AVPBookmarkActor::OnActorSelectedForTransform_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 120 · prototype

```
void AVPBookmarkActor::OnActorSelectedForTransform_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353357)

<a id="sym-353454"></a>

## AVPBookmarkActor::OnActorDroppedFromTransform_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 123 · prototype

```
void AVPBookmarkActor::OnActorDroppedFromTransform_Implementation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353358)

<a id="sym-353455"></a>

## AVPBookmarkActor::PostRegisterAllComponents

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 127 · prototype

```
void AVPBookmarkActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0354.md#sym-353361)

<a id="sym-353456"></a>

## AVPBookmarkActor::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 129 · prototype

```
void AVPBookmarkActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0354.md#sym-353347)

<a id="sym-353457"></a>

## AVPBookmarkActor::PostEditChangeProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPBookmarkActor.h, строка 132 · prototype

```
void AVPBookmarkActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0354.md#sym-353360)

<a id="sym-353458"></a>

## AFullScreenUserWidgetActor::AFullScreenUserWidgetActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 21 · prototype

```
AFullScreenUserWidgetActor::AFullScreenUserWidgetActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0354.md#sym-353362)

<a id="sym-353459"></a>

## AFullScreenUserWidgetActor::PostInitializeComponents

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 24 · prototype

```
void AFullScreenUserWidgetActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0354.md#sym-353363)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-353460"></a>

## AFullScreenUserWidgetActor::PostLoad

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 25 · prototype

```
void AFullScreenUserWidgetActor::PostLoad()
```

[Разбор связанной реализации](symbols-0354.md#sym-353364)

<a id="sym-353461"></a>

## AFullScreenUserWidgetActor::PostActorCreated

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 26 · prototype

```
void AFullScreenUserWidgetActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0354.md#sym-353365)

<a id="sym-353462"></a>

## AFullScreenUserWidgetActor::Destroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 27 · prototype

```
void AFullScreenUserWidgetActor::Destroyed()
```

[Разбор связанной реализации](symbols-0354.md#sym-353366)

<a id="sym-353463"></a>

## AFullScreenUserWidgetActor::BeginPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 29 · prototype

```
void AFullScreenUserWidgetActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0354.md#sym-353367)

<a id="sym-353464"></a>

## AFullScreenUserWidgetActor::EndPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 30 · prototype

```
void AFullScreenUserWidgetActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0354.md#sym-353368)

<a id="sym-353465"></a>

## AFullScreenUserWidgetActor::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 31 · prototype

```
void AFullScreenUserWidgetActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0354.md#sym-353369)

<a id="sym-353466"></a>

## AFullScreenUserWidgetActor::ShouldTickIfViewportsOnly

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 34 · function

```
bool AFullScreenUserWidgetActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-353467"></a>

## AFullScreenUserWidgetActor::GetUserWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 40 · prototype

```
UUserWidget * AFullScreenUserWidgetActor::GetUserWidget() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353372)

Комментарий исходника

```
Get a pointer to the inner user widget
```

<a id="sym-353468"></a>

## AFullScreenUserWidgetActor::RequestEditorDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 43 · prototype

```
void AFullScreenUserWidgetActor::RequestEditorDisplay()
```

[Разбор связанной реализации](symbols-0354.md#sym-353370)

<a id="sym-353469"></a>

## AFullScreenUserWidgetActor::RequestGameDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPFullScreenUserWidgetActor.h, строка 44 · prototype

```
void AFullScreenUserWidgetActor::RequestGameDisplay()
```

[Разбор связанной реализации](symbols-0354.md#sym-353371)

<a id="sym-353470"></a>

## AVPPassthroughPostProcessVolume::AVPPassthroughPostProcessVolume

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPPassthroughPostProcessVolume.h, строка 19 · function

```
AVPPassthroughPostProcessVolume::AVPPassthroughPostProcessVolume()
```

AST · строки 19–71

```
21 Записывает в BlendWeight значение 1.f
22 Записывает в bUnbound значение true
24 Записывает в Settings.bOverride_BloomIntensity значение 1
25 Записывает в Settings.BloomIntensity значение 0.f
27 Записывает в Settings.bOverride_AutoExposureMethod значение 1
28 Записывает в Settings.AutoExposureMethod значение EAutoExposureMethod::AEM_Manual
30 Записывает в Settings.bOverride_AutoExposureBias значение 1
31 Записывает в Settings.AutoExposureBias значение 0.f
33 Записывает в Settings.bOverride_AutoExposureApplyPhysicalCameraExposure значение 1
34 Записывает в Settings.AutoExposureApplyPhysicalCameraExposure значение 0
36 Записывает в Settings.bOverride_LocalExposureHighlightContrastScale значение 1
37 Записывает в Settings.LocalExposureHighlightContrastScale значение 1.f
39 Записывает в Settings.bOverride_LocalExposureShadowContrastScale значение 1
40 Записывает в Settings.LocalExposureShadowContrastScale значение 1.f
42 Записывает в Settings.bOverride_LocalExposureDetailStrength значение 1
43 Записывает в Settings.LocalExposureDetailStrength значение 1.f
45 Записывает в Settings.bOverride_LensFlareIntensity значение 1
46 Записывает в Settings.LensFlareIntensity значение 0.f
48 Записывает в Settings.bOverride_ExpandGamut значение 1
49 Записывает в Settings.ExpandGamut значение 0.f
51 Записывает в Settings.bOverride_ToneCurveAmount значение 1
52 Записывает в Settings.ToneCurveAmount значение 0.f
54 Записывает в Settings.bOverride_BlueCorrection значение 1
55 Записывает в Settings.BlueCorrection значение 0.f
57 Записывает в Settings.bOverride_VignetteIntensity значение 1
58 Записывает в Settings.VignetteIntensity значение 0.f
60 Записывает в Settings.bOverride_FilmGrainIntensity значение 1
61 Записывает в Settings.FilmGrainIntensity значение 0.0f
63 Записывает в Settings.bOverride_SceneFringeIntensity значение 1
64 Записывает в Settings.SceneFringeIntensity значение 0.0f
66 Записывает в Settings.bOverride_LumenFinalGatherScreenTraces значение 1
67 Записывает в Settings.LumenFinalGatherScreenTraces значение 0
69 Записывает в Settings.bOverride_LumenReflectionsScreenTraces значение 1
70 Записывает в Settings.LumenReflectionsScreenTraces значение 0
```

<a id="sym-353471"></a>

## AVPRootActor::AVPRootActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 28 · prototype

```
AVPRootActor::AVPRootActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0354.md#sym-353373)

<a id="sym-353472"></a>

## AVPRootActor::GetCineCameraActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 63 · prototype

```
ACineCameraActor * AVPRootActor::GetCineCameraActor() const
```

Явное объявление · строки 63–63

```
63 Событие AVPRootActor::GetCineCameraActor допускает переопределение в Blueprint. Нативная точка реализации — GetCineCameraActor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353377)

<a id="sym-353473"></a>

## AVPRootActor::BeginPlay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 65 · prototype

```
void AVPRootActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0354.md#sym-353375)

<a id="sym-353474"></a>

## AVPRootActor::ToggleComponentsVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 69 · prototype

```
void AVPRootActor::ToggleComponentsVisibility()
```

[Разбор связанной реализации](symbols-0354.md#sym-353378)

<a id="sym-353475"></a>

## AVPRootActor::MoveLevelToRootActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 72 · prototype

```
void AVPRootActor::MoveLevelToRootActor()
```

[Разбор связанной реализации](symbols-0354.md#sym-353379)

<a id="sym-353476"></a>

## AVPRootActor::CheckForErrors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 74 · prototype

```
void AVPRootActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-0354.md#sym-353381)

<a id="sym-353477"></a>

## AVPRootActor::PostEditMove

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 75 · prototype

```
void AVPRootActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0354.md#sym-353383)

<a id="sym-353478"></a>

## AVPRootActor::PostEditChangeChainProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 76 · prototype

```
void AVPRootActor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0354.md#sym-353382)

<a id="sym-353479"></a>

## AVPRootActor::SetComponentsVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPRootActor.h, строка 80 · prototype

```
void AVPRootActor::SetComponentsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0354.md#sym-353384)

<a id="sym-353480"></a>

## AVPViewportTickableActorBase::AVPViewportTickableActorBase

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 30 · prototype

```
AVPViewportTickableActorBase::AVPViewportTickableActorBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0354.md#sym-353385)

<a id="sym-353481"></a>

## AVPViewportTickableActorBase::EditorTick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 33 · prototype

```
void AVPViewportTickableActorBase::EditorTick(float DeltaSeconds)
```

Явное объявление · строки 33–33

```
33 Событие AVPViewportTickableActorBase::EditorTick допускает переопределение в Blueprint. Нативная точка реализации — EditorTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353390)

<a id="sym-353482"></a>

## AVPViewportTickableActorBase::EditorDestroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 36 · prototype

```
void AVPViewportTickableActorBase::EditorDestroyed()
```

Явное объявление · строки 36–36

```
36 Событие AVPViewportTickableActorBase::EditorDestroyed допускает переопределение в Blueprint. Нативная точка реализации — EditorDestroyed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353391)

<a id="sym-353483"></a>

## AVPViewportTickableActorBase::EditorLockLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 40 · prototype

```
void AVPViewportTickableActorBase::EditorLockLocation(bool bSetLockLocation)
```

[Разбор связанной реализации](symbols-0354.md#sym-353389)

Комментарий исходника

```
Sets the LockLocation variable to disable movement from the translation gizmo
```

<a id="sym-353484"></a>

## AVPViewportTickableActorBase::ShouldTickIfViewportsOnly

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 52 · prototype

```
bool AVPViewportTickableActorBase::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353386)

Комментарий исходника

```
If true, actor is ticked even if TickType==LEVELTICK_ViewportsOnly
```

<a id="sym-353485"></a>

## AVPViewportTickableActorBase::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 53 · prototype

```
void AVPViewportTickableActorBase::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0354.md#sym-353387)

<a id="sym-353486"></a>

## AVPViewportTickableActorBase::Destroyed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Actors/VPViewportTickableActorBase.h, строка 54 · prototype

```
void AVPViewportTickableActorBase::Destroyed()
```

[Разбор связанной реализации](symbols-0354.md#sym-353388)

<a id="sym-353487"></a>

## IVPContextMenuProvider::OnCreateContextMenu

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/IVPContextMenuProvider.h, строка 26 · prototype

```
void IVPContextMenuProvider::OnCreateContextMenu()
```

Явное объявление · строки 26–26

```
26 Событие IVPContextMenuProvider::OnCreateContextMenu допускает переопределение в Blueprint. Нативная точка реализации — OnCreateContextMenu_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353488"></a>

## IVPInteraction::OnActorDroppedFromCarry

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/IVPInteraction.h, строка 29 · prototype

```
void IVPInteraction::OnActorDroppedFromCarry()
```

Явное объявление · строки 29–29

```
29 Событие IVPInteraction::OnActorDroppedFromCarry допускает переопределение в Blueprint. Нативная точка реализации — OnActorDroppedFromCarry_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353489"></a>

## IVPInteraction::OnActorSelectedForTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/IVPInteraction.h, строка 34 · prototype

```
void IVPInteraction::OnActorSelectedForTransform()
```

Явное объявление · строки 34–34

```
34 Событие IVPInteraction::OnActorSelectedForTransform допускает переопределение в Blueprint. Нативная точка реализации — OnActorSelectedForTransform_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353490"></a>

## IVPInteraction::OnActorDroppedFromTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/IVPInteraction.h, строка 39 · prototype

```
void IVPInteraction::OnActorDroppedFromTransform()
```

Явное объявление · строки 39–39

```
39 Событие IVPInteraction::OnActorDroppedFromTransform допускает переопределение в Blueprint. Нативная точка реализации — OnActorDroppedFromTransform_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-353491"></a>

## UVPBlueprintLibrary::Refresh3DEditorViewport

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 29 · prototype

```
void UVPBlueprintLibrary::Refresh3DEditorViewport()
```

[Разбор связанной реализации](symbols-0354.md#sym-353394)

Комментарий исходника

```
Refresh the desktop 3D viewport so that it updates changes even when not set to 'Realtime'
```

<a id="sym-353492"></a>

## UVPBlueprintLibrary::SpawnVPTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 33 · prototype

```
AVPViewportTickableActorBase * UVPBlueprintLibrary::SpawnVPTickableActor(UObject * ContextObject,const TSubclassOf<AVPViewportTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

[Разбор связанной реализации](symbols-0354.md#sym-353395)

Комментарий исходника

```
Spawn a virtual production tickable actor
```

<a id="sym-353493"></a>

## UVPBlueprintLibrary::SpawnBookmarkAtCurrentLevelEditorPosition

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 37 · prototype

```
AActor * UVPBlueprintLibrary::SpawnBookmarkAtCurrentLevelEditorPosition(const TSubclassOf<AActor> ActorClass,const FVPBookmarkCreationContext CreationContext,const FVector Offset,const bool bFlattenRotation=true)
```

[Разбор связанной реализации](symbols-0354.md#sym-353396)

Комментарий исходника

```
Spawn a virtual production bookmark
```

<a id="sym-353494"></a>

## UVPBlueprintLibrary::JumpToBookmarkInLevelEditor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 41 · prototype

```
bool UVPBlueprintLibrary::JumpToBookmarkInLevelEditor(const UVPBookmark * Bookmark)
```

[Разбор связанной реализации](symbols-0354.md#sym-353397)

Комментарий исходника

```
Jump to a virtual production bookmark
```

<a id="sym-353495"></a>

## UVPBlueprintLibrary::GetVirtualProductionRole

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 45 · prototype

```
FGameplayTagContainer UVPBlueprintLibrary::GetVirtualProductionRole()
```

[Разбор связанной реализации](symbols-0354.md#sym-353398)

Комментарий исходника

```
The machine role(s) in a virtual production context.
```

<a id="sym-353496"></a>

## UVPBlueprintLibrary::GetEditorViewportTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 49 · prototype

```
FTransform UVPBlueprintLibrary::GetEditorViewportTransform()
```

[Разбор связанной реализации](symbols-0354.md#sym-353399)

Комментарий исходника

```
Get the location of the 2D viewport camera
```

<a id="sym-353497"></a>

## UVPBlueprintLibrary::GetEditorVRHeadTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 54 · prototype

```
FTransform UVPBlueprintLibrary::GetEditorVRHeadTransform()
```

[Разбор связанной реализации](symbols-0354.md#sym-353400)

Комментарий исходника

```
Get the location of the VR HMD
```

<a id="sym-353498"></a>

## UVPBlueprintLibrary::GetEditorVRRoomTransform

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 59 · prototype

```
FTransform UVPBlueprintLibrary::GetEditorVRRoomTransform()
```

[Разбор связанной реализации](symbols-0354.md#sym-353401)

Комментарий исходника

```
Get the VR room transform (the playable area shown as a wireframe cage on Vive and Rift
```

<a id="sym-353499"></a>

## UVPBlueprintLibrary::SetGrabSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 64 · prototype

```
void UVPBlueprintLibrary::SetGrabSpeed(const float Speed)
```

[Разбор связанной реализации](symbols-0354.md#sym-353402)

Комментарий исходника

```
Set the VR grab speed cvar
```

<a id="sym-353500"></a>

## UVPBlueprintLibrary::IsVREditorModeActive

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 69 · prototype

```
bool UVPBlueprintLibrary::IsVREditorModeActive()
```

[Разбор связанной реализации](symbols-0354.md#sym-353403)

Комментарий исходника

```
Get whether the user is in editor VR mode
```

<a id="sym-353501"></a>

## UVPBlueprintLibrary::GetVREditorLaserHoverLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 74 · prototype

```
FVector UVPBlueprintLibrary::GetVREditorLaserHoverLocation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353404)

Комментарий исходника

```
Get the hitlocation of the interaction controller's laser pointer, in world space
```

<a id="sym-353502"></a>

## UVPBlueprintLibrary::GetLeftInteractorLocation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 79 · prototype

```
FVector UVPBlueprintLibrary::GetLeftInteractorLocation()
```

[Разбор связанной реализации](symbols-0354.md#sym-353405)

Комментарий исходника

```
Get the location of the left interactor, in world space
```

<a id="sym-353503"></a>

## UVPBlueprintLibrary::EditorUndo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 83 · prototype

```
bool UVPBlueprintLibrary::EditorUndo()
```

[Разбор связанной реализации](symbols-0354.md#sym-353406)

Комментарий исходника

```
Trigger an UnrealEd Undo
```

<a id="sym-353504"></a>

## UVPBlueprintLibrary::EditorRedo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 87 · prototype

```
bool UVPBlueprintLibrary::EditorRedo()
```

[Разбор связанной реализации](symbols-0354.md#sym-353407)

Комментарий исходника

```
Trigger an UnrealEd Redo
```

<a id="sym-353505"></a>

## UVPBlueprintLibrary::EditorDuplicate

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 92 · prototype

```
bool UVPBlueprintLibrary::EditorDuplicate()
```

[Разбор связанной реализации](symbols-0354.md#sym-353409)

Комментарий исходника

```
Trigger an UnrealEd Duplicate
```

<a id="sym-353506"></a>

## UVPBlueprintLibrary::EditorDeleteSelectedObjects

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 97 · prototype

```
bool UVPBlueprintLibrary::EditorDeleteSelectedObjects()
```

[Разбор связанной реализации](symbols-0354.md#sym-353408)

Комментарий исходника

```
Trigger an UnrealEd Delete
```

<a id="sym-353507"></a>

## UVPBlueprintLibrary::GetEditorWorld

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 104 · prototype

```
UWorld * UVPBlueprintLibrary::GetEditorWorld()
```

[Разбор связанной реализации](symbols-0354.md#sym-353410)

Комментарий исходника

```
Wrapper around UUnrealEditorSubsystem::GetEditorWorld.
Used because you can't get the subsystem without being an editor utility actor.
```

<a id="sym-353508"></a>

## UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 107 · prototype

```
void UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorSetStartAndEnd(USplineMeshComponent * SplineMesh)
```

[Разбор связанной реализации](symbols-0354.md#sym-353411)

<a id="sym-353509"></a>

## UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 110 · prototype

```
void UVPBlueprintLibrary::VPBookmarkSplineMeshIndicatorDisable(USplineMeshComponent * SplineMesh)
```

[Разбор связанной реализации](symbols-0354.md#sym-353412)

<a id="sym-353510"></a>

## UVPBlueprintLibrary::SortActorsByName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 114 · prototype

```
void UVPBlueprintLibrary::SortActorsByName(TArray<AActor * > & Actors,bool Ascending=true)
```

[Разбор связанной реализации](symbols-0354.md#sym-353413)

Комментарий исходника

```
Sort actors by actor label
```

<a id="sym-353511"></a>

## UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPBlueprintLibrary.h, строка 118 · prototype

```
void UVPBlueprintLibrary::SortVPBookmarkActorsByTimestamp(TArray<AVPBookmarkActor * > & Actors,bool Ascending=true)
```

[Разбор связанной реализации](symbols-0354.md#sym-353415)

Комментарий исходника

```
Sort VPBookmarkActors by Timestamp parameter
```

<a id="sym-353512"></a>

## FVPCameraRigSpawnParams::FVPCameraRigSpawnParams

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 28 · prototype

```
FVPCameraRigSpawnParams::FVPCameraRigSpawnParams()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается FVPCameraRigSpawnParams(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-353513"></a>

## UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 75 · prototype

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnDollyTrackFromPoints(UObject * WorldContextObject,const TArray<FTransform> & Points,ESplinePointType::Type InterpType=ESplinePointType::Linear)
```

[Разбор связанной реализации](symbols-0354.md#sym-353418)

<a id="sym-353514"></a>

## UVPCameraBlueprintLibrary::SpawnDollyTrackFromPointsSmooth

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 79 · prototype

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnDollyTrackFromPointsSmooth(UObject * WorldContextObject,const TArray<FTransform> & Points,ESplinePointType::Type InterpType=ESplinePointType::Linear)
```

[Разбор связанной реализации](symbols-0354.md#sym-353419)

<a id="sym-353515"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 83 · prototype

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromActors(UObject * WorldContextObject,const FTransform & RigTransform,const TArray<AActor * > & Actors,const FVPCameraRigSpawnParams & Params)
```

[Разбор связанной реализации](symbols-0354.md#sym-353421)

<a id="sym-353516"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 87 · prototype

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromPoints(UObject * WorldContextObject,const FTransform & RigTransform,const TArray<FVector> & Points,const FVPCameraRigSpawnParams & Params)
```

[Разбор связанной реализации](symbols-0354.md#sym-353420)

<a id="sym-353517"></a>

## UVPCameraBlueprintLibrary::SpawnCameraRigFromSelectedActors

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPCameraBlueprintLibrary.h, строка 91 · prototype

```
ACameraRig_Rail * UVPCameraBlueprintLibrary::SpawnCameraRigFromSelectedActors(UObject * WorldContextObject,const FTransform & RigTransform,const FVPCameraRigSpawnParams & Params)
```

[Разбор связанной реализации](symbols-0354.md#sym-353422)

<a id="sym-353518"></a>

## UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Libraries/VPRenderingBlueprintLibrary.h, строка 29 · prototype

```
void UVPRenderingBlueprintLibrary::GenerateSceneViewExtensionIsActiveFunctorForViewportType(FSceneViewExtensionIsActiveFunctor & OutIsActiveFunction,bool bPIE=false,bool bSIE=false,bool bEditorActive=false,bool bGamePrimary=false)
```

[Разбор связанной реализации](symbols-0354.md#sym-353423)

Комментарий исходника

```
Returns a functor to activate a scene view extension when the FViewport in the SceneViewExtensionContext is selectively:
- PIE
- SIE
- Editor's active
- Game's primary
If it is none of the above, it emits no opinion about activating the Scene View Extension.
```

<a id="sym-353519"></a>

## AVPGameMode::GetRootActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/VPGameMode.h, строка 29 · function

```
AVPRootActor * AVPGameMode::GetRootActor() const
```

AST · строки 29–29

```
29 Возвращает RootActor
```

<a id="sym-353520"></a>

## AVPGameMode::ChoosePlayerStart_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/VPGameMode.h, строка 32 · prototype

```
AActor * AVPGameMode::ChoosePlayerStart_Implementation(AController * Player)
```

[Разбор связанной реализации](symbols-0354.md#sym-353425)

<a id="sym-353521"></a>

## UVPAssetThumbnailWrapperWidget::SetEditorThumbnailResolution

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 32 · prototype

```
void UVPAssetThumbnailWrapperWidget::SetEditorThumbnailResolution(const FIntPoint & NewResolution)
```

[Разбор связанной реализации](symbols-0354.md#sym-353431)

Комментарий исходника

```
Sets the resolution of the editor thumbnail
```

<a id="sym-353522"></a>

## UVPAssetThumbnailWrapperWidget::GetEditorThumbnailResolution

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 34 · prototype

```
FIntPoint UVPAssetThumbnailWrapperWidget::GetEditorThumbnailResolution() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353432)

<a id="sym-353523"></a>

## UVPAssetThumbnailWrapperWidget::GetEditorAssetWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 41 · prototype

```
UObject * UVPAssetThumbnailWrapperWidget::GetEditorAssetWidget() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353433)

Комментарий исходника

```
Gets the widget used for displaying in editor. Returns nullptr in non-editor builds.
This type must be cast to UAssetThumbnailWidget manually (due to Unreal Header Tool restrictions).
```

<a id="sym-353524"></a>

## UVPAssetThumbnailWrapperWidget::SetAsset

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 45 · prototype

```
void UVPAssetThumbnailWrapperWidget::SetAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0354.md#sym-353434)

Комментарий исходника

```
Sets the asset to display. Has no effect in non-editor builds.
```

<a id="sym-353525"></a>

## UVPAssetThumbnailWrapperWidget::SetAssetByObject

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 48 · prototype

```
void UVPAssetThumbnailWrapperWidget::SetAssetByObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0354.md#sym-353435)

Комментарий исходника

```
Sets the asset to display. Has no effect in non-editor builds.
```

<a id="sym-353526"></a>

## UVPAssetThumbnailWrapperWidget::SetFallbackBrush

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 52 · prototype

```
void UVPAssetThumbnailWrapperWidget::SetFallbackBrush(const FSlateBrush & NewFallbackBrush)
```

[Разбор связанной реализации](symbols-0354.md#sym-353436)

Комментарий исходника

```
Sets the fallback image to display.
```

<a id="sym-353527"></a>

## UVPAssetThumbnailWrapperWidget::GetFallbackBrush

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 54 · function

```
FSlateBrush UVPAssetThumbnailWrapperWidget::GetFallbackBrush() const
```

AST · строки 54–54

```
54 Возвращает FallbackBrush
```

<a id="sym-353528"></a>

## UVPAssetThumbnailWrapperWidget::SetDisplayMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 58 · prototype

```
void UVPAssetThumbnailWrapperWidget::SetDisplayMode(EAssetThumbnailDisplayMode Mode=EAssetThumbnailDisplayMode::FallbackImage)
```

[Разбор связанной реализации](symbols-0354.md#sym-353437)

Комментарий исходника

```
Sets the display mode. Only has an effect in editor builds because packaged games always display in FallbackImage mode.
```

<a id="sym-353529"></a>

## UVPAssetThumbnailWrapperWidget::SynchronizeProperties

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 61 · prototype

```
void UVPAssetThumbnailWrapperWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0354.md#sym-353438)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-353530"></a>

## UVPAssetThumbnailWrapperWidget::ReleaseSlateResources

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 62 · prototype

```
void UVPAssetThumbnailWrapperWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0354.md#sym-353439)

<a id="sym-353531"></a>

## UVPAssetThumbnailWrapperWidget::RebuildWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 63 · prototype

```
TSharedRef<SWidget> UVPAssetThumbnailWrapperWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0354.md#sym-353440)

<a id="sym-353532"></a>

## UVPAssetThumbnailWrapperWidget::GetPaletteCategory

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 65 · prototype

```
const FText UVPAssetThumbnailWrapperWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0354.md#sym-353441)

<a id="sym-353533"></a>

## UVPAssetThumbnailWrapperWidget::UpdateNativeAssetThumbnailWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilities/Public/Widgets/VPAssetThumbnailWrapperWidget.h, строка 92 · prototype

```
void UVPAssetThumbnailWrapperWidget::UpdateNativeAssetThumbnailWidget()
```

[Разбор связанной реализации](symbols-0354.md#sym-353442)

Комментарий исходника

```
Updates or creates ThumbnailRenderer and sets the contents of DisplayedWidget.
```

<a id="sym-353534"></a>

## GenlockProviderUtils::GetCustomTimeStep

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 29 · prototype

```
UEngineCustomTimeStep * GenlockProviderUtils::GetCustomTimeStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353549)

Комментарий исходника

```
Get a access to the Custom time step
@return A pointer to the Custom Time Step. Be careful the pointer can dangle.
```

<a id="sym-353535"></a>

## GenlockProviderUtils::GetFixedCustomTimeStep

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 35 · prototype

```
UFixedFrameRateCustomTimeStep * GenlockProviderUtils::GetFixedCustomTimeStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353550)

Комментарий исходника

```
Get a access to the Custom time step if it is a Fixed Custom Time Step
@return A pointer to the Fixed Custom Time Step. Be careful the pointer can dangle.
```

<a id="sym-353536"></a>

## SGenlockProvider::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 38 · function

```
void SGenlockProvider::Tick(float DeltaTime)
```

AST · строки 38–51

```
40 Объявляет — const UFixedFrameRateCustomTimeStep* FixedTimeStep = GenlockProviderUtils::GetFixedCustomTimeStep();
41 Если (FixedTimeStep && FixedTimeStep->GetSynchronizationState() == ECustomTimeStepSynchronizationState::Synchronized)
43   Записывает в AvgIdleTime значение FApp::GetIdleTime() * 0.2 + AvgIdleTime * 0.8
44   Записывает в bIsAvgIdleTimeValid значение true
46 Иначе
48   Записывает в AvgIdleTime значение 0.0
49   Записывает в bIsAvgIdleTimeValid значение false
```

<a id="sym-353537"></a>

## SGenlockProvider::GetStatId

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 53 · function

```
TStatId SGenlockProvider::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TStatId()
```

<a id="sym-353538"></a>

## SGenlockProvider::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 58 · function

```
void SGenlockProvider::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-353539"></a>

## SGenlockProvider::Construct

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 63 · function

```
void SGenlockProvider::Construct(const FArguments & InArgs)
```

AST · строки 63–123

```
65 Записывает в AvgIdleTime значение 0.0
66 Записывает в bIsAvgIdleTimeValid значение false
68 Объявляет — TSharedRef<SWidget> StateDisplay = ConstructStateDisplay();
69 Объявляет — TSharedRef<SWidget> DesiredFPSWidget = ConstructDesiredFPS();
71 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0) .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ StateDisplay ] +SHorizontalBox::Slot() .Padding(0) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(this, &SGenlockProvider::HandleGenlockSourceText) ] +SHorizontalBox::Slot() .Padding(15,0,0,0) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ DesiredFPSWidget ] ] + SVerticalBox::Slot() .Padding(4.f) .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 6.f) //.AutoWidth() [ SNew(SProgressBar) .BorderPadding(FVector2D::ZeroVector) .Percent(this, &SGenlockProvider::GetFPSFraction) .FillColorAndOpacity(FSlateColor(FLinearColor(0.0f, 1.0f, 1.0f))) .Visibility(this, &SGenlockProvider::HandleDesiredFPSVisibility) .ToolTipText(this, &SGenlockProvider::GetFPSTooltip) ] ] ]
```

<a id="sym-353540"></a>

## SGenlockProvider::ConstructDesiredFPS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 125 · function

```
TSharedRef<SWidget> SGenlockProvider::ConstructDesiredFPS() const
```

AST · строки 125–142

```
127 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1) [ SNew(STextBlock) .Text(this, &SGenlockProvider::HandleDesiredFPSText) .Visibility(this, &SGenlockProvider::HandleDesiredFPSVisibility) ] ]
```

<a id="sym-353541"></a>

## SGenlockProvider::ConstructStateDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 144 · function

```
TSharedRef<SWidget> SGenlockProvider::ConstructStateDisplay() const
```

AST · строки 144–150

```
146 Возвращает SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &SGenlockProvider::HandleStateText) .ColorAndOpacity(this, &SGenlockProvider::HandleStateColorAndOpacity)
```

<a id="sym-353542"></a>

## SGenlockProvider::HandleStateText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 153 · function

```
FText SGenlockProvider::HandleStateText() const
```

AST · строки 153–172

```
155 Объявляет — UEngineCustomTimeStep* CustomTimeStep = GenlockProviderUtils::GetCustomTimeStep();
157 Если (CustomTimeStep)
159   Выбор ветви — switch (CustomTimeStep->GetSynchronizationState())
161     Ветка ECustomTimeStepSynchronizationState::Synchronized
162       Возвращает FEditorFontGlyphs::Clock_O
163     Ветка ECustomTimeStepSynchronizationState::Synchronizing
164       Возвращает FEditorFontGlyphs::Hourglass_O
165     Ветка ECustomTimeStepSynchronizationState::Error
166     Ветка ECustomTimeStepSynchronizationState::Closed
167     Ветка default
168       Возвращает FEditorFontGlyphs::Ban
171 Возвращает FEditorFontGlyphs::Exclamation
```

<a id="sym-353543"></a>

## SGenlockProvider::HandleStateColorAndOpacity

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 174 · function

```
FSlateColor SGenlockProvider::HandleStateColorAndOpacity() const
```

AST · строки 174–193

```
176 Объявляет — UEngineCustomTimeStep* CustomTimeStep = GenlockProviderUtils::GetCustomTimeStep();
178 Если (CustomTimeStep)
180   Выбор ветви — switch (CustomTimeStep->GetSynchronizationState())
182     Ветка ECustomTimeStepSynchronizationState::Closed
183     Ветка ECustomTimeStepSynchronizationState::Error
184       Возвращает FLinearColor::Red
185     Ветка ECustomTimeStepSynchronizationState::Synchronized
186       Возвращает FLinearColor::Green
187     Ветка ECustomTimeStepSynchronizationState::Synchronizing
188       Возвращает FLinearColor::Yellow
192 Возвращает FSlateColor::UseForeground()
```

<a id="sym-353544"></a>

## SGenlockProvider::HandleDesiredFPSText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 195 · function

```
FText SGenlockProvider::HandleDesiredFPSText() const
```

AST · строки 195–199

```
197 Объявляет — const UFixedFrameRateCustomTimeStep* FixedTimeStep = GenlockProviderUtils::GetFixedCustomTimeStep();
198 Возвращает FixedTimeStep ? FixedTimeStep->GetFixedFrameRate().ToPrettyText() : FText()
```

<a id="sym-353545"></a>

## SGenlockProvider::HandleGenlockSourceText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 201 · function

```
FText SGenlockProvider::HandleGenlockSourceText() const
```

AST · строки 201–208

```
203 Если (UEngineCustomTimeStep* CustomTimeStep = GenlockProviderUtils::GetCustomTimeStep())
205   Возвращает FText::FromName(CustomTimeStep->GetFName())
207 Возвращает LOCTEXT("NoGenlockText", "No Genlock")
```

<a id="sym-353546"></a>

## SGenlockProvider::GetFPSFraction

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 210 · function

```
TOptional<float> SGenlockProvider::GetFPSFraction() const
```

AST · строки 210–222

```
212 Если (bIsAvgIdleTimeValid)
214   Если (UFixedFrameRateCustomTimeStep* FixedTimeStep = GenlockProviderUtils::GetFixedCustomTimeStep())
216     Объявляет — const double DeciamlFixeFrameRate = FixedTimeStep->GetFixedFrameRate().AsInterval();
217     Объявляет — const double Difference = DeciamlFixeFrameRate - AvgIdleTime;
218     Возвращает Difference / DeciamlFixeFrameRate
221 Возвращает TOptional<float>()
```

<a id="sym-353547"></a>

## SGenlockProvider::GetFPSTooltip

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 224 · function

```
FText SGenlockProvider::GetFPSTooltip() const
```

AST · строки 224–239

```
226 Если (bIsAvgIdleTimeValid)
228   Если (UFixedFrameRateCustomTimeStep* FixedTimeStep = GenlockProviderUtils::GetFixedCustomTimeStep())
230     Объявляет — const double DeciamlFixeFrameRate = FixedTimeStep->GetFixedFrameRate().AsInterval();
232     Возвращает FText::Format(LOCTEXT("GetFPSTooltip", "Idle time of {0}ms out of {1}ms.") , FText::AsNumber(AvgIdleTime) , FText::AsNumber(DeciamlFixeFrameRate) )
238 Возвращает FText::GetEmpty()
```

<a id="sym-353548"></a>

## SGenlockProvider::HandleDesiredFPSVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 241 · function

```
EVisibility SGenlockProvider::HandleDesiredFPSVisibility() const
```

AST · строки 241–244

```
243 Возвращает GenlockProviderUtils::GetFixedCustomTimeStep() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-353549"></a>

## GenlockProviderUtils::GetCustomTimeStep

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 248 · function

```
UEngineCustomTimeStep * GenlockProviderUtils::GetCustomTimeStep()
```

AST · строки 248–251

```
250 Возвращает GEngine? GEngine->GetCustomTimeStep() : nullptr
```

<a id="sym-353550"></a>

## GenlockProviderUtils::GetFixedCustomTimeStep

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.cpp, строка 254 · function

```
UFixedFrameRateCustomTimeStep * GenlockProviderUtils::GetFixedCustomTimeStep()
```

AST · строки 254–257

```
256 Возвращает Cast<UFixedFrameRateCustomTimeStep>(GetCustomTimeStep())
```

<a id="sym-353551"></a>

## SGenlockProvider::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 20 · function

```
SGenlockProvider::SLATE_BEGIN_ARGS(SGenlockProvider)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-353552"></a>

## SGenlockProvider::SLATE_END_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 24 · prototype

```
SGenlockProvider::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-353553"></a>

## SGenlockProvider::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 32 · prototype

```
void SGenlockProvider::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0354.md#sym-353538)

<a id="sym-353554"></a>

## SGenlockProvider::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 35 · prototype

```
void SGenlockProvider::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0354.md#sym-353536)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-353555"></a>

## SGenlockProvider::GetStatId

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 36 · prototype

```
TStatId SGenlockProvider::GetStatId() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353537)

<a id="sym-353556"></a>

## SGenlockProvider::ConstructDesiredFPS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 44 · prototype

```
TSharedRef<SWidget> SGenlockProvider::ConstructDesiredFPS() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353540)

<a id="sym-353557"></a>

## SGenlockProvider::ConstructStateDisplay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 45 · prototype

```
TSharedRef<SWidget> SGenlockProvider::ConstructStateDisplay() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353541)

<a id="sym-353558"></a>

## SGenlockProvider::HandleStateText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 47 · prototype

```
FText SGenlockProvider::HandleStateText() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353542)

<a id="sym-353559"></a>

## SGenlockProvider::HandleStateColorAndOpacity

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 48 · prototype

```
FSlateColor SGenlockProvider::HandleStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353543)

<a id="sym-353560"></a>

## SGenlockProvider::HandleDesiredFPSText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 49 · prototype

```
FText SGenlockProvider::HandleDesiredFPSText() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353544)

<a id="sym-353561"></a>

## SGenlockProvider::HandleGenlockSourceText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 50 · prototype

```
FText SGenlockProvider::HandleGenlockSourceText() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353545)

<a id="sym-353562"></a>

## SGenlockProvider::GetFPSFraction

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 51 · prototype

```
TOptional<float> SGenlockProvider::GetFPSFraction() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353546)

<a id="sym-353563"></a>

## SGenlockProvider::HandleDesiredFPSVisibility

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 52 · prototype

```
EVisibility SGenlockProvider::HandleDesiredFPSVisibility() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353548)

<a id="sym-353564"></a>

## SGenlockProvider::GetFPSTooltip

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProvider.h, строка 53 · prototype

```
FText SGenlockProvider::GetFPSTooltip() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353547)

<a id="sym-353565"></a>

## GenlockProviderTab::CreateTab

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 30 · function

```
TSharedRef<SDockTab> GenlockProviderTab::CreateTab(const FSpawnTabArgs & Args)
```

AST · строки 30–37

```
32 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SGenlockProviderTab) ]
```

<a id="sym-353566"></a>

## SGenlockProviderTab::RegisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 40 · function

```
void SGenlockProviderTab::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 40–63

```
42 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(GenlockProviderTab::NAME_GenlockProviderTab, FOnSpawnTab::CreateStatic(&GenlockProviderTab::CreateTab)) .SetDisplayName(NSLOCTEXT("GenlockProviderTab", "DisplayName", "Genlock")) .SetTooltipText(NSLOCTEXT("GenlockProviderTab", "TooltipText", "Displays the current Custom Time Step.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FVPUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.Genlock.Small")); };
54 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
55 Если (LevelEditorModule.GetLevelEditorTabManager())
57   Вызывает RegisterTabSpawner()
59 Иначе
61   Записывает в GenlockProviderTab::LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-353567"></a>

## SGenlockProviderTab::RegisterNomadTabSpawner::__anon8ed6aa970102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 43 · function

```
SGenlockProviderTab::RegisterNomadTabSpawner::__anon8ed6aa970102()
```

Лямбда AST · строки 43–52

```
42 Захват лямбды — [InWorkspaceItem]
44 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
45 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
47 Вызывает LevelEditorTabManager->RegisterTabSpawner(GenlockProviderTab::NAME_GenlockProviderTab, FOnSpawnTab::CreateStatic(&GenlockProviderTab::CreateTab)) .SetDisplayName(NSLOCTEXT("GenlockProviderTab", "DisplayName", "Genlock")) .SetTooltipText(NSLOCTEXT("GenlockProviderTab", "TooltipText", "Displays the current Custom Time Step.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FVPUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.Genlock.Small"))
```

<a id="sym-353568"></a>

## SGenlockProviderTab::UnregisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 65 · function

```
void SGenlockProviderTab::UnregisterNomadTabSpawner()
```

AST · строки 65–82

```
67 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
69   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
70   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
71   Если (LevelEditorModule)
73     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
74     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(GenlockProviderTab::LevelEditorTabManagerChangedHandle)
77   Если (LevelEditorTabManager.IsValid())
79     Вызывает LevelEditorTabManager->UnregisterTabSpawner(GenlockProviderTab::NAME_GenlockProviderTab)
```

<a id="sym-353569"></a>

## SGenlockProviderTab::Construct

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 84 · function

```
void SGenlockProviderTab::Construct(const FArguments & InArgs)
```

AST · строки 84–128

```
86 Объявляет — TSharedRef< SWidget > ButtonContent = SNew(SComboButton) .ContentPadding(0) .ButtonStyle(&FCoreStyle::Get(), "ToolBar.Button") .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) .ButtonContent() [ SNullWidget::NullWidget ] .OnGetMenuContent(this, &SGenlockProviderTab::OnGetMenuContent);
96 Вызывает ButtonContent->SetEnabled(MakeAttributeLambda([] { return (GEngine && GEngine->GetCustomTimeStep() != nullptr); }))
98 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SGenlockProvider) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ ButtonContent ] ] ] ] ]
```

<a id="sym-353570"></a>

## SGenlockProviderTab::Construct::__anon8ed6aa970202

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 96 · function

```
SGenlockProviderTab::Construct::__anon8ed6aa970202
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает (GEngine && GEngine->GetCustomTimeStep() != nullptr)
```

<a id="sym-353571"></a>

## SGenlockProviderTab::OnGetMenuContent

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.cpp, строка 130 · function

```
TSharedRef<SWidget> SGenlockProviderTab::OnGetMenuContent()
```

AST · строки 130–151

```
132 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
133 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
135 Вызывает check(GEngine)
136 Если (GEngine->GetCustomTimeStep())
138   Вызывает MenuBuilder.BeginSection(TEXT("CustomTimeStep"), LOCTEXT("CustomTimeStep", "Custom Time Step"))
140   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReapplyMenuLabel", "Reinitialize"), LOCTEXT("ReapplyMenuToolTip", "Reinitialize the current Custom Time Step."), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(GEngine, &UEngine::ReinitializeCustomTimeStep)) )
147   Вызывает MenuBuilder.EndSection()
150 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-353572"></a>

## SGenlockProviderTab::RegisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.h, строка 18 · prototype

```
void SGenlockProviderTab::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0354.md#sym-353566)

<a id="sym-353573"></a>

## SGenlockProviderTab::UnregisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.h, строка 19 · prototype

```
void SGenlockProviderTab::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0354.md#sym-353568)

<a id="sym-353574"></a>

## SGenlockProviderTab::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.h, строка 22 · function

```
SGenlockProviderTab::SLATE_BEGIN_ARGS(SGenlockProviderTab)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-353575"></a>

## SGenlockProviderTab::SLATE_END_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.h, строка 23 · prototype

```
SGenlockProviderTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-353576"></a>

## SGenlockProviderTab::OnGetMenuContent

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/SGenlockProviderTab.h, строка 28 · prototype

```
TSharedRef<SWidget> SGenlockProviderTab::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0354.md#sym-353571)

<a id="sym-353577"></a>

## STimecodeProvider::Construct

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 15 · function

```
void STimecodeProvider::Construct(const FArguments & InArgs)
```

AST · строки 15–97

```
17 Записывает в OverrideTimecodeProvider значение InArgs._OverrideTimecodeProvider
19 Объявляет — TSharedRef<SWidget> StateWidget = InArgs._DisplaySynchronizationState ? SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &STimecodeProvider::HandleStateText) .ColorAndOpacity(this, &STimecodeProvider::HandleIconColorAndOpacity) : SNullWidget::NullWidget;
25 Объявляет — TSharedRef<SWidget> FrameRateWidget = InArgs._DisplayFrameRate ? SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider()) { return TimecodeProviderPtr->GetFrameRate().ToPrettyText(); } return NSLOCTEXT("TimecodeProvider", "Undefined", "<Undefined>"); })) .Font(InArgs._TimecodeProviderFont) .ColorAndOpacity(InArgs._TimecodeProviderColor) : SNullWidget::NullWidget;
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ StateWidget ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider()) { return FText::FromName(TimecodeProviderPtr->GetFName()); } return NSLOCTEXT("TimecodeProvider", "Undefined", "<Undefined>"); })) .Font(InArgs._TimecodeProviderFont) .ColorAndOpacity(InArgs._TimecodeProviderColor) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .FillWidth(1.f) [ FrameRateWidget ] ] + SVerticalBox::Slot() .Padding(0, -4, 0, 0) .AutoHeight() [ SNew(STimecode) .Timecode(MakeAttributeLambda([this] { if (const UTimecodeProvider* OverrideTimecodeProviderPtr = OverrideTimecodeProvider.Get().Get()) { return OverrideTimecodeProviderPtr->GetDelayedTimecode(); } // If we use the Engine's TimecodeProvider, get the timecode for the current frame return FApp::GetTimecode(); })) .DisplayLabel(InArgs._DisplayLabel) .TimecodeFont(InArgs._TimecodeFont) .TimecodeColor(InArgs._TimecodeColor) ] ]
```

<a id="sym-353578"></a>

## STimecodeProvider::Construct::__anon4049c6870102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 27 · function

```
STimecodeProvider::Construct::__anon4049c6870102
```

Лямбда AST · строки 27–33

```
26 Захват лямбды — [this]
28 Если (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider())
30   Возвращает TimecodeProviderPtr->GetFrameRate().ToPrettyText()
32 Возвращает NSLOCTEXT("TimecodeProvider", "Undefined", "<Undefined>")
```

<a id="sym-353579"></a>

## STimecodeProvider::Construct::__anon4049c6870202

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 59 · function

```
STimecodeProvider::Construct::__anon4049c6870202
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [this]
60 Если (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider())
62   Возвращает FText::FromName(TimecodeProviderPtr->GetFName())
64 Возвращает NSLOCTEXT("TimecodeProvider", "Undefined", "<Undefined>")
```

<a id="sym-353580"></a>

## STimecodeProvider::Construct::__anon4049c6870302

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 83 · function

```
STimecodeProvider::Construct::__anon4049c6870302
```

Лямбда AST · строки 83–91

```
82 Захват лямбды — [this]
84 Если (const UTimecodeProvider* OverrideTimecodeProviderPtr = OverrideTimecodeProvider.Get().Get())
86   Возвращает OverrideTimecodeProviderPtr->GetDelayedTimecode()
90 Возвращает FApp::GetTimecode()
```

<a id="sym-353581"></a>

## STimecodeProvider::GetTimecodeProvider

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 99 · function

```
const UTimecodeProvider * STimecodeProvider::GetTimecodeProvider() const
```

AST · строки 99–108

```
101 Объявляет — const UTimecodeProvider* TimecodeProviderPtr = OverrideTimecodeProvider.Get().Get();
102 Если (!TimecodeProviderPtr)
104   Записывает в TimecodeProviderPtr значение GEngine->GetTimecodeProvider()
107 Возвращает TimecodeProviderPtr
```

<a id="sym-353582"></a>

## STimecodeProvider::HandleIconColorAndOpacity

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 110 · function

```
FSlateColor STimecodeProvider::HandleIconColorAndOpacity() const
```

AST · строки 110–128

```
112 Объявляет — FSlateColor Result = FSlateColor::UseForeground();
113 Если (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider())
115   Объявляет — ETimecodeProviderSynchronizationState State = TimecodeProviderPtr->GetSynchronizationState();
116   Выбор ветви — switch (State)
118     Ветка ETimecodeProviderSynchronizationState::Closed
119     Ветка ETimecodeProviderSynchronizationState::Error
120       Возвращает FLinearColor::Red
121     Ветка ETimecodeProviderSynchronizationState::Synchronized
122       Возвращает FLinearColor::Green
123     Ветка ETimecodeProviderSynchronizationState::Synchronizing
124       Возвращает FLinearColor::Yellow
127 Возвращает FSlateColor::UseForeground()
```

<a id="sym-353583"></a>

## STimecodeProvider::HandleStateText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProvider.cpp, строка 130 · function

```
FText STimecodeProvider::HandleStateText() const
```

AST · строки 130–148

```
132 Если (const UTimecodeProvider* TimecodeProviderPtr = GetTimecodeProvider())
134   Объявляет — ETimecodeProviderSynchronizationState State = TimecodeProviderPtr->GetSynchronizationState();
135   Выбор ветви — switch (State)
137     Ветка ETimecodeProviderSynchronizationState::Error
138     Ветка ETimecodeProviderSynchronizationState::Closed
139       Возвращает FEditorFontGlyphs::Ban
140     Ветка ETimecodeProviderSynchronizationState::Synchronized
141       Возвращает FEditorFontGlyphs::Film
142     Ветка ETimecodeProviderSynchronizationState::Synchronizing
143       Возвращает FEditorFontGlyphs::Hourglass_O
147 Возвращает FEditorFontGlyphs::Exclamation
```

<a id="sym-353584"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 23 · prototype

```
LLM_DEFINE_TAG(VirtualProductionUtilities_TimecodeProviderTab)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-353585"></a>

## TimecodeProviderTab::CreateTab

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 31 · function

```
TSharedRef<SDockTab> TimecodeProviderTab::CreateTab(const FSpawnTabArgs & Args)
```

AST · строки 31–38

```
33 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(STimecodeProviderTab) ]
```

<a id="sym-353586"></a>

## STimecodeProviderTab::RegisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 41 · function

```
void STimecodeProviderTab::RegisterNomadTabSpawner()
```

AST · строки 41–67

```
43 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_TimecodeProviderTab)
45 Объявляет — auto RegisterTabSpawner = []() { LLM_SCOPE_BYTAG(VirtualProductionUtilities_TimecodeProviderTab); FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(TimecodeProviderTab::NAME_TimecodeProviderTab, FOnSpawnTab::CreateStatic(&TimecodeProviderTab::CreateTab)) .SetDisplayName(NSLOCTEXT("TimecodeProviderTab", "DisplayName", "Timecode Provider")) .SetTooltipText(NSLOCTEXT("TimecodeProviderTab", "TooltipText", "Displays the Timecode and the state of the current Timecode Provider.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimecodeProvider.TabIcon")); };
58 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
59 Если (LevelEditorModule.GetLevelEditorTabManager())
61   Вызывает RegisterTabSpawner()
63 Иначе
65   Записывает в TimecodeProviderTab::LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-353587"></a>

## STimecodeProviderTab::RegisterNomadTabSpawner::__anon1be0ec7e0102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 46 · function

```
STimecodeProviderTab::RegisterNomadTabSpawner::__anon1be0ec7e0102()
```

Лямбда AST · строки 46–56

```
45 Захват лямбды — []
47 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_TimecodeProviderTab)
48 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
49 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
51 Вызывает LevelEditorTabManager->RegisterTabSpawner(TimecodeProviderTab::NAME_TimecodeProviderTab, FOnSpawnTab::CreateStatic(&TimecodeProviderTab::CreateTab)) .SetDisplayName(NSLOCTEXT("TimecodeProviderTab", "DisplayName", "Timecode Provider")) .SetTooltipText(NSLOCTEXT("TimecodeProviderTab", "TooltipText", "Displays the Timecode and the state of the current Timecode Provider.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimecodeProvider.TabIcon"))
```

<a id="sym-353588"></a>

## STimecodeProviderTab::UnregisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 69 · function

```
void STimecodeProviderTab::UnregisterNomadTabSpawner()
```

AST · строки 69–86

```
71 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
73   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
74   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
75   Если (LevelEditorModule)
77     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
78     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(TimecodeProviderTab::LevelEditorTabManagerChangedHandle)
81   Если (LevelEditorTabManager.IsValid())
83     Вызывает LevelEditorTabManager->UnregisterTabSpawner(TimecodeProviderTab::NAME_TimecodeProviderTab)
```

<a id="sym-353589"></a>

## STimecodeProviderTab::Construct

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 88 · function

```
void STimecodeProviderTab::Construct(const FArguments & InArgs)
```

AST · строки 88–133

```
90 Объявляет — TSharedRef< SWidget > ButtonContent = SNew(SComboButton) .ContentPadding(0) .ButtonStyle(&FCoreStyle::Get(), "ToolBar.Button") .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) .ButtonContent() [ SNullWidget::NullWidget ] .OnGetMenuContent(this, &STimecodeProviderTab::OnGetMenuContent);
100 Вызывает ButtonContent->SetEnabled(MakeAttributeLambda([] { return GEngine && GEngine->GetTimecodeProvider() != nullptr; }))
102 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(0, 3, 0, 0)) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4, -4, 2, 0) [ SNew(STimecodeProvider) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ ButtonContent ] ] ] ] ]
```

<a id="sym-353590"></a>

## STimecodeProviderTab::Construct::__anon1be0ec7e0202

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 100 · function

```
STimecodeProviderTab::Construct::__anon1be0ec7e0202
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает GEngine && GEngine->GetTimecodeProvider() != nullptr
```

<a id="sym-353591"></a>

## STimecodeProviderTab::OnGetMenuContent

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 135 · function

```
TSharedRef<SWidget> STimecodeProviderTab::OnGetMenuContent()
```

AST · строки 135–172

```
137 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
138 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
140 Вызывает check(GEngine)
141 Если (GEngine->GetTimecodeProvider())
143   Вызывает MenuBuilder.BeginSection(TEXT("TimecodeProvider"), LOCTEXT("TimecodeProvider", "Timecode Provider"))
145   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReapplyMenuLabel", "Reinitialize"), LOCTEXT("ReapplyMenuToolTip", "Reinitialize the current Timecode Provider."), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(GEngine, &UEngine::ReinitializeTimecodeProvider)) )
152   Вызывает MenuBuilder.EndSection()
155 Если (GEngine->GetTimecodeProvider())
157   Вызывает MenuBuilder.BeginSection("Settings", LOCTEXT("Settings", "Settings"))
159   Объявляет — TSharedRef<SWidget> RefreshDelay = SNew(SSpinBox<float>) .ToolTipText(LOCTEXT("FrameDelay_ToolTip", "Number of frames to subtract from the original timecode.")) .Value(this, &STimecodeProviderTab::GetFrameDelay) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .OnValueCommitted(this, &STimecodeProviderTab::SetFrameDelay);
166   Вызывает MenuBuilder.AddWidget(RefreshDelay, LOCTEXT("FrameDelay", "Frame Delay"))
168   Вызывает MenuBuilder.EndSection()
171 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-353592"></a>

## STimecodeProviderTab::GetFrameDelay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 174 · function

```
float STimecodeProviderTab::GetFrameDelay() const
```

AST · строки 174–181

```
176 Если (UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
178   Возвращает TimecodeProviderPtr->FrameDelay
180 Возвращает 0.f
```

<a id="sym-353593"></a>

## STimecodeProviderTab::SetFrameDelay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.cpp, строка 183 · function

```
void STimecodeProviderTab::SetFrameDelay(float InNewValue,ETextCommit::Type)
```

AST · строки 183–192

```
185 Если (UTimecodeProvider* TimecodeProviderPtr = GEngine->GetTimecodeProvider())
187   Если (TimecodeProviderPtr->FrameDelay != InNewValue)
189     Вызывает FObjectEditorUtils::SetPropertyValue(TimecodeProviderPtr, GET_MEMBER_NAME_CHECKED(UTimecodeProvider, FrameDelay), InNewValue)
```

<a id="sym-353594"></a>

## STimecodeProviderTab::RegisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 19 · prototype

```
void STimecodeProviderTab::RegisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0354.md#sym-353586)

<a id="sym-353595"></a>

## STimecodeProviderTab::UnregisterNomadTabSpawner

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 20 · prototype

```
void STimecodeProviderTab::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0354.md#sym-353588)

<a id="sym-353596"></a>

## STimecodeProviderTab::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 23 · function

```
STimecodeProviderTab::SLATE_BEGIN_ARGS(STimecodeProviderTab)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-353597"></a>

## STimecodeProviderTab::SLATE_END_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 24 · prototype

```
STimecodeProviderTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-353598"></a>

## STimecodeProviderTab::GetFrameDelay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 29 · prototype

```
float STimecodeProviderTab::GetFrameDelay() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353592)

<a id="sym-353599"></a>

## STimecodeProviderTab::SetFrameDelay

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 30 · prototype

```
void STimecodeProviderTab::SetFrameDelay(float,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0354.md#sym-353593)

<a id="sym-353600"></a>

## STimecodeProviderTab::OnGetMenuContent

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/STimecodeProviderTab.h, строка 33 · prototype

```
TSharedRef<SWidget> STimecodeProviderTab::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0354.md#sym-353591)

<a id="sym-353601"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 18 · prototype

```
LLM_DEFINE_TAG(VirtualProductionUtilities_VPScoutingSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-353602"></a>

## UVPScoutingSubsystemGestureManagerBase::UVPScoutingSubsystemGestureManagerBase

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 34 · function

```
UVPScoutingSubsystemGestureManagerBase::UVPScoutingSubsystemGestureManagerBase()
```

AST · строки 34–43

```
36 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_VPScoutingSubsystem)
38 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
40   Вызывает IVREditorModule::Get().OnVREditingModeEnter().AddUObject(this, &UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnterCallback)
41   Вызывает IVREditorModule::Get().OnVREditingModeExit().AddUObject(this, &UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExitCallback)
```

<a id="sym-353603"></a>

## UVPScoutingSubsystemGestureManagerBase::BeginDestroy

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 45 · function

```
void UVPScoutingSubsystemGestureManagerBase::BeginDestroy()
```

AST · строки 45–56

```
47 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_VPScoutingSubsystem)
49 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
51   Вызывает IVREditorModule::Get().OnVREditingModeEnter().RemoveAll(this)
52   Вызывает IVREditorModule::Get().OnVREditingModeExit().RemoveAll(this)
55 Вызывает Super::BeginDestroy()
```

<a id="sym-353604"></a>

## UVPScoutingSubsystemGestureManagerBase::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 58 · function

```
void UVPScoutingSubsystemGestureManagerBase::Tick(float DeltaTime)
```

AST · строки 58–62

```
60 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
61 Вызывает EditorTick(DeltaTime)
```

<a id="sym-353605"></a>

## UVPScoutingSubsystemGestureManagerBase::IsTickable

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 64 · function

```
bool UVPScoutingSubsystemGestureManagerBase::IsTickable() const
```

AST · строки 64–71

```
66 Если (IVREditorModule::IsAvailable())
68   Возвращает IVREditorModule::Get().IsVREditorModeActive()
70 Возвращает false
```

<a id="sym-353606"></a>

## UVPScoutingSubsystemGestureManagerBase::GetStatId

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 73 · function

```
TStatId UVPScoutingSubsystemGestureManagerBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UVPScoutingSubsystemGestureManagerBase, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UVPScoutingSubsystemGestureManagerBase, STATGROUP_Tickables)
```

<a id="sym-353607"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnterCallback

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 78 · function

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnterCallback()
```

AST · строки 78–82

```
80 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
81 Вызывает OnVREditingModeEnter()
```

<a id="sym-353608"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExitCallback

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 84 · function

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExitCallback()
```

AST · строки 84–88

```
86 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
87 Вызывает OnVREditingModeExit()
```

<a id="sym-353609"></a>

## UVPScoutingSubsystemGestureManagerBase::EditorTick_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 90 · function

```
void UVPScoutingSubsystemGestureManagerBase::EditorTick_Implementation(float DeltaSeconds)
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-353610"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnter_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 95 · function

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnter_Implementation()
```

AST · строки 95–98

```
96 Пустое тело функции.
```

<a id="sym-353611"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExit_Implementation

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 100 · function

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExit_Implementation()
```

AST · строки 100–103

```
101 Пустое тело функции.
```

<a id="sym-353612"></a>

## UVPScoutingSubsystem::UVPScoutingSubsystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 107 · function

```
UVPScoutingSubsystem::UVPScoutingSubsystem()
```

AST · строки 107–111

```
108 Инициализирует — : UEditorSubsystem(), GripNavSpeedCoeff(4.0f)
110 Пустое тело функции.
```

<a id="sym-353613"></a>

## UVPScoutingSubsystem::Initialize

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 113 · function

```
void UVPScoutingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 113–130

```
115 Вызывает UE_LOGF(LogVPUtilitiesEditor, Log, "VP Scouting subsystem initialized.")
118 Записывает в VPSubsystemHelpers значение nullptr
119 Объявляет — FSoftClassPath ClassPath = GetDefault<UVPUtilitiesEditorSettings>()->ScoutingSubsystemEditorUtilityClassPath;
120 Вызывает ClassPath.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateWeakLambda(this, [this](const FSoftObjectPath&, UObject* LoadedObject) { if (UClass* EditorUtilityClass = Cast<UClass>(LoadedObject)) { VPSubsystemHelpers = NewObject<UVPScoutingSubsystemHelpersBase>(GetTransientPackage(), EditorUtilityClass); } }))
129 Записывает в EngineInitCompleteDelegate значение FCoreDelegates::OnFEngineLoopInitComplete.AddUObject(this, &UVPScoutingSubsystem::OnEngineInitComplete)
```

<a id="sym-353614"></a>

## UVPScoutingSubsystem::Initialize::__anonc3c6b9a00102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 121 · function

```
UVPScoutingSubsystem::Initialize::__anonc3c6b9a00102(const FSoftObjectPath&, UObject* LoadedObject)
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [this]
122 Если (UClass* EditorUtilityClass = Cast<UClass>(LoadedObject))
124   Записывает в VPSubsystemHelpers значение NewObject<UVPScoutingSubsystemHelpersBase>(GetTransientPackage(), EditorUtilityClass)
```

<a id="sym-353615"></a>

## UVPScoutingSubsystem::Deinitialize

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 132 · function

```
void UVPScoutingSubsystem::Deinitialize()
```

Выполняет присваивание VPSubsystemHelpers из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в VPSubsystemHelpers значение nullptr
```

<a id="sym-353616"></a>

## UVPScoutingSubsystem::OnEngineInitComplete

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 137 · function

```
void UVPScoutingSubsystem::OnEngineInitComplete()
```

AST · строки 137–158

```
139 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_VPScoutingSubsystem)
141 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(EngineInitCompleteDelegate)
142 Вызывает EngineInitCompleteDelegate.Reset()
146 Записывает в GestureManager значение nullptr
147 Если (UClass* EditorUtilityClass = GetDefault<UVPUtilitiesEditorSettings>()->GestureManagerEditorUtilityClassPath.TryLoadClass<UVPScoutingSubsystemGestureManagerBase>())
149   Записывает в GestureManager значение NewObject<UVPScoutingSubsystemGestureManagerBase>(GetTransientPackage(), EditorUtilityClass)
153 Перебор — for (const FSoftClassPath& ClassAssetPath : GetDefault<UVPUtilitiesEditorSettings>()->AdditionnalClassToLoad)
155   Объявляет — FStreamableManager& StreamableManager = UAssetManager::Get().GetStreamableManager();
156   Вызывает StreamableManager.RequestAsyncLoad(ClassAssetPath)
```

<a id="sym-353617"></a>

## UVPScoutingSubsystem::ToggleVRScoutingUI

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 160 · function

```
void UVPScoutingSubsystem::ToggleVRScoutingUI(FVREditorFloatingUICreationContext & CreationContext)
```

AST · строки 160–208

```
165 Если (CreationContext.WidgetClass == nullptr || CreationContext.PanelID == TEXT(""))
167   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "UVPScoutingSubsystem::ToggleVRScoutingUI - WidgetClass or PanelID can't be null.")
168   Завершает вызов без значения
172 Объявляет — UVREditorMode const* const VRMode = IVREditorModule::Get().GetVRMode();
173 Если (VRMode && VRMode->UISystemIsActive())
175   Объявляет — bool bPanelVisible = VRMode->GetUISystem().IsShowingEditorUIPanel(CreationContext.PanelID);
178   Если (bPanelVisible)
181     Записывает в CreationContext.WidgetClass значение nullptr
182     Записывает в CreationContext.PanelSize значение FVector2D(1, 1)
183     Вызывает IVREditorModule::Get().UpdateExternalUMGUI(CreationContext)
185   Иначе
188     Если (CreationContext.WidgetClass == nullptr)
190       Объявляет — const TSoftClassPtr<UEditorUtilityWidget> WidgetClass = GetDefault<UVPUtilitiesEditorSettings>()->VirtualScoutingUI;
191       Вызывает WidgetClass.LoadSynchronous()
192       Если (WidgetClass.IsValid())
194         Записывает в CreationContext.WidgetClass значение WidgetClass.Get()
198     Если (CreationContext.WidgetClass != nullptr)
200       Вызывает IVREditorModule::Get().UpdateExternalUMGUI(CreationContext)
202     Иначе
204       Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "UVPScoutingSubsystem::ToggleVRScoutingUI - Failed to open widget-based VR window.")
```

<a id="sym-353618"></a>

## UVPScoutingSubsystem::HideInfoDisplayPanel

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 210 · function

```
void UVPScoutingSubsystem::HideInfoDisplayPanel()
```

AST · строки 210–222

```
212 Объявляет — UVREditorMode* VRMode = IVREditorModule::Get().GetVRMode();
213 Если (VRMode && VRMode->UISystemIsActive())
215   Объявляет — UVREditorUISystem& UISystem = VRMode->GetUISystem();
216   Объявляет — AVREditorFloatingUI* Panel = UISystem.GetPanel(UVREditorUISystem::InfoDisplayPanelID);
217   Если (Panel->IsUIVisible())
219     Вызывает Panel->ShowUI(false)
```

<a id="sym-353619"></a>

## UVPScoutingSubsystem::IsVRScoutingUIOpen

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 224 · function

```
bool UVPScoutingSubsystem::IsVRScoutingUIOpen(const FName & PanelID)
```

AST · строки 224–227

```
226 Возвращает IVREditorModule::Get().GetVRMode()->GetUISystem().IsShowingEditorUIPanel(PanelID)
```

<a id="sym-353620"></a>

## UVPScoutingSubsystem::GetPanelActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 229 · function

```
AVREditorFloatingUI * UVPScoutingSubsystem::GetPanelActor(const FName & PanelID) const
```

AST · строки 229–233

```
231 Возвращает IVREditorModule::Get().GetVRMode()->GetUISystem().GetPanel(PanelID)
```

<a id="sym-353621"></a>

## UVPScoutingSubsystem::GetPanelWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 235 · function

```
UUserWidget * UVPScoutingSubsystem::GetPanelWidget(const FName & PanelID) const
```

AST · строки 235–246

```
237 Объявляет — AVREditorFloatingUI* Panel = GetPanelActor(PanelID);
238 Если (Panel == nullptr)
240   Возвращает nullptr
242 Иначе
244   Возвращает Panel->GetUserWidget()
```

<a id="sym-353622"></a>

## UVPScoutingSubsystem::GetActiveEditorVRControllers

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 248 · function

```
TArray<UVREditorInteractor * > UVPScoutingSubsystem::GetActiveEditorVRControllers()
```

AST · строки 248–256

```
250 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
251 Объявляет — UVREditorMode* VRMode = VREditorModule.GetVRMode();
253 Объявляет — const TArray<UVREditorInteractor*> Interactors = VRMode->GetVRInteractors();
254 Вызывает ensureMsgf(Interactors.Num() == 2, TEXT("Expected 2 VR controllers from VREditorMode, got %d"), Interactors.Num())
255 Возвращает Interactors
```

<a id="sym-353623"></a>

## UVPScoutingSubsystem::GetDirectorName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 259 · function

```
FString UVPScoutingSubsystem::GetDirectorName()
```

AST · строки 259–267

```
261 Объявляет — FString DirectorName = GetDefault<UVPSettings>()->DirectorName;
262 Если (DirectorName == TEXT(""))
264   Записывает в DirectorName значение "Undefined"
266 Возвращает DirectorName
```

<a id="sym-353624"></a>

## UVPScoutingSubsystem::GetShowName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 269 · function

```
FString UVPScoutingSubsystem::GetShowName()
```

AST · строки 269–277

```
271 Объявляет — FString ShowName = GetDefault<UVPSettings>()->ShowName;
272 Если (ShowName == TEXT(""))
274   Записывает в ShowName значение "Undefined"
276 Возвращает ShowName
```

<a id="sym-353625"></a>

## UVPScoutingSubsystem::IsUsingMetricSystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 279 · function

```
bool UVPScoutingSubsystem::IsUsingMetricSystem()
```

AST · строки 279–282

```
281 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->bUseMetric
```

<a id="sym-353626"></a>

## UVPScoutingSubsystem::SetIsUsingMetricSystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 284 · function

```
void UVPScoutingSubsystem::SetIsUsingMetricSystem(const bool bInUseMetricSystem)
```

AST · строки 284–289

```
286 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
287 Записывает в VPUtilitiesEditorSettings->bUseMetric значение bInUseMetricSystem
288 Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353627"></a>

## UVPScoutingSubsystem::IsUsingTransformGizmo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 291 · function

```
bool UVPScoutingSubsystem::IsUsingTransformGizmo()
```

AST · строки 291–294

```
293 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->bUseTransformGizmo
```

<a id="sym-353628"></a>

## UVPScoutingSubsystem::SetIsUsingTransformGizmo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 296 · function

```
void UVPScoutingSubsystem::SetIsUsingTransformGizmo(const bool bInIsUsingTransformGizmo)
```

AST · строки 296–305

```
298 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
299 Если (bInIsUsingTransformGizmo != VPUtilitiesEditorSettings->bUseTransformGizmo)
301   Записывает в VPUtilitiesEditorSettings->bUseTransformGizmo значение bInIsUsingTransformGizmo
302   Вызывает SetShowTransformGizmoCVar(bInIsUsingTransformGizmo)
303   Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353629"></a>

## UVPScoutingSubsystem::SetShowTransformGizmoCVar

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 307 · function

```
void UVPScoutingSubsystem::SetShowTransformGizmoCVar(const bool bInShowTransformGizmoCVar)
```

AST · строки 307–311

```
309 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("VI.ShowTransformGizmo"));
310 Вызывает CVar->Set(bInShowTransformGizmoCVar)
```

<a id="sym-353630"></a>

## UVPScoutingSubsystem::GetFlightSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 313 · function

```
float UVPScoutingSubsystem::GetFlightSpeed()
```

AST · строки 313–316

```
315 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->FlightSpeed
```

<a id="sym-353631"></a>

## UVPScoutingSubsystem::SetFlightSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 318 · function

```
void UVPScoutingSubsystem::SetFlightSpeed(const float InFlightSpeed)
```

AST · строки 318–323

```
320 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
321 Записывает в VPUtilitiesEditorSettings->FlightSpeed значение InFlightSpeed
322 Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353632"></a>

## UVPScoutingSubsystem::GetGripNavSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 325 · function

```
float UVPScoutingSubsystem::GetGripNavSpeed()
```

AST · строки 325–328

```
327 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->GripNavSpeed
```

<a id="sym-353633"></a>

## UVPScoutingSubsystem::SetGripNavSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 330 · function

```
void UVPScoutingSubsystem::SetGripNavSpeed(const float InGripNavSpeed)
```

AST · строки 330–335

```
332 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
333 Записывает в VPUtilitiesEditorSettings->GripNavSpeed значение InGripNavSpeed
334 Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353634"></a>

## UVPScoutingSubsystem::IsUsingInertiaDamping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 337 · function

```
bool UVPScoutingSubsystem::IsUsingInertiaDamping()
```

AST · строки 337–340

```
339 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->bUseGripInertiaDamping
```

<a id="sym-353635"></a>

## UVPScoutingSubsystem::SetIsUsingInertiaDamping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 342 · function

```
void UVPScoutingSubsystem::SetIsUsingInertiaDamping(const bool bInIsUsingInertiaDamping)
```

AST · строки 342–357

```
345 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
346 Записывает в VPUtilitiesEditorSettings->bUseGripInertiaDamping значение bInIsUsingInertiaDamping
348 Если (bInIsUsingInertiaDamping)
350   Вызывает SetInertiaDampingCVar(VPUtilitiesEditorSettings->InertiaDamping)
352 Иначе
354   Вызывает SetInertiaDampingCVar(0)
356 Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353636"></a>

## UVPScoutingSubsystem::SetInertiaDampingCVar

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 359 · function

```
void UVPScoutingSubsystem::SetInertiaDampingCVar(const float InInertiaDamping)
```

AST · строки 359–363

```
361 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("VI.HighSpeedInertiaDamping"));
362 Вызывает CVar->Set(InInertiaDamping)
```

<a id="sym-353637"></a>

## UVPScoutingSubsystem::IsHelperSystemEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 365 · function

```
bool UVPScoutingSubsystem::IsHelperSystemEnabled()
```

AST · строки 365–368

```
367 Возвращает GetDefault<UVPUtilitiesEditorSettings>()->bIsHelperSystemEnabled
```

<a id="sym-353638"></a>

## UVPScoutingSubsystem::SetIsHelperSystemEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 370 · function

```
void UVPScoutingSubsystem::SetIsHelperSystemEnabled(const bool bInIsHelperSystemEnabled)
```

AST · строки 370–375

```
372 Объявляет — UVPUtilitiesEditorSettings* VPUtilitiesEditorSettings = GetMutableDefault<UVPUtilitiesEditorSettings>();
373 Записывает в VPUtilitiesEditorSettings->bIsHelperSystemEnabled значение bInIsHelperSystemEnabled
374 Вызывает VPUtilitiesEditorSettings->SaveConfig()
```

<a id="sym-353639"></a>

## UVPScoutingSubsystem::GetVREditorMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 377 · function

```
UVREditorMode * UVPScoutingSubsystem::GetVREditorMode()
```

AST · строки 377–380

```
379 Возвращает IVREditorModule::Get().GetVRMode()
```

<a id="sym-353640"></a>

## UVPScoutingSubsystem::EnterVRMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 382 · function

```
bool UVPScoutingSubsystem::EnterVRMode()
```

AST · строки 382–392

```
384 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
385 Если (VREditorModule.IsVREditorAvailable())
387   Вызывает VREditorModule.EnableVREditor(true)
388   Возвращает true
391 Возвращает false
```

<a id="sym-353641"></a>

## UVPScoutingSubsystem::ExitVRMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 394 · function

```
void UVPScoutingSubsystem::ExitVRMode()
```

AST · строки 394–401

```
396 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
397 Если (VREditorModule.IsVREditorEnabled())
399   Вызывает VREditorModule.EnableVREditor(false)
```

<a id="sym-353642"></a>

## UVPScoutingSubsystem::IsLocationGridSnappingEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 403 · function

```
bool UVPScoutingSubsystem::IsLocationGridSnappingEnabled()
```

Возвращает результат FLevelEditorActionCallbacks::LocationGridSnap_IsChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает FLevelEditorActionCallbacks::LocationGridSnap_IsChecked()
```

<a id="sym-353643"></a>

## UVPScoutingSubsystem::ToggleLocationGridSnapping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 408 · function

```
void UVPScoutingSubsystem::ToggleLocationGridSnapping()
```

Передаёт управление FLevelEditorActionCallbacks::LocationGridSnap_Clicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает FLevelEditorActionCallbacks::LocationGridSnap_Clicked()
```

<a id="sym-353644"></a>

## UVPScoutingSubsystem::IsRotationGridSnappingEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 413 · function

```
bool UVPScoutingSubsystem::IsRotationGridSnappingEnabled()
```

Возвращает результат FLevelEditorActionCallbacks::RotationGridSnap_IsChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает FLevelEditorActionCallbacks::RotationGridSnap_IsChecked()
```

<a id="sym-353645"></a>

## UVPScoutingSubsystem::ToggleRotationGridSnapping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPScoutingSubsystem.cpp, строка 418 · function

```
void UVPScoutingSubsystem::ToggleRotationGridSnapping()
```

Передаёт управление FLevelEditorActionCallbacks::RotationGridSnap_Clicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает FLevelEditorActionCallbacks::RotationGridSnap_Clicked()
```

<a id="sym-353646"></a>

## UVPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorBlueprintLibrary.cpp, строка 19 · function

```
AVPEditorTickableActorBase * UVPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor(UObject * ContextObject,const TSubclassOf<AVPEditorTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

AST · строки 19–38

```
21 Если (ActorClass.Get() == nullptr)
23   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "VPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor - The ActorClass is invalid")
24   Возвращает nullptr
27 Объявляет — UWorld* World = ContextObject ? ContextObject->GetWorld() : nullptr;
28 Если (World == nullptr)
30   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "VPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor - The ContextObject is invalid.")
31   Возвращает nullptr
34 Объявляет — FActorSpawnParameters SpawnParams;
35 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
36 Объявляет — AVPEditorTickableActorBase* NewActor = World->SpawnActor<AVPEditorTickableActorBase>(ActorClass.Get(), Location, Rotation, SpawnParams);
37 Возвращает NewActor
```

<a id="sym-353647"></a>

## UVPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorBlueprintLibrary.cpp, строка 40 · function

```
AVPTransientEditorTickableActorBase * UVPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor(UObject * ContextObject,const TSubclassOf<AVPTransientEditorTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

AST · строки 40–59

```
42 Если (ActorClass.Get() == nullptr)
44   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "VPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor - The ActorClass is invalid")
45   Возвращает nullptr
48 Объявляет — UWorld* World = ContextObject ? ContextObject->GetWorld() : nullptr;
49 Если (World == nullptr)
51   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "VPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor - The ContextObject is invalid.")
52   Возвращает nullptr
55 Объявляет — FActorSpawnParameters SpawnParams;
56 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
57 Объявляет — AVPTransientEditorTickableActorBase* NewActor = World->SpawnActor<AVPTransientEditorTickableActorBase>(ActorClass.Get(), Location, Rotation, SpawnParams);
58 Возвращает NewActor
```

<a id="sym-353648"></a>

## UVPUtilitiesEditorBlueprintLibrary::ImportSnapshotTexture

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorBlueprintLibrary.cpp, строка 61 · function

```
UTexture * UVPUtilitiesEditorBlueprintLibrary::ImportSnapshotTexture(FString FileName,FString SubFolderName,FString AbsolutePathPackage)
```

AST · строки 61–113

```
63 Объявляет — UTexture* UnrealTexture = NULL;
65 Если (FileName.IsEmpty())
67   Возвращает UnrealTexture
70 Если (AbsolutePathPackage.IsEmpty())
72   Записывает в AbsolutePathPackage значение FPaths::ProjectSavedDir() + "VirtualProduction/Snapshots/" + SubFolderName + "/"
75 Объявляет — FString TextureName = FPaths::GetBaseFilename(FileName);
76 Записывает в TextureName значение ObjectTools::SanitizeObjectName(TextureName)
77 Объявляет — FString Extension = FPaths::GetExtension(FileName).ToLower();
79 Объявляет — FString PackageName = TEXT("/Game/Snapshots/" + SubFolderName + "/");
80 Обновляет PackageName операцией += с TextureName
81 Объявляет — UPackage* Package = CreatePackage(*PackageName);
82 Вызывает Package->FullyLoad()
85 Записывает в FileName значение AbsolutePathPackage + FileName
86 Объявляет — TArray<uint8> TextureData;
87 Если (!(FFileHelper::LoadFileToArray(TextureData, *FileName) && TextureData.Num() > 0))
89   Вызывает UE_LOGF(LogVPUtilitiesEditor, Warning, "Unable to find Texture file %ls", *FileName)
91 Иначе
93   Объявляет — UTextureFactory* TextureFactory = NewObject<UTextureFactory>();
94   Вызывает TextureFactory->AddToRoot()
95   Вызывает TextureFactory->SuppressImportOverwriteDialog()
97   Объявляет — const uint8* PtrTexture = TextureData.GetData();
98   Записывает в UnrealTexture значение Cast<UTexture>(TextureFactory->FactoryCreateBinary(UTexture2D::StaticClass(), Package, *TextureName, RF_Standalone | RF_Public, NULL, *Extension, PtrTexture, PtrTexture + TextureData.Num(), GWarn))
99   Если (UnrealTexture != nullptr)
101     Вызывает UnrealTexture->AssetImportData->Update(FileName)
103     Вызывает Package->MarkPackageDirty()
106     Вызывает FAssetRegistryModule::AssetCreated(UnrealTexture)
109   Вызывает TextureFactory->RemoveFromRoot()
112 Возвращает UnrealTexture
```

<a id="sym-353649"></a>

## UVPUtilitiesEditorBlueprintLibrary::GetDefaultOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorBlueprintLibrary.cpp, строка 115 · function

```
class:UOSCServer * UVPUtilitiesEditorBlueprintLibrary::GetDefaultOSCServer()
```

AST · строки 115–118

```
117 Возвращает FVPUtilitiesEditorModule::Get().GetOSCServer()
```

<a id="sym-353650"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 30 · prototype

```
LLM_DEFINE_TAG(VirtualProductionUtilities_VPUtilitiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-353651"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogVPUtilitiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-353652"></a>

## FVPUtilitiesEditorModule::StartupModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 37 · function

```
void FVPUtilitiesEditorModule::StartupModule()
```

AST · строки 37–52

```
39 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_VPUtilitiesEditor)
41 Вызывает FVPUtilitiesEditorStyle::Register()
43 Вызывает SGenlockProviderTab::RegisterNomadTabSpawner(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory())
44 Вызывает STimecodeProviderTab::RegisterNomadTabSpawner()
46 Вызывает RegisterSettings()
48 Если (GetDefault<UVPUtilitiesEditorSettings>()->bStartOSCServerAtLaunch)
50   Вызывает InitializeOSCServer()
```

<a id="sym-353653"></a>

## FVPUtilitiesEditorModule::ShutdownModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 54 · function

```
void FVPUtilitiesEditorModule::ShutdownModule()
```

AST · строки 54–63

```
56 Вызывает LLM_SCOPE_BYTAG(VirtualProductionUtilities_VPUtilitiesEditor)
58 Вызывает UnregisterSettings()
59 Вызывает STimecodeProviderTab::UnregisterNomadTabSpawner()
60 Вызывает SGenlockProviderTab::UnregisterNomadTabSpawner()
62 Вызывает FVPUtilitiesEditorStyle::Unregister()
```

<a id="sym-353654"></a>

## FVPUtilitiesEditorModule::GetOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 65 · function

```
UOSCServer * FVPUtilitiesEditorModule::GetOSCServer() const
```

Возвращает результат OSCServer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает OSCServer.Get()
```

<a id="sym-353655"></a>

## FVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 70 · function

```
const FPlacementCategoryInfo * FVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo() const
```

AST · строки 70–99

```
72 Если (GEditor)
74   Объявляет — IPlacementModeModule& PlacmentModeModule = IPlacementModeModule::Get();
76   Если (const FPlacementCategoryInfo* RegisteredInfo = PlacmentModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
78     Возвращает RegisteredInfo
80   Иначе
82     Объявляет — FPlacementCategoryInfo Info( LOCTEXT("VirtualProductionCategoryName", "Virtual Production"), FSlateIcon(FVPUtilitiesEditorStyle::GetStyleSetName(), "PlacementBrowser.Icons.VirtualProduction"), FLevelEditorOutlinerBuiltInCategories::VirtualProduction(), TEXT("PMVirtualProduction"), 25 );
89     Записывает в Info.ShortDisplayName значение LOCTEXT("VirtualProductionShortCategoryName", "VP")
90     Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
94     Возвращает PlacmentModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction())
98 Возвращает nullptr
```

<a id="sym-353656"></a>

## FVPUtilitiesEditorModule::RegisterSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 101 · function

```
void FVPUtilitiesEditorModule::RegisterSettings()
```

AST · строки 101–136

```
103 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
104 Если (SettingsModule != nullptr)
106   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "VirtualProduction", LOCTEXT("VirtualProductionSettingsName", "Virtual Production"), LOCTEXT("VirtualProductionSettingsDescription", "Configure the Virtual Production settings."), GetMutableDefault<UVPSettings>());
111   Объявляет — ISettingsSectionPtr EditorSettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "VirtualProductionEditor", LOCTEXT("VirtualProductionEditorSettingsName", "Virtual Production Editor"), LOCTEXT("VirtualProductionEditorSettingsDescription", "Configure the Virtual Production Editor settings."), GetMutableDefault<UVPUtilitiesEditorSettings>());
116   Объявляет — ISettingsSectionPtr EditorUserSettingsSection = SettingsModule->RegisterSettings("Editor", "Plugins", "VirtualProduction", LOCTEXT("VirtualProductionEditorUserSettingsName", "Virtual Production"), LOCTEXT("VirtualProductionEditorUserSettingsNameDescription", "Configure the Virtual Production Editor user settings"), GetMutableDefault<UVPUtilitiesEditorUserSettings>() );
122   Вызывает EditorUserSettingsSection->OnModified().BindRaw(this, &FVPUtilitiesEditorModule::OnSettingsModified)
124   Вызывает EditorSettingsSection->OnModified().BindRaw(this, &FVPUtilitiesEditorModule::OnSettingsModified)
127 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
128 Если (LevelEditorModule != nullptr)
130   Объявляет — FLevelEditorModule::FTitleBarItem Item;
131   Записывает в Item.Label значение LOCTEXT("VPRolesLabel", "VP Roles: ")
132   Записывает в Item.Value значение MakeAttributeLambda([]() { return FText::FromString(GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>()->GetActiveRolesString()); })
133   Записывает в Item.Visibility значение MakeAttributeLambda([]() { return GetMutableDefault<UVPSettings>()->bShowRoleInEditor ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; })
134   Вызывает LevelEditorModule->AddTitleBarItem(VPRoleNotificationBarIdentifier, Item)
```

<a id="sym-353657"></a>

## FVPUtilitiesEditorModule::RegisterSettings::__anon1541166e0102

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 132 · function

```
FVPUtilitiesEditorModule::RegisterSettings::__anon1541166e0102()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Возвращает FText::FromString(GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>()->GetActiveRolesString())
```

<a id="sym-353658"></a>

## FVPUtilitiesEditorModule::RegisterSettings::__anon1541166e0202

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 133 · function

```
FVPUtilitiesEditorModule::RegisterSettings::__anon1541166e0202()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Возвращает GetMutableDefault<UVPSettings>()->bShowRoleInEditor ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-353659"></a>

## FVPUtilitiesEditorModule::UnregisterSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 138 · function

```
void FVPUtilitiesEditorModule::UnregisterSettings()
```

AST · строки 138–153

```
140 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
141 Если (SettingsModule != nullptr)
143   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "VirtualProduction")
144   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "VirtualProduction")
145   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "VirtualProductionEditor")
148 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
149 Если (LevelEditorModule != nullptr)
151   Вызывает LevelEditorModule->RemoveTitleBarItem(VPRoleNotificationBarIdentifier)
```

<a id="sym-353660"></a>

## FVPUtilitiesEditorModule::InitializeOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 155 · function

```
void FVPUtilitiesEditorModule::InitializeOSCServer()
```

AST · строки 155–213

```
157 Если (OSCServer)
159   Вызывает OSCServer->Stop()
162 Объявляет — const UVPUtilitiesEditorSettings* Settings = GetDefault<UVPUtilitiesEditorSettings>();
163 Объявляет — FString ServerAddress = Settings->OSCServerAddress;
164 Объявляет — uint16 ServerPort = Settings->OSCServerPort;
166 Объявляет — const UVPUtilitiesEditorUserSettings* UserSettings = GetDefault<UVPUtilitiesEditorUserSettings>();
167 Объявляет — const FString& OverrideAddress = UserSettings->OverrideOSCServerAddress;
168 Объявляет — uint16 OverridePort = UserSettings->OverrideOSCServerPort;
170 Если (!OverrideAddress.IsEmpty())
172   Вызывает UE_LOGF(LogVPUtilitiesEditor, Display, "OSC Server address was overridden from %ls to %ls.", *ServerAddress, *OverrideAddress)
173   Записывает в ServerAddress значение OverrideAddress
176 Если (OverridePort != 0)
178   Вызывает UE_LOGF(LogVPUtilitiesEditor, Display, "OSC Server port was overridden from %d to %d.", ServerPort, OverridePort)
179   Записывает в ServerPort значение OverridePort
182 Если (OSCServer)
184   Вызывает OSCServer->SetAddress(ServerAddress, ServerPort)
185   Вызывает OSCServer->Listen()
187 Иначе
189   Вызывает OSCServer.Reset(UOSCManager::CreateOSCServer(ServerAddress, ServerPort, false, true, FString(), GetTransientPackage()))
191   Ветка препроцессора — #if WITH_EDITOR
194     Если (OSCServer)
196       Вызывает OSCServer->SetTickInEditor(true)
201 Объявляет — const TArray<FSoftObjectPath>& ListenerPaths = Settings->StartupOSCListeners;
202 Перебор — for (const FSoftObjectPath& ListenerPath : ListenerPaths)
204   Если (ListenerPath.IsValid())
206     Объявляет — UObject* Object = GetValid(ListenerPath.TryLoad());
207     Если (Object && GEditor)
209       Вызывает GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>()->TryRun(Object)
```

<a id="sym-353661"></a>

## FVPUtilitiesEditorModule::OnSettingsModified

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.cpp, строка 215 · function

```
bool FVPUtilitiesEditorModule::OnSettingsModified()
```

AST · строки 215–228

```
217 Объявляет — const UVPUtilitiesEditorSettings* Settings = GetDefault<UVPUtilitiesEditorSettings>();
218 Если (Settings->bStartOSCServerAtLaunch)
220   Вызывает InitializeOSCServer()
222 Иначе
222   Если (OSCServer)
224     Вызывает OSCServer->Stop()
227 Возвращает true
```

<a id="sym-353662"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVPUtilitiesEditor,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-353663"></a>

## FVPUtilitiesEditorModule::StartupModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 18 · prototype

```
void FVPUtilitiesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353652)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-353664"></a>

## FVPUtilitiesEditorModule::ShutdownModule

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 19 · prototype

```
void FVPUtilitiesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0354.md#sym-353653)

<a id="sym-353665"></a>

## FVPUtilitiesEditorModule::GetOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 25 · prototype

```
UOSCServer * FVPUtilitiesEditorModule::GetOSCServer() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353654)

Комментарий исходника

```
Get an OSC server that can be started at the module's startup.
```

<a id="sym-353666"></a>

## FVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 31 · prototype

```
const FPlacementCategoryInfo * FVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353655)

Комментарий исходника

```
Returns the Placement Mode Info for the Virtual Production category.
The category will be registered if it has not already been.
```

<a id="sym-353667"></a>

## FVPUtilitiesEditorModule::RegisterSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 35 · prototype

```
void FVPUtilitiesEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0354.md#sym-353656)

Комментарий исходника

```
Register VPUtilities settings.
```

<a id="sym-353668"></a>

## FVPUtilitiesEditorModule::UnregisterSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 38 · prototype

```
void FVPUtilitiesEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0354.md#sym-353659)

Комментарий исходника

```
Unregister VPUtilities settings
```

<a id="sym-353669"></a>

## FVPUtilitiesEditorModule::InitializeOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 41 · prototype

```
void FVPUtilitiesEditorModule::InitializeOSCServer()
```

[Разбор связанной реализации](symbols-0354.md#sym-353660)

Комментарий исходника

```
Start an OSC server and bind a an OSC listener to it.
```

<a id="sym-353670"></a>

## FVPUtilitiesEditorModule::OnSettingsModified

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorModule.h, строка 44 · prototype

```
bool FVPUtilitiesEditorModule::OnSettingsModified()
```

[Разбор связанной реализации](symbols-0354.md#sym-353661)

Комментарий исходника

```
Handler for when VP utilities settings are changed.
```

<a id="sym-353671"></a>

## UVPUtilitiesEditorSettings::UVPUtilitiesEditorSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorSettings.cpp, строка 5 · function

```
UVPUtilitiesEditorSettings::UVPUtilitiesEditorSettings()
```

AST · строки 5–8

```
6 Инициализирует — : OSCServerAddress(TEXT("127.0.0.1")) , OSCServerPort(5500)
8 Пустое тело функции.
```

<a id="sym-353672"></a>

## FVPUtilitiesEditorStyle::Register

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.cpp, строка 20 · function

```
void FVPUtilitiesEditorStyle::Register()
```

AST · строки 20–33

```
22 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
24 Записывает в VPUtilitiesEditorStyle::StyleInstance значение MakeUnique<FSlateStyleSet>(VPUtilitiesEditorStyle::NAME_StyleName)
25 Вызывает VPUtilitiesEditorStyle::StyleInstance->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/VirtualProductionUtilities/Content/Editor/Icons/"))
27 Вызывает VPUtilitiesEditorStyle::StyleInstance->Set("TabIcons.Genlock.Small", new IMAGE_BRUSH_SVG("Genlock", Icon16x16))
29 Вызывает VPUtilitiesEditorStyle::StyleInstance->Set("PlacementBrowser.Icons.VirtualProduction", new IMAGE_BRUSH_SVG("VirtualProduction", Icon16x16))
32 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*VPUtilitiesEditorStyle::StyleInstance.Get())
```

<a id="sym-353673"></a>

## FVPUtilitiesEditorStyle::Unregister

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.cpp, строка 35 · function

```
void FVPUtilitiesEditorStyle::Unregister()
```

AST · строки 35–39

```
37 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*VPUtilitiesEditorStyle::StyleInstance.Get())
38 Вызывает VPUtilitiesEditorStyle::StyleInstance.Reset()
```

<a id="sym-353674"></a>

## FVPUtilitiesEditorStyle::GetStyleSetName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.cpp, строка 41 · function

```
FName FVPUtilitiesEditorStyle::GetStyleSetName()
```

AST · строки 41–44

```
43 Возвращает VPUtilitiesEditorStyle::NAME_StyleName
```

<a id="sym-353675"></a>

## FVPUtilitiesEditorStyle::Get

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.cpp, строка 46 · function

```
const ISlateStyle & FVPUtilitiesEditorStyle::Get()
```

Границы Ctags · строки 46–50

```
48 Вызывает check(VPUtilitiesEditorStyle::StyleInstance.IsValid())
49 Возвращает *VPUtilitiesEditorStyle::StyleInstance.Get()
```

<a id="sym-353676"></a>

## FVPUtilitiesEditorStyle::Register

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.h, строка 15 · prototype

```
void FVPUtilitiesEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0354.md#sym-353672)

<a id="sym-353677"></a>

## FVPUtilitiesEditorStyle::Unregister

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.h, строка 16 · prototype

```
void FVPUtilitiesEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0354.md#sym-353673)

<a id="sym-353678"></a>

## FVPUtilitiesEditorStyle::GetStyleSetName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.h, строка 18 · prototype

```
FName FVPUtilitiesEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0354.md#sym-353674)

<a id="sym-353679"></a>

## FVPUtilitiesEditorStyle::Get

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VPUtilitiesEditorStyle.h, строка 20 · prototype

```
const ISlateStyle & FVPUtilitiesEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0354.md#sym-353675)

<a id="sym-353680"></a>

## AVRTool::AVRTool

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVRTool::AVRTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
13 Вызывает SetActorHiddenInGame(false)
```

<a id="sym-353681"></a>

## AVRTool::OnConstruction

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 16 · function

```
void AVRTool::OnConstruction(const FTransform & Transform)
```

AST · строки 16–21

```
18 Вызывает Super::OnConstruction(Transform)
20 Вызывает CreateEditorInput()
```

<a id="sym-353682"></a>

## AVRTool::CreateEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 23 · function

```
void AVRTool::CreateEditorInput()
```

AST · строки 23–30

```
25 Если (bReceivesEditorInput && !HasAnyFlags(RF_ClassDefaultObject) && !EditorOnlyInputComponent)
27   Записывает в EditorOnlyInputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("EdUtilActor_InputComponent0"), RF_Transient)
28   Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, EditorOnlyInputComponent)
```

<a id="sym-353683"></a>

## AVRTool::RemoveEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 32 · function

```
void AVRTool::RemoveEditorInput()
```

AST · строки 32–41

```
34 Вызывает ensure(!bReceivesEditorInput)
36 Если (EditorOnlyInputComponent)
38   Вызывает EditorOnlyInputComponent->DestroyComponent()
40 Записывает в EditorOnlyInputComponent значение nullptr
```

<a id="sym-353684"></a>

## AVRTool::PostEditChangeProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 44 · function

```
void AVRTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–53

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
49 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AVRTool, bReceivesEditorInput))
51   Вызывает SetReceivesEditorInput(bReceivesEditorInput)
```

<a id="sym-353685"></a>

## AVRTool::SetReceivesEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Private/VRTool.cpp, строка 57 · function

```
void AVRTool::SetReceivesEditorInput(bool bInValue)
```

AST · строки 57–68

```
59 Записывает в bReceivesEditorInput значение bInValue
60 Если (bReceivesEditorInput)
62   Вызывает CreateEditorInput()
64 Иначе
66   Вызывает RemoveEditorInput()
```

<a id="sym-353686"></a>

## IVPUtilitiesEditorModule::Get

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/IVPUtilitiesEditorModule.h, строка 21 · function

```
IVPUtilitiesEditorModule & IVPUtilitiesEditorModule::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FName ModuleName = "VPUtilitiesEditor";
24 Возвращает FModuleManager::LoadModuleChecked<IVPUtilitiesEditorModule>(ModuleName)
```

<a id="sym-353687"></a>

## IVPUtilitiesEditorModule::GetOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/IVPUtilitiesEditorModule.h, строка 30 · prototype

```
UOSCServer * IVPUtilitiesEditorModule::GetOSCServer() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-353688"></a>

## IVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/IVPUtilitiesEditorModule.h, строка 36 · prototype

```
const FPlacementCategoryInfo * IVPUtilitiesEditorModule::GetVirtualProductionPlacementCategoryInfo() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-353689"></a>

## STimecodeProvider::SLATE_BEGIN_ARGS

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/STimecodeProvider.h, строка 23 · function

```
STimecodeProvider::SLATE_BEGIN_ARGS(STimecodeProvider)
```

AST · строки 23–39

```
24 Инициализирует — : _TimecodeProviderColor(FLinearColor::Gray) , _DisplayFrameRate(true) , _DisplaySynchronizationState(true) , _TimecodeColor(FLinearColor::White) , _DisplayLabel(false) , _LabelColor(FLinearColor::Gray)
31 Объявляет — FSlateFontInfo NormalFontInfo = FCoreStyle::Get().GetFontStyle(TEXT("NormalText"));
32 Объявляет — int32 OriginalSize = NormalFontInfo.Size;
34 Записывает в _LabelFont значение NormalFontInfo
35 Записывает в NormalFontInfo.Size значение OriginalSize - 4
36 Записывает в _TimecodeProviderFont значение NormalFontInfo
37 Записывает в NormalFontInfo.Size значение OriginalSize + 16
38 Записывает в _TimecodeFont значение NormalFontInfo
```

<a id="sym-353690"></a>

## STimecodeProvider::SLATE_ATTRIBUTE

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/STimecodeProvider.h, строка 41 · prototype

```
STimecodeProvider::SLATE_ATTRIBUTE(FSlateFontInfo,TimecodeProviderFont)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The font for this TimecodeProvider text
```

<a id="sym-353691"></a>

## STimecodeProvider::GetTimecodeProvider

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/STimecodeProvider.h, строка 73 · prototype

```
const UTimecodeProvider * STimecodeProvider::GetTimecodeProvider() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353581)

<a id="sym-353692"></a>

## STimecodeProvider::HandleIconColorAndOpacity

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/STimecodeProvider.h, строка 74 · prototype

```
FSlateColor STimecodeProvider::HandleIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353582)

<a id="sym-353693"></a>

## STimecodeProvider::HandleStateText

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/STimecodeProvider.h, строка 75 · prototype

```
FText STimecodeProvider::HandleStateText() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353583)

<a id="sym-353694"></a>

## UVPScoutingSubsystemGestureManagerBase::UVPScoutingSubsystemGestureManagerBase

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 48 · prototype

```
UVPScoutingSubsystemGestureManagerBase::UVPScoutingSubsystemGestureManagerBase()
```

[Разбор связанной реализации](symbols-0354.md#sym-353602)

<a id="sym-353695"></a>

## UVPScoutingSubsystemGestureManagerBase::EditorTick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 52 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::EditorTick(float DeltaSeconds)
```

Явное объявление · строки 52–52

```
52 Событие UVPScoutingSubsystemGestureManagerBase::EditorTick допускает переопределение в Blueprint. Нативная точка реализации — EditorTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353609)

<a id="sym-353696"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnter

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 56 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnter()
```

Явное объявление · строки 56–56

```
56 Событие UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnter допускает переопределение в Blueprint. Нативная точка реализации — OnVREditingModeEnter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353610)

<a id="sym-353697"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExit

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 60 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExit()
```

Явное объявление · строки 60–60

```
60 Событие UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExit допускает переопределение в Blueprint. Нативная точка реализации — OnVREditingModeExit_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0354.md#sym-353611)

<a id="sym-353698"></a>

## UVPScoutingSubsystemGestureManagerBase::BeginDestroy

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 63 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0354.md#sym-353603)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-353699"></a>

## UVPScoutingSubsystemGestureManagerBase::Tick

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 67 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0354.md#sym-353604)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-353700"></a>

## UVPScoutingSubsystemGestureManagerBase::GetTickableTickType

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 68 · function

```
ETickableTickType UVPScoutingSubsystemGestureManagerBase::GetTickableTickType() const
```

AST · строки 68–68

```
68 Возвращает ETickableTickType::Conditional
```

<a id="sym-353701"></a>

## UVPScoutingSubsystemGestureManagerBase::IsTickable

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 69 · prototype

```
bool UVPScoutingSubsystemGestureManagerBase::IsTickable() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353605)

<a id="sym-353702"></a>

## UVPScoutingSubsystemGestureManagerBase::GetStatId

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 70 · prototype

```
TStatId UVPScoutingSubsystemGestureManagerBase::GetStatId() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353606)

<a id="sym-353703"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnterCallback

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 74 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeEnterCallback()
```

[Разбор связанной реализации](symbols-0354.md#sym-353607)

<a id="sym-353704"></a>

## UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExitCallback

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 75 · prototype

```
void UVPScoutingSubsystemGestureManagerBase::OnVREditingModeExitCallback()
```

[Разбор связанной реализации](symbols-0354.md#sym-353608)

<a id="sym-353705"></a>

## UVPScoutingSubsystem::UVPScoutingSubsystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 90 · prototype

```
UVPScoutingSubsystem::UVPScoutingSubsystem()
```

[Разбор связанной реализации](symbols-0354.md#sym-353612)

<a id="sym-353706"></a>

## UVPScoutingSubsystem::Initialize

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 92 · prototype

```
void UVPScoutingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0354.md#sym-353613)

<a id="sym-353707"></a>

## UVPScoutingSubsystem::Deinitialize

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 93 · prototype

```
void UVPScoutingSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0354.md#sym-353615)

<a id="sym-353708"></a>

## UVPScoutingSubsystem::ToggleVRScoutingUI

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 119 · prototype

```
void UVPScoutingSubsystem::ToggleVRScoutingUI(FVREditorFloatingUICreationContext & CreationContext)
```

[Разбор связанной реализации](symbols-0354.md#sym-353617)

Комментарий исходника

```
Open a widget UI in front of the user. Opens default VProd UI (defined via the 'Virtual Scouting User Interface' setting) if null.
```

<a id="sym-353709"></a>

## UVPScoutingSubsystem::HideInfoDisplayPanel

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 124 · prototype

```
void UVPScoutingSubsystem::HideInfoDisplayPanel()
```

[Разбор связанной реализации](symbols-0354.md#sym-353618)

Комментарий исходника

```
Hide VR Sequencer Window
```

<a id="sym-353710"></a>

## UVPScoutingSubsystem::IsVRScoutingUIOpen

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 129 · prototype

```
bool UVPScoutingSubsystem::IsVRScoutingUIOpen(const FName & PanelID)
```

[Разбор связанной реализации](symbols-0354.md#sym-353619)

Комментарий исходника

```
Check whether a widget UI is open
```

<a id="sym-353711"></a>

## UVPScoutingSubsystem::GetPanelActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 134 · prototype

```
AVREditorFloatingUI * UVPScoutingSubsystem::GetPanelActor(const FName & PanelID) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353620)

Комментарий исходника

```
Get UI panel Actor from the passed ID
```

<a id="sym-353712"></a>

## UVPScoutingSubsystem::GetPanelWidget

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 139 · prototype

```
UUserWidget * UVPScoutingSubsystem::GetPanelWidget(const FName & PanelID) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353621)

Комментарий исходника

```
Get UI panel widget from the passed ID
```

<a id="sym-353713"></a>

## UVPScoutingSubsystem::GetActiveEditorVRControllers

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 143 · prototype

```
TArray<UVREditorInteractor * > UVPScoutingSubsystem::GetActiveEditorVRControllers()
```

[Разбор связанной реализации](symbols-0354.md#sym-353622)

<a id="sym-353714"></a>

## UVPScoutingSubsystem::GetVProdPanelID

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 147 · function

```
const FName UVPScoutingSubsystem::GetVProdPanelID(const EVProdPanelIDs Panel)
```

AST · строки 147–168

```
149 Выбор ветви — switch (Panel)
151   Ветка EVProdPanelIDs::Main
152     Возвращает VProdPanelID
153   Ветка EVProdPanelIDs::Right
154     Возвращает VProdPanelRightID
155   Ветка EVProdPanelIDs::Left
156     Возвращает VProdPanelLeftID
157   Ветка EVProdPanelIDs::Context
158     Возвращает VProdPanelContextID
159   Ветка EVProdPanelIDs::Timeline
160     Возвращает VProdPanelTimelineID
161   Ветка EVProdPanelIDs::Measure
162     Возвращает VProdPanelMeasureID
163   Ветка EVProdPanelIDs::Gaffer
164     Возвращает VProdPanelGafferID
167 Возвращает VProdPanelID
```

<a id="sym-353715"></a>

## UVPScoutingSubsystem::GetDirectorName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 172 · prototype

```
FString UVPScoutingSubsystem::GetDirectorName()
```

[Разбор связанной реализации](symbols-0354.md#sym-353623)

<a id="sym-353716"></a>

## UVPScoutingSubsystem::GetShowName

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 176 · prototype

```
FString UVPScoutingSubsystem::GetShowName()
```

[Разбор связанной реализации](symbols-0354.md#sym-353624)

<a id="sym-353717"></a>

## UVPScoutingSubsystem::IsUsingMetricSystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 182 · prototype

```
bool UVPScoutingSubsystem::IsUsingMetricSystem()
```

[Разбор связанной реализации](symbols-0354.md#sym-353625)

Комментарий исходника

```
Whether the VR user wants to use the metric system instead of imperial
```

<a id="sym-353718"></a>

## UVPScoutingSubsystem::SetIsUsingMetricSystem

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 187 · prototype

```
void UVPScoutingSubsystem::SetIsUsingMetricSystem(const bool bInUseMetricSystem)
```

[Разбор связанной реализации](symbols-0354.md#sym-353626)

Комментарий исходника

```
Set whether the VR user wants to use the metric system instead of imperial
```

<a id="sym-353719"></a>

## UVPScoutingSubsystem::IsUsingTransformGizmo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 192 · prototype

```
bool UVPScoutingSubsystem::IsUsingTransformGizmo()
```

[Разбор связанной реализации](symbols-0354.md#sym-353627)

Комментарий исходника

```
Whether the VR user wants to have the transform gizmo enabled
```

<a id="sym-353720"></a>

## UVPScoutingSubsystem::SetIsUsingTransformGizmo

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 197 · prototype

```
void UVPScoutingSubsystem::SetIsUsingTransformGizmo(const bool bInIsUsingTransformGizmo)
```

[Разбор связанной реализации](symbols-0354.md#sym-353628)

Комментарий исходника

```
Set whether the VR user wants to have the transform gizmo enabled
```

<a id="sym-353721"></a>

## UVPScoutingSubsystem::SetShowTransformGizmoCVar

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 202 · prototype

```
void UVPScoutingSubsystem::SetShowTransformGizmoCVar(const bool bInShowTransformGizmoCVar)
```

[Разбор связанной реализации](symbols-0354.md#sym-353629)

Комментарий исходника

```
Set value of cvar "VI.ShowTransformGizmo"
```

<a id="sym-353722"></a>

## UVPScoutingSubsystem::GetFlightSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 207 · prototype

```
float UVPScoutingSubsystem::GetFlightSpeed()
```

[Разбор связанной реализации](symbols-0354.md#sym-353630)

Комментарий исходника

```
Get flight speed for scouting in VR
```

<a id="sym-353723"></a>

## UVPScoutingSubsystem::SetFlightSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 212 · prototype

```
void UVPScoutingSubsystem::SetFlightSpeed(const float InFlightSpeed)
```

[Разбор связанной реализации](symbols-0354.md#sym-353631)

Комментарий исходника

```
Set flight speed for scouting in VR
```

<a id="sym-353724"></a>

## UVPScoutingSubsystem::GetGripNavSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 217 · prototype

```
float UVPScoutingSubsystem::GetGripNavSpeed()
```

[Разбор связанной реализации](symbols-0354.md#sym-353632)

Комментарий исходника

```
Get grip nav speed for scouting in VR
```

<a id="sym-353725"></a>

## UVPScoutingSubsystem::SetGripNavSpeed

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 222 · prototype

```
void UVPScoutingSubsystem::SetGripNavSpeed(const float InGripNavSpeed)
```

[Разбор связанной реализации](symbols-0354.md#sym-353633)

Комментарий исходника

```
Set grip nav speed for scouting in VR
```

<a id="sym-353726"></a>

## UVPScoutingSubsystem::IsUsingInertiaDamping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 227 · prototype

```
bool UVPScoutingSubsystem::IsUsingInertiaDamping()
```

[Разбор связанной реализации](symbols-0354.md#sym-353634)

Комментарий исходника

```
Whether grip nav inertia is enabled when scouting in VR
```

<a id="sym-353727"></a>

## UVPScoutingSubsystem::SetIsUsingInertiaDamping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 232 · prototype

```
void UVPScoutingSubsystem::SetIsUsingInertiaDamping(const bool bInIsUsingInertiaDamping)
```

[Разбор связанной реализации](symbols-0354.md#sym-353635)

Комментарий исходника

```
Set whether grip nav inertia is enabled when scouting in VR
```

<a id="sym-353728"></a>

## UVPScoutingSubsystem::SetInertiaDampingCVar

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 237 · prototype

```
void UVPScoutingSubsystem::SetInertiaDampingCVar(const float InInertiaDamping)
```

[Разбор связанной реализации](symbols-0354.md#sym-353636)

Комментарий исходника

```
Set value of cvar "VI.HighSpeedInertiaDamping"
```

<a id="sym-353729"></a>

## UVPScoutingSubsystem::IsHelperSystemEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 242 · prototype

```
bool UVPScoutingSubsystem::IsHelperSystemEnabled()
```

[Разбор связанной реализации](symbols-0354.md#sym-353637)

Комментарий исходника

```
Whether the helper system on the controllers is enabled
```

<a id="sym-353730"></a>

## UVPScoutingSubsystem::SetIsHelperSystemEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 247 · prototype

```
void UVPScoutingSubsystem::SetIsHelperSystemEnabled(const bool bInIsHelperSystemEnabled)
```

[Разбор связанной реализации](symbols-0354.md#sym-353638)

Комментарий исходника

```
Set whether the helper system on the controllers is enabled
```

<a id="sym-353731"></a>

## UVPScoutingSubsystem::GetVREditorMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 252 · prototype

```
UVREditorMode * UVPScoutingSubsystem::GetVREditorMode()
```

[Разбор связанной реализации](symbols-0354.md#sym-353639)

Комментарий исходника

```
Get VR Editor Mode object
```

<a id="sym-353732"></a>

## UVPScoutingSubsystem::EnterVRMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 257 · prototype

```
bool UVPScoutingSubsystem::EnterVRMode()
```

[Разбор связанной реализации](symbols-0354.md#sym-353640)

Комментарий исходника

```
Enter VR Mode
```

<a id="sym-353733"></a>

## UVPScoutingSubsystem::ExitVRMode

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 262 · prototype

```
void UVPScoutingSubsystem::ExitVRMode()
```

[Разбор связанной реализации](symbols-0354.md#sym-353641)

Комментарий исходника

```
Exit VR Mode
```

<a id="sym-353734"></a>

## UVPScoutingSubsystem::IsLocationGridSnappingEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 267 · prototype

```
bool UVPScoutingSubsystem::IsLocationGridSnappingEnabled()
```

[Разбор связанной реализации](symbols-0354.md#sym-353642)

Комментарий исходника

```
Whether location grid snapping is enabled
```

<a id="sym-353735"></a>

## UVPScoutingSubsystem::ToggleLocationGridSnapping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 272 · prototype

```
void UVPScoutingSubsystem::ToggleLocationGridSnapping()
```

[Разбор связанной реализации](symbols-0354.md#sym-353643)

Комментарий исходника

```
Toggle location grid snapping
```

<a id="sym-353736"></a>

## UVPScoutingSubsystem::IsRotationGridSnappingEnabled

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 277 · prototype

```
bool UVPScoutingSubsystem::IsRotationGridSnappingEnabled()
```

[Разбор связанной реализации](symbols-0354.md#sym-353644)

Комментарий исходника

```
Whether rotation grid snapping is enabled
```

<a id="sym-353737"></a>

## UVPScoutingSubsystem::ToggleRotationGridSnapping

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 282 · prototype

```
void UVPScoutingSubsystem::ToggleRotationGridSnapping()
```

[Разбор связанной реализации](symbols-0354.md#sym-353645)

Комментарий исходника

```
Toggle rotation grid snapping
```

<a id="sym-353738"></a>

## UVPScoutingSubsystem::OnEngineInitComplete

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPScoutingSubsystem.h, строка 288 · prototype

```
void UVPScoutingSubsystem::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0354.md#sym-353616)

<a id="sym-353739"></a>

## UVPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorBlueprintLibrary.h, строка 24 · prototype

```
AVPEditorTickableActorBase * UVPUtilitiesEditorBlueprintLibrary::SpawnVPEditorTickableActor(UObject * ContextObject,const TSubclassOf<AVPEditorTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

[Разбор связанной реализации](symbols-0354.md#sym-353646)

Комментарий исходника

```
Spawn an editor-only virtual production tickable actor 
@note Actors based on the non-transient AVPEditorTickableActorBase will be saved in the level. 
@note Being non-transient also means that transactions happening on them will be replicated on other connected multi-user machines
```

<a id="sym-353740"></a>

## UVPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorBlueprintLibrary.h, строка 32 · prototype

```
AVPTransientEditorTickableActorBase * UVPUtilitiesEditorBlueprintLibrary::SpawnVPTransientEditorTickableActor(UObject * ContextObject,const TSubclassOf<AVPTransientEditorTickableActorBase> ActorClass,const FVector Location,const FRotator Rotation)
```

[Разбор связанной реализации](symbols-0354.md#sym-353647)

Комментарий исходника

```
Spawn an editor-only transient virtual production tickable actor
@note Actors based on the transient AVPTransientEditorTickableActorBase will NOT be saved in the level.
@note Being transient also means that transactions happening on them will NOT be replicated on other connected multi-user machines
```

<a id="sym-353741"></a>

## UVPUtilitiesEditorBlueprintLibrary::ImportSnapshotTexture

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorBlueprintLibrary.h, строка 36 · prototype

```
UTexture * UVPUtilitiesEditorBlueprintLibrary::ImportSnapshotTexture(FString FileName,FString SubFolderName,FString AbsolutePathPackage)
```

[Разбор связанной реализации](symbols-0354.md#sym-353648)

Комментарий исходника

```
Imports Image file into VirtualProduction/Snapshots/ folder
```

<a id="sym-353742"></a>

## UVPUtilitiesEditorBlueprintLibrary::GetDefaultOSCServer

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorBlueprintLibrary.h, строка 40 · prototype

```
class:UOSCServer * UVPUtilitiesEditorBlueprintLibrary::GetDefaultOSCServer()
```

[Разбор связанной реализации](symbols-0354.md#sym-353649)

Комментарий исходника

```
Get the default OSC server.
```

<a id="sym-353743"></a>

## UVPUtilitiesEditorSettings::UVPUtilitiesEditorSettings

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorSettings.h, строка 24 · prototype

```
UVPUtilitiesEditorSettings::UVPUtilitiesEditorSettings()
```

[Разбор связанной реализации](symbols-0354.md#sym-353671)

<a id="sym-353744"></a>

## UVPUtilitiesEditorUserSettings::PostInitProperties

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VPUtilitiesEditorSettings.h, строка 109 · function

```
void UVPUtilitiesEditorUserSettings::PostInitProperties()
```

AST · строки 109–125

```
111 Вызывает Super::PostInitProperties()
113 Объявляет — FString OverrideAddress;
114 Объявляет — uint16 OverridePort;
116 Если (FParse::Value(FCommandLine::Get(), TEXT("-VPOSCServerAddress="), OverrideAddress))
118   Записывает в OverrideOSCServerAddress значение MoveTemp(OverrideAddress)
121 Если (FParse::Value(FCommandLine::Get(), TEXT("-VPOSCServerPort="), OverridePort))
123   Записывает в OverrideOSCServerPort значение OverridePort
```

<a id="sym-353745"></a>

## AVRTool::AVRTool

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 18 · prototype

```
AVRTool::AVRTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0354.md#sym-353680)

<a id="sym-353746"></a>

## AVRTool::OnConstruction

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 20 · prototype

```
void AVRTool::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0354.md#sym-353681)

<a id="sym-353747"></a>

## AVRTool::PostEditChangeProperty

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 22 · prototype

```
void AVRTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0354.md#sym-353684)

<a id="sym-353748"></a>

## AVRTool::GetInputComponent

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 27 · function

```
UInputComponent * AVRTool::GetInputComponent() const
```

Возвращает результат EditorOnlyInputComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает EditorOnlyInputComponent.Get()
```

<a id="sym-353749"></a>

## AVRTool::SetReceivesEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 33 · prototype

```
void AVRTool::SetReceivesEditorInput(bool bInValue)
```

[Разбор связанной реализации](symbols-0354.md#sym-353685)

<a id="sym-353750"></a>

## AVRTool::GetReceivesEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 36 · function

```
bool AVRTool::GetReceivesEditorInput() const
```

AST · строки 36–39

```
38 Возвращает bReceivesEditorInput
```

<a id="sym-353751"></a>

## AVRTool::CreateEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 44 · prototype

```
void AVRTool::CreateEditorInput()
```

[Разбор связанной реализации](symbols-0354.md#sym-353682)

Комментарий исходника

```
Creates the EditorOnlyInputComponent if it does not already exist and registers all subobject callbacks to it
```

<a id="sym-353752"></a>

## AVRTool::RemoveEditorInput

Plugins/Experimental/VirtualProductionUtilities/Source/VPUtilitiesEditor/Public/VRTool.h, строка 47 · prototype

```
void AVRTool::RemoveEditorInput()
```

[Разбор связанной реализации](symbols-0354.md#sym-353683)

Комментарий исходника

```
Removes the EditorOnlyInputComponent from this utility actor
```

<a id="sym-353753"></a>

## StructExample::AddValues

Plugins/Experimental/Volumetrics/Shaders/Private/TestCustomNode.ush, строка 6 · function

```
float StructExample::AddValues(float inA,float inB)
```

AST · строки 6–9

```
8 Возвращает inA + inB
```

<a id="sym-353754"></a>

## CloudScene::SphereIntersection

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 69 · function

```
float3 CloudScene::SphereIntersection(float inRadius)
```

AST · строки 69–81

```
71 Объявляет — float B = dot(RD, RO);
72 Объявляет — float C = dot(RO, RO) - inRadius * inRadius;
74 Объявляет — float t0 = -B - sqrt(B * B - C);
75 Объявляет — float t1 = -B + sqrt(B * B - C);
77 Записывает в t0 значение max(t0, 0)
78 Записывает в t1 значение (t1 > 0) ? min(t1, SceneDepth) : t1
80 Возвращает float3(t0, t1, max(0, t1 - t0))
```

<a id="sym-353755"></a>

## CloudScene::GetMipLevel

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 83 · function

```
float CloudScene::GetMipLevel(float RayDistance,float RepeatSize)
```

AST · строки 83–88

```
85 Объявляет — float TexelsPerPixel = ((RayDistance * TanHalfFOV * 2) / RepeatSize) * (VolumeResolution / max(ViewSize.x, ViewSize.y));
86 Возвращает max(0, log2(TexelsPerPixel))
```

<a id="sym-353756"></a>

## CloudScene::GetNormalizedRingDistance

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 90 · function

```
float CloudScene::GetNormalizedRingDistance(float3 Pos,float ringnoise)
```

AST · строки 90–99

```
92 Объявляет — float radialdist = length(Pos);
93 Обновляет radialdist операцией -= с GroundRadius + CloudLayerAltitude
94 Обновляет radialdist операцией /= с CloudLayerThickness + DetailAltitudeShift_a
96 Обновляет radialdist операцией += с ringnoise
98 Возвращает radialdist
```

<a id="sym-353757"></a>

## CloudScene::GetLayerFalloff

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 101 · function

```
float CloudScene::GetLayerFalloff(float3 Pos,float layernoise)
```

AST · строки 101–106

```
103 Объявляет — float ringdist = GetNormalizedRingDistance(Pos, layernoise);
105 Возвращает (1.0 - exp(-ringdist * CloudLowerFalloff)) * (1.0 - exp(-(1.0 - ringdist) * CloudUpperFalloff))
```

<a id="sym-353758"></a>

## CloudScene::SampleCloudLayer

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 108 · function

```
float CloudScene::SampleCloudLayer(float3 inPos,float inDetailAmount)
```

AST · строки 108–133

```
111 Объявляет — float4 flatsample = CloudMaskTexture.SampleLevel(CloudMaskTextureSampler, (inPos.xy / CloudMaskScale) - OffsetXY, 0);
113 Объявляет — float detailnoise1 = CloudVolumeTexture.SampleLevel(CloudVolumeTextureSampler, (inPos / DetailScale_a) + Panner, 0 + DetailMip_a).r - 0.5;
114 Объявляет — float detailnoise2 = CloudVolumeTexture.SampleLevel(CloudVolumeTextureSampler, (inPos / DetailScale_b) + Panner, 0 + DetailMip_b).r - 0.5;
116 Объявляет — float volsample = flatsample.r + ((detailnoise1) * inDetailAmount);
119 Ветка препроцессора — #if UseDetailTexture
120   Объявляет — float detailsample = VolumeTex.SampleLevel(VolumeTexSampler, (inPos / Cloud2Divisor) + Pan, 0.0 + Mip2).r;
121   Записывает в volsample значение volsample + ((detailsample - 0.5) * Detail1Amount) - CloudMaskParams.g
122   Ветка препроцессора — #else
123     Записывает в volsample значение volsample - CloudMaskBias
126 Объявляет — float falloff = GetLayerFalloff(inPos, (volsample - 1.0) * DetailAltitudeShift_a);
127 Обновляет volsample операцией -= с (1.0 / max(0.01, falloff)) * CloudMaskBias
128 Обновляет volsample операцией *= с CloudDensity
129 Обновляет volsample операцией *= с saturate(falloff)
132 Возвращает volsample
```

<a id="sym-353759"></a>

## CloudScene::RayMarch

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 135 · function

```
float4 CloudScene::RayMarch(float3 Pos,float3 Dir,int Steps,float MaxDist)
```

AST · строки 135–264

```
137 Объявляет — float accum = 0;
138 Объявляет — float dist = 0;
139 Объявляет — float3 lightenergy = 0;
140 Объявляет — float cursample, lastsample, curdensity = 0;
142 Цикл — for (int i = 0; i < Steps; i++)
146   Записывает в cursample значение SampleCloudLayer(Pos, DetailAmount_a)
150   Если (cursample > 0)
153     Обновляет accum операцией += с cursample
155     Объявляет — float3 lpos = Pos;
156     Обновляет lpos операцией -= с LV * ShadowStep
157     Объявляет — float shadowdist = 0;
158     Объявляет — float shadowlength = 0;
160     Цикл — for (int shadowstep = 0; shadowstep < NumShadowSteps; shadowstep++)
165       Обновляет lpos операцией += с LV * ShadowStep
167       Объявляет — float lsample = SampleCloudLayer(lpos, DetailAmount_a);
169       Обновляет shadowdist операцией += с max(0, lsample)
173     Записывает в curdensity значение 1.0 - exp(-max(0.0, cursample) * DensityStep)
175     Обновляет lightenergy операцией += с exp(-shadowdist * ShadowDensity * ShadowStep) * curdensity * SunColor * Transmittance
177     Ветка препроцессора — #if 1
183       Объявляет — float4 scattervalues = ScatterDensityOctaves;
189       Объявляет — float4 scatterenergy = exp(-shadowdist * ShadowDensity * ShadowStep * scattervalues);
194       Обновляет lightenergy операцией += с dot(scatterenergy, ScatterIntensityOctaves) * curdensity * SunColor * Transmittance
197     Ветка препроцессора — #if 0
198       Обновляет lightenergy операцией += с exp(-shadowdist * ShadowDensity * shadowstepsize) * curdensity * SunColor * transmittance
200       Объявляет — float scattersample = VolumeTex.SampleLevel(VolumeTexSampler, (Pos / CloudDivisor) + Pan, 0.0 + Mip1).r;
201       Записывает в scattersample значение exp(-pow((1 - scattersample), ScatteringParams.g) * ScatteringParams.r)
203       Обновляет shadowdist операцией *= с scattersample
204       Обновляет lightenergy операцией += с exp(-shadowdist * ScatteringParams.a * shadowstepsize) * curdensity * SunColor * transmittance * ScatteringParams.b
212     Если (Transmittance < 0.001)
218     Ветка препроцессора — #if 1 //Sky Lighting
219       Записывает в lpos значение Pos + normalize(Pos) * DensityStep
220       Объявляет — float lsample = SampleCloudLayer(lpos, DetailAmount_a);
221       Записывает в shadowdist значение lsample
222       Записывает в lpos значение Pos + normalize(Pos) * DensityStep * 2.0
223       Записывает в lsample значение SampleCloudLayer(lpos, DetailAmount_a)
224       Обновляет shadowdist операцией += с lsample
225       Записывает в shadowdist значение max(0, shadowdist)
227       Обновляет lightenergy операцией += с exp(-shadowdist * AmbientDensity * DensityStep) * curdensity * SkyColor * Transmittance
231     Ветка препроцессора — #if 1 // ground bounce
232       Записывает в shadowdist значение max(0, cursample)
233       Записывает в lpos значение Pos - normalize(Pos) * DensityStep
234       Записывает в lsample значение SampleCloudLayer(lpos, DetailAmount_a)
235       Записывает в shadowdist значение max(0, lsample)
236       Записывает в lpos значение Pos - normalize(Pos) * DensityStep * 2
237       Записывает в lsample значение SampleCloudLayer(lpos, DetailAmount_a)
238       Обновляет shadowdist операцией += с max(0, lsample)
239       Записывает в shadowdist значение max(0, shadowdist)
242       Обновляет lightenergy операцией += с exp(-shadowdist * AmbientDensity * DensityStep) * curdensity * GroundColor * Transmittance * dot(0.3, SkyColor)
246     Обновляет Transmittance операцией *= с 1.0 - curdensity
249   Если (dist > MaxDist)
254     Возвращает float4(lightenergy, accum)
257   Обновляет Pos операцией += с Dir * DensityStep
260   Обновляет accumdist операцией += с DensityStep * Transmittance
263 Возвращает float4(lightenergy, Transmittance)
```

<a id="sym-353760"></a>

## CloudScene::Render

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 266 · function

```
float4 CloudScene::Render()
```

AST · строки 266–367

```
268 Объявляет — float LayerABottom = GroundRadius + CloudLayerAltitude;
269 Объявляет — float LayerATop = LayerABottom + CloudLayerThickness;
271 Объявляет — float3 PlanetOuter = SphereIntersection(GroundRadius);
274 Если (SceneDepth > 650000 && PlanetOuter.x > 0)
276   Записывает в SceneDepth значение PlanetOuter.x
279 Объявляет — float3 LayerAOuter = SphereIntersection(LayerATop);
280 Объявляет — float3 LayerAInner = SphereIntersection(LayerABottom);
282 Объявляет — float cloudentry = LayerAOuter.x;
283 Объявляет — float cloudexit = LayerAOuter.y;
287 Объявляет — float mask = (LayerAInner.x > 0) ? 1 : 0;
289 Обновляет mask операцией *= с (PlanetOuter.x > 0) ? 0 : 1
292 Если (mask == 1)
294   Записывает в cloudexit значение min(LayerAInner.x, SceneDepth)
299 Если (LayerAInner.z > 0)
301   Записывает в cloudexit значение min(LayerAInner.x, SceneDepth)
305 Если (LayerAInner.x == 0 && LayerAInner.z > 0)
311   Записывает в cloudentry значение LayerAInner.y
312   Записывает в cloudexit значение LayerAOuter.y
315 Объявляет — float4 clouds = 0;
316 Объявляет — float clouddist = cloudexit - cloudentry;
317 Объявляет — float tracedist = 0;
319 Если (clouddist > 0)
321   Записывает в accumdist значение cloudentry
325   Объявляет — float calcstep = ceil(clouddist / DensityStep);
328   Записывает в clouds значение RayMarch(RO + cloudentry * RD, RD, Steps, clouddist)
331 Если (mask == 1 && LayerAInner.y < SceneDepth)
333   Записывает в cloudentry значение min(LayerAInner.y, SceneDepth)
334   Записывает в cloudexit значение min(LayerAOuter.y, SceneDepth)
338   Записывает в tracedist значение cloudexit - cloudentry
340   Обновляет clouds операцией += с RayMarch(RO + cloudentry * RD, RD, Steps, tracedist)
342   Обновляет clouddist операцией += с tracedist
343   Обновляет clouddist операцией += с LayerAInner.z
347 Обновляет clouddist операцией /= с 2.0 * GroundRadius
349 Ветка препроцессора — #if 0
350   Обновляет accumdist операцией /= с 10000
351   Объявляет — float aerialp = (1-exp(-accumdist * AtmosphereDensity));
352   Записывает в transmittance значение lerp(transmittance, 1.0, aerialp)
353   Обновляет clouds.rgb операцией *= с 1.0-aerialp
354   Обновляет clouds.rgb операцией += с (SunColor + SkyColor) * aerialp * ExtraFog
355   Ветка препроцессора — #else
356     Объявляет — float3 appos = RO + (accumdist * RD) - float3(0, 0, GroundRadius);
356     Операция — ;
357     Объявляет — float4 ap = MaterialExpressionSkyAtmosphereAerialPerspective(Parameters, appos);
358     Обновляет clouds.rgb операцией *= с ap.a
359     Обновляет clouds.rgb операцией += с ap.rgb * 1.0 * (1.0 - Transmittance)
366 Возвращает float4(clouds.rgb, Transmittance)
```

<a id="sym-353761"></a>

## CloudSceneMaker::MakeCloudLayer

Plugins/Experimental/Volumetrics/Shaders/Private/VolumetricCloudFunctions.ush, строка 376 · function

```
CloudScene CloudSceneMaker::MakeCloudLayer(FMaterialPixelParameters InParameters,float inPlanetRadius,float inSteps,float inStepSize,Texture2D inCloudMask,SamplerState inMaskSampler,float4 inCloudBaseParams,float4 inFalloffParams,Texture3D inVolTex,SamplerState inVolSampler,float4 inDetailParamsA,float4 inDetailParamsB,float3 inSunColor,float3 inSkyColor,float3 inGroundColor,float4 inScatteringParams,float3 inPanner,float4 inDensityParams,float3 inRO,float3 inRD,float3 inLV,float inSceneDepth,float inTanHalfFOV,float2 inViewSize)
```

AST · строки 376–450

```
403 Записывает в NewClouds.Parameters значение InParameters
404 Записывает в NewClouds.GroundRadius значение inPlanetRadius
405 Записывает в NewClouds.Steps значение inSteps
406 Записывает в NewClouds.DensityStep значение inStepSize * min(4, 1 / abs(inRD.z))
407 Записывает в NewClouds.ShadowStep значение inStepSize * min(8, 1 / abs(inLV.z))
408 Записывает в NewClouds.CloudMaskTexture значение inCloudMask
409 Записывает в NewClouds.CloudMaskTextureSampler значение inMaskSampler
410 Записывает в NewClouds.CloudMaskScale значение inCloudBaseParams.r
411 Записывает в NewClouds.CloudMaskBias значение inCloudBaseParams.g
412 Записывает в NewClouds.OffsetXY значение inCloudBaseParams.ba
413 Записывает в NewClouds.CloudLayerAltitude значение inFalloffParams.r
414 Записывает в NewClouds.CloudLayerThickness значение inFalloffParams.g
415 Записывает в NewClouds.CloudUpperFalloff значение inFalloffParams.b
416 Записывает в NewClouds.CloudLowerFalloff значение inFalloffParams.a
417 Записывает в NewClouds.CloudVolumeTexture значение inVolTex
418 Записывает в NewClouds.CloudVolumeTextureSampler значение inVolSampler
419 Записывает в NewClouds.DetailScale_a значение inDetailParamsA.r
420 Записывает в NewClouds.DetailAmount_a значение inDetailParamsA.g
421 Записывает в NewClouds.DetailMip_a значение inDetailParamsA.b
422 Записывает в NewClouds.DetailAltitudeShift_a значение inDetailParamsA.a
423 Записывает в NewClouds.DetailScale_b значение inDetailParamsB.r
424 Записывает в NewClouds.DetailAmount_b значение inDetailParamsB.g
425 Записывает в NewClouds.DetailMip_b значение inDetailParamsB.b
426 Записывает в NewClouds.SunColor значение inSunColor
427 Записывает в NewClouds.SkyColor значение inSkyColor
428 Записывает в NewClouds.GroundColor значение inGroundColor
429 Записывает в NewClouds.InternalScatterBoost значение inScatteringParams.r
430 Записывает в NewClouds.InternalScatterPower значение inScatteringParams.g
431 Записывает в NewClouds.ScatterIntensityOctaves значение float4(1, inScatteringParams.b, inScatteringParams.b * inScatteringParams.b, inScatteringParams.b * inScatteringParams.b * inScatteringParams.b)
432 Записывает в NewClouds.ScatterDensityOctaves значение float4(1, inScatteringParams.a, inScatteringParams.a * inScatteringParams.a, inScatteringParams.a * inScatteringParams.a * inScatteringParams.a)
433 Записывает в NewClouds.Panner значение inPanner
434 Записывает в NewClouds.CloudDensity значение inDensityParams.r / 1000
435 Записывает в NewClouds.ShadowDensity значение inDensityParams.g
436 Записывает в NewClouds.AmbientDensity значение inDensityParams.b
437 Записывает в NewClouds.PowderDensity значение inDensityParams.a
438 Записывает в NewClouds.RO значение inRO
439 Записывает в NewClouds.RD значение inRD
440 Записывает в NewClouds.LV значение inLV
441 Записывает в NewClouds.SceneDepth значение inSceneDepth
442 Записывает в NewClouds.TanHalfFOV значение inTanHalfFOV
443 Записывает в NewClouds.VolumeResolution значение 256
444 Записывает в NewClouds.ViewSize значение inViewSize
445 Записывает в NewClouds.LightEnergy значение 0
446 Записывает в NewClouds.Transmittance значение 1
447 Записывает в NewClouds.accumdist значение 0
449 Возвращает NewClouds
```

<a id="sym-353762"></a>

## GetWaveRTData

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 37 · function

```
FWaveParams GetWaveRTData(GerstnerWaveRenderer inWaveRenderer,Texture2D inWaveParamsRT,SamplerState inWaveParamsRTSampler,int inWaveIndex,int inWaterBodyIndex)
```

AST · строки 37–61

```
39 Объявляет — FWaveParams OutWaveParams;
41 Объявляет — float2 WaveUV;
42 Объявляет — float WaveUV_b;
44 Обновляет inWaveIndex операцией *= с 2
46 Записывает в WaveUV.x значение inWaveIndex / inWaveRenderer.WaveParamRTSize.x
47 Записывает в WaveUV.y значение inWaterBodyIndex / inWaveRenderer.WaveParamRTSize.y
48 Обновляет WaveUV операцией += с 0.5 / inWaveRenderer.WaveParamRTSize
50 Записывает в WaveUV_b значение WaveUV.x + (1 / inWaveRenderer.WaveParamRTSize.x)
52 Записывает в OutWaveParams.Direction значение inWaveParamsRT.SampleLevel(inWaveParamsRTSampler, WaveUV, 0).rg
54 Объявляет — float3 TempParams = inWaveParamsRT.SampleLevel(inWaveParamsRTSampler, float2(WaveUV_b, WaveUV.y), 0).rgb;
56 Записывает в OutWaveParams.Wavelength значение TempParams.x
57 Записывает в OutWaveParams.Amplitude значение TempParams.y
58 Записывает в OutWaveParams.Steepness значение TempParams.z
60 Возвращает OutWaveParams
```

<a id="sym-353763"></a>

## AddWaves

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 63 · function

```
WaveOutput AddWaves(WaveOutput inWaveA,WaveOutput inWaveB)
```

AST · строки 63–69

```
65 Обновляет inWaveA.Normal операцией += с inWaveB.Normal
66 Обновляет inWaveA.WPO операцией += с inWaveB.WPO
68 Возвращает inWaveA
```

<a id="sym-353764"></a>

## FinalizeNormal

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 71 · function

```
float3 FinalizeNormal(float3 inNormal)
```

AST · строки 71–74

```
73 Возвращает normalize(float3(inNormal.xy, 1 - inNormal.z))
```

<a id="sym-353765"></a>

## PackNormalAndWPO

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 76 · function

```
float3 PackNormalAndWPO(WaveOutput inWave)
```

AST · строки 76–84

```
78 Объявляет — float3 packedoutput = 0;
80 Записывает в packedoutput значение floor(inWave.WPO * 100)
81 Обновляет packedoutput операцией += с ((inWave.Normal + 1.01) / 2.02)
83 Возвращает packedoutput
```

<a id="sym-353766"></a>

## UnpackWaveNormal

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 86 · function

```
float3 UnpackWaveNormal(float inPackedWave)
```

AST · строки 86–92

```
88 Объявляет — float3 outnormal = frac(inPackedWave);
89 Обновляет outnormal операцией *= с 2.02
90 Обновляет outnormal операцией -= с 1.01
91 Возвращает outnormal
```

<a id="sym-353767"></a>

## UnpackWaveWPO

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 94 · function

```
float3 UnpackWaveWPO(float inPackedWave)
```

AST · строки 94–99

```
96 Объявляет — float3 outWPO;
97 Записывает в outWPO значение floor(inPackedWave) / 100
98 Возвращает outWPO
```

<a id="sym-353768"></a>

## GetWavePositionAndDispersion

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 101 · function

```
float2 GetWavePositionAndDispersion(GerstnerWaveRenderer inWaveRenderer,FWaveParams inWaveParams)
```

AST · строки 101–111

```
103 Объявляет — float dispersion = 2 * PI / inWaveParams.Wavelength;
104 Объявляет — float2 wavevector = inWaveParams.Direction * dispersion;
105 Объявляет — float wavespeed = sqrt(dispersion * Gravity);
106 Объявляет — float wavetime = wavespeed * inWaveRenderer.Time;
108 Объявляет — float wavepos = dot(inWaveRenderer.WorldPos, wavevector) - wavetime;
110 Возвращает float2(wavepos, dispersion)
```

<a id="sym-353769"></a>

## ComputeSingleWaveVectorized

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 113 · function

```
WaveOutput ComputeSingleWaveVectorized(float inWaveSin,float inWaveCos,float inDispersion,FWaveParams inWaveParams)
```

AST · строки 113–133

```
115 Объявляет — WaveOutput OutWave;
117 Объявляет — float wKA = inWaveParams.Amplitude * inDispersion;
119 Объявляет — float q = inWaveParams.Steepness / wKA;
121 Записывает в OutWave.Normal.xy значение inWaveSin * wKA * inWaveParams.Direction
123 Ветка препроцессора — #if SOLVE_NORMAL_Z
124   Записывает в OutWave.Normal.z значение inWaveCos * wKA * q
125   Ветка препроцессора — #else
126     Записывает в OutWave.Normal.z значение 0
129 Записывает в OutWave.WPO.xy значение -q * inWaveSin * inWaveParams.Direction * inWaveParams.Amplitude
130 Записывает в OutWave.WPO.z значение inWaveCos * inWaveParams.Amplitude
132 Возвращает OutWave
```

<a id="sym-353770"></a>

## GetSingleGerstnerWave

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 135 · function

```
WaveOutput GetSingleGerstnerWave(GerstnerWaveRenderer inWaveRenderer,Texture2D inWaveParamsRT,SamplerState inWaveParamsRTSampler,int inWaveIndex,int inWaterBodyIndex)
```

AST · строки 135–170

```
137 Объявляет — WaveOutput OutWave;
139 Объявляет — FWaveParams CurrentWave;
140 Записывает в CurrentWave значение GetWaveRTData(inWaveRenderer, inWaveParamsRT, inWaveParamsRTSampler, inWaveIndex, inWaterBodyIndex)
142 Объявляет — float dispersion = 2 * PI / CurrentWave.Wavelength;
143 Объявляет — float2 wavevector = CurrentWave.Direction * dispersion;
144 Объявляет — float wavespeed = sqrt(dispersion * Gravity);
145 Объявляет — float wavetime = wavespeed * inWaveRenderer.Time;
147 Объявляет — float wavepos = dot(inWaveRenderer.WorldPos, wavevector) - wavetime;
149 Объявляет — float wavesin = sin(wavepos);
150 Объявляет — float wavecos = cos(wavepos);
152 Объявляет — float wKA = CurrentWave.Amplitude * dispersion;
154 Объявляет — float q = CurrentWave.Steepness / wKA;
156 Записывает в OutWave.Normal.xy значение wavesin * wKA * CurrentWave.Direction
158 Ветка препроцессора — #if SOLVE_NORMAL_Z
159   Записывает в OutWave.Normal.z значение wavecos * CurrentWave.Steepness * saturate((CurrentWave.Amplitude * SteepnessThreshold) / CurrentWave.Wavelength)
161   Ветка препроцессора — #else
162     Записывает в OutWave.Normal.z значение 0
165 Записывает в OutWave.WPO.xy значение -q * wavesin * CurrentWave.Direction * CurrentWave.Amplitude
166 Записывает в OutWave.WPO.z значение wavecos * CurrentWave.Amplitude
168 Возвращает OutWave
```

<a id="sym-353771"></a>

## GetAllGerstnerWaves

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 172 · function

```
WaveOutput GetAllGerstnerWaves(GerstnerWaveRenderer inWaveRenderer,Texture2D inWaveParamsRT,SamplerState inWaveParamsRTSampler,int inWaterBodyIndex)
```

AST · строки 172–189

```
175 Объявляет — WaveOutput OutWaves = (WaveOutput)0;
176 Объявляет — WaveOutput CurrentWave;
178 Объявляет — int MaxWaveRange = inWaveRenderer.MaxWaves - 1;
180 Цикл — for (int i = 0; i <= MaxWaveRange; i++)
182   Записывает в CurrentWave значение GetSingleGerstnerWave(inWaveRenderer, inWaveParamsRT, inWaveParamsRTSampler, i, inWaterBodyIndex)
183   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
187 Записывает в OutWaves.Normal значение FinalizeNormal(OutWaves.Normal)
188 Возвращает OutWaves
```

<a id="sym-353772"></a>

## GetAllGerstnerWavesVectorized

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 191 · function

```
WaveOutput GetAllGerstnerWavesVectorized(GerstnerWaveRenderer inWaveRenderer,int inWaterBodyIndex)
```

AST · строки 191–235

```
194 Объявляет — WaveOutput OutWaves = (WaveOutput)0;
195 Объявляет — WaveOutput CurrentWave;
197 Объявляет — int MaxWaveRange = (inWaveRenderer.MaxWaves / 4) - 1;
198 Цикл — for (int i = 0; i <= MaxWaveRange; i++)
200   Объявляет — FWaveParams WaveA;
201   Объявляет — FWaveParams WaveB;
202   Объявляет — FWaveParams WaveC;
203   Объявляет — FWaveParams WaveD;
205   Объявляет — float2 WaveAPosAndDispersion = GetWavePositionAndDispersion(inWaveRenderer, WaveA);
206   Объявляет — float2 WaveBPosAndDispersion = GetWavePositionAndDispersion(inWaveRenderer, WaveB);
207   Объявляет — float2 WaveCPosAndDispersion = GetWavePositionAndDispersion(inWaveRenderer, WaveC);
208   Объявляет — float2 WaveDPosAndDispersion = GetWavePositionAndDispersion(inWaveRenderer, WaveD);
210   Объявляет — float4 WaveSines = 0;
211   Объявляет — float4 WaveCosines = 0;
213   Записывает в WaveSines значение sin(float4(WaveAPosAndDispersion.x, WaveBPosAndDispersion.x, WaveCPosAndDispersion.x, WaveDPosAndDispersion.x))
214   Записывает в WaveCosines значение cos(float4(WaveAPosAndDispersion.x, WaveBPosAndDispersion.x, WaveCPosAndDispersion.x, WaveDPosAndDispersion.x))
218   Записывает в CurrentWave значение ComputeSingleWaveVectorized(WaveSines.x, WaveCosines.x, WaveAPosAndDispersion.y, WaveA)
219   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
221   Записывает в CurrentWave значение ComputeSingleWaveVectorized(WaveSines.y, WaveCosines.y, WaveBPosAndDispersion.y, WaveB)
222   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
224   Записывает в CurrentWave значение ComputeSingleWaveVectorized(WaveSines.z, WaveCosines.z, WaveCPosAndDispersion.y, WaveC)
225   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
227   Записывает в CurrentWave значение ComputeSingleWaveVectorized(WaveSines.a, WaveCosines.a, WaveDPosAndDispersion.y, WaveD)
228   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
233 Записывает в OutWaves.Normal значение FinalizeNormal(OutWaves.Normal)
234 Возвращает OutWaves
```

<a id="sym-353773"></a>

## GetRangeGerstnerWaves

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 237 · function

```
WaveOutput GetRangeGerstnerWaves(GerstnerWaveRenderer inWaveRenderer,Texture2D inWaveParamsRT,SamplerState inWaveParamsRTSampler,int inMinWaveIndex,int inMaxWaveIndex,int inWaterBodyIndex)
```

AST · строки 237–254

```
239 Объявляет — WaveOutput OutWaves;
240 Объявляет — WaveOutput CurrentWave;
242 Объявляет — int MaxWaveRange = min(inMaxWaveIndex, inWaveRenderer.MaxWaves - 1);
244 Цикл — for (int i = inMinWaveIndex; i <= MaxWaveRange; i++)
246   Записывает в CurrentWave значение GetSingleGerstnerWave(inWaveRenderer, inWaveParamsRT, inWaveParamsRTSampler, i, inWaterBodyIndex)
247   Записывает в OutWaves значение AddWaves(OutWaves, CurrentWave)
251 Записывает в OutWaves.Normal значение FinalizeNormal(OutWaves.Normal)
253 Возвращает OutWaves
```

<a id="sym-353774"></a>

## ComputeWaveDepthAttenuationFactor

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 257 · function

```
float ComputeWaveDepthAttenuationFactor(int InWaterBodyIndex,float InWaterDepth)
```

AST · строки 257–260

```
259 Возвращает 1.0f
```

<a id="sym-353775"></a>

## InitializeGerstnerWaveRenderer

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 262 · function

```
GerstnerWaveRenderer InitializeGerstnerWaveRenderer(float2 inWaveParamsRTSize,int inMaxwaves,float2 inWorldPos,float inTime)
```

AST · строки 262–272

```
264 Объявляет — GerstnerWaveRenderer OutWaveRenderer;
266 Записывает в OutWaveRenderer.WaveParamRTSize значение inWaveParamsRTSize
267 Записывает в OutWaveRenderer.MaxWaves значение inMaxwaves
268 Записывает в OutWaveRenderer.WorldPos значение inWorldPos
269 Записывает в OutWaveRenderer.Time значение inTime
271 Возвращает OutWaveRenderer
```

<a id="sym-353776"></a>

## AddWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 274 · function

```
WaveOutput AddWavesNew(WaveOutput inWaveA,WaveOutput inWaveB)
```

AST · строки 274–280

```
276 Обновляет inWaveA.Normal операцией += с inWaveB.Normal
277 Обновляет inWaveA.WPO операцией += с inWaveB.WPO
279 Возвращает inWaveA
```

<a id="sym-353777"></a>

## FinalizeNormalNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 282 · function

```
float3 FinalizeNormalNew(float3 inNormal)
```

AST · строки 282–285

```
284 Возвращает normalize(float3(inNormal.xy, 1.0f - inNormal.z))
```

<a id="sym-353778"></a>

## GetWaveDataByWaveIndexNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 287 · function

```
FWaveParams GetWaveDataByWaveIndexNew(int InWaterBodyIndex,int InWaveIndex)
```

AST · строки 287–291

```
289 Объявляет — const FWaterBodyData WaterBodyData = GetWaterBodyData(InWaterBodyIndex);
290 Возвращает GetWaveDataNew(InWaveIndex, WaterBodyData)
```

<a id="sym-353779"></a>

## PackNormalAndWPONew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 293 · function

```
float3 PackNormalAndWPONew(WaveOutput inWave)
```

AST · строки 293–301

```
295 Объявляет — float3 packedoutput = (float3)0;
297 Записывает в packedoutput значение floor(inWave.WPO * 100)
298 Обновляет packedoutput операцией += с ((inWave.Normal + 1.01) / 2.02)
300 Возвращает packedoutput
```

<a id="sym-353780"></a>

## GetSingleGerstnerWaveNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 303 · function

```
WaveOutput GetSingleGerstnerWaveNew(int InWaveIndex,FWaterBodyData InWaterBodyData,float InTime,FDFVector2 InWorldPos)
```

AST · строки 303–356

```
305 Объявляет — WaveOutput OutWave = (WaveOutput)0;
307 Объявляет — FWaveParams CurrentWave = GetWaveDataNew(InWaveIndex, InWaterBodyData);
309 Объявляет — float Dispersion = 2 * PI / CurrentWave.Wavelength;
310 Объявляет — float2 WaveVector = CurrentWave.Direction * Dispersion;
311 Объявляет — float WaveSpeed = sqrt(Dispersion * Gravity);
312 Объявляет — float WaveTime = WaveSpeed * InTime;
316 Объявляет — FLWCVector2 LWCWorldPos = DFToTileOffset_Hack(InWorldPos);
317 Объявляет — float2 WorldPos = LWCWorldPos.Offset;
319 Объявляет — float WavePos = dot(WorldPos, WaveVector) - WaveTime;
320 Объявляет — float WaveSin, WaveCos;
321 Вызывает sincos(WavePos, WaveSin, WaveCos)
324 Объявляет — const float2 TileBorderDist = (UE_LWC_RENDER_TILE_SIZE * 0.5f) - abs(WorldPos);
325 Объявляет — const float BlendZoneWidth = 400.0f;
326 Если (any(TileBorderDist < BlendZoneWidth))
328   Объявляет — const float2 BlendWorldPos = TileBorderDist;
330   Объявляет — const float2 BlendAlpha2 = saturate(TileBorderDist / BlendZoneWidth);
331   Объявляет — const float BlendAlpha = BlendAlpha2.x * BlendAlpha2.y;
333   Объявляет — const float BlendWavePos = dot(BlendWorldPos, WaveVector) - WaveTime;
334   Записывает в WaveSin значение lerp(sin(BlendWavePos), WaveSin, BlendAlpha)
335   Записывает в WaveCos значение lerp(cos(BlendWavePos), WaveCos, BlendAlpha)
338 Объявляет — float wKA = CurrentWave.Amplitude * Dispersion;
340 Объявляет — float q = CurrentWave.Steepness / wKA;
342 Записывает в OutWave.Normal.xy значение WaveSin * wKA * CurrentWave.Direction
344 Ветка препроцессора — #if SOLVE_NORMAL_Z
345   Записывает в OutWave.Normal.z значение WaveCos * CurrentWave.Steepness * saturate( (CurrentWave.Amplitude * SteepnessThreshold) / CurrentWave.Wavelength )
347   Ветка препроцессора — #else
348     Записывает в OutWave.Normal.z значение 0
351 Записывает в OutWave.WPO.xy значение -q * WaveSin * CurrentWave.Direction * CurrentWave.Amplitude
352 Записывает в OutWave.WPO.z значение WaveCos * CurrentWave.Amplitude
354 Возвращает OutWave
```

<a id="sym-353781"></a>

## GetAllGerstnerWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 358 · function

```
WaveOutput GetAllGerstnerWavesNew(int InWaterBodyIndex,float InTime,FDFVector2 InWorldPos)
```

AST · строки 358–375

```
360 Объявляет — WaveOutput OutWaves = (WaveOutput)0;
361 Объявляет — WaveOutput CurrentWave = (WaveOutput)0;
363 Объявляет — const FWaterBodyData WaterBodyData = GetWaterBodyData(InWaterBodyIndex);
364 Объявляет — const int NumWaves = WaterBodyData.NumWaves;
366 Цикл — for (int i = 0; i < NumWaves; i++)
368   Записывает в CurrentWave значение GetSingleGerstnerWaveNew(i, WaterBodyData, InTime, InWorldPos)
369   Записывает в OutWaves значение AddWavesNew(OutWaves, CurrentWave)
373 Записывает в OutWaves.Normal значение FinalizeNormalNew(OutWaves.Normal)
374 Возвращает OutWaves
```

<a id="sym-353782"></a>

## GetAllGerstnerWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 377 · function

```
WaveOutput GetAllGerstnerWavesNew(int InWaterBodyIndex,float InTime,FLWCVector2 InWorldPos)
```

AST · строки 377–377

```
377 Возвращает GetAllGerstnerWavesNew(InWaterBodyIndex, InTime, DFFromTileOffset(InWorldPos))
```

<a id="sym-353783"></a>

## GetRangeGerstnerWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 379 · function

```
WaveOutput GetRangeGerstnerWavesNew(int InMinWaveIndex,int InMaxWaveIndex,int InWaterBodyIndex,float InTime,FDFVector2 InWorldPos)
```

AST · строки 379–400

```
381 Объявляет — WaveOutput OutWaves = (WaveOutput)0;
382 Объявляет — WaveOutput CurrentWave = (WaveOutput)0;
384 Объявляет — const FWaterBodyData WaterBodyData = GetWaterBodyData(InWaterBodyIndex);
385 Объявляет — const int NumWaves = WaterBodyData.NumWaves;
387 Объявляет — const int MaxWaveRange = min(InMaxWaveIndex + 1, NumWaves);
388 Объявляет — const int MinWaveRange = max(0, InMinWaveIndex);
390 Цикл — for (int i = MinWaveRange; i < MaxWaveRange; i++)
392   Записывает в CurrentWave значение GetSingleGerstnerWaveNew(i, WaterBodyData, InTime, InWorldPos)
393   Записывает в OutWaves значение AddWavesNew(OutWaves, CurrentWave)
397 Записывает в OutWaves.Normal значение FinalizeNormalNew(OutWaves.Normal)
399 Возвращает OutWaves
```

<a id="sym-353784"></a>

## GetPerFrequencyGerstnerWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 402 · function

```
WaveOutputs GetPerFrequencyGerstnerWavesNew(int LowFrequencyMaxIndex,int MiddleFrequencyMaxIndex,int InWaterBodyIndex,float InTime,FDFVector2 InWorldPos)
```

AST · строки 402–415

```
404 Объявляет — const int NumWaves = GetWaterBodyData(InWaterBodyIndex).NumWaves;
406 Записывает в MiddleFrequencyMaxIndex значение max(LowFrequencyMaxIndex + 1, MiddleFrequencyMaxIndex)
408 Объявляет — WaveOutputs Result = (WaveOutputs)0;
409 Записывает в Result.LowFrequency значение GetRangeGerstnerWavesNew(0, LowFrequencyMaxIndex, InWaterBodyIndex, InTime, InWorldPos)
410 Записывает в Result.MiddleFrequency значение GetRangeGerstnerWavesNew(LowFrequencyMaxIndex + 1, MiddleFrequencyMaxIndex, InWaterBodyIndex, InTime, InWorldPos)
411 Записывает в Result.HighFrequency значение GetRangeGerstnerWavesNew(MiddleFrequencyMaxIndex + 1, NumWaves, InWaterBodyIndex, InTime, InWorldPos)
412 Записывает в Result.AllWaves значение AddWavesNew(Result.LowFrequency, AddWavesNew(Result.HighFrequency, Result.MiddleFrequency))
414 Возвращает Result
```

<a id="sym-353785"></a>

## GetPerFrequencyGerstnerWavesNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 417 · function

```
WaveOutputs GetPerFrequencyGerstnerWavesNew(int LowFrequencyMaxIndex,int MiddleFrequencyMaxIndex,int InWaterBodyIndex,float InTime,FLWCVector2 InWorldPos)
```

AST · строки 417–420

```
419 Возвращает GetPerFrequencyGerstnerWavesNew(LowFrequencyMaxIndex, MiddleFrequencyMaxIndex, InWaterBodyIndex, InTime, DFFromTileOffset(InWorldPos))
```

<a id="sym-353786"></a>

## ComputeWaveDepthAttenuationFactorNew

Plugins/Experimental/Water/Shaders/Private/GerstnerWaveFunctions.ush, строка 423 · function

```
float ComputeWaveDepthAttenuationFactorNew(int InWaterBodyIndex,float InWaterDepth)
```

AST · строки 423–431

```
425 Объявляет — const FWaterBodyData WaterBodyData = GetWaterBodyData(InWaterBodyIndex);
428 Объявляет — const float TotalErasureFactor = saturate((float)WaterBodyData.NumWaves);
429 Объявляет — const float StrengthCoefficient = exp(-max(InWaterDepth, 0.0f) / (WaterBodyData.TargetWaveMaskDepth / 2.0f));
430 Возвращает saturate(1.0f - StrengthCoefficient) * TotalErasureFactor
```

<a id="sym-353787"></a>

## GetWaterZoneDataOffset

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 53 · function

```
int GetWaterZoneDataOffset()
```

AST · строки 53–56

```
55 Возвращает (int)View.WaterData[0].x
```

<a id="sym-353788"></a>

## GetWaveDataOffset

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 58 · function

```
int GetWaveDataOffset()
```

AST · строки 58–61

```
60 Возвращает (int)View.WaterData[0].y
```

<a id="sym-353789"></a>

## GetWaterZoneViewDataOffset

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 63 · function

```
int GetWaterZoneViewDataOffset()
```

AST · строки 63–66

```
65 Возвращает (int)View.WaterData[0].z
```

<a id="sym-353790"></a>

## GetNumWaterViewData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 68 · function

```
int GetNumWaterViewData()
```

AST · строки 68–71

```
70 Возвращает (int)View.WaterData[0].w
```

<a id="sym-353791"></a>

## IsWaterLocalTessellationEnabled

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 73 · function

```
bool IsWaterLocalTessellationEnabled(int InWaterZoneIndex)
```

AST · строки 73–79

```
75 Объявляет — const int WaterZoneDataBufferOffset = GetWaterZoneDataOffset();
76 Объявляет — const int WaterZoneOffset = WaterZoneDataBufferOffset + (InWaterZoneIndex * PER_WATERZONE_DATA_SIZE);
78 Возвращает View.WaterData[WaterZoneOffset + 1].y > 0
```

<a id="sym-353792"></a>

## GetWaterInfoTextureViewIndex

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 81 · function

```
int GetWaterInfoTextureViewIndex(int InWaterZoneIndex)
```

AST · строки 81–86

```
83 Объявляет — int Index = IsWaterLocalTessellationEnabled(InWaterZoneIndex) ? View.WaterInfoTextureViewIndex : 0;
85 Возвращает Index
```

<a id="sym-353793"></a>

## DecodeWaterBodyData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 89 · function

```
FWaterBodyData DecodeWaterBodyData(float4 InDataToDecode0,float4 InDataToDecode1)
```

AST · строки 89–101

```
91 Объявляет — FWaterBodyData OutWaterBodyData = (FWaterBodyData)0;
92 Записывает в OutWaterBodyData.WaterZoneIndex значение InDataToDecode0.x
93 Записывает в OutWaterBodyData.WaveDataIndex значение InDataToDecode0.y
94 Записывает в OutWaterBodyData.NumWaves значение InDataToDecode0.z
95 Записывает в OutWaterBodyData.TargetWaveMaskDepth значение InDataToDecode0.w
96 Записывает в OutWaterBodyData.FixedVelocity значение float3(f16tof32(asuint(InDataToDecode1.x)), f16tof32(asuint(InDataToDecode1.x) >> 16u), InDataToDecode1.y)
97 Записывает в OutWaterBodyData.FixedZHeight значение InDataToDecode1.z
98 Записывает в OutWaterBodyData.FixedWaterDepth значение InDataToDecode1.w
100 Возвращает OutWaterBodyData
```

<a id="sym-353794"></a>

## GetWaterBodyData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 103 · function

```
FWaterBodyData GetWaterBodyData(int InWaterBodyIndex)
```

AST · строки 103–110

```
105 Объявляет — const int WaterBodyOffset = InWaterBodyIndex * PER_WATERBODY_DATA_SIZE;
106 Объявляет — const float4 Data0 = View.WaterIndirection[WaterBodyOffset];
107 Объявляет — const float4 Data1 = View.WaterIndirection[WaterBodyOffset + 1];
109 Возвращает DecodeWaterBodyData(Data0, Data1)
```

<a id="sym-353795"></a>

## DecodeWaveParams

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 113 · function

```
FWaveParams DecodeWaveParams(float4 InDataToDecode0,float4 InDataToDecode1)
```

AST · строки 113–122

```
115 Объявляет — FWaveParams OutWaveParams = (FWaveParams)0;
116 Записывает в OutWaveParams.Direction значение InDataToDecode0.xy
117 Записывает в OutWaveParams.Wavelength значение InDataToDecode0.z
118 Записывает в OutWaveParams.Amplitude значение InDataToDecode0.w
119 Записывает в OutWaveParams.Steepness значение InDataToDecode1.x
121 Возвращает OutWaveParams
```

<a id="sym-353796"></a>

## GetWaveDataNew

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 124 · function

```
FWaveParams GetWaveDataNew(int InWaveIndex,FWaterBodyData InWaterBodyData)
```

AST · строки 124–132

```
126 Объявляет — const int WaveDataOffset = GetWaveDataOffset();
127 Объявляет — const int AbsoluteWaveDataIndex = WaveDataOffset + (InWaterBodyData.WaveDataIndex + InWaveIndex) * PER_WAVE_DATA_SIZE;
128 Объявляет — const float4 Data0 = View.WaterData[AbsoluteWaveDataIndex];
129 Объявляет — const float4 Data1 = View.WaterData[AbsoluteWaveDataIndex + 1];
131 Возвращает DecodeWaveParams(Data0, Data1)
```

<a id="sym-353797"></a>

## DecodeWaterZoneData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 134 · function

```
FWaterZoneData DecodeWaterZoneData(float2 Location,float4 Data0,float4 Data1)
```

AST · строки 134–143

```
136 Объявляет — FWaterZoneData OutWaterZoneData = (FWaterZoneData)0;
137 Записывает в OutWaterZoneData.Location значение Location
138 Записывает в OutWaterZoneData.Extent значение Data0.xy
139 Записывает в OutWaterZoneData.HeightExtent значение Data0.zw
140 Записывает в OutWaterZoneData.GroundZMin значение Data1.x
142 Возвращает OutWaterZoneData
```

<a id="sym-353798"></a>

## GetWaterZoneViewData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 145 · function

```
FWaterZoneViewData GetWaterZoneViewData(int InWaterZoneIndex)
```

AST · строки 145–158

```
147 Объявляет — const int NumViews = GetNumWaterViewData();
149 Объявляет — const int ViewIndex = GetWaterInfoTextureViewIndex(InWaterZoneIndex);
151 Объявляет — const int WaterZoneViewDataBufferOffset = GetWaterZoneViewDataOffset();
152 Объявляет — const int WaterZoneViewOffset = WaterZoneViewDataBufferOffset + (InWaterZoneIndex * NumViews + ViewIndex) * PER_WATERZONEVIEW_DATA_SIZE;
154 Объявляет — FWaterZoneViewData WaterZoneViewData = (FWaterZoneViewData)0;
155 Записывает в WaterZoneViewData.Location значение View.WaterData[WaterZoneViewOffset].xy
157 Возвращает WaterZoneViewData
```

<a id="sym-353799"></a>

## GetWaterZoneData

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 160 · function

```
FWaterZoneData GetWaterZoneData(int InWaterZoneIndex)
```

AST · строки 160–173

```
162 Объявляет — const int WaterZoneDataBufferOffset = GetWaterZoneDataOffset();
163 Объявляет — const int WaterZoneOffset = WaterZoneDataBufferOffset + (InWaterZoneIndex * PER_WATERZONE_DATA_SIZE);
165 Объявляет — FWaterZoneViewData WaterZoneViewData = GetWaterZoneViewData(InWaterZoneIndex);
167 Объявляет — const float2 ZoneViewLocation = WaterZoneViewData.Location;
169 Объявляет — const float4 Data0 = View.WaterData[WaterZoneOffset];
170 Объявляет — const float4 Data1 = View.WaterData[WaterZoneOffset + 1];
172 Возвращает DecodeWaterZoneData(ZoneViewLocation, Data0, Data1)
```

<a id="sym-353800"></a>

## GetWaterZoneDataForWaterBody

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 175 · function

```
FWaterZoneData GetWaterZoneDataForWaterBody(int InWaterBodyIndex)
```

AST · строки 175–180

```
177 Объявляет — const int WaterZoneIndex = GetWaterBodyData(InWaterBodyIndex).WaterZoneIndex;
179 Возвращает GetWaterZoneData(WaterZoneIndex)
```

<a id="sym-353801"></a>

## DecodeWaterInfoGroundHeight

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 182 · function

```
float DecodeWaterInfoGroundHeight(float4 WaterInfoSample,int WaterZoneIndex)
```

AST · строки 182–190

```
184 Объявляет — const float GroundZNormalized = WaterInfoSample.w;
185 Объявляет — const FWaterZoneData WaterZoneData = GetWaterZoneData(WaterZoneIndex);
187 Объявляет — const float GroundZScale = WaterZoneData.HeightExtent.y - WaterZoneData.GroundZMin;
189 Возвращает GroundZNormalized * GroundZScale + WaterZoneData.GroundZMin
```

<a id="sym-353802"></a>

## DecodeWaterInfoZHeight

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 192 · function

```
float DecodeWaterInfoZHeight(float4 WaterInfoSample,int WaterZoneIndex)
```

AST · строки 192–207

```
194 Объявляет — const float WaterZNormalized = WaterInfoSample.z;
195 Объявляет — const FWaterZoneData WaterZoneData = GetWaterZoneData(WaterZoneIndex);
197 Объявляет — const float WaterZScale = WaterZoneData.HeightExtent.y - WaterZoneData.HeightExtent.x;
198 Объявляет — float WaterZ = WaterZNormalized * WaterZScale + WaterZoneData.HeightExtent.x;
201 Если (WaterZNormalized <= 0.0)
203   Записывает в WaterZ значение DecodeWaterInfoGroundHeight(WaterInfoSample, WaterZoneIndex) - 256.0
206 Возвращает WaterZ
```

<a id="sym-353803"></a>

## DecodeWaterInfoVelocity

Plugins/Experimental/Water/Shaders/Private/WaterDataFunctions.ush, строка 209 · function

```
float2 DecodeWaterInfoVelocity(float4 WaterInfoSample,float MaxVelocity)
```

AST · строки 209–213

```
211 Объявляет — const float2 NormalizedFlow = WaterInfoSample.xy;
212 Возвращает (NormalizedFlow - 0.5) * 2.0 * MaxVelocity
```

<a id="sym-353804"></a>

## MakeWaterInfo

Plugins/Experimental/Water/Shaders/Private/WaterInfoFinalize.usf, строка 22 · function

```
FWaterInfo MakeWaterInfo(float4 InSampleData)
```

AST · строки 22–29

```
24 Объявляет — FWaterInfo Result;
25 Записывает в Result.Velocity значение InSampleData.rg
26 Записывает в Result.NormalizedWaterZ значение InSampleData.b
27 Записывает в Result.NormalizedGroundZ значение InSampleData.a
28 Возвращает Result
```

<a id="sym-353805"></a>

## VelocityBlur

Plugins/Experimental/Water/Shaders/Private/WaterInfoFinalize.usf, строка 31 · function

```
float2 VelocityBlur(float Radius,uint2 TextureCoordinates)
```

AST · строки 31–64

```
33 Объявляет — float2 Accum = 0;
35 Объявляет — float Neighbors = 0;
37 Объявляет — int2 CurrentTextureCoordinates = int2(TextureCoordinates);
39 Цикл — for (int X = -Radius; X <= Radius; X++)
41   Цикл — for(int Y=-Radius; Y <= Radius; Y++)
43     Записывает в CurrentTextureCoordinates значение TextureCoordinates + int2(X, Y)
45     Объявляет — const FWaterInfo WaterInfo = MakeWaterInfo(WaterInfoTexture.Load(int3(CurrentTextureCoordinates, 0)));
47     Объявляет — const float WaterZ = WaterInfo.NormalizedWaterZ * (WaterZMax - WaterZMin) + WaterZMin;
48     Объявляет — const float GroundZ = WaterInfo.NormalizedGroundZ * (WaterZMax - GroundZMin) + GroundZMin;
50     Если (WaterZ > GroundZ)
52       Обновляет Accum.xy операцией += с WaterInfo.Velocity
53       Обновляет Neighbors операцией += с 1
58 Если (Neighbors > 0)
60   Обновляет Accum.xy операцией /= с Neighbors
63 Возвращает float2(Accum)
```

<a id="sym-353806"></a>

## MakeWaterColorPassResult

Plugins/Experimental/Water/Shaders/Private/WaterInfoMerge.usf, строка 26 · function

```
FWaterColorPassResult MakeWaterColorPassResult(float4 InSampleData)
```

AST · строки 26–32

```
28 Объявляет — FWaterColorPassResult Result;
29 Записывает в Result.Velocity значение InSampleData.rg
30 Записывает в Result.SceneDepth значение InSampleData.a
31 Возвращает Result
```

<a id="sym-353807"></a>

## NormalizeHeight

Plugins/Experimental/Water/Shaders/Private/WaterInfoMerge.usf, строка 34 · function

```
float NormalizeHeight(float Height,float Min,float Max)
```

AST · строки 34–44

```
36 Объявляет — float NormalizedHeight = 1.f;
39 Если (Min != Max)
41   Записывает в NormalizedHeight значение saturate((Height - Min) / (Max - Min))
43 Возвращает NormalizedHeight
```

<a id="sym-353808"></a>

## GetPrimitiveData

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 135 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 135–138

```
137 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-353809"></a>

## GetPrimitiveId

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 140 · function

```
uint GetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 140–147

```
142 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
143   Возвращает Interpolants.PrimitiveId
144   Ветка препроцессора — #else
145     Возвращает 0
```

<a id="sym-353810"></a>

## SetPrimitiveId

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 149 · function

```
void SetPrimitiveId(inout FVertexFactoryInterpolantsVSToPS Interpolants,uint PrimitiveId)
```

AST · строки 149–154

```
151 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
152   Записывает в Interpolants.PrimitiveId значение PrimitiveId
```

<a id="sym-353811"></a>

## GetUV

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 157 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 157–161

```
159 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
160 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-353812"></a>

## SetUV

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 163 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 163–174

```
165 Объявляет — FLATTEN if (UVIndex % 2)
168 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
170 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-353813"></a>

## GetMaterialPixelParameters

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 178 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 178–199

```
181 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
183 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
184   Объявляет — UNROLL for (int CoordinateIndex = 0;
185   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
185   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
187   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
191 Записывает в Result.TwoSidedSign значение 1
192 Записывает в Result.PrimitiveId значение GetPrimitiveId(Interpolants)
194 Ветка препроцессора — #if WATER_MESH_FACTORY
195   Записывает в Result.WaterWaveParamIndex значение Interpolants.WaveParamIndex
198 Возвращает Result
```

<a id="sym-353814"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 201 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0354.md#sym-353831)

<a id="sym-353815"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 202 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0354.md#sym-353825)

<a id="sym-353816"></a>

## GetMaterialVertexParameters

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 205 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 205–250

```
212 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
214 Записывает в Result.SceneData значение Intermediates.SceneData
216 Записывает в Result.WorldPosition значение WorldPosition
217 Если (bIsPreviousFrame)
219   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
221 Иначе
223   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
225 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
227 Записывает в Result.TangentToWorld значение float3x3(1,0,0,0,1,0,0,0,1)
228 Записывает в Result.PreSkinnedPosition значение Input.Position.xyz
229 Записывает в Result.PreSkinnedNormal значение float3(0,0,1)
231 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
234   Объявляет — float3 WorldPosOffset = Intermediates.MorphedTranslatedWorldPos - DFToTileOffset_Hack(ResolvedView.PreViewTranslation).Offset;
235   Объявляет — UNROLL for(int CoordinateIndex = 0;
236   Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
236   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
239   Записывает в Result.TexCoords[CoordinateIndex] значение WorldPosOffset.xy
243 Ветка препроцессора — #if WATER_MESH_FACTORY
244   Записывает в Result.WaterWaveParamIndex значение Intermediates.WaveParamIndex
247 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
249 Возвращает Result
```

<a id="sym-353817"></a>

## MorphTranslatedWorldPosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 252 · function

```
float3 MorphTranslatedWorldPosition(float3 OriginalTranslatedWorldPos,float2 InMorphOriginTWS,float LODLevel,float InLODScale,float2 QuadSize,float HeightLODFactor,out float LODFactor)
```

AST · строки 252–282

```
254 Объявляет — float3 TranslatedWorldPos = OriginalTranslatedWorldPos;
256 Объявляет — float DistanceToVert2D = distance(TranslatedWorldPos.xy, ResolvedView.TranslatedWorldCameraOrigin.xy);
258 Записывает в LODFactor значение saturate(DistanceToVert2D / (InLODScale * pow(2.0f, LODLevel)) - 1.0f)
259 Записывает в LODFactor значение saturate(HeightLODFactor + LODFactor)
261 Объявляет — float2 Grid4 = 4.0f * QuadSize;
264 Объявляет — const float2 MorphLocalPos = TranslatedWorldPos.xy - InMorphOriginTWS;
267 Объявляет — float2 Offset = frac(MorphLocalPos / Grid4) - float2(0.5, 0.5);
271 Объявляет — const float MinRadius = 0.26f;
272 Если (abs(Offset.x) < MinRadius)
274   Обновляет TranslatedWorldPos.x операцией += с Offset.x * LODFactor * Grid4.x
276 Если (abs(Offset.y) < MinRadius)
278   Обновляет TranslatedWorldPos.y операцией += с Offset.y * LODFactor * Grid4.y
281 Возвращает TranslatedWorldPos
```

<a id="sym-353818"></a>

## UnpackWaterVertexFactoryInstanceInput

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 299 · function

```
FWaterVertexFactoryInstanceInput UnpackWaterVertexFactoryInstanceInput(float4 InPosition,uint InData0,uint InData1,uint InData2)
```

AST · строки 299–350

```
301 Объявляет — const uint2 NodeCoord = uint2(InData0 & 0x7FFu, (InData0 >> 11u) & 0x7FFu);
302 Объявляет — const uint RawLODLevel = (InData0 >> 22u) & 0x1Fu;
303 Объявляет — const uint RawDensityIndex = (InData0 >> 27u) & 0x1Fu;
304 Объявляет — const uint LODLevel = RawLODLevel + RawDensityIndex;
305 Объявляет — const uint DensityIndex = min(RawDensityIndex, (uint)WaterVF.NumDensities - 1);
306 Объявляет — const float WaterHeight = f16tof32(InData1) * CaptureDepthRange;
307 Объявляет — const uint2 TileCoord = uint2((InData1 >> 16u) & 0xFFu, (InData1 >> 24u) & 0xFFu);
308 Объявляет — const float HeightLODFactor = float(InData2 & 0xFFu) / 255.0f;
309 Объявляет — const uint WaterBodyIndex = InData2 >> 8u;
310 Объявляет — const float Scale = pow(2.0f, (float)RawLODLevel) * WaterVF.LeafSize;
312 Объявляет — bool bKilledTriangle = false;
315 Объявляет — const uint NumQuadsPerLogicalTileSide = max(2u, (uint)WaterVF.NumQuadsLOD0 >> DensityIndex);
317 Если ((uint)WaterVF.NumQuadsPerTileSide > NumQuadsPerLogicalTileSide)
319   Обновляет InPosition.xy операцией *= с (float)WaterVF.NumQuadsPerTileSide / (float)NumQuadsPerLogicalTileSide
320   Если (any(InPosition.xy < -0.5f) || any(InPosition.xy > 0.5f))
323     Записывает в InPosition значение asfloat(0xFFFFFFFF).xxxx
324     Записывает в bKilledTriangle значение true
328 Объявляет — const uint NumTiles = max((uint)WaterVF.NumQuadsPerTileSide, NumQuadsPerLogicalTileSide) / (uint)WaterVF.NumQuadsPerTileSide;
329 Объявляет — const float PositionScale = 1.0f / NumTiles;
330 Объявляет — const float2 PositionBias = TileCoord * PositionScale;
331 Обновляет InPosition.xy операцией += с 0.5f
332 Записывает в InPosition.xy значение InPosition.xy * PositionScale + PositionBias
333 Обновляет InPosition.xy операцией -= с 0.5f
336 Объявляет — FWaterVertexFactoryInstanceInput Result = (FWaterVertexFactoryInstanceInput)0;
337 Записывает в Result.Position значение InPosition.xy
338 Записывает в Result.Translation значение float3((NodeCoord + 0.5f) * Scale, WaterHeight) + QuadTreePosition
339 Записывает в Result.WaterBodyIndex значение WaterBodyIndex
340 Записывает в Result.LODLevel значение (float)LODLevel
341 Записывает в Result.Scale значение Scale.xx
342 Записывает в Result.NumQuadsPerTileSide значение NumQuadsPerLogicalTileSide
343 Записывает в Result.HeightLODFactor значение HeightLODFactor
345 Записывает в Result.bShouldMorph значение !bKilledTriangle && ((bLODMorphingEnabled != 0) && (DensityIndex != (uint)WaterVF.NumDensities - 1)) ? 1 : 0
347 Записывает в Result.bCanMorphTwice значение !bKilledTriangle && (DensityIndex < (uint)WaterVF.NumDensities - 2) ? 1 : 0
349 Возвращает Result
```

<a id="sym-353819"></a>

## UnpackWaterVertexFactoryInstanceInput

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 354 · function

```
FWaterVertexFactoryInstanceInput UnpackWaterVertexFactoryInstanceInput(float4 InPosition,float4 InData0,float4 InData1)
```

AST · строки 354–370

```
356 Объявляет — const uint PackedDataChannel = asuint(InData1.x);
358 Объявляет — FWaterVertexFactoryInstanceInput Result = (FWaterVertexFactoryInstanceInput)0;
359 Записывает в Result.Position значение InPosition.xy
360 Записывает в Result.Translation значение InData0.xyz
361 Записывает в Result.WaterBodyIndex значение asuint(InData0.w)
362 Записывает в Result.LODLevel значение (float)(PackedDataChannel & 0xFF)
363 Записывает в Result.Scale значение InData1.zw
364 Записывает в Result.HeightLODFactor значение InData1.y
365 Записывает в Result.NumQuadsPerTileSide значение (uint)WaterVF.NumQuadsPerTileSide
366 Записывает в Result.bShouldMorph значение ((PackedDataChannel >> 8u) & 0x1u) != 0
367 Записывает в Result.bCanMorphTwice значение ((PackedDataChannel >> 9u) & 0x1u) != 0
369 Возвращает Result
```

<a id="sym-353820"></a>

## GetVertexFactoryIntermediates

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 374 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 374–443

```
376 Объявляет — FVertexFactoryIntermediates Intermediates;
378 Ветка препроцессора — #if WATER_MESH_DRAW_INDIRECT_INTERNAL
379   Ветка препроцессора — #if INSTANCED_STEREO
380     Объявляет — const uint InstanceIndex = GetInstanceIdFromVF(Input) / StereoPassInstanceFactor;
381     Объявляет — const uint InstanceDataIndex = InstanceDataOffsetsBuffer.Load(DrawBucketIndex) + InstanceIndex;
382     Объявляет — const uint InstanceData0 = InstanceData0Buffer.Load(InstanceDataIndex);
383     Объявляет — const uint InstanceData1 = InstanceData1Buffer.Load(InstanceDataIndex);
384     Объявляет — const uint InstanceData2 = InstanceData2Buffer.Load(InstanceDataIndex);
385     Ветка препроцессора — #else
386       Объявляет — const uint InstanceData0 = Input.InstanceData0;
387       Объявляет — const uint InstanceData1 = Input.InstanceData1;
388       Объявляет — const uint InstanceData2 = Input.InstanceData2;
391   Объявляет — const FWaterVertexFactoryInstanceInput InstanceInput = UnpackWaterVertexFactoryInstanceInput(Input.Position, InstanceData0, InstanceData1, InstanceData2);
392   Ветка препроцессора — #else
393     Объявляет — const FWaterVertexFactoryInstanceInput InstanceInput = UnpackWaterVertexFactoryInstanceInput(Input.Position, Input.InstanceData0, Input.InstanceData1);
396 Записывает в Intermediates.WaveParamIndex значение InstanceInput.WaterBodyIndex
399 Объявляет — float3 TranslatedWorldPosition = float3(InstanceInput.Position.xy * InstanceInput.Scale, 0.0f) + InstanceInput.Translation;
401 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
403 Если (InstanceInput.bShouldMorph)
407   Объявляет — const float HeightLODFactor = InstanceInput.HeightLODFactor;
409   Объявляет — const float2 QuadSize = InstanceInput.Scale.xy / InstanceInput.NumQuadsPerTileSide;
411   Объявляет — float OutLODFactor = 0.0f;
412   Объявляет — float3 TempTranslatedWorldPosition = MorphTranslatedWorldPosition(TranslatedWorldPosition, InstanceInput.Translation.xy - InstanceInput.Scale.xy*0.5f, InstanceInput.LODLevel, WaterVF.LODScale, QuadSize, HeightLODFactor, OutLODFactor);
416   Если (OutLODFactor >= 1.0f && InstanceInput.bCanMorphTwice)
418     Записывает в TempTranslatedWorldPosition значение MorphTranslatedWorldPosition(TempTranslatedWorldPosition, InstanceInput.Translation.xy - InstanceInput.Scale.xy*0.5f, InstanceInput.LODLevel + 1, WaterVF.LODScale, QuadSize * 2.0f, 0.0f, OutLODFactor)
421   Записывает в Intermediates.MorphedTranslatedWorldPos значение TempTranslatedWorldPosition
423 Иначе
425   Записывает в Intermediates.MorphedTranslatedWorldPos значение TranslatedWorldPosition
428 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT_VF
429   Ветка препроцессора — #if WATER_MESH_DRAW_INDIRECT_INTERNAL
430     Ветка препроцессора — #if INSTANCED_STEREO
431       Объявляет — float SelectedValue = UnpackRGBA8(InstanceData3Buffer.Load(InstanceDataIndex)).w;
432       Ветка препроцессора — #else
433         Объявляет — float SelectedValue = UnpackRGBA8(Input.InstanceData3).w;
435     Ветка препроцессора — #else // WATER_MESH_DRAW_INDIRECT_INTERNAL
436       Объявляет — float SelectedValue = Input.InstanceData2.w;
438   Объявляет — float IsVisible = WaterVF.bRenderSelected * SelectedValue + WaterVF.bRenderUnselected * (1-SelectedValue);
439   Обновляет Intermediates.MorphedTranslatedWorldPos операцией *= с IsVisible
442 Возвращает Intermediates
```

<a id="sym-353821"></a>

## VertexFactoryGetInstanceHitProxyId

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 449 · function

```
float4 VertexFactoryGetInstanceHitProxyId(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 449–466

```
451 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT_VF
452   Ветка препроцессора — #if WATER_MESH_DRAW_INDIRECT_INTERNAL
453     Ветка препроцессора — #if INSTANCED_STEREO
454       Объявляет — const uint InstanceIndex = GetInstanceIdFromVF(Input) / StereoPassInstanceFactor;
455       Объявляет — const uint InstanceDataIndex = InstanceDataOffsetsBuffer.Load(DrawBucketIndex) + InstanceIndex;
456       Возвращает float4(UnpackRGBA8(InstanceData3Buffer.Load(InstanceDataIndex)).bgr, 0)
457       Ветка препроцессора — #else
458         Возвращает float4(UnpackRGBA8(Input.InstanceData3).bgr, 0)
460     Ветка препроцессора — #else // WATER_MESH_DRAW_INDIRECT_INTERNAL
461       Возвращает float4(Input.InstanceData2.rgb, 0)
463   Ветка препроцессора — #else // WITH_WATER_SELECTION_SUPPORT_VF
464     Возвращает 0
```

<a id="sym-353822"></a>

## VertexFactoryGetTangentToLocal

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 476 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат half3x3 с аргументами 1,0,0,0,1,0,0,0,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает half3x3(1,0,0,0,1,0,0,0,1)
```

<a id="sym-353823"></a>

## VertexFactoryGetWorldPosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 482 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float4 с аргументами Intermediates.MorphedTranslatedWorldPos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает float4(Intermediates.MorphedTranslatedWorldPos, 1)
```

<a id="sym-353824"></a>

## TransformTranslatedWorldToLocal

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 487 · function

```
float4 TransformTranslatedWorldToLocal(float4 TranslatedWorldPosition,FDFInverseMatrix WorldToLocal)
```

AST · строки 487–492

```
489 Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(WorldToLocal, ResolvedView.PreViewTranslation);
490 Объявляет — float4 LocalPosition = mul(TranslatedWorldPosition, TranslatedWorldToLocal);
491 Возвращает LocalPosition
```

<a id="sym-353825"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 495 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 495–499

```
497 Объявляет — float4 PosPrimSpace = TransformTranslatedWorldToLocal(VertexFactoryGetWorldPosition(Input, Intermediates), Intermediates.SceneData.Primitive.WorldToLocal);
498 Возвращает PosPrimSpace.xyz
```

<a id="sym-353826"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 501 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 501–504

```
503 Возвращает InWorldPosition
```

<a id="sym-353827"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 506 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 506–509

```
508 Возвращает TranslatedWorldPosition
```

<a id="sym-353828"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 511 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 511–536

```
513 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
517 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
519 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
520   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
521   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
522   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
524   Объявляет — UNROLL for (int CoordinateIndex = 0;
525   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
525   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
527   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
531 Записывает в Interpolants.WaveParamIndex значение Intermediates.WaveParamIndex
533 Вызывает SetPrimitiveId(Interpolants, Intermediates.SceneData.PrimitiveId)
535 Возвращает Interpolants
```

<a id="sym-353829"></a>

## VertexFactoryGetWorldPosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 539 · function

```
float4 VertexFactoryGetWorldPosition(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 539–542

```
541 Возвращает Input.Position
```

<a id="sym-353830"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 545 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 545–548

```
547 Возвращает float4(Intermediates.MorphedTranslatedWorldPos + DFFastLocalSubtractDemote(ResolvedView.PrevPreViewTranslation, ResolvedView.PreViewTranslation), 1)
```

<a id="sym-353831"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 551 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат VertexFactoryGetInstanceSpacePosition с аргументами Input, Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
```

<a id="sym-353832"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 556 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 556–560

```
558 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
559 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-353833"></a>

## VertexFactoryGetPrimitiveId

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 562 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-353834"></a>

## VertexFactoryGetWorldNormal

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 567 · function

```
float3 VertexFactoryGetWorldNormal(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 567–570

```
569 Возвращает Input.Normal.xyz
```

<a id="sym-353835"></a>

## VertexFactoryGetWorldNormal

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 572 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3 с аргументами 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–576

```
575 Возвращает float3(0.0f, 0.0f, 1.0f)
```

<a id="sym-353836"></a>

## LoadVertexFactoryInputForHGS

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 579 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 579–596

```
581 Объявляет — FTriangleBaseAttributes TriangleAttributes = LoadTriangleBaseAttributes(TriangleIndex);
583 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
585 Записывает в Input.Position значение float4(TriangleAttributes.LocalPositions[VertexIndex], 1.0f)
587 Записывает в Input.InstanceData0 значение WaterRaytracingVF.InstanceData0
588 Записывает в Input.InstanceData1 значение WaterRaytracingVF.InstanceData1
589 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT_VF
590   Записывает в Input.InstanceData2 значение 0.0f
593 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
595 Возвращает Input
```

<a id="sym-353837"></a>

## LoadVertexFactoryInputForDynamicUpdate

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 600 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 600–621

```
602 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
604 Объявляет — const uint VertexId = TriangleIndex * 3 + VertexIndex;
605 Объявляет — const uint VertexOffset = VertexId * 4;
606 Записывает в Input.Position.x значение WaterRaytracingVF.VertexBuffer[VertexOffset + 0]
607 Записывает в Input.Position.y значение WaterRaytracingVF.VertexBuffer[VertexOffset + 1]
608 Записывает в Input.Position.z значение WaterRaytracingVF.VertexBuffer[VertexOffset + 2]
609 Записывает в Input.Position.w значение WaterRaytracingVF.VertexBuffer[VertexOffset + 3]
611 Записывает в Input.InstanceData0 значение WaterRaytracingVF.InstanceData0
612 Записывает в Input.InstanceData1 значение WaterRaytracingVF.InstanceData1
613 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT_VF
614   Записывает в Input.InstanceData2 значение 0.0f
617 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
618 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, PrimitiveData.InstanceSceneDataOffset + DrawInstanceId, DrawInstanceId)
620 Возвращает Input
```

<a id="sym-353838"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 623 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 623–626

```
625 Возвращает 0
```

<a id="sym-353839"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 635 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 635–642

```
637 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
638   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
639   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
640     Возвращает float2(0,0)
```

<a id="sym-353840"></a>

## VertexFactoryAssignInterpolants

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 644 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 644–647

```
646 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-353841"></a>

## VertexFactoryGetRayTracingInterpolants

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 649 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 649–654

```
651 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
652 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
653 Возвращает Interpolants
```

<a id="sym-353842"></a>

## VertexFactoryInterpolate

Plugins/Experimental/Water/Shaders/Private/WaterMeshVertexFactory.ush, строка 656 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 656–665

```
658 Объявляет — FVertexFactoryRayTracingInterpolants O = a;
660 Ветка препроцессора — #if INTERPOLATE_MEMBER
661   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords)
664 Возвращает O
```

<a id="sym-353843"></a>

## WaterQuadTreePackNode

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeCommon.ush, строка 31 · function

```
uint WaterQuadTreePackNode(FWaterQuadTreeNode Node)
```

AST · строки 31–40

```
33 Объявляет — uint Result = 0;
34 Обновляет Result операцией |= с Node.WaterBodyRenderDataIndex & 0x7FFFu
35 Обновляет Result операцией |= с (Node.TransitionWaterBodyRenderDataIndex & 0x7FFFu) << 15u
36 Обновляет Result операцией |= с uint(Node.bHasCompleteSubtree ? 1 : 0) << 30u
37 Обновляет Result операцией |= с uint(Node.bIsSubtreeSameWaterBody ? 1 : 0) << 31u
39 Возвращает Result
```

<a id="sym-353844"></a>

## WaterQuadTreePackNodeRGBA8

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeCommon.ush, строка 42 · function

```
float4 WaterQuadTreePackNodeRGBA8(FWaterQuadTreeNode Node)
```

AST · строки 42–51

```
44 Объявляет — uint PackedUI = WaterQuadTreePackNode(Node);
45 Объявляет — float4 Packed4;
46 Записывает в Packed4.x значение ((PackedUI >> 0u) & 0xFFu) / 255.0f
47 Записывает в Packed4.y значение ((PackedUI >> 8u) & 0xFFu) / 255.0f
48 Записывает в Packed4.z значение ((PackedUI >> 16u) & 0xFFu) / 255.0f
49 Записывает в Packed4.w значение ((PackedUI >> 24u) & 0xFFu) / 255.0f
50 Возвращает Packed4
```

<a id="sym-353845"></a>

## WaterQuadTreeUnpackNode

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeCommon.ush, строка 53 · function

```
FWaterQuadTreeNode WaterQuadTreeUnpackNode(uint Packed)
```

AST · строки 53–62

```
55 Объявляет — FWaterQuadTreeNode Result;
56 Записывает в Result.WaterBodyRenderDataIndex значение Packed & 0x7FFFu
57 Записывает в Result.TransitionWaterBodyRenderDataIndex значение (Packed >> 15u) & 0x7FFFu
58 Записывает в Result.bHasCompleteSubtree значение (Packed & (1u << 30u)) != 0
59 Записывает в Result.bIsSubtreeSameWaterBody значение (Packed & (1u << 31u)) != 0
61 Возвращает Result
```

<a id="sym-353846"></a>

## WaterQuadTreeUnpackNodeRGBA8

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeCommon.ush, строка 64 · function

```
FWaterQuadTreeNode WaterQuadTreeUnpackNodeRGBA8(float4 Packed)
```

AST · строки 64–72

```
66 Объявляет — uint PackedUI = 0;
67 Обновляет PackedUI операцией |= с uint(saturate(Packed.x) * 255.0f + 0.5f) << 0u
68 Обновляет PackedUI операцией |= с uint(saturate(Packed.y) * 255.0f + 0.5f) << 8u
69 Обновляет PackedUI операцией |= с uint(saturate(Packed.z) * 255.0f + 0.5f) << 16u
70 Обновляет PackedUI операцией |= с uint(saturate(Packed.w) * 255.0f + 0.5f) << 24u
71 Возвращает WaterQuadTreeUnpackNode(PackedUI)
```

<a id="sym-353847"></a>

## PackNodeCoord

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 7 · function

```
uint PackNodeCoord(uint4 InNode)
```

AST · строки 7–15

```
9 Объявляет — uint Result = 0;
10 Обновляет Result операцией |= с uint(InNode.x & 0x7FFu)
11 Обновляет Result операцией |= с uint(InNode.y & 0x7FFu) << 11u
12 Обновляет Result операцией |= с uint(InNode.z & 0x1Fu) << 22u
13 Обновляет Result операцией |= с uint(InNode.w & 0x1Fu) << 27u
14 Возвращает Result
```

<a id="sym-353848"></a>

## UnpackNodeCoord

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 17 · function

```
uint4 UnpackNodeCoord(uint InPacked)
```

AST · строки 17–25

```
19 Объявляет — uint4 Result;
20 Записывает в Result.x значение InPacked & 0x7FFu
21 Записывает в Result.y значение (InPacked >> 11u) & 0x7FFu
22 Записывает в Result.z значение (InPacked >> 22u) & 0x1Fu
23 Записывает в Result.w значение (InPacked >> 27u) & 0x1Fu
24 Возвращает Result
```

<a id="sym-353849"></a>

## GetWaterLODParams

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 33 · function

```
FWaterLODParams GetWaterLODParams(float InObserverHeight,float InWaterHeightForLOD,float InLODScale,uint InTreeDepth)
```

AST · строки 33–46

```
35 Объявляет — float DistToWater = abs(InObserverHeight - InWaterHeightForLOD) / InLODScale;
36 Записывает в DistToWater значение max(DistToWater - 2.0f, 0.0f)
37 Обновляет DistToWater операцией *= с 2.0f
39 Объявляет — const float FloatLOD = clamp(log2(DistToWater), 0.0f, InTreeDepth - 1.0f);
41 Объявляет — FWaterLODParams WaterLODParams;
42 Записывает в WaterLODParams.LowestLOD значение clamp(floor(FloatLOD), 0, InTreeDepth - 1)
43 Записывает в WaterLODParams.HeightLODFactor значение frac(FloatLOD)
45 Возвращает WaterLODParams
```

<a id="sym-353850"></a>

## GetNodeAABB2D

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 48 · function

```
float4 GetNodeAABB2D(uint3 InNodeCoord,float3 InQuadTreePosition,float InLeafSize)
```

AST · строки 48–52

```
50 Объявляет — const float Scale = (1u << InNodeCoord.z) * InLeafSize;
51 Возвращает float4(InNodeCoord.xy, InNodeCoord.xy + 1.0f) * Scale + InQuadTreePosition.xyxy
```

<a id="sym-353851"></a>

## ComputeSquaredDistanceToPoint

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 163 · function

```
float ComputeSquaredDistanceToPoint(float2 InBox2DMin,float2 InBox2DMax,float2 InPoint)
```

AST · строки 163–187

```
166 Объявляет — float DistSquared = 0.0f;
168 Если (InPoint.x < InBox2DMin.x)
170   Обновляет DistSquared операцией += с Square(InPoint.x - InBox2DMin.x)
172 Иначе
172   Если (InPoint.x > InBox2DMax.x)
174     Обновляет DistSquared операцией += с Square(InPoint.x - InBox2DMax.x)
177 Если (InPoint.y < InBox2DMin.y)
179   Обновляет DistSquared операцией += с Square(InPoint.y - InBox2DMin.y)
181 Иначе
181   Если (InPoint.y > InBox2DMax.y)
183     Обновляет DistSquared операцией += с Square(InPoint.y - InBox2DMax.y)
186 Возвращает DistSquared
```

<a id="sym-353852"></a>

## GetLODDistance

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 189 · function

```
float GetLODDistance(int InLODLevel,float InLODScale)
```

AST · строки 189–192

```
191 Возвращает pow(2.0f, (float)(InLODLevel + 1)) * InLODScale
```

<a id="sym-353853"></a>

## CanRender

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 194 · function

```
bool CanRender(FWaterQuadTreeNode Node,int InDensityLevel,int InForceCollapseDensityLevel)
```

AST · строки 194–205

```
196 Объявляет — int MaterialIndex = -1;
198 Если (Node.WaterBodyRenderDataIndex > 0)
200   Объявляет — const FWaterBodyRenderData WBRenderData = WaterBodyRenderData[Node.WaterBodyRenderDataIndex];
201   Записывает в MaterialIndex значение WBRenderData.MaterialIndex
204 Возвращает MaterialIndex >= 0 && Node.bIsSubtreeSameWaterBody && ((InDensityLevel > InForceCollapseDensityLevel) || Node.bHasCompleteSubtree)
```

<a id="sym-353854"></a>

## LoadFromBuffer

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 502 · function

```
uint LoadFromBuffer(uint InIndex)
```

AST · строки 502–512

```
504 Если (InIndex < NumBuckets)
506   Возвращает BucketCounts.Load(InIndex << 2)
508 Иначе
510   Возвращает 0
```

<a id="sym-353855"></a>

## WriteToBuffer

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 514 · function

```
void WriteToBuffer(uint InIndex,uint InWriteOffset,uint InGlobalPrefixSum)
```

AST · строки 514–520

```
516 Если (InIndex < NumBuckets)
518   Записывает в BucketPrefixSums[InIndex + InWriteOffset] значение SharedData[InIndex] + InGlobalPrefixSum
```

<a id="sym-353856"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 554 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-353857"></a>

## WaveInterlockedAdd

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 566 · prototype

```
WaveInterlockedAdd(TotalGlobalSum,LocalSum)
```

[Одноимённые определения макроса](macros.md#macro-2038)

<a id="sym-353858"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 571 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-353859"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 593 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-353860"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 608 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-353861"></a>

## WaveInterlockedAdd

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 616 · prototype

```
WaveInterlockedAdd(BlockPrefixSum,LocalSum)
```

[Одноимённые определения макроса](macros.md#macro-2038)

<a id="sym-353862"></a>

## InterlockedAdd

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 754 · prototype

```
InterlockedAdd(IndirectArgs[BucketIndex * 5+1],NumInstancesStereo,LocalInstanceDataOffsetStereo)
```

Вхождение вызова · строки 754–754

```
754 В теле другой функции вызывается InterlockedAdd(IndirectArgs[BucketIndex * 5 + 1], NumInstancesStereo, LocalInstanceDataOffsetStereo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-353863"></a>

## InitShaderPrintContext

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeDraws.usf, строка 900 · prototype

```
AddOBBTWS (,AABBMin,AABBMax,DebugColor,float4x4 (1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)) InitShaderPrintContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-353864"></a>

## UnpackWaterBodyRenderDataIndex

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeMerge.usf, строка 23 · function

```
uint UnpackWaterBodyRenderDataIndex(float Packed)
```

AST · строки 23–27

```
25 Объявляет — const uint PackedUI = saturate(Packed) * 1024.0f;
26 Возвращает PackedUI & 0x7Fu
```

<a id="sym-353865"></a>

## AddPoint

Plugins/Experimental/Water/Shaders/Private/WaterQuadTreeVertexShader.usf, строка 21 · function

```
float4 AddPoint(float4 InPos,float4 InAABB)
```

AST · строки 21–34

```
23 Если (InPos.w < 0.0f)
25   Записывает в InAABB.xy значение min(InAABB.xy, InPos.xy)
26   Записывает в InAABB.zw значение max(InAABB.zw, InPos.xy)
28 Иначе
30   Записывает в InAABB.xy значение min(InAABB.xy, InPos.xy / InPos.w)
31   Записывает в InAABB.zw значение max(InAABB.zw, InPos.xy / InPos.w)
33 Возвращает InAABB
```

<a id="sym-353866"></a>

## UAssetDefinition_WaterWaves::GetAssetDisplayName

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.cpp, строка 12 · function

```
FText UAssetDefinition_WaterWaves::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_WaterWaves", "Water Waves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_WaterWaves", "Water Waves")
```

<a id="sym-353867"></a>

## UAssetDefinition_WaterWaves::GetAssetClass

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.cpp, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_WaterWaves::GetAssetClass() const
```

Возвращает результат UWaterWavesAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UWaterWavesAsset::StaticClass()
```

<a id="sym-353868"></a>

## UAssetDefinition_WaterWaves::GetAssetCategories

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.cpp, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WaterWaves::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static TArray<FAssetCategoryPath> AssetCategories = { FAssetCategoryPath(LOCTEXT("Water", "Water"))};
25 Возвращает AssetCategories
```

<a id="sym-353869"></a>

## UAssetDefinition_WaterWaves::OpenAssets

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.cpp, строка 28 · function

```
EAssetCommandResult UAssetDefinition_WaterWaves::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 28–38

```
30 Объявляет — FWaterEditorModule* WaterEditorModule = &FModuleManager::LoadModuleChecked<FWaterEditorModule>("WaterEditor");
32 Перебор — for (UWaterWavesAsset* WavesAsset : OpenArgs.LoadObjects<UWaterWavesAsset>())
34   Вызывает WaterEditorModule->CreateWaterWaveAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, WavesAsset)
37 Возвращает EAssetCommandResult::Handled
```

<a id="sym-353870"></a>

## UAssetDefinition_WaterWaves::GetAssetDisplayName

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.h, строка 16 · prototype

```
FText UAssetDefinition_WaterWaves::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353866)

Комментарий исходника

```
Begin IAssetTypeActions Interface
```

<a id="sym-353871"></a>

## UAssetDefinition_WaterWaves::GetAssetColor

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.h, строка 17 · function

```
FLinearColor UAssetDefinition_WaterWaves::GetAssetColor() const
```

AST · строки 17–17

```
17 Возвращает FLinearColor(FColor(0, 85, 200))
```

<a id="sym-353872"></a>

## UAssetDefinition_WaterWaves::GetAssetClass

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_WaterWaves::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353867)

<a id="sym-353873"></a>

## UAssetDefinition_WaterWaves::GetAssetCategories

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WaterWaves::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353868)

<a id="sym-353874"></a>

## UAssetDefinition_WaterWaves::OpenAssets

Plugins/Experimental/Water/Source/Editor/Private/AssetDefinition_WaterWaves.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_WaterWaves::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353869)

<a id="sym-353875"></a>

## ACausticsGeneratorActor::ACausticsGeneratorActor

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 9 · function

```
ACausticsGeneratorActor::ACausticsGeneratorActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–31

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в DefaultSceneRoot значение CreateDefaultSubobject<USceneComponent>(TEXT("DefaultSceneRoot"))
13 Записывает в RootComponent значение DefaultSceneRoot
14 Записывает в DefaultSceneRoot->CreationMethod значение EComponentCreationMethod::Native
26 Записывает в PrimaryActorTick.bCanEverTick значение true
27 Записывает в PrimaryActorTick.TickGroup значение TG_DuringPhysics
28 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
29 Вызывает PrimaryActorTick.SetTickFunctionEnable(true)
30 Записывает в bIsEditorOnlyActor значение true
```

<a id="sym-353876"></a>

## ACausticsGeneratorActor::Tick

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 33 · function

```
void ACausticsGeneratorActor::Tick(float DeltaSeconds)
```

Передаёт управление this->EditorTick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
35 Вызывает this->EditorTick(DeltaSeconds)
```

<a id="sym-353877"></a>

## ACausticsGeneratorActor::EditorTick_Implementation

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 39 · function

```
void ACausticsGeneratorActor::EditorTick_Implementation(float DeltaSeconds)
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-353878"></a>

## ACausticsGeneratorActor::ShouldTickIfViewportsOnly

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 44 · function

```
bool ACausticsGeneratorActor::ShouldTickIfViewportsOnly() const
```

AST · строки 44–47

```
46 Возвращает EditorTickIsEnabled
```

<a id="sym-353879"></a>

## ACausticsGeneratorActor::SpawnWaterPreviewGrid

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 49 · function

```
void ACausticsGeneratorActor::SpawnWaterPreviewGrid(UHierarchicalInstancedStaticMeshComponent * HISMC,float GridSize,int GridTiles)
```

AST · строки 49–76

```
51 Вызывает HISMC->ClearInstances()
53 Объявляет — const float CellSizeF = GridSize / (float)GridTiles;
54 Объявляет — const float HalfCellsX = (float)GridTiles / 2.0f;
55 Объявляет — const float HalfCellsY = (float)GridTiles / 2.0f;
56 Объявляет — const FVector ActorLocation(GetActorLocation());
57 Объявляет — const FVector CellSizeVector(CellSizeF / 256.f);
58 Объявляет — const FVector HalfVector(0.5f, 0.5f, 0.0f);
60 Цикл — for (int32 yy = 0; yy < GridTiles; ++yy)
62   Объявляет — const float PolyCenterY = (float)yy - HalfCellsY;
64   Цикл — for (int32 xx = 0; xx < GridTiles; ++xx)
66     Объявляет — const float PolyCenterX = (float)xx - HalfCellsX;
68     Объявляет — FVector PolyCenterVector(PolyCenterX, PolyCenterY, 0.f);
69     Обновляет PolyCenterVector операцией *= с CellSizeF
70     Обновляет PolyCenterVector операцией += с HalfVector * CellSizeF
71     Обновляет PolyCenterVector операцией += с ActorLocation
73     Вызывает HISMC->AddInstance(FTransform(FRotator::ZeroRotator, PolyCenterVector, CellSizeVector))
```

<a id="sym-353880"></a>

## ACausticsGeneratorActor::SpawnCausticParticleGrid

Plugins/Experimental/Water/Source/Editor/Private/CausticsGeneratorActor.cpp, строка 78 · function

```
void ACausticsGeneratorActor::SpawnCausticParticleGrid(UHierarchicalInstancedStaticMeshComponent * HISMC,float GridSize,int GridTiles)
```

AST · строки 78–105

```
80 Вызывает HISMC->ClearInstances()
82 Объявляет — const float CellSizeF = GridSize / (float)GridTiles;
83 Объявляет — const float HalfCellsX = (float)GridTiles / 2.0f;
84 Объявляет — const float HalfCellsY = (float)GridTiles / 2.0f;
85 Объявляет — const FVector ActorLocation(GetActorLocation());
86 Объявляет — const FVector CellSizeVector(CellSizeF / 12700.0f);
87 Объявляет — const FVector HalfVector(0.5f, 0.5f, 0.0f);
89 Цикл — for (int32 yy = 0; yy < GridTiles; ++yy)
91   Объявляет — const float PolyCenterY = (float)yy - HalfCellsY;
93   Цикл — for (int32 xx = 0; xx < GridTiles; ++xx)
95     Объявляет — const float PolyCenterX = (float)xx - HalfCellsX;
97     Объявляет — FVector PolyCenterVector(PolyCenterX, PolyCenterY, 0.f);
98     Обновляет PolyCenterVector операцией *= с CellSizeF
99     Обновляет PolyCenterVector операцией += с HalfVector * CellSizeF
100     Обновляет PolyCenterVector операцией += с ActorLocation
102     Вызывает HISMC->AddInstance(FTransform(FRotator::ZeroRotator, PolyCenterVector, FVector(CellSizeVector.X, CellSizeVector.Y, 0.0001)), /*bWorldSpace*/true)
```

<a id="sym-353881"></a>

## UJumpFloodComponent2D::UJumpFloodComponent2D

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 11 · function

```
UJumpFloodComponent2D::UJumpFloodComponent2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer) , BlurPasses(1) , CompletedBlurPasses(0)
16 Записывает в bCanEverAffectNavigation значение false
```

<a id="sym-353882"></a>

## UJumpFloodComponent2D::ValidateJumpFloodRenderTargets

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 19 · function

```
bool UJumpFloodComponent2D::ValidateJumpFloodRenderTargets()
```

AST · строки 19–32

```
21 Если ((RTA == nullptr) || (RTB == nullptr) || (RTA->GetFormat() != RTB->GetFormat()) || (RTA->SizeX != RTB->SizeX) || (RTA->SizeY != RTB->SizeY))
27   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Target used in Jump Flood Component 2D.")
28   Возвращает false
31 Возвращает true
```

<a id="sym-353883"></a>

## UJumpFloodComponent2D::ValidateJumpFloodRequirements

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 34 · function

```
bool UJumpFloodComponent2D::ValidateJumpFloodRequirements()
```

AST · строки 34–55

```
36 Если (JumpStepMID == nullptr)
38   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Jump Step material used in Jump Flood Component 2D.")
39   Возвращает false
42 Если (UseBlur && (BlurEdgesMID == nullptr))
44   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Blur Edges material used in Jump Flood Component 2D.")
45   Возвращает false
48 Если (FindEdgesMID == nullptr)
50   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Find Edges material used in Jump Flood Component 2D.")
51   Возвращает false
54 Возвращает ValidateJumpFloodRenderTargets()
```

<a id="sym-353884"></a>

## UJumpFloodComponent2D::JumpFlood

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 57 · function

```
void UJumpFloodComponent2D::JumpFlood(UTextureRenderTarget2D * SeedRT,float SceneCaptureZ,FLinearColor Curl,bool UseDepth,float ZLocationT)
```

AST · строки 57–89

```
59 Вызывает CreateMIDs()
61 Если (!ValidateJumpFloodRequirements())
63   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid setup for Jump Flood Component 2D. Aborting JumpFlood.")
64   Завершает вызов без значения
67 Вызывает check(JumpStepMID != nullptr)
69 Вызывает FindEdges(SeedRT, SceneCaptureZ, Curl, UseDepth, ZLocationT)
72 Если (UseBlur)
74   Цикл — for(int32 BlurPassIndex = 0, NumBlurPasses = FMath::Min(BlurPasses, 9) ; BlurPassIndex < NumBlurPasses; ++BlurPassIndex)
76     Вызывает SingleBlurStep()
80 Вызывает JumpStepMID->SetVectorParameterValue(FName(TEXT("TextureSize")), FLinearColor((float)RTA->SizeX, (float)RTA->SizeY, 0.0f, 0.0f))
82 Записывает в CompletedPasses значение 0
83 Записывает в RequiredPasses значение FMath::CeilToInt(FMath::Loge((float)FMath::Max(RTA->SizeX, RTA->SizeY)) / FMath::Loge(2.0f))
85 Цикл с условием — while (CompletedPasses < RequiredPasses)
87   Вызывает SingleJumpStep()
```

<a id="sym-353885"></a>

## UJumpFloodComponent2D::CreateMIDs

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 91 · function

```
bool UJumpFloodComponent2D::CreateMIDs()
```

AST · строки 91–104

```
93 Записывает в JumpStepMID значение FWaterUtils::GetOrCreateTransientMID(JumpStepMID, TEXT("JumpStepMID"), JumpStepMaterial)
94 Записывает в BlurEdgesMID значение FWaterUtils::GetOrCreateTransientMID(BlurEdgesMID, TEXT("BlurEdgesMID"), BlurEdgesMaterial)
95 Записывает в FindEdgesMID значение FWaterUtils::GetOrCreateTransientMID(FindEdgesMID, TEXT("FindEdgesMID"), FindEdgesMaterial)
97 Если ((JumpStepMID == nullptr) || (BlurEdgesMID == nullptr) || (FindEdgesMID == nullptr))
99   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid JumpFlood materials.")
100   Возвращает false
103 Возвращает true
```

<a id="sym-353886"></a>

## UJumpFloodComponent2D::AssignRenderTargets

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 106 · function

```
void UJumpFloodComponent2D::AssignRenderTargets(UTextureRenderTarget2D * InRTA,UTextureRenderTarget2D * InRTB)
```

AST · строки 106–110

```
108 Записывает в RTA значение InRTA
109 Записывает в RTB значение InRTB
```

<a id="sym-353887"></a>

## UJumpFloodComponent2D::SingleJumpStep

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 112 · function

```
UTextureRenderTarget2D * UJumpFloodComponent2D::SingleJumpStep()
```

AST с фрагментами · строки 112–141

```
114 Если (JumpStepMID == nullptr)
116   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Jump Step material for Jump Flood Component 2D. Aborting SingleJumpStep.")
117   Возвращает nullptr
120 Если (!ValidateJumpFloodRenderTargets())
122   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Targetfor Jump Flood Component 2D. Aborting SingleJumpStep.")
123   Возвращает nullptr
126 Вызывает check(JumpStepMID)
128 Вызывает JumpStepMID->SetScalarParameterValue(FName(TEXT("Index")), float(CompletedPasses+1))
130 Объявляет — const int32 Offset = CompletedBlurPasses % 2;
132 Вызывает JumpStepMID->SetTextureParameterValue(FName(TEXT("RT")), PingPongSource(Offset))
134 Объявляет — UTextureRenderTarget2D* RenderTarget = PingPongTarget(Offset);
135 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, RenderTarget, FLinearColor::Black)
136 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, RenderTarget, JumpStepMID)
138 Операция — ++CompletedPasses
140 Возвращает PingPongSource(Offset)
```

<a id="sym-353888"></a>

## UJumpFloodComponent2D::FindEdges

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 143 · function

```
UTextureRenderTarget2D * UJumpFloodComponent2D::FindEdges(UTextureRenderTarget2D * InSeed,float InCaptureZ,FLinearColor InCurl,bool InUseDepth,float InZLocation)
```

AST · строки 143–173

```
145 Если (FindEdgesMID == nullptr)
147   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Find Edges material for Jump Flood Component 2D. Aborting FindEdges.")
148   Возвращает nullptr
151 Если (!ValidateJumpFloodRenderTargets())
153   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Targetfor Jump Flood Component 2D. Aborting FindEdges.")
154   Возвращает nullptr
157 Вызывает check(FindEdgesMID)
159 Записывает в CompletedBlurPasses значение 0
160 Записывает в CompletedPasses значение 0
162 Вызывает FindEdgesMID->SetVectorParameterValue(FName(TEXT("TextureSize")), FLinearColor((float)InSeed->SizeX, (float)InSeed->SizeY, 0.0f, 0.0f))
163 Вызывает FindEdgesMID->SetTextureParameterValue(FName(TEXT("SeedEdgesRT")), InSeed)
164 Вызывает FindEdgesMID->SetVectorParameterValue(FName(TEXT("Curl")), InCurl)
165 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("SceneCaptureZ")), InCaptureZ)
166 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("UsesDepth")), InUseDepth ? 1.0f : 0.0f)
167 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("Z")), InZLocation)
168 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, RTA, FLinearColor::Black)
169 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, RTB, FLinearColor::Black)
170 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, RTA, FindEdgesMID)
172 Возвращает PingPongSource(0)
```

<a id="sym-353889"></a>

## UJumpFloodComponent2D::FindEdges_Debug

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 175 · function

```
void UJumpFloodComponent2D::FindEdges_Debug(UTextureRenderTarget2D * InSeed,float InCaptureZ,FLinearColor InCurl,UTextureRenderTarget2D * inDest,float InZOffset)
```

AST · строки 175–202

```
177 Если (FindEdgesMID == nullptr)
179   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Find Edges material for Jump Flood Component 2D. Aborting FindEdges_Debug.")
180   Завершает вызов без значения
183 Если (!ValidateJumpFloodRenderTargets())
185   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Targetfor Jump Flood Component 2D. Aborting FindEdges_Debug.")
186   Завершает вызов без значения
189 Вызывает check(FindEdgesMID)
191 Записывает в CompletedPasses значение 0
193 Вызывает FindEdgesMID->SetVectorParameterValue(FName(TEXT("TextureSize")), FLinearColor((float)InSeed->SizeX, (float)InSeed->SizeY, 0.0f, 0.0f))
194 Вызывает FindEdgesMID->SetTextureParameterValue(FName(TEXT("SeedEdgesRT")), InSeed)
195 Вызывает FindEdgesMID->SetVectorParameterValue(FName(TEXT("Curl")), InCurl)
196 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("SceneCaptureZ")), InCaptureZ)
197 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("UsesDepth")), FMath::IsNearlyEqual(InCaptureZ, 0.0f) ? 0.0f : 1.0f)
198 Вызывает FindEdgesMID->SetScalarParameterValue(FName(TEXT("Z")), InZOffset)
200 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, inDest, FLinearColor::Black)
201 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, inDest, FindEdgesMID)
```

<a id="sym-353890"></a>

## UJumpFloodComponent2D::SingleBlurStep

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 204 · function

```
UTextureRenderTarget2D * UJumpFloodComponent2D::SingleBlurStep()
```

AST · строки 204–235

```
206 Если (BlurEdgesMID == nullptr)
208   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Blur Edges material for Jump Flood Component 2D. Aborting SingleBlurStep.")
209   Возвращает nullptr
212 Если (!ValidateJumpFloodRenderTargets())
214   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Targetfor Jump Flood Component 2D. Aborting SingleBlurStep.")
215   Возвращает nullptr
218 Вызывает check(BlurEdgesMID)
220 Объявляет — UTextureRenderTarget2D* Source = PingPongSource(0);
221 Вызывает check(Source != nullptr)
222 Объявляет — UTextureRenderTarget2D* Target = PingPongTarget(0);
223 Вызывает check(Target != nullptr)
225 Объявляет — FVector2D TextureSize((float)Source->SizeX, (float)Source->SizeY);
226 Вызывает BlurEdgesMID->SetVectorParameterValue(FName(TEXT("TextureResolution")), FLinearColor(TextureSize.X, TextureSize.Y, 0.0f, 0.0f))
227 Вызывает BlurEdgesMID->SetTextureParameterValue(FName(TEXT("SeedEdgesRT")), Source)
228 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, Target, FLinearColor::Black)
229 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, Target, BlurEdgesMID)
231 Операция — ++CompletedPasses
232 Операция — ++CompletedBlurPasses
234 Возвращает Source
```

<a id="sym-353891"></a>

## UJumpFloodComponent2D::PingPongSource

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 237 · function

```
UTextureRenderTarget2D * UJumpFloodComponent2D::PingPongSource(int32 Offset) const
```

AST · строки 237–247

```
239 Если ((Offset + CompletedPasses) % 2)
241   Возвращает RTB
243 Иначе
245   Возвращает RTA
```

<a id="sym-353892"></a>

## UJumpFloodComponent2D::PingPongTarget

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.cpp, строка 249 · function

```
UTextureRenderTarget2D * UJumpFloodComponent2D::PingPongTarget(int32 Offset) const
```

AST · строки 249–259

```
251 Если ((Offset + CompletedPasses + 1) % 2)
253   Возвращает RTB
255 Иначе
257   Возвращает RTA
```

<a id="sym-353893"></a>

## UJumpFloodComponent2D::UJumpFloodComponent2D

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 18 · prototype

```
UJumpFloodComponent2D::UJumpFloodComponent2D(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0354.md#sym-353881)

<a id="sym-353894"></a>

## UJumpFloodComponent2D::CreateMIDs

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 21 · prototype

```
bool UJumpFloodComponent2D::CreateMIDs()
```

[Разбор связанной реализации](symbols-0354.md#sym-353885)

<a id="sym-353895"></a>

## UJumpFloodComponent2D::AssignRenderTargets

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 24 · prototype

```
void UJumpFloodComponent2D::AssignRenderTargets(UTextureRenderTarget2D * InRTA,UTextureRenderTarget2D * InRTB)
```

[Разбор связанной реализации](symbols-0354.md#sym-353886)

<a id="sym-353896"></a>

## UJumpFloodComponent2D::JumpFlood

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 27 · prototype

```
void UJumpFloodComponent2D::JumpFlood(UTextureRenderTarget2D * SeedRT,float SceneCaptureZ,FLinearColor Curl,bool UseDepth,float ZxLocationT)
```

[Разбор связанной реализации](symbols-0354.md#sym-353884)

<a id="sym-353897"></a>

## UJumpFloodComponent2D::SingleJumpStep

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 30 · prototype

```
UTextureRenderTarget2D * UJumpFloodComponent2D::SingleJumpStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353887)

<a id="sym-353898"></a>

## UJumpFloodComponent2D::FindEdges

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 33 · prototype

```
UTextureRenderTarget2D * UJumpFloodComponent2D::FindEdges(UTextureRenderTarget2D * SeedRT,float CaptureZ,FLinearColor Curl,bool UseDepth,float ZxLocationT)
```

[Разбор связанной реализации](symbols-0354.md#sym-353888)

<a id="sym-353899"></a>

## UJumpFloodComponent2D::FindEdges_Debug

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 36 · prototype

```
void UJumpFloodComponent2D::FindEdges_Debug(UTextureRenderTarget2D * SeedRT,float CaptureZ,FLinearColor Curl,UTextureRenderTarget2D * DestRT,float ZOffset)
```

[Разбор связанной реализации](symbols-0354.md#sym-353889)

<a id="sym-353900"></a>

## UJumpFloodComponent2D::SingleBlurStep

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 39 · prototype

```
UTextureRenderTarget2D * UJumpFloodComponent2D::SingleBlurStep()
```

[Разбор связанной реализации](symbols-0354.md#sym-353890)

<a id="sym-353901"></a>

## UJumpFloodComponent2D::ValidateJumpFloodRenderTargets

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 83 · prototype

```
bool UJumpFloodComponent2D::ValidateJumpFloodRenderTargets()
```

[Разбор связанной реализации](symbols-0354.md#sym-353882)

<a id="sym-353902"></a>

## UJumpFloodComponent2D::ValidateJumpFloodRequirements

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 84 · prototype

```
bool UJumpFloodComponent2D::ValidateJumpFloodRequirements()
```

[Разбор связанной реализации](symbols-0354.md#sym-353883)

<a id="sym-353903"></a>

## UJumpFloodComponent2D::PingPongSource

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 85 · prototype

```
UTextureRenderTarget2D * UJumpFloodComponent2D::PingPongSource(int32 Offset) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353891)

<a id="sym-353904"></a>

## UJumpFloodComponent2D::PingPongTarget

Plugins/Experimental/Water/Source/Editor/Private/JumpFloodComponent2D.h, строка 86 · prototype

```
UTextureRenderTarget2D * UJumpFloodComponent2D::PingPongTarget(int32 Offset) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353892)

<a id="sym-353905"></a>

## FWaterExposedInContentMenuTest::GetTests

Plugins/Experimental/Water/Source/Editor/Private/Tests/Display/WaterExposedInContentMenu.cpp, строка 13 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FWaterExposedInContentMenuTest,"Editor.Plugins.Tools.Water",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FWaterExposedInContentMenuTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 13–23

```
15 Вызывает OutTestCommands.Add(TEXT("Water Body River"))
16 Вызывает OutBeautifiedNames.Add(TEXT("RiverBodyExposedInContentMenu"))
17 Вызывает OutTestCommands.Add(TEXT("Water Body Lake"))
18 Вызывает OutBeautifiedNames.Add(TEXT("LakeBodyExposedInContentMenu"))
19 Вызывает OutTestCommands.Add(TEXT("Water Body Ocean"))
20 Вызывает OutBeautifiedNames.Add(TEXT("OceanBodyExposedInContentMenu"))
21 Вызывает OutTestCommands.Add(TEXT("Water Body Island"))
22 Вызывает OutBeautifiedNames.Add(TEXT("IslandBodyExposedInContentMenu"))
```

<a id="sym-353906"></a>

## FWaterExposedInContentMenuTest::RunTest

Plugins/Experimental/Water/Source/Editor/Private/Tests/Display/WaterExposedInContentMenu.cpp, строка 25 · function

```
bool FWaterExposedInContentMenuTest::RunTest(const FString & Parameters)
```

AST · строки 25–45

```
28 Объявляет — const IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
30 Объявляет — const FName PlacementModeCategoryHandle = TEXT("AllClasses");
31 Объявляет — FString WaterBodyName = Parameters;
33 Объявляет — TArray<TSharedPtr<FPlaceableItem>> OutItems;
35 Вызывает PlacementModeModule.Get().RegenerateItemsForCategory(PlacementModeCategoryHandle)
37 Вызывает PlacementModeModule.GetItemsForCategory(PlacementModeCategoryHandle, OutItems)
38 Объявляет — bool WaterBodyFound = OutItems.ContainsByPredicate([&WaterBodyName](const TSharedPtr<FPlaceableItem>& Item) { return Item->DisplayName.ToString().Contains(WaterBodyName); });
42 Вызывает TestTrue("Water Body " + WaterBodyName + " is not found in Create Menu", WaterBodyFound)
44 Возвращает true
```

<a id="sym-353907"></a>

## FWaterExposedInContentMenuTest::RunTest::__anon819ad35f0102

Plugins/Experimental/Water/Source/Editor/Private/Tests/Display/WaterExposedInContentMenu.cpp, строка 38 · function

```
FWaterExposedInContentMenuTest::RunTest::__anon819ad35f0102(const TSharedPtr<FPlaceableItem>& Item)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [&WaterBodyName]
39 Возвращает Item->DisplayName.ToString().Contains(WaterBodyName)
```

<a id="sym-353908"></a>

## FWaterInLandscapeEditLayerTest::RunTest

Plugins/Experimental/Water/Source/Editor/Private/Tests/WaterInLandscapeEditLayerTest.cpp, строка 27 · function

```
bool FWaterInLandscapeEditLayerTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 27–102

```
30 Операция — ON_SCOPE_EXIT { GEditor->SelectNone(true, true, false)
33 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-353909"></a>

## FWaterInLandscapeEditLayerTest::RunTest::__anon330635400102

Plugins/Experimental/Water/Source/Editor/Private/Tests/WaterInLandscapeEditLayerTest.cpp, строка 40 · function

```
FWaterInLandscapeEditLayerTest::RunTest::__anon330635400102(const FTemplateMapInfo& TemplateMapInfo)
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — [&]
41 Возвращает TemplateMapInfo.DisplayName.EqualTo(TargetDisplayName)
```

<a id="sym-353910"></a>

## FWaterInLandscapeEditLayerTest::RunTest::__anon330635400202

Plugins/Experimental/Water/Source/Editor/Private/Tests/WaterInLandscapeEditLayerTest.cpp, строка 66 · function

```
AActor * FWaterInLandscapeEditLayerTest::RunTest::__anon330635400202(const UClass* ActorClass)
```

Лямбда AST · строки 66–72

```
65 Захват лямбды — [&]
67 Если (auto* ActorFactory = GEditor->FindActorFactoryForActorClass(ActorClass))
69   Возвращает ActorFactory->CreateActor(nullptr, World->GetCurrentLevel(), FTransform({ 0.f, 0.f, 0.f }, { 0.f, 0.f, 0.f }))
71 Возвращает nullptr
```

<a id="sym-353911"></a>

## FWaterInLandscapeEditLayerTest::GetTests

Plugins/Experimental/Water/Source/Editor/Private/Tests/WaterInLandscapeEditLayerTest.cpp, строка 104 · function

```
void FWaterInLandscapeEditLayerTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 104–134

```
106 Объявляет — const TArray<FString> WaterLandscapeNamesGetter { TEXT("VerifyLandscapeRiverWaterLayer"), TEXT("VerifyLandscapeLakeWaterLayer"), TEXT("VerifyLandscapeOceanWaterLayer"), TEXT("VerifyLandscapeIslandWaterLayer") };
114 Объявляет — const TArray<FString> WaterLandscapeCommandsGetter { TEXT("Water Body River"), TEXT("Water Body Lake"), TEXT("Water Body Ocean"), TEXT("Water Body Island") };
122 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
124 Перебор — for (const FString& Test : WaterLandscapeNamesGetter)
126   Вызывает OutBeautifiedNames.Add(Test)
127   Вызывает Framework.RegisterComplexAutomationTestTags(this, Test, TEXT("[GraphicsTools][Terrain][Water][DailyEssential]"))
130 Перебор — for (const FString& TestCmd : WaterLandscapeCommandsGetter)
132   Вызывает OutTestCommands.Add(TestCmd)
```

<a id="sym-353912"></a>

## UWaterBodyActorFactory::UWaterBodyActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 22 · function

```
UWaterBodyActorFactory::UWaterBodyActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–26

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-353913"></a>

## UWaterBodyActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 28 · function

```
void UWaterBodyActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 28–66

```
30 Вызывает Super::PostSpawnActor(Asset, NewActor)
32 Объявляет — UWaterBodyComponent* WaterBodyComponent = CastChecked<AWaterBody>(NewActor)->GetWaterBodyComponent();
33 Вызывает check(WaterBodyComponent)
35 Если (const FWaterBrushActorDefaults* WaterBrushActorDefaults = GetWaterBrushActorDefaults())
37   Записывает в WaterBodyComponent->CurveSettings значение WaterBrushActorDefaults->CurveSettings
38   Записывает в WaterBodyComponent->WaterHeightmapSettings значение WaterBrushActorDefaults->HeightmapSettings
39   Записывает в WaterBodyComponent->LayerWeightmapSettings значение WaterBrushActorDefaults->LayerWeightmapSettings
42 Если (const FWaterBodyDefaults* WaterBodyDefaults = GetWaterBodyDefaults())
44   Вызывает WaterBodyComponent->SetWaterMaterial(WaterBodyDefaults->GetWaterMaterial())
45   Вызывает WaterBodyComponent->SetWaterStaticMeshMaterial(WaterBodyDefaults->GetWaterStaticMeshMaterial())
46   Вызывает WaterBodyComponent->SetHLODMaterial(WaterBodyDefaults->GetWaterHLODMaterial())
47   Вызывает WaterBodyComponent->SetUnderwaterPostProcessMaterial(WaterBodyDefaults->GetUnderwaterPostProcessMaterial())
49   Вызывает WaterBodyComponent->SetWaterInfoMaterial(GetDefault<UWaterRuntimeSettings>()->GetDefaultWaterInfoMaterial())
51   Объявляет — UWaterSplineComponent* WaterSpline = WaterBodyComponent->GetWaterSpline();
52   Если (ShouldOverrideWaterSplineDefaults(WaterSpline))
54     Записывает в WaterSpline->WaterSplineDefaults значение WaterBodyDefaults->SplineDefaults
59 Если (const AWaterZone* WaterZone = WaterBodyComponent->GetWaterZone())
61   Если (WaterZone->IsLocalOnlyTessellationEnabled())
63     Вызывает WaterBodyComponent->SetWaterBodyStaticMeshEnabled(true)
```

<a id="sym-353914"></a>

## UWaterBodyActorFactory::ShouldOverrideWaterSplineDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 69 · function

```
bool UWaterBodyActorFactory::ShouldOverrideWaterSplineDefaults(const UWaterSplineComponent * WaterSpline) const
```

AST · строки 69–74

```
71 Вызывает check(WaterSpline)
72 Объявляет — AWaterBody* OwningBody = WaterSpline->GetTypedOuter<AWaterBody>();
73 Возвращает OwningBody && OwningBody->GetClass()->ClassGeneratedBy == nullptr
```

<a id="sym-353915"></a>

## UWaterBodyRiverActorFactory::UWaterBodyRiverActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 79 · function

```
UWaterBodyRiverActorFactory::UWaterBodyRiverActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–84

```
80 Инициализирует — : Super(ObjectInitializer)
82 Записывает в DisplayName значение LOCTEXT("WaterBodyRiverActorDisplayName", "Water Body River")
83 Записывает в NewActorClass значение AWaterBodyRiver::StaticClass()
```

<a id="sym-353916"></a>

## UWaterBodyRiverActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 86 · function

```
const FWaterBodyDefaults * UWaterBodyRiverActorFactory::GetWaterBodyDefaults() const
```

AST · строки 86–89

```
88 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyRiverDefaults
```

<a id="sym-353917"></a>

## UWaterBodyRiverActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 91 · function

```
const FWaterBrushActorDefaults * UWaterBodyRiverActorFactory::GetWaterBrushActorDefaults() const
```

AST · строки 91–94

```
93 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyRiverDefaults.BrushDefaults
```

<a id="sym-353918"></a>

## UWaterBodyRiverActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 96 · function

```
void UWaterBodyRiverActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 96–107

```
98 Вызывает Super::PostSpawnActor(Asset, NewActor)
100 Объявляет — AWaterBodyRiver* WaterBodyActor = CastChecked<AWaterBodyRiver>(NewActor);
101 Объявляет — UWaterBodyRiverComponent* WaterBodyRiverComponent = CastChecked<UWaterBodyRiverComponent>(WaterBodyActor->GetWaterBodyComponent());
102 Вызывает WaterBodyRiverComponent->SetLakeTransitionMaterial(GetDefault<UWaterEditorSettings>()->WaterBodyRiverDefaults.GetRiverToLakeTransitionMaterial())
103 Вызывает WaterBodyRiverComponent->SetOceanTransitionMaterial(GetDefault<UWaterEditorSettings>()->WaterBodyRiverDefaults.GetRiverToOceanTransitionMaterial())
105 Объявляет — UWaterSplineComponent* WaterSpline = WaterBodyRiverComponent->GetWaterSpline();
106 Вызывает WaterSpline->ResetSpline({ FVector(0, 0, 0), FVector(5000, 0, 0), FVector(10000, 5000, 0) })
```

<a id="sym-353919"></a>

## UWaterBodyOceanActorFactory::UWaterBodyOceanActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 112 · function

```
UWaterBodyOceanActorFactory::UWaterBodyOceanActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 112–117

```
113 Инициализирует — : Super(ObjectInitializer)
115 Записывает в DisplayName значение LOCTEXT("WaterBodyOceanActorDisplayName", "Water Body Ocean")
116 Записывает в NewActorClass значение AWaterBodyOcean::StaticClass()
```

<a id="sym-353920"></a>

## UWaterBodyOceanActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 119 · function

```
const FWaterBodyDefaults * UWaterBodyOceanActorFactory::GetWaterBodyDefaults() const
```

AST · строки 119–122

```
121 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyOceanDefaults
```

<a id="sym-353921"></a>

## UWaterBodyOceanActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 124 · function

```
const FWaterBrushActorDefaults * UWaterBodyOceanActorFactory::GetWaterBrushActorDefaults() const
```

AST · строки 124–127

```
126 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyOceanDefaults.BrushDefaults
```

<a id="sym-353922"></a>

## UWaterBodyOceanActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 129 · function

```
void UWaterBodyOceanActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 129–155

```
131 Вызывает Super::PostSpawnActor(Asset, NewActor)
133 Объявляет — AWaterBodyOcean* WaterBodyOcean = CastChecked<AWaterBodyOcean>(NewActor);
134 Объявляет — UWaterBodyComponent* WaterBodyComponent = WaterBodyOcean->GetWaterBodyComponent();
135 Вызывает check(WaterBodyComponent != nullptr)
137 Если (const UWaterWavesBase* DefaultWaterWaves = GetDefault<UWaterEditorSettings>()->WaterBodyOceanDefaults.WaterWaves)
139   Объявляет — UWaterWavesBase* WaterWaves = DuplicateObject(DefaultWaterWaves, NewActor, MakeUniqueObjectName(NewActor, DefaultWaterWaves->GetClass(), TEXT("OceanWaterWaves")));
140   Вызывает WaterBodyOcean->SetWaterWaves(WaterWaves)
143 Объявляет — UWaterSplineComponent* WaterSpline = WaterBodyComponent->GetWaterSpline();
144 Вызывает WaterSpline->ResetSpline({ FVector(10000, -10000, 0), FVector(10000, 10000, 0), FVector(-10000, 10000, 0), FVector(-10000, -10000, 0) })
146 Если (const AWaterZone* OwningWaterZone = WaterBodyComponent->GetWaterZone())
148   Если (UWaterBodyOceanComponent* OceanComponent = Cast<UWaterBodyOceanComponent>(WaterBodyComponent))
150     Объявляет — const double ExistingCollisionHeight = OceanComponent->GetCollisionExtents().Z;
151     Вызывает OceanComponent->SetCollisionExtents(FVector(OwningWaterZone->GetZoneExtent() / 2.0, ExistingCollisionHeight))
152     Вызывает OceanComponent->FillWaterZoneWithOcean()
```

<a id="sym-353923"></a>

## UWaterBodyLakeActorFactory::UWaterBodyLakeActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 160 · function

```
UWaterBodyLakeActorFactory::UWaterBodyLakeActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 160–165

```
161 Инициализирует — : Super(ObjectInitializer)
163 Записывает в DisplayName значение LOCTEXT("WaterBodyLakeActorDisplayName", "Water Body Lake")
164 Записывает в NewActorClass значение AWaterBodyLake::StaticClass()
```

<a id="sym-353924"></a>

## UWaterBodyLakeActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 167 · function

```
const FWaterBodyDefaults * UWaterBodyLakeActorFactory::GetWaterBodyDefaults() const
```

AST · строки 167–170

```
169 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyLakeDefaults
```

<a id="sym-353925"></a>

## UWaterBodyLakeActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 172 · function

```
const FWaterBrushActorDefaults * UWaterBodyLakeActorFactory::GetWaterBrushActorDefaults() const
```

AST · строки 172–175

```
174 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyLakeDefaults.BrushDefaults
```

<a id="sym-353926"></a>

## UWaterBodyLakeActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 177 · function

```
void UWaterBodyLakeActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 177–193

```
179 Вызывает Super::PostSpawnActor(Asset, NewActor)
181 Объявляет — AWaterBodyLake* WaterBodyLake = CastChecked<AWaterBodyLake>(NewActor);
182 Объявляет — UWaterBodyComponent* WaterBodyComponent = WaterBodyLake->GetWaterBodyComponent();
183 Вызывает check(WaterBodyComponent != nullptr)
185 Если (const UWaterWavesBase* DefaultWaterWaves = GetDefault<UWaterEditorSettings>()->WaterBodyLakeDefaults.WaterWaves)
187   Объявляет — UWaterWavesBase* WaterWaves = DuplicateObject(DefaultWaterWaves, NewActor, MakeUniqueObjectName(NewActor, DefaultWaterWaves->GetClass(), TEXT("LakeWaterWaves")));
188   Вызывает WaterBodyLake->SetWaterWaves(WaterWaves)
191 Объявляет — UWaterSplineComponent* WaterSpline = WaterBodyLake->GetWaterSpline();
192 Вызывает WaterSpline->ResetSpline({ FVector(0, 0, 0), FVector(7000, -3000, 0), FVector(6500, 6500, 0) })
```

<a id="sym-353927"></a>

## UWaterBodyCustomActorFactory::UWaterBodyCustomActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 198 · function

```
UWaterBodyCustomActorFactory::UWaterBodyCustomActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 198–203

```
199 Инициализирует — : Super(ObjectInitializer)
201 Записывает в DisplayName значение LOCTEXT("WaterBodyCustomActorDisplayName", "Water Body Custom")
202 Записывает в NewActorClass значение AWaterBodyCustom::StaticClass()
```

<a id="sym-353928"></a>

## UWaterBodyCustomActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 205 · function

```
const FWaterBodyDefaults * UWaterBodyCustomActorFactory::GetWaterBodyDefaults() const
```

AST · строки 205–208

```
207 Возвращает &GetDefault<UWaterEditorSettings>()->WaterBodyCustomDefaults
```

<a id="sym-353929"></a>

## UWaterBodyCustomActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.cpp, строка 210 · function

```
void UWaterBodyCustomActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 210–219

```
212 Вызывает Super::PostSpawnActor(Asset, NewActor)
214 Объявляет — AWaterBodyCustom* WaterBodyCustom = CastChecked<AWaterBodyCustom>(NewActor);
215 Вызывает WaterBodyCustom->GetWaterBodyComponent()->SetWaterMeshOverride(GetDefault<UWaterEditorSettings>()->WaterBodyCustomDefaults.GetWaterMesh())
217 Объявляет — UWaterSplineComponent* WaterSpline = WaterBodyCustom->GetWaterSpline();
218 Вызывает WaterSpline->ResetSpline({ FVector(0, 0, 0) })
```

<a id="sym-353930"></a>

## UWaterBodyActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 15 · prototype

```
void UWaterBodyActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353913)

<a id="sym-353931"></a>

## UWaterBodyActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 18 · function

```
const FWaterBodyDefaults * UWaterBodyActorFactory::GetWaterBodyDefaults() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–18

```
18 Возвращает nullptr
```

<a id="sym-353932"></a>

## UWaterBodyActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 19 · function

```
const FWaterBrushActorDefaults * UWaterBodyActorFactory::GetWaterBrushActorDefaults() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-353933"></a>

## UWaterBodyActorFactory::ShouldOverrideWaterSplineDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 20 · prototype

```
bool UWaterBodyActorFactory::ShouldOverrideWaterSplineDefaults(const class UWaterSplineComponent * WaterSpline) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353914)

<a id="sym-353934"></a>

## UWaterBodyRiverActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 28 · prototype

```
const FWaterBodyDefaults * UWaterBodyRiverActorFactory::GetWaterBodyDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353916)

<a id="sym-353935"></a>

## UWaterBodyRiverActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 29 · prototype

```
const FWaterBrushActorDefaults * UWaterBodyRiverActorFactory::GetWaterBrushActorDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353917)

<a id="sym-353936"></a>

## UWaterBodyRiverActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 30 · prototype

```
void UWaterBodyRiverActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353918)

<a id="sym-353937"></a>

## UWaterBodyOceanActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 38 · prototype

```
const FWaterBodyDefaults * UWaterBodyOceanActorFactory::GetWaterBodyDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353920)

<a id="sym-353938"></a>

## UWaterBodyOceanActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 39 · prototype

```
const FWaterBrushActorDefaults * UWaterBodyOceanActorFactory::GetWaterBrushActorDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353921)

<a id="sym-353939"></a>

## UWaterBodyOceanActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 40 · prototype

```
void UWaterBodyOceanActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353922)

<a id="sym-353940"></a>

## UWaterBodyLakeActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 48 · prototype

```
const FWaterBodyDefaults * UWaterBodyLakeActorFactory::GetWaterBodyDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353924)

<a id="sym-353941"></a>

## UWaterBodyLakeActorFactory::GetWaterBrushActorDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 49 · prototype

```
const FWaterBrushActorDefaults * UWaterBodyLakeActorFactory::GetWaterBrushActorDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353925)

<a id="sym-353942"></a>

## UWaterBodyLakeActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 50 · prototype

```
void UWaterBodyLakeActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353926)

<a id="sym-353943"></a>

## UWaterBodyCustomActorFactory::GetWaterBodyDefaults

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 58 · prototype

```
const FWaterBodyDefaults * UWaterBodyCustomActorFactory::GetWaterBodyDefaults() const
```

[Разбор связанной реализации](symbols-0354.md#sym-353928)

<a id="sym-353944"></a>

## UWaterBodyCustomActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyActorFactory.h, строка 59 · prototype

```
void UWaterBodyCustomActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353929)

<a id="sym-353945"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::UWaterBodyBrushCacheContainerThumbnailRenderer

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.cpp, строка 9 · function

```
UWaterBodyBrushCacheContainerThumbnailRenderer::UWaterBodyBrushCacheContainerThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-353946"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::CanVisualizeAsset

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.cpp, строка 14 · function

```
bool UWaterBodyBrushCacheContainerThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 14–17

```
16 Возвращает Super::CanVisualizeAsset(GetRenderTarget(Object))
```

<a id="sym-353947"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::GetThumbnailSize

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.cpp, строка 19 · function

```
void UWaterBodyBrushCacheContainerThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 19–22

```
21 Вызывает Super::GetThumbnailSize(GetRenderTarget(Object), Zoom, OutWidth, OutHeight)
```

<a id="sym-353948"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::Draw

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.cpp, строка 24 · function

```
void UWaterBodyBrushCacheContainerThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 24–27

```
26 Вызывает Super::Draw(GetRenderTarget(Object), X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-353949"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::GetRenderTarget

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.cpp, строка 29 · function

```
UTextureRenderTarget2D * UWaterBodyBrushCacheContainerThumbnailRenderer::GetRenderTarget(UObject * Object) const
```

AST · строки 29–33

```
31 Объявляет — UWaterBodyBrushCacheContainer* WaterBodyBrushCacheContainer = Cast<UWaterBodyBrushCacheContainer>(Object);
32 Возвращает WaterBodyBrushCacheContainer ? WaterBodyBrushCacheContainer->Cache.CacheRenderTarget : nullptr
```

<a id="sym-353950"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::CanVisualizeAsset

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.h, строка 14 · prototype

```
bool UWaterBodyBrushCacheContainerThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0354.md#sym-353946)

Комментарий исходника

```
~ Begin UThumbnailRenderer Interface.
```

<a id="sym-353951"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::GetThumbnailSize

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.h, строка 15 · prototype

```
void UWaterBodyBrushCacheContainerThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353947)

<a id="sym-353952"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::Draw

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.h, строка 16 · prototype

```
void UWaterBodyBrushCacheContainerThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0354.md#sym-353948)

<a id="sym-353953"></a>

## UWaterBodyBrushCacheContainerThumbnailRenderer::GetRenderTarget

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyBrushCacheContainerThumbnailRenderer.h, строка 20 · prototype

```
class:UTextureRenderTarget2D * UWaterBodyBrushCacheContainerThumbnailRenderer::GetRenderTarget(UObject * Object) const
```

[Разбор связанной реализации](symbols-0354.md#sym-353949)

<a id="sym-353954"></a>

## UWaterBodyIslandActorFactory::UWaterBodyIslandActorFactory

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyIslandActorFactory.cpp, строка 11 · function

```
UWaterBodyIslandActorFactory::UWaterBodyIslandActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DisplayName значение LOCTEXT("WaterBodyIslandActorDisplayName", "Water Body Island")
15 Записывает в NewActorClass значение AWaterBodyIsland::StaticClass()
16 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-353955"></a>

## UWaterBodyIslandActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyIslandActorFactory.cpp, строка 19 · function

```
void UWaterBodyIslandActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 19–28

```
21 Вызывает Super::PostSpawnActor(Asset, NewActor)
23 Объявляет — AWaterBodyIsland* WaterBodyIsland = CastChecked<AWaterBodyIsland>(NewActor);
25 Записывает в WaterBodyIsland->WaterCurveSettings значение GetDefault<UWaterEditorSettings>()->WaterBodyIslandDefaults.BrushDefaults.CurveSettings
26 Записывает в WaterBodyIsland->WaterHeightmapSettings значение GetDefault<UWaterEditorSettings>()->WaterBodyIslandDefaults.BrushDefaults.HeightmapSettings
27 Записывает в WaterBodyIsland->WaterWeightmapSettings значение GetDefault<UWaterEditorSettings>()->WaterBodyIslandDefaults.BrushDefaults.LayerWeightmapSettings
```

<a id="sym-353956"></a>

## UWaterBodyIslandActorFactory::PostSpawnActor

Plugins/Experimental/Water/Source/Editor/Private/WaterBodyIslandActorFactory.h, строка 12 · prototype

```
void UWaterBodyIslandActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0354.md#sym-353955)

<a id="sym-353957"></a>

## UWaterBodyBrushCacheContainer::UWaterBodyBrushCacheContainer

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushCacheContainer.cpp, строка 7 · function

```
UWaterBodyBrushCacheContainer::UWaterBodyBrushCacheContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
7 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-353958"></a>

## FWaterBodyBrushCache::GENERATED_USTRUCT_BODY

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushCacheContainer.h, строка 14 · prototype

```
FWaterBodyBrushCache::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-353959"></a>

## UWaterBodyBrushCacheContainer::UWaterBodyBrushCacheContainer

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushCacheContainer.h, строка 30 · prototype

```
UWaterBodyBrushCacheContainer::UWaterBodyBrushCacheContainer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0354.md#sym-353957)

<a id="sym-353960"></a>

## AWaterBrushManager::AWaterBrushManager

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 36 · function

```
AWaterBrushManager::AWaterBrushManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–68

```
37 Инициализирует — : Super() , WorldSize(FVector::ZeroVector) , LandscapeRTRes(0, 0) , LandscapeTransform(FTransform::Identity)
42 Записывает в JumpFloodComponent2D значение CreateDefaultSubobject<UJumpFloodComponent2D>(TEXT("JumpFloodComponent2D"))
44 Записывает в SceneCaptureComponent2D значение CreateDefaultSubobject<USceneCaptureComponent2D>(TEXT("SceneCaptureComponent2D"))
45 Записывает в SceneCaptureComponent2D->CreationMethod значение EComponentCreationMethod::Native
46 Вызывает SceneCaptureComponent2D->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
47 Записывает в SceneCaptureComponent2D->ProjectionType значение ECameraProjectionMode::Type::Orthographic
48 Записывает в SceneCaptureComponent2D->PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
49 Записывает в SceneCaptureComponent2D->CaptureSource значение ESceneCaptureSource::SCS_SceneDepth
50 Записывает в SceneCaptureComponent2D->bCaptureEveryFrame значение false
51 Записывает в SceneCaptureComponent2D->bCaptureOnMovement значение false
52 Записывает в SceneCaptureComponent2D->bExcludeFromSceneTextureExtents значение true
53 Вызывает SceneCaptureComponent2D->SetRelativeRotation(FRotator(-90.0f, 0.0f, -90.0f))
54 Вызывает SceneCaptureComponent2D->SetRelativeScale3D(FVector(0.01f, 0.01f, 0.01f))
56 Объявляет — TArray<FEngineShowFlagsSetting> ShowFlagSettings;
58 Вызывает ShowFlagSettings.Add(FEngineShowFlagsSetting { TEXT("NaniteMeshes"), false } )
60 Вызывает ShowFlagSettings.Add(FEngineShowFlagsSetting { TEXT("Atmosphere"), false } )
61 Вызывает ShowFlagSettings.Add(FEngineShowFlagsSetting { TEXT("Bloom"), false } )
62 Вызывает ShowFlagSettings.Add(FEngineShowFlagsSetting { TEXT("Lighting"), false } )
63 Вызывает ShowFlagSettings.Add(FEngineShowFlagsSetting { TEXT("Fog"), false } )
64 Вызывает SceneCaptureComponent2D->SetShowFlagSettings(ShowFlagSettings)
66 Записывает в PrimaryActorTick.TickGroup значение ETickingGroup::TG_PrePhysics
67 Записывает в bIsEditorOnlyActor значение false
```

<a id="sym-353961"></a>

## AWaterBrushManager::Serialize

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 70 · function

```
void AWaterBrushManager::Serialize(FArchive & Ar)
```

AST · строки 70–76

```
72 Вызывает Super::Serialize(Ar)
74 Вызывает Ar.UsingCustomVersion(FWaterCustomVersion::GUID)
75 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-353962"></a>

## AWaterBrushManager::PostLoad

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 78 · function

```
void AWaterBrushManager::PostLoad()
```

AST · строки 78–161

```
80 Вызывает Super::PostLoad()
82 Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MoveBrushMaterialsToWaterBrushManager)
85   Если (GetClass()->ClassGeneratedBy == nullptr)
87     Вызывает SetupDefaultMaterials()
91 Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MoveJumpFloodMaterialsToWaterBrushManager)
93   Если (JumpFloodComponent2D != nullptr)
95     Если (JumpFloodComponent2D->BlurEdgesMaterial != nullptr)
97       Записывает в BlurEdgesMaterial значение JumpFloodComponent2D->BlurEdgesMaterial
99     Если (JumpFloodComponent2D->FindEdgesMaterial != nullptr)
101       Записывает в FindEdgesMaterial значение JumpFloodComponent2D->FindEdgesMaterial
103     Если (JumpFloodComponent2D->JumpStepMaterial != nullptr)
105       Записывает в JumpStepMaterial значение JumpFloodComponent2D->JumpStepMaterial
110 Ветка препроцессора — #if WITH_EDITOR
111   Если (GetLinkerCustomVersion(FWaterCustomVersion::GUID) < FWaterCustomVersion::MoveWaterMPCParamsToWaterMesh)
114     Записывает в OnWorldPostInitHandle значение FWorldDelegates::OnPostWorldInitialization.AddLambda([this](UWorld* World, const UWorld::InitializationValues IVS) { if (World == GetWorld()) { TActorIterator<AWaterZone> It(World); if (AWaterZone* WaterZoneActor = It ? *It : nullptr) { FVector RTWorldLocation, RTWorldSizeVector; if (DeprecateWaterLandscapeInfo(RTWorldLocation, RTWorldSizeVector)) { SetMPCParams(); } } } })
131     Записывает в OnLevelAddedToWorldHandle значение FWorldDelegates::LevelAddedToWorld.AddLambda([this](ULevel* Level, UWorld* World) { if ((World == GetWorld()) && (Level != nullptr)) { TActorIterator<AWaterZone> It(World); if (AWaterZone* WaterZoneActor = It ? *It : nullptr) { FVector RTWorldLocation, RTWorldSizeVector; if (DeprecateWaterLandscapeInfo(RTWorldLocation, RTWorldSizeVector)) { SetMPCParams(); } } } })
149   Если (!IsTemplate() && (bNeedsForceUpdate || (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RemoveLandscapeWaterInfo)))
153     Записывает в bNeedsForceUpdate значение true
155     Вызывает ShowForceUpdateMapCheckError()
158     Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
```

<a id="sym-353963"></a>

## AWaterBrushManager::PostLoad::__anon4d38ea380102

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 115 · function

```
AWaterBrushManager::PostLoad::__anon4d38ea380102(UWorld* World, const UWorld::InitializationValues IVS)
```

Лямбда AST · строки 115–128

```
114 Захват лямбды — [this]
116 Если (World == GetWorld())
118   Объявляет — TActorIterator<AWaterZone> It(World);
119   Если (AWaterZone* WaterZoneActor = It ? *It : nullptr)
121     Объявляет — FVector RTWorldLocation, RTWorldSizeVector;
122     Если (DeprecateWaterLandscapeInfo(RTWorldLocation, RTWorldSizeVector))
124       Вызывает SetMPCParams()
```

<a id="sym-353964"></a>

## AWaterBrushManager::PostLoad::__anon4d38ea380202

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 132 · function

```
AWaterBrushManager::PostLoad::__anon4d38ea380202(ULevel* Level, UWorld* World)
```

Лямбда AST · строки 132–145

```
131 Захват лямбды — [this]
133 Если ((World == GetWorld()) && (Level != nullptr))
135   Объявляет — TActorIterator<AWaterZone> It(World);
136   Если (AWaterZone* WaterZoneActor = It ? *It : nullptr)
138     Объявляет — FVector RTWorldLocation, RTWorldSizeVector;
139     Если (DeprecateWaterLandscapeInfo(RTWorldLocation, RTWorldSizeVector))
141       Вызывает SetMPCParams()
```

<a id="sym-353965"></a>

## AWaterBrushManager::BeginDestroy

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 163 · function

```
void AWaterBrushManager::BeginDestroy()
```

AST · строки 163–172

```
165 Вызывает Super::BeginDestroy()
167 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnWorldPostInitHandle)
168 Вызывает OnWorldPostInitHandle.Reset()
170 Вызывает FWorldDelegates::LevelAddedToWorld.Remove(OnLevelAddedToWorldHandle)
171 Вызывает OnLevelAddedToWorldHandle.Reset()
```

<a id="sym-353966"></a>

## AWaterBrushManager::PostLoadSubobjects

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 175 · function

```
void AWaterBrushManager::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 175–187

```
177 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
179 Если (JumpFloodComponent2D)
181   Записывает в JumpFloodComponent2D->CreationMethod значение EComponentCreationMethod::Native
183 Если (SceneCaptureComponent2D)
185   Записывает в SceneCaptureComponent2D->CreationMethod значение EComponentCreationMethod::Native
```

<a id="sym-353967"></a>

## AWaterBrushManager::GetElevationCurveAsset

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 189 · function

```
UCurveFloat * AWaterBrushManager::GetElevationCurveAsset(const FWaterCurveSettings & CurveSettings)
```

AST · строки 189–198

```
191 Если (CurveSettings.ElevationCurveAsset)
193   Возвращает CurveSettings.ElevationCurveAsset
196 Объявляет — static FSoftObjectPath DefaultCurve(TEXT("/Water/Curves/FloatCurve.FloatCurve"));
197 Возвращает Cast<UCurveFloat>(DefaultCurve.TryLoad())
```

<a id="sym-353968"></a>

## AWaterBrushManager::VelocityPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 200 · function

```
UTextureRenderTarget2D * AWaterBrushManager::VelocityPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 200–210

```
202 Если (BrushRenderContext.VelocityRTIndex % 2)
204   Возвращает CombinedVelocityAndHeightRTA
206 Иначе
208   Возвращает CombinedVelocityAndHeightRTB
```

<a id="sym-353969"></a>

## AWaterBrushManager::VelocityPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 213 · function

```
UTextureRenderTarget2D * AWaterBrushManager::VelocityPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 213–223

```
215 Если (BrushRenderContext.VelocityRTIndex % 2)
217   Возвращает CombinedVelocityAndHeightRTB
219 Иначе
221   Возвращает CombinedVelocityAndHeightRTA
```

<a id="sym-353970"></a>

## AWaterBrushManager::HeightPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 226 · function

```
UTextureRenderTarget2D * AWaterBrushManager::HeightPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 226–240

```
228 Если (BrushRenderContext.RTIndex == 0)
230   Возвращает LandscapeRTRef
232 Иначе
232   Если (BrushRenderContext.RTIndex % 2)
234     Возвращает HeightmapRTA
236   Иначе
238     Возвращает HeightmapRTB
```

<a id="sym-353971"></a>

## AWaterBrushManager::HeightPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 243 · function

```
UTextureRenderTarget2D * AWaterBrushManager::HeightPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 243–253

```
245 Если (BrushRenderContext.RTIndex % 2)
247   Возвращает HeightmapRTB
249 Иначе
251   Возвращает HeightmapRTA
```

<a id="sym-353972"></a>

## AWaterBrushManager::WeightPingPongRead

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 256 · function

```
UTextureRenderTarget2D * AWaterBrushManager::WeightPingPongRead(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 256–270

```
258 Если (BrushRenderContext.RTIndex == 0)
260   Возвращает LandscapeRTRef
262 Иначе
262   Если (BrushRenderContext.RTIndex % 2)
264     Возвращает WeightmapRTA
266   Иначе
268     Возвращает WeightmapRTB
```

<a id="sym-353973"></a>

## AWaterBrushManager::WeightPingPongWrite

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 273 · function

```
UTextureRenderTarget2D * AWaterBrushManager::WeightPingPongWrite(const FBrushRenderContext & BrushRenderContext) const
```

AST · строки 273–283

```
275 Если (BrushRenderContext.RTIndex % 2)
277   Возвращает WeightmapRTB
279 Иначе
281   Возвращает WeightmapRTA
```

<a id="sym-353974"></a>

## AWaterBrushManager::AddDependencyIfValid

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 285 · function

```
void AWaterBrushManager::AddDependencyIfValid(UObject * Dependency,TSet<UObject * > & OutDependencies)
```

AST · строки 285–291

```
287 Если (IsValid(Dependency))
289   Вызывает OutDependencies.Add(Dependency)
```

<a id="sym-353975"></a>

## AWaterBrushManager::ClearCurveCache

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 293 · function

```
void AWaterBrushManager::ClearCurveCache()
```

AST · строки 293–301

```
295 Перебор — for (auto& CacheEntry : BrushCurveRTCache)
298   Вызывает CacheEntry.Key->OnUpdateCurve.RemoveAll(this)
300 Вызывает BrushCurveRTCache.Empty()
```

<a id="sym-353976"></a>

## AWaterBrushManager::OnCurveUpdated

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 303 · function

```
void AWaterBrushManager::OnCurveUpdated(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

AST · строки 303–333

```
305 Объявляет — UCurveFloat* CurveFloat = CastChecked<UCurveFloat>(Curve);
308 Объявляет — FWaterBodyBrushCache* CacheEntry = BrushCurveRTCache.Find(CurveFloat);
309 Вызывает check(CacheEntry != nullptr)
310 Записывает в CacheEntry->CacheIsValid значение false
313 Перебор — for (TWeakInterfacePtr<IWaterBrushActorInterface> BrushActor : GetActorsAffectingLandscape())
315   Если (BrushActor.IsValid())
317     Объявляет — const FWaterCurveSettings& LocalCurveSettings = BrushActor->GetWaterCurveSettings();
318     Объявляет — UCurveFloat* ElevationCurveAsset = GetElevationCurveAsset(LocalCurveSettings);
319     Если (ElevationCurveAsset == CurveFloat)
321       Объявляет — UWaterBodyBrushCacheContainer* CacheContainer = nullptr;
322       Объявляет — FWaterBodyBrushCache WaterBrushCache;
323       Вызывает GetWaterCacheKey(CastChecked<AActor>(BrushActor.GetObject()), /*out*/ CacheContainer, /*out*/ WaterBrushCache)
324       Если (CacheContainer != nullptr)
326         Записывает в CacheContainer->Cache.CacheIsValid значение false
332 Вызывает RequestLandscapeUpdate()
```

<a id="sym-353977"></a>

## AWaterBrushManager::BlueprintOnRenderTargetTexturesUpdated_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 335 · function

```
void AWaterBrushManager::BlueprintOnRenderTargetTexturesUpdated_Native(UTexture2D * VelocityTexture)
```

AST · строки 335–342

```
337 Вызывает VelocityTexture->PreEditChange(nullptr)
338 Записывает в VelocityTexture->LODBias значение 0
339 Вызывает VelocityTexture->PostEditChange()
341 Записывает в UseDynamicPreviewRT значение false
```

<a id="sym-353978"></a>

## AWaterBrushManager::ForceUpdate

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 344 · function

```
void AWaterBrushManager::ForceUpdate()
```

AST · строки 344–357

```
346 Ветка препроцессора — #if WITH_EDITOR
347   Если (bNeedsForceUpdate)
350     Вызывает Modify()
354 Записывает в bKillCache значение true
355 Вызывает ClearCurveCache()
356 Вызывает ALandscapeBlueprintBrushBase::RequestLandscapeUpdate()
```

<a id="sym-353979"></a>

## AWaterBrushManager::SingleJumpStep

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 359 · function

```
void AWaterBrushManager::SingleJumpStep()
```

AST · строки 359–369

```
361 Если (!::IsValid(DebugDistanceFieldMID))
363   Вызывает UE_LOGF(LogWaterEditor, Error, "DebugDistanceFieldMaterial must be set to use this debug function")
364   Завершает вызов без значения
367 Объявляет — UTextureRenderTarget2D* RenderTarget = JumpFloodComponent2D->SingleJumpStep();
368 Вызывает DebugDistanceFieldMID->UMaterialInstanceDynamic::SetTextureParameterValue(FName(TEXT("RT")), RenderTarget)
```

<a id="sym-353980"></a>

## AWaterBrushManager::SingleBlurStep

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 371 · function

```
void AWaterBrushManager::SingleBlurStep()
```

AST · строки 371–381

```
373 Если (!::IsValid(DebugDistanceFieldMID))
375   Вызывает UE_LOGF(LogWaterEditor, Error, "DebugDistanceFieldMaterial must be set to use this debug function")
376   Завершает вызов без значения
379 Объявляет — UTextureRenderTarget2D* RenderTarget = JumpFloodComponent2D->SingleBlurStep();
380 Вызывает DebugDistanceFieldMID->UMaterialInstanceDynamic::SetTextureParameterValue(FName(TEXT("RT")), RenderTarget)
```

<a id="sym-353981"></a>

## AWaterBrushManager::FindEdges

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 383 · function

```
void AWaterBrushManager::FindEdges()
```

AST · строки 383–393

```
385 Если (!::IsValid(DebugDistanceFieldMID))
387   Вызывает UE_LOGF(LogWaterEditor, Error, "DebugDistanceFieldMaterial must be set to use this debug function")
388   Завершает вызов без значения
391 Объявляет — UTextureRenderTarget2D* RenderTarget = JumpFloodComponent2D->FindEdges(DepthAndShapeRT, 50000.0f, FLinearColor(0.0f, 0.0f, 0.0f, 1.0), false, 99.0f);
392 Вызывает DebugDistanceFieldMID->UMaterialInstanceDynamic::SetTextureParameterValue(FName(TEXT("RT")), RenderTarget)
```

<a id="sym-353982"></a>

## AWaterBrushManager::BlueprintWaterBodyChanged_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 395 · function

```
void AWaterBrushManager::BlueprintWaterBodyChanged_Native(AActor * Actor)
```

AST · строки 395–408

```
397 Если (::IsValid(Actor))
399   Объявляет — UWaterBodyBrushCacheContainer* ContainerObject;
400   Объявляет — FWaterBodyBrushCache WaterBrushCache;
401   Вызывает GetWaterCacheKey(Actor, /*out*/ ContainerObject, /*out*/ WaterBrushCache)
403   Если (::IsValid(ContainerObject))
405     Записывает в ContainerObject->Cache.CacheIsValid значение false
```

<a id="sym-353983"></a>

## AWaterBrushManager::Initialize_Native

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 410 · function

```
void AWaterBrushManager::Initialize_Native(FTransform const & InLandscapeTransform,FIntPoint const & InLandscapeSize,FIntPoint const & InLandscapeRenderTargetSize)
```

AST · строки 410–451

```
412 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Updated Landscape Transform")
414 Объявляет — bool bNeedsFullUpdate = false;
415 Если (LandscapeQuads != InLandscapeSize)
417   Записывает в LandscapeQuads значение InLandscapeSize
418   Записывает в bNeedsFullUpdate значение true
420 Если (LandscapeRTRes != InLandscapeRenderTargetSize)
422   Записывает в LandscapeRTRes значение InLandscapeRenderTargetSize
423   Записывает в bNeedsFullUpdate значение true
425 Если (!InLandscapeTransform.Equals(LandscapeTransform))
427   Записывает в LandscapeTransform значение InLandscapeTransform
428   Записывает в bNeedsFullUpdate значение true
431 Если (bNeedsFullUpdate)
433   Вызывает check(SceneCaptureComponent2D != nullptr)
435   Объявляет — FVector Scale = LandscapeTransform.GetScale3D();
436   Вызывает WorldSize.Set(Scale.X * (float)LandscapeQuads.X, Scale.Y * (float)LandscapeQuads.Y, 0.512f)
438   Объявляет — const FVector Temp(Scale.X * (float)LandscapeRTRes.X, Scale.Y * (float)LandscapeRTRes.Y, 0.512f);
439   Записывает в SceneCaptureComponent2D->OrthoWidth значение FMath::Max(Temp.X, Temp.Y)
441   Объявляет — FVector LocationVector(Temp - Scale);
442   Обновляет LocationVector операцией *= с 0.5f
443   Записывает в LocationVector значение LandscapeTransform.GetRotation().RotateVector(LocationVector)
444   Обновляет LocationVector операцией += с LandscapeTransform.GetLocation()
445   Записывает в LocationVector.Z значение 50000.0f
446   Вызывает SceneCaptureComponent2D->SetWorldLocation(LocationVector)
449   Записывает в bKillCache значение true
```

<a id="sym-353984"></a>

## AWaterBrushManager::CaptureMeshDepth

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 453 · function

```
void AWaterBrushManager::CaptureMeshDepth(const TArrayView<UStaticMeshComponent * > & MeshComponents)
```

AST · строки 453–486

```
455 Вызывает SceneCaptureComponent2D->ClearShowOnlyComponents()
456 Вызывает SceneCaptureComponent2D->ShowOnlyActors.Empty()
458 Объявляет — TArray<bool> PreviousVisibilities;
459 Объявляет — TArray<bool> PreviousHiddenInGame;
460 Вызывает PreviousVisibilities.SetNum(MeshComponents.Num())
461 Вызывает PreviousHiddenInGame.SetNum(MeshComponents.Num())
463 Цикл — for (int32 PrimitiveComponentIndex = 0; PrimitiveComponentIndex < MeshComponents.Num(); ++PrimitiveComponentIndex)
465   Объявляет — UStaticMeshComponent* PrimitiveComponent = MeshComponents[PrimitiveComponentIndex];
466   Записывает в PreviousVisibilities[PrimitiveComponentIndex] значение PrimitiveComponent->GetVisibleFlag()
467   Записывает в PreviousHiddenInGame[PrimitiveComponentIndex] значение PrimitiveComponent->bHiddenInGame
469   Вызывает PrimitiveComponent->SetVisibility(true)
470   Вызывает PrimitiveComponent->SetHiddenInGame(false)
472   Вызывает SceneCaptureComponent2D->ShowOnlyComponent(PrimitiveComponent)
475 Вызывает SceneCaptureComponent2D->CaptureScene()
477 Цикл — for (int32 PrimitiveComponentIndex = 0; PrimitiveComponentIndex < MeshComponents.Num(); ++PrimitiveComponentIndex)
479   Объявляет — UStaticMeshComponent* PrimitiveComponent = MeshComponents[PrimitiveComponentIndex];
480   Вызывает PrimitiveComponent->SetVisibility(PreviousVisibilities[PrimitiveComponentIndex])
481   Вызывает PrimitiveComponent->SetHiddenInGame(PreviousHiddenInGame[PrimitiveComponentIndex])
485 Вызывает SceneCaptureComponent2D->ClearShowOnlyComponents()
```

<a id="sym-353985"></a>

## AWaterBrushManager::GetWaterCacheKey

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 488 · function

```
void AWaterBrushManager::GetWaterCacheKey(AActor * WaterBrush,UWaterBodyBrushCacheContainer * & ContainerObject,FWaterBodyBrushCache & Value)
```

AST · строки 488–495

```
490 Записывает в ContainerObject значение CastChecked<UWaterBodyBrushCacheContainer>(GetActorCache(WaterBrush, UWaterBodyBrushCacheContainer::StaticClass()), ECastCheckedType::NullAllowed)
491 Если (IsValid(ContainerObject))
493   Записывает в Value значение ContainerObject->Cache
```

<a id="sym-353986"></a>

## AWaterBrushManager::CacheBrushDistanceField

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 497 · function

```
void AWaterBrushManager::CacheBrushDistanceField(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 497–503

```
499 Вызывает check(::IsValid(BrushActorRenderContext.CacheContainer))
500 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, BrushActorRenderContext.CacheContainer->Cache.CacheRenderTarget, FLinearColor::Black)
501 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, BrushActorRenderContext.CacheContainer->Cache.CacheRenderTarget, DistanceFieldCacheMID)
502 Записывает в BrushActorRenderContext.CacheContainer->Cache.CacheIsValid значение true
```

<a id="sym-353987"></a>

## AWaterBrushManager::GetRenderDependencies

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 505 · function

```
void AWaterBrushManager::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

AST · строки 505–522

```
507 Вызывает Super::GetRenderDependencies(OutDependencies)
510 Вызывает AddDependencyIfValid(BrushAngleFalloffMaterial, OutDependencies)
511 Вызывает AddDependencyIfValid(BrushWidthFalloffMaterial, OutDependencies)
512 Вызывает AddDependencyIfValid(DistanceFieldCacheMaterial, OutDependencies)
513 Вызывает AddDependencyIfValid(RenderRiverSplineDepthMaterial, OutDependencies)
514 Вызывает AddDependencyIfValid(DebugDistanceFieldMaterial, OutDependencies)
515 Вызывает AddDependencyIfValid(WeightmapMaterial, OutDependencies)
516 Вызывает AddDependencyIfValid(DrawCanvasMaterial, OutDependencies)
517 Вызывает AddDependencyIfValid(CompositeWaterBodyTextureMaterial, OutDependencies)
518 Вызывает AddDependencyIfValid(IslandFalloffMaterial, OutDependencies)
519 Вызывает AddDependencyIfValid(JumpStepMaterial, OutDependencies)
520 Вызывает AddDependencyIfValid(FindEdgesMaterial, OutDependencies)
521 Вызывает AddDependencyIfValid(BlurEdgesMaterial, OutDependencies)
```

<a id="sym-353988"></a>

## AWaterBrushManager::SetupRiverSplineRenderMIDs

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 524 · function

```
bool AWaterBrushManager::SetupRiverSplineRenderMIDs(const FBrushActorRenderContext & BrushActorRenderContext,bool bRestoreMIDs,TArray<UMaterialInterface * > & InOutMIDs)
```

AST · строки 524–590

```
526 Объявляет — AWaterBody* WaterBody = BrushActorRenderContext.GetActorAs<AWaterBody>();
527 Вызывает check(WaterBody->GetWaterBodyType() == EWaterBodyType::River)
529 Объявляет — const UWaterSplineComponent* SplineComponent = WaterBody->GetWaterSpline();
530 Объявляет — const int32 NumSplineMids = SplineComponent->GetNumberOfSplinePoints() - 1;
532 Объявляет — TArray<UPrimitiveComponent*> BrushRenderableComponents = WaterBody->GetBrushRenderableComponents();
533 Объявляет — TInlineComponentArray<USplineMeshComponent*> SplineMeshComponents;
534 Вызывает SplineMeshComponents.Reserve(BrushRenderableComponents.Num())
535 Вызывает Algo::Transform(BrushRenderableComponents, SplineMeshComponents, [](UPrimitiveComponent* PrimitiveComponent) { return StaticCast<USplineMeshComponent*>(PrimitiveComponent); })
537 Если (SplineMeshComponents.Num() != NumSplineMids)
539   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid River spline mesh component count.")
540   Возвращает false
543 Если (NumSplineMids > RiverSplineMIDs.Num())
545   Вызывает RiverSplineMIDs.SetNumZeroed(NumSplineMids)
548 Если (bRestoreMIDs)
550   Вызывает check(InOutMIDs.Num() == NumSplineMids)
552 Иначе
554   Вызывает InOutMIDs.SetNumZeroed(NumSplineMids)
557 Цикл — for (int32 MIDIndex = 0; MIDIndex < NumSplineMids; ++MIDIndex)
559   Объявляет — USplineMeshComponent* SplineMeshComponent = SplineMeshComponents[MIDIndex];
560   Вызывает check(SplineMeshComponent != nullptr)
561   Если (bRestoreMIDs)
563     Вызывает SplineMeshComponent->SetMaterial(0, InOutMIDs[MIDIndex])
565   Иначе
567     Записывает в RiverSplineMIDs[MIDIndex] значение FWaterUtils::GetOrCreateTransientMID(RiverSplineMIDs[MIDIndex], TEXT("RiverSplineMID"), RenderRiverSplineDepthMaterial)
568     Объявляет — UMaterialInstanceDynamic* TempMID = RiverSplineMIDs[MIDIndex];
569     Если (TempMID != nullptr)
571       Объявляет — const float Offset = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings().FalloffSettings.ZOffset;
572       Вызывает TempMID->SetScalarParameterValue(FName(TEXT("DepthA")), SplineComponent->GetFloatPropertyAtSplinePoint(MIDIndex, FName(TEXT("Depth"))) + Offset)
573       Вызывает TempMID->SetScalarParameterValue(FName(TEXT("DepthB")), SplineComponent->GetFloatPropertyAtSplinePoint(MIDIndex + 1, FName(TEXT("Depth"))) + Offset)
574       Вызывает TempMID->SetScalarParameterValue(FName(TEXT("VelA")), SplineComponent->GetFloatPropertyAtSplinePoint(MIDIndex, FName(TEXT("WaterVelocityScalar"))))
575       Вызывает TempMID->SetScalarParameterValue(FName(TEXT("VelB")), SplineComponent->GetFloatPropertyAtSplinePoint(MIDIndex + 1, FName(TEXT("WaterVelocityScalar"))))
578       Записывает в InOutMIDs[MIDIndex] значение (SplineMeshComponent->GetMaterial(0))
579       Вызывает SplineMeshComponent->SetMaterial(0, TempMID)
581     Иначе
583       Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid River spline material for Water Brush.")
584       Возвращает false
589 Возвращает true
```

<a id="sym-353989"></a>

## AWaterBrushManager::SetupRiverSplineRenderMIDs::__anon4d38ea380302

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 535 · function

```
AWaterBrushManager::SetupRiverSplineRenderMIDs::__anon4d38ea380302(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — []
535 Возвращает StaticCast<USplineMeshComponent*>(PrimitiveComponent)
```

<a id="sym-353990"></a>

## AWaterBrushManager::CaptureRiverDepthAndVelocity

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 592 · function

```
void AWaterBrushManager::CaptureRiverDepthAndVelocity(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 592–622

```
594 Объявляет — TArray<UMaterialInterface*> MIDsToRestore;
595 Если (!SetupRiverSplineRenderMIDs(BrushActorRenderContext, /*bRestoreMIDs = */false, MIDsToRestore))
597   Вызывает UE_LOGF(LogWaterEditor, Error, "Error in setup River spline render material for Water Brush. Aborting CaptureRiverDepthAndVelocity.")
598   Завершает вызов без значения
601 Объявляет — AWaterBody* WaterBody = BrushActorRenderContext.GetActorAs<AWaterBody>();
602 Объявляет — const bool Hidden = WaterBody->IsTemporarilyHiddenInEditor();
603 Вызывает WaterBody->SetIsTemporarilyHiddenInEditor(false)
605 Объявляет — TArray<UPrimitiveComponent*> BrushRenderableComponents = WaterBody->GetBrushRenderableComponents();
606 Объявляет — TArray<UStaticMeshComponent*, TInlineAllocator<32>> SplineMeshComponents;
607 Вызывает SplineMeshComponents.Reserve(BrushRenderableComponents.Num())
608 Вызывает Algo::Transform(BrushRenderableComponents, SplineMeshComponents, [](UPrimitiveComponent* PrimitiveComponent) { return StaticCast<UStaticMeshComponent*>(PrimitiveComponent); })
610 Записывает в SceneCaptureComponent2D->TextureTarget значение WaterDepthAndVelocityRT
611 Записывает в SceneCaptureComponent2D->CaptureSource значение ESceneCaptureSource::SCS_SceneColorSceneDepth
612 Вызывает CaptureMeshDepth(SplineMeshComponents)
614 Записывает в SceneCaptureComponent2D->CaptureSource значение ESceneCaptureSource::SCS_SceneDepth
615 Записывает в SceneCaptureComponent2D->TextureTarget значение DepthAndShapeRT
616 Вызывает CaptureMeshDepth(SplineMeshComponents)
618 Вызывает WaterBody->SetIsTemporarilyHiddenInEditor(Hidden)
621 Вызывает SetupRiverSplineRenderMIDs(BrushActorRenderContext, /*bRestoreMIDs = */true, MIDsToRestore)
```

<a id="sym-353991"></a>

## AWaterBrushManager::CaptureRiverDepthAndVelocity::__anon4d38ea380402

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 608 · function

```
AWaterBrushManager::CaptureRiverDepthAndVelocity::__anon4d38ea380402(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — []
608 Возвращает StaticCast<UStaticMeshComponent*>(PrimitiveComponent)
```

<a id="sym-353992"></a>

## AWaterBrushManager::DrawCanvasShape

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 624 · function

```
void AWaterBrushManager::DrawCanvasShape(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 624–672

```
626 Объявляет — TArray<FCanvasUVTri> CanvasUVTris;
628 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Actor used for Spline Canvas Render: %ls", *UKismetSystemLibrary::GetDisplayName(BrushActorRenderContext.WaterBrushActor.GetObject()))
630 Объявляет — UWaterSplineComponent* SplineComponent = CastChecked<UWaterSplineComponent>(BrushActorRenderContext.GetActor()->GetComponentByClass(UWaterSplineComponent::StaticClass()));
631 Вызывает ensure(SplineComponent)
633 Объявляет — int32 TruncSegments = FMath::TruncToInt(SplineComponent->GetSplineLength() / CanvasSegmentSize);
634 Вызывает UE_LOGF(LogWaterEditor, Verbose, "Spline Segment Canvas Segments: %d", TruncSegments)
636 Цикл — for (int32 ii = 0; ii < TruncSegments; ++ii)
638   Объявляет — FVector LocationA = SplineComponent->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World);
639   Объявляет — FVector LocationB = SplineComponent->GetLocationAtDistanceAlongSpline(float(ii + 1) * CanvasSegmentSize, ESplineCoordinateSpace::World);
640   Объявляет — FVector LocationC = SplineComponent->GetLocationAtDistanceAlongSpline(float(ii + 2) * CanvasSegmentSize, ESplineCoordinateSpace::World);
642   Записывает в LocationA значение LandscapeTransform.InverseTransformPosition(LocationA) + 0.5f
643   Записывает в LocationB значение LandscapeTransform.InverseTransformPosition(LocationB) + 0.5f
644   Записывает в LocationC значение LandscapeTransform.InverseTransformPosition(LocationC) + 0.5f
646   Объявляет — FCanvasUVTri& CanvasUVTri = CanvasUVTris.AddDefaulted_GetRef();
647   Записывает в CanvasUVTri.V0_Pos значение FVector2D(LocationA)
648   Записывает в CanvasUVTri.V0_UV значение FVector2D::ZeroVector
649   Записывает в CanvasUVTri.V0_Color значение FLinearColor::Red
650   Записывает в CanvasUVTri.V1_Pos значение FVector2D(LocationC)
651   Записывает в CanvasUVTri.V1_UV значение FVector2D::ZeroVector
652   Записывает в CanvasUVTri.V1_Color значение FLinearColor::Green
653   Записывает в CanvasUVTri.V2_Pos значение FVector2D(LocationB)
654   Записывает в CanvasUVTri.V2_UV значение FVector2D::ZeroVector
655   Записывает в CanvasUVTri.V2_Color значение FLinearColor::Blue
660 Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, DepthAndShapeRT, FLinearColor::Black)
662 Объявляет — UCanvas* Canvas;
663 Объявляет — FVector2D CanvasToRenderTargetSize;
664 Объявляет — FDrawToRenderTargetContext RenderTargetContext;
665 Вызывает UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget(this, DepthAndShapeRT, /*out*/ Canvas, /*out*/ CanvasToRenderTargetSize, /*out*/ RenderTargetContext)
666 Вызывает check(::IsValid(Canvas))
667 Вызывает check(::IsValid(DrawCanvasMID))
669 Вызывает Canvas->UCanvas::K2_DrawMaterialTriangle(DrawCanvasMID, CanvasUVTris)
671 Вызывает UKismetRenderingLibrary::EndDrawCanvasToRenderTarget(this, RenderTargetContext)
```

<a id="sym-353993"></a>

## AWaterBrushManager::DrawBrushMaterial

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 674 · function

```
void AWaterBrushManager::DrawBrushMaterial(const FBrushRenderContext & BrushRenderContext,const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 674–689

```
676 Если (BrushRenderContext.bHeightmapRender)
678   Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, HeightPingPongWrite(BrushRenderContext), FLinearColor::Black)
679   Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, HeightPingPongWrite(BrushRenderContext), BrushActorRenderContext.MID)
681   Вызывает UE_LOGF(LogWaterEditor, Verbose, "Render Target Write Target: %ls", *UKismetSystemLibrary::GetDisplayName(HeightPingPongWrite(BrushRenderContext)))
682   Вызывает UE_LOGF(LogWaterEditor, Verbose, "Brush MID Parent: %ls", *UKismetSystemLibrary::GetDisplayName(BrushActorRenderContext.MID))
684 Иначе
686   Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, WeightPingPongWrite(BrushRenderContext), FLinearColor::Black)
687   Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, WeightPingPongWrite(BrushRenderContext), WeightmapMID)
```

<a id="sym-353994"></a>

## AWaterBrushManager::UpdateCurveCacheKeys

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 691 · function

```
void AWaterBrushManager::UpdateCurveCacheKeys()
```

AST · строки 691–711

```
693 Перебор — for (TWeakInterfacePtr<IWaterBrushActorInterface> BrushActor : GetActorsAffectingLandscape())
695   Если (BrushActor.IsValid())
697     Объявляет — const FWaterCurveSettings& LocalCurveSettings = BrushActor->GetWaterCurveSettings();
698     Объявляет — UCurveFloat* ElevationCurveAsset = GetElevationCurveAsset(LocalCurveSettings);
699     Если (ensure(ElevationCurveAsset != nullptr))
701       Объявляет — FWaterBodyBrushCache* WaterBrushCache = BrushCurveRTCache.Find(ElevationCurveAsset);
702       Если ((WaterBrushCache == nullptr) || (WaterBrushCache->CacheRenderTarget == nullptr))
704         Объявляет — UTextureRenderTarget2D* CurveRT = FWaterUtils::GetOrCreateTransientRenderTarget2D(nullptr, TEXT("CurveRT"), FIntPoint(256, 1), ETextureRenderTargetFormat::RTF_R16f);
705         Вызывает BrushCurveRTCache.Add(ElevationCurveAsset, FWaterBodyBrushCache{ CurveRT, false })
706         Вызывает ElevationCurveAsset->OnUpdateCurve.AddUObject(this, &AWaterBrushManager::OnCurveUpdated)
```

<a id="sym-353995"></a>

## AWaterBrushManager::UpdateCurves

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 713 · function

```
void AWaterBrushManager::UpdateCurves()
```

AST · строки 713–753

```
715 Объявляет — TArray<typename decltype(BrushCurveRTCache)::KeyType> Keys;
716 Вызывает BrushCurveRTCache.GetKeys(Keys)
718 Перебор — for (const TObjectPtr<UCurveFloat>& CurCurveFloat : Keys)
720   Если (CurCurveFloat)
722     Объявляет — const FWaterBodyBrushCache& CurveCache = *BrushCurveRTCache.Find(CurCurveFloat);
725     Если (!CurveCache.CacheIsValid && CurveCache.CacheRenderTarget)
727       Вызывает check(CurCurveFloat)
728       Вызывает UE_LOGF(LogWaterEditor, Verbose, "Water Body Curve Cache Invalid : Refreshing Curve RT")
729       Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(this, CurveCache.CacheRenderTarget, FLinearColor::Black)
731       Вызывает check(CurveCache.CacheRenderTarget)
733       Объявляет — UCanvas* Canvas = nullptr;
734       Объявляет — FVector2D CanvasToRenderTargetSize;
735       Объявляет — FDrawToRenderTargetContext RenderTargetContext;
736       Вызывает UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget(this, CurveCache.CacheRenderTarget, /*out*/ Canvas, /*out*/ CanvasToRenderTargetSize, /*out*/ RenderTargetContext)
739       Вызывает check(Canvas)
740       Объявляет — const FVector2D ScreenSize(1.0f, 2.0f);
741       Цикл — for (int32 ii = 0; ii < 256; ++ii)
743         Объявляет — float LinearValue = CurCurveFloat->GetFloatValue((float)ii / 255.0f);
744         Объявляет — const FLinearColor Color(LinearValue, LinearValue, LinearValue);
745         Вызывает Canvas->K2_DrawBox(FVector2D((float)ii, 0.0f), ScreenSize, 1.0f, Color)
748       Записывает в BrushCurveRTCache[CurCurveFloat].CacheIsValid значение true
749       Вызывает UKismetRenderingLibrary::EndDrawCanvasToRenderTarget(this, RenderTargetContext)
```

<a id="sym-353996"></a>

## AWaterBrushManager::BrushRenderSetup

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 755 · function

```
bool AWaterBrushManager::BrushRenderSetup()
```

AST · строки 755–802

```
757 Если (!AllocateRTs())
759   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid Render Target for Water Brush. Aborting BrushRenderSetup.")
760   Возвращает false
763 Записывает в JumpFloodComponent2D->BlurEdgesMaterial значение BlurEdgesMaterial
764 Записывает в JumpFloodComponent2D->FindEdgesMaterial значение FindEdgesMaterial
765 Записывает в JumpFloodComponent2D->JumpStepMaterial значение JumpStepMaterial
768 Если (::IsValid(DebugDistanceFieldMaterial))
770   Объявляет — UStaticMeshComponent* StaticMeshComponent = CastChecked<UStaticMeshComponent>(AActor::AddComponent(FName(TEXT("NODE_AddStaticMeshComponent-0")), false, FTransform(FRotator::ZeroRotator, FVector::ZeroVector, WorldSize), this), ECastCheckedType::NullAllowed);
771   Если (DebugDistanceFieldMaterial->IsA<UMaterialInstanceDynamic>())
773     Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid DebugDistanceFieldMaterial Material : must be either a Material Instance Constant or a Material")
775   Иначе
778     Записывает в DebugDistanceFieldMID значение UMaterialInstanceDynamic::Create(DebugDistanceFieldMaterial, nullptr)
779     Вызывает check((DebugDistanceFieldMID != nullptr) && (DebugDistanceFieldMID->GetMaterial() == DebugDistanceFieldMaterial->GetMaterial()))
780     Вызывает StaticMeshComponent->SetMaterial(0, DebugDistanceFieldMID)
782     Вызывает DebugDistanceFieldMID->SetScalarParameterValue(FName(TEXT("ShowGrid")), (float)ShowGrid)
783     Вызывает DebugDistanceFieldMID->SetScalarParameterValue(FName(TEXT("ShowDistance")), (float)ShowDistance)
784     Вызывает DebugDistanceFieldMID->SetScalarParameterValue(FName(TEXT("ShowGradient")), (float)ShowGradient)
785     Вызывает DebugDistanceFieldMID->SetScalarParameterValue(FName(TEXT("DistanceDivisor")), DistanceDivisor)
789 Вызывает UpdateBrushCacheKeys()
790 Вызывает UpdateCurveCacheKeys()
791 Вызывает UpdateCurves()
792 Вызывает SetMPCParams()
794 Если (!CreateMIDs())
796   Вызывает UE_LOGF(LogWaterEditor, Error, "Invalid material setup for Water Brush. Aborting BrushRenderSetup.")
797   Возвращает false
801 Возвращает true
```

<a id="sym-353997"></a>

## AWaterBrushManager::DistanceFieldCaching

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 804 · function

```
void AWaterBrushManager::DistanceFieldCaching(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 804–840

```
806 Вызывает check(::IsValid(BrushActorRenderContext.MID))
807 Вызывает check(::IsValid(DistanceFieldCacheMID))
808 Вызывает check(::IsValid(BrushActorRenderContext.CacheContainer))
810 Вызывает BrushActorRenderContext.MID->SetTextureParameterValue(FName(TEXT("CachedDistanceFieldHeight")), BrushActorRenderContext.CacheContainer->Cache.CacheRenderTarget)
811 Вызывает DistanceFieldCacheMID->SetTextureParameterValue(FName(TEXT("MeshDepth")), DepthAndShapeRT)
813 Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
815 Объявляет — float JumpFloodRTValue = LandscapeRTRes.GetMax();
816 Записывает в JumpFloodRTValue значение FMath::Log2(JumpFloodRTValue)
818 Объявляет — int32 Ceiling = FMath::CeilToInt(JumpFloodRTValue);
819 Обновляет Ceiling операцией += с HeightmapSettings.Effects.Blurring.Radius
821 Вызывает DistanceFieldCacheMID->SetTextureParameterValue(FName(TEXT("JumpFloodRT")), (Ceiling % 2 == 0) ? JumpFloodRTA : JumpFloodRTB)
823 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("UseBlur")), HeightmapSettings.Effects.Blurring.bBlurShape ? 1.0f : 0.0f)
824 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("Bluroffset")), (float)HeightmapSettings.Effects.Blurring.Radius)
826 Объявляет — AWaterBody* WaterBody = BrushActorRenderContext.TryGetActorAs<AWaterBody>();
828 Объявляет — bool bDoInvert = (WaterBody != nullptr) && (WaterBody->GetWaterBodyType() == EWaterBodyType::Ocean);
829 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("Invert")), bDoInvert ? 1.0f : 0.0f)
831 Объявляет — const FWaterBrushEffectCurlNoise& CurlNoise = HeightmapSettings.Effects.CurlNoise;
832 Объявляет — FLinearColor NoiseColor(CurlNoise.Curl1Tiling, CurlNoise.Curl1Amount, CurlNoise.Curl2Tiling, CurlNoise.Curl2Amount);
833 Вызывает DistanceFieldCacheMID->SetVectorParameterValue(FName(TEXT("Curl")), NoiseColor)
835 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("ZOffset")), HeightmapSettings.FalloffSettings.ZOffset)
836 Вызывает DistanceFieldCacheMID->SetTextureParameterValue(FName(TEXT("ChannelDepth")), WaterDepthAndVelocityRT)
838 Объявляет — bool bDoMeshDepth = (WaterBody != nullptr) && (WaterBody->GetWaterBodyType() == EWaterBodyType::River);
839 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("UseMeshDepth")), bDoMeshDepth ? 1.0f : 0.0f)
```

<a id="sym-353998"></a>

## AWaterBrushManager::CurvesSmoothingAndTerracing

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 842 · function

```
void AWaterBrushManager::CurvesSmoothingAndTerracing(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 842–877

```
844 Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
845 Объявляет — const FWaterBrushEffectSmoothBlending& SmoothBlending = HeightmapSettings.Effects.SmoothBlending;
846 Объявляет — const FWaterFalloffSettings& FalloffSettings = HeightmapSettings.FalloffSettings;
847 Объявляет — const FWaterBrushEffectTerracing& Terracing = HeightmapSettings.Effects.Terracing;
848 Объявляет — const FWaterCurveSettings& CurveSettings = BrushActorRenderContext.WaterBrushActor->GetWaterCurveSettings();
850 Вызывает check(::IsValid(BrushActorRenderContext.MID))
851 Вызывает check(::IsValid(DistanceFieldCacheMID))
853 Объявляет — const FLinearColor SmoothingParamsColor(FMath::Max(SmoothBlending.InnerSmoothDistance, 0.01f), FMath::Max(SmoothBlending.OuterSmoothDistance, 0.01f), 0.0f, 0.0f);
854 Вызывает BrushActorRenderContext.MID->SetVectorParameterValue(FName(TEXT("SmoothingParams")), SmoothingParamsColor)
856 Объявляет — float CurveChannelDepthValue = (CurveSettings.ChannelDepth + FalloffSettings.ZOffset) * (CurveSettings.bUseCurveChannel ? 1.0f : 0.0f);
857 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("CurveChannelDepth")), CurveChannelDepthValue)
858 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("CurveChannelDepth")), CurveChannelDepthValue)
860 Объявляет — float ChannelEdgeOffsetValue = CurveSettings.ChannelEdgeOffset - (SplineMeshExtension / 2.0f);
861 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("ChannelEdgeOffset")), ChannelEdgeOffsetValue)
862 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("ChannelEdgeOffset")), ChannelEdgeOffsetValue)
864 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("CurveRampWidth")), CurveSettings.CurveRampWidth)
865 Вызывает DistanceFieldCacheMID->SetScalarParameterValue(FName(TEXT("CurveRampWidth")), CurveSettings.CurveRampWidth)
867 Объявляет — UCurveFloat* ElevationCurveAsset = GetElevationCurveAsset(CurveSettings);
868 Объявляет — UTextureRenderTarget2D* CurveRTValue = BrushCurveRTCache.Find(ElevationCurveAsset)->CacheRenderTarget;
869 Вызывает check(CurveRTValue)
870 Вызывает BrushActorRenderContext.MID->SetTextureParameterValue(FName(TEXT("CurveRT")), CurveRTValue)
871 Вызывает DistanceFieldCacheMID->SetTextureParameterValue(FName(TEXT("CurveRT")), CurveRTValue)
873 Объявляет — FLinearColor TerraceParamsColor(Terracing.TerraceAlpha, Terracing.TerraceSmoothness, Terracing.TerraceSpacing, Terracing.MaskLength);
874 Вызывает BrushActorRenderContext.MID->SetVectorParameterValue(FName(TEXT("TerraceParams")), TerraceParamsColor)
876 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("TerraceOffset")), Terracing.MaskStartOffset)
```

<a id="sym-353999"></a>

## AWaterBrushManager::FalloffAndBlendMode

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 879 · function

```
void AWaterBrushManager::FalloffAndBlendMode(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 879–918

```
881 Вызывает check(::IsValid(BrushActorRenderContext.MID))
882 Вызывает check(::IsValid(WeightmapMID))
884 Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
885 Объявляет — const FWaterFalloffSettings& FalloffSettings = HeightmapSettings.FalloffSettings;
887 Объявляет — float FalloffTangentValue = FMath::Clamp(FalloffSettings.FalloffAngle, 1.0f, 89.0f);
888 Записывает в FalloffTangentValue значение FMath::Tan(FMath::DegreesToRadians(FalloffTangentValue))
890 Объявляет — const float EdgeWidth = FMath::Max(FalloffSettings.FalloffWidth, 0.1f);
892 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("FalloffTangent")), FalloffTangentValue)
893 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("UseMeshDepth")), 1.0f)
894 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("CapShapeInterior")), 1.0f)
895 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("EdgeWidth")), EdgeWidth)
897 Объявляет — float EdgeCenterOffsetValue = FalloffSettings.EdgeOffset - (SplineMeshExtension / 2.0f);
898 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("EdgeCenterOffset")), EdgeCenterOffsetValue)
900 Объявляет — float ModeValue = 3.0f;
901 Выбор ветви — switch (HeightmapSettings.BlendMode)
903   Ветка EWaterBrushBlendType::AlphaBlend
904     Записывает в ModeValue значение 0.0f
905     Выходит из ближайшего цикла или switch — break;
906   Ветка EWaterBrushBlendType::Min
907     Записывает в ModeValue значение 1.0f
908     Выходит из ближайшего цикла или switch — break;
909   Ветка EWaterBrushBlendType::Max
910     Записывает в ModeValue значение 2.0f
911     Выходит из ближайшего цикла или switch — break;
912   Ветка default
913     Записывает в ModeValue значение 3.0f
916 Вызывает WeightmapMID->UMaterialInstanceDynamic::SetScalarParameterValue(FName(TEXT("BlendMode")), ModeValue)
917 Вызывает BrushActorRenderContext.MID->UMaterialInstanceDynamic::SetScalarParameterValue(FName(TEXT("BlendMode")), ModeValue)
```

<a id="sym-354000"></a>

## AWaterBrushManager::DisplacementSettings

Plugins/Experimental/Water/Source/Editor/Private/WaterBrushManager.cpp, строка 920 · function

```
void AWaterBrushManager::DisplacementSettings(const FBrushActorRenderContext & BrushActorRenderContext)
```

AST · строки 920–933

```
922 Вызывает check(::IsValid(BrushActorRenderContext.MID))
924 Объявляет — const FWaterBodyHeightmapSettings& HeightmapSettings = BrushActorRenderContext.WaterBrushActor->GetWaterHeightmapSettings();
925 Объявляет — const FWaterBrushEffectDisplacement& Displacement = HeightmapSettings.Effects.Displacement;
927 Объявляет — float BrushTexHeightValue = DisableBrushTextureEffects ? 0.0f : Displacement.DisplacementHeight;
928 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("BrushTexHeight")), BrushTexHeightValue)
929 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("T")), Displacement.DisplacementTiling)
930 Вызывает BrushActorRenderContext.MID->SetTextureParameterValue(FName(TEXT("BrushRT")), Displacement.Texture.Get())
931 Вызывает BrushActorRenderContext.MID->SetScalarParameterValue(FName(TEXT("Displacement Midpoint")), Displacement.Midpoint)
932 Вызывает BrushActorRenderContext.MID->SetVectorParameterValue(FName(TEXT("DisplacementChannel")), Displacement.Channel)
```

