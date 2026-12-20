# Записи 802001–803000

[По модулям](README.md) · [Предыдущий том](symbols-0802.md) · [Следующий том](symbols-0804.md)

<a id="sym-802001"></a>

## FDisplayClusterViewportResource::GetViewportResourceRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 75 · function

```
FRHITexture * FDisplayClusterViewportResource::GetViewportResourceRHI_RenderThread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–78

```
77 Возвращает nullptr
```

<a id="sym-802002"></a>

## FDisplayClusterViewportResource::GetViewportResourceRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 81 · function

```
FRenderTarget * FDisplayClusterViewportResource::GetViewportResourceRenderTarget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–84

```
83 Возвращает nullptr
```

<a id="sym-802003"></a>

## FDisplayClusterViewportResource::GetTextureRenderTarget2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 86 · function

```
UTextureRenderTarget2D * FDisplayClusterViewportResource::GetTextureRenderTarget2D() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–89

```
88 Возвращает nullptr
```

<a id="sym-802004"></a>

## FDisplayClusterViewportResource::GetBackbufferFrameOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 92 · function

```
FIntPoint FDisplayClusterViewportResource::GetBackbufferFrameOffset() const
```

AST · строки 92–95

```
94 Возвращает FIntPoint::ZeroValue
```

<a id="sym-802005"></a>

## FDisplayClusterViewportResource::SetBackbufferFrameOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 98 · function

```
void FDisplayClusterViewportResource::SetBackbufferFrameOffset(const FIntPoint & InBackbufferFrameOffset)
```

AST · строки 98–99

```
99 Пустое тело функции.
```

<a id="sym-802006"></a>

## FDisplayClusterViewportResource::InitializeViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 102 · function

```
void FDisplayClusterViewportResource::InitializeViewportResource()
```

Передаёт управление EnumAddFlags с аргументами ResourceState, EDisplayClusterViewportResourceState::Initialized. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает EnumAddFlags(ResourceState, EDisplayClusterViewportResourceState::Initialized)
```

<a id="sym-802007"></a>

## FDisplayClusterViewportResource::ReleaseViewportResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 108 · function

```
void FDisplayClusterViewportResource::ReleaseViewportResource()
```

Передаёт управление EnumRemoveFlags с аргументами ResourceState, EDisplayClusterViewportResourceState::Initialized. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает EnumRemoveFlags(ResourceState, EDisplayClusterViewportResourceState::Initialized)
```

<a id="sym-802008"></a>

## FDisplayClusterViewportResource::InitializeViewportResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 114 · function

```
void FDisplayClusterViewportResource::InitializeViewportResource_RenderThread(FRHICommandListBase & RHICmdList)
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-802009"></a>

## FDisplayClusterViewportResource::ReleaseViewportResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 118 · function

```
void FDisplayClusterViewportResource::ReleaseViewportResource_RenderThread(FRHICommandListBase & RHICmdList)
```

AST · строки 118–119

```
119 Пустое тело функции.
```

<a id="sym-802010"></a>

## FDisplayClusterViewportResource::ImplInitDynamicRHI_RenderTargetResource2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 123 · prototype

```
void FDisplayClusterViewportResource::ImplInitDynamicRHI_RenderTargetResource2D(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutRenderTargetTextureRHI,FTextureRHIRef & OutTextureRHI)
```

[Разбор связанной реализации](symbols-0802.md#sym-801992)

Комментарий исходника

```
Helper function: create RTT texture.
```

<a id="sym-802011"></a>

## FDisplayClusterViewportResource::ImplInitDynamicRHI_TextureResource2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResource.h, строка 126 · prototype

```
void FDisplayClusterViewportResource::ImplInitDynamicRHI_TextureResource2D(FRHICommandListBase & RHICmdList,FTextureRHIRef & OutTextureRHI)
```

[Разбор связанной реализации](symbols-0802.md#sym-801993)

Комментарий исходника

```
Helper function: create 2D texture.
```

<a id="sym-802012"></a>

## FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.cpp, строка 14 · function

```
FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings(const FDisplayClusterRenderFrameSettings & InRenderFrameSettings,FViewport * InViewport)
```

AST · строки 14–49

```
15 Инициализирует — : ClusterNodeId(InRenderFrameSettings.CurrentNode.Id)
17 Если (InViewport && InViewport->GetRenderTargetTexture())
19   Объявляет — FRHITexture* ViewportTexture = InViewport->GetRenderTargetTexture();
20   Записывает в Format значение ViewportTexture->GetFormat()
22   Если (EnumHasAnyFlags(ViewportTexture->GetFlags(), TexCreate_SRGB))
24     Вызывает EnumAddFlags(ResourceFlags, EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB)
27   Записывает в DisplayGamma значение InViewport->GetDisplayGamma()
29 Иначе
32   Записывает в Format значение FDisplayClusterViewportHelpers::GetDefaultPixelFormat()
33   Записывает в DisplayGamma значение 2.2f
36   Вызывает EnumAddFlags(ResourceFlags, EDisplayClusterViewportResourceSettingsFlags::ShouldUseSRGB)
38   Если (InRenderFrameSettings.ShouldUseLinearGamma())
40     Записывает в DisplayGamma значение 1.f
43   Если (InRenderFrameSettings.IsPreviewRendering())
46     Записывает в Format значение FDisplayClusterViewportHelpers::GetPreviewDefaultPixelFormat()
```

<a id="sym-802013"></a>

## FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.cpp, строка 51 · function

```
FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings(const FDisplayClusterViewportResourceSettings & InBaseSettings,const FString InViewportId,const FIntPoint & InSize,const EPixelFormat InFormat,const EDisplayClusterViewportResourceSettingsFlags InResourceFlags,const int32 InNumMips)
```

AST · строки 51–67

```
52 Инициализирует — : ClusterNodeId(InBaseSettings.ClusterNodeId) , ViewportId(InViewportId) , Size(InSize) , Format((InFormat == PF_Unknown) ? InBaseSettings.Format : InFormat) , DisplayGamma(InBaseSettings.DisplayGamma) , NumMips(InNumMips) , ResourceFlags(InBaseSettings.ResourceFlags)
60 Вызывает EnumAddFlags(ResourceFlags, InResourceFlags)
63 Если (EnumHasAnyFlags(InResourceFlags, EDisplayClusterViewportResourceSettingsFlags::LinearColorSpace))
65   Записывает в DisplayGamma значение 1.0f
```

<a id="sym-802014"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 41 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportResourceSettingsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-802015"></a>

## FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 53 · prototype

```
FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings(const FDisplayClusterRenderFrameSettings & InRenderFrameSettings,class FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0803.md#sym-802012)

Комментарий исходника

```
Create default resource settings

@param InRenderFrameSettings - render frame settings used (preview or normal rendering, etc.)
@param InViewport - the window viewport interface (used display gamma, format, etc.)
```

<a id="sym-802016"></a>

## FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 63 · prototype

```
FDisplayClusterViewportResourceSettings::FDisplayClusterViewportResourceSettings(const FDisplayClusterViewportResourceSettings & InBaseSettings,const FString InViewportId,const FIntPoint & InSize,const EPixelFormat InFormat,const EDisplayClusterViewportResourceSettingsFlags InResourceFlags=EDisplayClusterViewportResourceSettingsFlags::None,const int32 InNumMips=1)
```

[Разбор связанной реализации](symbols-0803.md#sym-802013)

Комментарий исходника

```
Create a custom resource setting based on another one.

@param InBaseSettings  -  basic settings, if no values are defined, the values from them will be used.
@param InSize          - resource size
@param InFormat        - resource format
@param InResourceFlags - these flags determine what type of resource will be created.
@param InNumMips       - the number of mips that will be created. This value is only supported by a certain type of resource.
```

<a id="sym-802017"></a>

## FDisplayClusterViewportResourceSettings::IsResourceSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 67 · function

```
bool FDisplayClusterViewportResourceSettings::IsResourceSettingsEqual(const FDisplayClusterViewportResourceSettings & In) const
```

AST · строки 67–85

```
70 Если (EnumHasAnyFlags(ResourceFlags, EDisplayClusterViewportResourceSettingsFlags::PreviewTargetableTexture))
74   Если (In.ViewportId != ViewportId)
76     Возвращает false
80 Возвращает (In.Size == Size) && (In.Format == Format) && (In.ResourceFlags == ResourceFlags) && (In.DisplayGamma == DisplayGamma) && (In.NumMips == NumMips)
```

<a id="sym-802018"></a>

## FDisplayClusterViewportResourceSettings::IsClusterNodeNameEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 88 · function

```
bool FDisplayClusterViewportResourceSettings::IsClusterNodeNameEqual(const FDisplayClusterViewportResourceSettings & In) const
```

Результат определяет оператор == для левого операнда ClusterNodeId и правого операнда In.ClusterNodeId.

AST · строки 88–91

```
90 Возвращает ClusterNodeId == In.ClusterNodeId
```

<a id="sym-802019"></a>

## FDisplayClusterViewportResourceSettings::GetSizeXY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 94 · function

```
const FIntPoint & FDisplayClusterViewportResourceSettings::GetSizeXY() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Size
```

<a id="sym-802020"></a>

## FDisplayClusterViewportResourceSettings::GetSizeX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 100 · function

```
const int32 FDisplayClusterViewportResourceSettings::GetSizeX() const
```

AST · строки 100–103

```
102 Возвращает Size.X
```

<a id="sym-802021"></a>

## FDisplayClusterViewportResourceSettings::GetSizeY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 106 · function

```
const int32 FDisplayClusterViewportResourceSettings::GetSizeY() const
```

AST · строки 106–109

```
108 Возвращает Size.Y
```

<a id="sym-802022"></a>

## FDisplayClusterViewportResourceSettings::GetFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 112 · function

```
EPixelFormat FDisplayClusterViewportResourceSettings::GetFormat() const
```

AST · строки 112–115

```
114 Возвращает Format
```

<a id="sym-802023"></a>

## FDisplayClusterViewportResourceSettings::GetDisplayGamma

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 118 · function

```
float FDisplayClusterViewportResourceSettings::GetDisplayGamma() const
```

AST · строки 118–121

```
120 Возвращает DisplayGamma
```

<a id="sym-802024"></a>

## FDisplayClusterViewportResourceSettings::GetNumMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 124 · function

```
int32 FDisplayClusterViewportResourceSettings::GetNumMips() const
```

AST · строки 124–127

```
126 Возвращает NumMips
```

<a id="sym-802025"></a>

## FDisplayClusterViewportResourceSettings::GetResourceFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Viewport/Resource/DisplayClusterViewportResourceSettings.h, строка 130 · function

```
EDisplayClusterViewportResourceSettingsFlags FDisplayClusterViewportResourceSettings::GetResourceFlags() const
```

AST · строки 130–133

```
132 Возвращает ResourceFlags
```

<a id="sym-802026"></a>

## FDisplayClusterICVFXCameraCustomVersion::FDisplayClusterICVFXCameraCustomVersion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Version/DisplayClusterICVFXCameraCustomVersion.h, строка 26 · function

```
FDisplayClusterICVFXCameraCustomVersion::FDisplayClusterICVFXCameraCustomVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-802027"></a>

## UDisplayClusterBlueprint::UDisplayClusterBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 27 · prototype

```
UDisplayClusterBlueprint::UDisplayClusterBlueprint()
```

[Разбор связанной реализации](symbols-0798.md#sym-797778)

<a id="sym-802028"></a>

## UDisplayClusterBlueprint::SupportedByDefaultBlueprintFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 37 · function

```
bool UDisplayClusterBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-802029"></a>

## UDisplayClusterBlueprint::GetBlueprintClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 38 · prototype

```
UClass * UDisplayClusterBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797779)

<a id="sym-802030"></a>

## UDisplayClusterBlueprint::GetReparentingRules

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 39 · prototype

```
void UDisplayClusterBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797780)

<a id="sym-802031"></a>

## UDisplayClusterBlueprint::PreSave

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 44 · prototype

```
void UDisplayClusterBlueprint::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0798.md#sym-797784)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-802032"></a>

## UDisplayClusterBlueprint::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 45 · prototype

```
void UDisplayClusterBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0798.md#sym-797785)

<a id="sym-802033"></a>

## UDisplayClusterBlueprint::GetAssetRegistryTags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 46 · prototype

```
void UDisplayClusterBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797795)

<a id="sym-802034"></a>

## UDisplayClusterBlueprint::GetGeneratedClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 49 · prototype

```
class:UDisplayClusterBlueprintGeneratedClass * UDisplayClusterBlueprint::GetGeneratedClass() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797786)

<a id="sym-802035"></a>

## UDisplayClusterBlueprint::GetOrLoadConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 51 · prototype

```
UDisplayClusterConfigurationData * UDisplayClusterBlueprint::GetOrLoadConfig()
```

[Разбор связанной реализации](symbols-0798.md#sym-797787)

<a id="sym-802036"></a>

## UDisplayClusterBlueprint::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 52 · function

```
UDisplayClusterConfigurationData * UDisplayClusterBlueprint::GetConfig() const
```

AST · строки 52–52

```
52 Возвращает ConfigData
```

<a id="sym-802037"></a>

## UDisplayClusterBlueprint::SetConfigData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 61 · prototype

```
void UDisplayClusterBlueprint::SetConfigData(UDisplayClusterConfigurationData * InConfigData,bool bForceRecreate=false)
```

[Разбор связанной реализации](symbols-0798.md#sym-797788)

Комментарий исходника

```
Set the config data on the CDO and update the config file path.
When bForceRecreate is false this only updates the config path after initial creation.

@param InConfigData New config data to set. This will be a template for the CDO to use if being created initially or force recreated.
@param bForceRecreate Force recreate the config data on the CDO. This will break instance sync and only recommended for importing.
```

<a id="sym-802038"></a>

## UDisplayClusterBlueprint::GetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 63 · prototype

```
const FString & UDisplayClusterBlueprint::GetConfigPath() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797789)

<a id="sym-802039"></a>

## UDisplayClusterBlueprint::SetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 64 · prototype

```
void UDisplayClusterBlueprint::SetConfigPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0798.md#sym-797790)

<a id="sym-802040"></a>

## UDisplayClusterBlueprint::PrepareConfigForExport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 67 · prototype

```
void UDisplayClusterBlueprint::PrepareConfigForExport()
```

[Разбор связанной реализации](symbols-0798.md#sym-797791)

Комментарий исходника

```
Configure the config with needed blueprint data for an export.
```

<a id="sym-802041"></a>

## UDisplayClusterBlueprint::UpdateConfigExportProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 70 · prototype

```
void UDisplayClusterBlueprint::UpdateConfigExportProperty()
```

[Разбор связанной реализации](symbols-0798.md#sym-797781)

Комментарий исходника

```
** Updates the ConfigExport property. Called when saving the asset.
```

<a id="sym-802042"></a>

## UDisplayClusterBlueprint::UpdateSummaryProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 73 · prototype

```
void UDisplayClusterBlueprint::UpdateSummaryProperty()
```

[Разбор связанной реализации](symbols-0798.md#sym-797782)

Комментарий исходника

```
** Updates the Summary property. Called when saving the asset.
```

<a id="sym-802043"></a>

## UDisplayClusterBlueprint::GetObjectNameFromSCSNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 87 · prototype

```
FString UDisplayClusterBlueprint::GetObjectNameFromSCSNode(const UObject * const Object) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797792)

Комментарий исходника

```
Returns normal component name. We get component name from a SCS component template which has _GEN_VARIABLE postfix.
```

<a id="sym-802044"></a>

## UDisplayClusterBlueprint::GatherParentComponentsInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 90 · prototype

```
void UDisplayClusterBlueprint::GatherParentComponentsInfo(const USCS_Node * const InNode,TMap<UActorComponent *,FString> & OutParentsMap) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797793)

Комментарий исходника

```
Auxiliary recursive function that builds child-parentId components map
```

<a id="sym-802045"></a>

## UDisplayClusterBlueprint::CleanupConfigMaps

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprint.h, строка 93 · prototype

```
void UDisplayClusterBlueprint::CleanupConfigMaps(UDisplayClusterConfigurationData * Data) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797794)

Комментарий исходника

```
Auxiliary function to remove invalid pairs from the TMap containers in the config
```

<a id="sym-802046"></a>

## UDisplayClusterBlueprintGeneratedClass::UDisplayClusterBlueprintGeneratedClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintGeneratedClass.h, строка 13 · prototype

```
UDisplayClusterBlueprintGeneratedClass::UDisplayClusterBlueprintGeneratedClass()
```

[Разбор связанной реализации](symbols-0798.md#sym-797827)

<a id="sym-802047"></a>

## UDisplayClusterBlueprintLib::GetAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 33 · prototype

```
void UDisplayClusterBlueprintLib::GetAPI(TScriptInterface<IDisplayClusterBlueprintAPI> & OutAPI)
```

[Разбор связанной реализации](symbols-0798.md#sym-797828)

Комментарий исходника

```
[DEPRECATED] Return Display Cluster API interface.
```

<a id="sym-802048"></a>

## UDisplayClusterBlueprintLib::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 39 · prototype

```
EDisplayClusterOperationMode UDisplayClusterBlueprintLib::GetOperationMode()
```

[Разбор связанной реализации](symbols-0798.md#sym-797829)

Комментарий исходника

```
Returns current operation mode.
```

<a id="sym-802049"></a>

## UDisplayClusterBlueprintLib::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 43 · prototype

```
ADisplayClusterRootActor * UDisplayClusterBlueprintLib::GetRootActor()
```

[Разбор связанной реализации](symbols-0798.md#sym-797830)

Комментарий исходника

```
Returns currently active root actor.
```

<a id="sym-802050"></a>

## UDisplayClusterBlueprintLib::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 49 · prototype

```
FString UDisplayClusterBlueprintLib::GetNodeId()
```

[Разбор связанной реализации](symbols-0798.md#sym-797831)

Комментарий исходника

```
Returns Id of the current node in a cluster.
```

<a id="sym-802051"></a>

## UDisplayClusterBlueprintLib::GetActiveNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 53 · prototype

```
void UDisplayClusterBlueprintLib::GetActiveNodeIds(TArray<FString> & OutNodeIds)
```

[Разбор связанной реализации](symbols-0798.md#sym-797832)

Комментарий исходника

```
Returns List of the active nodes in the runtime cluster node in a cluster.
```

<a id="sym-802052"></a>

## UDisplayClusterBlueprintLib::GetActiveNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 57 · prototype

```
int32 UDisplayClusterBlueprintLib::GetActiveNodesAmount()
```

[Разбор связанной реализации](symbols-0798.md#sym-797833)

Комментарий исходника

```
Returns amount of active nodes in a cluster.
```

<a id="sym-802053"></a>

## UDisplayClusterBlueprintLib::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 61 · prototype

```
bool UDisplayClusterBlueprintLib::IsPrimary()
```

[Разбор связанной реализации](symbols-0798.md#sym-797834)

Комментарий исходника

```
Returns true if current node is a primary node in a cluster.
```

<a id="sym-802054"></a>

## UDisplayClusterBlueprintLib::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 65 · prototype

```
bool UDisplayClusterBlueprintLib::IsSecondary()
```

[Разбор связанной реализации](symbols-0798.md#sym-797835)

Комментарий исходника

```
Returns true if current node is a secondary node in a cluster.
```

<a id="sym-802055"></a>

## UDisplayClusterBlueprintLib::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 69 · prototype

```
bool UDisplayClusterBlueprintLib::IsBackup()
```

[Разбор связанной реализации](symbols-0798.md#sym-797836)

Комментарий исходника

```
Returns true if current node is a backup node in a cluster.
```

<a id="sym-802056"></a>

## UDisplayClusterBlueprintLib::HasClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 73 · prototype

```
bool UDisplayClusterBlueprintLib::HasClusterRole(EDisplayClusterNodeRole Role)
```

[Разбор связанной реализации](symbols-0798.md#sym-797837)

Комментарий исходника

```
Checks if the node has a specific role.
```

<a id="sym-802057"></a>

## UDisplayClusterBlueprintLib::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 77 · prototype

```
EDisplayClusterNodeRole UDisplayClusterBlueprintLib::GetClusterRole()
```

[Разбор связанной реализации](symbols-0798.md#sym-797838)

Комментарий исходника

```
Returns the role of the current cluster node.
```

<a id="sym-802058"></a>

## UDisplayClusterBlueprintLib::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 81 · prototype

```
void UDisplayClusterBlueprintLib::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

[Разбор связанной реализации](symbols-0798.md#sym-797839)

Комментарий исходника

```
Adds cluster event listener.
```

<a id="sym-802059"></a>

## UDisplayClusterBlueprintLib::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 85 · prototype

```
void UDisplayClusterBlueprintLib::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

[Разбор связанной реализации](symbols-0798.md#sym-797840)

Комментарий исходника

```
Removes cluster event listener.
```

<a id="sym-802060"></a>

## UDisplayClusterBlueprintLib::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 89 · prototype

```
void UDisplayClusterBlueprintLib::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797841)

Комментарий исходника

```
Emits JSON cluster event.
```

<a id="sym-802061"></a>

## UDisplayClusterBlueprintLib::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 93 · prototype

```
void UDisplayClusterBlueprintLib::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797842)

Комментарий исходника

```
Emits binary cluster event.
```

<a id="sym-802062"></a>

## UDisplayClusterBlueprintLib::SendClusterEventJsonTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 97 · prototype

```
void UDisplayClusterBlueprintLib::SendClusterEventJsonTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797843)

Комментарий исходника

```
Sends JSON cluster event to a specific target (may be outside of the cluster).
```

<a id="sym-802063"></a>

## UDisplayClusterBlueprintLib::SendClusterEventBinaryTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 101 · prototype

```
void UDisplayClusterBlueprintLib::SendClusterEventBinaryTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797844)

Комментарий исходника

```
Sends binary cluster event to a specific target (may be outside of the cluster).
```

<a id="sym-802064"></a>

## UDisplayClusterBlueprintLib::CreateLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 107 · prototype

```
ADisplayClusterLightCardActor * UDisplayClusterBlueprintLib::CreateLightCard(ADisplayClusterRootActor * RootActor)
```

[Разбор связанной реализации](symbols-0798.md#sym-797845)

Комментарий исходника

```
Create a new light card parented to the given nDisplay root actor.
```

<a id="sym-802065"></a>

## UDisplayClusterBlueprintLib::DuplicateLightCards

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 111 · prototype

```
void UDisplayClusterBlueprintLib::DuplicateLightCards(TArray<ADisplayClusterLightCardActor * > OriginalLightcards,TArray<ADisplayClusterLightCardActor * > & OutNewLightCards)
```

[Разбор связанной реализации](symbols-0798.md#sym-797846)

Комментарий исходника

```
Create duplicates of a list of existing light cards.
```

<a id="sym-802066"></a>

## UDisplayClusterBlueprintLib::FindLightCardsForRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 115 · prototype

```
void UDisplayClusterBlueprintLib::FindLightCardsForRootActor(const ADisplayClusterRootActor * RootActor,TSet<ADisplayClusterLightCardActor * > & OutLightCards)
```

[Разбор связанной реализации](symbols-0798.md#sym-797847)

Комментарий исходника

```
Gets a list of all light card actors on the level linked to the specified root actor.
```

<a id="sym-802067"></a>

## UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/DisplayClusterBlueprintLib.h, строка 119 · prototype

```
void UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor(const ADisplayClusterRootActor * RootActor,TSet<ADisplayClusterChromakeyCardActor * > & OutChromakeyCards)
```

[Разбор связанной реализации](symbols-0798.md#sym-797848)

Комментарий исходника

```
Gets a list of all chromakey card actors on the level linked to the specified root actor.
```

<a id="sym-802068"></a>

## IDisplayClusterBlueprintAPI::IsModuleInitialized

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 46 · prototype

```
bool IDisplayClusterBlueprintAPI::IsModuleInitialized() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802069"></a>

## IDisplayClusterBlueprintAPI::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 51 · prototype

```
EDisplayClusterOperationMode IDisplayClusterBlueprintAPI::GetOperationMode() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802070"></a>

## IDisplayClusterBlueprintAPI::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 57 · prototype

```
ADisplayClusterRootActor * IDisplayClusterBlueprintAPI::GetRootActor() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802071"></a>

## IDisplayClusterBlueprintAPI::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 64 · prototype

```
FString IDisplayClusterBlueprintAPI::GetNodeId() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802072"></a>

## IDisplayClusterBlueprintAPI::GetActiveNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 69 · prototype

```
void IDisplayClusterBlueprintAPI::GetActiveNodeIds(TArray<FString> & OutNodeIds) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802073"></a>

## IDisplayClusterBlueprintAPI::GetActiveNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 74 · prototype

```
int32 IDisplayClusterBlueprintAPI::GetActiveNodesAmount() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802074"></a>

## IDisplayClusterBlueprintAPI::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 79 · prototype

```
bool IDisplayClusterBlueprintAPI::IsPrimary() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802075"></a>

## IDisplayClusterBlueprintAPI::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 84 · prototype

```
bool IDisplayClusterBlueprintAPI::IsSecondary() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802076"></a>

## IDisplayClusterBlueprintAPI::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 89 · prototype

```
bool IDisplayClusterBlueprintAPI::IsBackup() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802077"></a>

## IDisplayClusterBlueprintAPI::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 94 · prototype

```
EDisplayClusterNodeRole IDisplayClusterBlueprintAPI::GetClusterRole() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802078"></a>

## IDisplayClusterBlueprintAPI::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 101 · prototype

```
void IDisplayClusterBlueprintAPI::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802079"></a>

## IDisplayClusterBlueprintAPI::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 106 · prototype

```
void IDisplayClusterBlueprintAPI::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802080"></a>

## IDisplayClusterBlueprintAPI::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 111 · prototype

```
void IDisplayClusterBlueprintAPI::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802081"></a>

## IDisplayClusterBlueprintAPI::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 116 · prototype

```
void IDisplayClusterBlueprintAPI::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802082"></a>

## IDisplayClusterBlueprintAPI::SendClusterEventJsonTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 121 · prototype

```
void IDisplayClusterBlueprintAPI::SendClusterEventJsonTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802083"></a>

## IDisplayClusterBlueprintAPI::SendClusterEventBinaryTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Blueprints/IDisplayClusterBlueprintAPI.h, строка 126 · prototype

```
void IDisplayClusterBlueprintAPI::SendClusterEventBinaryTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802084"></a>

## UE::nDisplay::Private::FCustomStateBase::FCustomStateBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 21 · prototype

```
UE::nDisplay::Private::FCustomStateBase::FCustomStateBase(const FName & UniqueName,const FName & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798098)

<a id="sym-802085"></a>

## UE::nDisplay::Private::FCustomStateBase::~FCustomStateBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 22 · prototype

```
UE::nDisplay::Private::FCustomStateBase::~FCustomStateBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802086"></a>

## UE::nDisplay::Private::FCustomStateBase::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 27 · prototype

```
FName UE::nDisplay::Private::FCustomStateBase::GetName() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798099)

Комментарий исходника

```
~ Begin IDisplayClusterCustomState
```

<a id="sym-802087"></a>

## UE::nDisplay::Private::FCustomStateBase::Lock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 28 · prototype

```
void UE::nDisplay::Private::FCustomStateBase::Lock() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798100)

<a id="sym-802088"></a>

## UE::nDisplay::Private::FCustomStateBase::Unlock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 29 · prototype

```
void UE::nDisplay::Private::FCustomStateBase::Unlock() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798101)

<a id="sym-802089"></a>

## UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 39 · prototype

```
void UE::nDisplay::Private::FCustomStateBase::ExecuteOnRenderThread(TUniqueFunction<void ()> FuncRT)
```

[Разбор связанной реализации](symbols-0799.md#sym-798102)

Комментарий исходника

```
Type-independent private implementation of render task scheduler.
The main idea of this function is to keep ENQUEUE_RENDER_COMMAND in the private
space, and therefore not introduce any new public dependencies on RenderCore.
```

<a id="sym-802090"></a>

## UE::nDisplay::Private::FCustomStateBase::GetClusterMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 44 · function

```
IDisplayClusterClusterManager * UE::nDisplay::Private::FCustomStateBase::GetClusterMgr() const
```

AST · строки 44–47

```
46 Возвращает ClusterMgr
```

<a id="sym-802091"></a>

## UE::nDisplay::Private::FCustomStateBase::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 50 · function

```
const FName & UE::nDisplay::Private::FCustomStateBase::GetNodeId() const
```

Границы Ctags · строки 50–53

```
52 Возвращает ClusterNodeId
```

<a id="sym-802092"></a>

## UE::nDisplay::Private::FCustomStateBase::GetCritSec

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 56 · function

```
FCriticalSection & UE::nDisplay::Private::FCustomStateBase::GetCritSec() const
```

Границы Ctags · строки 56–59

```
58 Возвращает *StateCS
```

<a id="sym-802093"></a>

## UE::nDisplay::Private::FCustomStateBase::GetCritSecRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 62 · function

```
TSharedRef<FCriticalSection> UE::nDisplay::Private::FCustomStateBase::GetCritSecRef() const
```

AST · строки 62–65

```
64 Возвращает StateCS
```

<a id="sym-802094"></a>

## UE::nDisplay::Private::TCustomStateData::TCustomStateData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 98 · function

```
UE::nDisplay::Private::TCustomStateData::TCustomStateData(const FName & InUniqueName,const FName & InNodeId,TArgs &&...Args)
```

AST · строки 98–104

```
99 Инициализирует — : FCustomStateBase(InUniqueName, InNodeId) , ClusterStatesData(MakeShared<TMap<FName, FCustomStateDataHolder<TDataType>>>())
103 Вызывает ClusterStatesData->Emplace(GetNodeId(), Forward<TArgs>(Args)...)
```

<a id="sym-802095"></a>

## UE::nDisplay::Private::TCustomStateData::~TCustomStateData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 106 · prototype

```
UE::nDisplay::Private::TCustomStateData::~TCustomStateData()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802096"></a>

## UE::nDisplay::Private::TCustomStateData::GetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 111 · function

```
const TDataType & UE::nDisplay::Private::TCustomStateData::GetData() const
```

Границы Ctags · строки 111–115

```
113 Объявляет — FScopeLock Lock(&GetCritSec());
114 Возвращает GetThreadData()
```

<a id="sym-802097"></a>

## UE::nDisplay::Private::TCustomStateData::SetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 120 · function

```
requires std::convertible_to<TValue,TDataType> void UE::nDisplay::Private::TCustomStateData::SetData(TValue && NewData)
```

AST · строки 120–127

```
122 Объявляет — FScopeLock Lock(&GetCritSec());
123 Если (IsSetDataAllowed())
125   Записывает в NextFrameData значение Forward<TValue>(NewData)
```

<a id="sym-802098"></a>

## UE::nDisplay::Private::TCustomStateData::IsSetDataAllowed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 132 · function

```
bool UE::nDisplay::Private::TCustomStateData::IsSetDataAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-802099"></a>

## UE::nDisplay::Private::TCustomStateData::GetThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 140 · function

```
TDataType & UE::nDisplay::Private::TCustomStateData::GetThreadData()
```

Границы Ctags · строки 140–143

```
142 Возвращает GetThreadDataImpl(ClusterStatesData->FindChecked(GetNodeId()))
```

<a id="sym-802100"></a>

## UE::nDisplay::Private::TCustomStateData::GetThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 146 · function

```
const TDataType & UE::nDisplay::Private::TCustomStateData::GetThreadData() const
```

Границы Ctags · строки 146–149

```
148 Возвращает GetThreadDataImpl(ClusterStatesData->FindChecked(GetNodeId()))
```

<a id="sym-802101"></a>

## UE::nDisplay::Private::TCustomStateData::GetThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 152 · function

```
TDataType & UE::nDisplay::Private::TCustomStateData::GetThreadData(const FName & NodeId,bool bCreateIfNotExists=false)
```

Границы Ctags · строки 152–156

```
154 Объявляет — FCustomStateDataHolder<TDataType>* const Found = bCreateIfNotExists ? &ClusterStatesData->FindOrAdd(NodeId) : ClusterStatesData->Find(NodeId);
155 Возвращает GetThreadDataImpl(Found ? *Found : ClusterStatesData->FindChecked(GetNodeId()))
```

<a id="sym-802102"></a>

## UE::nDisplay::Private::TCustomStateData::GetThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 159 · function

```
const TDataType & UE::nDisplay::Private::TCustomStateData::GetThreadData(const FName & NodeId) const
```

Границы Ctags · строки 159–163

```
161 Объявляет — const FCustomStateDataHolder<TDataType>* const Found = ClusterStatesData->Find(NodeId);
162 Возвращает GetThreadDataImpl(Found ? *Found : ClusterStatesData->FindChecked(GetNodeId()))
```

<a id="sym-802103"></a>

## UE::nDisplay::Private::TCustomStateData::GetNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 166 · function

```
TSet<FName> UE::nDisplay::Private::TCustomStateData::GetNodes() const
```

AST · строки 166–171

```
168 Объявляет — TSet<FName> NodeIds;
169 Вызывает ClusterStatesData->GetKeys(NodeIds)
170 Возвращает NodeIds
```

<a id="sym-802104"></a>

## UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_GT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 176 · function

```
void UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_GT()
```

AST · строки 176–182

```
178 Вызывает checkSlow(IsInGameThread())
181 Записывает в ClusterStatesData->FindChecked(GetNodeId()).Data значение NextFrameData
```

<a id="sym-802105"></a>

## UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_RT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 185 · function

```
void UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_RT()
```

AST · строки 185–205

```
187 Вызывает checkSlow(IsInGameThread())
190 Перебор — for (TPair<FName, FCustomStateDataHolder<TDataType>>& NodeStateData : *ClusterStatesData)
193   Вызывает ExecuteOnRenderThread( [ Data = ClusterStatesData, NodeId = NodeStateData.Key, Value = MoveTemp(NodeStateData.Value.Data), CritSecRef = GetCritSecRef() ]() mutable { FScopeLock Lock(&CritSecRef.Get()); Data->FindChecked(NodeId).DataRT = MoveTemp(Value); })
```

<a id="sym-802106"></a>

## UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_RT::__anon58494f850102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 200 · function

```
UE::nDisplay::Private::TCustomStateData::AdvanceFrameData_RT::__anon58494f850102()
```

Лямбда AST · строки 200–203

```
194 Захват лямбды — [ Data = ClusterStatesData, NodeId = NodeStateData.Key, Value = MoveTemp(NodeStateData.Value.Data), CritSecRef = GetCritSecRef() ]
201 Объявляет — FScopeLock Lock(&CritSecRef.Get());
202 Записывает в Data->FindChecked(NodeId).DataRT значение MoveTemp(Value)
```

<a id="sym-802107"></a>

## UE::nDisplay::Private::TCustomStateData::GetThreadDataImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 211 · function

```
auto & UE::nDisplay::Private::TCustomStateData::GetThreadDataImpl(THolderType & Holder)
```

Границы Ctags · строки 211–220

```
213 Если (IsInRenderingThread())
215   Возвращает Holder.DataRT
218 Вызывает checkfSlow(IsInGameThread(), TEXT("Accessed state data from AnyThread"))
219 Возвращает Holder.Data
```

<a id="sym-802108"></a>

## UE::nDisplay::Private::TCustomStateFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 262 · function

```
requires std::derived_from<TDataType,FCustomStateBase> TSharedPtr<TDataType> UE::nDisplay::Private::TCustomStateFactory::Create(const FName & InUniqueName,TArgs &&...Args)
```

AST · строки 262–300

```
265 Если (InUniqueName.IsNone())
267   Возвращает nullptr
271 Если (!IDisplayCluster::IsAvailable())
273   Возвращает nullptr
277 Объявляет — IDisplayClusterClusterManager* const ClusterMgr = IDisplayCluster::Get().GetClusterMgr();
278 Если (!ClusterMgr)
280   Возвращает nullptr
284 Объявляет — const bool bAlreadyExists = ClusterMgr->IsCustomStateRegistered(InUniqueName);
285 Если (bAlreadyExists)
287   Возвращает nullptr
291 Объявляет — TDataType* const NewInstance = new TDataType(InUniqueName, *ClusterMgr->GetNodeId(), Forward<TArgs>(Args)...);
292 Объявляет — TSharedPtr<TDataType> NewState = MakeShareable<TDataType>(NewInstance);
293 Объявляет — TSharedPtr<IDisplayClusterCustomState> NewStatePtr = StaticCastSharedPtr<IDisplayClusterCustomState>(NewState);
294 Если (!ClusterMgr->RegisterCustomState(InUniqueName, NewStatePtr))
296   Возвращает nullptr
299 Возвращает NewState
```

<a id="sym-802109"></a>

## UE::nDisplay::Private::TCustomStateTypeId::GetTypeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 317 · function

```
const FName & UE::nDisplay::Private::TCustomStateTypeId::GetTypeId()
```

Границы Ctags · строки 317–321

```
319 Объявляет — static const FName TypeId = GenerateTypeId();
320 Возвращает TypeId
```

<a id="sym-802110"></a>

## UE::nDisplay::Private::TCustomStateTypeId::GenerateTypeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 334 · function

```
FName UE::nDisplay::Private::TCustomStateTypeId::GenerateTypeId()
```

AST · строки 334–370

```
336 Ветка препроцессора — #if defined(_MSC_VER)
337   Объявляет — FString Signature(ANSI_TO_TCHAR(__FUNCSIG__));
338   Ветка препроцессора — #else
339     Объявляет — FString Signature(ANSI_TO_TCHAR(__PRETTY_FUNCTION__));
343 Объявляет — auto SubString = [&Signature](const FString& Left, const FString& Right) { const int32 FoundLeft = Signature.Find(Left, ESearchCase::CaseSensitive, ESearchDir::FromStart); const int32 FoundRight = Signature.Find(Right, ESearchCase::CaseSensitive, ESearchDir::FromEnd); checkSlow(FoundLeft != INDEX_NONE); checkSlow(FoundRight != INDEX_NONE); checkSlow(FoundRight > FoundLeft); if (FoundRight != INDEX_NONE) { Signature = Signature.Left(FoundRight); } if (FoundLeft != INDEX_NONE) { Signature = Signature.Right(Signature.Len() - (FoundLeft + Left.Len())); } Signature.TrimStartAndEndInline(); };
366 Вызывает SubString(TEXT("TCustomStateTypeId"), TEXT("::GenerateTypeId"))
367 Вызывает SubString(TEXT("<"), TEXT(">"))
369 Возвращает *Signature
```

<a id="sym-802111"></a>

## UE::nDisplay::Private::TCustomStateTypeId::GenerateTypeId::__anon58494f850202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateBase.h, строка 344 · function

```
UE::nDisplay::Private::TCustomStateTypeId::GenerateTypeId::__anon58494f850202(const FString& Left, const FString& Right)
```

Лямбда AST · строки 344–363

```
343 Захват лямбды — [&Signature]
345 Объявляет — const int32 FoundLeft = Signature.Find(Left, ESearchCase::CaseSensitive, ESearchDir::FromStart);
346 Объявляет — const int32 FoundRight = Signature.Find(Right, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
348 Вызывает checkSlow(FoundLeft != INDEX_NONE)
349 Вызывает checkSlow(FoundRight != INDEX_NONE)
350 Вызывает checkSlow(FoundRight > FoundLeft)
352 Если (FoundRight != INDEX_NONE)
354   Записывает в Signature значение Signature.Left(FoundRight)
357 Если (FoundLeft != INDEX_NONE)
359   Записывает в Signature значение Signature.Right(Signature.Len() - (FoundLeft + Left.Len()))
362 Вызывает Signature.TrimStartAndEndInline()
```

<a id="sym-802112"></a>

## TDistributedCustomState::TDistributedCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 161 · function

```
TDistributedCustomState::TDistributedCustomState(const FName & InUniqueName,const FName & InNodeId,TArgs &&...Args)
```

AST · строки 161–164

```
162 Инициализирует — : UE::nDisplay::Private::TCustomStateData<TDataType>(InUniqueName, InNodeId, Forward<TArgs>(Args)...) , UE::nDisplay::Private::TCustomStateFactory<TDistributedCustomState<TDataType>>()
164 Пустое тело функции.
```

<a id="sym-802113"></a>

## TDistributedCustomState::~TDistributedCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 168 · prototype

```
TDistributedCustomState::~TDistributedCustomState()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802114"></a>

## TDistributedCustomState::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 174 · function

```
FName TDistributedCustomState::GetType() const
```

AST · строки 174–177

```
176 Возвращает UE::nDisplay::Private::TCustomStateTypeId<ThisType>::GetTypeId()
```

<a id="sym-802115"></a>

## TDistributedCustomState::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 179 · function

```
void TDistributedCustomState::Serialize(FArchive & Ar)
```

AST · строки 179–184

```
181 Вызывает checkSlow(IsInGameThread())
182 Объявляет — FScopeLock Lock(&GetCritSec());
183 Операция — Ar << GetThreadData()
```

<a id="sym-802116"></a>

## TDistributedCustomState::AdvanceFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 186 · function

```
void TDistributedCustomState::AdvanceFrame()
```

AST · строки 186–197

```
188 Вызывает checkSlow(IsInGameThread())
189 Объявляет — FScopeLock Lock(&GetCritSec());
192 Вызывает AdvanceFrameData_RT()
196 Вызывает AdvanceFrameData_GT()
```

<a id="sym-802117"></a>

## TDistributedCustomState::HasCustomUpstreamConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 199 · function

```
bool TDistributedCustomState::HasCustomUpstreamConfiguration() const
```

AST · строки 199–203

```
201 Объявляет — FScopeLock Lock(&GetCritSec());
202 Возвращает bUseCustomUpstreamConfiguration
```

<a id="sym-802118"></a>

## TDistributedCustomState::GetUpstreams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 205 · function

```
TSet<FName> TDistributedCustomState::GetUpstreams() const
```

AST · строки 205–209

```
207 Объявляет — FScopeLock Lock(&GetCritSec());
208 Возвращает UpstreamNodes
```

<a id="sym-802119"></a>

## TDistributedCustomState::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 211 · function

```
void TDistributedCustomState::Update(const TMap<FName,TArray<uint8>> & ClusterStates)
```

AST · строки 211–231

```
213 Вызывает checkSlow(IsInGameThread())
216 Если (ClusterStates.Num() <= 0)
218   Завершает вызов без значения
221 Объявляет — FScopeLock Lock(&GetCritSec());
224 Перебор — for (const TPair<FName, TArray<uint8>>& NodeState : ClusterStates)
226   Объявляет — FMemoryReader DataReader(NodeState.Value);
228   Объявляет — constexpr bool bShouldCreateIfNotExists = true;
229   Операция — DataReader << GetThreadData(NodeState.Key, bShouldCreateIfNotExists)
```

<a id="sym-802120"></a>

## TDistributedCustomState::GetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 238 · function

```
const TDataType & TDistributedCustomState::GetData(const FName & NodeId) const
```

Границы Ctags · строки 238–242

```
240 Объявляет — FScopeLock Lock(&GetCritSec());
241 Возвращает GetThreadData(NodeId)
```

<a id="sym-802121"></a>

## TDistributedCustomState::GetAvailableNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 245 · function

```
TSet<FName> TDistributedCustomState::GetAvailableNodes() const
```

Возвращает результат GetNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает GetNodes()
```

<a id="sym-802122"></a>

## TDistributedCustomState::SetCustomUpstreamsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 253 · function

```
void TDistributedCustomState::SetCustomUpstreamsEnabled(bool bEnabled)
```

AST · строки 253–257

```
255 Объявляет — FScopeLock Lock(&GetCritSec());
256 Записывает в bUseCustomUpstreamConfiguration значение bEnabled
```

<a id="sym-802123"></a>

## TDistributedCustomState::SetUpstreams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateDistributed.h, строка 264 · function

```
void TDistributedCustomState::SetUpstreams(const TSet<FName> & NewUpstreamNodes)
```

AST · строки 264–268

```
266 Объявляет — FScopeLock Lock(&GetCritSec());
267 Записывает в UpstreamNodes значение NewUpstreamNodes
```

<a id="sym-802124"></a>

## TSharedCustomState::TSharedCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 129 · function

```
TSharedCustomState::TSharedCustomState(const FName & InUniqueName,const FName & InNodeId,TArgs &&...Args)
```

AST · строки 129–132

```
130 Инициализирует — : UE::nDisplay::Private::TCustomStateData<TDataType>(InUniqueName, InNodeId, Forward<TArgs>(Args)...) , UE::nDisplay::Private::TCustomStateFactory<TSharedCustomState<TDataType>>()
132 Пустое тело функции.
```

<a id="sym-802125"></a>

## TSharedCustomState::~TSharedCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 136 · prototype

```
TSharedCustomState::~TSharedCustomState()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802126"></a>

## TSharedCustomState::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 142 · function

```
FName TSharedCustomState::GetType() const
```

AST · строки 142–145

```
144 Возвращает UE::nDisplay::Private::TCustomStateTypeId<ThisType>::GetTypeId()
```

<a id="sym-802127"></a>

## TSharedCustomState::ShouldPropagate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 147 · function

```
bool TSharedCustomState::ShouldPropagate() const
```

AST · строки 147–151

```
150 Возвращает GetClusterMgr() ? GetClusterMgr()->IsPrimary() : false
```

<a id="sym-802128"></a>

## TSharedCustomState::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 153 · function

```
void TSharedCustomState::Serialize(FArchive & Ar)
```

AST · строки 153–158

```
155 Вызывает checkSlow(IsInGameThread())
156 Объявляет — FScopeLock Lock(&GetCritSec());
157 Операция — Ar << GetThreadData()
```

<a id="sym-802129"></a>

## TSharedCustomState::AdvanceFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 160 · function

```
void TSharedCustomState::AdvanceFrame()
```

AST · строки 160–174

```
162 Вызывает checkSlow(IsInGameThread())
163 Объявляет — FScopeLock Lock(&GetCritSec());
166 Вызывает AdvanceFrameData_RT()
170 Если (GetClusterMgr() && GetClusterMgr()->IsPrimary())
172   Вызывает AdvanceFrameData_GT()
```

<a id="sym-802130"></a>

## TSharedCustomState::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 176 · function

```
void TSharedCustomState::Update(const TMap<FName,TArray<uint8>> & ClusterStates)
```

AST · строки 176–188

```
178 Объявляет — FScopeLock Lock(&GetCritSec());
182 Если (ClusterStates.Num() > 0)
184   Объявляет — auto It = ClusterStates.CreateConstIterator();
185   Объявляет — FMemoryReader DataReader(It.Value());
186   Операция — DataReader << GetThreadData()
```

<a id="sym-802131"></a>

## TSharedCustomState::IsSetDataAllowed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/DisplayClusterCustomStateShared.h, строка 194 · function

```
bool TSharedCustomState::IsSetDataAllowed() const
```

AST · строки 194–198

```
197 Возвращает GetClusterMgr() && GetClusterMgr()->IsPrimary()
```

<a id="sym-802132"></a>

## IDisplayClusterCustomState::~IDisplayClusterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 17 · prototype

```
IDisplayClusterCustomState::~IDisplayClusterCustomState()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802133"></a>

## IDisplayClusterCustomState::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 26 · prototype

```
FName IDisplayClusterCustomState::GetName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802134"></a>

## IDisplayClusterCustomState::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 39 · function

```
FName IDisplayClusterCustomState::GetType() const
```

AST · строки 39–42

```
41 Возвращает NAME_None
```

<a id="sym-802135"></a>

## IDisplayClusterCustomState::ShouldPropagate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 49 · function

```
bool IDisplayClusterCustomState::ShouldPropagate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-802136"></a>

## IDisplayClusterCustomState::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 61 · prototype

```
void IDisplayClusterCustomState::Serialize(FArchive & Ar)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802137"></a>

## IDisplayClusterCustomState::HasCustomUpstreamConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 69 · function

```
bool IDisplayClusterCustomState::HasCustomUpstreamConfiguration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-802138"></a>

## IDisplayClusterCustomState::GetUpstreams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 81 · function

```
TSet<FName> IDisplayClusterCustomState::GetUpstreams() const
```

AST · строки 81–84

```
83 Возвращает { }
```

<a id="sym-802139"></a>

## IDisplayClusterCustomState::AdvanceFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 89 · function

```
void IDisplayClusterCustomState::AdvanceFrame()
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-802140"></a>

## IDisplayClusterCustomState::Update

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 100 · prototype

```
void IDisplayClusterCustomState::Update(const TMap<FName,TArray<uint8>> & ClusterStates)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802141"></a>

## IDisplayClusterCustomState::Lock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 105 · prototype

```
void IDisplayClusterCustomState::Lock() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802142"></a>

## IDisplayClusterCustomState::Unlock

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/CustomStates/IDisplayClusterCustomState.h, строка 110 · prototype

```
void IDisplayClusterCustomState::Unlock() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802143"></a>

## FDisplayClusterClusterEventBase::FDisplayClusterClusterEventBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 24 · function

```
FDisplayClusterClusterEventBase::FDisplayClusterClusterEventBase()
```

AST · строки 24–27

```
25 Инициализирует — : bIsSystemEvent(false) , bShouldDiscardOnRepeat(true)
27 Пустое тело функции.
```

<a id="sym-802144"></a>

## FDisplayClusterClusterEventBase::~FDisplayClusterClusterEventBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 29 · prototype

```
FDisplayClusterClusterEventBase::~FDisplayClusterClusterEventBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802145"></a>

## FDisplayClusterClusterEventBase::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 44 · prototype

```
void FDisplayClusterClusterEventBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798114)

Комментарий исходника

```
Serialization
```

<a id="sym-802146"></a>

## FDisplayClusterClusterEventJson::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 80 · prototype

```
void FDisplayClusterClusterEventJson::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798115)

Комментарий исходника

```
Serialization
```

<a id="sym-802147"></a>

## operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FDisplayClusterClusterEventJson & Instance)
```

Границы Ctags · строки 83–87

```
85 Вызывает Instance.Serialize(Ar)
86 Возвращает Ar
```

<a id="sym-802148"></a>

## FDisplayClusterClusterEventJson::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 90 · prototype

```
FString FDisplayClusterClusterEventJson::ToString(bool bWithParams=false) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798116)

Комментарий исходника

```
String based representation
```

<a id="sym-802149"></a>

## FDisplayClusterClusterEventJson::SerializeToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 95 · function

```
FString FDisplayClusterClusterEventJson::SerializeToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FString()
```

<a id="sym-802150"></a>

## FDisplayClusterClusterEventJson::DeserializeFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 101 · function

```
bool FDisplayClusterClusterEventJson::DeserializeFromString(const FString & Arch)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-802151"></a>

## FDisplayClusterClusterEventBinary::SerializeToByteArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 130 · prototype

```
void FDisplayClusterClusterEventBinary::SerializeToByteArray(TArray<uint8> & Arch) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798117)

Комментарий исходника

```
Raw serialization
```

<a id="sym-802152"></a>

## FDisplayClusterClusterEventBinary::DeserializeFromByteArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 133 · prototype

```
bool FDisplayClusterClusterEventBinary::DeserializeFromByteArray(const TArray<uint8> & Arch)
```

[Разбор связанной реализации](symbols-0799.md#sym-798118)

Комментарий исходника

```
Raw deserialization
```

<a id="sym-802153"></a>

## FDisplayClusterClusterEventBinary::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 136 · prototype

```
void FDisplayClusterClusterEventBinary::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798119)

Комментарий исходника

```
Serialization
```

<a id="sym-802154"></a>

## operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterClusterEvent.h, строка 139 · function

```
FArchive & operator <<(FArchive & Ar,FDisplayClusterClusterEventBinary & Instance)
```

Границы Ctags · строки 139–143

```
141 Вызывает Instance.Serialize(Ar)
142 Возвращает Ar
```

<a id="sym-802155"></a>

## FDisplayClusterNetDriverHelper::GetNumberOfClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 24 · prototype

```
int32 FDisplayClusterNetDriverHelper::GetNumberOfClusterNodes() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798306)

Комментарий исходника

```
Returns number of nodes in current cluster
```

<a id="sym-802156"></a>

## FDisplayClusterNetDriverHelper::GetPrimaryNodeAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 27 · prototype

```
FString FDisplayClusterNetDriverHelper::GetPrimaryNodeAddress()
```

[Разбор связанной реализации](symbols-0799.md#sym-798307)

Комментарий исходника

```
Returns primary node IP address of current cluster
```

<a id="sym-802157"></a>

## FDisplayClusterNetDriverHelper::RegisterClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 34 · prototype

```
bool FDisplayClusterNetDriverHelper::RegisterClusterEventsBinaryClient(uint32СlusterId,const FString & ClientAddress,uint16 ClientPort)
```

Комментарий исходника

```
Creates and stores nDisplay cluster events client using cluster id and primary node parameters
 @param СlusterId unique identifier of cluster
 @param ClientAddress primary node IP address
 @param ClientPort primary node port
```

<a id="sym-802158"></a>

## FDisplayClusterNetDriverHelper::RemoveClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 39 · prototype

```
bool FDisplayClusterNetDriverHelper::RemoveClusterEventsBinaryClient(uint32СlusterId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798309)

Комментарий исходника

```
Removes cluster event client for ClusterId
 @param СlusterId unique identifier of cluster
```

<a id="sym-802159"></a>

## FDisplayClusterNetDriverHelper::HasClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 44 · prototype

```
bool FDisplayClusterNetDriverHelper::HasClient(uint32 ClusterId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798310)

Комментарий исходника

```
Checks if nDisplay cluster events client registered for specified cluster
 @param СlusterId unique identifier of cluster
```

<a id="sym-802160"></a>

## FDisplayClusterNetDriverHelper::GetRequiredArguments

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 49 · prototype

```
bool FDisplayClusterNetDriverHelper::GetRequiredArguments(const FURL & URL,const TCHAR * & OutClusterId,const TCHAR * & OutPrimaryNodeId,const TCHAR * & OutPrimaryNodePort,const TCHAR * & OutClusterNodesNum)
```

[Разбор связанной реализации](symbols-0799.md#sym-798311)

Комментарий исходника

```
Checks if URL has all required arguments for DisplayClusterNetDriver
 @param URL Url to check
```

<a id="sym-802161"></a>

## FDisplayClusterNetDriverHelper::SendCommandToCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 55 · prototype

```
bool FDisplayClusterNetDriverHelper::SendCommandToCluster(uint32СlusterId,const FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent)
```

Комментарий исходника

```
Sends command to nDisplay cluster specified by id
 @param СlusterId identifier of cluster
 @param NetworkDriverSyncEvent cluster event binary data
```

<a id="sym-802162"></a>

## FDisplayClusterNetDriverHelper::SendCommandToAllClusters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/DisplayClusterNetDriverHelper.h, строка 60 · prototype

```
void FDisplayClusterNetDriverHelper::SendCommandToAllClusters(const FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798313)

Комментарий исходника

```
Sends command to all nDisplay clusters stored by RegisterClusterEventsBinaryClient 
 @param NetworkDriverSyncEvent cluster event binary data
```

<a id="sym-802163"></a>

## UDisplayClusterClusterEventListener::UDisplayClusterClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterEventListener.h, строка 19 · function

```
UDisplayClusterClusterEventListener::UDisplayClusterClusterEventListener(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–21

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-802164"></a>

## IDisplayClusterClusterEventListener::OnClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterEventListener.h, строка 35 · prototype

```
void IDisplayClusterClusterEventListener::OnClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

Явное объявление · строки 35–35

```
35 Объявляет событие IDisplayClusterClusterEventListener::OnClusterEventJson для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-802165"></a>

## IDisplayClusterClusterEventListener::OnClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterEventListener.h, строка 39 · prototype

```
void IDisplayClusterClusterEventListener::OnClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

Явное объявление · строки 39–39

```
39 Объявляет событие IDisplayClusterClusterEventListener::OnClusterEventBinary для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-802166"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnClusterEventJson,const FDisplayClusterClusterEventJson &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterEventJson,const FDisplayClusterClusterEventJson &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-802167"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnClusterEventBinary,const FDisplayClusterClusterEventBinary &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClusterEventBinary,const FDisplayClusterClusterEventBinary &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-802168"></a>

## IDisplayClusterClusterManager::~IDisplayClusterClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 34 · prototype

```
IDisplayClusterClusterManager::~IDisplayClusterClusterManager()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802169"></a>

## IDisplayClusterClusterManager::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 38 · prototype

```
bool IDisplayClusterClusterManager::IsPrimary() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802170"></a>

## IDisplayClusterClusterManager::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 40 · prototype

```
bool IDisplayClusterClusterManager::IsSecondary() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802171"></a>

## IDisplayClusterClusterManager::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 42 · prototype

```
bool IDisplayClusterClusterManager::IsBackup() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802172"></a>

## IDisplayClusterClusterManager::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 44 · prototype

```
EDisplayClusterNodeRole IDisplayClusterClusterManager::GetClusterRole() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802173"></a>

## IDisplayClusterClusterManager::HasClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 46 · prototype

```
bool IDisplayClusterClusterManager::HasClusterRole(EDisplayClusterNodeRole Role) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802174"></a>

## IDisplayClusterClusterManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 49 · prototype

```
FString IDisplayClusterClusterManager::GetPrimaryNodeId() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802175"></a>

## IDisplayClusterClusterManager::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 52 · prototype

```
FString IDisplayClusterClusterManager::GetNodeId() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802176"></a>

## IDisplayClusterClusterManager::GetNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 54 · prototype

```
uint32 IDisplayClusterClusterManager::GetNodesAmount() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802177"></a>

## IDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 56 · prototype

```
void IDisplayClusterClusterManager::GetNodeIds(TArray<FString> & OutNodeIds) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802178"></a>

## IDisplayClusterClusterManager::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 58 · prototype

```
void IDisplayClusterClusterManager::GetNodeIds(TSet<FString> & OutNodeIds) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802179"></a>

## IDisplayClusterClusterManager::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 61 · prototype

```
bool IDisplayClusterClusterManager::DropClusterNode(const FString & NodeId)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802180"></a>

## IDisplayClusterClusterManager::RegisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 64 · prototype

```
void IDisplayClusterClusterManager::RegisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj,EDisplayClusterSyncGroup SyncGroup)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802181"></a>

## IDisplayClusterClusterManager::UnregisterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 66 · prototype

```
void IDisplayClusterClusterManager::UnregisterSyncObject(IDisplayClusterClusterSyncObject * SyncObj)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802182"></a>

## IDisplayClusterClusterManager::RegisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 76 · prototype

```
bool IDisplayClusterClusterManager::RegisterCustomState(const FName & UniqueStateName,TSharedPtr<IDisplayClusterCustomState> & StateVariable)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802183"></a>

## IDisplayClusterClusterManager::UnregisterCustomState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 85 · prototype

```
bool IDisplayClusterClusterManager::UnregisterCustomState(const FName & UniqueStateName)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802184"></a>

## IDisplayClusterClusterManager::GetRegisteredCustomStateNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 92 · prototype

```
TSet<FName> IDisplayClusterClusterManager::GetRegisteredCustomStateNames() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802185"></a>

## IDisplayClusterClusterManager::IsCustomStateRegistered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 99 · prototype

```
bool IDisplayClusterClusterManager::IsCustomStateRegistered(const FName & UniqueStateName) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802186"></a>

## IDisplayClusterClusterManager::CreateGenericBarriersClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 103 · prototype

```
TSharedRef<IDisplayClusterGenericBarriersClient> IDisplayClusterClusterManager::CreateGenericBarriersClient()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802187"></a>

## IDisplayClusterClusterManager::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 111 · prototype

```
void IDisplayClusterClusterManager::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802188"></a>

## IDisplayClusterClusterManager::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 114 · prototype

```
void IDisplayClusterClusterManager::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802189"></a>

## IDisplayClusterClusterManager::AddClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 117 · prototype

```
void IDisplayClusterClusterManager::AddClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802190"></a>

## IDisplayClusterClusterManager::RemoveClusterEventJsonListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 120 · prototype

```
void IDisplayClusterClusterManager::RemoveClusterEventJsonListener(const FOnClusterEventJsonListener & Listener)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802191"></a>

## IDisplayClusterClusterManager::AddClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 123 · prototype

```
void IDisplayClusterClusterManager::AddClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802192"></a>

## IDisplayClusterClusterManager::RemoveClusterEventBinaryListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 126 · prototype

```
void IDisplayClusterClusterManager::RemoveClusterEventBinaryListener(const FOnClusterEventBinaryListener & Listener)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802193"></a>

## IDisplayClusterClusterManager::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 129 · prototype

```
void IDisplayClusterClusterManager::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802194"></a>

## IDisplayClusterClusterManager::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 132 · prototype

```
void IDisplayClusterClusterManager::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802195"></a>

## IDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 135 · prototype

```
void IDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802196"></a>

## IDisplayClusterClusterManager::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 138 · prototype

```
void IDisplayClusterClusterManager::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802197"></a>

## IDisplayClusterClusterManager::CreateGenericBarriersClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterManager.h, строка 143 · function

```
TUniquePtr<IDisplayClusterGenericBarriersClient> IDisplayClusterClusterManager::CreateGenericBarriersClient(const FString & ClientName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 143–146

```
145 Возвращает nullptr
```

<a id="sym-802198"></a>

## IDisplayClusterClusterSyncObject::~IDisplayClusterClusterSyncObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterSyncObject.h, строка 18 · prototype

```
IDisplayClusterClusterSyncObject::~IDisplayClusterClusterSyncObject()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802199"></a>

## IDisplayClusterClusterSyncObject::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterSyncObject.h, строка 23 · prototype

```
bool IDisplayClusterClusterSyncObject::IsActive() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802200"></a>

## IDisplayClusterClusterSyncObject::GetSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterSyncObject.h, строка 26 · prototype

```
FString IDisplayClusterClusterSyncObject::GetSyncId() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802201"></a>

## IDisplayClusterClusterSyncObject::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterSyncObject.h, строка 29 · function

```
bool IDisplayClusterClusterSyncObject::IsDirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-802202"></a>

## IDisplayClusterClusterSyncObject::ClearDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterClusterSyncObject.h, строка 35 · function

```
void IDisplayClusterClusterSyncObject::ClearDirty()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-802203"></a>

## IDisplayClusterGenericBarriersClient::~IDisplayClusterGenericBarriersClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 34 · prototype

```
IDisplayClusterGenericBarriersClient::~IDisplayClusterGenericBarriersClient()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802204"></a>

## IDisplayClusterGenericBarriersClient::DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 39 · prototype

```
IDisplayClusterGenericBarriersClient::DECLARE_DELEGATE_OneParam(FOnGenericBarrierSynchronizationDelegate,FGenericBarrierSynchronizationDelegateData &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGenericBarrierSynchronizationDelegate,FGenericBarrierSynchronizationDelegateData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-802205"></a>

## IDisplayClusterGenericBarriersClient::DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 42 · prototype

```
IDisplayClusterGenericBarriersClient::DECLARE_DELEGATE_OneParam(FOnGenericBarrierTimeoutDelegate,const TSet<FString> &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGenericBarrierTimeoutDelegate,const TSet<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-802206"></a>

## IDisplayClusterGenericBarriersClient::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 55 · prototype

```
bool IDisplayClusterGenericBarriersClient::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802207"></a>

## IDisplayClusterGenericBarriersClient::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 64 · prototype

```
bool IDisplayClusterGenericBarriersClient::WaitUntilBarrierIsCreated(const FString & BarrierId)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802208"></a>

## IDisplayClusterGenericBarriersClient::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 73 · prototype

```
bool IDisplayClusterGenericBarriersClient::IsBarrierAvailable(const FString & BarrierId)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802209"></a>

## IDisplayClusterGenericBarriersClient::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 82 · prototype

```
bool IDisplayClusterGenericBarriersClient::ReleaseBarrier(const FString & BarrierId)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802210"></a>

## IDisplayClusterGenericBarriersClient::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 92 · prototype

```
bool IDisplayClusterGenericBarriersClient::Synchronize(const FString & BarrierId,const FString & CallerId)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802211"></a>

## IDisplayClusterGenericBarriersClient::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 104 · prototype

```
bool IDisplayClusterGenericBarriersClient::Synchronize(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802212"></a>

## IDisplayClusterGenericBarriersClient::GetBarrierSyncDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 115 · prototype

```
FOnGenericBarrierSynchronizationDelegate * IDisplayClusterGenericBarriersClient::GetBarrierSyncDelegate(const FString & BarrierId)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802213"></a>

## IDisplayClusterGenericBarriersClient::GetBarrierTimeoutDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 124 · prototype

```
FOnGenericBarrierTimeoutDelegate * IDisplayClusterGenericBarriersClient::GetBarrierTimeoutDelegate(const FString & BarrierId)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802214"></a>

## IDisplayClusterGenericBarriersClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 129 · function

```
bool IDisplayClusterGenericBarriersClient::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-802215"></a>

## IDisplayClusterGenericBarriersClient::Disconnect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 135 · function

```
void IDisplayClusterGenericBarriersClient::Disconnect()
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-802216"></a>

## IDisplayClusterGenericBarriersClient::IsConnected

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 140 · function

```
bool IDisplayClusterGenericBarriersClient::IsConnected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–143

```
142 Возвращает true
```

<a id="sym-802217"></a>

## IDisplayClusterGenericBarriersClient::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 146 · function

```
FString IDisplayClusterGenericBarriersClient::GetName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FString()
```

<a id="sym-802218"></a>

## IDisplayClusterGenericBarriersClient::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 152 · function

```
bool IDisplayClusterGenericBarriersClient::CreateBarrier(const FString & BarrierId,const TArray<FString> & UniqueThreadMarkers,uint32 Timeout)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-802219"></a>

## FDisplayClusterGenericBarriersClientDeleter::operator ()

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Cluster/IDisplayClusterGenericBarriersClient.h, строка 161 · function

```
void FDisplayClusterGenericBarriersClientDeleter::operator ()(void *)
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-802220"></a>

## UDisplayClusterCameraComponent::UDisplayClusterCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 65 · prototype

```
UDisplayClusterCameraComponent::UDisplayClusterCameraComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0799.md#sym-798902)

<a id="sym-802221"></a>

## UDisplayClusterCameraComponent::GetDesiredView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 74 · function

```
void UDisplayClusterCameraComponent::GetDesiredView(FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-802222"></a>

## UDisplayClusterCameraComponent::GetDesiredView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 83 · prototype

```
void UDisplayClusterCameraComponent::GetDesiredView(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798908)

Комментарий исходника

```
Return ViewPoint for this component
If the component logic supports postprocess, it will also be in the ViewInfo structure.

@param InOutViewInfo - ViewInfo data
@param OutCustomNearClippingPlane - Custom NCP, or a value less than zero if not defined.
```

<a id="sym-802223"></a>

## UDisplayClusterCameraComponent::GetEyePosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 86 · prototype

```
void UDisplayClusterCameraComponent::GetEyePosition(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FVector & OutViewLocation,FRotator & OutViewRotation)
```

[Разбор связанной реализации](symbols-0799.md#sym-798909)

Комментарий исходника

```
Returns the position of the observer's eyes in the Stage.
```

<a id="sym-802224"></a>

## UDisplayClusterCameraComponent::ShouldUseEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 91 · function

```
bool UDisplayClusterCameraComponent::ShouldUseEntireClusterViewports(IDisplayClusterViewportManager * InViewportManager) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-802225"></a>

## UDisplayClusterCameraComponent::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 100 · function

```
IDisplayClusterWarpPolicy * UDisplayClusterCameraComponent::GetWarpPolicy(IDisplayClusterViewportManager * InViewportManager)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–103

```
102 Возвращает nullptr
```

<a id="sym-802226"></a>

## UDisplayClusterCameraComponent::GetDisplayDeviceMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 113 · function

```
TObjectPtr<UMaterial> UDisplayClusterCameraComponent::GetDisplayDeviceMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–116

```
115 Возвращает nullptr
```

<a id="sym-802227"></a>

## UDisplayClusterCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 126 · function

```
void UDisplayClusterCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 126–127

```
127 Пустое тело функции.
```

<a id="sym-802228"></a>

## UDisplayClusterCameraComponent::ApplyViewPointComponentPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 134 · prototype

```
void UDisplayClusterCameraComponent::ApplyViewPointComponentPostProcessesToViewport(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0799.md#sym-798903)

Комментарий исходника

```
Apply the ViewPoint component's post-processes to the viewport.
(Outer viewport camera)

@param InViewport - viewport to be configured.
```

<a id="sym-802229"></a>

## UDisplayClusterCameraComponent::GetTargetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 140 · prototype

```
UCameraComponent * UDisplayClusterCameraComponent::GetTargetCameraComponent(const IDisplayClusterViewportConfiguration & InViewportConfiguration) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798904)

Комментарий исходника

```
Return a reference to the Camera component, which is used for Outer viewports.

return nullptr if the camera is not in use.
```

<a id="sym-802230"></a>

## UDisplayClusterCameraComponent::IsViewPointOverrideCameraPosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 143 · prototype

```
bool UDisplayClusterCameraComponent::IsViewPointOverrideCameraPosition() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798906)

Комментарий исходника

```
Returns true if the given viewpoint position should be used as a camera position.
```

<a id="sym-802231"></a>

## UDisplayClusterCameraComponent::CanOverrideEyePosition

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 146 · prototype

```
bool UDisplayClusterCameraComponent::CanOverrideEyePosition() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798905)

Комментарий исходника

```
Returns true if the eye position (ViewPoint) inside the DCRa can be overriden.
```

<a id="sym-802232"></a>

## UDisplayClusterCameraComponent::ShouldFollowCameraLocation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 149 · prototype

```
bool UDisplayClusterCameraComponent::ShouldFollowCameraLocation() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798919)

Комментарий исходника

```
Returns true if ViewPoint should use the camera position instead of the DCRA position when transforming.
```

<a id="sym-802233"></a>

## UDisplayClusterCameraComponent::GetTargetCameraDesiredViewInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 153 · prototype

```
bool UDisplayClusterCameraComponent::GetTargetCameraDesiredViewInternal(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798907)

Комментарий исходника

```
Get view from the referenced camera.
```

<a id="sym-802234"></a>

## UDisplayClusterCameraComponent::GetEditorPreviewInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 156 · prototype

```
bool UDisplayClusterCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0799.md#sym-798923)

<a id="sym-802235"></a>

## UDisplayClusterCameraComponent::GetCustomEditorPreviewWidget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 157 · prototype

```
TSharedPtr<SWidget> UDisplayClusterCameraComponent::GetCustomEditorPreviewWidget()
```

[Разбор связанной реализации](symbols-0799.md#sym-798924)

<a id="sym-802236"></a>

## UDisplayClusterCameraComponent::GetInterpupillaryDistance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 167 · function

```
float UDisplayClusterCameraComponent::GetInterpupillaryDistance() const
```

AST · строки 167–170

```
169 Возвращает InterpupillaryDistance
```

<a id="sym-802237"></a>

## UDisplayClusterCameraComponent::SetInterpupillaryDistance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 178 · function

```
void UDisplayClusterCameraComponent::SetInterpupillaryDistance(float Distance)
```

Выполняет присваивание InterpupillaryDistance из Distance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в InterpupillaryDistance значение Distance
```

<a id="sym-802238"></a>

## UDisplayClusterCameraComponent::GetSwapEyes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 189 · function

```
bool UDisplayClusterCameraComponent::GetSwapEyes() const
```

AST · строки 189–192

```
191 Возвращает bSwapEyes
```

<a id="sym-802239"></a>

## UDisplayClusterCameraComponent::SetSwapEyes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 200 · function

```
void UDisplayClusterCameraComponent::SetSwapEyes(bool SwapEyes)
```

Выполняет присваивание bSwapEyes из SwapEyes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в bSwapEyes значение SwapEyes
```

<a id="sym-802240"></a>

## UDisplayClusterCameraComponent::ToggleSwapEyes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 211 · function

```
bool UDisplayClusterCameraComponent::ToggleSwapEyes()
```

AST · строки 211–214

```
213 Возвращает (bSwapEyes = !bSwapEyes)
```

<a id="sym-802241"></a>

## UDisplayClusterCameraComponent::GetStereoOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 222 · function

```
EDisplayClusterEyeStereoOffset UDisplayClusterCameraComponent::GetStereoOffset() const
```

AST · строки 222–225

```
224 Возвращает StereoOffset
```

<a id="sym-802242"></a>

## UDisplayClusterCameraComponent::SetStereoOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 233 · function

```
void UDisplayClusterCameraComponent::SetStereoOffset(EDisplayClusterEyeStereoOffset InStereoOffset)
```

Выполняет присваивание StereoOffset из InStereoOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в StereoOffset значение InStereoOffset
```

<a id="sym-802243"></a>

## UDisplayClusterCameraComponent::GetCameraPostProcessFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 240 · prototype

```
EDisplayClusterViewportCameraPostProcessFlags UDisplayClusterCameraComponent::GetCameraPostProcessFlags() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798920)

Комментарий исходника

```
Decodes parameters into flags.
```

<a id="sym-802244"></a>

## UDisplayClusterCameraComponent::GetExternalCineCameraActorComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 243 · prototype

```
UCameraComponent * UDisplayClusterCameraComponent::GetExternalCineCameraActorComponent() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798921)

Комментарий исходника

```
Returns the camera component from the 'ExternalCameraActor' parameter.
```

<a id="sym-802245"></a>

## UDisplayClusterCameraComponent::IsActiveEngineCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 247 · prototype

```
bool UDisplayClusterCameraComponent::IsActiveEngineCameraBeingUsed() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798916)

Комментарий исходника

```
Returns true if active engine camera is used.
```

<a id="sym-802246"></a>

## UDisplayClusterCameraComponent::IsICVFXCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 250 · prototype

```
bool UDisplayClusterCameraComponent::IsICVFXCameraBeingUsed() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798917)

Комментарий исходника

```
Returns true if the `ICVFXCameraComponentName` parameter is used.
```

<a id="sym-802247"></a>

## UDisplayClusterCameraComponent::IsExternalCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 253 · prototype

```
bool UDisplayClusterCameraComponent::IsExternalCameraBeingUsed() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798918)

Комментарий исходника

```
Returns true if the `ExternalCineCameraActor` parameter is used.
```

<a id="sym-802248"></a>

## UDisplayClusterCameraComponent::GetEditorPreviewCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 257 · prototype

```
UCameraComponent * UDisplayClusterCameraComponent::GetEditorPreviewCameraComponent()
```

[Разбор связанной реализации](symbols-0799.md#sym-798922)

Комментарий исходника

```
Return used camera component.
```

<a id="sym-802249"></a>

## UDisplayClusterCameraComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 263 · prototype

```
void UDisplayClusterCameraComponent::SetVisualizationScale(float Scale)
```

[Разбор связанной реализации](symbols-0799.md#sym-798910)

Комментарий исходника

```
Begin IDisplayClusterComponent
```

<a id="sym-802250"></a>

## UDisplayClusterCameraComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 264 · prototype

```
void UDisplayClusterCameraComponent::SetVisualizationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0799.md#sym-798911)

<a id="sym-802251"></a>

## UDisplayClusterCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 269 · prototype

```
void UDisplayClusterCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0799.md#sym-798912)

Комментарий исходника

```
Begin UActorComponent
```

<a id="sym-802252"></a>

## UDisplayClusterCameraComponent::CanEditChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 274 · prototype

```
bool UDisplayClusterCameraComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798913)

<a id="sym-802253"></a>

## UDisplayClusterCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 275 · prototype

```
void UDisplayClusterCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798914)

<a id="sym-802254"></a>

## UDisplayClusterCameraComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterCameraComponent.h, строка 282 · prototype

```
void UDisplayClusterCameraComponent::RefreshVisualRepresentation()
```

[Разбор связанной реализации](symbols-0799.md#sym-798915)

Комментарий исходника

```
Refreshes the visual components to match the component state
```

<a id="sym-802255"></a>

## UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterChromakeyCardStageActorComponent.h, строка 22 · prototype

```
void UDisplayClusterChromakeyCardStageActorComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798936)

<a id="sym-802256"></a>

## UDisplayClusterChromakeyCardStageActorComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterChromakeyCardStageActorComponent.h, строка 25 · prototype

```
void UDisplayClusterChromakeyCardStageActorComponent::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-798938)

<a id="sym-802257"></a>

## UDisplayClusterChromakeyCardStageActorComponent::GetICVFXCameras

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterChromakeyCardStageActorComponent.h, строка 28 · function

```
const TArray<FSoftComponentReference> & UDisplayClusterChromakeyCardStageActorComponent::GetICVFXCameras() const
```

Границы Ctags · строки 28–28

```
28 Возвращает ICVFXCameras
```

<a id="sym-802258"></a>

## UDisplayClusterChromakeyCardStageActorComponent::IsReferencedByICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterChromakeyCardStageActorComponent.h, строка 37 · prototype

```
bool UDisplayClusterChromakeyCardStageActorComponent::IsReferencedByICVFXCamera(const UDisplayClusterICVFXCameraComponent * InCamera) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798939)

Комментарий исходника

```
Checks if the given ICVFX camera has chroma key settings supporting this actor.

@param InCamera The ICVFX camera component to compare against.

@return true if the ICVFX camera component is referenced by this component.
```

<a id="sym-802259"></a>

## UDisplayClusterChromakeyCardStageActorComponent::PopulateICVFXOwners

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterChromakeyCardStageActorComponent.h, строка 41 · prototype

```
void UDisplayClusterChromakeyCardStageActorComponent::PopulateICVFXOwners()
```

[Разбор связанной реализации](symbols-0799.md#sym-798940)

Комментарий исходника

```
Update linked ICVFX cameras based on current settings
```

<a id="sym-802260"></a>

## UDisplayClusterICVFXCameraComponent::UDisplayClusterICVFXCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 34 · prototype

```
UDisplayClusterICVFXCameraComponent::UDisplayClusterICVFXCameraComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0799.md#sym-798942)

<a id="sym-802261"></a>

## UDisplayClusterICVFXCameraComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 36 · prototype

```
void UDisplayClusterICVFXCameraComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0799.md#sym-798943)

<a id="sym-802262"></a>

## UDisplayClusterICVFXCameraComponent::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 37 · prototype

```
void UDisplayClusterICVFXCameraComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0799.md#sym-798944)

<a id="sym-802263"></a>

## UDisplayClusterICVFXCameraComponent::PostApplyToComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 38 · prototype

```
void UDisplayClusterICVFXCameraComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-0799.md#sym-798945)

<a id="sym-802264"></a>

## UDisplayClusterICVFXCameraComponent::GetEditorPreviewInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 45 · prototype

```
bool UDisplayClusterICVFXCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0799.md#sym-798949)

<a id="sym-802265"></a>

## UDisplayClusterICVFXCameraComponent::GetCustomEditorPreviewWidget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 46 · prototype

```
TSharedPtr<SWidget> UDisplayClusterICVFXCameraComponent::GetCustomEditorPreviewWidget()
```

[Разбор связанной реализации](symbols-0799.md#sym-798950)

<a id="sym-802266"></a>

## UDisplayClusterICVFXCameraComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 49 · prototype

```
void UDisplayClusterICVFXCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0799.md#sym-798951)

<a id="sym-802267"></a>

## UDisplayClusterICVFXCameraComponent::ApplyICVFXCameraPostProcessesToViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 56 · prototype

```
void UDisplayClusterICVFXCameraComponent::ApplyICVFXCameraPostProcessesToViewport(IDisplayClusterViewport * InDestViewport,const EDisplayClusterViewportCameraPostProcessFlags InPostProcessingFlags)
```

[Разбор связанной реализации](symbols-0799.md#sym-798954)

Комментарий исходника

```
The ICVFXCamera component uses its own PostProcess and applies it to the viewport.

@param InViewport - a viewport that need to be configured with a PP settings.
@param InPostProcessFlags - Define the PostProcess set that will be used
```

<a id="sym-802268"></a>

## UDisplayClusterICVFXCameraComponent::GetMotionBlurParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 60 · function

```
FDisplayClusterViewport_CameraMotionBlur UDisplayClusterICVFXCameraComponent::GetMotionBlurParameters()
```

Возвращает результат FDisplayClusterViewport_CameraMotionBlur без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FDisplayClusterViewport_CameraMotionBlur()
```

<a id="sym-802269"></a>

## UDisplayClusterICVFXCameraComponent::GetActualCineCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 70 · prototype

```
UCineCameraComponent * UDisplayClusterICVFXCameraComponent::GetActualCineCameraComponent()
```

[Разбор связанной реализации](symbols-0799.md#sym-798947)

Комментарий исходника

```
Return the actual source camera, e.g. the camera component of the referenced cine camera.
Use GetCameraView() function to get viewinfo with actual camera position, postprocess and ICVFX postprocess
```

<a id="sym-802270"></a>

## UDisplayClusterICVFXCameraComponent::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 74 · prototype

```
bool UDisplayClusterICVFXCameraComponent::IsICVFXEnabled() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798952)

Комментарий исходника

```
Returns true if this camera is active in the current node.
```

<a id="sym-802271"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraUniqueId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 77 · prototype

```
FString UDisplayClusterICVFXCameraComponent::GetCameraUniqueId() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798948)

Комментарий исходника

```
Return unique camera name
```

<a id="sym-802272"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 79 · prototype

```
const FDisplayClusterConfigurationICVFX_CameraSettings & UDisplayClusterICVFXCameraComponent::GetCameraSettingsICVFX() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798953)

<a id="sym-802273"></a>

## UDisplayClusterICVFXCameraComponent::GetCameraView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 84 · prototype

```
void UDisplayClusterICVFXCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0799.md#sym-798946)

Комментарий исходника

```
Obtaining view information for the actual camera, such as the camera component to which the cine-camera is referencing.
The data from the CameraSettings variable is used in postprocess settings (EnableCameraPP, OverrideMotionBlur, etc.).
```

<a id="sym-802274"></a>

## UDisplayClusterICVFXCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 87 · prototype

```
void UDisplayClusterICVFXCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0799.md#sym-798958)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-802275"></a>

## UDisplayClusterICVFXCameraComponent::SetDepthOfFieldParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 91 · prototype

```
void UDisplayClusterICVFXCameraComponent::SetDepthOfFieldParameters(const FDisplayClusterConfigurationICVFX_CameraDepthOfField & NewDepthOfFieldParams)
```

[Разбор связанной реализации](symbols-0799.md#sym-798959)

Комментарий исходника

```
Sets new depth of field parameters and updates the dynamically generated compensation LUT if needed
```

<a id="sym-802276"></a>

## UDisplayClusterICVFXCameraComponent::GetICVFXCameraFrameSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 94 · prototype

```
FIntPoint UDisplayClusterICVFXCameraComponent::GetICVFXCameraFrameSize(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0799.md#sym-798956)

Комментарий исходника

```
Get ICVFX camera frame resolution.
```

<a id="sym-802277"></a>

## UDisplayClusterICVFXCameraComponent::GetICVFXCameraShaderParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 97 · prototype

```
FDisplayClusterShaderParameters_ICVFX::FCameraSettings UDisplayClusterICVFXCameraComponent::GetICVFXCameraShaderParameters(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-0799.md#sym-798955)

Комментарий исходника

```
Get ICVFX camera shader parameters.
```

<a id="sym-802278"></a>

## UDisplayClusterICVFXCameraComponent::UpdateOverscanEstimatedFrameSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 100 · prototype

```
void UDisplayClusterICVFXCameraComponent::UpdateOverscanEstimatedFrameSize()
```

[Разбор связанной реализации](symbols-0799.md#sym-798957)

<a id="sym-802279"></a>

## UDisplayClusterICVFXCameraComponent::UpdateICVFXPreviewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 108 · prototype

```
void UDisplayClusterICVFXCameraComponent::UpdateICVFXPreviewState()
```

[Разбор связанной реализации](symbols-0799.md#sym-798962)

Комментарий исходника

```
update the status of the Editor's ICVFX preview elements
```

<a id="sym-802280"></a>

## UDisplayClusterICVFXCameraComponent::PreEditChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 113 · prototype

```
void UDisplayClusterICVFXCameraComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0799.md#sym-798960)

<a id="sym-802281"></a>

## UDisplayClusterICVFXCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterICVFXCameraComponent.h, строка 114 · prototype

```
void UDisplayClusterICVFXCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798961)

<a id="sym-802282"></a>

## UDisplayClusterLabelComponent::UDisplayClusterLabelComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 31 · prototype

```
UDisplayClusterLabelComponent::UDisplayClusterLabelComponent()
```

[Разбор связанной реализации](symbols-0799.md#sym-798963)

<a id="sym-802283"></a>

## UDisplayClusterLabelComponent::SetLabelConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 34 · prototype

```
void UDisplayClusterLabelComponent::SetLabelConfiguration(const FDisplayClusterLabelConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0799.md#sym-798964)

Комментарий исходника

```
Set the configuration for this label updating multiple properties at once
```

<a id="sym-802284"></a>

## UDisplayClusterLabelComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 37 · prototype

```
void UDisplayClusterLabelComponent::SetRootActor(ADisplayClusterRootActor * InActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-798965)

Комментарий исходника

```
Set the root actor this label should use when determining transform
```

<a id="sym-802285"></a>

## UDisplayClusterLabelComponent::SetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 40 · prototype

```
void UDisplayClusterLabelComponent::SetWidgetScale(float NewValue)
```

[Разбор связанной реализации](symbols-0799.md#sym-798966)

Комментарий исходника

```
Set the widget scale
```

<a id="sym-802286"></a>

## UDisplayClusterLabelComponent::GetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 43 · prototype

```
float UDisplayClusterLabelComponent::GetWidgetScale() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798967)

Комментарий исходника

```
Return the widget scale
```

<a id="sym-802287"></a>

## UDisplayClusterLabelComponent::SetLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 46 · prototype

```
void UDisplayClusterLabelComponent::SetLabelFlags(EDisplayClusterLabelFlags InFlags)
```

[Разбор связанной реализации](symbols-0799.md#sym-798968)

Комментарий исходника

```
Updates flags for this label
```

<a id="sym-802288"></a>

## UDisplayClusterLabelComponent::ClearLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 49 · prototype

```
void UDisplayClusterLabelComponent::ClearLabelFlags(EDisplayClusterLabelFlags InFlags)
```

[Разбор связанной реализации](symbols-0799.md#sym-798969)

Комментарий исходника

```
Clears all label flags
```

<a id="sym-802289"></a>

## UDisplayClusterLabelComponent::GetLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 52 · function

```
EDisplayClusterLabelFlags UDisplayClusterLabelComponent::GetLabelFlags() const
```

AST · строки 52–52

```
52 Возвращает LabelFlags
```

<a id="sym-802290"></a>

## UDisplayClusterLabelComponent::HasAnyLabelFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 55 · prototype

```
bool UDisplayClusterLabelComponent::HasAnyLabelFlags(EDisplayClusterLabelFlags InFlags) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798970)

Комментарий исходника

```
Checks for existence of a flag on this label
```

<a id="sym-802291"></a>

## UDisplayClusterLabelComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 57 · prototype

```
void UDisplayClusterLabelComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0799.md#sym-798971)

<a id="sym-802292"></a>

## UDisplayClusterLabelComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 60 · prototype

```
void UDisplayClusterLabelComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0799.md#sym-798972)

<a id="sym-802293"></a>

## UDisplayClusterLabelComponent::GetWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 63 · prototype

```
UWidgetComponent * UDisplayClusterLabelComponent::GetWidgetComponent() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798973)

Комментарий исходника

```
Returns the widget component
```

<a id="sym-802294"></a>

## UDisplayClusterLabelComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 67 · prototype

```
void UDisplayClusterLabelComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798974)

<a id="sym-802295"></a>

## UDisplayClusterLabelComponent::UpdateWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 72 · prototype

```
void UDisplayClusterLabelComponent::UpdateWidgetComponent()
```

[Разбор связанной реализации](symbols-0799.md#sym-798975)

Комментарий исходника

```
Updates the widget component text and transform
```

<a id="sym-802296"></a>

## UDisplayClusterLabelComponent::CheckForVisibilityChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterLabelComponent.h, строка 75 · prototype

```
void UDisplayClusterLabelComponent::CheckForVisibilityChange()
```

[Разбор связанной реализации](symbols-0799.md#sym-798976)

Комментарий исходника

```
Verify the widget visibility matches this component's visibility
```

<a id="sym-802297"></a>

## UDisplayClusterOriginComponent::UDisplayClusterOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 26 · prototype

```
UDisplayClusterOriginComponent::UDisplayClusterOriginComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799035)

<a id="sym-802298"></a>

## UDisplayClusterOriginComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 31 · prototype

```
void UDisplayClusterOriginComponent::SetVisualizationScale(float Scale)
```

[Разбор связанной реализации](symbols-0800.md#sym-799036)

Комментарий исходника

```
Begin IDisplayClusterComponent
```

<a id="sym-802299"></a>

## UDisplayClusterOriginComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 32 · prototype

```
void UDisplayClusterOriginComponent::SetVisualizationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0800.md#sym-799037)

<a id="sym-802300"></a>

## UDisplayClusterOriginComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 37 · prototype

```
void UDisplayClusterOriginComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0800.md#sym-799038)

Комментарий исходника

```
Begin UActorComponent
```

<a id="sym-802301"></a>

## UDisplayClusterOriginComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 42 · prototype

```
void UDisplayClusterOriginComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799039)

<a id="sym-802302"></a>

## UDisplayClusterOriginComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterOriginComponent.h, строка 49 · prototype

```
void UDisplayClusterOriginComponent::RefreshVisualRepresentation()
```

[Разбор связанной реализации](symbols-0800.md#sym-799040)

Комментарий исходника

```
Refreshes the visual components to match the component state
```

<a id="sym-802303"></a>

## UDisplayClusterPreviewShareComponent::UDisplayClusterPreviewShareComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 76 · prototype

```
UDisplayClusterPreviewShareComponent::UDisplayClusterPreviewShareComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799045)

Комментарий исходника

```
Constructor
```

<a id="sym-802304"></a>

## UDisplayClusterPreviewShareComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 79 · prototype

```
void UDisplayClusterPreviewShareComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0800.md#sym-799059)

Комментарий исходника

```
~ UActorComponent interface begin
```

<a id="sym-802305"></a>

## UDisplayClusterPreviewShareComponent::OnComponentDestroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 80 · prototype

```
void UDisplayClusterPreviewShareComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0800.md#sym-799060)

<a id="sym-802306"></a>

## UDisplayClusterPreviewShareComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 85 · prototype

```
void UDisplayClusterPreviewShareComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0800.md#sym-799062)

<a id="sym-802307"></a>

## UDisplayClusterPreviewShareComponent::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 86 · prototype

```
void UDisplayClusterPreviewShareComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0800.md#sym-799063)

<a id="sym-802308"></a>

## UDisplayClusterPreviewShareComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 89 · prototype

```
void UDisplayClusterPreviewShareComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799066)

<a id="sym-802309"></a>

## UDisplayClusterPreviewShareComponent::SetMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 96 · prototype

```
void UDisplayClusterPreviewShareComponent::SetMode(EDisplayClusterPreviewShareMode NewMode)
```

[Разбор связанной реализации](symbols-0800.md#sym-799064)

Комментарий исходника

```
Sets the sharing mode
```

<a id="sym-802310"></a>

## UDisplayClusterPreviewShareComponent::SetUniqueName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 100 · prototype

```
void UDisplayClusterPreviewShareComponent::SetUniqueName(const FString & NewUniqueName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799065)

Комментарий исходника

```
Sets the unique name, which should match between sender and receiver of viewport textures
```

<a id="sym-802311"></a>

## UDisplayClusterPreviewShareComponent::UpdateCustomViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 108 · prototype

```
bool UDisplayClusterPreviewShareComponent::UpdateCustomViewportManager(const ADisplayClusterRootActor * InSrcRootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799052)

Комментарий исходника

```
Creates or updates a custom rendering for the specified RootActor.
Returns nullptr if rendering is not possible, or a reference to a custom viewport manager storing rendered resources.
```

<a id="sym-802312"></a>

## UDisplayClusterPreviewShareComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 111 · prototype

```
void UDisplayClusterPreviewShareComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0800.md#sym-799061)

Комментарий исходника

```
~ UActorComponent interface begin
```

<a id="sym-802313"></a>

## UDisplayClusterPreviewShareComponent::RestoreDefaultPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 137 · prototype

```
void UDisplayClusterPreviewShareComponent::RestoreDefaultPreviewSettings()
```

[Разбор связанной реализации](symbols-0800.md#sym-799051)

Комментарий исходника

```
Disabling all special preview renderers and reverting to the default view.
```

<a id="sym-802314"></a>

## UDisplayClusterPreviewShareComponent::CloseAllMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 140 · prototype

```
void UDisplayClusterPreviewShareComponent::CloseAllMedia()
```

[Разбор связанной реализации](symbols-0800.md#sym-799050)

Комментарий исходника

```
Closes all media related objects (i.e. media captures and media players)
```

<a id="sym-802315"></a>

## UDisplayClusterPreviewShareComponent::AllowedToShare

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 143 · prototype

```
bool UDisplayClusterPreviewShareComponent::AllowedToShare() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799046)

Комментарий исходника

```
True if this component is valid to be actively used for sharing. E.g. CDOs are not considered active.
```

<a id="sym-802316"></a>

## UDisplayClusterPreviewShareComponent::ModeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 146 · prototype

```
void UDisplayClusterPreviewShareComponent::ModeChanged()
```

[Разбор связанной реализации](symbols-0800.md#sym-799047)

Комментарий исходника

```
Called when the sharing mode was changed, so that it can update its internal state accordingly
```

<a id="sym-802317"></a>

## UDisplayClusterPreviewShareComponent::GenerateViewportKey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 149 · prototype

```
FString UDisplayClusterPreviewShareComponent::GenerateViewportKey(const FString & ActorName,const FString & UniqueViewportName) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799053)

Комментарий исходника

```
Generates a string id for the viewport, used as a key to store data about it
```

<a id="sym-802318"></a>

## UDisplayClusterPreviewShareComponent::GenerateMediaUniqueName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 152 · prototype

```
FString UDisplayClusterPreviewShareComponent::GenerateMediaUniqueName(const FString & NodeName,const FString & ViewportName) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799054)

Комментарий исходника

```
Generates a Unique Name for the media being shared
```

<a id="sym-802319"></a>

## UDisplayClusterPreviewShareComponent::TickSend

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 155 · prototype

```
void UDisplayClusterPreviewShareComponent::TickSend()
```

[Разбор связанной реализации](symbols-0800.md#sym-799055)

Комментарий исходника

```
Logic that should run every tick when in Send mode
```

<a id="sym-802320"></a>

## UDisplayClusterPreviewShareComponent::TickReceive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 158 · prototype

```
void UDisplayClusterPreviewShareComponent::TickReceive()
```

[Разбор связанной реализации](symbols-0800.md#sym-799058)

Комментарий исходника

```
Logic that should run every tick when in Receive mode
```

<a id="sym-802321"></a>

## UDisplayClusterPreviewShareComponent::TickPullActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 164 · prototype

```
void UDisplayClusterPreviewShareComponent::TickPullActor(const bool bUseSourceActorSettings)
```

[Разбор связанной реализации](symbols-0800.md#sym-799056)

Комментарий исходника

```
Logic that should run every tick when in Pull Actor mode

@param bUseSourceActorSettings - Get preview settings from Source nDisplay Actor
```

<a id="sym-802322"></a>

## UDisplayClusterPreviewShareComponent::SyncIcvxCamerasFromSourceActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 167 · prototype

```
void UDisplayClusterPreviewShareComponent::SyncIcvxCamerasFromSourceActor(const ADisplayClusterRootActor * SrcRootActor,const ADisplayClusterRootActor * DstRootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799057)

Комментарий исходника

```
Syncs the Icvfx cameras from the given source nDisplay actor to the given destination nDisplay actor
```

<a id="sym-802323"></a>

## UDisplayClusterPreviewShareComponent::RestoreRootActorOriginalSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 170 · prototype

```
void UDisplayClusterPreviewShareComponent::RestoreRootActorOriginalSettings()
```

[Разбор связанной реализации](symbols-0800.md#sym-799049)

Комментарий исходника

```
Restores settings in the nDisplay actor that were altered by this component to achieve its intended purpose
```

<a id="sym-802324"></a>

## UDisplayClusterPreviewShareComponent::SetTickEnable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 173 · prototype

```
void UDisplayClusterPreviewShareComponent::SetTickEnable(const bool bEnable)
```

[Разбор связанной реализации](symbols-0800.md#sym-799048)

Комментарий исходника

```
Enables/Disables component ticking
```

<a id="sym-802325"></a>

## UDisplayClusterPreviewShareComponent::HandleMapChanged_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 177 · prototype

```
void UDisplayClusterPreviewShareComponent::HandleMapChanged_Editor(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0800.md#sym-799067)

Комментарий исходника

```
Called when the editor map is changed. Used to remove unwanted references to external maps.
```

<a id="sym-802326"></a>

## UDisplayClusterPreviewShareComponent::UnsubscribeFromAllPreviews

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 182 · function

```
void UDisplayClusterPreviewShareComponent::UnsubscribeFromAllPreviews()
```

Границы Ctags · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-802327"></a>

## UDisplayClusterPreviewShareComponent::SubscribeToPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 186 · function

```
void UDisplayClusterPreviewShareComponent::SubscribeToPreview(ADisplayClusterRootActor * RootActor)
```

Границы Ctags · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-802328"></a>

## UDisplayClusterPreviewShareComponent::UnsubscribeFromPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterPreviewShareComponent.h, строка 190 · function

```
void UDisplayClusterPreviewShareComponent::UnsubscribeFromPreview(ADisplayClusterRootActor * RootActor)
```

Границы Ctags · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-802329"></a>

## UDisplayClusterSceneComponentSync::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 24 · prototype

```
bool UDisplayClusterSceneComponentSync::IsActive() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799181)

<a id="sym-802330"></a>

## UDisplayClusterSceneComponentSync::GetSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 26 · function

```
FString UDisplayClusterSceneComponentSync::GetSyncId() const
```

AST · строки 26–29

```
28 Возвращает SyncId
```

<a id="sym-802331"></a>

## UDisplayClusterSceneComponentSync::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 31 · function

```
bool UDisplayClusterSceneComponentSync::IsDirty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-802332"></a>

## UDisplayClusterSceneComponentSync::SerializeDC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 41 · prototype

```
void UDisplayClusterSceneComponentSync::SerializeDC(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0800.md#sym-799183)

Комментарий исходника

```
~ Begin IDisplayClusterSerializable
```

<a id="sym-802333"></a>

## UDisplayClusterSceneComponentSync::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 47 · prototype

```
void UDisplayClusterSceneComponentSync::BeginPlay()
```

[Разбор связанной реализации](symbols-0800.md#sym-799179)

Комментарий исходника

```
~ Begin USceneComponent
```

<a id="sym-802334"></a>

## UDisplayClusterSceneComponentSync::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 48 · prototype

```
void UDisplayClusterSceneComponentSync::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799180)

<a id="sym-802335"></a>

## UDisplayClusterSceneComponentSync::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 54 · prototype

```
FString UDisplayClusterSceneComponentSync::GenerateSyncId()
```

[Разбор связанной реализации](symbols-0800.md#sym-799182)

Комментарий исходника

```
Generates sync ID of this instance
```

<a id="sym-802336"></a>

## UDisplayClusterSceneComponentSync::GetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 57 · function

```
FTransform UDisplayClusterSceneComponentSync::GetSyncTransform() const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FTransform()
```

<a id="sym-802337"></a>

## UDisplayClusterSceneComponentSync::SetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSync.h, строка 63 · function

```
void UDisplayClusterSceneComponentSync::SetSyncTransform(const FTransform & t)
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-802338"></a>

## UDisplayClusterSceneComponentSyncParent::UDisplayClusterSceneComponentSyncParent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 19 · prototype

```
UDisplayClusterSceneComponentSyncParent::UDisplayClusterSceneComponentSyncParent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799184)

<a id="sym-802339"></a>

## UDisplayClusterSceneComponentSyncParent::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 25 · prototype

```
bool UDisplayClusterSceneComponentSyncParent::IsDirty() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799185)

Комментарий исходника

```

IDisplayClusterClusterSyncObject
```

<a id="sym-802340"></a>

## UDisplayClusterSceneComponentSyncParent::ClearDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 26 · prototype

```
void UDisplayClusterSceneComponentSyncParent::ClearDirty()
```

[Разбор связанной реализации](symbols-0800.md#sym-799186)

<a id="sym-802341"></a>

## UDisplayClusterSceneComponentSyncParent::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 32 · prototype

```
FString UDisplayClusterSceneComponentSyncParent::GenerateSyncId()
```

[Разбор связанной реализации](symbols-0800.md#sym-799187)

Комментарий исходника

```

UDisplayClusterSceneComponentSync
```

<a id="sym-802342"></a>

## UDisplayClusterSceneComponentSyncParent::GetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 33 · prototype

```
FTransform UDisplayClusterSceneComponentSyncParent::GetSyncTransform() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799188)

<a id="sym-802343"></a>

## UDisplayClusterSceneComponentSyncParent::SetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncParent.h, строка 34 · prototype

```
void UDisplayClusterSceneComponentSyncParent::SetSyncTransform(const FTransform & t)
```

[Разбор связанной реализации](symbols-0800.md#sym-799189)

<a id="sym-802344"></a>

## UDisplayClusterSceneComponentSyncThis::UDisplayClusterSceneComponentSyncThis

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 19 · prototype

```
UDisplayClusterSceneComponentSyncThis::UDisplayClusterSceneComponentSyncThis(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799190)

<a id="sym-802345"></a>

## UDisplayClusterSceneComponentSyncThis::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 25 · prototype

```
bool UDisplayClusterSceneComponentSyncThis::IsDirty() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799191)

Комментарий исходника

```

IDisplayClusterClusterSyncObject
```

<a id="sym-802346"></a>

## UDisplayClusterSceneComponentSyncThis::ClearDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 26 · prototype

```
void UDisplayClusterSceneComponentSyncThis::ClearDirty()
```

[Разбор связанной реализации](symbols-0800.md#sym-799192)

<a id="sym-802347"></a>

## UDisplayClusterSceneComponentSyncThis::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 32 · prototype

```
FString UDisplayClusterSceneComponentSyncThis::GenerateSyncId()
```

[Разбор связанной реализации](symbols-0800.md#sym-799193)

Комментарий исходника

```

UDisplayClusterSceneComponentSync
```

<a id="sym-802348"></a>

## UDisplayClusterSceneComponentSyncThis::GetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 33 · prototype

```
FTransform UDisplayClusterSceneComponentSyncThis::GetSyncTransform() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799194)

<a id="sym-802349"></a>

## UDisplayClusterSceneComponentSyncThis::SetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSceneComponentSyncThis.h, строка 34 · prototype

```
void UDisplayClusterSceneComponentSyncThis::SetSyncTransform(const FTransform & t)
```

[Разбор связанной реализации](symbols-0800.md#sym-799195)

<a id="sym-802350"></a>

## UDisplayClusterScreenComponent::UDisplayClusterScreenComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 21 · prototype

```
UDisplayClusterScreenComponent::UDisplayClusterScreenComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799196)

<a id="sym-802351"></a>

## UDisplayClusterScreenComponent::GetScreenSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 26 · prototype

```
FVector2D UDisplayClusterScreenComponent::GetScreenSize() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799197)

Комментарий исходника

```
Return the screen size adjusted by its transform scale.
```

<a id="sym-802352"></a>

## UDisplayClusterScreenComponent::SetScreenSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 30 · prototype

```
void UDisplayClusterScreenComponent::SetScreenSize(const FVector2D & Size)
```

[Разбор связанной реализации](symbols-0800.md#sym-799198)

Комментарий исходника

```
Set screen size (update transform scale).
```

<a id="sym-802353"></a>

## UDisplayClusterScreenComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 32 · prototype

```
void UDisplayClusterScreenComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0800.md#sym-799199)

<a id="sym-802354"></a>

## UDisplayClusterScreenComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 36 · prototype

```
void UDisplayClusterScreenComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799200)

<a id="sym-802355"></a>

## UDisplayClusterScreenComponent::UpdateScreenSizeFromScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterScreenComponent.h, строка 39 · prototype

```
void UDisplayClusterScreenComponent::UpdateScreenSizeFromScale()
```

[Разбор связанной реализации](symbols-0800.md#sym-799201)

Комментарий исходника

```
Updates Size vector when scale is changed explicitly
```

<a id="sym-802356"></a>

## UDisplayClusterStageActorComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageActorComponent.h, строка 21 · prototype

```
void UDisplayClusterStageActorComponent::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799202)

Комментарий исходника

```
Set the Display Cluster Root Actor owner
```

<a id="sym-802357"></a>

## UDisplayClusterStageActorComponent::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageActorComponent.h, строка 24 · prototype

```
const TSoftObjectPtr<ADisplayClusterRootActor> & UDisplayClusterStageActorComponent::GetRootActor() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799203)

Комментарий исходника

```
Return the root actor owner of the light card
```

<a id="sym-802358"></a>

## UDisplayClusterStageGeometryComponent::UDisplayClusterStageGeometryComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 47 · prototype

```
UDisplayClusterStageGeometryComponent::UDisplayClusterStageGeometryComponent()
```

[Разбор связанной реализации](symbols-0800.md#sym-799204)

<a id="sym-802359"></a>

## UDisplayClusterStageGeometryComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 50 · prototype

```
void UDisplayClusterStageGeometryComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0800.md#sym-799205)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-802360"></a>

## UDisplayClusterStageGeometryComponent::IsGeometryMapValid

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 55 · function

```
bool UDisplayClusterStageGeometryComponent::IsGeometryMapValid() const
```

AST · строки 55–55

```
55 Возвращает bGeometryMapLoaded
```

<a id="sym-802361"></a>

## UDisplayClusterStageGeometryComponent::Invalidate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 62 · prototype

```
void UDisplayClusterStageGeometryComponent::Invalidate(bool bForceImmediateRedraw=false)
```

[Разбор связанной реализации](symbols-0800.md#sym-799206)

Комментарий исходника

```
Invalidates and regenerates the cached stage geometry map
@param bForceImmediateRedraw Indicates whether the geometry map is regenerated immediately or is queued to redraw on the next tick
```

<a id="sym-802362"></a>

## UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 72 · prototype

```
bool UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal(const FVector & InDirection,float & OutDistance,FVector & OutNormal)
```

[Разбор связанной реализации](symbols-0800.md#sym-799207)

Комментарий исходника

```
Gets the distance and normal vector (in radial space) of the stage's geometry in the specified world direction
@param InDirection The direction in world coordinates to query the stage geometry map
@param OutDistance The distance from the stage's default view point to the nearest stage geometry in the specified direction
@param OutNormal The normal vector in radial space (with x axis pointing in the direction of the stage's default view point) of the nearest stage geometry in the specified direction
@return true if the stage geometry map was successfully queried, otherwise false
```

<a id="sym-802363"></a>

## UDisplayClusterStageGeometryComponent::GetStageBoundingRadius

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 78 · function

```
float UDisplayClusterStageGeometryComponent::GetStageBoundingRadius() const
```

AST · строки 78–78

```
78 Возвращает StageBoundingRadius
```

<a id="sym-802364"></a>

## UDisplayClusterStageGeometryComponent::MorphProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 85 · prototype

```
bool UDisplayClusterStageGeometryComponent::MorphProceduralMesh(UProceduralMeshComponent * InProceduralMeshComponent,bool bSyncMeshLocation=false)
```

[Разбор связанной реализации](symbols-0800.md#sym-799209)

Комментарий исходника

```
Morphs the specified procedural mesh to match the stage's geometry map
@param InProceduralMeshComponent - The mesh component to morph
@param bSyncMeshLocation - When true, the procedural mesh's world location will be synced to the view point's world location
```

<a id="sym-802365"></a>

## UDisplayClusterStageGeometryComponent::GetCommonViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 89 · prototype

```
USceneComponent * UDisplayClusterStageGeometryComponent::GetCommonViewPoint() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799210)

Комментарий исходника

```
Gets the parent stage's common view point, or null if none were found
```

<a id="sym-802366"></a>

## UDisplayClusterStageGeometryComponent::CreateRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 92 · prototype

```
UTextureRenderTarget2D * UDisplayClusterStageGeometryComponent::CreateRenderTarget()
```

[Разбор связанной реализации](symbols-0800.md#sym-799211)

Комментарий исходника

```
Creates a new render target that can be used to render the stage's geometry map
```

<a id="sym-802367"></a>

## UDisplayClusterStageGeometryComponent::RedrawGeometryMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 95 · prototype

```
void UDisplayClusterStageGeometryComponent::RedrawGeometryMap()
```

[Разбор связанной реализации](symbols-0800.md#sym-799212)

Комментарий исходника

```
Redraws the stage's geometry map
```

<a id="sym-802368"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 98 · prototype

```
void UDisplayClusterStageGeometryComponent::UpdateStageGeometry()
```

[Разбор связанной реализации](symbols-0800.md#sym-799213)

Комментарий исходника

```
Updates the stage's current geometry with the renderer
```

<a id="sym-802369"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageIsosphere

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 101 · prototype

```
void UDisplayClusterStageGeometryComponent::UpdateStageIsosphere()
```

[Разбор связанной реализации](symbols-0800.md#sym-799216)

Комментарий исходника

```
Updates any isosphere that is found on the stage to match the geometry map
```

<a id="sym-802370"></a>

## UDisplayClusterStageGeometryComponent::GenerateGeometryMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 104 · prototype

```
void UDisplayClusterStageGeometryComponent::GenerateGeometryMap(bool bIsNorthMap)
```

[Разбор связанной реализации](symbols-0800.md#sym-799217)

Комментарий исходника

```
Renders the stage's geometry to the specified geometry map
```

<a id="sym-802371"></a>

## UDisplayClusterStageGeometryComponent::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageGeometryComponent.h, строка 107 · prototype

```
void UDisplayClusterStageGeometryComponent::GetSceneViewInitOptions(const FVector & ViewDirection,FSceneViewInitOptions & OutViewInitOptions)
```

[Разбор связанной реализации](symbols-0800.md#sym-799218)

Комментарий исходника

```
Computes the scene view init options necessary to render the geometry map in the specified view direction
```

<a id="sym-802372"></a>

## UDisplayClusterStageIsosphereComponent::UDisplayClusterStageIsosphereComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageIsosphereComponent.h, строка 17 · prototype

```
UDisplayClusterStageIsosphereComponent::UDisplayClusterStageIsosphereComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799219)

<a id="sym-802373"></a>

## UDisplayClusterStageIsosphereComponent::OnComponentCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageIsosphereComponent.h, строка 19 · prototype

```
void UDisplayClusterStageIsosphereComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0800.md#sym-799220)

<a id="sym-802374"></a>

## UDisplayClusterStageIsosphereComponent::ResetIsosphere

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageIsosphereComponent.h, строка 24 · prototype

```
void UDisplayClusterStageIsosphereComponent::ResetIsosphere()
```

[Разбор связанной реализации](symbols-0800.md#sym-799221)

Комментарий исходника

```
Resets the vertices of the mesh component to be an isosphere
```

<a id="sym-802375"></a>

## UDisplayClusterStageIsosphereComponent::IsIsosphereMeshValid

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterStageIsosphereComponent.h, строка 28 · prototype

```
bool UDisplayClusterStageIsosphereComponent::IsIsosphereMeshValid() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799222)

Комментарий исходника

```
Checks that the isosphere static mesh used when generating the morphed geometry is loaded and has bAllowCPUAccess set to true
```

<a id="sym-802376"></a>

## UDisplayClusterSyncTickComponent::UDisplayClusterSyncTickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSyncTickComponent.h, строка 19 · prototype

```
UDisplayClusterSyncTickComponent::UDisplayClusterSyncTickComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799223)

<a id="sym-802377"></a>

## UDisplayClusterSyncTickComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterSyncTickComponent.h, строка 22 · prototype

```
void UDisplayClusterSyncTickComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0800.md#sym-799224)

<a id="sym-802378"></a>

## UDisplayClusterXformComponent::UDisplayClusterXformComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 26 · prototype

```
UDisplayClusterXformComponent::UDisplayClusterXformComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799264)

<a id="sym-802379"></a>

## UDisplayClusterXformComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 31 · prototype

```
void UDisplayClusterXformComponent::SetVisualizationScale(float Scale)
```

[Разбор связанной реализации](symbols-0800.md#sym-799265)

Комментарий исходника

```
Begin IDisplayClusterComponent
```

<a id="sym-802380"></a>

## UDisplayClusterXformComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 32 · prototype

```
void UDisplayClusterXformComponent::SetVisualizationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0800.md#sym-799266)

<a id="sym-802381"></a>

## UDisplayClusterXformComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 37 · prototype

```
void UDisplayClusterXformComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0800.md#sym-799267)

Комментарий исходника

```
Begin UActorComponent
```

<a id="sym-802382"></a>

## UDisplayClusterXformComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 42 · prototype

```
void UDisplayClusterXformComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799268)

<a id="sym-802383"></a>

## UDisplayClusterXformComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/DisplayClusterXformComponent.h, строка 49 · prototype

```
void UDisplayClusterXformComponent::RefreshVisualRepresentation()
```

[Разбор связанной реализации](symbols-0800.md#sym-799269)

Комментарий исходника

```
Refreshes the visual components to match the component state
```

<a id="sym-802384"></a>

## IDisplayClusterComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/IDisplayClusterComponent.h, строка 26 · function

```
void IDisplayClusterComponent::SetVisualizationScale(float Scale)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-802385"></a>

## IDisplayClusterComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Components/IDisplayClusterComponent.h, строка 30 · function

```
void IDisplayClusterComponent::SetVisualizationEnabled(bool bEnabled)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-802386"></a>

## IDisplayClusterConfigManager::~IDisplayClusterConfigManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 18 · prototype

```
IDisplayClusterConfigManager::~IDisplayClusterConfigManager()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802387"></a>

## IDisplayClusterConfigManager::GetConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 22 · prototype

```
UDisplayClusterConfigurationData * IDisplayClusterConfigManager::GetConfig() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802388"></a>

## IDisplayClusterConfigManager::GetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 26 · prototype

```
FString IDisplayClusterConfigManager::GetConfigPath() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802389"></a>

## IDisplayClusterConfigManager::GetLocalNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 29 · prototype

```
FString IDisplayClusterConfigManager::GetLocalNodeId() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802390"></a>

## IDisplayClusterConfigManager::GetPrimaryNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 31 · prototype

```
FString IDisplayClusterConfigManager::GetPrimaryNodeId() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802391"></a>

## IDisplayClusterConfigManager::GetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 34 · prototype

```
const UDisplayClusterConfigurationClusterNode * IDisplayClusterConfigManager::GetPrimaryNode() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802392"></a>

## IDisplayClusterConfigManager::GetLocalNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 36 · prototype

```
const UDisplayClusterConfigurationClusterNode * IDisplayClusterConfigManager::GetLocalNode() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802393"></a>

## IDisplayClusterConfigManager::GetLocalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 38 · prototype

```
const UDisplayClusterConfigurationViewport * IDisplayClusterConfigManager::GetLocalViewport(const FString & ViewportId) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802394"></a>

## IDisplayClusterConfigManager::GetLocalPostprocess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 40 · prototype

```
bool IDisplayClusterConfigManager::GetLocalPostprocess(const FString & PostprocessId,FDisplayClusterConfigurationPostprocess & OutPostprocess) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802395"></a>

## IDisplayClusterConfigManager::GetLocalProjection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Config/IDisplayClusterConfigManager.h, строка 42 · prototype

```
bool IDisplayClusterConfigManager::GetLocalProjection(const FString & ViewportId,FDisplayClusterConfigurationProjection & OutProjection) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802396"></a>

## ADisplayClusterChromakeyCardActor::ADisplayClusterChromakeyCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 16 · prototype

```
ADisplayClusterChromakeyCardActor::ADisplayClusterChromakeyCardActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0799.md#sym-798925)

<a id="sym-802397"></a>

## ADisplayClusterChromakeyCardActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 19 · prototype

```
void ADisplayClusterChromakeyCardActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798927)

<a id="sym-802398"></a>

## ADisplayClusterChromakeyCardActor::PostEditUndo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 23 · prototype

```
void ADisplayClusterChromakeyCardActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0799.md#sym-798928)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-802399"></a>

## ADisplayClusterChromakeyCardActor::AddToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 28 · prototype

```
void ADisplayClusterChromakeyCardActor::AddToRootActor(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-798930)

Комментарий исходника

```
~Begin ADisplayClusterLightCardActor interface
```

<a id="sym-802400"></a>

## ADisplayClusterChromakeyCardActor::RemoveFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 29 · prototype

```
void ADisplayClusterChromakeyCardActor::RemoveFromRootActor()
```

[Разбор связанной реализации](symbols-0799.md#sym-798931)

<a id="sym-802401"></a>

## ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 39 · prototype

```
bool ADisplayClusterChromakeyCardActor::IsReferencedByICVFXCamera(const UDisplayClusterICVFXCameraComponent * InCamera) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798932)

Комментарий исходника

```
Checks if the given ICVFX camera has chroma key settings supporting this actor.

@param InCamera The ICVFX camera component to compare against.

@return true if the camera component references this actor.
```

<a id="sym-802402"></a>

## ADisplayClusterChromakeyCardActor::UpdateChromakeySettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 41 · prototype

```
void ADisplayClusterChromakeyCardActor::UpdateChromakeySettings()
```

[Разбор связанной реализации](symbols-0799.md#sym-798934)

<a id="sym-802403"></a>

## ADisplayClusterChromakeyCardActor::OnObjectPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterChromakeyCardActor.h, строка 46 · prototype

```
void ADisplayClusterChromakeyCardActor::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798935)

Комментарий исходника

```
Called when any UObject has its property changed.
```

<a id="sym-802404"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(EBrowseReturnVal::Type,FOnBrowseLoadMap,FWorldContext & WorldContext,FURL URL,FString & Error)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (EBrowseReturnVal::Type,FOnBrowseLoadMap,FWorldContext & WorldContext,FURL URL,FString & Error). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802405"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 19 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnPengineLevelUpdate,FWorldContext & Context,float DeltaSeconds)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPengineLevelUpdate,FWorldContext & Context,float DeltaSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-802406"></a>

## UDisplayClusterGameEngine::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 33 · prototype

```
void UDisplayClusterGameEngine::Init(class IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-0799.md#sym-798852)

<a id="sym-802407"></a>

## UDisplayClusterGameEngine::PreExit

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 34 · prototype

```
void UDisplayClusterGameEngine::PreExit()
```

[Разбор связанной реализации](symbols-0799.md#sym-798859)

<a id="sym-802408"></a>

## UDisplayClusterGameEngine::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 35 · prototype

```
void UDisplayClusterGameEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

[Разбор связанной реализации](symbols-0799.md#sym-798862)

<a id="sym-802409"></a>

## UDisplayClusterGameEngine::LoadMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 36 · prototype

```
bool UDisplayClusterGameEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

[Разбор связанной реализации](symbols-0799.md#sym-798861)

<a id="sym-802410"></a>

## UDisplayClusterGameEngine::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 39 · function

```
EDisplayClusterOperationMode UDisplayClusterGameEngine::GetOperationMode() const
```

AST · строки 39–42

```
41 Возвращает OperationMode
```

<a id="sym-802411"></a>

## UDisplayClusterGameEngine::ResetForcedIdleMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 47 · function

```
void UDisplayClusterGameEngine::ResetForcedIdleMode()
```

Выполняет присваивание bForcedTickIdleMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bForcedTickIdleMode значение false
```

<a id="sym-802412"></a>

## UDisplayClusterGameEngine::IsRenderingSuspended

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 55 · function

```
bool UDisplayClusterGameEngine::IsRenderingSuspended() const
```

AST · строки 55–58

```
57 Возвращает bIsRenderingSuspended
```

<a id="sym-802413"></a>

## UDisplayClusterGameEngine::UpdateTimeAndHandleMaxTickRate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 61 · prototype

```
void UDisplayClusterGameEngine::UpdateTimeAndHandleMaxTickRate()
```

[Разбор связанной реализации](symbols-0799.md#sym-798863)

<a id="sym-802414"></a>

## UDisplayClusterGameEngine::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 64 · prototype

```
bool UDisplayClusterGameEngine::InitializeInternals()
```

[Разбор связанной реализации](symbols-0799.md#sym-798856)

<a id="sym-802415"></a>

## UDisplayClusterGameEngine::DetectOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 65 · prototype

```
EDisplayClusterOperationMode UDisplayClusterGameEngine::DetectOperationMode() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798855)

<a id="sym-802416"></a>

## UDisplayClusterGameEngine::GetResolvedNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 66 · prototype

```
bool UDisplayClusterGameEngine::GetResolvedNodeId(const UDisplayClusterConfigurationData * ConfigData,FString & NodeId) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798857)

<a id="sym-802417"></a>

## UDisplayClusterGameEngine::ValidateConfigFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 67 · prototype

```
bool UDisplayClusterGameEngine::ValidateConfigFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0799.md#sym-798858)

<a id="sym-802418"></a>

## UDisplayClusterGameEngine::PreExitImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 68 · prototype

```
void UDisplayClusterGameEngine::PreExitImpl()
```

[Разбор связанной реализации](symbols-0799.md#sym-798860)

<a id="sym-802419"></a>

## UDisplayClusterGameEngine::OutOfSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 71 · prototype

```
bool UDisplayClusterGameEngine::OutOfSync() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798866)

<a id="sym-802420"></a>

## UDisplayClusterGameEngine::ReceivedSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 72 · prototype

```
void UDisplayClusterGameEngine::ReceivedSync(const FString & Level,const FString & NodeId)
```

[Разбор связанной реализации](symbols-0799.md#sym-798867)

<a id="sym-802421"></a>

## UDisplayClusterGameEngine::CheckGameStartBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 74 · prototype

```
void UDisplayClusterGameEngine::CheckGameStartBarrier()
```

[Разбор связанной реализации](symbols-0799.md#sym-798869)

<a id="sym-802422"></a>

## UDisplayClusterGameEngine::CanTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 75 · prototype

```
bool UDisplayClusterGameEngine::CanTick() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798864)

<a id="sym-802423"></a>

## UDisplayClusterGameEngine::BarrierAvoidanceOn

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 77 · prototype

```
bool UDisplayClusterGameEngine::BarrierAvoidanceOn() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798865)

<a id="sym-802424"></a>

## UDisplayClusterGameEngine::GameSyncChange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 79 · prototype

```
void UDisplayClusterGameEngine::GameSyncChange(const FDisplayClusterClusterEventJson & InEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798870)

<a id="sym-802425"></a>

## UDisplayClusterGameEngine::BrowseLoadMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 83 · prototype

```
EBrowseReturnVal::Type UDisplayClusterGameEngine::BrowseLoadMap(FWorldContext & WorldContext,FURL URL,FString & Error)
```

[Разбор связанной реализации](symbols-0799.md#sym-798871)

Комментарий исходника

```
Implements custom loading logic to support listening server
```

<a id="sym-802426"></a>

## UDisplayClusterGameEngine::PendingLevelUpdate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 87 · prototype

```
void UDisplayClusterGameEngine::PendingLevelUpdate(FWorldContext & Context,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798872)

Комментарий исходника

```
Custom logic to update PendingLevel in order to support listening server
```

<a id="sym-802427"></a>

## UDisplayClusterGameEngine::ModifyCVars

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterGameEngine.h, строка 90 · prototype

```
void UDisplayClusterGameEngine::ModifyCVars()
```

[Разбор связанной реализации](symbols-0799.md#sym-798873)

Комментарий исходника

```
Sets up CVars
```

<a id="sym-802428"></a>

## ADisplayClusterLightCardActor::ADisplayClusterLightCardActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 73 · prototype

```
ADisplayClusterLightCardActor::ADisplayClusterLightCardActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0799.md#sym-798978)

<a id="sym-802429"></a>

## ADisplayClusterLightCardActor::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 76 · prototype

```
void ADisplayClusterLightCardActor::PostLoad()
```

[Разбор связанной реализации](symbols-0799.md#sym-798980)

<a id="sym-802430"></a>

## ADisplayClusterLightCardActor::OnConstruction

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 77 · prototype

```
void ADisplayClusterLightCardActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0799.md#sym-798981)

<a id="sym-802431"></a>

## ADisplayClusterLightCardActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 78 · prototype

```
void ADisplayClusterLightCardActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0799.md#sym-798982)

<a id="sym-802432"></a>

## ADisplayClusterLightCardActor::Destroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 79 · prototype

```
void ADisplayClusterLightCardActor::Destroyed()
```

[Разбор связанной реализации](symbols-0799.md#sym-798983)

<a id="sym-802433"></a>

## ADisplayClusterLightCardActor::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 82 · prototype

```
void ADisplayClusterLightCardActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0799.md#sym-798984)

<a id="sym-802434"></a>

## ADisplayClusterLightCardActor::ShouldTickIfViewportsOnly

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 83 · function

```
bool ADisplayClusterLightCardActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-802435"></a>

## ADisplayClusterLightCardActor::GetCustomIconName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 84 · prototype

```
FName ADisplayClusterLightCardActor::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798985)

<a id="sym-802436"></a>

## ADisplayClusterLightCardActor::GetLightCardMeshComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 88 · prototype

```
void ADisplayClusterLightCardActor::GetLightCardMeshComponents(TArray<UMeshComponent * > & MeshComponents) const
```

[Разбор связанной реализации](symbols-0799.md#sym-798986)

Комментарий исходника

```
Gets the light card mesh components
```

<a id="sym-802437"></a>

## ADisplayClusterLightCardActor::GetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 91 · prototype

```
UStaticMesh * ADisplayClusterLightCardActor::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0799.md#sym-798987)

Комментарий исходника

```
Returns the current static mesh used by this light card
```

<a id="sym-802438"></a>

## ADisplayClusterLightCardActor::GetLabelComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 94 · function

```
UDisplayClusterLabelComponent * ADisplayClusterLightCardActor::GetLabelComponent() const
```

AST · строки 94–94

```
94 Возвращает LabelComponent
```

<a id="sym-802439"></a>

## ADisplayClusterLightCardActor::SetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 97 · prototype

```
void ADisplayClusterLightCardActor::SetStaticMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0799.md#sym-798988)

Комментарий исходника

```
Sets a new static mesh for the light card
```

<a id="sym-802440"></a>

## ADisplayClusterLightCardActor::UpdateLightCardMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 100 · prototype

```
void ADisplayClusterLightCardActor::UpdateLightCardMaterialInstance()
```

[Разбор связанной реализации](symbols-0799.md#sym-798989)

Комментарий исходника

```
Updates the card's material instance parameters
```

<a id="sym-802441"></a>

## ADisplayClusterLightCardActor::UpdatePolygonTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 103 · prototype

```
void ADisplayClusterLightCardActor::UpdatePolygonTexture()
```

[Разбор связанной реализации](symbols-0799.md#sym-798990)

Комментарий исходника

```
Updates the polygon texture from the polygon points
```

<a id="sym-802442"></a>

## ADisplayClusterLightCardActor::UpdateLightCardVisibility

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 106 · prototype

```
void ADisplayClusterLightCardActor::UpdateLightCardVisibility()
```

[Разбор связанной реализации](symbols-0799.md#sym-798991)

Комментарий исходника

```
Updates the light card actor visibility
```

<a id="sym-802443"></a>

## ADisplayClusterLightCardActor::UpdateUVIndicator

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 109 · prototype

```
void ADisplayClusterLightCardActor::UpdateUVIndicator()
```

[Разбор связанной реализации](symbols-0799.md#sym-798992)

Комментарий исходника

```
Updates the UV Indicator
```

<a id="sym-802444"></a>

## ADisplayClusterLightCardActor::UpdateLightCardPositionToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 112 · prototype

```
void ADisplayClusterLightCardActor::UpdateLightCardPositionToRootActor()
```

[Разбор связанной реализации](symbols-0799.md#sym-798993)

Комментарий исходника

```
Sync the position to the root actor
```

<a id="sym-802445"></a>

## ADisplayClusterLightCardActor::MakeFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 115 · prototype

```
void ADisplayClusterLightCardActor::MakeFlushToWall()
```

[Разбор связанной реализации](symbols-0799.md#sym-798994)

Комментарий исходника

```
Makes the light card flush to the wall
```

<a id="sym-802446"></a>

## ADisplayClusterLightCardActor::SetIsLightCardFlag

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 118 · prototype

```
void ADisplayClusterLightCardActor::SetIsLightCardFlag(bool bNewFlagValue)
```

[Разбор связанной реализации](symbols-0799.md#sym-798995)

Комментарий исходника

```
Configures this light card as a flag
```

<a id="sym-802447"></a>

## ADisplayClusterLightCardActor::IsLightCardFlag

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 121 · function

```
bool ADisplayClusterLightCardActor::IsLightCardFlag() const
```

AST · строки 121–121

```
121 Возвращает bIsLightCardFlag
```

<a id="sym-802448"></a>

## ADisplayClusterLightCardActor::SetIsUVActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 124 · prototype

```
void ADisplayClusterLightCardActor::SetIsUVActor(bool bNewUVValue)
```

[Разбор связанной реализации](symbols-0799.md#sym-798996)

Комментарий исходника

```
Configures this light card as a UV actor
```

<a id="sym-802449"></a>

## ADisplayClusterLightCardActor::ShowLightCardLabel

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 127 · prototype

```
void ADisplayClusterLightCardActor::ShowLightCardLabel(const FDisplayClusterLabelConfiguration & InLabelConfiguration)
```

[Разбор связанной реализации](symbols-0799.md#sym-798997)

Комментарий исходника

```
Configure light card labels
```

<a id="sym-802450"></a>

## ADisplayClusterLightCardActor::ShowLightCardLabel

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 131 · prototype

```
void ADisplayClusterLightCardActor::ShowLightCardLabel(bool bValue,float ScaleValue,ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-798998)

Комментарий исходника

```
Show or hide the light card label
```

<a id="sym-802451"></a>

## ADisplayClusterLightCardActor::SetWeakRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 134 · prototype

```
void ADisplayClusterLightCardActor::SetWeakRootActorOwner(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-798999)

Комментарий исходника

```
Set a weak root actor owner. This should be used on legacy light cards that don't have StageActorComponent->RootActor set
```

<a id="sym-802452"></a>

## ADisplayClusterLightCardActor::SetRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 137 · prototype

```
void ADisplayClusterLightCardActor::SetRootActorOwner(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0799.md#sym-799000)

Комментарий исходника

```
Set the root actor of the stage actor component
```

<a id="sym-802453"></a>

## ADisplayClusterLightCardActor::GetRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 140 · prototype

```
ADisplayClusterRootActor * ADisplayClusterLightCardActor::GetRootActorOwner() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799001)

Комментарий исходника

```
Return the root actor owner of the light card
```

<a id="sym-802454"></a>

## ADisplayClusterLightCardActor::GetStageActorComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 143 · prototype

```
UDisplayClusterStageActorComponent * ADisplayClusterLightCardActor::GetStageActorComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799002)

Комментарий исходника

```
Retrieve the stage actor component
```

<a id="sym-802455"></a>

## ADisplayClusterLightCardActor::AddToLightCardLayer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 147 · prototype

```
void ADisplayClusterLightCardActor::AddToLightCardLayer(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799003)

Комментарий исходника

```
Add this light card to a light card layer on the given root actor
```

<a id="sym-802456"></a>

## ADisplayClusterLightCardActor::AddToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 150 · prototype

```
void ADisplayClusterLightCardActor::AddToRootActor(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799004)

Комментарий исходника

```
Add this light card to a root actor
```

<a id="sym-802457"></a>

## ADisplayClusterLightCardActor::RemoveFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 153 · prototype

```
void ADisplayClusterLightCardActor::RemoveFromRootActor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799005)

Комментарий исходника

```
Remove this light card from the root actor
```

<a id="sym-802458"></a>

## ADisplayClusterLightCardActor::UpdateStageActorTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 157 · prototype

```
void ADisplayClusterLightCardActor::UpdateStageActorTransform()
```

[Разбор связанной реализации](symbols-0800.md#sym-799006)

Комментарий исходника

```
Updates the Light Card transform based on its positional properties (Lat, Long, etc.)
```

<a id="sym-802459"></a>

## ADisplayClusterLightCardActor::GetStageActorTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 162 · prototype

```
FTransform ADisplayClusterLightCardActor::GetStageActorTransform(bool bRemoveOrigin=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799007)

Комментарий исходника

```
Gets the transform in world space of the light card component
```

<a id="sym-802460"></a>

## ADisplayClusterLightCardActor::GetBoxBounds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 165 · prototype

```
FBox ADisplayClusterLightCardActor::GetBoxBounds(bool bLocalSpace=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799008)

Комментарий исходника

```
Gets the object oriented bounding box of the light card component
```

<a id="sym-802461"></a>

## ADisplayClusterLightCardActor::SetLongitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 167 · prototype

```
void ADisplayClusterLightCardActor::SetLongitude(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799009)

<a id="sym-802462"></a>

## ADisplayClusterLightCardActor::GetLongitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 168 · prototype

```
double ADisplayClusterLightCardActor::GetLongitude() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799010)

<a id="sym-802463"></a>

## ADisplayClusterLightCardActor::SetLatitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 170 · prototype

```
void ADisplayClusterLightCardActor::SetLatitude(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799011)

<a id="sym-802464"></a>

## ADisplayClusterLightCardActor::GetLatitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 171 · prototype

```
double ADisplayClusterLightCardActor::GetLatitude() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799012)

<a id="sym-802465"></a>

## ADisplayClusterLightCardActor::SetDistanceFromCenter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 173 · prototype

```
void ADisplayClusterLightCardActor::SetDistanceFromCenter(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799013)

<a id="sym-802466"></a>

## ADisplayClusterLightCardActor::GetDistanceFromCenter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 174 · prototype

```
double ADisplayClusterLightCardActor::GetDistanceFromCenter() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799014)

<a id="sym-802467"></a>

## ADisplayClusterLightCardActor::SetSpin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 176 · prototype

```
void ADisplayClusterLightCardActor::SetSpin(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799015)

<a id="sym-802468"></a>

## ADisplayClusterLightCardActor::GetSpin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 177 · prototype

```
double ADisplayClusterLightCardActor::GetSpin() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799017)

<a id="sym-802469"></a>

## ADisplayClusterLightCardActor::SetPitch

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 179 · prototype

```
void ADisplayClusterLightCardActor::SetPitch(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799016)

<a id="sym-802470"></a>

## ADisplayClusterLightCardActor::GetPitch

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 180 · prototype

```
double ADisplayClusterLightCardActor::GetPitch() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799018)

<a id="sym-802471"></a>

## ADisplayClusterLightCardActor::SetYaw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 182 · prototype

```
void ADisplayClusterLightCardActor::SetYaw(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799019)

<a id="sym-802472"></a>

## ADisplayClusterLightCardActor::GetYaw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 183 · prototype

```
double ADisplayClusterLightCardActor::GetYaw() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799020)

<a id="sym-802473"></a>

## ADisplayClusterLightCardActor::SetRadialOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 185 · prototype

```
void ADisplayClusterLightCardActor::SetRadialOffset(double InValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799021)

<a id="sym-802474"></a>

## ADisplayClusterLightCardActor::GetRadialOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 186 · prototype

```
double ADisplayClusterLightCardActor::GetRadialOffset() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799022)

<a id="sym-802475"></a>

## ADisplayClusterLightCardActor::IsUVActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 188 · prototype

```
bool ADisplayClusterLightCardActor::IsUVActor() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799023)

<a id="sym-802476"></a>

## ADisplayClusterLightCardActor::SetOrigin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 190 · prototype

```
void ADisplayClusterLightCardActor::SetOrigin(const FTransform & InOrigin)
```

[Разбор связанной реализации](symbols-0800.md#sym-799024)

<a id="sym-802477"></a>

## ADisplayClusterLightCardActor::GetOrigin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 191 · prototype

```
FTransform ADisplayClusterLightCardActor::GetOrigin() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799025)

<a id="sym-802478"></a>

## ADisplayClusterLightCardActor::SetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 193 · prototype

```
void ADisplayClusterLightCardActor::SetScale(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0800.md#sym-799026)

<a id="sym-802479"></a>

## ADisplayClusterLightCardActor::GetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 194 · prototype

```
FVector2D ADisplayClusterLightCardActor::GetScale() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799027)

<a id="sym-802480"></a>

## ADisplayClusterLightCardActor::SetAlwaysFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 196 · function

```
void ADisplayClusterLightCardActor::SetAlwaysFlushToWall(bool bInAlwaysFlushToWall)
```

Выполняет присваивание bAlwaysFlushToWall из bInAlwaysFlushToWall. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в bAlwaysFlushToWall значение bInAlwaysFlushToWall
```

<a id="sym-802481"></a>

## ADisplayClusterLightCardActor::IsAlwaysFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 197 · function

```
bool ADisplayClusterLightCardActor::IsAlwaysFlushToWall() const
```

AST · строки 197–197

```
197 Возвращает bAlwaysFlushToWall
```

<a id="sym-802482"></a>

## ADisplayClusterLightCardActor::SetUVCoordinates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 198 · prototype

```
void ADisplayClusterLightCardActor::SetUVCoordinates(const FVector2D & InUVCoordinates)
```

[Разбор связанной реализации](symbols-0800.md#sym-799028)

<a id="sym-802483"></a>

## ADisplayClusterLightCardActor::GetUVCoordinates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 199 · prototype

```
FVector2D ADisplayClusterLightCardActor::GetUVCoordinates() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799029)

<a id="sym-802484"></a>

## ADisplayClusterLightCardActor::GetPositionalProperties

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 201 · prototype

```
void ADisplayClusterLightCardActor::GetPositionalProperties(FPositionalPropertyArray & OutPropertyPairs) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799030)

<a id="sym-802485"></a>

## ADisplayClusterLightCardActor::GetExtenderNameToComponentMapMemberName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 299 · function

```
FName ADisplayClusterLightCardActor::GetExtenderNameToComponentMapMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADisplayClusterLightCardActor, ExtenderNameToComponentMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает GET_MEMBER_NAME_CHECKED(ADisplayClusterLightCardActor, ExtenderNameToComponentMap)
```

<a id="sym-802486"></a>

## ADisplayClusterLightCardActor::CreateComponentsForExtenders

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 306 · prototype

```
void ADisplayClusterLightCardActor::CreateComponentsForExtenders()
```

[Разбор связанной реализации](symbols-0800.md#sym-799031)

Комментарий исходника

```
Creates components for IDisplayClusterLightCardActorExtender
```

<a id="sym-802487"></a>

## ADisplayClusterLightCardActor::CleanUpComponentsForExtenders

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 309 · prototype

```
void ADisplayClusterLightCardActor::CleanUpComponentsForExtenders()
```

[Разбор связанной реализации](symbols-0800.md#sym-799032)

Комментарий исходника

```
Removes components that were added by IDisplayClusterLightCardActorExtender
```

<a id="sym-802488"></a>

## ADisplayClusterLightCardActor::RemoveFromRootActorList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 312 · prototype

```
void ADisplayClusterLightCardActor::RemoveFromRootActorList(ADisplayClusterRootActor * RootActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799033)

Комментарий исходника

```
Removes this actor from a root actor's ShowOnlyList.Actors, if possible.
```

<a id="sym-802489"></a>

## ADisplayClusterLightCardActor::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterLightCardActor.h, строка 316 · prototype

```
void ADisplayClusterLightCardActor::OnLevelActorDeleted(AActor * DeletedActor)
```

[Разбор связанной реализации](symbols-0800.md#sym-799034)

Комментарий исходника

```
Called when a level actor is deleted
```

<a id="sym-802490"></a>

## UDisplayClusterPlayerInput::UDisplayClusterPlayerInput

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterPlayerInput.h, строка 23 · prototype

```
UDisplayClusterPlayerInput::UDisplayClusterPlayerInput()
```

[Разбор связанной реализации](symbols-0799.md#sym-798874)

<a id="sym-802491"></a>

## UDisplayClusterPlayerInput::ProcessInputStack

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterPlayerInput.h, строка 28 · prototype

```
void UDisplayClusterPlayerInput::ProcessInputStack(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-0799.md#sym-798875)

Комментарий исходника

```
Process the frame's input events given the current input component stack.
```

<a id="sym-802492"></a>

## UDisplayClusterPlayerInput::ProcessPolicy_ReplicatePrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterPlayerInput.h, строка 33 · prototype

```
void UDisplayClusterPlayerInput::ProcessPolicy_ReplicatePrimary(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-0799.md#sym-798878)

Комментарий исходника

```
Performs sync logic where all input data from the primary node is replicated to all other nodes
```

<a id="sym-802493"></a>

## UDisplayClusterPlayerInput::SerializeKeyStateMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterPlayerInput.h, строка 38 · prototype

```
bool UDisplayClusterPlayerInput::SerializeKeyStateMap(TMap<FString,TArray<uint8>> & OutKeyStateMap)
```

[Разбор связанной реализации](symbols-0799.md#sym-798876)

Комментарий исходника

```
Auxiliary function that serializes whole input data into a byte stream
```

<a id="sym-802494"></a>

## UDisplayClusterPlayerInput::DeserializeKeyStateMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterPlayerInput.h, строка 41 · prototype

```
bool UDisplayClusterPlayerInput::DeserializeKeyStateMap(const TMap<FString,TArray<uint8>> & InKeyStateMap)
```

[Разбор связанной реализации](symbols-0799.md#sym-798877)

Комментарий исходника

```
Aux function that deserializes whole input data from a map
```

<a id="sym-802495"></a>

## ADisplayClusterRootActor::ADisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 60 · prototype

```
ADisplayClusterRootActor::ADisplayClusterRootActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799070)

<a id="sym-802496"></a>

## ADisplayClusterRootActor::~ADisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 61 · prototype

```
ADisplayClusterRootActor::~ADisplayClusterRootActor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799071)

<a id="sym-802497"></a>

## ADisplayClusterRootActor::InitializeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 69 · prototype

```
void ADisplayClusterRootActor::InitializeFromConfig(UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799084)

Комментарий исходника

```
Initialializes the instance with specified config data

@param ConfigData - Configuration data
```

<a id="sym-802498"></a>

## ADisplayClusterRootActor::OverrideFromConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 76 · prototype

```
void ADisplayClusterRootActor::OverrideFromConfig(UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799085)

Комментарий исходника

```
Cherry picking settings from a specified config data

@param ConfigData - Configuration data
```

<a id="sym-802499"></a>

## ADisplayClusterRootActor::UpdateConfigDataInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 85 · prototype

```
void ADisplayClusterRootActor::UpdateConfigDataInstance(UDisplayClusterConfigurationData * ConfigDataTemplate,bool bForceRecreate=false)
```

[Разбор связанной реализации](symbols-0800.md#sym-799086)

Комментарий исходника

```
Update or create the config data object. The config sub object is only instantiated once.
Subsequent calls will only update ConfigDataName unless bForceRecreate is true.

@param ConfigDataTemplate The config template to use for this actors' config data object.
@param bForceRecreate Deep copies properties from the config data template to this actors' config data object.
```

<a id="sym-802500"></a>

## ADisplayClusterRootActor::IsPrimaryRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 88 · prototype

```
bool ADisplayClusterRootActor::IsPrimaryRootActor() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799078)

Комментарий исходника

```
Returns true if this RootActor is used as the primary RootActor in the DC GameManager.
```

<a id="sym-802501"></a>

## ADisplayClusterRootActor::IsPrimaryRootActorForPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 91 · prototype

```
bool ADisplayClusterRootActor::IsPrimaryRootActorForPIE() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799079)

Комментарий исходника

```
Returns true if this RootActor is primary and should be displayed in PIE mode.
```

<a id="sym-802502"></a>

## ADisplayClusterRootActor::IsRunningPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 94 · prototype

```
bool ADisplayClusterRootActor::IsRunningPIE() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799080)

Комментарий исходника

```
Returns true if this RootActor is running in PIE mode.
```

<a id="sym-802503"></a>

## ADisplayClusterRootActor::IsRunningGameOrPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 97 · prototype

```
bool ADisplayClusterRootActor::IsRunningGameOrPIE() const
```

Комментарий исходника

```
Returns true if this RootActor is running in game or in PIE mode.
```

<a id="sym-802504"></a>

## ADisplayClusterRootActor::IsRunningDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 100 · prototype

```
bool ADisplayClusterRootActor::IsRunningDisplayCluster() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799081)

Комментарий исходника

```
Returns true if this RootActor is running in DC mode.
```

<a id="sym-802505"></a>

## ADisplayClusterRootActor::OverrideRootActorProperties

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 103 · prototype

```
void ADisplayClusterRootActor::OverrideRootActorProperties(const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides)
```

[Разбор связанной реализации](symbols-0800.md#sym-799128)

Комментарий исходника

```
Override properties of this root actor.
```

<a id="sym-802506"></a>

## ADisplayClusterRootActor::GetDefaultConfigDataFromAsset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 105 · prototype

```
UDisplayClusterConfigurationData * ADisplayClusterRootActor::GetDefaultConfigDataFromAsset() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799087)

<a id="sym-802507"></a>

## ADisplayClusterRootActor::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 106 · prototype

```
UDisplayClusterConfigurationData * ADisplayClusterRootActor::GetConfigData() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799088)

<a id="sym-802508"></a>

## ADisplayClusterRootActor::GetHiddenInGamePrimitives

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 109 · prototype

```
bool ADisplayClusterRootActor::GetHiddenInGamePrimitives(TSet<FPrimitiveComponentId> & OutPrimitives)
```

[Разбор связанной реализации](symbols-0800.md#sym-799093)

Комментарий исходника

```
Return hidden in game privitives set
```

<a id="sym-802509"></a>

## ADisplayClusterRootActor::FindPrimitivesByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 120 · prototype

```
bool ADisplayClusterRootActor::FindPrimitivesByName(const TArray<FString> & InNames,TSet<FPrimitiveComponentId> & OutPrimitives,bool bForceHide=false)
```

[Разбор связанной реализации](symbols-0800.md#sym-799092)

Комментарий исходника

```
Collect UActorComponent primitives by names.
Note: Components must have bHiddenInGame set to true.

@param InNames       - The names of the primitives to be searched for.
@param OutPrimitives - (out) An array with the primitives that were found.
@param bForceHide    - (opt) if true, collects components with any value of the bHiddenInGame property.

@return true if any primitives were found.
```

<a id="sym-802510"></a>

## ADisplayClusterRootActor::IsBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 122 · prototype

```
bool ADisplayClusterRootActor::IsBlueprint() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799104)

<a id="sym-802511"></a>

## ADisplayClusterRootActor::GetSyncTickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 124 · function

```
UDisplayClusterSyncTickComponent * ADisplayClusterRootActor::GetSyncTickComponent() const
```

AST · строки 124–127

```
126 Возвращает SyncTickComponent
```

<a id="sym-802512"></a>

## ADisplayClusterRootActor::GetStageSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 129 · prototype

```
const FDisplayClusterConfigurationICVFX_StageSettings & ADisplayClusterRootActor::GetStageSettings() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799082)

<a id="sym-802513"></a>

## ADisplayClusterRootActor::GetRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 130 · prototype

```
const FDisplayClusterConfigurationRenderFrame & ADisplayClusterRootActor::GetRenderFrameSettings() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799083)

<a id="sym-802514"></a>

## ADisplayClusterRootActor::TickPreviewRenderer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 133 · prototype

```
void ADisplayClusterRootActor::TickPreviewRenderer()
```

[Разбор связанной реализации](symbols-0800.md#sym-799108)

Комментарий исходника

```
The Tick() function that calls the preview renderer for this root actor.
```

<a id="sym-802515"></a>

## ADisplayClusterRootActor::GetRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 139 · function

```
EDisplayClusterRenderFrameMode ADisplayClusterRootActor::GetRenderMode() const
```

AST · строки 139–142

```
141 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-802516"></a>

## ADisplayClusterRootActor::GetPreviewRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 146 · function

```
EDisplayClusterRenderFrameMode ADisplayClusterRootActor::GetPreviewRenderMode() const
```

AST · строки 146–149

```
148 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-802517"></a>

## ADisplayClusterRootActor::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 155 · prototype

```
void ADisplayClusterRootActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0800.md#sym-799105)

Комментарий исходника

```

AActor
```

<a id="sym-802518"></a>

## ADisplayClusterRootActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 156 · prototype

```
void ADisplayClusterRootActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0800.md#sym-799106)

<a id="sym-802519"></a>

## ADisplayClusterRootActor::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 157 · prototype

```
void ADisplayClusterRootActor::PostLoad()
```

[Разбор связанной реализации](symbols-0800.md#sym-799110)

<a id="sym-802520"></a>

## ADisplayClusterRootActor::PostActorCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 158 · prototype

```
void ADisplayClusterRootActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0800.md#sym-799111)

<a id="sym-802521"></a>

## ADisplayClusterRootActor::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 159 · prototype

```
void ADisplayClusterRootActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799112)

<a id="sym-802522"></a>

## ADisplayClusterRootActor::BeginDestroy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 160 · prototype

```
void ADisplayClusterRootActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0800.md#sym-799114)

<a id="sym-802523"></a>

## ADisplayClusterRootActor::Destroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 161 · prototype

```
void ADisplayClusterRootActor::Destroyed()
```

[Разбор связанной реализации](symbols-0800.md#sym-799113)

<a id="sym-802524"></a>

## ADisplayClusterRootActor::RerunConstructionScripts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 163 · prototype

```
void ADisplayClusterRootActor::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-0800.md#sym-799133)

<a id="sym-802525"></a>

## ADisplayClusterRootActor::InitializeRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 167 · prototype

```
void ADisplayClusterRootActor::InitializeRootActor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799095)

Комментарий исходника

```
Initializes the actor on spawn and load
```

<a id="sym-802526"></a>

## ADisplayClusterRootActor::BuildHierarchy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 170 · prototype

```
bool ADisplayClusterRootActor::BuildHierarchy()
```

[Разбор связанной реализации](symbols-0800.md#sym-799099)

Комментарий исходника

```
Creates all hierarchy objects declared in a config file
```

<a id="sym-802527"></a>

## ADisplayClusterRootActor::SetLightCardOwnership

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 173 · prototype

```
void ADisplayClusterRootActor::SetLightCardOwnership()
```

[Разбор связанной реализации](symbols-0800.md#sym-799100)

Комментарий исходника

```
Determine which light card actors are owned by this root actor
```

<a id="sym-802528"></a>

## ADisplayClusterRootActor::GetFlushPositionAndNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 177 · prototype

```
bool ADisplayClusterRootActor::GetFlushPositionAndNormal(const FVector & WorldPosition,FVector & OutPosition,FVector & OutNormal)
```

[Разбор связанной реализации](symbols-0800.md#sym-799101)

<a id="sym-802529"></a>

## ADisplayClusterRootActor::MakeStageActorFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 180 · prototype

```
bool ADisplayClusterRootActor::MakeStageActorFlushToWall(const TScriptInterface<IDisplayClusterStageActor> & StageActor,double DesiredOffsetFromFlush=0.0f)
```

[Разбор связанной реализации](symbols-0800.md#sym-799102)

<a id="sym-802530"></a>

## ADisplayClusterRootActor::GetDistanceToStageGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 190 · prototype

```
bool ADisplayClusterRootActor::GetDistanceToStageGeometry(const FVector & WorldPosition,const FVector & WorldDirection,float & OutDistance) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799103)

Комментарий исходника

```
Gets the distance from a world position to the stage's geometry along the specified direction, if there is an intersection
@param WorldPosition - The world position to measure the distance from
@param WorldDirection - The direction to find the distance to the geometry along
@param OutDistance - The distance to the stage geometry from the specified point
@return True if an intersection point from WorldPosition along WorldDirection was found, false if not
```

<a id="sym-802531"></a>

## ADisplayClusterRootActor::GetStageGeometryComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 193 · function

```
UDisplayClusterStageGeometryComponent * ADisplayClusterRootActor::GetStageGeometryComponent() const
```

AST · строки 193–193

```
193 Возвращает StageGeometryComponent
```

<a id="sym-802532"></a>

## ADisplayClusterRootActor::GetDefaultCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 196 · prototype

```
UDisplayClusterCameraComponent * ADisplayClusterRootActor::GetDefaultCamera() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799115)

<a id="sym-802533"></a>

## ADisplayClusterRootActor::GetDefaultDisplayDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 200 · prototype

```
UDisplayClusterDisplayDeviceBaseComponent * ADisplayClusterRootActor::GetDefaultDisplayDevice() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799117)

Комментарий исходника

```
Retrieve the default display device, creating it if it doesn't exist
```

<a id="sym-802534"></a>

## ADisplayClusterRootActor::GetLineBatchComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 203 · prototype

```
ULineBatchComponent * ADisplayClusterRootActor::GetLineBatchComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799118)

Комментарий исходника

```
Retrieve the line batch component.
```

<a id="sym-802535"></a>

## ADisplayClusterRootActor::GetCommonViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 210 · prototype

```
USceneComponent * ADisplayClusterRootActor::GetCommonViewPoint() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799119)

Комментарий исходника

```
Get the view point most commonly used by viewports in this cluster.
If no viewports override the camera, this returns the default camera, or if there isn't one, the actor's root component.
```

<a id="sym-802536"></a>

## ADisplayClusterRootActor::SetReplaceTextureFlagForAllViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 213 · prototype

```
bool ADisplayClusterRootActor::SetReplaceTextureFlagForAllViewports(bool bReplace)
```

[Разбор связанной реализации](symbols-0800.md#sym-799121)

<a id="sym-802537"></a>

## ADisplayClusterRootActor::SetFreezeOuterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 216 · prototype

```
bool ADisplayClusterRootActor::SetFreezeOuterViewports(bool bEnable)
```

[Разбор связанной реализации](symbols-0800.md#sym-799122)

<a id="sym-802538"></a>

## ADisplayClusterRootActor::GetComponentByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 219 · function

```
TComp * ADisplayClusterRootActor::GetComponentByName(const FString & ComponentName) const
```

AST · строки 219–236

```
221 Операция — static_assert(std::is_base_of<UActorComponent, TComp>::value, "TComp is not derived from UActorComponent");
223 Объявляет — TArray<TComp*> FoundComponents;
224 Вызывает this->GetComponents<TComp>(FoundComponents, false)
226 Перебор — for (TComp* Component : FoundComponents)
229   Если (Component->GetName().Equals(ComponentName, ESearchCase::IgnoreCase))
231     Возвращает Component
235 Возвращает nullptr
```

<a id="sym-802539"></a>

## ADisplayClusterRootActor::UpdateProceduralMeshComponentData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 244 · prototype

```
void ADisplayClusterRootActor::UpdateProceduralMeshComponentData(const UProceduralMeshComponent * InProceduralMeshComponent=nullptr)
```

[Разбор связанной реализации](symbols-0800.md#sym-799096)

Комментарий исходника

```
Update the geometry of the procedural mesh component(s) referenced inside nDisplay

@param InProceduralMeshComponent - (optional) Mark the specified procedural mesh component, not all
```

<a id="sym-802540"></a>

## ADisplayClusterRootActor::SetPreviewEnablePostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 253 · prototype

```
void ADisplayClusterRootActor::SetPreviewEnablePostProcess(const bool bNewPreviewEnablePostProcess)
```

[Разбор связанной реализации](symbols-0800.md#sym-799097)

Комментарий исходника

```
Blueprint setter for the PreviewEnablePostProcess property. Makes sure preview pipeline is updated properly.

@param bNewPreviewEnablePostProcess - Desired new property value.
```

<a id="sym-802541"></a>

## ADisplayClusterRootActor::SetPreviewEnableHoldoutComposite

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 261 · prototype

```
void ADisplayClusterRootActor::SetPreviewEnableHoldoutComposite(const bool bNewPreviewEnableHoldoutComposite)
```

[Разбор связанной реализации](symbols-0800.md#sym-799098)

Комментарий исходника

```
Blueprint setter for the PreviewEnableHoldoutComposite property. Makes sure preview pipeline is updated properly.

@param bNewbPreviewEnableHoldoutComposite - Desired new property value.
```

<a id="sym-802542"></a>

## ADisplayClusterRootActor::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 265 · prototype

```
IDisplayClusterViewportManager * ADisplayClusterRootActor::GetViewportManager() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799073)

Комментарий исходника

```
Get ViewportManager API.
```

<a id="sym-802543"></a>

## ADisplayClusterRootActor::GetOrCreateViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 268 · prototype

```
IDisplayClusterViewportManager * ADisplayClusterRootActor::GetOrCreateViewportManager()
```

[Разбор связанной реализации](symbols-0800.md#sym-799074)

Комментарий исходника

```
Get or Create ViewportManager API.
```

<a id="sym-802544"></a>

## ADisplayClusterRootActor::RemoveViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 271 · prototype

```
void ADisplayClusterRootActor::RemoveViewportManager()
```

[Разбор связанной реализации](symbols-0800.md#sym-799077)

Комментарий исходника

```
Release the viewport manager instance, if it exists.
```

<a id="sym-802545"></a>

## ADisplayClusterRootActor::GetViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 274 · prototype

```
IDisplayClusterViewportConfiguration * ADisplayClusterRootActor::GetViewportConfiguration() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799076)

Комментарий исходника

```
Get ViewportConfiguration API.
```

<a id="sym-802546"></a>

## ADisplayClusterRootActor::GetCurrentConfigDataMemberName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 276 · function

```
FName ADisplayClusterRootActor::GetCurrentConfigDataMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADisplayClusterRootActor, CurrentConfigData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, CurrentConfigData)
```

<a id="sym-802547"></a>

## ADisplayClusterRootActor::GetViewportManagerImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 283 · prototype

```
FDisplayClusterViewportManager * ADisplayClusterRootActor::GetViewportManagerImpl() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799075)

Комментарий исходника

```
Get ViewportManager API.
```

<a id="sym-802548"></a>

## ADisplayClusterRootActor::ResetEntireClusterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 286 · prototype

```
void ADisplayClusterRootActor::ResetEntireClusterPreviewRendering()
```

[Разбор связанной реализации](symbols-0800.md#sym-799072)

Комментарий исходника

```
Reset preview rendering.
```

<a id="sym-802549"></a>

## ADisplayClusterRootActor::GetTypedPrimitives

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 435 · prototype

```
void ADisplayClusterRootActor::GetTypedPrimitives(TSet<FPrimitiveComponentId> & OutPrimitives,const TArray<FString> * InCompNames=nullptr,bool bForceHide=false,bool bCollectChildrenVisualizationComponent=true) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799091)

<a id="sym-802550"></a>

## ADisplayClusterRootActor::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 450 · prototype

```
void ADisplayClusterRootActor::AddReferencedObjects(class UObject * InThis,class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0800.md#sym-799127)

Комментарий исходника

```
UObject interface
```

<a id="sym-802551"></a>

## ADisplayClusterRootActor::IsInnerFrustumEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 453 · prototype

```
bool ADisplayClusterRootActor::IsInnerFrustumEnabled(const FString & InnerFrustumID) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799089)

<a id="sym-802552"></a>

## ADisplayClusterRootActor::GetInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 457 · prototype

```
int ADisplayClusterRootActor::GetInnerFrustumPriority(const FString & InnerFrustumID) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799090)

Комментарий исходника

```
Return inner frustum priority by InnerFrustum name (from InnerFrustumPriority property)
return -1, if not defined
```

<a id="sym-802553"></a>

## ADisplayClusterRootActor::GetWorldDeltaSeconds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 459 · function

```
float ADisplayClusterRootActor::GetWorldDeltaSeconds() const
```

AST · строки 459–462

```
461 Возвращает LastDeltaSecondsValue
```

<a id="sym-802554"></a>

## ADisplayClusterRootActor::GetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 468 · prototype

```
FDisplayClusterViewport_PreviewSettings ADisplayClusterRootActor::GetPreviewSettings(bool bIgnorePreviewSetttingsSource=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799109)

Комментарий исходника

```
Get current settings for preview rendering.

@param bIgnorePreviewSetttingsSource - if true, the PreviewSettingsSource is ignored
```

<a id="sym-802555"></a>

## ADisplayClusterRootActor::PreparePreviewRendererSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 478 · prototype

```
bool ADisplayClusterRootActor::PreparePreviewRendererSettings(FDisplayClusterViewport_PreviewSettings & OutPreviewSettings) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799107)

Комментарий исходника

```
Prepares new preview settings.
(Access preview settings as read-only data; does not alter DCRA)

@param OutPreviewSettings  Filled with the prepared settings.
@return True if preview rendering should proceed, false otherwise.
```

<a id="sym-802556"></a>

## ADisplayClusterRootActor::GetInternalDisplayDeviceName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 607 · prototype

```
FName ADisplayClusterRootActor::GetInternalDisplayDeviceName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799116)

Комментарий исходника

```
The name the internal default display device uses.
```

<a id="sym-802557"></a>

## ADisplayClusterRootActor::EnableEditorRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 617 · function

```
void ADisplayClusterRootActor::EnableEditorRender(bool bValue)
```

AST · строки 617–617

```
617 Пустое тело функции.
```

<a id="sym-802558"></a>

## ADisplayClusterRootActor::IsEditorRenderEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 621 · function

```
bool ADisplayClusterRootActor::IsEditorRenderEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 621–621

```
621 Возвращает false
```

<a id="sym-802559"></a>

## ADisplayClusterRootActor::DECLARE_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 624 · prototype

```
ADisplayClusterRootActor::DECLARE_DELEGATE(FOnPreviewUpdated)
```

Явное объявление · строки 624–624

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreviewUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-802560"></a>

## ADisplayClusterRootActor::ShouldTickIfViewportsOnly

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 628 · function

```
bool ADisplayClusterRootActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 628–628

```
628 Возвращает true
```

<a id="sym-802561"></a>

## ADisplayClusterRootActor::GetOnPreviewGenerated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 631 · function

```
FOnPreviewUpdated & ADisplayClusterRootActor::GetOnPreviewGenerated()
```

Границы Ctags · строки 631–631

```
631 Возвращает DeprecatedPreviewDelegate
```

<a id="sym-802562"></a>

## ADisplayClusterRootActor::GetOnPreviewDestroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 634 · function

```
FOnPreviewUpdated & ADisplayClusterRootActor::GetOnPreviewDestroyed()
```

Границы Ctags · строки 634–634

```
634 Возвращает DeprecatedPreviewDelegate
```

<a id="sym-802563"></a>

## ADisplayClusterRootActor::IsPreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 638 · function

```
bool ADisplayClusterRootActor::IsPreviewEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 638–638

```
638 Возвращает false
```

<a id="sym-802564"></a>

## ADisplayClusterRootActor::IsPreviewDrawnToScreens

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 642 · function

```
bool ADisplayClusterRootActor::IsPreviewDrawnToScreens() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 642–642

```
642 Возвращает false
```

<a id="sym-802565"></a>

## ADisplayClusterRootActor::Constructor_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 644 · prototype

```
void ADisplayClusterRootActor::Constructor_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799134)

<a id="sym-802566"></a>

## ADisplayClusterRootActor::Destructor_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 645 · prototype

```
void ADisplayClusterRootActor::Destructor_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799135)

<a id="sym-802567"></a>

## ADisplayClusterRootActor::RenderPreview_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 649 · function

```
void ADisplayClusterRootActor::RenderPreview_Editor()
```

Границы Ctags · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-802568"></a>

## ADisplayClusterRootActor::PostLoad_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 651 · prototype

```
void ADisplayClusterRootActor::PostLoad_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799137)

<a id="sym-802569"></a>

## ADisplayClusterRootActor::PostActorCreated_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 652 · prototype

```
void ADisplayClusterRootActor::PostActorCreated_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799136)

<a id="sym-802570"></a>

## ADisplayClusterRootActor::EndPlay_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 653 · prototype

```
void ADisplayClusterRootActor::EndPlay_Editor(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799138)

<a id="sym-802571"></a>

## ADisplayClusterRootActor::BeginDestroy_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 654 · prototype

```
void ADisplayClusterRootActor::BeginDestroy_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799140)

<a id="sym-802572"></a>

## ADisplayClusterRootActor::Destroyed_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 655 · prototype

```
void ADisplayClusterRootActor::Destroyed_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799139)

<a id="sym-802573"></a>

## ADisplayClusterRootActor::RerunConstructionScripts_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 656 · prototype

```
void ADisplayClusterRootActor::RerunConstructionScripts_Editor()
```

[Разбор связанной реализации](symbols-0800.md#sym-799141)

<a id="sym-802574"></a>

## ADisplayClusterRootActor::ResetPreviewComponents_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 660 · function

```
void ADisplayClusterRootActor::ResetPreviewComponents_Editor(bool bInRestoreSceneMaterial)
```

AST · строки 660–660

```
660 Пустое тело функции.
```

<a id="sym-802575"></a>

## ADisplayClusterRootActor::GetPreviewComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 663 · function

```
class:UDisplayClusterPreviewComponent * ADisplayClusterRootActor::GetPreviewComponent(const FString & NodeId,const FString & ViewportId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 663–663

```
663 Возвращает nullptr
```

<a id="sym-802576"></a>

## ADisplayClusterRootActor::UpdatePreviewComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 666 · function

```
void ADisplayClusterRootActor::UpdatePreviewComponents()
```

AST · строки 666–666

```
666 Пустое тело функции.
```

<a id="sym-802577"></a>

## ADisplayClusterRootActor::ReleasePreviewComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 668 · function

```
void ADisplayClusterRootActor::ReleasePreviewComponents()
```

AST · строки 668–668

```
668 Пустое тело функции.
```

<a id="sym-802578"></a>

## ADisplayClusterRootActor::SubscribeToPostProcessRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 680 · function

```
int32 ADisplayClusterRootActor::SubscribeToPostProcessRenderTarget(const uint8 * Object)
```

AST · строки 680–680

```
680 Возвращает INDEX_NONE
```

<a id="sym-802579"></a>

## ADisplayClusterRootActor::UnsubscribeFromPostProcessRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 689 · function

```
int32 ADisplayClusterRootActor::UnsubscribeFromPostProcessRenderTarget(const uint8 * Object)
```

AST · строки 689–689

```
689 Возвращает INDEX_NONE
```

<a id="sym-802580"></a>

## ADisplayClusterRootActor::DoObserversNeedPostProcessRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 693 · function

```
bool ADisplayClusterRootActor::DoObserversNeedPostProcessRenderTarget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 693–693

```
693 Возвращает false
```

<a id="sym-802581"></a>

## ADisplayClusterRootActor::ShouldThisFrameOutputPreviewToPostProcessRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 697 · function

```
bool ADisplayClusterRootActor::ShouldThisFrameOutputPreviewToPostProcessRenderTarget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 697–697

```
697 Возвращает false
```

<a id="sym-802582"></a>

## ADisplayClusterRootActor::AddPreviewEnableOverride

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 701 · function

```
void ADisplayClusterRootActor::AddPreviewEnableOverride(const uint8 * Object)
```

Границы Ctags · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-802583"></a>

## ADisplayClusterRootActor::RemovePreviewEnableOverride

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 708 · function

```
void ADisplayClusterRootActor::RemovePreviewEnableOverride(const uint8 * Object)
```

Границы Ctags · строки 708–708

```
708 Пустое тело функции.
```

<a id="sym-802584"></a>

## ADisplayClusterRootActor::GetPreviewRenderTargetRatioMult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 711 · function

```
float ADisplayClusterRootActor::GetPreviewRenderTargetRatioMult() const
```

AST · строки 711–714

```
713 Возвращает PreviewRenderTargetRatioMult
```

<a id="sym-802585"></a>

## ADisplayClusterRootActor::FindPreviewViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 717 · function

```
IDisplayClusterViewport * ADisplayClusterRootActor::FindPreviewViewport(const FString & InViewportId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 717–720

```
719 Возвращает nullptr
```

<a id="sym-802586"></a>

## ADisplayClusterRootActor::GetPreviewRenderTargetableTextures

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 723 · function

```
void ADisplayClusterRootActor::GetPreviewRenderTargetableTextures(const TArray<FString> & InViewportNames,TArray<FTextureRHIRef> & OutTextures)
```

AST · строки 723–724

```
724 Пустое тело функции.
```

<a id="sym-802587"></a>

## ADisplayClusterRootActor::UpdateInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 726 · prototype

```
void ADisplayClusterRootActor::UpdateInnerFrustumPriority()
```

[Разбор связанной реализации](symbols-0800.md#sym-799142)

<a id="sym-802588"></a>

## ADisplayClusterRootActor::ResetInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 727 · prototype

```
void ADisplayClusterRootActor::ResetInnerFrustumPriority()
```

[Разбор связанной реализации](symbols-0800.md#sym-799145)

<a id="sym-802589"></a>

## ADisplayClusterRootActor::IsSelectedInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 729 · prototype

```
bool ADisplayClusterRootActor::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799147)

<a id="sym-802590"></a>

## ADisplayClusterRootActor::SetIsSelectedInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 730 · prototype

```
void ADisplayClusterRootActor::SetIsSelectedInEditor(bool bValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799148)

<a id="sym-802591"></a>

## ADisplayClusterRootActor::IsDefaultPreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 734 · function

```
bool ADisplayClusterRootActor::IsDefaultPreviewEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 734–737

```
736 Возвращает false
```

<a id="sym-802592"></a>

## ADisplayClusterRootActor::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 740 · prototype

```
void ADisplayClusterRootActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799150)

<a id="sym-802593"></a>

## ADisplayClusterRootActor::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 741 · prototype

```
void ADisplayClusterRootActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799151)

<a id="sym-802594"></a>

## ADisplayClusterRootActor::PostEditMove

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 742 · prototype

```
void ADisplayClusterRootActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0800.md#sym-799153)

<a id="sym-802595"></a>

## ADisplayClusterRootActor::PostTransacted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 743 · prototype

```
void ADisplayClusterRootActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799149)

<a id="sym-802596"></a>

## ADisplayClusterRootActor::HandleAssetReload

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 746 · prototype

```
void ADisplayClusterRootActor::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799154)

Комментарий исходника

```
Called when the asset has been reloaded in the editor.
```

<a id="sym-802597"></a>

## ADisplayClusterRootActor::OnEndObjectMovement

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 749 · prototype

```
void ADisplayClusterRootActor::OnEndObjectMovement(UObject & InObject)
```

[Разбор связанной реализации](symbols-0800.md#sym-799155)

Комментарий исходника

```
Raised when any object is moved within a level. Used to update the stage's geometry map if any of its components have been moved
```

<a id="sym-802598"></a>

## ADisplayClusterRootActor::AddRootActorExclusiveLockOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 779 · prototype

```
void ADisplayClusterRootActor::AddRootActorExclusiveLockOwner(const TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> InOwner)
```

[Разбор связанной реализации](symbols-0800.md#sym-799124)

Комментарий исходника

```
Adds InOwner to the exclusive lock holder set.
The DCRA remains locked while at least one live holder is registered.

@param InOwner  The viewport manager acquiring the lock.
```

<a id="sym-802599"></a>

## ADisplayClusterRootActor::RemoveRootActorExclusiveLockOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 786 · prototype

```
void ADisplayClusterRootActor::RemoveRootActorExclusiveLockOwner(const TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> InOwner)
```

[Разбор связанной реализации](symbols-0800.md#sym-799125)

Комментарий исходника

```
Removes InOwner from the exclusive lock holder set.

@param InOwner  The viewport manager releasing the lock.
```

<a id="sym-802600"></a>

## ADisplayClusterRootActor::RemoveRootActorExpiredLockOwners

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 793 · prototype

```
void ADisplayClusterRootActor::RemoveRootActorExpiredLockOwners()
```

[Разбор связанной реализации](symbols-0800.md#sym-799123)

Комментарий исходника

```
Purges stale entries from RootActorExclusiveLockOwners:
 - Expired weak pointers (holder was destroyed).
 - Holders that no longer claim the lock (IsRootActorLockedByThis() returns false).
```

<a id="sym-802601"></a>

## ADisplayClusterRootActor::IsRootActorExclusivelyLocked

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterRootActor.h, строка 802 · prototype

```
bool ADisplayClusterRootActor::IsRootActorExclusivelyLocked() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799126)

Комментарий исходника

```
Returns true while at least one live exclusive lock holder is registered.
While locked:
 - Proxy actors (ICVFX panel, StageApp, etc.) may not use this DCRA.
 - Default scene preview rendering is disabled.
 - PIE rendering is disabled.
```

<a id="sym-802602"></a>

## FDisplayClusterSceneViewExtensionContext::GetRTTI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 16 · function

```
FName FDisplayClusterSceneViewExtensionContext::GetRTTI() const
```

Возвращает результат TEXT с аргументами "FDisplayClusterSceneViewExtensionContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает TEXT("FDisplayClusterSceneViewExtensionContext")
```

<a id="sym-802603"></a>

## FDisplayClusterSceneViewExtensionContext::IsHMDSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 18 · function

```
bool FDisplayClusterSceneViewExtensionContext::IsHMDSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–22

```
21 Возвращает false
```

<a id="sym-802604"></a>

## FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 25 · function

```
FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext()
```

AST · строки 25–27

```
26 Инициализирует — : FSceneViewExtensionContext()
27 Пустое тело функции.
```

<a id="sym-802605"></a>

## FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 29 · function

```
FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext(FViewport * InViewport,const TSharedRef<const IDisplayClusterViewport,ESPMode::ThreadSafe> & InDisplayClusterViewport)
```

AST · строки 29–34

```
32 Инициализирует — : FSceneViewExtensionContext(InViewport) , DisplayClusterViewport(InDisplayClusterViewport)
34 Пустое тело функции.
```

<a id="sym-802606"></a>

## FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 36 · function

```
FDisplayClusterSceneViewExtensionContext::FDisplayClusterSceneViewExtensionContext(FSceneInterface * InScene,const TSharedRef<const IDisplayClusterViewport,ESPMode::ThreadSafe> & InDisplayClusterViewport)
```

AST · строки 36–41

```
39 Инициализирует — : FSceneViewExtensionContext(InScene) , DisplayClusterViewport(InDisplayClusterViewport)
41 Пустое тело функции.
```

<a id="sym-802607"></a>

## FDisplayClusterSceneViewExtensionContext::IsSameDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterSceneViewExtensions.h, строка 44 · function

```
bool FDisplayClusterSceneViewExtensionContext::IsSameDisplayClusterViewportConfiguration(const TSharedRef<const IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> InConfigurationRef) const
```

AST · строки 44–53

```
46 Если (DisplayClusterViewport.IsValid() && DisplayClusterViewport->GetConfigurationRef() == InConfigurationRef)
49   Возвращает true
52 Возвращает false
```

<a id="sym-802608"></a>

## ADisplayClusterTestPatternsActor::ADisplayClusterTestPatternsActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 36 · prototype

```
ADisplayClusterTestPatternsActor::ADisplayClusterTestPatternsActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0800.md#sym-799225)

<a id="sym-802609"></a>

## ADisplayClusterTestPatternsActor::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 42 · prototype

```
void ADisplayClusterTestPatternsActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0800.md#sym-799226)

Комментарий исходника

```

AActor
```

<a id="sym-802610"></a>

## ADisplayClusterTestPatternsActor::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 43 · prototype

```
void ADisplayClusterTestPatternsActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799227)

<a id="sym-802611"></a>

## ADisplayClusterTestPatternsActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 44 · prototype

```
void ADisplayClusterTestPatternsActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0800.md#sym-799228)

<a id="sym-802612"></a>

## ADisplayClusterTestPatternsActor::FMaterialParameter::FMaterialParameter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 55 · function

```
ADisplayClusterTestPatternsActor::FMaterialParameter::FMaterialParameter(EParamType _Type,const FString & _Value)
```

AST · строки 55–58

```
56 Инициализирует — : Type(_Type) , Value(_Value)
58 Пустое тело функции.
```

<a id="sym-802613"></a>

## ADisplayClusterTestPatternsActor::InitializeMaterials

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 73 · prototype

```
void ADisplayClusterTestPatternsActor::InitializeMaterials()
```

[Разбор связанной реализации](symbols-0800.md#sym-799230)

<a id="sym-802614"></a>

## ADisplayClusterTestPatternsActor::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 74 · prototype

```
void ADisplayClusterTestPatternsActor::InitializeInternals()
```

[Разбор связанной реализации](symbols-0800.md#sym-799229)

<a id="sym-802615"></a>

## ADisplayClusterTestPatternsActor::UpdatePattern

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 76 · prototype

```
void ADisplayClusterTestPatternsActor::UpdatePattern(const TMap<FString,FString> & Params)
```

[Разбор связанной реализации](symbols-0800.md#sym-799231)

<a id="sym-802616"></a>

## ADisplayClusterTestPatternsActor::CreateMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 78 · prototype

```
UMaterialInstanceDynamic * ADisplayClusterTestPatternsActor::CreateMaterialInstance(const FString & PatternId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799233)

<a id="sym-802617"></a>

## ADisplayClusterTestPatternsActor::CreateWeightedBlendable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 79 · prototype

```
FWeightedBlendable ADisplayClusterTestPatternsActor::CreateWeightedBlendable(const FString & PatternId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799234)

<a id="sym-802618"></a>

## ADisplayClusterTestPatternsActor::CreateWeightedBlendable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 80 · prototype

```
FWeightedBlendable ADisplayClusterTestPatternsActor::CreateWeightedBlendable(UMaterialInstanceDynamic * DynamicMaterialInstance)
```

[Разбор связанной реализации](symbols-0800.md#sym-799235)

<a id="sym-802619"></a>

## ADisplayClusterTestPatternsActor::CreatePPSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 81 · prototype

```
FPostProcessSettings ADisplayClusterTestPatternsActor::CreatePPSettings(const FString & PatternId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799236)

<a id="sym-802620"></a>

## ADisplayClusterTestPatternsActor::CreatePPSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 82 · prototype

```
FPostProcessSettings ADisplayClusterTestPatternsActor::CreatePPSettings(UMaterialInstanceDynamic * DynamicMaterialInstance)
```

[Разбор связанной реализации](symbols-0800.md#sym-799237)

<a id="sym-802621"></a>

## ADisplayClusterTestPatternsActor::SetupMaterialParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 84 · prototype

```
void ADisplayClusterTestPatternsActor::SetupMaterialParameters(UMaterialInstanceDynamic * DynamicMaterialInstance,const TMap<FString,FMaterialParameter> & Params) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799232)

<a id="sym-802622"></a>

## ADisplayClusterTestPatternsActor::OnConsoleVariableChangedPattern

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 86 · prototype

```
void ADisplayClusterTestPatternsActor::OnConsoleVariableChangedPattern(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0800.md#sym-799238)

<a id="sym-802623"></a>

## ADisplayClusterTestPatternsActor::OnClusterEventHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterTestPatternsActor.h, строка 87 · prototype

```
void ADisplayClusterTestPatternsActor::OnClusterEventHandler(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0800.md#sym-799239)

<a id="sym-802624"></a>

## UDisplayClusterViewportClient::UDisplayClusterViewportClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 16 · prototype

```
UDisplayClusterViewportClient::UDisplayClusterViewportClient(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0799.md#sym-798880)

<a id="sym-802625"></a>

## UDisplayClusterViewportClient::~UDisplayClusterViewportClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 17 · prototype

```
UDisplayClusterViewportClient::~UDisplayClusterViewportClient()
```

[Разбор связанной реализации](symbols-0799.md#sym-798881)

<a id="sym-802626"></a>

## UDisplayClusterViewportClient::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 19 · prototype

```
void UDisplayClusterViewportClient::Init(struct FWorldContext & WorldContext,UGameInstance * OwningGameInstance,bool bCreateNewAudioDevice=true)
```

[Разбор связанной реализации](symbols-0799.md#sym-798891)

<a id="sym-802627"></a>

## UDisplayClusterViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 20 · prototype

```
void UDisplayClusterViewportClient::Draw(FViewport * Viewport,FCanvas * SceneCanvas)
```

[Разбор связанной реализации](symbols-0799.md#sym-798893)

<a id="sym-802628"></a>

## UDisplayClusterViewportClient::CreateViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 22 · prototype

```
TSharedRef<FSceneViewport> UDisplayClusterViewportClient::CreateViewport(TSharedPtr<SViewport> InViewportWidget)
```

[Разбор связанной реализации](symbols-0799.md#sym-798890)

<a id="sym-802629"></a>

## UDisplayClusterViewportClient::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 25 · function

```
float UDisplayClusterViewportClient::GetDPIScale() const
```

AST · строки 25–28

```
27 Возвращает 1.f
```

<a id="sym-802630"></a>

## UDisplayClusterViewportClient::Draw_PIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterViewportClient.h, строка 32 · prototype

```
bool UDisplayClusterViewportClient::Draw_PIE(FViewport * InViewport,FCanvas * SceneCanvas)
```

[Разбор связанной реализации](symbols-0799.md#sym-798898)

<a id="sym-802631"></a>

## UDisplayClusterWorldSubsystem::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterWorldSubsystem.h, строка 27 · prototype

```
void UDisplayClusterWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0799.md#sym-798899)

<a id="sym-802632"></a>

## UDisplayClusterWorldSubsystem::Deinitialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterWorldSubsystem.h, строка 28 · prototype

```
void UDisplayClusterWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0799.md#sym-798900)

<a id="sym-802633"></a>

## UDisplayClusterWorldSubsystem::OnLevelsChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/DisplayClusterWorldSubsystem.h, строка 33 · prototype

```
void UDisplayClusterWorldSubsystem::OnLevelsChanged()
```

[Разбор связанной реализации](symbols-0799.md#sym-798901)

Комментарий исходника

```
Event that is triggered when number of levels is changed.
```

<a id="sym-802634"></a>

## IDisplayClusterGameManager::~IDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Game/IDisplayClusterGameManager.h, строка 22 · prototype

```
IDisplayClusterGameManager::~IDisplayClusterGameManager()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802635"></a>

## IDisplayClusterGameManager::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Game/IDisplayClusterGameManager.h, строка 28 · prototype

```
ADisplayClusterRootActor * IDisplayClusterGameManager::GetRootActor() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802636"></a>

## IDisplayClusterGameManager::GetWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Game/IDisplayClusterGameManager.h, строка 33 · prototype

```
UWorld * IDisplayClusterGameManager::GetWorld() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802637"></a>

## IDisplayClusterGameManager::GetAllRootActorsFromWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Game/IDisplayClusterGameManager.h, строка 38 · prototype

```
TArray<ADisplayClusterRootActor * > IDisplayClusterGameManager::GetAllRootActorsFromWorld(UWorld * InWorld)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802638"></a>

## IDisplayCluster::~IDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 28 · prototype

```
IDisplayCluster::~IDisplayCluster()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802639"></a>

## IDisplayCluster::Get

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 37 · function

```
IDisplayCluster & IDisplayCluster::Get()
```

Границы Ctags · строки 37–41

```
40 Возвращает FModuleManager::GetModuleChecked<IDisplayCluster>(IDisplayCluster::ModuleName)
```

<a id="sym-802640"></a>

## IDisplayCluster::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 48 · function

```
bool IDisplayCluster::IsAvailable()
```

AST · строки 48–51

```
50 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayCluster::ModuleName)
```

<a id="sym-802641"></a>

## IDisplayCluster::IsModuleInitialized

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 60 · function

```
bool IDisplayCluster::IsModuleInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-802642"></a>

## IDisplayCluster::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 70 · prototype

```
EDisplayClusterOperationMode IDisplayCluster::GetOperationMode() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802643"></a>

## IDisplayCluster::GetRenderMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 77 · prototype

```
IDisplayClusterRenderManager * IDisplayCluster::GetRenderMgr() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802644"></a>

## IDisplayCluster::GetClusterMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 84 · prototype

```
IDisplayClusterClusterManager * IDisplayCluster::GetClusterMgr() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802645"></a>

## IDisplayCluster::GetConfigMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 91 · prototype

```
IDisplayClusterConfigManager * IDisplayCluster::GetConfigMgr() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802646"></a>

## IDisplayCluster::GetGameMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 98 · prototype

```
IDisplayClusterGameManager * IDisplayCluster::GetGameMgr() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802647"></a>

## IDisplayCluster::GetCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayCluster.h, строка 105 · prototype

```
IDisplayClusterCallbacks & IDisplayCluster::GetCallbacks()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802648"></a>

## IDisplayClusterCallbacks::~IDisplayClusterCallbacks

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 31 · prototype

```
IDisplayClusterCallbacks::~IDisplayClusterCallbacks()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802649"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 35 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterStartSessionEvent)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterStartSessionEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802650"></a>

## IDisplayClusterCallbacks::OnDisplayClusterStartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 36 · prototype

```
FDisplayClusterStartSessionEvent & IDisplayClusterCallbacks::OnDisplayClusterStartSession()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802651"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 39 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterEndSessionEvent)
```

Явное объявление · строки 39–39

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterEndSessionEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802652"></a>

## IDisplayClusterCallbacks::OnDisplayClusterEndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 40 · prototype

```
FDisplayClusterEndSessionEvent & IDisplayClusterCallbacks::OnDisplayClusterEndSession()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802653"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 43 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterStartSceneEvent)
```

Явное объявление · строки 43–43

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterStartSceneEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802654"></a>

## IDisplayClusterCallbacks::OnDisplayClusterStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 44 · prototype

```
FDisplayClusterStartSceneEvent & IDisplayClusterCallbacks::OnDisplayClusterStartScene()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802655"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 47 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterEndSceneEvent)
```

Явное объявление · строки 47–47

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterEndSceneEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802656"></a>

## IDisplayClusterCallbacks::OnDisplayClusterEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 48 · prototype

```
FDisplayClusterEndSceneEvent & IDisplayClusterCallbacks::OnDisplayClusterEndScene()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802657"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 51 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterStartFrameEvent,uint64)
```

Явное объявление · строки 51–51

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterStartFrameEvent,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802658"></a>

## IDisplayClusterCallbacks::OnDisplayClusterStartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 52 · prototype

```
FDisplayClusterStartFrameEvent & IDisplayClusterCallbacks::OnDisplayClusterStartFrame()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802659"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 55 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterEndFrameEvent,uint64)
```

Явное объявление · строки 55–55

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterEndFrameEvent,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802660"></a>

## IDisplayClusterCallbacks::OnDisplayClusterEndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 56 · prototype

```
FDisplayClusterEndFrameEvent & IDisplayClusterCallbacks::OnDisplayClusterEndFrame()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802661"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 59 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterPreTickEvent)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPreTickEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802662"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 60 · prototype

```
FDisplayClusterPreTickEvent & IDisplayClusterCallbacks::OnDisplayClusterPreTick()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802663"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 63 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterTickEvent)
```

Явное объявление · строки 63–63

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterTickEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802664"></a>

## IDisplayClusterCallbacks::OnDisplayClusterTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 64 · prototype

```
FDisplayClusterTickEvent & IDisplayClusterCallbacks::OnDisplayClusterTick()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802665"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 67 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterPostTickEvent)
```

Явное объявление · строки 67–67

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostTickEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802666"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 68 · prototype

```
FDisplayClusterPostTickEvent & IDisplayClusterCallbacks::OnDisplayClusterPostTick()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802667"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 71 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT(IDisplayClusterCallbacks,FDisplayClusterCustomPresentSetEvent)
```

Явное объявление · строки 71–71

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterCustomPresentSetEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-802668"></a>

## IDisplayClusterCallbacks::OnDisplayClusterCustomPresentSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 72 · prototype

```
FDisplayClusterCustomPresentSetEvent & IDisplayClusterCallbacks::OnDisplayClusterCustomPresentSet()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802669"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 75 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterPreSubmitViewFamilies,TArray<FSceneViewFamilyContext * > &)
```

Явное объявление · строки 75–75

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPreSubmitViewFamilies,TArray<FSceneViewFamilyContext * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802670"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 76 · prototype

```
FDisplayClusterPreSubmitViewFamilies & IDisplayClusterCallbacks::OnDisplayClusterPreSubmitViewFamilies()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802671"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 79 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterPresentationPreSynchronization_RHIThread,FRHIViewport *)
```

Явное объявление · строки 79–79

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPresentationPreSynchronization_RHIThread,FRHIViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802672"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 80 · prototype

```
FDisplayClusterPresentationPreSynchronization_RHIThread & IDisplayClusterCallbacks::OnDisplayClusterPresentationPreSynchronization_RHIThread()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802673"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 83 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterPresentationPostSynchronization_RHIThread,FRHIViewport *)
```

Явное объявление · строки 83–83

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPresentationPostSynchronization_RHIThread,FRHIViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802674"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 84 · prototype

```
FDisplayClusterPresentationPostSynchronization_RHIThread & IDisplayClusterCallbacks::OnDisplayClusterPresentationPostSynchronization_RHIThread()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802675"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 87 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterFramePresentated_RHIThread,bool bNativePresent)
```

Явное объявление · строки 87–87

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterFramePresentated_RHIThread,bool bNativePresent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802676"></a>

## IDisplayClusterCallbacks::OnDisplayClusterFramePresented_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 88 · prototype

```
FDisplayClusterFramePresentated_RHIThread & IDisplayClusterCallbacks::OnDisplayClusterFramePresented_RHIThread()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802677"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 91 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterFailoverNodeDown,const FString &)
```

Явное объявление · строки 91–91

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterFailoverNodeDown,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802678"></a>

## IDisplayClusterCallbacks::OnDisplayClusterFailoverNodeDown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 92 · prototype

```
FDisplayClusterFailoverNodeDown & IDisplayClusterCallbacks::OnDisplayClusterFailoverNodeDown()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802679"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 95 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_OneParam(IDisplayClusterCallbacks,FDisplayClusterFailoverPrimaryNodeChanged,const FString &)
```

Явное объявление · строки 95–95

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterFailoverPrimaryNodeChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802680"></a>

## IDisplayClusterCallbacks::OnDisplayClusterFailoverPrimaryNodeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 96 · prototype

```
FDisplayClusterFailoverPrimaryNodeChanged & IDisplayClusterCallbacks::OnDisplayClusterFailoverPrimaryNodeChanged()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802681"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_FiveParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 99 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_FiveParams(IDisplayClusterCallbacks,FDisplayClusterPostTonemapPass_RenderThread,FRDGBuilder &,const IDisplayClusterViewportProxy *,const FSceneView &,const FPostProcessMaterialInputs &,const uint32)
```

Явное объявление · строки 99–99

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostTonemapPass_RenderThread,FRDGBuilder &,const IDisplayClusterViewportProxy *,const FSceneView &,const FPostProcessMaterialInputs &,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:87  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-802682"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostTonemapPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 100 · prototype

```
FDisplayClusterPostTonemapPass_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostTonemapPass_RenderThread()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802683"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 103 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams(IDisplayClusterCallbacks,FDisplayClusterPostRenderViewFamily_RenderThread,FRDGBuilder &,const FSceneViewFamily &,const IDisplayClusterViewportProxy *)
```

Явное объявление · строки 103–103

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostRenderViewFamily_RenderThread,FRDGBuilder &,const FSceneViewFamily &,const IDisplayClusterViewportProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802684"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 104 · prototype

```
FDisplayClusterPostRenderViewFamily_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostRenderViewFamily_RenderThread()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802685"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 107 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPreWarp_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *)
```

Явное объявление · строки 107–107

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPreWarp_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802686"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPreWarp_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 108 · prototype

```
FDisplayClusterPreWarp_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPreWarp_RenderThread()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802687"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 111 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPreWarpViewport_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *)
```

Явное объявление · строки 111–111

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPreWarpViewport_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802688"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPreWarpViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 112 · prototype

```
FDisplayClusterPreWarpViewport_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPreWarpViewport_RenderThread()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802689"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 115 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPostWarp_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *)
```

Явное объявление · строки 115–115

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostWarp_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802690"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostWarp_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 116 · prototype

```
FDisplayClusterPostWarp_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostWarp_RenderThread()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802691"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 119 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPostWarpViewport_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *)
```

Явное объявление · строки 119–119

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostWarpViewport_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802692"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostWarpViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 120 · prototype

```
FDisplayClusterPostWarpViewport_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostWarpViewport_RenderThread()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802693"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 123 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams(IDisplayClusterCallbacks,FDisplayClusterPostCrossGpuTransfer_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *)
```

Явное объявление · строки 123–123

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostCrossGpuTransfer_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802694"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostCrossGpuTransfer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 124 · prototype

```
FDisplayClusterPostCrossGpuTransfer_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostCrossGpuTransfer_RenderThread()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802695"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 127 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPassthroughMediaCapture_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *)
```

Явное объявление · строки 127–127

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPassthroughMediaCapture_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802696"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaCapture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 128 · prototype

```
FDisplayClusterPassthroughMediaCapture_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaCapture_RenderThread()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802697"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 131 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPassthroughMediaInput_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *)
```

Явное объявление · строки 131–131

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPassthroughMediaInput_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802698"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 132 · prototype

```
FDisplayClusterPassthroughMediaInput_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPassthroughMediaInput_RenderThread()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802699"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 135 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams(IDisplayClusterCallbacks,FDisplayClusterProcessLatency_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *)
```

Явное объявление · строки 135–135

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterProcessLatency_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802700"></a>

## IDisplayClusterCallbacks::OnDisplayClusterProcessLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 136 · prototype

```
FDisplayClusterProcessLatency_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterProcessLatency_RenderThread()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802701"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 139 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPostResolveOverridden_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *)
```

Явное объявление · строки 139–139

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostResolveOverridden_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802702"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostResolveOverridden_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 140 · prototype

```
FDisplayClusterPostResolveOverridden_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostResolveOverridden_RenderThread()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802703"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 143 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams(IDisplayClusterCallbacks,FDisplayClusterPostFrameRender_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *)
```

Явное объявление · строки 143–143

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostFrameRender_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802704"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostFrameRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 144 · prototype

```
FDisplayClusterPostFrameRender_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostFrameRender_RenderThread()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802705"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 147 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_ThreeParams(IDisplayClusterCallbacks,FDisplayClusterPostBackbufferUpdate_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *)
```

Явное объявление · строки 147–147

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostBackbufferUpdate_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportManagerProxy *,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802706"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdate_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 149 · prototype

```
FDisplayClusterPostBackbufferUpdate_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdate_RenderThread()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802707"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 152 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_TwoParams(IDisplayClusterCallbacks,FDisplayClusterPostBackbufferUpdated_RenderThread,FRHICommandListImmediate &,FViewport *)
```

Явное объявление · строки 152–152

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPostBackbufferUpdated_RenderThread,FRHICommandListImmediate &,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802708"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 153 · prototype

```
FDisplayClusterPostBackbufferUpdated_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPostBackbufferUpdated_RenderThread()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802709"></a>

## IDisplayClusterCallbacks::DECLARE_EVENT_FourParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 156 · prototype

```
IDisplayClusterCallbacks::DECLARE_EVENT_FourParams(IDisplayClusterCallbacks,FDisplayClusterPreProcessIcvfx_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *,FDisplayClusterShaderParameters_WarpBlend &,FDisplayClusterShaderParameters_ICVFX &)
```

Явное объявление · строки 156–156

```
Объявляет событие. Аргументы объявления — (IDisplayClusterCallbacks,FDisplayClusterPreProcessIcvfx_RenderThread,FRHICommandListImmediate &,const IDisplayClusterViewportProxy *,FDisplayClusterShaderParameters_WarpBlend &,FDisplayClusterShaderParameters_ICVFX &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-802710"></a>

## IDisplayClusterCallbacks::OnDisplayClusterPreProcessIcvfx_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 157 · prototype

```
FDisplayClusterPreProcessIcvfx_RenderThread & IDisplayClusterCallbacks::OnDisplayClusterPreProcessIcvfx_RenderThread()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802711"></a>

## IDisplayClusterCallbacks::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 165 · prototype

```
IDisplayClusterCallbacks::DECLARE_MULTICAST_DELEGATE_TwoParams(FDisplayClusterUpdateViewportMediaState,IDisplayClusterViewport *,EDisplayClusterViewportMediaState &)
```

Явное объявление · строки 165–165

```
Объявляет многоадресный делегат. Аргументы объявления — (FDisplayClusterUpdateViewportMediaState,IDisplayClusterViewport *,EDisplayClusterViewportMediaState &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-802712"></a>

## IDisplayClusterCallbacks::OnDisplayClusterUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterCallbacks.h, строка 166 · prototype

```
FDisplayClusterUpdateViewportMediaState & IDisplayClusterCallbacks::OnDisplayClusterUpdateViewportMediaState()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802713"></a>

## IDisplayClusterSerializable::~IDisplayClusterSerializable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterSerializable.h, строка 15 · prototype

```
IDisplayClusterSerializable::~IDisplayClusterSerializable()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802714"></a>

## IDisplayClusterSerializable::SerializeDC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterSerializable.h, строка 39 · prototype

```
void IDisplayClusterSerializable::SerializeDC(FArchive & Ar)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802715"></a>

## IDisplayClusterStringSerializable::~IDisplayClusterStringSerializable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterStringSerializable.h, строка 17 · prototype

```
IDisplayClusterStringSerializable::~IDisplayClusterStringSerializable()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802716"></a>

## IDisplayClusterStringSerializable::SerializeToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterStringSerializable.h, строка 22 · function

```
FString IDisplayClusterStringSerializable::SerializeToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FString()
```

<a id="sym-802717"></a>

## IDisplayClusterStringSerializable::DeserializeFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/IDisplayClusterStringSerializable.h, строка 28 · function

```
bool IDisplayClusterStringSerializable::DeserializeFromString(const FString & ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-802718"></a>

## FDisplayClusterProjectionMath::GetStereoEyeOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 16 · function

```
FVector FDisplayClusterProjectionMath::GetStereoEyeOffset(const FRotator & InViewRotation,const float StereoEyeOffsetDistance)
```

AST · строки 16–19

```
18 Возвращает InViewRotation.Quaternion().RotateVector(FVector(0.0f, StereoEyeOffsetDistance, 0.0f))
```

<a id="sym-802719"></a>

## FDisplayClusterProjectionMath::GetNonZeroFrustumRange

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 22 · function

```
void FDisplayClusterProjectionMath::GetNonZeroFrustumRange(double & InOutValue0,double & InOutValue1,double n)
```

AST · строки 22–35

```
24 Объявляет — static const double MinHalfFOVRangeRad = FMath::DegreesToRadians(0.5f);
25 Объявляет — static const double MinRangeBase = FMath::Tan(MinHalfFOVRangeRad * 2);
27 Объявляет — const double MinRangeValue = n * MinRangeBase;
28 Если ((InOutValue1 - InOutValue0) < MinRangeValue)
31   Объявляет — const double CenterRad = (FMath::Atan(InOutValue0 / n) + FMath::Atan(InOutValue1 / n)) * 0.5;
32   Записывает в InOutValue0 значение n * FMath::Tan(CenterRad - MinHalfFOVRangeRad)
33   Записывает в InOutValue1 значение n * FMath::Tan(CenterRad + MinHalfFOVRangeRad)
```

<a id="sym-802720"></a>

## FDisplayClusterProjectionMath::DegreesToNearPlaneExtent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 39 · function

```
T FDisplayClusterProjectionMath::DegreesToNearPlaneExtent(const T AngleDeg,const T ZNear)
```

AST · строки 39–42

```
41 Возвращает ZNear * FMath::Tan(FMath::DegreesToRadians(AngleDeg))
```

<a id="sym-802721"></a>

## FDisplayClusterProjectionMath::NearPlaneExtentToDegrees

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 46 · function

```
T FDisplayClusterProjectionMath::NearPlaneExtentToDegrees(const T NearPlaneExtent,const T ZNear)
```

AST · строки 46–51

```
48 Возвращает ZNear != T(0) ? FMath::RadiansToDegrees(FMath::Atan(NearPlaneExtent / ZNear)) : T(0)
```

<a id="sym-802722"></a>

## FDisplayClusterProjectionMath::MatricesNearlyEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 55 · function

```
bool FDisplayClusterProjectionMath::MatricesNearlyEqual(const UE::Math::TMatrix<T> & A,const UE::Math::TMatrix<T> & B,float Tolerance=KINDA_SMALL_NUMBER)
```

AST · строки 55–69

```
57 Цикл — for (int32 R = 0; R < 4; ++R)
59   Цикл — for (int32 C = 0; C < 4; ++C)
61     Если (!FMath::IsNearlyEqual(A.M[R][C], B.M[R][C], Tolerance))
63       Возвращает false
68 Возвращает true
```

<a id="sym-802723"></a>

## FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 84 · function

```
UE::Math::TMatrix<T> FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix(const T InLeft,const T InRight,const T InTop,const T InBottom,const T InZNear,const T InZFar)
```

AST · строки 84–113

```
86 Объявляет — const T mx = static_cast<T>(2) * InZNear / (InRight - InLeft);
87 Объявляет — const T my = static_cast<T>(2) * InZNear / (InTop - InBottom);
89 Объявляет — const T ma = -(InRight + InLeft) / (InRight - InLeft);
90 Объявляет — const T mb = -(InTop + InBottom) / (InTop - InBottom);
93 Объявляет — const T mc = (InZFar == InZNear) ? (static_cast<T>(1) - Z_PRECISION) : (InZFar / (InZFar - InZNear));
94 Объявляет — const T md = (InZFar == InZNear) ? (-InZNear * (static_cast<T>(1) - Z_PRECISION)) : (-(InZFar * InZNear) / (InZFar - InZNear));
96 Объявляет — const T me = static_cast<T>(1);
99 Объявляет — const UE::Math::TMatrix<T> ProjectionMatrix = UE::Math::TMatrix<T>( FPlane(mx, 0, 0, 0), FPlane(0, my, 0, 0), FPlane(ma, mb, mc, me), FPlane(0, 0, md, 0));
106 Объявляет — static const UE::Math::TMatrix<T> FlipZ = UE::Math::TMatrix<T>( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 0, 1, 1));
112 Возвращает ProjectionMatrix * FlipZ
```

<a id="sym-802724"></a>

## FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/DisplayClusterProjectionMath.h, строка 121 · function

```
UE::Math::TMatrix<T> FDisplayClusterProjectionMath::MakeAsymmetricProjectionMatrix(const UE::Math::TVector4<T> & InFrustumExtents,const UE::Math::TVector2<T> & InClipPlanes)
```

Возвращает результат MakeAsymmetricProjectionMatrix с аргументами InFrustumExtents.X, InFrustumExtents.Y, InFrustumExtents.Z, InFrustumExtents.W, InClipPlanes.X, InClipPlanes.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает MakeAsymmetricProjectionMatrix(InFrustumExtents.X, InFrustumExtents.Y, InFrustumExtents.Z, InFrustumExtents.W, InClipPlanes.X, InClipPlanes.Y)
```

<a id="sym-802725"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 58 · function

```
UE::Math::TMarginSet::TMarginSet()
```

AST · строки 58–63

```
59 Инициализирует — : Left(T(0)) , Right(T(0)) , Top(T(0)) , Bottom(T(0))
63 Пустое тело функции.
```

<a id="sym-802726"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 74 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>>)(!std::is_convertible_v<U,T>) UE::Math::TMarginSet::TMarginSet(const U InAll)
```

AST · строки 74–79

```
75 Инициализирует — : Left(static_cast<T>(InAll)) , Right(static_cast<T>(InAll)) , Top(static_cast<T>(InAll)) , Bottom(static_cast<T>(InAll))
79 Пустое тело функции.
```

<a id="sym-802727"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 90 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType>)(!std::is_convertible_v<IntType,T>) UE::Math::TMarginSet::TMarginSet(const IntType InAll)
```

AST · строки 90–95

```
91 Инициализирует — : Left(static_cast<T>(InAll)) , Right(static_cast<T>(InAll)) , Top(static_cast<T>(InAll)) , Bottom(static_cast<T>(InAll))
95 Пустое тело функции.
```

<a id="sym-802728"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 106 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>>)(!std::is_convertible_v<U,T>) UE::Math::TMarginSet::TMarginSet(const U InLeft,const U InRight,const U InTop,const U InBottom)
```

AST · строки 106–115

```
111 Инициализирует — : Left (static_cast<T>(InLeft)) , Right (static_cast<T>(InRight)) , Top (static_cast<T>(InTop)) , Bottom (static_cast<T>(InBottom))
115 Пустое тело функции.
```

<a id="sym-802729"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 126 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType>)(!std::is_convertible_v<IntType,T>) UE::Math::TMarginSet::TMarginSet(const IntType InLeft,const IntType InRight,const IntType InTop,const IntType InBottom)
```

AST · строки 126–135

```
131 Инициализирует — : Left (static_cast<T>(InLeft)) , Right (static_cast<T>(InRight)) , Top (static_cast<T>(InTop)) , Bottom (static_cast<T>(InBottom))
135 Пустое тело функции.
```

<a id="sym-802730"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 146 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>>)(!std::is_convertible_v<U,T>) UE::Math::TMarginSet::TMarginSet(const TMarginSet<U> & Other)
```

AST · строки 146–151

```
147 Инициализирует — : Left (static_cast<T>(Other.Left)) , Right (static_cast<T>(Other.Right)) , Top (static_cast<T>(Other.Top)) , Bottom (static_cast<T>(Other.Bottom))
151 Пустое тело функции.
```

<a id="sym-802731"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 162 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType>)(!std::is_convertible_v<IntType,T>) UE::Math::TMarginSet::TMarginSet(const TMarginSet<IntType> & Other)
```

AST · строки 162–167

```
163 Инициализирует — : Left (static_cast<T>(Other.Left)) , Right (static_cast<T>(Other.Right)) , Top (static_cast<T>(Other.Top)) , Bottom (static_cast<T>(Other.Bottom))
167 Пустое тело функции.
```

<a id="sym-802732"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 178 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>>)(!std::is_convertible_v<U,T>) UE::Math::TMarginSet::TMarginSet(const TVector4<U> & Vec)
```

AST · строки 178–183

```
179 Инициализирует — : Left (static_cast<T>(Vec.X)) , Right (static_cast<T>(Vec.Y)) , Top (static_cast<T>(Vec.Z)) , Bottom (static_cast<T>(Vec.W))
183 Пустое тело функции.
```

<a id="sym-802733"></a>

## UE::Math::TMarginSet::TMarginSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 194 · function

```
requires (std::is_integral_v<IntType>)(!std::is_convertible_v<IntType,T>) UE::Math::TMarginSet::TMarginSet(const TIntVector4<IntType> & Vec)
```

AST · строки 194–199

```
195 Инициализирует — : Left (static_cast<T>(Vec.X)) , Right (static_cast<T>(Vec.Y)) , Top (static_cast<T>(Vec.Z)) , Bottom (static_cast<T>(Vec.W))
199 Пустое тело функции.
```

<a id="sym-802734"></a>

## UE::Math::TMarginSet::operator TVector4<U>

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 211 · function

```
requires (std::is_floating_point_v<U>) UE::Math::TMarginSet::operator TVector4<U>() const
```

Границы Ctags · строки 211–218

```
213 Возвращает TVector4<U>( Left, Right, Top, Bottom)
```

<a id="sym-802735"></a>

## UE::Math::TMarginSet::operator TIntVector4<IntType>

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 229 · function

```
requires (std::is_integral_v<IntType> && std::is_integral_v<T>) UE::Math::TMarginSet::operator TIntVector4<IntType>() const
```

Границы Ctags · строки 229–236

```
231 Возвращает TIntVector4<IntType>( Left, Right, Top, Bottom)
```

<a id="sym-802736"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 251 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>> && std::is_convertible_v<U,T>)TMarginSet & UE::Math::TMarginSet::AssignMargins(const TVector4<U> & InVector)
```

Границы Ctags · строки 251–259

```
253 Записывает в Left значение static_cast<T>(InVector.X)
254 Записывает в Right значение static_cast<T>(InVector.Y)
255 Записывает в Top значение static_cast<T>(InVector.Z)
256 Записывает в Bottom значение static_cast<T>(InVector.W)
258 Возвращает *this
```

<a id="sym-802737"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 273 · function

```
requires (std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet & UE::Math::TMarginSet::AssignMargins(const TIntVector4<IntType> & InVector)
```

Границы Ctags · строки 273–281

```
275 Записывает в Left значение static_cast<T>(InVector.X)
276 Записывает в Right значение static_cast<T>(InVector.Y)
277 Записывает в Top значение static_cast<T>(InVector.Z)
278 Записывает в Bottom значение static_cast<T>(InVector.W)
280 Возвращает *this
```

<a id="sym-802738"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 295 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>> && std::is_convertible_v<U,T>)TMarginSet<T> & UE::Math::TMarginSet::AssignMargins(const TMarginSet<U> & Other)
```

Границы Ctags · строки 295–303

```
297 Записывает в Left значение static_cast<T>(Other.Left)
298 Записывает в Right значение static_cast<T>(Other.Right)
299 Записывает в Top значение static_cast<T>(Other.Top)
300 Записывает в Bottom значение static_cast<T>(Other.Bottom)
302 Возвращает *this
```

<a id="sym-802739"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 316 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> & UE::Math::TMarginSet::AssignMargins(const TMarginSet<IntType> & Other)
```

Границы Ctags · строки 316–324

```
318 Записывает в Left значение static_cast<T>(Other.Left)
319 Записывает в Right значение static_cast<T>(Other.Right)
320 Записывает в Top значение static_cast<T>(Other.Top)
321 Записывает в Bottom значение static_cast<T>(Other.Bottom)
323 Возвращает *this
```

<a id="sym-802740"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 338 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>> && std::is_convertible_v<U,T>)TMarginSet<T> & UE::Math::TMarginSet::AssignMargins(const U InLeft,const U InRight,const U InTop,const U InBottom)
```

Границы Ctags · строки 338–346

```
340 Записывает в Left значение static_cast<T>(InLeft)
341 Записывает в Right значение static_cast<T>(InRight)
342 Записывает в Top значение static_cast<T>(InTop)
343 Записывает в Bottom значение static_cast<T>(InBottom)
345 Возвращает *this
```

<a id="sym-802741"></a>

## UE::Math::TMarginSet::AssignMargins

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 359 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> & UE::Math::TMarginSet::AssignMargins(const IntType InLeft,const IntType InRight,const IntType InTop,const IntType InBottom)
```

Границы Ctags · строки 359–371

```
365 Записывает в Left значение static_cast<T>(InLeft)
366 Записывает в Right значение static_cast<T>(InRight)
367 Записывает в Top значение static_cast<T>(InTop)
368 Записывает в Bottom значение static_cast<T>(InBottom)
370 Возвращает *this
```

<a id="sym-802742"></a>

## UE::Math::TMarginSet::operator *

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 384 · function

```
requires (std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> UE::Math::TMarginSet::operator *(const IntType InScale) const
```

AST · строки 384–393

```
386 Объявляет — const T Scale = static_cast<T>(InScale);
387 Возвращает TMarginSet<T>( Left * Scale, Right * Scale, Top * Scale, Bottom * Scale )
```

<a id="sym-802743"></a>

## UE::Math::TMarginSet::operator *

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 406 · function

```
requires (std::is_floating_point_v<T> &&!std::is_integral_v<U> && std::is_arithmetic_v<std::remove_cvref_t<U>>)TMarginSet<T> UE::Math::TMarginSet::operator *(const U InScale) const
```

AST · строки 406–415

```
408 Объявляет — const T Scale = static_cast<T>(InScale);
409 Возвращает TMarginSet<T>( Left * Scale, Right * Scale, Top * Scale, Bottom * Scale )
```

<a id="sym-802744"></a>

## UE::Math::TMarginSet::operator *

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 429 · function

```
requires (std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> UE::Math::TMarginSet::operator *(const TIntPoint<IntType> & Scale) const
```

AST · строки 429–440

```
431 Объявляет — const T ScaleX = static_cast<T>(Scale.X);
432 Объявляет — const T ScaleY = static_cast<T>(Scale.Y);
434 Возвращает TMarginSet<T>( Left * ScaleX, Right * ScaleX, Top * ScaleY, Bottom * ScaleY )
```

<a id="sym-802745"></a>

## UE::Math::TMarginSet::operator *

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 454 · function

```
requires (std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> UE::Math::TMarginSet::operator *(const TIntVector2<IntType> & Scale) const
```

AST · строки 454–465

```
456 Объявляет — const T ScaleX = static_cast<T>(Scale.X);
457 Объявляет — const T ScaleY = static_cast<T>(Scale.Y);
459 Возвращает TMarginSet<T>( Left * ScaleX, Right * ScaleX, Top * ScaleY, Bottom * ScaleY )
```

<a id="sym-802746"></a>

## UE::Math::TMarginSet::operator *

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 480 · function

```
requires (std::is_floating_point_v<T> && std::is_floating_point_v<U> && std::is_convertible_v<U,T>)TMarginSet<T> UE::Math::TMarginSet::operator *(const TVector2<U> & Scale) const
```

AST · строки 480–491

```
482 Объявляет — const T ScaleX = static_cast<T>(Scale.X);
483 Объявляет — const T ScaleY = static_cast<T>(Scale.Y);
485 Возвращает TMarginSet<T>( Left * ScaleX, Right * ScaleX, Top * ScaleY, Bottom * ScaleY )
```

<a id="sym-802747"></a>

## UE::Math::TMarginSet::operator /

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 504 · function

```
requires (std::is_floating_point_v<T> && std::is_arithmetic_v<std::remove_cvref_t<U>>)TMarginSet<T> UE::Math::TMarginSet::operator /(const U InDivisor) const
```

AST · строки 504–517

```
506 Объявляет — const T Divisor = static_cast<T>(InDivisor);
509 Вызывает check(Divisor)
511 Возвращает UE::Math::TMarginSet<T>( Left / Divisor, Right / Divisor, Top / Divisor, Bottom / Divisor )
```

<a id="sym-802748"></a>

## UE::Math::TMarginSet::operator /

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 532 · function

```
requires (std::is_floating_point_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> UE::Math::TMarginSet::operator /(const TIntPoint<IntType> & Divisor) const
```

AST · строки 532–546

```
534 Объявляет — const T DivisorX = static_cast<T>(Divisor.X);
535 Объявляет — const T DivisorY = static_cast<T>(Divisor.Y);
538 Вызывает check(DivisorX && DivisorY)
540 Возвращает TMarginSet<T>( Left / DivisorX, Right / DivisorX, Top / DivisorY, Bottom / DivisorY )
```

<a id="sym-802749"></a>

## UE::Math::TMarginSet::operator /

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 561 · function

```
requires (std::is_floating_point_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)TMarginSet<T> UE::Math::TMarginSet::operator /(const TIntVector2<IntType> & Divisor) const
```

AST · строки 561–575

```
563 Объявляет — const T DivisorX = static_cast<T>(Divisor.X);
564 Объявляет — const T DivisorY = static_cast<T>(Divisor.Y);
567 Вызывает check(DivisorX && DivisorY)
569 Возвращает TMarginSet<T>( Left / DivisorX, Right / DivisorX, Top / DivisorY, Bottom / DivisorY )
```

<a id="sym-802750"></a>

## UE::Math::TMarginSet::operator /

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 590 · function

```
requires (std::is_floating_point_v<T> && std::is_floating_point_v<U> && std::is_convertible_v<U,T>)TMarginSet<T> UE::Math::TMarginSet::operator /(const TVector2<U> & Divisor)
```

AST · строки 590–604

```
592 Объявляет — const T DivisorX = static_cast<T>(Divisor.X);
593 Объявляет — const T DivisorY = static_cast<T>(Divisor.Y);
596 Вызывает check(DivisorX && DivisorY)
598 Возвращает UE::Math::TMarginSet<T>( Left / DivisorX, Right / DivisorX, Top / DivisorY, Bottom / DivisorY )
```

<a id="sym-802751"></a>

## UE::Math::TMarginSet::ApplyExpandToRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 624 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)void UE::Math::TMarginSet::ApplyExpandToRect(TIntRect<IntType> & InOutRect) const
```

AST · строки 624–634

```
626 Обновляет InOutRect.Min.X операцией -= с Left
627 Обновляет InOutRect.Max.X операцией += с Right
628 Обновляет InOutRect.Min.Y операцией -= с Top
629 Обновляет InOutRect.Max.Y операцией += с Bottom
632 Записывает в InOutRect.Min.X значение FMath::Min(InOutRect.Min.X, InOutRect.Max.X)
633 Записывает в InOutRect.Min.Y значение FMath::Min(InOutRect.Min.Y, InOutRect.Max.Y)
```

<a id="sym-802752"></a>

## UE::Math::TMarginSet::ApplyClampedInsetToRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 653 · function

```
requires (std::is_integral_v<T> && std::is_integral_v<IntType> && std::is_convertible_v<IntType,T>)void UE::Math::TMarginSet::ApplyClampedInsetToRect(TIntRect<IntType> & InOutRect) const
```

AST · строки 653–672

```
655 Объявляет — const FIntPoint RectSize = InOutRect.Size();
658 Объявляет — T ClampedLeft = FMath::Clamp(Left, 0, RectSize.X);
659 Объявляет — T ClampedRight = FMath::Clamp(Right, 0, RectSize.X - ClampedLeft);
660 Объявляет — T ClampedTop = FMath::Clamp(Top, 0, RectSize.Y);
661 Объявляет — T ClampedBottom = FMath::Clamp(Bottom, 0, RectSize.Y - ClampedTop);
664 Обновляет InOutRect.Min.X операцией += с ClampedLeft
665 Обновляет InOutRect.Max.X операцией -= с ClampedRight
666 Обновляет InOutRect.Min.Y операцией += с ClampedTop
667 Обновляет InOutRect.Max.Y операцией -= с ClampedBottom
670 Записывает в InOutRect.Min.X значение FMath::Min(InOutRect.Min.X, InOutRect.Max.X)
671 Записывает в InOutRect.Min.Y значение FMath::Min(InOutRect.Min.Y, InOutRect.Max.Y)
```

<a id="sym-802753"></a>

## UE::Math::TMarginSet::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 681 · function

```
T & UE::Math::TMarginSet::operator [](EMarginSetSideIndex SideIndex)
```

Границы Ctags · строки 681–697

```
683 Выбор ветви — switch (SideIndex)
685   Ветка EMarginSetSideIndex::Left
685     Возвращает Left
686   Ветка EMarginSetSideIndex::Right
686     Возвращает Right
687   Ветка EMarginSetSideIndex::Top
687     Возвращает Top
688   Ветка EMarginSetSideIndex::Bottom
688     Возвращает Bottom
689   Ветка default
690     Выходит из ближайшего цикла или switch — break;
694 Вызывает checkNoEntry()
696 Возвращает Left
```

<a id="sym-802754"></a>

## UE::Math::TMarginSet::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 705 · function

```
const T & UE::Math::TMarginSet::operator [](EMarginSetSideIndex SideIndex) const
```

Границы Ctags · строки 705–721

```
707 Выбор ветви — switch (SideIndex)
709   Ветка EMarginSetSideIndex::Left
709     Возвращает Left
710   Ветка EMarginSetSideIndex::Right
710     Возвращает Right
711   Ветка EMarginSetSideIndex::Top
711     Возвращает Top
712   Ветка EMarginSetSideIndex::Bottom
712     Возвращает Bottom
713   Ветка default
714     Выходит из ближайшего цикла или switch — break;
718 Вызывает checkNoEntry()
720 Возвращает Left
```

<a id="sym-802755"></a>

## UE::Math::TMarginSet::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 730 · function

```
T & UE::Math::TMarginSet::operator [](int32 Index)
```

Границы Ctags · строки 730–736

```
732 Вызывает check(Index >= 0 && Index < NumSides)
733 Объявляет — const EMarginSetSideIndex SideIndex = static_cast<EMarginSetSideIndex>(Index);
735 Возвращает operator[](SideIndex)
```

<a id="sym-802756"></a>

## UE::Math::TMarginSet::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 745 · function

```
const T & UE::Math::TMarginSet::operator [](int32 Index) const
```

Границы Ctags · строки 745–751

```
747 Вызывает check(Index >= 0 && Index < NumSides)
748 Объявляет — const EMarginSetSideIndex SideIndex = static_cast<EMarginSetSideIndex>(Index);
750 Возвращает operator[](SideIndex)
```

<a id="sym-802757"></a>

## UE::Math::TMarginSet::operator ==

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 754 · function

```
bool UE::Math::TMarginSet::operator ==(const TMarginSet & Other) const
```

AST · строки 754–758

```
756 Возвращает Left == Other.Left && Right == Other.Right && Top == Other.Top && Bottom == Other.Bottom
```

<a id="sym-802758"></a>

## UE::Math::TMarginSet::operator !=

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 761 · function

```
bool UE::Math::TMarginSet::operator !=(const TMarginSet & Other) const
```

AST · строки 761–764

```
763 Возвращает !(*this == Other)
```

<a id="sym-802759"></a>

## UE::Math::TMarginSet::GetFloorToInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 772 · function

```
TMarginSet<int32> UE::Math::TMarginSet::GetFloorToInt() const
```

AST · строки 772–780

```
774 Возвращает TMarginSet<int32>( FMath::FloorToInt32(Left), FMath::FloorToInt32(Right), FMath::FloorToInt32(Top), FMath::FloorToInt32(Bottom) )
```

<a id="sym-802760"></a>

## UE::Math::TMarginSet::GetRoundToInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 787 · function

```
TMarginSet<int32> UE::Math::TMarginSet::GetRoundToInt() const
```

AST · строки 787–795

```
789 Возвращает TMarginSet<int32>( FMath::RoundToInt32(Left), FMath::RoundToInt32(Right), FMath::RoundToInt32(Top), FMath::RoundToInt32(Bottom) )
```

<a id="sym-802761"></a>

## UE::Math::TMarginSet::GetCeilToInt

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 802 · function

```
TMarginSet<int32> UE::Math::TMarginSet::GetCeilToInt() const
```

AST · строки 802–810

```
804 Возвращает TMarginSet<int32>( FMath::CeilToInt32(Left), FMath::CeilToInt32(Right), FMath::CeilToInt32(Top), FMath::CeilToInt32(Bottom) )
```

<a id="sym-802762"></a>

## UE::Math::TMarginSet::GetClamped

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 820 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetClamped(const T Min,const T Max) const
```

AST · строки 820–828

```
822 Возвращает TMarginSet<T>( FMath::Clamp(Left, Min, Max), FMath::Clamp(Right, Min, Max), FMath::Clamp(Top, Min, Max), FMath::Clamp(Bottom, Min, Max) )
```

<a id="sym-802763"></a>

## UE::Math::TMarginSet::GetClampedPerSide

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 844 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetClampedPerSide(const TMarginSet<T> & MinMargins,const TMarginSet & MaxMargins) const
```

AST · строки 844–852

```
846 Возвращает TMarginSet<T>( FMath::Clamp(Left, MinMargins.Left, MaxMargins.Left), FMath::Clamp(Right, MinMargins.Right, MaxMargins.Right), FMath::Clamp(Top, MinMargins.Top, MaxMargins.Top), FMath::Clamp(Bottom, MinMargins.Bottom, MaxMargins.Bottom) )
```

<a id="sym-802764"></a>

## UE::Math::TMarginSet::IsZero

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 857 · function

```
bool UE::Math::TMarginSet::IsZero() const
```

AST · строки 857–863

```
859 Возвращает Left == T(0) && Right == T(0) && Top == T(0) && Bottom == T(0)
```

<a id="sym-802765"></a>

## UE::Math::TMarginSet::GetMin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 870 · function

```
T UE::Math::TMarginSet::GetMin() const
```

AST · строки 870–876

```
872 Объявляет — const T Value1 = FMath::Min(Left, Right);
873 Объявляет — const T Value2 = FMath::Min(Top, Bottom);
875 Возвращает FMath::Min(Value1, Value2)
```

<a id="sym-802766"></a>

## UE::Math::TMarginSet::GetMax

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 883 · function

```
T UE::Math::TMarginSet::GetMax() const
```

AST · строки 883–889

```
885 Объявляет — const T Value1 = FMath::Max(Left, Right);
886 Объявляет — const T Value2 = FMath::Max(Top, Bottom);
888 Возвращает FMath::Max(Value1, Value2)
```

<a id="sym-802767"></a>

## UE::Math::TMarginSet::GetMinPerSide

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 897 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetMinPerSide(const TMarginSet<T> & In) const
```

AST · строки 897–905

```
899 Возвращает TMarginSet<T>( FMath::Min(Left, In.Left), // Minimum of Left sides FMath::Min(Right, In.Right), // Minimum of Right sides FMath::Min(Top, In.Top), // Minimum of Top sides FMath::Min(Bottom, In.Bottom) // Minimum of Bottom sides )
```

<a id="sym-802768"></a>

## UE::Math::TMarginSet::GetMaxPerSide

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 913 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetMaxPerSide(const TMarginSet<T> & In) const
```

AST · строки 913–921

```
915 Возвращает TMarginSet<T>( FMath::Max(Left, In.Left), // Maximum of Left sides FMath::Max(Right, In.Right), // Maximum of Right sides FMath::Max(Top, In.Top), // Maximum of Top sides FMath::Max(Bottom, In.Bottom) // Maximum of Bottom sides )
```

<a id="sym-802769"></a>

## UE::Math::TMarginSet::GetMaxPerSideIfDefined

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 933 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetMaxPerSideIfDefined(const TMarginSet<T> & In) const
```

AST · строки 933–941

```
935 Возвращает TMarginSet<T>( In.Left != static_cast<T>(0) ? FMath::Max(Left, In.Left) : Left, In.Right != static_cast<T>(0) ? FMath::Max(Right, In.Right) : Right, In.Top != static_cast<T>(0) ? FMath::Max(Top, In.Top) : Top, In.Bottom != static_cast<T>(0) ? FMath::Max(Bottom, In.Bottom) : Bottom )
```

<a id="sym-802770"></a>

## UE::Math::TMarginSet::GetMinPerSideIfDefined

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Math/MarginSet.h, строка 953 · function

```
TMarginSet<T> UE::Math::TMarginSet::GetMinPerSideIfDefined(const TMarginSet<T> & In) const
```

AST · строки 953–961

```
955 Возвращает TMarginSet<T>( In.Left != static_cast<T>(0) ? FMath::Min(Left, In.Left) : Left, In.Right != static_cast<T>(0) ? FMath::Min(Right, In.Right) : Right, In.Top != static_cast<T>(0) ? FMath::Min(Top, In.Top) : Top, In.Bottom != static_cast<T>(0) ? FMath::Min(Bottom, In.Bottom) : Bottom )
```

<a id="sym-802771"></a>

## FDisplayClusterColorEncoding::FDisplayClusterColorEncoding

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 40 · prototype

```
FDisplayClusterColorEncoding::FDisplayClusterColorEncoding()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802772"></a>

## FDisplayClusterColorEncoding::FDisplayClusterColorEncoding

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 41 · function

```
FDisplayClusterColorEncoding::FDisplayClusterColorEncoding(const EDisplayClusterColorEncoding InColorEncoding,const EDisplayClusterColorPremultiply InPremultiply=EDisplayClusterColorPremultiply::None)
```

AST · строки 41–44

```
44 Инициализирует — : Encoding(InColorEncoding), Premultiply(InPremultiply)
44 Пустое тело функции.
```

<a id="sym-802773"></a>

## FDisplayClusterColorEncoding::FDisplayClusterColorEncoding

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 45 · function

```
FDisplayClusterColorEncoding::FDisplayClusterColorEncoding(float InGamma,const EDisplayClusterColorPremultiply InPremultiply=EDisplayClusterColorPremultiply::None)
```

AST · строки 45–48

```
48 Инициализирует — : Encoding(EDisplayClusterColorEncoding::Gamma) , GammaValue(InGamma), Premultiply(InPremultiply)
48 Пустое тело функции.
```

<a id="sym-802774"></a>

## FDisplayClusterColorEncoding::GetEqualEncoding

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 51 · function

```
EDisplayClusterColorEncoding FDisplayClusterColorEncoding::GetEqualEncoding() const
```

AST · строки 51–65

```
54 Если (Encoding == EDisplayClusterColorEncoding::Gamma && GammaValue == 1.f)
56   Возвращает EDisplayClusterColorEncoding::Linear
59 Иначе
59   Если (Encoding == EDisplayClusterColorEncoding::Gamma && (GammaValue <= 0.f || GammaValue == 2.2f))
61     Возвращает EDisplayClusterColorEncoding::sRGB
64 Возвращает Encoding
```

<a id="sym-802775"></a>

## FDisplayClusterColorEncoding::operator ==

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 68 · function

```
bool FDisplayClusterColorEncoding::operator ==(const FDisplayClusterColorEncoding & In) const
```

AST · строки 68–76

```
70 Если (Premultiply != In.Premultiply)
72   Возвращает false
75 Возвращает IsEqualsGammaEncoding(In)
```

<a id="sym-802776"></a>

## FDisplayClusterColorEncoding::IsEqualsGammaEncoding

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterColorEncoding.h, строка 79 · function

```
bool FDisplayClusterColorEncoding::IsEqualsGammaEncoding(const FDisplayClusterColorEncoding & In) const
```

AST · строки 79–102

```
81 Если (Encoding == In.Encoding)
84   Если (Encoding != EDisplayClusterColorEncoding::Gamma)
86     Возвращает true
90   Если (GammaValue == In.GammaValue)
92     Возвращает true
96 Если (GetEqualEncoding() == In.GetEqualEncoding())
98   Возвращает true
101 Возвращает false
```

<a id="sym-802777"></a>

## UE::nDisplay::Core::FConditionalState::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 55 · prototype

```
UE::nDisplay::Core::FConditionalState::DECLARE_DELEGATE_RetVal_ThreeParams(StateDataType,FMakeDecisionDelegate,const StateDataType &,const InputDataType &,ContextDataType &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (StateDataType,FMakeDecisionDelegate,const StateDataType &,const InputDataType &,ContextDataType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-802778"></a>

## UE::nDisplay::Core::FConditionalState::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 66 · prototype

```
UE::nDisplay::Core::FConditionalState::DECLARE_EVENT_TwoParams(FConditionalState,FOnStateChanged,const StateDataType &,const StateDataType &)
```

Явное объявление · строки 66–66

```
Объявляет событие. Аргументы объявления — (FConditionalState,FOnStateChanged,const StateDataType &,const StateDataType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-802779"></a>

## UE::nDisplay::Core::FConditionalState::FConditionalState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 71 · function

```
UE::nDisplay::Core::FConditionalState::FConditionalState()
```

AST · строки 71–74

```
72 Инициализирует — : CurrentState(StateDataType()) , ContextData(ContextDataType())
74 Пустое тело функции.
```

<a id="sym-802780"></a>

## UE::nDisplay::Core::FConditionalState::FConditionalState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 76 · function

```
UE::nDisplay::Core::FConditionalState::FConditionalState(const StateDataType & InInitialState)
```

AST · строки 76–79

```
77 Инициализирует — : CurrentState(InInitialState) , ContextData(ContextDataType())
79 Пустое тело функции.
```

<a id="sym-802781"></a>

## UE::nDisplay::Core::FConditionalState::FConditionalState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 81 · function

```
UE::nDisplay::Core::FConditionalState::FConditionalState(const StateDataType & InInitialState,const ContextDataType & InContextData)
```

AST · строки 81–84

```
82 Инициализирует — : CurrentState(InInitialState) , ContextData(InContextData)
84 Пустое тело функции.
```

<a id="sym-802782"></a>

## UE::nDisplay::Core::FConditionalState::~FConditionalState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 86 · prototype

```
UE::nDisplay::Core::FConditionalState::~FConditionalState()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802783"></a>

## UE::nDisplay::Core::FConditionalState::Evaluate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 95 · function

```
void UE::nDisplay::Core::FConditionalState::Evaluate(const InputDataType & NewInput)
```

AST · строки 95–107

```
97 Объявляет — StateDataType NewState = OnMakeDecision.IsBound() ? OnMakeDecision.Execute(CurrentState, NewInput, ContextData) : CurrentState;
101 Если (CurrentState != NewState)
103   Объявляет — StateDataType OldState = CurrentState;
104   Записывает в CurrentState значение NewState
105   Вызывает OnStateChanged.Broadcast(OldState, NewState)
```

<a id="sym-802784"></a>

## UE::nDisplay::Core::FConditionalState::GetState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConditionalState.h, строка 114 · function

```
const StateDataType & UE::nDisplay::Core::FConditionalState::GetState() const
```

Границы Ctags · строки 114–117

```
116 Возвращает CurrentState
```

<a id="sym-802785"></a>

## FDisplayClusterConsoleExec::Exec

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConsoleExec.h, строка 19 · prototype

```
bool FDisplayClusterConsoleExec::Exec(const FDisplayClusterClusterEventJson & InEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799274)

Комментарий исходника

```
Runs console commands from JSON cluster events
```

<a id="sym-802786"></a>

## FDisplayClusterConsoleExec::Exec

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterConsoleExec.h, строка 22 · prototype

```
bool FDisplayClusterConsoleExec::Exec(const FString & InExecutorName,const FString & InExecCommand)
```

[Разбор связанной реализации](symbols-0800.md#sym-799275)

Комментарий исходника

```
Generic console command runner
```

<a id="sym-802787"></a>

## TDisplayClusterDataCache::~TDisplayClusterDataCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 34 · function

```
TDisplayClusterDataCache::~TDisplayClusterDataCache()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Release()
```

<a id="sym-802788"></a>

## TDisplayClusterDataCache::HashString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 40 · function

```
FString TDisplayClusterDataCache::HashString(const FString & InString)
```

AST · строки 40–43

```
42 Возвращает FMD5::HashAnsiString(*InString.ToLower())
```

<a id="sym-802789"></a>

## TDisplayClusterDataCache::Find

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 46 · function

```
TSharedPtr<DataType,ESPMode::ThreadSafe> TDisplayClusterDataCache::Find(const FString & InUniqueDataName)
```

AST · строки 46–60

```
48 Если (DataType::IsDataCacheEnabled())
50   Если (FCachedObject* ExistCachedObject = CachedObjects.FindByPredicate([InUniqueDataName](const FCachedObject& CachedObjectIt) { return CachedObjectIt.IsNameEqual(InUniqueDataName); }))
55     Возвращает ExistCachedObject->DataRef
59 Возвращает nullptr
```

<a id="sym-802790"></a>

## TDisplayClusterDataCache::Find::__anon53070b280102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 51 · function

```
TDisplayClusterDataCache::Find::__anon53070b280102(const FCachedObject& CachedObjectIt)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [InUniqueDataName]
52 Возвращает CachedObjectIt.IsNameEqual(InUniqueDataName)
```

<a id="sym-802791"></a>

## TDisplayClusterDataCache::Add

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 63 · function

```
void TDisplayClusterDataCache::Add(const TSharedPtr<DataType,ESPMode::ThreadSafe> & InDataRef)
```

AST · строки 63–71

```
65 Если (DataType::IsDataCacheEnabled())
67   Вызывает CachedObjects.Add(FCachedObject(InDataRef))
69   Вызывает UpdateTickableGameObject()
```

<a id="sym-802792"></a>

## TDisplayClusterDataCache::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 77 · function

```
void TDisplayClusterDataCache::Release()
```

AST · строки 77–81

```
79 Вызывает CachedObjects.Empty()
80 Вызывает UpdateTickableGameObject()
```

<a id="sym-802793"></a>

## TDisplayClusterDataCache::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 86 · function

```
void TDisplayClusterDataCache::Tick(float DeltaTime)
```

AST · строки 86–122

```
89 Если (!DataType::IsDataCacheEnabled())
91   Вызывает Release()
93   Завершает вызов без значения
96 Объявляет — const int32 TimeOutInFrames = DataType::GetDataCacheTimeOutInFrames();
99 Цикл — for (int32 Index = 0; Index < CachedObjects.Num(); Index++)
101   Если (CachedObjects[Index].DataRef.GetSharedReferenceCount() >1 || TimeOutInFrames < 0)
104     Записывает в CachedObjects[Index].FramesInCachedState значение 0
106   Иначе
109     Операция — CachedObjects[Index].FramesInCachedState++
112     Если (CachedObjects[Index].FramesInCachedState > TimeOutInFrames)
116       Вызывает CachedObjects.RemoveAt(Index--)
121 Вызывает UpdateTickableGameObject()
```

<a id="sym-802794"></a>

## TDisplayClusterDataCache::UpdateTickableGameObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 125 · function

```
void TDisplayClusterDataCache::UpdateTickableGameObject()
```

AST · строки 125–145

```
127 Если (CachedObjects.IsEmpty())
130   Если (TickableGameObject.IsValid() && TickHandle.IsValid())
132     Вызывает TickableGameObject->OnTick().Remove(TickHandle)
135   Вызывает TickableGameObject.Reset()
137 Иначе
139   Если (!TickableGameObject.IsValid())
141     Записывает в TickableGameObject значение MakeUnique<FDisplayClusterTickableGameObject >()
142     Записывает в TickHandle значение TickableGameObject->OnTick().AddRaw(this, &TDisplayClusterDataCache<DataType>::Tick)
```

<a id="sym-802795"></a>

## TDisplayClusterDataCache::FCachedObject::FCachedObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 150 · function

```
TDisplayClusterDataCache::FCachedObject::FCachedObject(const TSharedPtr<DataType,ESPMode::ThreadSafe> & InDataRef)
```

AST · строки 150–152

```
151 Инициализирует — : DataRef(InDataRef)
152 Пустое тело функции.
```

<a id="sym-802796"></a>

## TDisplayClusterDataCache::FCachedObject::~FCachedObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 154 · function

```
TDisplayClusterDataCache::FCachedObject::~FCachedObject()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Release()
```

<a id="sym-802797"></a>

## TDisplayClusterDataCache::FCachedObject::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 160 · function

```
void TDisplayClusterDataCache::FCachedObject::Release()
```

AST · строки 160–170

```
162 Если (DataRef.IsValid())
165   Вызывает DataRef->ReleaseDataCacheItem()
166   Вызывает DataRef.Reset()
169 Записывает в FramesInCachedState значение 0
```

<a id="sym-802798"></a>

## TDisplayClusterDataCache::FCachedObject::IsNameEqual

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterDataCache.h, строка 172 · function

```
bool TDisplayClusterDataCache::FCachedObject::IsNameEqual(const FString & InName) const
```

AST · строки 172–175

```
174 Возвращает DataRef.IsValid() && DataRef->GetDataCacheName() == InName
```

<a id="sym-802799"></a>

## DisplayClusterHelpers::str::BoolToStr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 32 · function

```
FString DisplayClusterHelpers::str::BoolToStr(bool bVal,bool bAsWord=true)
```

AST · строки 32–37

```
34 Возвращает (bVal ? (bAsWord ? FString(TEXT("true")) : FString(TEXT("1"))) : (bAsWord ? FString(TEXT("false")) : FString(TEXT("0"))))
```

<a id="sym-802800"></a>

## DisplayClusterHelpers::str::TrimStringValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 39 · function

```
void DisplayClusterHelpers::str::TrimStringValue(FString & InLine,bool bTrimQuotes=true)
```

AST · строки 39–57

```
42 Вызывает InLine.TrimStartAndEndInline()
44 Вызывает InLine.RemoveFromStart(FString("="))
46 Вызывает InLine.TrimStartAndEndInline()
49 Если (bTrimQuotes)
51   Записывает в InLine значение InLine.TrimQuotes()
55 Вызывает InLine.TrimStartAndEndInline()
```

<a id="sym-802801"></a>

## DisplayClusterHelpers::str::TrimStringValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 59 · function

```
FString DisplayClusterHelpers::str::TrimStringValue(const FString & InLine,bool bTrimQuotes=true)
```

AST · строки 59–64

```
61 Объявляет — FString TempStr = InLine;
62 Вызывает TrimStringValue(TempStr, bTrimQuotes)
63 Возвращает TempStr
```

<a id="sym-802802"></a>

## DisplayClusterHelpers::str::StrToArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 69 · function

```
void DisplayClusterHelpers::str::StrToArray(const FString & InData,const FString & InSeparator,TArray<TVal> & OutData,bool bCullEmpty=true)
```

AST · строки 69–90

```
71 Объявляет — TArray<FString> TempData;
72 Вызывает InData.ParseIntoArray(TempData, *InSeparator, bCullEmpty)
74 Перебор — for (FString& Item : TempData)
76   Вызывает TrimStringValue(Item, false)
79 Перебор — for (const FString& Item : TempData)
81   Если (!bCullEmpty && Item.IsEmpty())
83     Вызывает OutData.AddDefaulted()
85   Иначе
87     Вызывает OutData.Add(DisplayClusterTypesConverter::template FromString<TVal>(Item))
```

<a id="sym-802803"></a>

## DisplayClusterHelpers::str::ArrayToStr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 95 · function

```
FString DisplayClusterHelpers::str::ArrayToStr(const TArray<TVal> & InData,const FString & InSeparator=FString (DisplayClusterStrings::common::ArrayValSeparator),bool bAddQuotes=true)
```

AST · строки 95–123

```
97 Объявляет — const FString Quotes("\"");
99 Объявляет — FString ResultStr;
100 Вызывает ResultStr.Reserve(255)
102 Если (bAddQuotes)
104   Записывает в ResultStr значение Quotes
107 Перебор — for (const auto& it : InData)
109   Обновляет ResultStr операцией += с FString::Printf(TEXT("%s%s"), *DisplayClusterTypesConverter::template ToString(it), *InSeparator)
112 Если (InSeparator.Len() > 0 && InData.Num() > 0)
114   Вызывает ResultStr.RemoveAt(ResultStr.Len() - InSeparator.Len(), InSeparator.Len(), bAddQuotes ? EAllowShrinking::No : EAllowShrinking::Yes)
117 Если (bAddQuotes)
119   Обновляет ResultStr операцией += с Quotes
122 Возвращает ResultStr
```

<a id="sym-802804"></a>

## DisplayClusterHelpers::str::StrToSet

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 128 · function

```
void DisplayClusterHelpers::str::StrToSet(const FString & InData,const FString & InSeparator,TSet<TVal> & OutData,bool bCullEmpty=true)
```

AST · строки 128–134

```
130 Объявляет — TArray<FString> TempData;
131 Вызывает StrToArray<TVal>(InData, InSeparator, TempData, bCullEmpty)
132 Вызывает OutData.Reset()
133 Вызывает OutData.Append(TempData)
```

<a id="sym-802805"></a>

## DisplayClusterHelpers::str::SetToStr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 139 · function

```
FString DisplayClusterHelpers::str::SetToStr(const TSet<TVal> & InData,const FString & InSeparator=FString (DisplayClusterStrings::common::ArrayValSeparator),bool bAddQuotes=true)
```

AST · строки 139–142

```
141 Возвращает ArrayToStr<TVal>(InData.Array(), InSeparator, bAddQuotes)
```

<a id="sym-802806"></a>

## DisplayClusterHelpers::str::StrToMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 147 · function

```
void DisplayClusterHelpers::str::StrToMap(const FString & InData,TMap<TKey,TVal> & OutData,const FString & InPairSeparator=FString (DisplayClusterStrings::common::PairSeparator),const FString & InKeyValSeparator=FString (DisplayClusterStrings::common::KeyValSeparator))
```

AST · строки 147–169

```
153 Объявляет — TArray<FString> StrPairs;
154 Вызывает DisplayClusterHelpers::str::template StrToArray<FString>(InData, InPairSeparator, StrPairs)
156 Перебор — for (const FString& StrPair : StrPairs)
158   Объявляет — FString StrKey;
159   Объявляет — FString StrVal;
161   Если (StrPair.Split(InKeyValSeparator, &StrKey, &StrVal, ESearchCase::IgnoreCase))
163     Вызывает TrimStringValue(StrKey)
164     Вызывает TrimStringValue(StrVal)
166     Вызывает OutData.Emplace(DisplayClusterTypesConverter::template FromString<TKey>(StrKey), DisplayClusterTypesConverter::template FromString<TVal>(StrVal))
```

<a id="sym-802807"></a>

## DisplayClusterHelpers::str::MapToStr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 174 · function

```
FString DisplayClusterHelpers::str::MapToStr(const TMap<TKey,TVal> & InData,const FString & InPairSeparator=FString (DisplayClusterStrings::common::PairSeparator),const FString & InKeyValSeparator=FString (DisplayClusterStrings::common::KeyValSeparator),bool bAddQuoutes=true)
```

AST · строки 174–211

```
180 Объявляет — static const auto Quotes = TEXT("\"");
182 Объявляет — FString ResultStr;
183 Вызывает ResultStr.Reserve(255)
185 Если (bAddQuoutes)
187   Записывает в ResultStr значение Quotes
190 Перебор — for (const auto& Pair : InData)
192   Записывает в ResultStr значение FString::Printf(TEXT("%s%s%s%s%s"), *ResultStr, *DisplayClusterTypesConverter::template ToString(Pair.Key), *InKeyValSeparator, *DisplayClusterTypesConverter::template ToString(Pair.Value), *InPairSeparator)
200 Если (InPairSeparator.Len() > 0 && InData.Num() > 0)
202   Вызывает ResultStr.RemoveAt(ResultStr.Len() - InPairSeparator.Len(), InPairSeparator.Len(), bAddQuoutes ? EAllowShrinking::No : EAllowShrinking::Yes)
205 Если (bAddQuoutes)
207   Обновляет ResultStr операцией += с Quotes
210 Возвращает ResultStr
```

<a id="sym-802808"></a>

## DisplayClusterHelpers::str::ExtractValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 217 · function

```
bool DisplayClusterHelpers::str::ExtractValue(const FString & InLine,const FString & InParamName,T & OutValue,bool bInTrimQuotes=true)
```

AST · строки 217–233

```
219 Объявляет — FString TempVal;
220 Объявляет — const FString EqToken("=");
223 Объявляет — FString FullParamName = InParamName.TrimStartAndEnd();
224 Записывает в FullParamName значение (FullParamName.EndsWith(EqToken) ? FullParamName : FullParamName + EqToken)
225 Если (FParse::Value(*InLine, *FullParamName, TempVal, false))
227   Вызывает TrimStringValue(TempVal, bInTrimQuotes)
228   Записывает в OutValue значение DisplayClusterTypesConverter::template FromString<T>(TempVal)
229   Возвращает true
232 Возвращает false
```

<a id="sym-802809"></a>

## DisplayClusterHelpers::str::ExtractArray

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 239 · function

```
bool DisplayClusterHelpers::str::ExtractArray(const FString & InLine,const FString & InParamName,const FString & InSeparator,TArray<TVal> & OutValue)
```

AST · строки 239–250

```
241 Объявляет — FString TempVal;
243 Если (ExtractValue(InLine, InParamName, TempVal, false))
245   Вызывает DisplayClusterHelpers::str::template StrToArray<TVal>(TempVal, InSeparator, OutValue)
246   Возвращает true
249 Возвращает false
```

<a id="sym-802810"></a>

## DisplayClusterHelpers::str::ExtractMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 256 · function

```
bool DisplayClusterHelpers::str::ExtractMap(const FString & InLine,const FString & InParamName,TMap<TKey,TVal> & OutData,const FString & InPairSeparator=FString (DisplayClusterStrings::common::PairSeparator),const FString & InKeyValSeparator=FString (DisplayClusterStrings::common::KeyValSeparator))
```

AST · строки 256–275

```
263 Объявляет — TArray<FString> TempPairs;
264 Если (!ExtractArray(InLine, InParamName, InPairSeparator, TempPairs))
266   Возвращает false
269 Перебор — for (const FString& StrPair : TempPairs)
271   Вызывает StrToMap(StrPair, OutData, InPairSeparator, InKeyValSeparator)
274 Возвращает true
```

<a id="sym-802811"></a>

## DisplayClusterHelpers::map::ExtractValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 286 · function

```
bool DisplayClusterHelpers::map::ExtractValue(const TMap<FString,TVal> & InMap,const FString & InKey,TVal & OutValue,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 286–298

```
288 Перебор — for (const auto& it : InMap)
290   Если (InKey.Equals(it.Key, SearchCase))
292     Записывает в OutValue значение it.Value
293     Возвращает true
297 Возвращает false
```

<a id="sym-802812"></a>

## DisplayClusterHelpers::map::ExtractValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 302 · function

```
TVal DisplayClusterHelpers::map::ExtractValue(const TMap<FString,TVal> & InMap,const FString & InKey,const TVal & DefaultValue,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 302–306

```
304 Объявляет — TVal TempVal;
305 Возвращает (DisplayClusterHelpers::map::template ExtractValue(InMap, InKey, TempVal, SearchCase) ? TempVal : DefaultValue)
```

<a id="sym-802813"></a>

## DisplayClusterHelpers::map::ExtractValueFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 310 · function

```
bool DisplayClusterHelpers::map::ExtractValueFromString(const TMap<FString,FString> & InMap,const FString & InKey,TReturn & OutValue,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 310–320

```
312 Объявляет — FString TempValue;
313 Если (DisplayClusterHelpers::map::template ExtractValue(InMap, InKey, TempValue, SearchCase))
315   Записывает в OutValue значение DisplayClusterTypesConverter::template FromString<TReturn>(TempValue)
316   Возвращает true
319 Возвращает false
```

<a id="sym-802814"></a>

## DisplayClusterHelpers::map::ExtractValueFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 324 · function

```
TReturn DisplayClusterHelpers::map::ExtractValueFromString(const TMap<FString,FString> & InMap,const FString & InKey,const TReturn & DefaultValue,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 324–333

```
326 Объявляет — FString TempValue;
327 Если (DisplayClusterHelpers::map::template ExtractValue(InMap, InKey, TempValue, SearchCase))
329   Возвращает DisplayClusterTypesConverter::template FromString<TReturn>(TempValue)
332 Возвращает DefaultValue
```

<a id="sym-802815"></a>

## DisplayClusterHelpers::map::ExtractArrayFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 337 · function

```
bool DisplayClusterHelpers::map::ExtractArrayFromString(const TMap<FString,FString> & InMap,const FString & InKey,TArray<TVal> & OutArray,const FString & InSeparator=DisplayClusterStrings::common::ArrayValSeparator,bool bCullEmpty=true,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 337–352

```
344 Объявляет — FString TempValue;
345 Если (DisplayClusterHelpers::map::template ExtractValue(InMap, InKey, TempValue, SearchCase))
347   Вызывает DisplayClusterHelpers::str::template StrToArray(TempValue, InSeparator, OutArray, bCullEmpty)
348   Возвращает true
351 Возвращает false
```

<a id="sym-802816"></a>

## DisplayClusterHelpers::map::ExtractMapFromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 356 · function

```
bool DisplayClusterHelpers::map::ExtractMapFromString(const TMap<FString,FString> & InMap,const FString & InKey,TMap<TKey,TVal> & OutMap,const FString & InPairSeparator=FString (DisplayClusterStrings::common::PairSeparator),const FString & InKeyValSeparator=FString (DisplayClusterStrings::common::KeyValSeparator),ESearchCase::Type SearchCase=ESearchCase::IgnoreCase)
```

AST · строки 356–372

```
364 Объявляет — FString TempValue;
365 Если (DisplayClusterHelpers::map::template ExtractValue(InMap, InKey, TempValue, SearchCase))
367   Вызывает DisplayClusterHelpers::str::template StrToMap(TempValue, OutMap, InPairSeparator, InKeyValSeparator)
368   Возвращает true
371 Возвращает false
```

<a id="sym-802817"></a>

## DisplayClusterHelpers::game::FindAllActors

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 381 · function

```
void DisplayClusterHelpers::game::FindAllActors(UWorld * World,TArray<T * > & Out)
```

AST · строки 381–391

```
383 Цикл — for (TActorIterator<AActor> It(World, T::StaticClass()); It; ++It)
385   Объявляет — T* Actor = Cast<T>(*It);
386   Если (IsValid(Actor))
388     Вызывает Out.Add(Actor)
```

<a id="sym-802818"></a>

## DisplayClusterHelpers::filesystem::GetFullPathForConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 401 · function

```
FString DisplayClusterHelpers::filesystem::GetFullPathForConfig(const FString & RelativeConfig)
```

AST · строки 401–428

```
403 Если (!FPaths::IsRelative(RelativeConfig))
405   Возвращает RelativeConfig
408 Объявляет — TArray<FString> LookupRoots;
411 Вызывает LookupRoots.Emplace(FPaths::LaunchDir())
413 Вызывает LookupRoots.Emplace(FPaths::ProjectDir())
415 Перебор — for (const FString& Root : LookupRoots)
417   Объявляет — const FString AbsoluteRoot = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*Root);
418   Объявляет — const FString AbsoluteConfig = FPaths::ConvertRelativePathToFull(Root, RelativeConfig);
420   Если (FPaths::FileExists(AbsoluteConfig))
422     Возвращает AbsoluteConfig
427 Возвращает RelativeConfig
```

<a id="sym-802819"></a>

## DisplayClusterHelpers::filesystem::GetOrderedConfigResourceDirs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 431 · function

```
TArray<FString> DisplayClusterHelpers::filesystem::GetOrderedConfigResourceDirs()
```

AST · строки 431–454

```
433 Объявляет — TArray<FString> OutDirs;
436 Объявляет — IDisplayClusterConfigManager* const ConfigMgr = IDisplayCluster::Get().GetConfigMgr();
437 Если (ConfigMgr)
439   Объявляет — const FString ConfigPath = ConfigMgr->GetConfigPath();
440   Если (!ConfigPath.IsEmpty())
442     Вызывает OutDirs.Add(FPaths::GetPath(ConfigPath))
448 Вызывает OutDirs.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()))
451 Вызывает OutDirs.Add(FPaths::RootDir())
453 Возвращает OutDirs
```

<a id="sym-802820"></a>

## DisplayClusterHelpers::filesystem::GetRelativePathForConfigResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 459 · function

```
FString DisplayClusterHelpers::filesystem::GetRelativePathForConfigResource(const FString & ResourceFullPath)
```

AST · строки 459–478

```
461 Объявляет — FString CleanResourceFullPath = DisplayClusterHelpers::str::TrimStringValue(ResourceFullPath);
462 Вызывает FPaths::NormalizeFilename(CleanResourceFullPath)
464 Если (!CleanResourceFullPath.IsEmpty())
467   Перебор — for (const FString& ResourcePathIt : GetOrderedConfigResourceDirs())
469     Если (CleanResourceFullPath.StartsWith(ResourcePathIt))
472       Возвращает CleanResourceFullPath.Mid(ResourcePathIt.Len())
477 Возвращает CleanResourceFullPath
```

<a id="sym-802821"></a>

## DisplayClusterHelpers::filesystem::GetFullPathForConfigResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 480 · function

```
FString DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(const FString & ResourcePath)
```

AST · строки 480–503

```
482 Объявляет — FString CleanResourcePath = DisplayClusterHelpers::str::TrimStringValue(ResourcePath);
483 Вызывает FPaths::NormalizeFilename(CleanResourcePath)
485 Если (FPaths::IsRelative(CleanResourcePath))
488   Перебор — for (const FString& ResourcePathIt : GetOrderedConfigResourceDirs())
490     Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(ResourcePathIt, CleanResourcePath);
491     Если (FPaths::FileExists(FullPath))
493       Возвращает FullPath
497 Иначе
499   Возвращает CleanResourcePath
502 Возвращает FString()
```

<a id="sym-802822"></a>

## DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterHelpers.h, строка 509 · function

```
FString DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL(const FString & InRelativePathForThirdPartyDll)
```

AST · строки 509–523

```
512 Объявляет — const FString PluginDir = IPluginManager::Get().FindPlugin(TEXT("nDisplay"))->GetBaseDir();
513 Объявляет — const FString FullPath = FPaths::Combine(PluginDir, TEXT("Source/ThirdParty"), InRelativePathForThirdPartyDll);
514 Если (FPaths::FileExists(FullPath))
516   Возвращает FullPath
522 Возвращает InRelativePathForThirdPartyDll
```

<a id="sym-802823"></a>

## FDisplayClusterActorRef::FDisplayClusterActorRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 21 · function

```
FDisplayClusterActorRef::FDisplayClusterActorRef()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-802824"></a>

## FDisplayClusterActorRef::FDisplayClusterActorRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 24 · function

```
FDisplayClusterActorRef::FDisplayClusterActorRef(const FDisplayClusterActorRef & InActorRef)
```

AST · строки 24–30

```
25 Инициализирует — : WorldPtr(InActorRef.WorldPtr) , ActorClassName(InActorRef.ActorClassName) , ActorClassPtr(InActorRef.ActorClassPtr) , ActorName(InActorRef.ActorName) , ActorPtr(InActorRef.ActorPtr)
30 Пустое тело функции.
```

<a id="sym-802825"></a>

## FDisplayClusterActorRef::~FDisplayClusterActorRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 32 · function

```
FDisplayClusterActorRef::~FDisplayClusterActorRef()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-802826"></a>

## FDisplayClusterActorRef::IsDefinedSceneActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 36 · function

```
bool FDisplayClusterActorRef::IsDefinedSceneActor() const
```

AST · строки 36–39

```
38 Возвращает !ActorClassName.IsEmpty() && !ActorName.IsNone()
```

<a id="sym-802827"></a>

## FDisplayClusterActorRef::GetSceneActorWeakPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 42 · function

```
const TWeakObjectPtr<AActor> FDisplayClusterActorRef::GetSceneActorWeakPtr() const
```

AST · строки 42–51

```
44 Объявляет — FScopeLock lock(&DataGuard);
45 Если (!IsDefinedSceneActor())
47   Возвращает nullptr
50 Возвращает ActorPtr
```

<a id="sym-802828"></a>

## FDisplayClusterActorRef::GetOrFindSceneActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 55 · function

```
AActor * FDisplayClusterActorRef::GetOrFindSceneActor() const
```

AST · строки 55–92

```
57 Объявляет — FScopeLock lock(&DataGuard);
59 Если (!IsDefinedSceneActor())
61   Возвращает nullptr
64 Если (!ActorPtr.IsValid())
66   Вызывает ActorPtr.Reset()
69   Если (IsEngineExitRequested())
71     Возвращает nullptr
75   Если (UpdateWorldPtr() && UpdateActorClassPtr())
78     Цикл — for (TActorIterator<AActor> It(WorldPtr.Get(), ActorClassPtr.Get(), EActorIteratorFlags::SkipPendingKill); It; ++It)
80       Объявляет — AActor* Actor = *It;
81       Если (Actor != nullptr && !Actor->IsTemplate() && Actor->GetFName() == ActorName)
83         Записывает в ActorPtr значение TWeakObjectPtr<AActor>(Actor)
84         Возвращает Actor
91 Возвращает ActorPtr.Get()
```

<a id="sym-802829"></a>

## FDisplayClusterActorRef::SetSceneActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 94 · function

```
bool FDisplayClusterActorRef::SetSceneActor(const AActor * InActor)
```

AST · строки 94–119

```
96 Объявляет — FScopeLock lock(&DataGuard);
98 Вызывает ResetSceneActor()
100 Если (InActor)
102   Объявляет — UClass* ActorClass = InActor->GetClass();
103   Если (ActorClass != nullptr)
105     Записывает в ActorClassName значение ActorClass->GetPathName()
106     Записывает в ActorName значение InActor->GetFName()
108     Записывает в WorldPtr значение TWeakObjectPtr<UWorld>(InActor->GetWorld())
109     Записывает в ActorClassPtr значение TWeakObjectPtr<UClass>(ActorClass)
112     Записывает в ActorPtr значение TWeakObjectPtr<AActor>((AActor*)InActor)
114     Возвращает true
118 Возвращает false
```

<a id="sym-802830"></a>

## FDisplayClusterActorRef::ResetSceneActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 121 · function

```
void FDisplayClusterActorRef::ResetSceneActor()
```

AST · строки 121–131

```
123 Объявляет — FScopeLock lock(&DataGuard);
125 Вызывает ActorClassName.Empty()
126 Записывает в ActorName значение FName()
128 Вызывает WorldPtr.Reset()
129 Вызывает ActorClassPtr.Reset()
130 Вызывает ActorPtr.Reset()
```

<a id="sym-802831"></a>

## FDisplayClusterActorRef::UpdateWorldPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 135 · function

```
bool FDisplayClusterActorRef::UpdateWorldPtr() const
```

AST с фрагментами · строки 135–165

```
137 Если (!WorldPtr.IsValid())
139   Объявляет — UWorld* CurrentWorld = nullptr;
141   Ветка препроцессора — #if WITH_EDITOR
143     Если (GIsEditor && IsValid(GEditor))
145       Записывает в CurrentWorld значение GEditor->GetEditorWorldContext().World()
147     Фрагмент с неоднозначным синтаксисом — else
149   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
151     Записывает в CurrentWorld значение IsValid(GameEngine) ? GameEngine->GetGameWorld() : nullptr
154   Если (!IsValid(CurrentWorld))
156     Вызывает WorldPtr.Reset()
158     Возвращает false
161   Записывает в WorldPtr значение TWeakObjectPtr<UWorld>(CurrentWorld)
164 Возвращает true
```

<a id="sym-802832"></a>

## FDisplayClusterActorRef::UpdateActorClassPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 168 · function

```
bool FDisplayClusterActorRef::UpdateActorClassPtr() const
```

AST · строки 168–180

```
170 Объявляет — UClass* ActorClass = ActorClassName.IsEmpty() ? nullptr : StaticLoadClass(UObject::StaticClass(), nullptr, *ActorClassName, NULL, LOAD_None, NULL);
171 Если (!ActorClass)
173   Вызывает ActorClassPtr.Reset()
174   Возвращает false
177 Записывает в ActorClassPtr значение TWeakObjectPtr<UClass>(ActorClass)
179 Возвращает true
```

<a id="sym-802833"></a>

## FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 203 · function

```
FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef()
```

AST · строки 203–205

```
204 Инициализирует — : FDisplayClusterActorRef()
205 Пустое тело функции.
```

<a id="sym-802834"></a>

## FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 207 · function

```
FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef(const FDisplayClusterSceneComponentRef & InComponentRef)
```

AST · строки 207–211

```
208 Инициализирует — : FDisplayClusterActorRef(InComponentRef) , ComponentName(InComponentRef.ComponentName) , ComponentPtr(InComponentRef.ComponentPtr)
211 Пустое тело функции.
```

<a id="sym-802835"></a>

## FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 213 · function

```
FDisplayClusterSceneComponentRef::FDisplayClusterSceneComponentRef(USceneComponent * InComponent)
```

Передаёт управление SetSceneComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает SetSceneComponent(InComponent)
```

<a id="sym-802836"></a>

## FDisplayClusterSceneComponentRef::IsDefinedSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 219 · function

```
bool FDisplayClusterSceneComponentRef::IsDefinedSceneComponent() const
```

AST · строки 219–222

```
221 Возвращает !ComponentName.IsNone() && IsDefinedSceneActor()
```

<a id="sym-802837"></a>

## FDisplayClusterSceneComponentRef::IsSceneComponentValid

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 224 · function

```
bool FDisplayClusterSceneComponentRef::IsSceneComponentValid() const
```

AST · строки 224–227

```
226 Возвращает ComponentPtr.IsValid() && !ComponentPtr.IsStale()
```

<a id="sym-802838"></a>

## FDisplayClusterSceneComponentRef::GetOrFindSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 231 · prototype

```
USceneComponent * FDisplayClusterSceneComponentRef::GetOrFindSceneComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799302)

Комментарий исходника

```
Return component object ptr.
For killed object ptr, reset and find component new object ptr by name and save to [mutable] ComponentPtr
```

<a id="sym-802839"></a>

## FDisplayClusterSceneComponentRef::SetSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 233 · function

```
bool FDisplayClusterSceneComponentRef::SetSceneComponent(USceneComponent * const InComponent)
```

AST · строки 233–247

```
235 Объявляет — FScopeLock lock(&DataGuard);
237 Вызывает ResetSceneComponent()
239 Если (InComponent != nullptr && SetSceneActor(InComponent->GetOwner()))
241   Записывает в ComponentName значение InComponent->GetFName()
242   Записывает в ComponentPtr значение TWeakObjectPtr<USceneComponent>(InComponent)
243   Возвращает true
246 Возвращает false
```

<a id="sym-802840"></a>

## FDisplayClusterSceneComponentRef::ResetSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 249 · function

```
void FDisplayClusterSceneComponentRef::ResetSceneComponent()
```

AST · строки 249–257

```
251 Объявляет — FScopeLock lock(&DataGuard);
253 Вызывает ResetSceneActor()
255 Записывает в ComponentName значение FName()
256 Вызывает ComponentPtr.Reset()
```

<a id="sym-802841"></a>

## FDisplayClusterSceneComponentRef::IsEqualsComponentName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 259 · function

```
bool FDisplayClusterSceneComponentRef::IsEqualsComponentName(const FName & InComponentName) const
```

Результат определяет оператор == для левого операнда ComponentName и правого операнда InComponentName.

AST · строки 259–262

```
261 Возвращает ComponentName == InComponentName
```

<a id="sym-802842"></a>

## FDisplayClusterComponentRef::FDisplayClusterComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 275 · function

```
FDisplayClusterComponentRef::FDisplayClusterComponentRef()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-802843"></a>

## FDisplayClusterComponentRef::FDisplayClusterComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 277 · function

```
FDisplayClusterComponentRef::FDisplayClusterComponentRef(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в Name значение InName
```

<a id="sym-802844"></a>

## FDisplayClusterComponentRef::operator ==

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterObjectRef.h, строка 285 · function

```
bool FDisplayClusterComponentRef::operator ==(const FDisplayClusterComponentRef & OtherRef) const
```

Результат определяет оператор == для левого операнда Name и правого операнда OtherRef.Name.

AST · строки 285–288

```
287 Возвращает Name == OtherRef.Name
```

<a id="sym-802845"></a>

## FDisplayClusterTickableGameObject::FDisplayClusterTickableGameObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 14 · prototype

```
FDisplayClusterTickableGameObject::FDisplayClusterTickableGameObject()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802846"></a>

## FDisplayClusterTickableGameObject::~FDisplayClusterTickableGameObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 15 · prototype

```
FDisplayClusterTickableGameObject::~FDisplayClusterTickableGameObject()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802847"></a>

## FDisplayClusterTickableGameObject::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 19 · prototype

```
FDisplayClusterTickableGameObject::DECLARE_EVENT_OneParam(FDisplayClusterTickableGameObject,FTickEvent,float)
```

Явное объявление · строки 19–19

```
Объявляет событие. Аргументы объявления — (FDisplayClusterTickableGameObject,FTickEvent,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-802848"></a>

## FDisplayClusterTickableGameObject::OnTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 20 · function

```
FTickEvent & FDisplayClusterTickableGameObject::OnTick()
```

Границы Ctags · строки 20–23

```
22 Возвращает TickEvent
```

<a id="sym-802849"></a>

## FDisplayClusterTickableGameObject::IsTickableInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 25 · function

```
bool FDisplayClusterTickableGameObject::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-802850"></a>

## FDisplayClusterTickableGameObject::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 30 · prototype

```
void FDisplayClusterTickableGameObject::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0800.md#sym-799303)

<a id="sym-802851"></a>

## FDisplayClusterTickableGameObject::GetTickableTickType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 32 · function

```
ETickableTickType FDisplayClusterTickableGameObject::GetTickableTickType() const
```

AST · строки 32–35

```
34 Возвращает ETickableTickType::Always
```

<a id="sym-802852"></a>

## FDisplayClusterTickableGameObject::GetStatId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTickableGameObject.h, строка 37 · function

```
TStatId FDisplayClusterTickableGameObject::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDisplayClusterTickableGameObject, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDisplayClusterTickableGameObject, STATGROUP_Tickables)
```

<a id="sym-802853"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 23 · prototype

```
FString DisplayClusterTypesConverter::ToString(const ConvertFrom & From)
```

Комментарий исходника

```

TYPE --> STRING
```

<a id="sym-802854"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 29 · prototype

```
ConvertTo DisplayClusterTypesConverter::FromString(const FString & From)
```

Комментарий исходника

```

STRING --> TYPE
```

<a id="sym-802855"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 35 · prototype

```
FString DisplayClusterTypesConverter::ToHexString(const ConvertFrom & From)
```

Комментарий исходника

```

TYPE --> HEX STRING
```

<a id="sym-802856"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 41 · prototype

```
ConvertTo DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Комментарий исходника

```

HEX STRING --> TYPE
```

<a id="sym-802857"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 48 · prototype

```
FString DisplayClusterTypesConverter::ToHexString(const float & From)
```

[Разбор связанной реализации](symbols-0803.md#sym-802896)

Комментарий исходника

```

Forward declarations
```

<a id="sym-802858"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 49 · prototype

```
float DisplayClusterTypesConverter::FromHexString(const FString & From)
```

[Разбор связанной реализации](symbols-0803.md#sym-802904)

Комментарий исходника

```

Forward declarations
```

<a id="sym-802859"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 55 · function

```
FString DisplayClusterTypesConverter::ToString(const FString & From)
```

Границы Ctags · строки 55–55

```
55 Возвращает From
```

<a id="sym-802860"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 56 · function

```
FString DisplayClusterTypesConverter::ToString(const bool & From)
```

Границы Ctags · строки 56–56

```
56 Возвращает From ? FString(TEXT("true")) : FString(TEXT("false"))
```

<a id="sym-802861"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 57 · function

```
FString DisplayClusterTypesConverter::ToString(const int8 & From)
```

Возвращает результат FString::FromInt с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–57

```
57 Возвращает FString::FromInt(From)
```

<a id="sym-802862"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 58 · function

```
FString DisplayClusterTypesConverter::ToString(const uint8 & From)
```

Границы Ctags · строки 58–58

```
58 Возвращает ToString(static_cast<int8>(From))
```

<a id="sym-802863"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 59 · function

```
FString DisplayClusterTypesConverter::ToString(const int32 & From)
```

Возвращает результат FString::FromInt с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает FString::FromInt(From)
```

<a id="sym-802864"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 60 · function

```
FString DisplayClusterTypesConverter::ToString(const uint32 & From)
```

Границы Ctags · строки 60–60

```
60 Возвращает ToString(static_cast<int32>(From))
```

<a id="sym-802865"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 61 · function

```
FString DisplayClusterTypesConverter::ToString(const float & From)
```

Возвращает результат FString::SanitizeFloat с аргументами From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает FString::SanitizeFloat(From)
```

<a id="sym-802866"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 62 · function

```
FString DisplayClusterTypesConverter::ToString(const double & From)
```

Границы Ctags · строки 62–62

```
62 Возвращает FString::Printf(TEXT("%lf"), From)
```

<a id="sym-802867"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 63 · function

```
FString DisplayClusterTypesConverter::ToString(const FRotator & From)
```

Возвращает результат From.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–63

```
63 Возвращает From.ToString()
```

<a id="sym-802868"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 64 · function

```
FString DisplayClusterTypesConverter::ToString(const FMatrix & From)
```

Возвращает результат From.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает From.ToString()
```

<a id="sym-802869"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 65 · function

```
FString DisplayClusterTypesConverter::ToString(const FQuat & From)
```

Возвращает результат From.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает From.ToString()
```

<a id="sym-802870"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 66 · function

```
FString DisplayClusterTypesConverter::ToString(const FIntPoint & From)
```

Возвращает результат From.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает From.ToString()
```

<a id="sym-802871"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 69 · function

```
FString DisplayClusterTypesConverter::ToString(const FVector & From)
```

Границы Ctags · строки 69–72

```
71 Возвращает FString::Printf(TEXT("X=%f Y=%f Z=%f"), From.X, From.Y, From.Z)
```

<a id="sym-802872"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 75 · function

```
FString DisplayClusterTypesConverter::ToString(const FVector2D & From)
```

Границы Ctags · строки 75–78

```
77 Возвращает FString::Printf(TEXT("X=%f Y=%f"), From.X, From.Y)
```

<a id="sym-802873"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 81 · function

```
FString DisplayClusterTypesConverter::ToString(const FTimecode & From)
```

Границы Ctags · строки 81–84

```
83 Возвращает FString::Printf(TEXT("%d;%d;%d;%d;%d"), From.bDropFrameFormat ? 1 : 0, From.Hours, From.Minutes, From.Seconds, From.Frames)
```

<a id="sym-802874"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 86 · function

```
FString DisplayClusterTypesConverter::ToString(const FFrameRate & From)
```

Границы Ctags · строки 86–89

```
88 Возвращает FString::Printf(TEXT("%d;%d"), From.Numerator, From.Denominator)
```

<a id="sym-802875"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 91 · function

```
FString DisplayClusterTypesConverter::ToString(const FQualifiedFrameTime & From)
```

Границы Ctags · строки 91–94

```
93 Возвращает FString::Printf(TEXT("%d;%s;%d;%d"), From.Time.GetFrame().Value, *ToHexString(From.Time.GetSubFrame()), From.Rate.Numerator, From.Rate.Denominator)
```

<a id="sym-802876"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 96 · function

```
FString DisplayClusterTypesConverter::ToString(const EDisplayClusterOperationMode & From)
```

Границы Ctags · строки 96–109

```
98 Выбор ветви — switch (From)
100   Ветка EDisplayClusterOperationMode::Cluster
101     Возвращает FString("cluster")
102   Ветка EDisplayClusterOperationMode::Editor
103     Возвращает FString("editor")
104   Ветка EDisplayClusterOperationMode::Disabled
105     Возвращает FString("disabled")
106   Ветка default
107     Возвращает FString("unknown")
```

<a id="sym-802877"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 111 · function

```
FString DisplayClusterTypesConverter::ToString(const EDisplayClusterSyncGroup & From)
```

Границы Ctags · строки 111–124

```
113 Выбор ветви — switch (From)
115   Ветка EDisplayClusterSyncGroup::PreTick
116     Возвращает FString("PreTick")
117   Ветка EDisplayClusterSyncGroup::Tick
118     Возвращает FString("Tick")
119   Ветка EDisplayClusterSyncGroup::PostTick
120     Возвращает FString("PostTick")
123 Возвращает FString("Tick")
```

<a id="sym-802878"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 130 · function

```
FString DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 130–130

```
130 Возвращает From
```

<a id="sym-802879"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 131 · function

```
bool DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 131–131

```
131 Возвращает (From == FString("1") || (From.Equals(FString("true"), ESearchCase::IgnoreCase)))
```

<a id="sym-802880"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 132 · function

```
int8 DisplayClusterTypesConverter::FromString(const FString & From)
```

Возвращает результат FCString::Atoi с аргументами *From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–132

```
132 Возвращает FCString::Atoi(*From)
```

<a id="sym-802881"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 133 · function

```
uint8 DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 133–133

```
133 Возвращает static_cast<uint8>(FromString<int8>(From))
```

<a id="sym-802882"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 134 · function

```
int32 DisplayClusterTypesConverter::FromString(const FString & From)
```

Возвращает результат FCString::Atoi с аргументами *From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–134

```
134 Возвращает FCString::Atoi(*From)
```

<a id="sym-802883"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 135 · function

```
uint32 DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 135–135

```
135 Возвращает static_cast<uint32>(FromString<int32>(From))
```

<a id="sym-802884"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 136 · function

```
float DisplayClusterTypesConverter::FromString(const FString & From)
```

Возвращает результат FCString::Atof с аргументами *From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–136

```
136 Возвращает FCString::Atof(*From)
```

<a id="sym-802885"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 137 · function

```
double DisplayClusterTypesConverter::FromString(const FString & From)
```

Возвращает результат FCString::Atod с аргументами *From. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–137

```
137 Возвращает FCString::Atod(*From)
```

<a id="sym-802886"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 138 · function

```
FVector DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 138–138

```
138 Объявляет — FVector vec;
138 Вызывает vec.InitFromString(From)
138 Возвращает vec
```

<a id="sym-802887"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 139 · function

```
FVector2D DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 139–139

```
139 Объявляет — FVector2D vec;
139 Вызывает vec.InitFromString(From)
139 Возвращает vec
```

<a id="sym-802888"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 140 · function

```
FRotator DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 140–140

```
140 Объявляет — FRotator rot;
140 Вызывает rot.InitFromString(From)
140 Возвращает rot
```

<a id="sym-802889"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 142 · function

```
FMatrix DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 142–188

```
144 Объявляет — FMatrix ResultMatrix = FMatrix::Identity;
145 Объявляет — FPlane Planes[4];
147 Объявляет — int32 IdxStart = 0;
148 Объявляет — int32 IdxEnd = 0;
149 Цикл — for (int PlaneNum = 0; PlaneNum < 4; ++PlaneNum)
151   Записывает в IdxStart значение From.Find(FString(TEXT("[")), ESearchCase::IgnoreCase, ESearchDir::FromStart, IdxEnd)
152   Записывает в IdxEnd значение From.Find(FString(TEXT("]")), ESearchCase::IgnoreCase, ESearchDir::FromStart, IdxStart)
153   Если (IdxStart == INDEX_NONE || IdxEnd == INDEX_NONE || (IdxEnd - IdxStart) < 8)
155     Возвращает ResultMatrix
158   Объявляет — FString StrPlane = From.Mid(IdxStart + 1, IdxEnd - IdxStart - 1);
160   Объявляет — int32 StrLen = 0;
161   Объявляет — int32 NewStrLen = -1;
162   Цикл с условием — while (NewStrLen < StrLen)
164     Записывает в StrLen значение StrPlane.Len()
165     Вызывает StrPlane.ReplaceInline(TEXT("  "), TEXT(" "))
166     Записывает в NewStrLen значение StrPlane.Len()
169   Объявляет — TArray<FString> StrPlaneValues;
170   Вызывает StrPlane.ParseIntoArray(StrPlaneValues, TEXT(" "))
171   Если (StrPlaneValues.Num() != 4)
173     Возвращает ResultMatrix
176   Объявляет — FMatrix::FReal PlaneValues[4] = { 0.f };
177   Цикл — for (int i = 0; i < 4; ++i)
179     Записывает в PlaneValues[i] значение FromString<FMatrix::FReal>(StrPlaneValues[i])
182   Записывает в Planes[PlaneNum] значение FPlane(PlaneValues[0], PlaneValues[1], PlaneValues[2], PlaneValues[3])
185 Записывает в ResultMatrix значение FMatrix(Planes[0], Planes[1], Planes[2], Planes[3])
187 Возвращает ResultMatrix
```

<a id="sym-802890"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 190 · function

```
FQuat DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 190–205

```
192 Объявляет — FQuat Result = FQuat::Identity;
193 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("X="), Result.X) && FParse::Value(*From, TEXT("Y="), Result.Y) && FParse::Value(*From, TEXT("Z="), Result.Z) && FParse::Value(*From, TEXT("W="), Result.W);
199 Если (!bSuccessful)
201   Возвращает FQuat::Identity
204 Возвращает Result
```

<a id="sym-802891"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 207 · function

```
FIntPoint DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 207–220

```
209 Объявляет — FIntPoint Result = FIntPoint::ZeroValue;
210 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("X="), Result.X) && FParse::Value(*From, TEXT("Y="), Result.Y);
214 Если (!bSuccessful)
216   Возвращает FIntPoint::ZeroValue
219 Возвращает Result
```

<a id="sym-802892"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 222 · function

```
FTimecode DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 222–241

```
224 Объявляет — FTimecode timecode;
226 Объявляет — TArray<FString> parts;
227 Вызывает parts.Reserve(5)
228 Объявляет — const int32 found = From.ParseIntoArray(parts, TEXT(";"));
231 Если (found == 5)
233   Записывает в timecode.bDropFrameFormat значение FromString<bool>(parts[0])
234   Записывает в timecode.Hours значение FromString<int32>(parts[1])
235   Записывает в timecode.Minutes значение FromString<int32>(parts[2])
236   Записывает в timecode.Seconds значение FromString<int32>(parts[3])
237   Записывает в timecode.Frames значение FromString<int32>(parts[4])
240 Возвращает timecode
```

<a id="sym-802893"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 243 · function

```
FFrameRate DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 243–259

```
245 Объявляет — FFrameRate frameRate;
247 Объявляет — TArray<FString> parts;
248 Вызывает parts.Reserve(2)
249 Объявляет — const int32 found = From.ParseIntoArray(parts, TEXT(";"));
252 Если (found == 2)
254   Записывает в frameRate.Numerator значение FromString<int32>(parts[0])
255   Записывает в frameRate.Denominator значение FromString<int32>(parts[1])
258 Возвращает frameRate
```

<a id="sym-802894"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 261 · function

```
FQualifiedFrameTime DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 261–278

```
263 Объявляет — FQualifiedFrameTime frameTime;
265 Объявляет — TArray<FString> parts;
266 Вызывает parts.Reserve(4)
267 Объявляет — const int32 found = From.ParseIntoArray(parts, TEXT(";"));
270 Если (found == 4)
272   Записывает в frameTime.Time значение FFrameTime(FromString<int32>(parts[0]), FromHexString<float>(parts[1]))
273   Записывает в frameTime.Rate.Numerator значение FromString<int32>(parts[2])
274   Записывает в frameTime.Rate.Denominator значение FromString<int32>(parts[3])
277 Возвращает frameTime
```

<a id="sym-802895"></a>

## DisplayClusterTypesConverter::FromString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 280 · function

```
EDisplayClusterSyncGroup DisplayClusterTypesConverter::FromString(const FString & From)
```

Границы Ctags · строки 280–296

```
282 Если (From.Equals(TEXT("PreTick")))
284   Возвращает EDisplayClusterSyncGroup::PreTick
286 Иначе
286   Если (From.Equals(TEXT("Tick")))
288     Возвращает EDisplayClusterSyncGroup::Tick
290   Иначе
290     Если (From.Equals(TEXT("PostTick")))
292       Возвращает EDisplayClusterSyncGroup::PostTick
295 Возвращает EDisplayClusterSyncGroup::Tick
```

<a id="sym-802896"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 302 · function

```
FString DisplayClusterTypesConverter::ToHexString(const float & From)
```

Границы Ctags · строки 302–305

```
304 Возвращает BytesToHex(reinterpret_cast<const uint8*>(&From), sizeof(float))
```

<a id="sym-802897"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 307 · function

```
FString DisplayClusterTypesConverter::ToHexString(const double & From)
```

Границы Ctags · строки 307–310

```
309 Возвращает BytesToHex(reinterpret_cast<const uint8*>(&From), sizeof(double))
```

<a id="sym-802898"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 312 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FVector & From)
```

Границы Ctags · строки 312–318

```
314 Возвращает FString::Printf(TEXT("X=%s Y=%s Z=%s"), *DisplayClusterTypesConverter::template ToHexString<>(From.X), *DisplayClusterTypesConverter::template ToHexString<>(From.Y), *DisplayClusterTypesConverter::template ToHexString<>(From.Z))
```

<a id="sym-802899"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 320 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FVector2D & From)
```

Границы Ctags · строки 320–325

```
322 Возвращает FString::Printf(TEXT("X=%s Y=%s"), *DisplayClusterTypesConverter::template ToHexString<>(From.X), *DisplayClusterTypesConverter::template ToHexString<>(From.Y))
```

<a id="sym-802900"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 327 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FRotator & From)
```

Границы Ctags · строки 327–333

```
329 Возвращает FString::Printf(TEXT("P=%s Y=%s R=%s"), *DisplayClusterTypesConverter::template ToHexString<>(From.Pitch), *DisplayClusterTypesConverter::template ToHexString<>(From.Yaw), *DisplayClusterTypesConverter::template ToHexString<>(From.Roll))
```

<a id="sym-802901"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 335 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FMatrix & From)
```

Границы Ctags · строки 335–349

```
337 Объявляет — FString Result;
339 Цикл — for (int i = 0; i < 4; ++i)
341   Обновляет Result операцией += с FString::Printf(TEXT("[%s %s %s %s] "), *DisplayClusterTypesConverter::template ToHexString<>(From.M[i][0]), *DisplayClusterTypesConverter::template ToHexString<>(From.M[i][1]), *DisplayClusterTypesConverter::template ToHexString<>(From.M[i][2]), *DisplayClusterTypesConverter::template ToHexString<>(From.M[i][3]))
348 Возвращает Result
```

<a id="sym-802902"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 351 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FTransform & From)
```

Границы Ctags · строки 351–357

```
353 Возвращает FString::Printf(TEXT("%s|%s|%s"), *DisplayClusterTypesConverter::template ToHexString<>(From.GetLocation()), *DisplayClusterTypesConverter::template ToHexString<>(From.GetRotation().Rotator()), *DisplayClusterTypesConverter::template ToHexString<>(From.GetScale3D()))
```

<a id="sym-802903"></a>

## DisplayClusterTypesConverter::ToHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 359 · function

```
FString DisplayClusterTypesConverter::ToHexString(const FQuat & From)
```

Границы Ctags · строки 359–366

```
361 Возвращает FString::Printf(TEXT("X=%s Y=%s Z=%s W=%s"), *DisplayClusterTypesConverter::template ToHexString<>(From.X), *DisplayClusterTypesConverter::template ToHexString<>(From.Y), *DisplayClusterTypesConverter::template ToHexString<>(From.Z), *DisplayClusterTypesConverter::template ToHexString<>(From.W))
```

<a id="sym-802904"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 373 · function

```
float DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 373–379

```
375 Объявляет — float Result = 0.f;
376 Вызывает checkSlow(From.Len() == 2 * sizeof(Result))
377 Вызывает HexToBytes(From, reinterpret_cast<uint8*>(&Result))
378 Возвращает Result
```

<a id="sym-802905"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 381 · function

```
double DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 381–387

```
383 Объявляет — double Result = 0.f;
384 Вызывает checkSlow(From.Len() == 2 * sizeof(Result))
385 Вызывает HexToBytes(From, reinterpret_cast<uint8*>(&Result))
386 Возвращает Result
```

<a id="sym-802906"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 389 · function

```
FVector DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 389–403

```
391 Объявляет — FString X, Y, Z;
392 Объявляет — FVector Result = FVector::ZeroVector;
394 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("X="), X) && FParse::Value(*From, TEXT("Y="), Y) && FParse::Value(*From, TEXT("Z="), Z);
395 Если (bSuccessful)
397   Записывает в Result.X значение DisplayClusterTypesConverter::template FromHexString<FVector::FReal>(X)
398   Записывает в Result.Y значение DisplayClusterTypesConverter::template FromHexString<FVector::FReal>(Y)
399   Записывает в Result.Z значение DisplayClusterTypesConverter::template FromHexString<FVector::FReal>(Z)
402 Возвращает Result
```

<a id="sym-802907"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 405 · function

```
FVector2D DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 405–418

```
407 Объявляет — FString X, Y;
408 Объявляет — FVector2D Result = FVector2D::ZeroVector;
410 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("X="), X) && FParse::Value(*From, TEXT("Y="), Y);
411 Если (bSuccessful)
413   Записывает в Result.X значение DisplayClusterTypesConverter::template FromHexString<FVector2D::FReal>(X)
414   Записывает в Result.Y значение DisplayClusterTypesConverter::template FromHexString<FVector2D::FReal>(Y)
417 Возвращает Result
```

<a id="sym-802908"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 420 · function

```
FRotator DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 420–434

```
422 Объявляет — FString P, Y, R;
423 Объявляет — FRotator Result = FRotator::ZeroRotator;
425 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("P="), P) && FParse::Value(*From, TEXT("Y="), Y) && FParse::Value(*From, TEXT("R="), R);
426 Если (bSuccessful)
428   Записывает в Result.Pitch значение DisplayClusterTypesConverter::template FromHexString<FRotator::FReal>(P)
429   Записывает в Result.Yaw значение DisplayClusterTypesConverter::template FromHexString<FRotator::FReal>(Y)
430   Записывает в Result.Roll значение DisplayClusterTypesConverter::template FromHexString<FRotator::FReal>(R)
433 Возвращает Result
```

<a id="sym-802909"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 436 · function

```
FMatrix DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 436–482

```
438 Объявляет — FMatrix ResultMatrix = FMatrix::Identity;
439 Объявляет — FPlane Planes[4];
441 Объявляет — int32 IdxStart = 0;
442 Объявляет — int32 IdxEnd = 0;
443 Цикл — for (int PlaneNum = 0; PlaneNum < 4; ++PlaneNum)
445   Записывает в IdxStart значение From.Find(FString(TEXT("[")), ESearchCase::IgnoreCase, ESearchDir::FromStart, IdxEnd)
446   Записывает в IdxEnd значение From.Find(FString(TEXT("]")), ESearchCase::IgnoreCase, ESearchDir::FromStart, IdxStart)
447   Если (IdxStart == INDEX_NONE || IdxEnd == INDEX_NONE || (IdxEnd - IdxStart) < 8)
449     Возвращает ResultMatrix
452   Объявляет — FString StrPlane = From.Mid(IdxStart + 1, IdxEnd - IdxStart - 1);
454   Объявляет — int32 StrLen = 0;
455   Объявляет — int32 NewStrLen = -1;
456   Цикл с условием — while (NewStrLen < StrLen)
458     Записывает в StrLen значение StrPlane.Len()
459     Вызывает StrPlane.ReplaceInline(TEXT("  "), TEXT(" "))
460     Записывает в NewStrLen значение StrPlane.Len()
463   Объявляет — TArray<FString> StrPlaneValues;
464   Вызывает StrPlane.ParseIntoArray(StrPlaneValues, TEXT(" "))
465   Если (StrPlaneValues.Num() != 4)
467     Возвращает ResultMatrix
470   Объявляет — FMatrix::FReal PlaneValues[4] = { 0.f };
471   Цикл — for (int i = 0; i < 4; ++i)
473     Записывает в PlaneValues[i] значение DisplayClusterTypesConverter::template FromHexString<FMatrix::FReal>(StrPlaneValues[i])
476   Записывает в Planes[PlaneNum] значение FPlane(PlaneValues[0], PlaneValues[1], PlaneValues[2], PlaneValues[3])
479 Записывает в ResultMatrix значение FMatrix(Planes[0], Planes[1], Planes[2], Planes[3])
481 Возвращает ResultMatrix
```

<a id="sym-802910"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 484 · function

```
FTransform DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 484–500

```
486 Объявляет — TArray<FString> ComponentStrings;
487 Вызывает From.ParseIntoArray(ComponentStrings, TEXT("|"), true)
488 Если (ComponentStrings.Num() != 3)
490   Возвращает FTransform::Identity
493 Объявляет — const FVector ParsedTranslation = DisplayClusterTypesConverter::template FromHexString<FVector>(ComponentStrings[0]);
494 Объявляет — const FRotator ParsedRotation = DisplayClusterTypesConverter::template FromHexString<FRotator>(ComponentStrings[1]);
495 Объявляет — const FVector ParsedScale = DisplayClusterTypesConverter::template FromHexString<FVector>(ComponentStrings[2]);
497 Объявляет — const FTransform Result(ParsedRotation, ParsedTranslation, ParsedScale);
499 Возвращает Result
```

<a id="sym-802911"></a>

## DisplayClusterTypesConverter::FromHexString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Misc/DisplayClusterTypesConverter.h, строка 502 · function

```
FQuat DisplayClusterTypesConverter::FromHexString(const FString & From)
```

Границы Ctags · строки 502–517

```
504 Объявляет — FString X, Y, Z, W;
505 Объявляет — FQuat Result = FQuat::Identity;
507 Объявляет — const bool bSuccessful = FParse::Value(*From, TEXT("X="), X) && FParse::Value(*From, TEXT("Y="), Y) && FParse::Value(*From, TEXT("Z="), Z) && FParse::Value(*From, TEXT("W="), W);
508 Если (bSuccessful)
510   Записывает в Result.X значение DisplayClusterTypesConverter::template FromHexString<FQuat::FReal>(X)
511   Записывает в Result.Y значение DisplayClusterTypesConverter::template FromHexString<FQuat::FReal>(Y)
512   Записывает в Result.Z значение DisplayClusterTypesConverter::template FromHexString<FQuat::FReal>(Z)
513   Записывает в Result.W значение DisplayClusterTypesConverter::template FromHexString<FQuat::FReal>(W)
516 Возвращает Result
```

<a id="sym-802912"></a>

## FDisplayClusterMeshUVs::FDisplayClusterMeshUVs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshComponentTypes.h, строка 43 · prototype

```
FDisplayClusterMeshUVs::FDisplayClusterMeshUVs()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802913"></a>

## FDisplayClusterMeshUVs::FDisplayClusterMeshUVs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshComponentTypes.h, строка 45 · function

```
FDisplayClusterMeshUVs::FDisplayClusterMeshUVs(const int32 InBaseUVIndex,const int32 InChromakeyUVIndex)
```

AST · строки 45–49

```
47 Записывает в RemapValue[(uint8)ERemapTarget::Base] значение InBaseUVIndex
48 Записывает в RemapValue[(uint8)ERemapTarget::Chromakey] значение InChromakeyUVIndex
```

<a id="sym-802914"></a>

## FDisplayClusterMeshUVs::operator []

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshComponentTypes.h, строка 51 · function

```
const int32 FDisplayClusterMeshUVs::operator [](const ERemapTarget RemapTarget) const
```

AST · строки 51–56

```
53 Вызывает check((uint8)RemapTarget < (uint8)ERemapTarget::COUNT)
55 Возвращает RemapValue[(uint8)RemapTarget]
```

<a id="sym-802915"></a>

## FDisplayClusterMeshUVs::GetSourceGeometryUVIndex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshComponentTypes.h, строка 58 · function

```
const int32 FDisplayClusterMeshUVs::GetSourceGeometryUVIndex(const ERemapTarget RemapTarget,const int32 MaxValue,const int32 DefaultValue) const
```

AST · строки 58–67

```
60 Объявляет — const int32 CurrentValue = operator[](RemapTarget);
63 Объявляет — const int32 Result = (CurrentValue == INDEX_NONE) ? DefaultValue : CurrentValue;
66 Возвращает (Result >= 0 && Result < MaxValue) ? Result : 0
```

<a id="sym-802916"></a>

## FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 23 · prototype

```
FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802917"></a>

## FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 24 · prototype

```
FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry(EDisplayClusterRender_MeshGeometryCreateType CreateType)
```

[Разбор связанной реализации](symbols-0800.md#sym-799991)

<a id="sym-802918"></a>

## FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 25 · prototype

```
FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry(const FDisplayClusterRender_MeshGeometry & In)
```

[Разбор связанной реализации](symbols-0800.md#sym-799990)

<a id="sym-802919"></a>

## FDisplayClusterRender_MeshGeometry::~FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 26 · prototype

```
FDisplayClusterRender_MeshGeometry::~FDisplayClusterRender_MeshGeometry()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802920"></a>

## FDisplayClusterRender_MeshGeometry::LoadFromFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 30 · prototype

```
bool FDisplayClusterRender_MeshGeometry::LoadFromFile(const FString & FullPathFileName,EDisplayClusterRender_MeshGeometryFormat Format=EDisplayClusterRender_MeshGeometryFormat::OBJ)
```

[Разбор связанной реализации](symbols-0800.md#sym-799992)

Комментарий исходника

```
Load geometry from OBJ file
```

<a id="sym-802921"></a>

## FDisplayClusterRender_MeshGeometry::CreatePassthrough

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_MeshGeometry.h, строка 32 · prototype

```
void FDisplayClusterRender_MeshGeometry::CreatePassthrough()
```

[Разбор связанной реализации](symbols-0800.md#sym-799993)

Комментарий исходника

```
Test purpose: create square geometry
```

<a id="sym-802922"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::FDisplayClusterRender_ProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 15 · function

```
FDisplayClusterRender_ProceduralMeshComponentRef::FDisplayClusterRender_ProceduralMeshComponentRef()
```

AST · строки 15–17

```
16 Инициализирует — : FDisplayClusterSceneComponentRef()
17 Пустое тело функции.
```

<a id="sym-802923"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::FDisplayClusterRender_ProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 19 · function

```
FDisplayClusterRender_ProceduralMeshComponentRef::FDisplayClusterRender_ProceduralMeshComponentRef(const FDisplayClusterRender_ProceduralMeshComponentRef & In)
```

AST · строки 19–22

```
20 Инициализирует — : FDisplayClusterSceneComponentRef(In) , bIsProceduralMeshGeometryDirty(In.bIsProceduralMeshGeometryDirty)
22 Пустое тело функции.
```

<a id="sym-802924"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::GetOrFindProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 25 · prototype

```
UProceduralMeshComponent * FDisplayClusterRender_ProceduralMeshComponentRef::GetOrFindProceduralMeshComponent() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800008)

Комментарий исходника

```
Get or find the referenced ProceduralMesh component
```

<a id="sym-802925"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::SetProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 27 · prototype

```
bool FDisplayClusterRender_ProceduralMeshComponentRef::SetProceduralMeshComponentRef(UProceduralMeshComponent * InProceduralMeshComponent)
```

[Разбор связанной реализации](symbols-0801.md#sym-800009)

<a id="sym-802926"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 28 · prototype

```
void FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshComponentRef()
```

[Разбор связанной реализации](symbols-0801.md#sym-800010)

<a id="sym-802927"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::IsProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 30 · prototype

```
bool FDisplayClusterRender_ProceduralMeshComponentRef::IsProceduralMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800011)

<a id="sym-802928"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::MarkProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 31 · prototype

```
void FDisplayClusterRender_ProceduralMeshComponentRef::MarkProceduralMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800012)

<a id="sym-802929"></a>

## FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_ProceduralMeshComponentRef.h, строка 32 · prototype

```
void FDisplayClusterRender_ProceduralMeshComponentRef::ResetProceduralMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800013)

<a id="sym-802930"></a>

## FDisplayClusterRender_StaticMeshComponentRef::FDisplayClusterRender_StaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 15 · function

```
FDisplayClusterRender_StaticMeshComponentRef::FDisplayClusterRender_StaticMeshComponentRef()
```

AST · строки 15–17

```
16 Инициализирует — : FDisplayClusterSceneComponentRef()
17 Пустое тело функции.
```

<a id="sym-802931"></a>

## FDisplayClusterRender_StaticMeshComponentRef::FDisplayClusterRender_StaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 19 · function

```
FDisplayClusterRender_StaticMeshComponentRef::FDisplayClusterRender_StaticMeshComponentRef(const FDisplayClusterRender_StaticMeshComponentRef & In)
```

AST · строки 19–23

```
20 Инициализирует — : FDisplayClusterSceneComponentRef(In) , bIsStaticMeshGeometryDirty(In.bIsStaticMeshGeometryDirty) , MeshGeometryName(In.MeshGeometryName)
23 Пустое тело функции.
```

<a id="sym-802932"></a>

## FDisplayClusterRender_StaticMeshComponentRef::GetOrFindStaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 26 · prototype

```
UStaticMeshComponent * FDisplayClusterRender_StaticMeshComponentRef::GetOrFindStaticMeshComponent() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800015)

Комментарий исходника

```
Get or find the referenced StaticMesh component
```

<a id="sym-802933"></a>

## FDisplayClusterRender_StaticMeshComponentRef::SetStaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 28 · prototype

```
bool FDisplayClusterRender_StaticMeshComponentRef::SetStaticMeshComponentRef(UStaticMeshComponent * InStaticMeshComponent)
```

[Разбор связанной реализации](symbols-0801.md#sym-800016)

<a id="sym-802934"></a>

## FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshComponentRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 29 · prototype

```
void FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshComponentRef()
```

[Разбор связанной реализации](symbols-0801.md#sym-800017)

<a id="sym-802935"></a>

## FDisplayClusterRender_StaticMeshComponentRef::IsStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 31 · prototype

```
bool FDisplayClusterRender_StaticMeshComponentRef::IsStaticMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800018)

<a id="sym-802936"></a>

## FDisplayClusterRender_StaticMeshComponentRef::MarkStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 32 · prototype

```
void FDisplayClusterRender_StaticMeshComponentRef::MarkStaticMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800019)

<a id="sym-802937"></a>

## FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/DisplayClusterRender_StaticMeshComponentRef.h, строка 33 · prototype

```
void FDisplayClusterRender_StaticMeshComponentRef::ResetStaticMeshGeometryDirty() const
```

[Разбор связанной реализации](symbols-0801.md#sym-800020)

<a id="sym-802938"></a>

## IDisplayClusterRender_MeshComponent::~IDisplayClusterRender_MeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 23 · prototype

```
IDisplayClusterRender_MeshComponent::~IDisplayClusterRender_MeshComponent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802939"></a>

## IDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 35 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs(UStaticMeshComponent * InStaticMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent=nullptr,int32 InLODIndex=0)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802940"></a>

## IDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 46 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs(UProceduralMeshComponent * InProceduralMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent=nullptr,const int32 InSectionIndex=0)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802941"></a>

## IDisplayClusterRender_MeshComponent::AssignProceduralMeshSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 55 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignProceduralMeshSection(const FProcMeshSection & InProcMeshSection,const FDisplayClusterMeshUVs & InUVs)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802942"></a>

## IDisplayClusterRender_MeshComponent::AssignStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 65 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignStaticMesh(const UStaticMesh * InStaticMesh,const FDisplayClusterMeshUVs & InUVs,int32 InLODIndex=0)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802943"></a>

## IDisplayClusterRender_MeshComponent::AssignMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 73 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignMeshGeometry(const FDisplayClusterRender_MeshGeometry * InMeshGeometry)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802944"></a>

## IDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 81 · prototype

```
void IDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread(const FDisplayClusterRender_MeshGeometry * InMeshGeometry,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802945"></a>

## IDisplayClusterRender_MeshComponent::ReleaseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 87 · prototype

```
void IDisplayClusterRender_MeshComponent::ReleaseMeshComponent()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802946"></a>

## IDisplayClusterRender_MeshComponent::ReleaseProxyGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 93 · prototype

```
void IDisplayClusterRender_MeshComponent::ReleaseProxyGeometry()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802947"></a>

## IDisplayClusterRender_MeshComponent::GetOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 100 · prototype

```
USceneComponent * IDisplayClusterRender_MeshComponent::GetOriginComponent() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802948"></a>

## IDisplayClusterRender_MeshComponent::GetMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 107 · prototype

```
UMeshComponent * IDisplayClusterRender_MeshComponent::GetMeshComponent() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802949"></a>

## IDisplayClusterRender_MeshComponent::GetStaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 114 · prototype

```
UStaticMeshComponent * IDisplayClusterRender_MeshComponent::GetStaticMeshComponent() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802950"></a>

## IDisplayClusterRender_MeshComponent::GetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 121 · prototype

```
const UStaticMesh * IDisplayClusterRender_MeshComponent::GetStaticMesh() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802951"></a>

## IDisplayClusterRender_MeshComponent::GetProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 128 · prototype

```
UProceduralMeshComponent * IDisplayClusterRender_MeshComponent::GetProceduralMeshComponent() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802952"></a>

## IDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 137 · prototype

```
const FStaticMeshLODResources * IDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources(int32 InLODIndex=0) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802953"></a>

## IDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 146 · prototype

```
const FProcMeshSection * IDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection(const int32 SectionIndex=0) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802954"></a>

## IDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 153 · prototype

```
IDisplayClusterRender_MeshComponentProxy * IDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802955"></a>

## IDisplayClusterRender_MeshComponent::SetGeometryFunc

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 160 · prototype

```
void IDisplayClusterRender_MeshComponent::SetGeometryFunc(const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802956"></a>

## IDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 165 · prototype

```
bool IDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802957"></a>

## IDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 170 · prototype

```
void IDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802958"></a>

## IDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 175 · prototype

```
void IDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802959"></a>

## IDisplayClusterRender_MeshComponent::EqualsMeshComponentName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 180 · prototype

```
bool IDisplayClusterRender_MeshComponent::EqualsMeshComponentName(const FName & InMeshComponentName) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802960"></a>

## IDisplayClusterRender_MeshComponent::GetGeometrySource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponent.h, строка 185 · prototype

```
EDisplayClusterRender_MeshComponentGeometrySource IDisplayClusterRender_MeshComponent::GetGeometrySource() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802961"></a>

## IDisplayClusterRender_MeshComponentProxy::~IDisplayClusterRender_MeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponentProxy.h, строка 13 · prototype

```
IDisplayClusterRender_MeshComponentProxy::~IDisplayClusterRender_MeshComponentProxy()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802962"></a>

## IDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponentProxy.h, строка 21 · prototype

```
bool IDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread(FRHICommandListImmediate & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802963"></a>

## IDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponentProxy.h, строка 28 · prototype

```
bool IDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802964"></a>

## IDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_MeshComponentProxy.h, строка 33 · prototype

```
bool IDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802965"></a>

## IDisplayClusterRender_Texture::~IDisplayClusterRender_Texture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 17 · prototype

```
IDisplayClusterRender_Texture::~IDisplayClusterRender_Texture()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802966"></a>

## IDisplayClusterRender_Texture::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 21 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> IDisplayClusterRender_Texture::ToSharedPtr()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802967"></a>

## IDisplayClusterRender_Texture::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 22 · prototype

```
TSharedPtr<const IDisplayClusterRender_Texture,ESPMode::ThreadSafe> IDisplayClusterRender_Texture::ToSharedPtr() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802968"></a>

## IDisplayClusterRender_Texture::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 36 · prototype

```
void IDisplayClusterRender_Texture::CreateTexture(const void * InTextureData,const uint32 InComponentDepth,const uint32 InBitDepth,uint32_t InWidth,uint32_t InHeight,bool bInHasCPUAccess=false)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802969"></a>

## IDisplayClusterRender_Texture::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 39 · prototype

```
bool IDisplayClusterRender_Texture::IsEnabled() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802970"></a>

## IDisplayClusterRender_Texture::GetData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 42 · prototype

```
void * IDisplayClusterRender_Texture::GetData() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802971"></a>

## IDisplayClusterRender_Texture::GetWidth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 45 · prototype

```
uint32_t IDisplayClusterRender_Texture::GetWidth() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802972"></a>

## IDisplayClusterRender_Texture::GetHeight

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 48 · prototype

```
uint32_t IDisplayClusterRender_Texture::GetHeight() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802973"></a>

## IDisplayClusterRender_Texture::GetPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 51 · prototype

```
EPixelFormat IDisplayClusterRender_Texture::GetPixelFormat() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802974"></a>

## IDisplayClusterRender_Texture::GetComponentDepth

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 54 · prototype

```
uint32 IDisplayClusterRender_Texture::GetComponentDepth() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802975"></a>

## IDisplayClusterRender_Texture::GetRHITexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Containers/IDisplayClusterRender_Texture.h, строка 57 · prototype

```
FRHITexture * IDisplayClusterRender_Texture::GetRHITexture() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802976"></a>

## IDisplayClusterRenderDevice::~IDisplayClusterRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 24 · prototype

```
IDisplayClusterRenderDevice::~IDisplayClusterRenderDevice()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802977"></a>

## IDisplayClusterRenderDevice::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 33 · function

```
bool IDisplayClusterRenderDevice::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–34

```
34 Возвращает true
```

<a id="sym-802978"></a>

## IDisplayClusterRenderDevice::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 39 · function

```
void IDisplayClusterRenderDevice::StartScene(UWorld * World)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-802979"></a>

## IDisplayClusterRenderDevice::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 45 · function

```
void IDisplayClusterRenderDevice::PreTick(float DeltaSeconds)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-802980"></a>

## IDisplayClusterRenderDevice::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 51 · function

```
void IDisplayClusterRenderDevice::EndScene()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-802981"></a>

## IDisplayClusterRenderDevice::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 59 · prototype

```
bool IDisplayClusterRenderDevice::BeginNewFrame(FViewport * InViewport,UWorld * InWorld,FDisplayClusterRenderFrame & OutRenderFrame)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802982"></a>

## IDisplayClusterRenderDevice::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 67 · prototype

```
void IDisplayClusterRenderDevice::InitializeNewFrame()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802983"></a>

## IDisplayClusterRenderDevice::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 75 · prototype

```
void IDisplayClusterRenderDevice::FinalizeNewFrame()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802984"></a>

## IDisplayClusterRenderDevice::GetPresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDevice.h, строка 82 · prototype

```
IDisplayClusterPresentation * IDisplayClusterRenderDevice::GetPresentation() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802985"></a>

## IDisplayClusterRenderDeviceFactory::~IDisplayClusterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDeviceFactory.h, строка 16 · prototype

```
IDisplayClusterRenderDeviceFactory::~IDisplayClusterRenderDeviceFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802986"></a>

## IDisplayClusterRenderDeviceFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Device/IDisplayClusterRenderDeviceFactory.h, строка 26 · prototype

```
TSharedPtr<IDisplayClusterRenderDevice,ESPMode::ThreadSafe> IDisplayClusterRenderDeviceFactory::Create(const FString & InDeviceType)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-802987"></a>

## UDisplayClusterDisplayDeviceBaseComponent::UDisplayClusterDisplayDeviceBaseComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 32 · prototype

```
UDisplayClusterDisplayDeviceBaseComponent::UDisplayClusterDisplayDeviceBaseComponent()
```

[Разбор связанной реализации](symbols-0801.md#sym-800276)

<a id="sym-802988"></a>

## UDisplayClusterDisplayDeviceBaseComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 35 · prototype

```
void UDisplayClusterDisplayDeviceBaseComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0801.md#sym-800281)

<a id="sym-802989"></a>

## UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceMaterial

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 44 · prototype

```
TObjectPtr<UMaterial> UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800277)

Комментарий исходника

```
Receive material by type

@param InMeshType     - mesh type
@param InMaterialType - the type of material being requested
```

<a id="sym-802990"></a>

## UDisplayClusterDisplayDeviceBaseComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 54 · prototype

```
void UDisplayClusterDisplayDeviceBaseComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800278)

Комментарий исходника

```
Perform any operations on the  material instance, such as setting parameter values.

@param InViewportPreview  - current viewport
@param InMeshType         - mesh type
@param InMaterialType     - type of material being requested
@param InMeshComponent - mesh component to be updated
@param InMeshMaterialInstance - material instance that used on this mesh
```

<a id="sym-802991"></a>

## UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 60 · prototype

```
TSharedPtr<IDisplayClusterDisplayDeviceProxy,ESPMode::ThreadSafe> UDisplayClusterDisplayDeviceBaseComponent::GetDisplayDeviceProxy(IDisplayClusterViewportConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800275)

Комментарий исходника

```
Update and Get proxy object for rendering thread.

@param InConfiguration - current viewport configuration
```

<a id="sym-802992"></a>

## UDisplayClusterDisplayDeviceBaseComponent::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 71 · prototype

```
void UDisplayClusterDisplayDeviceBaseComponent::SetupSceneView(const IDisplayClusterViewportPreview & InViewportPreview,uint32 ContextNum,FSceneViewFamily & InOutViewFamily,FSceneView & InOutView) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800279)

Комментарий исходника

```
Setup view for this Display Device

@param InViewport      - the current viewport
@param ContextNum      - context index (eye)
@param InOutViewFamily - [In,Out] ViewFamily.
@param InOutView       - [In,Out] View.

@return - none.
```

<a id="sym-802993"></a>

## UDisplayClusterDisplayDeviceBaseComponent::UpdateDisplayDeviceProxyImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 79 · prototype

```
void UDisplayClusterDisplayDeviceBaseComponent::UpdateDisplayDeviceProxyImpl(IDisplayClusterViewportConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800280)

Комментарий исходника

```
Updating the proxy object for the current configuration.
If the current configuration does not allow for a display device, this function will remove the DisplayDeviceProxy variable.

@param InConfiguration - current viewport configuration
```

<a id="sym-802994"></a>

## UDisplayClusterDisplayDeviceBaseComponent::ShouldUseDisplayDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceBaseComponent.h, строка 82 · prototype

```
bool UDisplayClusterDisplayDeviceBaseComponent::ShouldUseDisplayDevice(IDisplayClusterViewportConfiguration & InConfiguration) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800274)

Комментарий исходника

```
Returns true if the display device should be used for rendering in nDisplay
```

<a id="sym-802995"></a>

## UDisplayClusterDisplayDeviceComponent::UDisplayClusterDisplayDeviceComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.h, строка 25 · prototype

```
UDisplayClusterDisplayDeviceComponent::UDisplayClusterDisplayDeviceComponent()
```

[Разбор связанной реализации](symbols-0801.md#sym-800282)

<a id="sym-802996"></a>

## UDisplayClusterDisplayDeviceComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.h, строка 28 · prototype

```
void UDisplayClusterDisplayDeviceComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800283)

Комментарий исходника

```
~BEGIN UDisplayClusterDisplayDeviceBaseComponent
```

<a id="sym-802997"></a>

## UDisplayClusterDisplayDeviceComponent::UpdateDisplayDeviceProxyImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/Components/DisplayClusterDisplayDeviceComponent.h, строка 29 · prototype

```
void UDisplayClusterDisplayDeviceComponent::UpdateDisplayDeviceProxyImpl(IDisplayClusterViewportConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0801.md#sym-800284)

<a id="sym-802998"></a>

## IDisplayClusterDisplayDeviceProxy::~IDisplayClusterDisplayDeviceProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 28 · prototype

```
IDisplayClusterDisplayDeviceProxy::~IDisplayClusterDisplayDeviceProxy()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-802999"></a>

## IDisplayClusterDisplayDeviceProxy::HasFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 33 · function

```
bool IDisplayClusterDisplayDeviceProxy::HasFinalPass_RenderThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-803000"></a>

## IDisplayClusterDisplayDeviceProxy::AddFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 45 · function

```
bool IDisplayClusterDisplayDeviceProxy::AddFinalPass_RenderThread(const FDisplayClusterShadersTextureUtilsSettings & InTextureUtilsSettings,const TSharedRef<IDisplayClusterShadersTextureUtils,ESPMode::ThreadSafe> & InTextureUtils) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

