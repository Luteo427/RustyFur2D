# Записи 881001–882000

[По модулям](README.md) · [Предыдущий том](symbols-0881.md) · [Следующий том](symbols-0883.md)

<a id="sym-881001"></a>

## UDMMaterialStageThroughput::ResolveInputChannel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 158 · prototype

```
int32 UDMMaterialStageThroughput::ResolveInputChannel(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,int32 InChannelIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877434)

Комментарий исходника

```
Finds the input for the individual channel. @see ResolveInput
```

<a id="sym-881002"></a>

## UDMMaterialStageThroughput::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 162 · prototype

```
void UDMMaterialStageThroughput::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877435)

Комментарий исходника

```
Generates a material based on the output of just this node.
```

<a id="sym-881003"></a>

## UDMMaterialStageThroughput::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 165 · prototype

```
void UDMMaterialStageThroughput::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877429)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881004"></a>

## UDMMaterialStageThroughputLayerBlend::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 25 · prototype

```
UDMMaterialStage * UDMMaterialStageThroughputLayerBlend::CreateStage(UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877440)

<a id="sym-881005"></a>

## UDMMaterialStageThroughputLayerBlend::UDMMaterialStageThroughputLayerBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 27 · prototype

```
UDMMaterialStageThroughputLayerBlend::UDMMaterialStageThroughputLayerBlend()
```

[Разбор связанной реализации](symbols-0878.md#sym-877441)

<a id="sym-881006"></a>

## UDMMaterialStageThroughputLayerBlend::GetInputMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 31 · prototype

```
UDMMaterialStageInput * UDMMaterialStageThroughputLayerBlend::GetInputMask() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877471)

Комментарий исходника

```
Returns the input connected to the Mask input.
```

<a id="sym-881007"></a>

## UDMMaterialStageThroughputLayerBlend::GetMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 35 · prototype

```
EAvaColorChannel UDMMaterialStageThroughputLayerBlend::GetMaskChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877472)

Комментарий исходника

```
Filters the output of the mask input node with the given channel.
```

<a id="sym-881008"></a>

## UDMMaterialStageThroughputLayerBlend::SetMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 39 · prototype

```
void UDMMaterialStageThroughputLayerBlend::SetMaskChannelOverride(EAvaColorChannel InMaskChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877473)

Комментарий исходника

```
Filters the output of the mask input node with the given channel.
```

<a id="sym-881009"></a>

## UDMMaterialStageThroughputLayerBlend::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 42 · prototype

```
FSlateIcon UDMMaterialStageThroughputLayerBlend::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877474)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881010"></a>

## UDMMaterialStageThroughputLayerBlend::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 43 · prototype

```
void UDMMaterialStageThroughputLayerBlend::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877446)

<a id="sym-881011"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 44 · prototype

```
void UDMMaterialStageThroughputLayerBlend::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877448)

<a id="sym-881012"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 45 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877454)

<a id="sym-881013"></a>

## UDMMaterialStageThroughputLayerBlend::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 46 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::IsPropertyVisible(FName InProperty) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877455)

<a id="sym-881014"></a>

## UDMMaterialStageThroughputLayerBlend::GetStageDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 50 · prototype

```
FText UDMMaterialStageThroughputLayerBlend::GetStageDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877458)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881015"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 51 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877459)

<a id="sym-881016"></a>

## UDMMaterialStageThroughputLayerBlend::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 56 · prototype

```
void UDMMaterialStageThroughputLayerBlend::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0878.md#sym-877460)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-881017"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 58 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877461)

<a id="sym-881018"></a>

## UDMMaterialStageThroughputLayerBlend::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 62 · prototype

```
void UDMMaterialStageThroughputLayerBlend::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877443)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881019"></a>

## UDMMaterialStageThroughputLayerBlend::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 63 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::CanChangeInput(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877444)

<a id="sym-881020"></a>

## UDMMaterialStageThroughputLayerBlend::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 64 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::IsInputVisible(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877445)

<a id="sym-881021"></a>

## UDMMaterialStageThroughputLayerBlend::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 65 · prototype

```
int32 UDMMaterialStageThroughputLayerBlend::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877447)

<a id="sym-881022"></a>

## UDMMaterialStageThroughputLayerBlend::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 67 · prototype

```
void UDMMaterialStageThroughputLayerBlend::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InInputIdx,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877462)

<a id="sym-881023"></a>

## UDMMaterialStageThroughputLayerBlend::OnPostInputAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 69 · prototype

```
void UDMMaterialStageThroughputLayerBlend::OnPostInputAdded(int32 InInputIdx)
```

[Разбор связанной реализации](symbols-0878.md#sym-877463)

<a id="sym-881024"></a>

## UDMMaterialStageThroughputLayerBlend::GetMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 73 · prototype

```
void UDMMaterialStageThroughputLayerBlend::GetMaskOutput(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877464)

Комментарий исходника

```
Resolves the Mask input.
```

<a id="sym-881025"></a>

## UDMMaterialStageThroughputLayerBlend::UsePremultiplyAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 77 · function

```
bool UDMMaterialStageThroughputLayerBlend::UsePremultiplyAlpha() const
```

AST · строки 77–77

```
77 Возвращает bPremultiplyAlpha
```

<a id="sym-881026"></a>

## UDMMaterialStageThroughputLayerBlend::SetPremultiplyAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 81 · prototype

```
void UDMMaterialStageThroughputLayerBlend::SetPremultiplyAlpha(bool bInValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877465)

Комментарий исходника

```
When true, the base stage's output will be multiplied by this stage (darkening it where it is translucent).
```

<a id="sym-881027"></a>

## UDMMaterialStageThroughputLayerBlend::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 84 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877449)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881028"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 85 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PostEditImport()
```

[Разбор связанной реализации](symbols-0878.md#sym-877450)

<a id="sym-881029"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 86 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877451)

<a id="sym-881030"></a>

## UDMMaterialStageThroughputLayerBlend::ResolveMaskInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 106 · prototype

```
int32 UDMMaterialStageThroughputLayerBlend::ResolveMaskInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877466)

<a id="sym-881031"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMaskStatus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 110 · prototype

```
void UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMaskStatus()
```

[Разбор связанной реализации](symbols-0878.md#sym-877468)

Комментарий исходника

```
Updates the value of bIsAlphaOnlyBlend based on current conditions.
```

<a id="sym-881032"></a>

## UDMMaterialStageThroughputLayerBlend::OnStageUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 113 · prototype

```
void UDMMaterialStageThroughputLayerBlend::OnStageUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877469)

Комментарий исходника

```
Called when the owning stage is updated.
```

<a id="sym-881033"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMasks

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 116 · prototype

```
void UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMasks(EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877470)

Комментарий исходника

```
Update this and all parent layer mask stages that are only-only (no based).
```

<a id="sym-881034"></a>

## UDMMaterialStageThroughputLayerBlend::InitBlendStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 118 · prototype

```
void UDMMaterialStageThroughputLayerBlend::InitBlendStage()
```

[Разбор связанной реализации](symbols-0878.md#sym-877452)

<a id="sym-881035"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateMainExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 120 · prototype

```
void UDMMaterialStageThroughputLayerBlend::GenerateMainExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877453)

<a id="sym-881036"></a>

## UDMMaterialStageThroughputLayerBlend::GeneratePreviewExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 121 · prototype

```
void UDMMaterialStageThroughputLayerBlend::GeneratePreviewExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877456)

<a id="sym-881037"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateLinkedInputStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 124 · prototype

```
void UDMMaterialStageThroughputLayerBlend::UpdateLinkedInputStage(EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877457)

Комментарий исходника

```
If this shades any inputs with the base stage, update the base stage.
```

<a id="sym-881038"></a>

## UDMMaterialStageThroughputLayerBlend::CanUseMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 127 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::CanUseMaskChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877475)

Комментарий исходника

```
Returns true if there are any outputs on the mask input that have more than 1 channel.
```

<a id="sym-881039"></a>

## UDMMaterialStageThroughputLayerBlend::GetDefaultMaskChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 130 · prototype

```
int32 UDMMaterialStageThroughputLayerBlend::GetDefaultMaskChannelOverrideOutputIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877476)

Комментарий исходника

```
Returns the first output on the mask input that has more than 1 channel.
```

<a id="sym-881040"></a>

## UDMMaterialStageThroughputLayerBlend::IsValidMaskChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 133 · prototype

```
bool UDMMaterialStageThroughputLayerBlend::IsValidMaskChannelOverrideOutputIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877477)

Комментарий исходника

```
Returns true if the given mask output supports more than 1 channel.
```

<a id="sym-881041"></a>

## UDMMaterialStageThroughputLayerBlend::PullMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 136 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PullMaskChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877478)

Комментарий исходника

```
Reads the current output setting from the input map.
```

<a id="sym-881042"></a>

## UDMMaterialStageThroughputLayerBlend::PushMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 139 · prototype

```
void UDMMaterialStageThroughputLayerBlend::PushMaskChannelOverride()
```

[Разбор связанной реализации](symbols-0878.md#sym-877479)

Комментарий исходника

```
Takes the override setting and applies it to the input map.
```

<a id="sym-881043"></a>

## UDMMaterialStageThroughputLayerBlend::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 142 · prototype

```
void UDMMaterialStageThroughputLayerBlend::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877467)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881044"></a>

## UDMMaterialStageThroughputLayerBlend::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughputLayerBlend.h, строка 146 · prototype

```
void UDMMaterialStageThroughputLayerBlend::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877442)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881045"></a>

## UDMMaterialSubStage::CreateMaterialSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 20 · prototype

```
UDMMaterialSubStage * UDMMaterialSubStage::CreateMaterialSubStage(UDMMaterialStage * InParentStage)
```

[Разбор связанной реализации](symbols-0878.md#sym-877480)

<a id="sym-881046"></a>

## UDMMaterialSubStage::GetParentStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 24 · prototype

```
UDMMaterialStage * UDMMaterialSubStage::GetParentStage() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877481)

Комментарий исходника

```
Returns the parent stage of this stage, which is probably not its direct parent.
```

<a id="sym-881047"></a>

## UDMMaterialSubStage::GetParentMostStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 28 · prototype

```
UDMMaterialStage * UDMMaterialSubStage::GetParentMostStage() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877482)

Комментарий исходника

```
Recursively calls GetParentStage() to find the outer stage.
```

<a id="sym-881048"></a>

## UDMMaterialSubStage::SetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 32 · prototype

```
void UDMMaterialSubStage::SetParentComponent(UDMMaterialComponent * InParentComponent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877485)

Комментарий исходника

```
Sets which object directly owns this component in the hierarchy.
```

<a id="sym-881049"></a>

## UDMMaterialSubStage::IsCompatibleWithPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 35 · prototype

```
bool UDMMaterialSubStage::IsCompatibleWithPreviousStage(const UDMMaterialStage * PreviousStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877486)

Комментарий исходника

```
~ Begin UDMMaterialStage
```

<a id="sym-881050"></a>

## UDMMaterialSubStage::IsCompatibleWithNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 36 · prototype

```
bool UDMMaterialSubStage::IsCompatibleWithNextStage(const UDMMaterialStage * NextStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877487)

<a id="sym-881051"></a>

## UDMMaterialSubStage::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 40 · prototype

```
void UDMMaterialSubStage::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877488)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881052"></a>

## UDMMaterialSubStage::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 41 · prototype

```
FString UDMMaterialSubStage::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877489)

<a id="sym-881053"></a>

## UDMMaterialSubStage::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 42 · prototype

```
UDMMaterialComponent * UDMMaterialSubStage::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877483)

<a id="sym-881054"></a>

## UDMMaterialSubStage::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 43 · prototype

```
void UDMMaterialSubStage::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877484)

<a id="sym-881055"></a>

## UDMMaterialSubStage::UDMMaterialSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSubStage.h, строка 53 · function

```
UDMMaterialSubStage::UDMMaterialSubStage()
```

AST · строки 53–57

```
54 Инициализирует — : ParentStage(nullptr) , ParentComponent(nullptr)
56 Пустое тело функции.
```

<a id="sym-881056"></a>

## UDMMaterialStageBlendAdd::UDMMaterialStageBlendAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBAdd.h, строка 15 · prototype

```
UDMMaterialStageBlendAdd::UDMMaterialStageBlendAdd()
```

[Разбор связанной реализации](symbols-0878.md#sym-877579)

<a id="sym-881057"></a>

## UDMMaterialStageBlendAdd::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBAdd.h, строка 18 · prototype

```
void UDMMaterialStageBlendAdd::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877580)

Комментарий исходника

```
~ Begin UDMMaterialStageBlend
```

<a id="sym-881058"></a>

## UDMMaterialStageBlendColor::UDMMaterialStageBlendColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBColor.h, строка 14 · prototype

```
UDMMaterialStageBlendColor::UDMMaterialStageBlendColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877581)

<a id="sym-881059"></a>

## UDMMaterialStageBlendColorBurn::UDMMaterialStageBlendColorBurn

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBColorBurn.h, строка 14 · prototype

```
UDMMaterialStageBlendColorBurn::UDMMaterialStageBlendColorBurn()
```

[Разбор связанной реализации](symbols-0878.md#sym-877582)

<a id="sym-881060"></a>

## UDMMaterialStageBlendColorDodge::UDMMaterialStageBlendColorDodge

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBColorDodge.h, строка 14 · prototype

```
UDMMaterialStageBlendColorDodge::UDMMaterialStageBlendColorDodge()
```

[Разбор связанной реализации](symbols-0878.md#sym-877583)

<a id="sym-881061"></a>

## UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBContrastBase.h, строка 17 · prototype

```
UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase(const FText & InName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0878.md#sym-877585)

<a id="sym-881062"></a>

## UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBContrastBase.h, строка 20 · prototype

```
UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase()
```

[Разбор связанной реализации](symbols-0878.md#sym-877584)

<a id="sym-881063"></a>

## UDMMaterialStageBlendDarken::UDMMaterialStageBlendDarken

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBDarken.h, строка 14 · prototype

```
UDMMaterialStageBlendDarken::UDMMaterialStageBlendDarken()
```

[Разбор связанной реализации](symbols-0878.md#sym-877586)

<a id="sym-881064"></a>

## UDMMaterialStageBlendDarkenColor::UDMMaterialStageBlendDarkenColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBDarkenColor.h, строка 14 · prototype

```
UDMMaterialStageBlendDarkenColor::UDMMaterialStageBlendDarkenColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877587)

<a id="sym-881065"></a>

## UDMMaterialStageBlendDifference::UDMMaterialStageBlendDifference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBDifference.h, строка 14 · prototype

```
UDMMaterialStageBlendDifference::UDMMaterialStageBlendDifference()
```

[Разбор связанной реализации](symbols-0878.md#sym-877588)

<a id="sym-881066"></a>

## UDMMaterialStageBlendDivide::UDMMaterialStageBlendDivide

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBDivide.h, строка 14 · prototype

```
UDMMaterialStageBlendDivide::UDMMaterialStageBlendDivide()
```

[Разбор связанной реализации](symbols-0878.md#sym-877589)

<a id="sym-881067"></a>

## UDMMaterialStageBlendDivide::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBDivide.h, строка 17 · prototype

```
void UDMMaterialStageBlendDivide::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877590)

Комментарий исходника

```
~ Begin UDMMaterialStageBlend
```

<a id="sym-881068"></a>

## UDMMaterialStageBlendExclusion::UDMMaterialStageBlendExclusion

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBExclusion.h, строка 14 · prototype

```
UDMMaterialStageBlendExclusion::UDMMaterialStageBlendExclusion()
```

[Разбор связанной реализации](symbols-0878.md#sym-877591)

<a id="sym-881069"></a>

## UDMMaterialStageBlendHardLight::UDMMaterialStageBlendHardLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBHardLight.h, строка 14 · prototype

```
UDMMaterialStageBlendHardLight::UDMMaterialStageBlendHardLight()
```

[Разбор связанной реализации](symbols-0878.md#sym-877592)

<a id="sym-881070"></a>

## UDMMaterialStageBlendHardMix::UDMMaterialStageBlendHardMix

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBHardMix.h, строка 14 · prototype

```
UDMMaterialStageBlendHardMix::UDMMaterialStageBlendHardMix()
```

[Разбор связанной реализации](symbols-0878.md#sym-877593)

<a id="sym-881071"></a>

## UDMMaterialStageBlendHue::UDMMaterialStageBlendHue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBHue.h, строка 14 · prototype

```
UDMMaterialStageBlendHue::UDMMaterialStageBlendHue()
```

[Разбор связанной реализации](symbols-0878.md#sym-877594)

<a id="sym-881072"></a>

## UDMMaterialStageBlendLighten::UDMMaterialStageBlendLighten

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLighten.h, строка 14 · prototype

```
UDMMaterialStageBlendLighten::UDMMaterialStageBlendLighten()
```

[Разбор связанной реализации](symbols-0878.md#sym-877595)

<a id="sym-881073"></a>

## UDMMaterialStageBlendLightenColor::UDMMaterialStageBlendLightenColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLightenColor.h, строка 14 · prototype

```
UDMMaterialStageBlendLightenColor::UDMMaterialStageBlendLightenColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877596)

<a id="sym-881074"></a>

## UDMMaterialStageBlendLinearBurn::UDMMaterialStageBlendLinearBurn

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLinearBurn.h, строка 14 · prototype

```
UDMMaterialStageBlendLinearBurn::UDMMaterialStageBlendLinearBurn()
```

[Разбор связанной реализации](symbols-0878.md#sym-877597)

<a id="sym-881075"></a>

## UDMMaterialStageBlendLinearDodge::UDMMaterialStageBlendLinearDodge

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLinearDodge.h, строка 14 · prototype

```
UDMMaterialStageBlendLinearDodge::UDMMaterialStageBlendLinearDodge()
```

[Разбор связанной реализации](symbols-0878.md#sym-877598)

<a id="sym-881076"></a>

## UDMMaterialStageBlendLinearLight::UDMMaterialStageBlendLinearLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLinearLight.h, строка 14 · prototype

```
UDMMaterialStageBlendLinearLight::UDMMaterialStageBlendLinearLight()
```

[Разбор связанной реализации](symbols-0878.md#sym-877599)

<a id="sym-881077"></a>

## UDMMaterialStageBlendLuminosity::UDMMaterialStageBlendLuminosity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBLuminosity.h, строка 14 · prototype

```
UDMMaterialStageBlendLuminosity::UDMMaterialStageBlendLuminosity()
```

[Разбор связанной реализации](symbols-0878.md#sym-877600)

<a id="sym-881078"></a>

## UDMMaterialStageBlendMultiply::UDMMaterialStageBlendMultiply

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBMultiply.h, строка 14 · prototype

```
UDMMaterialStageBlendMultiply::UDMMaterialStageBlendMultiply()
```

[Разбор связанной реализации](symbols-0878.md#sym-877601)

<a id="sym-881079"></a>

## UDMMaterialStageBlendMultiply::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBMultiply.h, строка 17 · prototype

```
void UDMMaterialStageBlendMultiply::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877602)

Комментарий исходника

```
~ Begin UDMMaterialStageBlend
```

<a id="sym-881080"></a>

## UDMMaterialStageBlendNormal::UDMMaterialStageBlendNormal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBNormal.h, строка 14 · prototype

```
UDMMaterialStageBlendNormal::UDMMaterialStageBlendNormal()
```

[Разбор связанной реализации](symbols-0878.md#sym-877603)

<a id="sym-881081"></a>

## UDMMaterialStageBlendOverlay::UDMMaterialStageBlendOverlay

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBOverlay.h, строка 14 · prototype

```
UDMMaterialStageBlendOverlay::UDMMaterialStageBlendOverlay()
```

[Разбор связанной реализации](symbols-0878.md#sym-877604)

<a id="sym-881082"></a>

## UDMMaterialStageBlendPinLight::UDMMaterialStageBlendPinLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBPinLight.h, строка 14 · prototype

```
UDMMaterialStageBlendPinLight::UDMMaterialStageBlendPinLight()
```

[Разбор связанной реализации](symbols-0878.md#sym-877605)

<a id="sym-881083"></a>

## UDMMaterialStageBlendSaturation::UDMMaterialStageBlendSaturation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBSaturation.h, строка 14 · prototype

```
UDMMaterialStageBlendSaturation::UDMMaterialStageBlendSaturation()
```

[Разбор связанной реализации](symbols-0878.md#sym-877606)

<a id="sym-881084"></a>

## UDMMaterialStageBlendScreen::UDMMaterialStageBlendScreen

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBScreen.h, строка 14 · prototype

```
UDMMaterialStageBlendScreen::UDMMaterialStageBlendScreen()
```

[Разбор связанной реализации](symbols-0878.md#sym-877607)

<a id="sym-881085"></a>

## UDMMaterialStageBlendSoftLight::UDMMaterialStageBlendSoftLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBSoftLight.h, строка 14 · prototype

```
UDMMaterialStageBlendSoftLight::UDMMaterialStageBlendSoftLight()
```

[Разбор связанной реализации](symbols-0878.md#sym-877608)

<a id="sym-881086"></a>

## UDMMaterialStageBlendSubtract::UDMMaterialStageBlendSubtract

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBSubtract.h, строка 14 · prototype

```
UDMMaterialStageBlendSubtract::UDMMaterialStageBlendSubtract()
```

[Разбор связанной реализации](symbols-0878.md#sym-877609)

<a id="sym-881087"></a>

## UDMMaterialStageBlendSubtract::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBSubtract.h, строка 17 · prototype

```
void UDMMaterialStageBlendSubtract::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877610)

Комментарий исходника

```
~ Begin UDMMaterialStageBlend
```

<a id="sym-881088"></a>

## UDMMaterialStageBlendVividLight::UDMMaterialStageBlendVividLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageBlends/DMMSBVividLight.h, строка 14 · prototype

```
UDMMaterialStageBlendVividLight::UDMMaterialStageBlendVividLight()
```

[Разбор связанной реализации](symbols-0878.md#sym-877611)

<a id="sym-881089"></a>

## UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 17 · prototype

```
UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877677)

<a id="sym-881090"></a>

## UDMMaterialStageExpressionMathBase::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 20 · prototype

```
bool UDMMaterialStageExpressionMathBase::CanInputAcceptType(int32 InInputIndex,EDMValueType InValueType) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877678)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881091"></a>

## UDMMaterialStageExpressionMathBase::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 21 · prototype

```
void UDMMaterialStageExpressionMathBase::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877680)

<a id="sym-881092"></a>

## UDMMaterialStageExpressionMathBase::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 25 · prototype

```
bool UDMMaterialStageExpressionMathBase::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877681)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881093"></a>

## UDMMaterialStageExpressionMathBase::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 30 · prototype

```
void UDMMaterialStageExpressionMathBase::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877679)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881094"></a>

## UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 46 · prototype

```
UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase()
```

[Разбор связанной реализации](symbols-0878.md#sym-877676)

<a id="sym-881095"></a>

## UDMMaterialStageExpressionMathBase::SetupInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 49 · prototype

```
void UDMMaterialStageExpressionMathBase::SetupInputs(int32 InCount)
```

[Разбор связанной реализации](symbols-0878.md#sym-877682)

Комментарий исходника

```
Add automatic inputs (A-O (15)))
```

<a id="sym-881096"></a>

## UDMMaterialStageExpressionMathBase::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSEMathBase.h, строка 52 · prototype

```
void UDMMaterialStageExpressionMathBase::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877683)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881097"></a>

## UDMMaterialStageExpressionTextureCoordinate::UDMMaterialStageExpressionTextureCoordinate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureCoordinate.h, строка 14 · prototype

```
UDMMaterialStageExpressionTextureCoordinate::UDMMaterialStageExpressionTextureCoordinate()
```

[Разбор связанной реализации](symbols-0878.md#sym-877776)

<a id="sym-881098"></a>

## UDMMaterialStageExpressionTextureCoordinate::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureCoordinate.h, строка 17 · prototype

```
void UDMMaterialStageExpressionTextureCoordinate::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877777)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881099"></a>

## UDMMaterialStageExpressionTextureSample::UDMMaterialStageExpressionTextureSample

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 17 · prototype

```
UDMMaterialStageExpressionTextureSample::UDMMaterialStageExpressionTextureSample()
```

[Разбор связанной реализации](symbols-0878.md#sym-877778)

<a id="sym-881100"></a>

## UDMMaterialStageExpressionTextureSample::GetUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 20 · prototype

```
bool UDMMaterialStageExpressionTextureSample::GetUseBaseTexture() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877781)

<a id="sym-881101"></a>

## UDMMaterialStageExpressionTextureSample::SetUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 23 · prototype

```
void UDMMaterialStageExpressionTextureSample::SetUseBaseTexture(bool bInUseBaseTexture)
```

[Разбор связанной реализации](symbols-0878.md#sym-877782)

<a id="sym-881102"></a>

## UDMMaterialStageExpressionTextureSample::CanUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 26 · prototype

```
bool UDMMaterialStageExpressionTextureSample::CanUseBaseTexture() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877783)

<a id="sym-881103"></a>

## UDMMaterialStageExpressionTextureSample::GetBaseTextureSample

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 28 · prototype

```
const UDMMaterialStageExpressionTextureSample * UDMMaterialStageExpressionTextureSample::GetBaseTextureSample() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877784)

<a id="sym-881104"></a>

## UDMMaterialStageExpressionTextureSample::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 31 · prototype

```
void UDMMaterialStageExpressionTextureSample::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877786)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881105"></a>

## UDMMaterialStageExpressionTextureSample::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 32 · prototype

```
bool UDMMaterialStageExpressionTextureSample::IsPropertyVisible(FName InProperty) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877780)

<a id="sym-881106"></a>

## UDMMaterialStageExpressionTextureSample::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 36 · prototype

```
void UDMMaterialStageExpressionTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877779)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881107"></a>

## UDMMaterialStageExpressionTextureSample::OnUseBaseTextureChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSample.h, строка 48 · prototype

```
void UDMMaterialStageExpressionTextureSample::OnUseBaseTextureChanged()
```

[Разбор связанной реализации](symbols-0878.md#sym-877785)

<a id="sym-881108"></a>

## UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 14 · prototype

```
UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase()
```

[Разбор связанной реализации](symbols-0878.md#sym-877787)

<a id="sym-881109"></a>

## UDMMaterialStageExpressionTextureSampleBase::IsClampTextureEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 17 · function

```
bool UDMMaterialStageExpressionTextureSampleBase::IsClampTextureEnabled() const
```

AST · строки 17–17

```
17 Возвращает bClampTexture
```

<a id="sym-881110"></a>

## UDMMaterialStageExpressionTextureSampleBase::SetClampTextureEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 20 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::SetClampTextureEnabled(bool bInValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877799)

<a id="sym-881111"></a>

## UDMMaterialStageExpressionTextureSampleBase::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 23 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877789)

Комментарий исходника

```
~ Begin UDMMaterialStageExpression
```

<a id="sym-881112"></a>

## UDMMaterialStageExpressionTextureSampleBase::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 27 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877790)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881113"></a>

## UDMMaterialStageExpressionTextureSampleBase::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 28 · prototype

```
bool UDMMaterialStageExpressionTextureSampleBase::IsPropertyVisible(FName Property) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877791)

<a id="sym-881114"></a>

## UDMMaterialStageExpressionTextureSampleBase::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 29 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877792)

<a id="sym-881115"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 30 · prototype

```
int32 UDMMaterialStageExpressionTextureSampleBase::GetInnateMaskOutput(int32 InOutputIndex,int32 InOutputChannels) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877793)

<a id="sym-881116"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetOutputChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 31 · prototype

```
int32 UDMMaterialStageExpressionTextureSampleBase::GetOutputChannelOverride(int32 InOutputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877794)

<a id="sym-881117"></a>

## UDMMaterialStageExpressionTextureSampleBase::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 35 · prototype

```
bool UDMMaterialStageExpressionTextureSampleBase::CanChangeInputType(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877795)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881118"></a>

## UDMMaterialStageExpressionTextureSampleBase::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 36 · function

```
bool UDMMaterialStageExpressionTextureSampleBase::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-881119"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 37 · function

```
int32 UDMMaterialStageExpressionTextureSampleBase::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 37–37

```
37 Возвращает 1
```

<a id="sym-881120"></a>

## UDMMaterialStageExpressionTextureSampleBase::OnInputUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 38 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::OnInputUpdated(int32 InInputIndex,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877796)

<a id="sym-881121"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 42 · prototype

```
FText UDMMaterialStageExpressionTextureSampleBase::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877797)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881122"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 43 · prototype

```
FSlateIcon UDMMaterialStageExpressionTextureSampleBase::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877798)

<a id="sym-881123"></a>

## UDMMaterialStageExpressionTextureSampleBase::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 47 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877800)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881124"></a>

## UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 55 · prototype

```
UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877788)

<a id="sym-881125"></a>

## UDMMaterialStageExpressionTextureSampleBase::UpdateMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleBase.h, строка 57 · prototype

```
void UDMMaterialStageExpressionTextureSampleBase::UpdateMask()
```

[Разбор связанной реализации](symbols-0878.md#sym-877801)

<a id="sym-881126"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::UDMMaterialStageExpressionTextureSampleEdgeColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 30 · prototype

```
UDMMaterialStageExpressionTextureSampleEdgeColor::UDMMaterialStageExpressionTextureSampleEdgeColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877802)

<a id="sym-881127"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 33 · prototype

```
bool UDMMaterialStageExpressionTextureSampleEdgeColor::CanChangeInputType(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877803)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-881128"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 34 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877804)

<a id="sym-881129"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 38 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877805)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881130"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 42 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877806)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881131"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 46 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0878.md#sym-877807)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881132"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 47 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877808)

<a id="sym-881133"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 51 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0878.md#sym-877809)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-881134"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::OnEdgeLocationChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.h, строка 60 · prototype

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::OnEdgeLocationChanged()
```

[Разбор связанной реализации](symbols-0878.md#sym-877810)

<a id="sym-881135"></a>

## UDMMaterialStageGradientLinear::UDMMaterialStageGradientLinear

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 25 · prototype

```
UDMMaterialStageGradientLinear::UDMMaterialStageGradientLinear()
```

[Разбор связанной реализации](symbols-0878.md#sym-877867)

<a id="sym-881136"></a>

## UDMMaterialStageGradientLinear::GetTilingType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 28 · function

```
ELinearGradientTileType UDMMaterialStageGradientLinear::GetTilingType() const
```

AST · строки 28–28

```
28 Возвращает Tiling
```

<a id="sym-881137"></a>

## UDMMaterialStageGradientLinear::SetTilingType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 31 · prototype

```
void UDMMaterialStageGradientLinear::SetTilingType(ELinearGradientTileType InType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877868)

<a id="sym-881138"></a>

## UDMMaterialStageGradientLinear::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 34 · prototype

```
void UDMMaterialStageGradientLinear::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877869)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881139"></a>

## UDMMaterialStageGradientLinear::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 35 · prototype

```
void UDMMaterialStageGradientLinear::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877870)

<a id="sym-881140"></a>

## UDMMaterialStageGradientLinear::GetMaterialFunctionForTilingType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 47 · prototype

```
UMaterialFunctionInterface * UDMMaterialStageGradientLinear::GetMaterialFunctionForTilingType(ELinearGradientTileType) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877871)

<a id="sym-881141"></a>

## UDMMaterialStageGradientLinear::OnTilingChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGLinear.h, строка 49 · prototype

```
void UDMMaterialStageGradientLinear::OnTilingChanged()
```

[Разбор связанной реализации](symbols-0878.md#sym-877872)

<a id="sym-881142"></a>

## UDMMaterialStageGradientRadial::UDMMaterialStageGradientRadial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageGradients/DMMSGRadial.h, строка 16 · prototype

```
UDMMaterialStageGradientRadial::UDMMaterialStageGradientRadial()
```

[Разбор связанной реализации](symbols-0878.md#sym-877873)

<a id="sym-881143"></a>

## UDMMaterialStageInputExpression::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 20 · prototype

```
UDMMaterialStage * UDMMaterialStageInputExpression::CreateStage(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877874)

<a id="sym-881144"></a>

## UDMMaterialStageInputExpression::GetAvailableInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 22 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageInputExpression::GetAvailableInputExpressions()
```

[Разбор связанной реализации](symbols-0878.md#sym-877877)

<a id="sym-881145"></a>

## UDMMaterialStageInputExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 25 · prototype

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877878)

<a id="sym-881146"></a>

## UDMMaterialStageInputExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 29 · function

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage)
```

AST · строки 29–32

```
31 Возвращает ChangeStageSource_Expression(InStage, InExpressionClass::StaticClass())
```

<a id="sym-881147"></a>

## UDMMaterialStageInputExpression::ChangeStageInput_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 42 · prototype

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageInput_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877880)

Комментарий исходника

```
Change the input type of an input on a stage to an expression.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InOutputIdx The output index of the new input.
@param InOutputChannel The channel of the output to connect.
```

<a id="sym-881148"></a>

## UDMMaterialStageInputExpression::ChangeStageInput_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 47 · function

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageInput_Expression(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

AST · строки 47–52

```
50 Возвращает ChangeStageSource_Expression(InStage, InExpressionClass::StaticClass(), InInputIdx, InInputChannel, InOutputIdx, InOutputChannel)
```

<a id="sym-881149"></a>

## UDMMaterialStageInputExpression::GetMaterialStageExpressionClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 55 · prototype

```
TSubclassOf<UDMMaterialStageExpression> UDMMaterialStageInputExpression::GetMaterialStageExpressionClass() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877882)

<a id="sym-881150"></a>

## UDMMaterialStageInputExpression::SetMaterialStageExpressionClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 58 · prototype

```
void UDMMaterialStageInputExpression::SetMaterialStageExpressionClass(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877875)

<a id="sym-881151"></a>

## UDMMaterialStageInputExpression::GetMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 61 · prototype

```
UDMMaterialStageExpression * UDMMaterialStageInputExpression::GetMaterialStageExpression() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877876)

<a id="sym-881152"></a>

## UDMMaterialStageInputExpression::GenerateExpressionList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIExpression.h, строка 66 · prototype

```
void UDMMaterialStageInputExpression::GenerateExpressionList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877883)

<a id="sym-881153"></a>

## UDMMaterialStageInputFunction::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 19 · prototype

```
UDMMaterialStage * UDMMaterialStageInputFunction::CreateStage(UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877884)

<a id="sym-881154"></a>

## UDMMaterialStageInputFunction::ChangeStageSource_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 22 · prototype

```
UDMMaterialStageInputFunction * UDMMaterialStageInputFunction::ChangeStageSource_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877885)

<a id="sym-881155"></a>

## UDMMaterialStageInputFunction::ChangeStageInput_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 33 · prototype

```
UDMMaterialStageInputFunction * UDMMaterialStageInputFunction::ChangeStageInput_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877887)

Комментарий исходника

```
Change the input type of an input on a stage to a function.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InOutputIdx The output index of the new input.
@param InOutputChannel The channel of the output to connect.
```

<a id="sym-881156"></a>

## UDMMaterialStageInputFunction::Init

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 37 · prototype

```
void UDMMaterialStageInputFunction::Init()
```

[Разбор связанной реализации](symbols-0878.md#sym-877889)

<a id="sym-881157"></a>

## UDMMaterialStageInputFunction::GetMaterialStageFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 40 · prototype

```
UDMMaterialStageFunction * UDMMaterialStageInputFunction::GetMaterialStageFunction() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877890)

<a id="sym-881158"></a>

## UDMMaterialStageInputFunction::GetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 43 · prototype

```
UMaterialFunctionInterface * UDMMaterialStageInputFunction::GetMaterialFunction() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877891)

<a id="sym-881159"></a>

## UDMMaterialStageInputFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIFunction.h, строка 46 · prototype

```
void UDMMaterialStageInputFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877892)

<a id="sym-881160"></a>

## UDMMaterialStageInputGradient::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 20 · prototype

```
UDMMaterialStage * UDMMaterialStageInputGradient::CreateStage(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877893)

<a id="sym-881161"></a>

## UDMMaterialStageInputGradient::GetAvailableGradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 22 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageInputGradient::GetAvailableGradients()
```

[Разбор связанной реализации](symbols-0878.md#sym-877900)

<a id="sym-881162"></a>

## UDMMaterialStageInputGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 25 · prototype

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877894)

<a id="sym-881163"></a>

## UDMMaterialStageInputGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 29 · function

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage)
```

AST · строки 29–32

```
31 Возвращает ChangeStageSource_Gradient(InStage, InGradientClass::StaticClass())
```

<a id="sym-881164"></a>

## UDMMaterialStageInputGradient::ChangeStageInput_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 41 · prototype

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageInput_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877896)

Комментарий исходника

```
Change the input type of an input on a stage to a gradient.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InOutputChannel The channel of the output to connect.
```

<a id="sym-881165"></a>

## UDMMaterialStageInputGradient::ChangeStageInput_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 45 · function

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageInput_Gradient(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,int32 InOutputChannel)
```

AST · строки 45–49

```
48 Возвращает ChangeStageSource_Gradient(InStage, InGradientClass::StaticClass(), InInputIdx, InInputChannel, InOutputChannel)
```

<a id="sym-881166"></a>

## UDMMaterialStageInputGradient::GetMaterialStageGradientClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 52 · prototype

```
TSubclassOf<UDMMaterialStageGradient> UDMMaterialStageInputGradient::GetMaterialStageGradientClass() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877901)

<a id="sym-881167"></a>

## UDMMaterialStageInputGradient::SetMaterialStageGradientClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 55 · prototype

```
void UDMMaterialStageInputGradient::SetMaterialStageGradientClass(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877898)

<a id="sym-881168"></a>

## UDMMaterialStageInputGradient::GetMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 58 · prototype

```
UDMMaterialStageGradient * UDMMaterialStageInputGradient::GetMaterialStageGradient() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877899)

<a id="sym-881169"></a>

## UDMMaterialStageInputGradient::GenerateGradientList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIGradient.h, строка 63 · prototype

```
void UDMMaterialStageInputGradient::GenerateGradientList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877902)

<a id="sym-881170"></a>

## UDMMaterialStageInputSlot::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 23 · prototype

```
UDMMaterialStage * UDMMaterialStageInputSlot::CreateStage(UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877903)

<a id="sym-881171"></a>

## UDMMaterialStageInputSlot::ChangeStageSource_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 27 · prototype

```
UDMMaterialStageInputSlot * UDMMaterialStageInputSlot::ChangeStageSource_Slot(UDMMaterialStage * InStage,UDMMaterialSlot * InSlot,EDMMaterialPropertyType InProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877904)

<a id="sym-881172"></a>

## UDMMaterialStageInputSlot::ChangeStageInput_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 39 · prototype

```
UDMMaterialStageInputSlot * UDMMaterialStageInputSlot::ChangeStageInput_Slot(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,UDMMaterialSlot * InSlot,EDMMaterialPropertyType InProperty,int32 InOutputIdx,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877906)

Комментарий исходника

```
Change the input type of an input on a stage to the output of another slot.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InProperty The property of the slot to use.
@param InOutputIdx The output index of the new input.
@param InOutputChannel The channel of the output to connect.
```

<a id="sym-881173"></a>

## UDMMaterialStageInputSlot::UDMMaterialStageInputSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 42 · prototype

```
UDMMaterialStageInputSlot::UDMMaterialStageInputSlot()
```

[Разбор связанной реализации](symbols-0878.md#sym-877921)

<a id="sym-881174"></a>

## UDMMaterialStageInputSlot::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 45 · function

```
UDMMaterialSlot * UDMMaterialStageInputSlot::GetSlot() const
```

AST · строки 45–45

```
45 Возвращает Slot
```

<a id="sym-881175"></a>

## UDMMaterialStageInputSlot::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 48 · function

```
EDMMaterialPropertyType UDMMaterialStageInputSlot::GetMaterialProperty() const
```

AST · строки 48–48

```
48 Возвращает MaterialProperty
```

<a id="sym-881176"></a>

## UDMMaterialStageInputSlot::SetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 51 · prototype

```
void UDMMaterialStageInputSlot::SetSlot(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877911)

<a id="sym-881177"></a>

## UDMMaterialStageInputSlot::SetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 54 · prototype

```
void UDMMaterialStageInputSlot::SetMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877912)

<a id="sym-881178"></a>

## UDMMaterialStageInputSlot::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 57 · prototype

```
FText UDMMaterialStageInputSlot::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877910)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881179"></a>

## UDMMaterialStageInputSlot::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 61 · prototype

```
FText UDMMaterialStageInputSlot::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877908)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881180"></a>

## UDMMaterialStageInputSlot::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 62 · prototype

```
FSlateIcon UDMMaterialStageInputSlot::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877909)

<a id="sym-881181"></a>

## UDMMaterialStageInputSlot::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 63 · prototype

```
void UDMMaterialStageInputSlot::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877917)

<a id="sym-881182"></a>

## UDMMaterialStageInputSlot::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 64 · prototype

```
void UDMMaterialStageInputSlot::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877920)

<a id="sym-881183"></a>

## UDMMaterialStageInputSlot::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 68 · prototype

```
void UDMMaterialStageInputSlot::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877918)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881184"></a>

## UDMMaterialStageInputSlot::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 69 · prototype

```
void UDMMaterialStageInputSlot::PostEditImport()
```

[Разбор связанной реализации](symbols-0878.md#sym-877919)

<a id="sym-881185"></a>

## UDMMaterialStageInputSlot::~UDMMaterialStageInputSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 79 · prototype

```
UDMMaterialStageInputSlot::~UDMMaterialStageInputSlot()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881186"></a>

## UDMMaterialStageInputSlot::OnSlotUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 81 · prototype

```
void UDMMaterialStageInputSlot::OnSlotUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877922)

<a id="sym-881187"></a>

## UDMMaterialStageInputSlot::OnSlotConnectorsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 82 · prototype

```
void UDMMaterialStageInputSlot::OnSlotConnectorsUpdated(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877923)

<a id="sym-881188"></a>

## UDMMaterialStageInputSlot::OnSlotRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 83 · prototype

```
void UDMMaterialStageInputSlot::OnSlotRemoved(UDMMaterialComponent * InComponent,EDMComponentLifetimeState InLifetimeState)
```

[Разбор связанной реализации](symbols-0878.md#sym-877924)

<a id="sym-881189"></a>

## UDMMaterialStageInputSlot::OnParentSlotRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 84 · prototype

```
void UDMMaterialStageInputSlot::OnParentSlotRemoved(UDMMaterialComponent * InComponent,EDMComponentLifetimeState InLifetimeState)
```

[Разбор связанной реализации](symbols-0878.md#sym-877925)

<a id="sym-881190"></a>

## UDMMaterialStageInputSlot::InitSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 86 · prototype

```
void UDMMaterialStageInputSlot::InitSlot()
```

[Разбор связанной реализации](symbols-0878.md#sym-877915)

<a id="sym-881191"></a>

## UDMMaterialStageInputSlot::DeinitSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 87 · prototype

```
void UDMMaterialStageInputSlot::DeinitSlot()
```

[Разбор связанной реализации](symbols-0878.md#sym-877916)

<a id="sym-881192"></a>

## UDMMaterialStageInputSlot::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 90 · prototype

```
void UDMMaterialStageInputSlot::UpdateOutputConnectors()
```

[Разбор связанной реализации](symbols-0878.md#sym-877926)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881193"></a>

## UDMMaterialStageInputSlot::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 94 · prototype

```
void UDMMaterialStageInputSlot::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877913)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881194"></a>

## UDMMaterialStageInputSlot::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSISlot.h, строка 95 · prototype

```
UDMMaterialComponent * UDMMaterialStageInputSlot::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877914)

<a id="sym-881195"></a>

## UDMMaterialStageInputTextureUV::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 30 · prototype

```
UDMMaterialStage * UDMMaterialStageInputTextureUV::CreateStage(UDynamicMaterialModel * InMaterialModel,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877927)

<a id="sym-881196"></a>

## UDMMaterialStageInputTextureUV::ChangeStageSource_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 33 · prototype

```
UDMMaterialStageInputTextureUV * UDMMaterialStageInputTextureUV::ChangeStageSource_UV(UDMMaterialStage * InStage,bool bInDoUpdate)
```

[Разбор связанной реализации](symbols-0878.md#sym-877928)

<a id="sym-881197"></a>

## UDMMaterialStageInputTextureUV::ChangeStageInput_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 36 · prototype

```
UDMMaterialStageInputTextureUV * UDMMaterialStageInputTextureUV::ChangeStageInput_UV(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877930)

<a id="sym-881198"></a>

## UDMMaterialStageInputTextureUV::UDMMaterialStageInputTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 39 · prototype

```
UDMMaterialStageInputTextureUV::UDMMaterialStageInputTextureUV()
```

[Разбор связанной реализации](symbols-0878.md#sym-877941)

<a id="sym-881199"></a>

## UDMMaterialStageInputTextureUV::~UDMMaterialStageInputTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 41 · prototype

```
UDMMaterialStageInputTextureUV::~UDMMaterialStageInputTextureUV()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881200"></a>

## UDMMaterialStageInputTextureUV::Init

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 43 · prototype

```
void UDMMaterialStageInputTextureUV::Init(UDynamicMaterialModel * InMaterialModel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877935)

<a id="sym-881201"></a>

## UDMMaterialStageInputTextureUV::GetTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 46 · function

```
UDMTextureUV * UDMMaterialStageInputTextureUV::GetTextureUV()
```

AST · строки 46–46

```
46 Возвращает TextureUV
```

<a id="sym-881202"></a>

## UDMMaterialStageInputTextureUV::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 49 · prototype

```
FText UDMMaterialStageInputTextureUV::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877934)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881203"></a>

## UDMMaterialStageInputTextureUV::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 53 · prototype

```
FText UDMMaterialStageInputTextureUV::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877932)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881204"></a>

## UDMMaterialStageInputTextureUV::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 54 · prototype

```
FSlateIcon UDMMaterialStageInputTextureUV::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877933)

<a id="sym-881205"></a>

## UDMMaterialStageInputTextureUV::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 55 · prototype

```
void UDMMaterialStageInputTextureUV::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877936)

<a id="sym-881206"></a>

## UDMMaterialStageInputTextureUV::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 56 · prototype

```
void UDMMaterialStageInputTextureUV::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877940)

<a id="sym-881207"></a>

## UDMMaterialStageInputTextureUV::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 60 · prototype

```
bool UDMMaterialStageInputTextureUV::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877937)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881208"></a>

## UDMMaterialStageInputTextureUV::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 61 · prototype

```
void UDMMaterialStageInputTextureUV::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877938)

<a id="sym-881209"></a>

## UDMMaterialStageInputTextureUV::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 62 · prototype

```
void UDMMaterialStageInputTextureUV::PostEditImport()
```

[Разбор связанной реализации](symbols-0878.md#sym-877939)

<a id="sym-881210"></a>

## UDMMaterialStageInputTextureUV::CreateScalarParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 66 · prototype

```
UMaterialExpressionScalarParameter * UDMMaterialStageInputTextureUV::CreateScalarParameter(const TSharedRef<FDMMaterialBuildState> & InBuildState,FName InParamName,EDMMaterialParameterGroup InParameterGroup,float InValue=0.f)
```

[Разбор связанной реализации](symbols-0878.md#sym-877947)

<a id="sym-881211"></a>

## UDMMaterialStageInputTextureUV::CreateTextureUVExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 69 · prototype

```
TArray<UMaterialExpression * > UDMMaterialStageInputTextureUV::CreateTextureUVExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState,UDMTextureUV * InTextureUV)
```

[Разбор связанной реализации](symbols-0878.md#sym-877948)

<a id="sym-881212"></a>

## UDMMaterialStageInputTextureUV::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 74 · prototype

```
void UDMMaterialStageInputTextureUV::OnTextureUVUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877946)

<a id="sym-881213"></a>

## UDMMaterialStageInputTextureUV::InitTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 76 · prototype

```
void UDMMaterialStageInputTextureUV::InitTextureUV()
```

[Разбор связанной реализации](symbols-0878.md#sym-877950)

<a id="sym-881214"></a>

## UDMMaterialStageInputTextureUV::AddEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 78 · prototype

```
void UDMMaterialStageInputTextureUV::AddEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,TArray<UMaterialExpression * > & InOutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877951)

<a id="sym-881215"></a>

## UDMMaterialStageInputTextureUV::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 81 · prototype

```
void UDMMaterialStageInputTextureUV::UpdateOutputConnectors()
```

[Разбор связанной реализации](symbols-0878.md#sym-877942)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881216"></a>

## UDMMaterialStageInputTextureUV::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 85 · prototype

```
void UDMMaterialStageInputTextureUV::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877943)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881217"></a>

## UDMMaterialStageInputTextureUV::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 86 · prototype

```
void UDMMaterialStageInputTextureUV::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877944)

<a id="sym-881218"></a>

## UDMMaterialStageInputTextureUV::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSITextureUV.h, строка 87 · prototype

```
UDMMaterialComponent * UDMMaterialStageInputTextureUV::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877945)

<a id="sym-881219"></a>

## UDMMaterialStageInputThroughput::UDMMaterialStageInputThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 22 · prototype

```
UDMMaterialStageInputThroughput::UDMMaterialStageInputThroughput()
```

[Разбор связанной реализации](symbols-0878.md#sym-877971)

<a id="sym-881220"></a>

## UDMMaterialStageInputThroughput::GetMaterialStageThroughputClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 25 · prototype

```
TSubclassOf<UDMMaterialStageThroughput> UDMMaterialStageInputThroughput::GetMaterialStageThroughputClass() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877970)

<a id="sym-881221"></a>

## UDMMaterialStageInputThroughput::GetMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 28 · prototype

```
UDMMaterialStageThroughput * UDMMaterialStageInputThroughput::GetMaterialStageThroughput() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877953)

<a id="sym-881222"></a>

## UDMMaterialStageInputThroughput::GetSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 31 · function

```
UDMMaterialSubStage * UDMMaterialStageInputThroughput::GetSubStage() const
```

AST · строки 31–31

```
31 Возвращает SubStage
```

<a id="sym-881223"></a>

## UDMMaterialStageInputThroughput::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 34 · prototype

```
FText UDMMaterialStageInputThroughput::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877969)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881224"></a>

## UDMMaterialStageInputThroughput::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 38 · prototype

```
void UDMMaterialStageInputThroughput::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877959)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881225"></a>

## UDMMaterialStageInputThroughput::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 39 · prototype

```
int32 UDMMaterialStageInputThroughput::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877960)

<a id="sym-881226"></a>

## UDMMaterialStageInputThroughput::GetOutputChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 40 · prototype

```
int32 UDMMaterialStageInputThroughput::GetOutputChannelOverride(int32 InOutputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877961)

<a id="sym-881227"></a>

## UDMMaterialStageInputThroughput::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 44 · prototype

```
FText UDMMaterialStageInputThroughput::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877967)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881228"></a>

## UDMMaterialStageInputThroughput::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 45 · prototype

```
FSlateIcon UDMMaterialStageInputThroughput::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877968)

<a id="sym-881229"></a>

## UDMMaterialStageInputThroughput::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 46 · prototype

```
bool UDMMaterialStageInputThroughput::IsPropertyVisible(FName Property) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877962)

<a id="sym-881230"></a>

## UDMMaterialStageInputThroughput::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 47 · prototype

```
void UDMMaterialStageInputThroughput::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877966)

<a id="sym-881231"></a>

## UDMMaterialStageInputThroughput::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 51 · prototype

```
bool UDMMaterialStageInputThroughput::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877963)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881232"></a>

## UDMMaterialStageInputThroughput::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 52 · prototype

```
void UDMMaterialStageInputThroughput::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877964)

<a id="sym-881233"></a>

## UDMMaterialStageInputThroughput::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 53 · prototype

```
void UDMMaterialStageInputThroughput::PostEditImport()
```

[Разбор связанной реализации](symbols-0878.md#sym-877965)

<a id="sym-881234"></a>

## UDMMaterialStageInputThroughput::OnSubStageUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 60 · prototype

```
void UDMMaterialStageInputThroughput::OnSubStageUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877972)

<a id="sym-881235"></a>

## UDMMaterialStageInputThroughput::SetMaterialStageThroughputClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 62 · prototype

```
void UDMMaterialStageInputThroughput::SetMaterialStageThroughputClass(TSubclassOf<UDMMaterialStageThroughput> InMaterialStageThroughputClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877952)

<a id="sym-881236"></a>

## UDMMaterialStageInputThroughput::InitSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 64 · prototype

```
void UDMMaterialStageInputThroughput::InitSubStage()
```

[Разбор связанной реализации](symbols-0878.md#sym-877958)

<a id="sym-881237"></a>

## UDMMaterialStageInputThroughput::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 67 · prototype

```
void UDMMaterialStageInputThroughput::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877954)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881238"></a>

## UDMMaterialStageInputThroughput::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 68 · prototype

```
void UDMMaterialStageInputThroughput::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877955)

<a id="sym-881239"></a>

## UDMMaterialStageInputThroughput::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 69 · prototype

```
void UDMMaterialStageInputThroughput::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877956)

<a id="sym-881240"></a>

## UDMMaterialStageInputThroughput::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIThroughput.h, строка 70 · prototype

```
UDMMaterialComponent * UDMMaterialStageInputThroughput::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877957)

<a id="sym-881241"></a>

## UDMMaterialStageInputValue::GetValuePropertyName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 23 · function

```
FName UDMMaterialStageInputValue::GetValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMMaterialStageInputValue, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GET_MEMBER_NAME_CHECKED(UDMMaterialStageInputValue, Value)
```

<a id="sym-881242"></a>

## UDMMaterialStageInputValue::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 26 · prototype

```
UDMMaterialStage * UDMMaterialStageInputValue::CreateStage(UDMMaterialValue * InValue,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877973)

<a id="sym-881243"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 28 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue(UDMMaterialStage * InStage,EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877974)

<a id="sym-881244"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 31 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialValue> InValueClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877975)

<a id="sym-881245"></a>

## UDMMaterialStageInputValue::ChangeStageSource_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 34 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_Value(UDMMaterialStage * InStage,UDMMaterialValue * InValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877977)

<a id="sym-881246"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 36 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewValue(UDMMaterialStage * InStage,EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877979)

<a id="sym-881247"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 39 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewValue(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialValue> InValueClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877980)

<a id="sym-881248"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 41 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,EDMValueType InValueType,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877982)

<a id="sym-881249"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 45 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,TSubclassOf<UDMMaterialValue> InValueClass,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877983)

<a id="sym-881250"></a>

## UDMMaterialStageInputValue::ChangeStageInput_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 49 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_Value(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,UDMMaterialValue * InValue,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877985)

<a id="sym-881251"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 52 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,EDMValueType InValueType,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877987)

<a id="sym-881252"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 56 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,TSubclassOf<UDMMaterialValue> InValueClass,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877988)

<a id="sym-881253"></a>

## UDMMaterialStageInputValue::UDMMaterialStageInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 59 · prototype

```
UDMMaterialStageInputValue::UDMMaterialStageInputValue()
```

[Разбор связанной реализации](symbols-0879.md#sym-878008)

<a id="sym-881254"></a>

## UDMMaterialStageInputValue::~UDMMaterialStageInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 61 · prototype

```
UDMMaterialStageInputValue::~UDMMaterialStageInputValue()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881255"></a>

## UDMMaterialStageInputValue::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 64 · function

```
UDMMaterialValue * UDMMaterialStageInputValue::GetValue() const
```

AST · строки 64–64

```
64 Возвращает Value
```

<a id="sym-881256"></a>

## UDMMaterialStageInputValue::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 67 · prototype

```
void UDMMaterialStageInputValue::SetValue(UDMMaterialValue * InValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877993)

<a id="sym-881257"></a>

## UDMMaterialStageInputValue::ApplyDefaultLayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 69 · prototype

```
void UDMMaterialStageInputValue::ApplyDefaultLayerSettings()
```

[Разбор связанной реализации](symbols-0878.md#sym-877996)

<a id="sym-881258"></a>

## UDMMaterialStageInputValue::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 72 · prototype

```
FText UDMMaterialStageInputValue::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877992)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881259"></a>

## UDMMaterialStageInputValue::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 76 · prototype

```
int32 UDMMaterialStageInputValue::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877995)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881260"></a>

## UDMMaterialStageInputValue::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 80 · prototype

```
FText UDMMaterialStageInputValue::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877990)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-881261"></a>

## UDMMaterialStageInputValue::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 81 · prototype

```
FSlateIcon UDMMaterialStageInputValue::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877991)

<a id="sym-881262"></a>

## UDMMaterialStageInputValue::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 82 · prototype

```
void UDMMaterialStageInputValue::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877994)

<a id="sym-881263"></a>

## UDMMaterialStageInputValue::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 83 · prototype

```
void UDMMaterialStageInputValue::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0879.md#sym-878006)

<a id="sym-881264"></a>

## UDMMaterialStageInputValue::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 84 · prototype

```
bool UDMMaterialStageInputValue::IsPropertyVisible(FName InProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878007)

<a id="sym-881265"></a>

## UDMMaterialStageInputValue::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 88 · prototype

```
bool UDMMaterialStageInputValue::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877997)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881266"></a>

## UDMMaterialStageInputValue::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 89 · prototype

```
void UDMMaterialStageInputValue::PostLoad()
```

[Разбор связанной реализации](symbols-0879.md#sym-878004)

<a id="sym-881267"></a>

## UDMMaterialStageInputValue::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 90 · prototype

```
void UDMMaterialStageInputValue::PostEditImport()
```

[Разбор связанной реализации](symbols-0879.md#sym-878005)

<a id="sym-881268"></a>

## UDMMaterialStageInputValue::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 97 · prototype

```
void UDMMaterialStageInputValue::OnValueUpdated(UDMMaterialComponent * InComponent,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0879.md#sym-878009)

<a id="sym-881269"></a>

## UDMMaterialStageInputValue::InitInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 99 · prototype

```
void UDMMaterialStageInputValue::InitInputValue()
```

[Разбор связанной реализации](symbols-0879.md#sym-878002)

<a id="sym-881270"></a>

## UDMMaterialStageInputValue::DeinitInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 100 · prototype

```
void UDMMaterialStageInputValue::DeinitInputValue()
```

[Разбор связанной реализации](symbols-0879.md#sym-878003)

<a id="sym-881271"></a>

## UDMMaterialStageInputValue::IsSharedStageValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 102 · prototype

```
bool UDMMaterialStageInputValue::IsSharedStageValue() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878001)

<a id="sym-881272"></a>

## UDMMaterialStageInputValue::ApplyWholeLayerValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 104 · prototype

```
void UDMMaterialStageInputValue::ApplyWholeLayerValue()
```

[Разбор связанной реализации](symbols-0879.md#sym-878011)

<a id="sym-881273"></a>

## UDMMaterialStageInputValue::IsTextureValueVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 106 · prototype

```
bool UDMMaterialStageInputValue::IsTextureValueVisible() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878012)

<a id="sym-881274"></a>

## UDMMaterialStageInputValue::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 109 · prototype

```
void UDMMaterialStageInputValue::UpdateOutputConnectors()
```

[Разбор связанной реализации](symbols-0879.md#sym-878010)

Комментарий исходника

```
~ Begin UDMMaterialStageInput
```

<a id="sym-881275"></a>

## UDMMaterialStageInputValue::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 113 · prototype

```
void UDMMaterialStageInputValue::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877998)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-881276"></a>

## UDMMaterialStageInputValue::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 114 · prototype

```
void UDMMaterialStageInputValue::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877999)

<a id="sym-881277"></a>

## UDMMaterialStageInputValue::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/MaterialStageInputs/DMMSIValue.h, строка 115 · prototype

```
UDMMaterialComponent * UDMMaterialStageInputValue::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-878000)

<a id="sym-881278"></a>

## IDMBuildable::DoBuild

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 44 · prototype

```
void IDMBuildable::DoBuild(bool bInDirtyAssets)
```

Явное объявление · строки 44–44

```
44 Событие IDMBuildable::DoBuild допускает переопределение в Blueprint. Нативная точка реализации — DoBuild_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-881279"></a>

## IDMBuildable::DoBuild_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 46 · prototype

```
void IDMBuildable::DoBuild_Implementation(bool bInDirtyAssets)
```

Явное объявление · строки 46–46

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-881280"></a>

## FDMMaterialStageConnector::IsCompatibleWith

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 67 · function

```
bool FDMMaterialStageConnector::IsCompatibleWith(const FDMMaterialStageConnector & OtherConnector,int32 MyChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL,int32 OtherChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL) const
```

Возвращает результат IsCompatibleWith с аргументами OtherConnector.Type, MyChannel, OtherChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–72

```
71 Возвращает IsCompatibleWith(OtherConnector.Type, MyChannel, OtherChannel)
```

<a id="sym-881281"></a>

## FDMMaterialStageConnector::IsCompatibleWith

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 74 · function

```
bool FDMMaterialStageConnector::IsCompatibleWith(EDMValueType OtherType,int32 MyChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL,int32 OtherChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL) const
```

Возвращает результат UDMValueDefinitionLibrary::AreTypesCompatible с аргументами Type, OtherType, MyChannel, OtherChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–79

```
78 Возвращает UDMValueDefinitionLibrary::AreTypesCompatible(Type, OtherType, MyChannel, OtherChannel)
```

<a id="sym-881282"></a>

## FDMMaterialStageConnector::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 81 · function

```
bool FDMMaterialStageConnector::operator ==(const FDMMaterialStageConnector & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 81–85

```
84 Возвращает Index == Other.Index
```

<a id="sym-881283"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMEDefs.h, строка 157 · prototype

```
ENUM_CLASS_FLAGS(EDMMaterialLayerStage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-881284"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 35 · prototype

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty()
```

[Разбор связанной реализации](symbols-0879.md#sym-878037)

<a id="sym-881285"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 38 · prototype

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty(UPrimitiveComponent * InOuter,int32 InIndex)
```

[Разбор связанной реализации](symbols-0879.md#sym-878038)

Комментарий исходника

```
UPrimitiveComponent Material Index
```

<a id="sym-881286"></a>

## FDMObjectMaterialProperty::FDMObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 41 · prototype

```
FDMObjectMaterialProperty::FDMObjectMaterialProperty(UObject * InOuter,FProperty * InProperty,int32 InIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0879.md#sym-878039)

Комментарий исходника

```
Class Property (including potential array index)
```

<a id="sym-881287"></a>

## FDMObjectMaterialProperty::GetOuter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 43 · prototype

```
UObject * FDMObjectMaterialProperty::GetOuter() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878040)

<a id="sym-881288"></a>

## FDMObjectMaterialProperty::GetProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 45 · prototype

```
FProperty * FDMObjectMaterialProperty::GetProperty() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878041)

<a id="sym-881289"></a>

## FDMObjectMaterialProperty::GetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 47 · prototype

```
int32 FDMObjectMaterialProperty::GetIndex() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878042)

<a id="sym-881290"></a>

## FDMObjectMaterialProperty::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 49 · prototype

```
UDynamicMaterialModelBase * FDMObjectMaterialProperty::GetMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878043)

<a id="sym-881291"></a>

## FDMObjectMaterialProperty::GetMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 51 · prototype

```
UDynamicMaterialInstance * FDMObjectMaterialProperty::GetMaterial() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878044)

<a id="sym-881292"></a>

## FDMObjectMaterialProperty::GetMaterialInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 53 · prototype

```
UMaterialInterface * FDMObjectMaterialProperty::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878045)

<a id="sym-881293"></a>

## FDMObjectMaterialProperty::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 55 · prototype

```
bool FDMObjectMaterialProperty::IsValid() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878048)

<a id="sym-881294"></a>

## FDMObjectMaterialProperty::GetPropertyName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 57 · prototype

```
FText FDMObjectMaterialProperty::GetPropertyName(bool bInIgnoreNewStatus) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878049)

<a id="sym-881295"></a>

## FDMObjectMaterialProperty::Reset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 59 · prototype

```
void FDMObjectMaterialProperty::Reset()
```

[Разбор связанной реализации](symbols-0879.md#sym-878050)

<a id="sym-881296"></a>

## FDMObjectMaterialProperty::IsProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 62 · prototype

```
bool FDMObjectMaterialProperty::IsProperty() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878051)

Комментарий исходника

```
Whether this is a property on the object.
```

<a id="sym-881297"></a>

## FDMObjectMaterialProperty::IsElement

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 65 · prototype

```
bool FDMObjectMaterialProperty::IsElement() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878052)

Комментарий исходника

```
Whether this is an element of a primitive component's material override array.
```

<a id="sym-881298"></a>

## FDMObjectMaterialProperty::GetTypedOuter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 68 · function

```
InClass * FDMObjectMaterialProperty::GetTypedOuter() const
```

AST · строки 68–81

```
70 Если (UObject* Outer = OuterWeak.Get())
72   Если (InClass* CastOuter = Cast<InClass>(Outer))
74     Возвращает CastOuter
77   Возвращает Outer->GetTypedOuter<InClass>()
80 Возвращает nullptr
```

<a id="sym-881299"></a>

## FDMObjectMaterialProperty::SetMaterialSetterDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 84 · prototype

```
void FDMObjectMaterialProperty::SetMaterialSetterDelegate(const FDMSetMaterialObjectProperty & InDelegate)
```

[Разбор связанной реализации](symbols-0879.md#sym-878046)

Комментарий исходника

```
The delegate can be used to override (or preprocess) the material setter function
```

<a id="sym-881300"></a>

## FDMObjectMaterialProperty::SetMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMObjectMaterialProperty.h, строка 98 · prototype

```
void FDMObjectMaterialProperty::SetMaterial(UDynamicMaterialInstance * InDynamicMaterial)
```

[Разбор связанной реализации](symbols-0879.md#sym-878047)

<a id="sym-881301"></a>

## UDMWorldSubsystem::UDMWorldSubsystem

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 32 · prototype

```
UDMWorldSubsystem::UDMWorldSubsystem()
```

[Разбор связанной реализации](symbols-0879.md#sym-878053)

<a id="sym-881302"></a>

## UDMWorldSubsystem::GetKeyframeHandler

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 34 · function

```
const TSharedPtr<IDetailKeyframeHandler> & UDMWorldSubsystem::GetKeyframeHandler() const
```

Границы Ctags · строки 34–37

```
36 Возвращает KeyframeHandler
```

<a id="sym-881303"></a>

## UDMWorldSubsystem::SetKeyframeHandler

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 39 · function

```
void UDMWorldSubsystem::SetKeyframeHandler(const TSharedPtr<IDetailKeyframeHandler> & InKeyframeHandler)
```

Выполняет присваивание KeyframeHandler из InKeyframeHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в KeyframeHandler значение InKeyframeHandler
```

<a id="sym-881304"></a>

## UDMWorldSubsystem::GetGetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 45 · function

```
FDMGetMaterialModelDelegate::RegistrationType & UDMWorldSubsystem::GetGetCustomEditorModelDelegate() const
```

Границы Ctags · строки 45–48

```
47 Возвращает CustomModelEditorGetDelegate
```

<a id="sym-881305"></a>

## UDMWorldSubsystem::ExecuteGetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 50 · prototype

```
UDynamicMaterialModelBase * UDMWorldSubsystem::ExecuteGetCustomEditorModelDelegate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878055)

<a id="sym-881306"></a>

## UDMWorldSubsystem::GetSetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 53 · function

```
FDMSetMaterialModelDelegate::RegistrationType & UDMWorldSubsystem::GetSetCustomEditorModelDelegate() const
```

Границы Ctags · строки 53–56

```
55 Возвращает CustomModelEditorSetDelegate
```

<a id="sym-881307"></a>

## UDMWorldSubsystem::ExecuteSetCustomEditorModelDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 58 · prototype

```
void UDMWorldSubsystem::ExecuteSetCustomEditorModelDelegate(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878056)

<a id="sym-881308"></a>

## UDMWorldSubsystem::GetCustomObjectPropertyEditorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 61 · function

```
FDMSetMaterialObjectPropertyDelegate::RegistrationType & UDMWorldSubsystem::GetCustomObjectPropertyEditorDelegate() const
```

Границы Ctags · строки 61–64

```
63 Возвращает CustomObjectPropertyEditorDelegate
```

<a id="sym-881309"></a>

## UDMWorldSubsystem::ExecuteCustomObjectPropertyEditorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 66 · prototype

```
void UDMWorldSubsystem::ExecuteCustomObjectPropertyEditorDelegate(const FDMObjectMaterialProperty & InObjectProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878057)

<a id="sym-881310"></a>

## UDMWorldSubsystem::GetSetCustomEditorActorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 69 · function

```
FDMSetMaterialActorDelegate::RegistrationType & UDMWorldSubsystem::GetSetCustomEditorActorDelegate() const
```

Границы Ctags · строки 69–72

```
71 Возвращает CustomActorEditorDelegate
```

<a id="sym-881311"></a>

## UDMWorldSubsystem::ExecuteSetCustomEditorActorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 74 · prototype

```
void UDMWorldSubsystem::ExecuteSetCustomEditorActorDelegate(AActor * InActor)
```

[Разбор связанной реализации](symbols-0879.md#sym-878058)

<a id="sym-881312"></a>

## UDMWorldSubsystem::GetIsValidDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 77 · function

```
FDMIsValidDelegate::RegistrationType & UDMWorldSubsystem::GetIsValidDelegate() const
```

Границы Ctags · строки 77–80

```
79 Возвращает IsValidDelegate
```

<a id="sym-881313"></a>

## UDMWorldSubsystem::ExecuteIsValidDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 82 · prototype

```
bool UDMWorldSubsystem::ExecuteIsValidDelegate(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878059)

<a id="sym-881314"></a>

## UDMWorldSubsystem::GetMaterialValueSetterDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 85 · function

```
FDMSetMaterialValueDelegate::RegistrationType & UDMWorldSubsystem::GetMaterialValueSetterDelegate() const
```

Границы Ctags · строки 85–88

```
87 Возвращает SetMaterialValueDelegate
```

<a id="sym-881315"></a>

## UDMWorldSubsystem::ExecuteMaterialValueSetterDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 90 · prototype

```
bool UDMWorldSubsystem::ExecuteMaterialValueSetterDelegate(const FDMObjectMaterialProperty & InObjectProperty,UDynamicMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0879.md#sym-878060)

<a id="sym-881316"></a>

## UDMWorldSubsystem::GetInvokeTabDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 93 · function

```
FDMInvokeTabDelegate::RegistrationType & UDMWorldSubsystem::GetInvokeTabDelegate() const
```

Границы Ctags · строки 93–96

```
95 Возвращает InvokeTabDelegate
```

<a id="sym-881317"></a>

## UDMWorldSubsystem::ExecuteInvokeTabDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/DMWorldSubsystem.h, строка 98 · prototype

```
void UDMWorldSubsystem::ExecuteInvokeTabDelegate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878061)

<a id="sym-881318"></a>

## FDMComponentPropertyRowGeneratorParams::FDMComponentPropertyRowGeneratorParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 36 · function

```
FDMComponentPropertyRowGeneratorParams::FDMComponentPropertyRowGeneratorParams(TArray<FDMPropertyHandle> & InPropertyRows,TSet<UObject * > & InProcessedObjects)
```

AST · строки 36–40

```
37 Инициализирует — : PropertyRows(&InPropertyRows) , ProcessedObjects(InProcessedObjects)
39 Пустое тело функции.
```

<a id="sym-881319"></a>

## FDMComponentPropertyRowGeneratorParams::CreatePropertyHandleParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 42 · function

```
FDMPropertyHandleGenerateParams FDMComponentPropertyRowGeneratorParams::CreatePropertyHandleParams(FName InPropertyName) const
```

AST · строки 42–45

```
44 Возвращает {Owner, NotifyHook, PreviewMaterialModelBase, OriginalMaterialModelBase, Object, InPropertyName}
```

<a id="sym-881320"></a>

## IDynamicMaterialEditorModule::IsLoaded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 60 · function

```
bool IDynamicMaterialEditorModule::IsLoaded()
```

AST · строки 60–63

```
62 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-881321"></a>

## IDynamicMaterialEditorModule::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 65 · function

```
IDynamicMaterialEditorModule & IDynamicMaterialEditorModule::Get()
```

Границы Ctags · строки 65–68

```
67 Возвращает FModuleManager::LoadModuleChecked<IDynamicMaterialEditorModule>(ModuleName)
```

<a id="sym-881322"></a>

## IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 70 · prototype

```
void IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate(UClass * InClass,FDMComponentPropertyRowGeneratorDelegate InComponentPropertyRowGeneratorDelegate)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881323"></a>

## IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 73 · function

```
void IDynamicMaterialEditorModule::RegisterComponentPropertyRowGeneratorDelegate()
```

AST · строки 73–82

```
75 Вызывает RegisterComponentPropertyRowGeneratorDelegate( InObjClass::StaticClass(), FDMComponentPropertyRowGeneratorDelegate::CreateSP( InGenClass::Get(), &InGenClass::AddComponentProperties ) )
```

<a id="sym-881324"></a>

## IDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 84 · prototype

```
void IDynamicMaterialEditorModule::RegisterCustomMaterialPropertyGenerator(UClass * InClass,FDMGetObjectMaterialPropertiesDelegate InGenerator)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881325"></a>

## IDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 86 · prototype

```
void IDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881326"></a>

## IDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 88 · prototype

```
void IDynamicMaterialEditorModule::UnregisterMaterialModelCreatedCallback(const TSharedRef<IDMOnWizardCompleteCallback> InCallback)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881327"></a>

## IDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 92 · function

```
TSharedRef<InCallbackType> IDynamicMaterialEditorModule::RegisterMaterialModelCreatedCallback(InArgsType &&...InArgs)
```

AST · строки 92–97

```
94 Объявляет — TSharedRef<InCallbackType> NewCallback = MakeShared<InCallbackType>(Forward<InArgsType>(InArgs)...);
95 Вызывает RegisterMaterialModelCreatedCallback(NewCallback)
96 Возвращает NewCallback
```

<a id="sym-881328"></a>

## IDynamicMaterialEditorModule::OpenEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 99 · prototype

```
void IDynamicMaterialEditorModule::OpenEditor(UWorld * InWorld) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881329"></a>

## IDynamicMaterialEditorModule::GetOpenedMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 101 · prototype

```
UDynamicMaterialModelBase * IDynamicMaterialEditorModule::GetOpenedMaterialModel(UWorld * InWorld) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881330"></a>

## IDynamicMaterialEditorModule::OpenMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 103 · prototype

```
void IDynamicMaterialEditorModule::OpenMaterialModel(UDynamicMaterialModelBase * InMaterialModel,UWorld * InWorld,bool bInInvokeTab) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881331"></a>

## IDynamicMaterialEditorModule::OpenMaterialObjectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 105 · prototype

```
void IDynamicMaterialEditorModule::OpenMaterialObjectProperty(const FDMObjectMaterialProperty & InObjectProperty,UWorld * InWorld,bool bInInvokeTab) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881332"></a>

## IDynamicMaterialEditorModule::OpenMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 107 · prototype

```
void IDynamicMaterialEditorModule::OpenMaterial(UDynamicMaterialInstance * InInstance,UWorld * InWorld,bool bInInvokeTab) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881333"></a>

## IDynamicMaterialEditorModule::OnActorSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 109 · prototype

```
void IDynamicMaterialEditorModule::OnActorSelected(AActor * InActor,UWorld * InWorld,bool bInInvokeTab) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881334"></a>

## IDynamicMaterialEditorModule::ClearDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 111 · prototype

```
void IDynamicMaterialEditorModule::ClearDynamicMaterialModel(UWorld * InWorld) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881335"></a>

## IDynamicMaterialEditorModule::GetWidgetLibrary

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/IDynamicMaterialEditorModule.h, строка 113 · prototype

```
IDMWidgetLibrary & IDynamicMaterialEditorModule::GetWidgetLibrary() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881336"></a>

## UDynamicMaterialInstanceFactory::UDynamicMaterialInstanceFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Material/DynamicMaterialInstanceFactory.h, строка 14 · prototype

```
UDynamicMaterialInstanceFactory::UDynamicMaterialInstanceFactory()
```

[Разбор связанной реализации](symbols-0879.md#sym-878383)

<a id="sym-881337"></a>

## UDynamicMaterialInstanceFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Material/DynamicMaterialInstanceFactory.h, строка 17 · prototype

```
UObject * UDynamicMaterialInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0879.md#sym-878384)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-881338"></a>

## UDynamicMaterialInstanceFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Material/DynamicMaterialInstanceFactory.h, строка 19 · prototype

```
FText UDynamicMaterialInstanceFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878385)

<a id="sym-881339"></a>

## UDynamicMaterialInstanceFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Material/DynamicMaterialInstanceFactory.h, строка 20 · prototype

```
FText UDynamicMaterialInstanceFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878386)

<a id="sym-881340"></a>

## FDMMaterialBuildState::FDMMaterialBuildState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 35 · prototype

```
FDMMaterialBuildState::FDMMaterialBuildState(UMaterial * InDynamicMaterial,UDynamicMaterialModel * InMaterialModel,bool bInDirtyAssets=true)
```

[Разбор связанной реализации](symbols-0879.md#sym-878411)

<a id="sym-881341"></a>

## FDMMaterialBuildState::GetDynamicMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 39 · prototype

```
UMaterial * FDMMaterialBuildState::GetDynamicMaterial() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878413)

<a id="sym-881342"></a>

## FDMMaterialBuildState::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 41 · prototype

```
UDynamicMaterialModel * FDMMaterialBuildState::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878414)

<a id="sym-881343"></a>

## FDMMaterialBuildState::GetCurrentMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 47 · prototype

```
const UDMMaterialProperty * FDMMaterialBuildState::GetCurrentMaterialProperty() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878415)

Комментарий исходника

```
The current material property being generated for.
May be null in the case of global values or global parameters.
```

<a id="sym-881344"></a>

## FDMMaterialBuildState::SetCurrentMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 49 · prototype

```
void FDMMaterialBuildState::SetCurrentMaterialProperty(const UDMMaterialProperty * InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878416)

<a id="sym-881345"></a>

## FDMMaterialBuildState::ShouldDirtyAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 52 · function

```
bool FDMMaterialBuildState::ShouldDirtyAssets() const
```

AST · строки 52–52

```
52 Возвращает bDirtyAssets
```

<a id="sym-881346"></a>

## FDMMaterialBuildState::IsIgnoringUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 55 · function

```
bool FDMMaterialBuildState::IsIgnoringUVs() const
```

AST · строки 55–55

```
55 Возвращает bIgnoreUVs
```

<a id="sym-881347"></a>

## FDMMaterialBuildState::SetIgnoreUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 57 · prototype

```
void FDMMaterialBuildState::SetIgnoreUVs()
```

[Разбор связанной реализации](symbols-0879.md#sym-878417)

<a id="sym-881348"></a>

## FDMMaterialBuildState::GetPreviewObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 60 · function

```
UObject * FDMMaterialBuildState::GetPreviewObject() const
```

AST · строки 60–60

```
60 Возвращает PreviewObject
```

<a id="sym-881349"></a>

## FDMMaterialBuildState::SetPreviewObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 62 · prototype

```
void FDMMaterialBuildState::SetPreviewObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878418)

<a id="sym-881350"></a>

## FDMMaterialBuildState::GetBuildUtils

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 65 · prototype

```
IDMMaterialBuildUtilsInterface & FDMMaterialBuildState::GetBuildUtils() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878419)

Комментарий исходника

```
A handy set of tools for creating material expressions.
```

<a id="sym-881351"></a>

## FDMMaterialBuildState::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 68 · prototype

```
FExpressionInput * FDMMaterialBuildState::GetMaterialProperty(EDMMaterialPropertyType InProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878420)

Комментарий исходника

```
Returns the FExpressionInput for the given material property on the material's editor only data.
```

<a id="sym-881352"></a>

## FDMMaterialBuildState::HasSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 71 · prototype

```
bool FDMMaterialBuildState::HasSlot(const UDMMaterialSlot * InSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878421)

Комментарий исходника

```
Slots
```

<a id="sym-881353"></a>

## FDMMaterialBuildState::GetSlotExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 73 · prototype

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetSlotExpressions(const UDMMaterialSlot * InSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878422)

<a id="sym-881354"></a>

## FDMMaterialBuildState::GetLastSlotExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 75 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastSlotExpression(const UDMMaterialSlot * InSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878423)

<a id="sym-881355"></a>

## FDMMaterialBuildState::AddSlotExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 77 · prototype

```
void FDMMaterialBuildState::AddSlotExpressions(const UDMMaterialSlot * InSlot,const TArray<UMaterialExpression * > & InSlotExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878424)

<a id="sym-881356"></a>

## FDMMaterialBuildState::HasSlotProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 79 · prototype

```
bool FDMMaterialBuildState::HasSlotProperties(const UDMMaterialSlot * InSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878425)

<a id="sym-881357"></a>

## FDMMaterialBuildState::AddSlotPropertyExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 81 · prototype

```
void FDMMaterialBuildState::AddSlotPropertyExpressions(const UDMMaterialSlot * InSlot,const TMap<EDMMaterialPropertyType,TArray<UMaterialExpression * >> & InSlotPropertyExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878426)

<a id="sym-881358"></a>

## FDMMaterialBuildState::GetSlotPropertyExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 84 · prototype

```
const TMap<EDMMaterialPropertyType,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetSlotPropertyExpressions(const UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878427)

<a id="sym-881359"></a>

## FDMMaterialBuildState::GetLastSlotPropertyExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 86 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastSlotPropertyExpression(const UDMMaterialSlot * InSlot,EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878428)

<a id="sym-881360"></a>

## FDMMaterialBuildState::GetSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 88 · prototype

```
TArray<const UDMMaterialSlot * > FDMMaterialBuildState::GetSlots() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878429)

<a id="sym-881361"></a>

## FDMMaterialBuildState::GetSlotMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 90 · prototype

```
const TMap<const UDMMaterialSlot *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetSlotMap() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878430)

<a id="sym-881362"></a>

## FDMMaterialBuildState::HasLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 93 · prototype

```
bool FDMMaterialBuildState::HasLayer(const UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878431)

Комментарий исходника

```
Layers
```

<a id="sym-881363"></a>

## FDMMaterialBuildState::GetLayerExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 95 · prototype

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetLayerExpressions(const UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878432)

<a id="sym-881364"></a>

## FDMMaterialBuildState::GetLastLayerExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 97 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastLayerExpression(const UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878433)

<a id="sym-881365"></a>

## FDMMaterialBuildState::AddLayerExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 99 · prototype

```
void FDMMaterialBuildState::AddLayerExpressions(const UDMMaterialLayerObject * InLayer,const TArray<UMaterialExpression * > & InLayerExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878434)

<a id="sym-881366"></a>

## FDMMaterialBuildState::GetLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 101 · prototype

```
TArray<const UDMMaterialLayerObject * > FDMMaterialBuildState::GetLayers() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878435)

<a id="sym-881367"></a>

## FDMMaterialBuildState::GetLayerMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 103 · prototype

```
const TMap<const UDMMaterialLayerObject *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetLayerMap() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878436)

<a id="sym-881368"></a>

## FDMMaterialBuildState::HasStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 106 · prototype

```
bool FDMMaterialBuildState::HasStage(const UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878437)

Комментарий исходника

```
Stages
```

<a id="sym-881369"></a>

## FDMMaterialBuildState::GetStageExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 108 · prototype

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetStageExpressions(const UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878438)

<a id="sym-881370"></a>

## FDMMaterialBuildState::GetLastStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 110 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastStageExpression(const UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878439)

<a id="sym-881371"></a>

## FDMMaterialBuildState::AddStageExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 112 · prototype

```
void FDMMaterialBuildState::AddStageExpressions(const UDMMaterialStage * InStage,const TArray<UMaterialExpression * > & InStageExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878440)

<a id="sym-881372"></a>

## FDMMaterialBuildState::GetStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 114 · prototype

```
TArray<const UDMMaterialStage * > FDMMaterialBuildState::GetStages() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878441)

<a id="sym-881373"></a>

## FDMMaterialBuildState::GetStageMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 116 · prototype

```
const TMap<const UDMMaterialStage *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetStageMap() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878442)

<a id="sym-881374"></a>

## FDMMaterialBuildState::HasStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 119 · prototype

```
bool FDMMaterialBuildState::HasStageSource(const UDMMaterialStageSource * InStageSource) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878443)

Комментарий исходника

```
Stage Sources
```

<a id="sym-881375"></a>

## FDMMaterialBuildState::GetStageSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 121 · prototype

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetStageSourceExpressions(const UDMMaterialStageSource * InStageSource) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878444)

<a id="sym-881376"></a>

## FDMMaterialBuildState::GetLastStageSourceExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 123 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastStageSourceExpression(const UDMMaterialStageSource * InStageSource) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878445)

<a id="sym-881377"></a>

## FDMMaterialBuildState::AddStageSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 125 · prototype

```
void FDMMaterialBuildState::AddStageSourceExpressions(const UDMMaterialStageSource * InStageSource,const TArray<UMaterialExpression * > & InStageSourceExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878446)

<a id="sym-881378"></a>

## FDMMaterialBuildState::GetStageSources

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 128 · prototype

```
TArray<const UDMMaterialStageSource * > FDMMaterialBuildState::GetStageSources() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878447)

<a id="sym-881379"></a>

## FDMMaterialBuildState::GetStageSourceMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 130 · prototype

```
const TMap<const UDMMaterialStageSource *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetStageSourceMap() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878448)

<a id="sym-881380"></a>

## FDMMaterialBuildState::HasValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 133 · prototype

```
bool FDMMaterialBuildState::HasValue(const UDMMaterialValue * InValue) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878449)

Комментарий исходника

```
Material Values
```

<a id="sym-881381"></a>

## FDMMaterialBuildState::GetValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 135 · prototype

```
const TArray<UMaterialExpression * > & FDMMaterialBuildState::GetValueExpressions(const UDMMaterialValue * InValue) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878450)

<a id="sym-881382"></a>

## FDMMaterialBuildState::GetLastValueExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 137 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetLastValueExpression(const UDMMaterialValue * InValue) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878451)

<a id="sym-881383"></a>

## FDMMaterialBuildState::AddValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 139 · prototype

```
void FDMMaterialBuildState::AddValueExpressions(const UDMMaterialValue * InValue,const TArray<UMaterialExpression * > & InValueExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878452)

<a id="sym-881384"></a>

## FDMMaterialBuildState::GetValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 141 · prototype

```
TArray<const UDMMaterialValue * > FDMMaterialBuildState::GetValues() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878453)

<a id="sym-881385"></a>

## FDMMaterialBuildState::GetValueMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 143 · prototype

```
const TMap<const UDMMaterialValue *,TArray<UMaterialExpression * >> & FDMMaterialBuildState::GetValueMap() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878454)

<a id="sym-881386"></a>

## FDMMaterialBuildState::AddOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 146 · prototype

```
void FDMMaterialBuildState::AddOtherExpressions(const TArray<UMaterialExpression * > & InOtherExpressions)
```

[Разбор связанной реализации](symbols-0879.md#sym-878455)

Комментарий исходника

```
Other
```

<a id="sym-881387"></a>

## FDMMaterialBuildState::GetOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 148 · prototype

```
const TSet<UMaterialExpression * > & FDMMaterialBuildState::GetOtherExpressions()
```

[Разбор связанной реализации](symbols-0879.md#sym-878456)

<a id="sym-881388"></a>

## FDMMaterialBuildState::GetGlobalExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 151 · prototype

```
UMaterialExpression * FDMMaterialBuildState::GetGlobalExpression(FName InName) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878457)

Комментарий исходника

```
Global Expressions
```

<a id="sym-881389"></a>

## FDMMaterialBuildState::SetGlobalExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 153 · prototype

```
void FDMMaterialBuildState::SetGlobalExpression(FName InName,UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-0879.md#sym-878458)

<a id="sym-881390"></a>

## FDMMaterialBuildState::BuildMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildState.h, строка 173 · prototype

```
void FDMMaterialBuildState::BuildMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878459)

<a id="sym-881391"></a>

## FDMMaterialBuildUtils::FDMMaterialBuildUtils

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 12 · prototype

```
FDMMaterialBuildUtils::FDMMaterialBuildUtils(FDMMaterialBuildState & InBuildState)
```

[Разбор связанной реализации](symbols-0879.md#sym-878460)

<a id="sym-881392"></a>

## FDMMaterialBuildUtils::CreateDefaultExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 15 · prototype

```
UMaterialExpression * FDMMaterialBuildUtils::CreateDefaultExpression() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878461)

Комментарий исходника

```
Creates a default expression outputing 0 on a single channel.
```

<a id="sym-881393"></a>

## FDMMaterialBuildUtils::CreateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 21 · prototype

```
UMaterialExpression * FDMMaterialBuildUtils::CreateExpression(TSubclassOf<UMaterialExpression> InExpressionClass,const FString & InComment,UObject * InAsset=nullptr) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878462)

Комментарий исходника

```
Create an expression with the comment as its description.
@param InAsset For things like texture nodes, will set the default value of that asset property.
```

<a id="sym-881394"></a>

## FDMMaterialBuildUtils::CreateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 27 · function

```
InExpressionClass * FDMMaterialBuildUtils::CreateExpression(const FString & InComment,UObject * InAsset=nullptr) const
```

AST · строки 27–30

```
29 Возвращает Cast<InExpressionClass>(CreateExpression(TSubclassOf<UMaterialExpression>(InExpressionClass::StaticClass()), InComment, InAsset))
```

<a id="sym-881395"></a>

## FDMMaterialBuildUtils::CreateExpressionParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 38 · prototype

```
UMaterialExpression * FDMMaterialBuildUtils::CreateExpressionParameter(TSubclassOf<UMaterialExpression> InExpressionClass,FName InParameterName,EDMMaterialParameterGroup InParameterGroup,const FString & InComment,UObject * InAsset=nullptr) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878463)

Комментарий исходника

```
Create a parameter expression with the comment as its description.
@param InParameterName The name of the parameter exposed in the material.
@param InParameterGroup Determines the type of group assigned to the parameter.
@param InAsset For things like texture nodes, will set the default value of that asset property.
```

<a id="sym-881396"></a>

## FDMMaterialBuildUtils::CreateExpressionParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 44 · function

```
InExpressionClass * FDMMaterialBuildUtils::CreateExpressionParameter(FName InParameterName,EDMMaterialParameterGroup InParameterGroup,const FString & InComment,UObject * InAsset=nullptr) const
```

AST · строки 44–47

```
46 Возвращает Cast<InExpressionClass>(CreateExpressionParameter(TSubclassOf<UMaterialExpression>(InExpressionClass::StaticClass()), InParameterName, InParameterGroup, InComment, InAsset))
```

<a id="sym-881397"></a>

## FDMMaterialBuildUtils::CreateExpressionInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 50 · prototype

```
TArray<UMaterialExpression * > FDMMaterialBuildUtils::CreateExpressionInputs(const TArray<FDMMaterialStageConnection> & InInputConnectionMap,int32 InStageSourceInputIdx,const TArray<UDMMaterialStageInput * > & InStageInputs,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878464)

Комментарий исходника

```
Creates a series of nodes that try to render every single input on different parts of the material.
```

<a id="sym-881398"></a>

## FDMMaterialBuildUtils::CreateExpressionInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 55 · prototype

```
TArray<UMaterialExpression * > FDMMaterialBuildUtils::CreateExpressionInput(UDMMaterialStageInput * InInput) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878465)

Комментарий исходника

```
Creates a series of nodes that display a single input.
```

<a id="sym-881399"></a>

## FDMMaterialBuildUtils::FindOutputForBitmask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 58 · prototype

```
int32 FDMMaterialBuildUtils::FindOutputForBitmask(UMaterialExpression * InExpression,int32 InOutputChannels) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878466)

Комментарий исходника

```
Searches the outputs of an expression to see if there is an appropriate output to match a requested channel mask. Returns INDEX_NONE on failure.
```

<a id="sym-881400"></a>

## FDMMaterialBuildUtils::CreateExpressionBitMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 61 · prototype

```
UMaterialExpressionComponentMask * FDMMaterialBuildUtils::CreateExpressionBitMask(UMaterialExpression * InExpression,int32 InOutputIndex,int32 InOutputChannels) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878467)

Комментарий исходника

```
Creates a mask expression with the given channels exposed.
```

<a id="sym-881401"></a>

## FDMMaterialBuildUtils::CreateExpressionAppend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 65 · prototype

```
UMaterialExpressionAppendVector * FDMMaterialBuildUtils::CreateExpressionAppend(UMaterialExpression * InExpressionA,int32 InOutputIndexA,UMaterialExpression * InExpressionB,int32 InOutputIndexB) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878468)

Комментарий исходника

```
Creates an append expression to combine vectors/scalars together to create larger vectors.
```

<a id="sym-881402"></a>

## FDMMaterialBuildUtils::UpdatePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMMaterialBuildUtils.h, строка 69 · prototype

```
void FDMMaterialBuildUtils::UpdatePreviewMaterial(UMaterialExpression * InLastExpression,int32 InOutputIndex,int32 InOutputChannel,int32 InSize) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878469)

Комментарий исходника

```
Updates the emissive channel of the give material to show the output of the given expression.
```

<a id="sym-881403"></a>

## IDMOnWizardCompleteCallback::~IDMOnWizardCompleteCallback

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 28 · prototype

```
IDMOnWizardCompleteCallback::~IDMOnWizardCompleteCallback()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881404"></a>

## IDMOnWizardCompleteCallback::GetPriority

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 30 · prototype

```
uint32 IDMOnWizardCompleteCallback::GetPriority() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881405"></a>

## IDMOnWizardCompleteCallback::OnModelCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 31 · prototype

```
void IDMOnWizardCompleteCallback::OnModelCreated(const FDMOnWizardCompleteCallbackParams & InParams)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881406"></a>

## IDMOnWizardCompleteCallback::operator <

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 33 · function

```
bool IDMOnWizardCompleteCallback::operator <(const IDMOnWizardCompleteCallback & InOther) const
```

AST · строки 33–36

```
35 Возвращает GetPriority() < InOther.GetPriority()
```

<a id="sym-881407"></a>

## FDMMaterialModelCreatedCallbackBase::FDMMaterialModelCreatedCallbackBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 42 · prototype

```
FDMMaterialModelCreatedCallbackBase::FDMMaterialModelCreatedCallbackBase(uint32 InPriority)
```

[Разбор связанной реализации](symbols-0879.md#sym-878491)

<a id="sym-881408"></a>

## FDMMaterialModelCreatedCallbackBase::~FDMMaterialModelCreatedCallbackBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 44 · prototype

```
FDMMaterialModelCreatedCallbackBase::~FDMMaterialModelCreatedCallbackBase()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881409"></a>

## FDMMaterialModelCreatedCallbackBase::GetPriority

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 47 · prototype

```
uint32 FDMMaterialModelCreatedCallbackBase::GetPriority() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878492)

Комментарий исходника

```
~ Begin IDMMaterialModelCreatedCallback
```

<a id="sym-881410"></a>

## FDMMaterialModelCreatedCallbackDelegate::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 57 · prototype

```
FDMMaterialModelCreatedCallbackDelegate::DECLARE_DELEGATE_OneParam(FOnModelCreated,const FDMOnWizardCompleteCallbackParams &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModelCreated,const FDMOnWizardCompleteCallbackParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-881411"></a>

## FDMMaterialModelCreatedCallbackDelegate::~FDMMaterialModelCreatedCallbackDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 61 · prototype

```
FDMMaterialModelCreatedCallbackDelegate::~FDMMaterialModelCreatedCallbackDelegate()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881412"></a>

## FDMMaterialModelCreatedCallbackDelegate::OnModelCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DMOnWizardCompleteCallback.h, строка 64 · prototype

```
void FDMMaterialModelCreatedCallbackDelegate::OnModelCreated(const FDMOnWizardCompleteCallbackParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878494)

Комментарий исходника

```
~ Begin IDMMaterialModelCreatedCallback
```

<a id="sym-881413"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnMaterialBuilt,UDynamicMaterialModelBase *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnMaterialBuilt,UDynamicMaterialModelBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-881414"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnValueListUpdated,UDynamicMaterialModelBase *)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnValueListUpdated,UDynamicMaterialModelBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-881415"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnSlotListUpdated,UDynamicMaterialModelBase *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnSlotListUpdated,UDynamicMaterialModelBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-881416"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 37 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnPropertyUpdated,UDynamicMaterialModelBase *)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnPropertyUpdated,UDynamicMaterialModelBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-881417"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 205 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialModelBase * InModelBase)
```

[Разбор связанной реализации](symbols-0879.md#sym-878499)

<a id="sym-881418"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 206 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TWeakObjectPtr<UDynamicMaterialModelBase> & InModelBaseWeak)
```

[Разбор связанной реализации](symbols-0879.md#sym-878500)

<a id="sym-881419"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 207 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialModel * InModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878501)

<a id="sym-881420"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 208 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TWeakObjectPtr<UDynamicMaterialModel> & InModelWeak)
```

[Разбор связанной реализации](symbols-0879.md#sym-878502)

<a id="sym-881421"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 209 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(const TScriptInterface<IDynamicMaterialModelEditorOnlyDataInterface> & InInterface)
```

[Разбор связанной реализации](symbols-0879.md#sym-878503)

<a id="sym-881422"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 210 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(IDynamicMaterialModelEditorOnlyDataInterface * InInterface)
```

[Разбор связанной реализации](symbols-0879.md#sym-878504)

<a id="sym-881423"></a>

## UDynamicMaterialModelEditorOnlyData::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 211 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDynamicMaterialModelEditorOnlyData::Get(UDynamicMaterialInstance * InInstance)
```

[Разбор связанной реализации](symbols-0879.md#sym-878505)

<a id="sym-881424"></a>

## UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 213 · prototype

```
UDynamicMaterialModelEditorOnlyData::UDynamicMaterialModelEditorOnlyData()
```

[Разбор связанной реализации](symbols-0879.md#sym-878506)

<a id="sym-881425"></a>

## UDynamicMaterialModelEditorOnlyData::Initialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 215 · prototype

```
void UDynamicMaterialModelEditorOnlyData::Initialize()
```

[Разбор связанной реализации](symbols-0879.md#sym-878514)

<a id="sym-881426"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 218 · function

```
UDynamicMaterialModel * UDynamicMaterialModelEditorOnlyData::GetMaterialModel() const
```

AST · строки 218–218

```
218 Возвращает MaterialModel
```

<a id="sym-881427"></a>

## UDynamicMaterialModelEditorOnlyData::GetGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 221 · prototype

```
UMaterial * UDynamicMaterialModelEditorOnlyData::GetGeneratedMaterial() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878515)

<a id="sym-881428"></a>

## UDynamicMaterialModelEditorOnlyData::GetState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 224 · function

```
EDMState UDynamicMaterialModelEditorOnlyData::GetState() const
```

AST · строки 224–224

```
224 Возвращает State
```

<a id="sym-881429"></a>

## UDynamicMaterialModelEditorOnlyData::GetDomain

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 227 · function

```
TEnumAsByte<EMaterialDomain> UDynamicMaterialModelEditorOnlyData::GetDomain() const
```

AST · строки 227–227

```
227 Возвращает Domain
```

<a id="sym-881430"></a>

## UDynamicMaterialModelEditorOnlyData::SetDomain

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 230 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetDomain(TEnumAsByte<EMaterialDomain> InDomain)
```

[Разбор связанной реализации](symbols-0879.md#sym-878537)

<a id="sym-881431"></a>

## UDynamicMaterialModelEditorOnlyData::GetBlendMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 233 · function

```
TEnumAsByte<EBlendMode> UDynamicMaterialModelEditorOnlyData::GetBlendMode() const
```

AST · строки 233–233

```
233 Возвращает BlendMode
```

<a id="sym-881432"></a>

## UDynamicMaterialModelEditorOnlyData::SetBlendMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 236 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetBlendMode(TEnumAsByte<EBlendMode> InBlendMode)
```

[Разбор связанной реализации](symbols-0879.md#sym-878538)

<a id="sym-881433"></a>

## UDynamicMaterialModelEditorOnlyData::GetShadingModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 239 · function

```
EDMMaterialShadingModel UDynamicMaterialModelEditorOnlyData::GetShadingModel() const
```

AST · строки 239–239

```
239 Возвращает ShadingModel
```

<a id="sym-881434"></a>

## UDynamicMaterialModelEditorOnlyData::SetShadingModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 242 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetShadingModel(EDMMaterialShadingModel InShadingModel)
```

[Разбор связанной реализации](symbols-0879.md#sym-878539)

<a id="sym-881435"></a>

## UDynamicMaterialModelEditorOnlyData::GetUsageFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 245 · prototype

```
EDMMaterialFlagsUsage UDynamicMaterialModelEditorOnlyData::GetUsageFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878540)

<a id="sym-881436"></a>

## UDynamicMaterialModelEditorOnlyData::HasUsageFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 248 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasUsageFlag(EDMMaterialFlagsUsage InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878541)

<a id="sym-881437"></a>

## UDynamicMaterialModelEditorOnlyData::SetUsageFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 251 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetUsageFlag(EDMMaterialFlagsUsage InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878542)

<a id="sym-881438"></a>

## UDynamicMaterialModelEditorOnlyData::GetGeneralFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 254 · prototype

```
EDMMaterialFlagsGeneral UDynamicMaterialModelEditorOnlyData::GetGeneralFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878543)

<a id="sym-881439"></a>

## UDynamicMaterialModelEditorOnlyData::HasGeneralFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 257 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasGeneralFlag(EDMMaterialFlagsGeneral InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878544)

<a id="sym-881440"></a>

## UDynamicMaterialModelEditorOnlyData::SetGeneralFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 260 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetGeneralFlag(EDMMaterialFlagsGeneral InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878545)

<a id="sym-881441"></a>

## UDynamicMaterialModelEditorOnlyData::GetLightingFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 263 · prototype

```
EDMMaterialFlagsLighting UDynamicMaterialModelEditorOnlyData::GetLightingFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878546)

<a id="sym-881442"></a>

## UDynamicMaterialModelEditorOnlyData::HasLightingFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 266 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasLightingFlag(EDMMaterialFlagsLighting InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878547)

<a id="sym-881443"></a>

## UDynamicMaterialModelEditorOnlyData::SetLightingFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 269 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetLightingFlag(EDMMaterialFlagsLighting InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878548)

<a id="sym-881444"></a>

## UDynamicMaterialModelEditorOnlyData::GetTranslucencyFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 272 · prototype

```
EDMMaterialFlagsTranslucency UDynamicMaterialModelEditorOnlyData::GetTranslucencyFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878549)

<a id="sym-881445"></a>

## UDynamicMaterialModelEditorOnlyData::HasTranslucencyFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 275 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasTranslucencyFlag(EDMMaterialFlagsTranslucency InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878550)

<a id="sym-881446"></a>

## UDynamicMaterialModelEditorOnlyData::SetTranslucencyFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 278 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetTranslucencyFlag(EDMMaterialFlagsTranslucency InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878551)

<a id="sym-881447"></a>

## UDynamicMaterialModelEditorOnlyData::GetMotionFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 281 · prototype

```
EDMMaterialFlagsMotion UDynamicMaterialModelEditorOnlyData::GetMotionFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878552)

<a id="sym-881448"></a>

## UDynamicMaterialModelEditorOnlyData::HasMotionFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 284 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasMotionFlag(EDMMaterialFlagsMotion InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878553)

<a id="sym-881449"></a>

## UDynamicMaterialModelEditorOnlyData::SetMotionFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 287 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetMotionFlag(EDMMaterialFlagsMotion InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878554)

<a id="sym-881450"></a>

## UDynamicMaterialModelEditorOnlyData::GetForwardRendererFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 290 · prototype

```
EDMMaterialFlagsForwardRenderer UDynamicMaterialModelEditorOnlyData::GetForwardRendererFlags() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878555)

<a id="sym-881451"></a>

## UDynamicMaterialModelEditorOnlyData::HasForwardRendererFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 293 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasForwardRendererFlag(EDMMaterialFlagsForwardRenderer InFlag) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878556)

<a id="sym-881452"></a>

## UDynamicMaterialModelEditorOnlyData::SetForwardRendererFlag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 296 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::SetForwardRendererFlag(EDMMaterialFlagsForwardRenderer InFlag,bool bInSet)
```

[Разбор связанной реализации](symbols-0879.md#sym-878557)

<a id="sym-881453"></a>

## UDynamicMaterialModelEditorOnlyData::GetOpacityMaskClipValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 299 · prototype

```
float UDynamicMaterialModelEditorOnlyData::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878558)

<a id="sym-881454"></a>

## UDynamicMaterialModelEditorOnlyData::SetOpacityMaskClipValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 302 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetOpacityMaskClipValue(float InClipValue)
```

[Разбор связанной реализации](symbols-0879.md#sym-878559)

<a id="sym-881455"></a>

## UDynamicMaterialModelEditorOnlyData::GetDisplacementCenter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 305 · prototype

```
float UDynamicMaterialModelEditorOnlyData::GetDisplacementCenter() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878570)

<a id="sym-881456"></a>

## UDynamicMaterialModelEditorOnlyData::SetDisplacementCenter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 308 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetDisplacementCenter(float InCenter)
```

[Разбор связанной реализации](symbols-0879.md#sym-878571)

<a id="sym-881457"></a>

## UDynamicMaterialModelEditorOnlyData::GetDisplacementMagnitude

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 311 · prototype

```
float UDynamicMaterialModelEditorOnlyData::GetDisplacementMagnitude() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878572)

<a id="sym-881458"></a>

## UDynamicMaterialModelEditorOnlyData::SetDisplacementMagnitude

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 314 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetDisplacementMagnitude(float InMagnitude)
```

[Разбор связанной реализации](symbols-0879.md#sym-878573)

<a id="sym-881459"></a>

## UDynamicMaterialModelEditorOnlyData::SetChannelListPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 317 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetChannelListPreset(FName InPresetName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878527)

<a id="sym-881460"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialStats

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 320 · prototype

```
const FMaterialStatistics & UDynamicMaterialModelEditorOnlyData::GetMaterialStats() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878529)

<a id="sym-881461"></a>

## UDynamicMaterialModelEditorOnlyData::OpenMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 323 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OpenMaterialEditor() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878574)

<a id="sym-881462"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 326 · prototype

```
TMap<EDMMaterialPropertyType,UDMMaterialProperty * > UDynamicMaterialModelEditorOnlyData::GetMaterialProperties() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878575)

<a id="sym-881463"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 329 · prototype

```
UDMMaterialProperty * UDynamicMaterialModelEditorOnlyData::GetMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878577)

<a id="sym-881464"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 332 · function

```
const TArray<UDMMaterialSlot * > & UDynamicMaterialModelEditorOnlyData::GetSlots() const
```

Границы Ctags · строки 332–332

```
332 Возвращает Slots
```

<a id="sym-881465"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 336 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlot(int32 Index) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878578)

Комментарий исходника

```
Gets slot by index. Highly recommended to use GetSlotForMaterialProperty(PropertyType).
```

<a id="sym-881466"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 339 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlotForMaterialProperty(EDMMaterialPropertyType InType) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878579)

<a id="sym-881467"></a>

## UDynamicMaterialModelEditorOnlyData::GetSlotForEnabledMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 343 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType InType) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878580)

Комментарий исходника

```
Same as the above method, but will only return the slot if the material property is enabled.
```

<a id="sym-881468"></a>

## UDynamicMaterialModelEditorOnlyData::AddSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 347 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::AddSlot()
```

[Разбор связанной реализации](symbols-0879.md#sym-878581)

Комментарий исходника

```
Adds the next available slot. Highly recommended to use AddSlotForMaterialProperty(PropertyType).
```

<a id="sym-881469"></a>

## UDynamicMaterialModelEditorOnlyData::AddSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 350 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::AddSlotForMaterialProperty(EDMMaterialPropertyType InType)
```

[Разбор связанной реализации](symbols-0879.md#sym-878583)

<a id="sym-881470"></a>

## UDynamicMaterialModelEditorOnlyData::RemoveSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 354 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::RemoveSlot(int32 Index)
```

[Разбор связанной реализации](symbols-0879.md#sym-878584)

Комментарий исходника

```
Removes the next slot by index. Highly recommended to use RemoveSlotForMaterialProperty(PropertyType).
```

<a id="sym-881471"></a>

## UDynamicMaterialModelEditorOnlyData::RemoveSlotForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 357 · prototype

```
UDMMaterialSlot * UDynamicMaterialModelEditorOnlyData::RemoveSlotForMaterialProperty(EDMMaterialPropertyType InType)
```

[Разбор связанной реализации](symbols-0879.md#sym-878585)

<a id="sym-881472"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialPropertiesForSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 360 · prototype

```
TArray<EDMMaterialPropertyType> UDynamicMaterialModelEditorOnlyData::GetMaterialPropertiesForSlot(const UDMMaterialSlot * InSlot) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878586)

<a id="sym-881473"></a>

## UDynamicMaterialModelEditorOnlyData::AssignMaterialPropertyToSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 363 · prototype

```
void UDynamicMaterialModelEditorOnlyData::AssignMaterialPropertyToSlot(EDMMaterialPropertyType InProperty,UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878587)

<a id="sym-881474"></a>

## UDynamicMaterialModelEditorOnlyData::UnassignMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 366 · prototype

```
void UDynamicMaterialModelEditorOnlyData::UnassignMaterialProperty(EDMMaterialPropertyType InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878588)

<a id="sym-881475"></a>

## UDynamicMaterialModelEditorOnlyData::HasBuildBeenRequested

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 369 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::HasBuildBeenRequested() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878589)

<a id="sym-881476"></a>

## UDynamicMaterialModelEditorOnlyData::GetOnMaterialBuiltDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 371 · function

```
FDMOnMaterialBuilt::RegistrationType & UDynamicMaterialModelEditorOnlyData::GetOnMaterialBuiltDelegate()
```

Границы Ctags · строки 371–371

```
371 Возвращает OnMaterialBuiltDelegate
```

<a id="sym-881477"></a>

## UDynamicMaterialModelEditorOnlyData::GetOnValueListUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 372 · function

```
FDMOnValueListUpdated::RegistrationType & UDynamicMaterialModelEditorOnlyData::GetOnValueListUpdateDelegate()
```

Границы Ctags · строки 372–372

```
372 Возвращает OnValueListUpdateDelegate
```

<a id="sym-881478"></a>

## UDynamicMaterialModelEditorOnlyData::GetOnSlotListUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 373 · function

```
FDMOnSlotListUpdated::RegistrationType & UDynamicMaterialModelEditorOnlyData::GetOnSlotListUpdateDelegate()
```

Границы Ctags · строки 373–373

```
373 Возвращает OnSlotListUpdateDelegate
```

<a id="sym-881479"></a>

## UDynamicMaterialModelEditorOnlyData::GetOnPropertyUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 374 · function

```
FDMOnPropertyUpdated::RegistrationType & UDynamicMaterialModelEditorOnlyData::GetOnPropertyUpdateDelegate()
```

Границы Ctags · строки 374–374

```
374 Возвращает OnPropertyUpdateDelegate
```

<a id="sym-881480"></a>

## UDynamicMaterialModelEditorOnlyData::OnPropertyUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 376 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnPropertyUpdate(UDMMaterialProperty * InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878523)

<a id="sym-881481"></a>

## UDynamicMaterialModelEditorOnlyData::CreateBuildState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 378 · prototype

```
TSharedRef<FDMMaterialBuildState> UDynamicMaterialModelEditorOnlyData::CreateBuildState(UMaterial * InMaterialToBuild,bool bInDirtyAssets=true) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878524)

<a id="sym-881482"></a>

## UDynamicMaterialModelEditorOnlyData::NeedsWizard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 380 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::NeedsWizard() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878525)

<a id="sym-881483"></a>

## UDynamicMaterialModelEditorOnlyData::OnWizardComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 382 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnWizardComplete()
```

[Разбор связанной реализации](symbols-0879.md#sym-878526)

<a id="sym-881484"></a>

## UDynamicMaterialModelEditorOnlyData::SaveEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 384 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SaveEditor()
```

[Разбор связанной реализации](symbols-0879.md#sym-878599)

<a id="sym-881485"></a>

## UDynamicMaterialModelEditorOnlyData::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 387 · prototype

```
void UDynamicMaterialModelEditorOnlyData::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0879.md#sym-878590)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-881486"></a>

## UDynamicMaterialModelEditorOnlyData::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 391 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostLoad()
```

[Разбор связанной реализации](symbols-0879.md#sym-878591)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-881487"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 392 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostEditUndo()
```

[Разбор связанной реализации](symbols-0879.md#sym-878592)

<a id="sym-881488"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 393 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostEditImport()
```

[Разбор связанной реализации](symbols-0879.md#sym-878593)

<a id="sym-881489"></a>

## UDynamicMaterialModelEditorOnlyData::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 394 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0879.md#sym-878594)

<a id="sym-881490"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditChangeChainProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 395 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0879.md#sym-878595)

<a id="sym-881491"></a>

## UDynamicMaterialModelEditorOnlyData::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 396 · prototype

```
void UDynamicMaterialModelEditorOnlyData::Serialize(FArchive & InAr)
```

[Разбор связанной реализации](symbols-0879.md#sym-878596)

<a id="sym-881492"></a>

## UDynamicMaterialModelEditorOnlyData::DoBuild_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 400 · prototype

```
void UDynamicMaterialModelEditorOnlyData::DoBuild_Implementation(bool bInDirtyAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878534)

Комментарий исходника

```
~ Begin IDMBuildable
```

<a id="sym-881493"></a>

## UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 404 · prototype

```
void UDynamicMaterialModelEditorOnlyData::PostEditorDuplicate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878606)

Комментарий исходника

```
~ Begin IDynamicMaterialModelEditorOnlyDataInterface
```

<a id="sym-881494"></a>

## UDynamicMaterialModelEditorOnlyData::RequestMaterialBuild

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 405 · prototype

```
void UDynamicMaterialModelEditorOnlyData::RequestMaterialBuild(EDMBuildRequestType InRequestType=EDMBuildRequestType::Preview)
```

[Разбор связанной реализации](symbols-0879.md#sym-878521)

<a id="sym-881495"></a>

## UDynamicMaterialModelEditorOnlyData::OnValueListUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 406 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnValueListUpdate()
```

[Разбор связанной реализации](symbols-0879.md#sym-878522)

<a id="sym-881496"></a>

## UDynamicMaterialModelEditorOnlyData::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 407 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnValueUpdated(UDMMaterialValue * InValue,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0879.md#sym-878597)

<a id="sym-881497"></a>

## UDynamicMaterialModelEditorOnlyData::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 408 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnTextureUVUpdated(UDMTextureUV * InTextureUV)
```

[Разбор связанной реализации](symbols-0879.md#sym-878598)

<a id="sym-881498"></a>

## UDynamicMaterialModelEditorOnlyData::CreateBuildStateInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 409 · prototype

```
TSharedRef<IDMMaterialBuildStateInterface> UDynamicMaterialModelEditorOnlyData::CreateBuildStateInterface(UMaterial * InMaterialToBuild) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878531)

<a id="sym-881499"></a>

## UDynamicMaterialModelEditorOnlyData::SetPropertyComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 410 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetPropertyComponent(EDMMaterialPropertyType InPropertyType,FName InComponentName,UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0879.md#sym-878532)

<a id="sym-881500"></a>

## UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 411 · prototype

```
UDMMaterialComponent * UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath(FDMComponentPath & InPath) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878533)

<a id="sym-881501"></a>

## UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 412 · prototype

```
UDMMaterialComponent * UDynamicMaterialModelEditorOnlyData::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878530)

<a id="sym-881502"></a>

## UDynamicMaterialModelEditorOnlyData::GetHasPixelAnimation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 421 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::GetHasPixelAnimation() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878560)

<a id="sym-881503"></a>

## UDynamicMaterialModelEditorOnlyData::SetHasPixelAnimation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 425 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetHasPixelAnimation(bool bInHasAnimation)
```

[Разбор связанной реализации](symbols-0879.md#sym-878561)

<a id="sym-881504"></a>

## UDynamicMaterialModelEditorOnlyData::GetIsTwoSided

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 429 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::GetIsTwoSided() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878562)

<a id="sym-881505"></a>

## UDynamicMaterialModelEditorOnlyData::SetIsTwoSided

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 433 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetIsTwoSided(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0879.md#sym-878563)

<a id="sym-881506"></a>

## UDynamicMaterialModelEditorOnlyData::IsOutputTranslucentVelocityEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 437 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::IsOutputTranslucentVelocityEnabled() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878564)

<a id="sym-881507"></a>

## UDynamicMaterialModelEditorOnlyData::SetOutputTranslucentVelocityEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 441 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetOutputTranslucentVelocityEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0879.md#sym-878565)

<a id="sym-881508"></a>

## UDynamicMaterialModelEditorOnlyData::IsNaniteTessellationEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 445 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::IsNaniteTessellationEnabled() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878566)

<a id="sym-881509"></a>

## UDynamicMaterialModelEditorOnlyData::SetNaniteTessellationEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 449 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetNaniteTessellationEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0879.md#sym-878567)

<a id="sym-881510"></a>

## UDynamicMaterialModelEditorOnlyData::IsResponsiveAAEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 453 · prototype

```
bool UDynamicMaterialModelEditorOnlyData::IsResponsiveAAEnabled() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878568)

<a id="sym-881511"></a>

## UDynamicMaterialModelEditorOnlyData::SetResponsiveAAEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 457 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetResponsiveAAEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0879.md#sym-878569)

<a id="sym-881512"></a>

## UDynamicMaterialModelEditorOnlyData::CreateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 605 · prototype

```
void UDynamicMaterialModelEditorOnlyData::CreateMaterial()
```

[Разбор связанной реализации](symbols-0879.md#sym-878516)

<a id="sym-881513"></a>

## UDynamicMaterialModelEditorOnlyData::BuildMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 608 · prototype

```
void UDynamicMaterialModelEditorOnlyData::BuildMaterial(bool bInDirtyAssets)
```

[Разбор связанной реализации](symbols-0879.md#sym-878517)

<a id="sym-881514"></a>

## UDynamicMaterialModelEditorOnlyData::SetMaterialFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 610 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SetMaterialFlags(UMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-0879.md#sym-878520)

<a id="sym-881515"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialAssetPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 612 · prototype

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialAssetPath() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878600)

<a id="sym-881516"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialAssetName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 613 · prototype

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialAssetName() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878601)

<a id="sym-881517"></a>

## UDynamicMaterialModelEditorOnlyData::GetMaterialPackageName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 614 · prototype

```
FString UDynamicMaterialModelEditorOnlyData::GetMaterialPackageName(const FString & InMaterialBaseName) const
```

[Разбор связанной реализации](symbols-0879.md#sym-878602)

<a id="sym-881518"></a>

## UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 616 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnSlotConnectorsUpdated(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0879.md#sym-878603)

<a id="sym-881519"></a>

## UDynamicMaterialModelEditorOnlyData::SwapSlotMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 619 · prototype

```
void UDynamicMaterialModelEditorOnlyData::SwapSlotMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

[Разбор связанной реализации](symbols-0879.md#sym-878535)

Комментарий исходника

```
Swaps the material properties from one slot to another, unless both slots exist and/or are the same.
```

<a id="sym-881520"></a>

## UDynamicMaterialModelEditorOnlyData::EnsureSwapSlotMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 625 · prototype

```
void UDynamicMaterialModelEditorOnlyData::EnsureSwapSlotMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

[Разбор связанной реализации](symbols-0879.md#sym-878536)

Комментарий исходника

```
Swaps the material properties from one slot to another, unless both slots exist and/or are the same. 
Ensuring that the To Property exists.
```

<a id="sym-881521"></a>

## UDynamicMaterialModelEditorOnlyData::AssignPropertyAlphaValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 627 · prototype

```
void UDynamicMaterialModelEditorOnlyData::AssignPropertyAlphaValues()
```

[Разбор связанной реализации](symbols-0879.md#sym-878508)

<a id="sym-881522"></a>

## UDynamicMaterialModelEditorOnlyData::OnDomainChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 629 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnDomainChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878509)

<a id="sym-881523"></a>

## UDynamicMaterialModelEditorOnlyData::OnBlendModeChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 630 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnBlendModeChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878510)

<a id="sym-881524"></a>

## UDynamicMaterialModelEditorOnlyData::OnShadingModelChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 631 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnShadingModelChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878511)

<a id="sym-881525"></a>

## UDynamicMaterialModelEditorOnlyData::OnMaterialFlagChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 632 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnMaterialFlagChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878512)

<a id="sym-881526"></a>

## UDynamicMaterialModelEditorOnlyData::OnMaterialSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 633 · prototype

```
void UDynamicMaterialModelEditorOnlyData::OnMaterialSettingsChanged()
```

[Разбор связанной реализации](symbols-0879.md#sym-878513)

<a id="sym-881527"></a>

## UDynamicMaterialModelEditorOnlyData::ReinitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 636 · prototype

```
void UDynamicMaterialModelEditorOnlyData::ReinitComponents()
```

[Разбор связанной реализации](symbols-0879.md#sym-878604)

Комментарий исходника

```
~ Begin IDynamicMaterialModelEditorOnlyDataInterface
```

<a id="sym-881528"></a>

## UDynamicMaterialModelEditorOnlyData::ConvertDeprecatedVarsToFlags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 643 · prototype

```
void UDynamicMaterialModelEditorOnlyData::ConvertDeprecatedVarsToFlags()
```

[Разбор связанной реализации](symbols-0879.md#sym-878605)

<a id="sym-881529"></a>

## UDynamicMaterialModelEditorOnlyData::IsNaniteEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Model/DynamicMaterialModelEditorOnlyData.h, строка 667 · function

```
bool UDynamicMaterialModelEditorOnlyData::IsNaniteEnabled() const
```

AST · строки 667–670

```
669 Возвращает UsageFlags & EDMMaterialFlagsUsage::DMMFU_Nanite
```

<a id="sym-881530"></a>

## UDMMenuContext::CreateEmpty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 29 · prototype

```
UDMMenuContext * UDMMenuContext::CreateEmpty()
```

[Разбор связанной реализации](symbols-0879.md#sym-878792)

<a id="sym-881531"></a>

## UDMMenuContext::CreateEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 31 · prototype

```
UDMMenuContext * UDMMenuContext::CreateEditor(const TWeakPtr<SDMMaterialEditor> & InEditorWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878793)

<a id="sym-881532"></a>

## UDMMenuContext::CreateLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 33 · prototype

```
UDMMenuContext * UDMMenuContext::CreateLayer(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,UDMMaterialLayerObject * InLayerObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878794)

<a id="sym-881533"></a>

## UDMMenuContext::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 35 · prototype

```
UDMMenuContext * UDMMenuContext::CreateStage(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878795)

<a id="sym-881534"></a>

## UDMMenuContext::GenerateContextMenuDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 37 · prototype

```
UToolMenu * UDMMenuContext::GenerateContextMenuDefault(const FName InMenuName)
```

[Разбор связанной реализации](symbols-0879.md#sym-878796)

<a id="sym-881535"></a>

## UDMMenuContext::GenerateContextMenuEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 39 · prototype

```
UToolMenu * UDMMenuContext::GenerateContextMenuEditor(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878797)

<a id="sym-881536"></a>

## UDMMenuContext::GenerateContextMenuLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 41 · prototype

```
UToolMenu * UDMMenuContext::GenerateContextMenuLayer(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,UDMMaterialLayerObject * InLayerObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878798)

<a id="sym-881537"></a>

## UDMMenuContext::GenerateContextMenuStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 44 · prototype

```
UToolMenu * UDMMenuContext::GenerateContextMenuStage(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget)
```

[Разбор связанной реализации](symbols-0879.md#sym-878799)

<a id="sym-881538"></a>

## UDMMenuContext::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 47 · function

```
const TSharedPtr<SDMMaterialEditor> UDMMenuContext::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-881539"></a>

## UDMMenuContext::GetStageWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 49 · function

```
const TSharedPtr<SDMMaterialStage> UDMMenuContext::GetStageWidget() const
```

Возвращает результат StageWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает StageWidgetWeak.Pin()
```

<a id="sym-881540"></a>

## UDMMenuContext::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 51 · prototype

```
UDMMaterialSlot * UDMMenuContext::GetSlot() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878800)

<a id="sym-881541"></a>

## UDMMenuContext::GetPreviewModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 53 · prototype

```
UDynamicMaterialModelBase * UDMMenuContext::GetPreviewModelBase() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878801)

<a id="sym-881542"></a>

## UDMMenuContext::GetPreviewModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 55 · prototype

```
UDynamicMaterialModel * UDMMenuContext::GetPreviewModel() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878802)

<a id="sym-881543"></a>

## UDMMenuContext::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 57 · prototype

```
UDMMaterialStage * UDMMenuContext::GetStage() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878803)

<a id="sym-881544"></a>

## UDMMenuContext::GetStageSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 59 · prototype

```
UDMMaterialStageSource * UDMMenuContext::GetStageSource() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878804)

<a id="sym-881545"></a>

## UDMMenuContext::GetStageSourceAsBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 61 · prototype

```
UDMMaterialStageBlend * UDMMenuContext::GetStageSourceAsBlend() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878805)

<a id="sym-881546"></a>

## UDMMenuContext::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 63 · prototype

```
UDMMaterialLayerObject * UDMMenuContext::GetLayer() const
```

[Разбор связанной реализации](symbols-0879.md#sym-878806)

<a id="sym-881547"></a>

## UDMMenuContext::Create

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 70 · prototype

```
UDMMenuContext * UDMMenuContext::Create(const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget,UDMMaterialLayerObject * InLayerObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878790)

<a id="sym-881548"></a>

## UDMMenuContext::GenerateContextMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Menus/DMMenuContext.h, строка 73 · prototype

```
UToolMenu * UDMMenuContext::GenerateContextMenu(const FName InMenuName,const TWeakPtr<SDMMaterialEditor> & InEditorWidget,const TWeakPtr<SDMMaterialStage> & InStageWidget,UDMMaterialLayerObject * InLayerObject)
```

[Разбор связанной реализации](symbols-0879.md#sym-878791)

<a id="sym-881549"></a>

## FDMComponentPropertyRowGenerator::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 22 · prototype

```
const TSharedRef<FDMComponentPropertyRowGenerator> & FDMComponentPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878836)

<a id="sym-881550"></a>

## FDMComponentPropertyRowGenerator::~FDMComponentPropertyRowGenerator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 24 · prototype

```
FDMComponentPropertyRowGenerator::~FDMComponentPropertyRowGenerator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881551"></a>

## FDMComponentPropertyRowGenerator::AddComponentProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 33 · prototype

```
void FDMComponentPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878837)

Комментарий исходника

```
Generate properties for the given component.
@param InComponentEditorWidget The edit widget generating the properties.
@param InComponent The component being edited.
@param InOutPropertyRows The generated rows.
@param InOutProcessedObjects The already processed objects - add to this to avoid possible recursive generation.
```

<a id="sym-881552"></a>

## FDMComponentPropertyRowGenerator::AddPropertyEditRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 39 · prototype

```
void FDMComponentPropertyRowGenerator::AddPropertyEditRows(FDMComponentPropertyRowGeneratorParams & InParams,const FName & InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878838)

Комментарий исходника

```
Add the rows needed for a specific property.
@param InProperty The name of the property.
```

<a id="sym-881553"></a>

## FDMComponentPropertyRowGenerator::AddPropertyEditRows

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 47 · prototype

```
void FDMComponentPropertyRowGenerator::AddPropertyEditRows(FDMComponentPropertyRowGeneratorParams & InParams,FProperty * InProperty,void * InMemoryPtr)
```

[Разбор связанной реализации](symbols-0879.md#sym-878839)

Комментарий исходника

```
Adds the rows needed for a specific property.
@param InProperty The FProperty for this property.
@param InMemoryPtr The pointer to the property's value in memory
```

<a id="sym-881554"></a>

## FDMComponentPropertyRowGenerator::AllowKeyframeButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 50 · prototype

```
bool FDMComponentPropertyRowGenerator::AllowKeyframeButton(UDMMaterialComponent * InComponent,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0879.md#sym-878840)

<a id="sym-881555"></a>

## FDMComponentPropertyRowGenerator::IsDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/PropertyGenerators/DMComponentPropertyRowGenerator.h, строка 54 · prototype

```
bool FDMComponentPropertyRowGenerator::IsDynamic(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0879.md#sym-878841)

Комментарий исходника

```
Returns true if the component edit widget is editing a Material Designer Dynamic.
```

<a id="sym-881556"></a>

## IDMWidgetLibrary::~IDMWidgetLibrary

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Utils/IDMWidgetLibrary.h, строка 29 · prototype

```
IDMWidgetLibrary::~IDMWidgetLibrary()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881557"></a>

## IDMWidgetLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Utils/IDMWidgetLibrary.h, строка 31 · prototype

```
IDMWidgetLibrary & IDMWidgetLibrary::Get()
```

[Разбор связанной реализации](symbols-0879.md#sym-878934)

<a id="sym-881558"></a>

## IDMWidgetLibrary::GetPropertyHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/UI/Utils/IDMWidgetLibrary.h, строка 34 · prototype

```
FDMPropertyHandle IDMWidgetLibrary::GetPropertyHandle(const FDMPropertyHandleGenerateParams & InParams)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-881559"></a>

## UDMMaterialEffectStackPresetSubsystem::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialEffectStackPresetSubsystem.h, строка 20 · prototype

```
UDMMaterialEffectStackPresetSubsystem * UDMMaterialEffectStackPresetSubsystem::Get()
```

[Разбор связанной реализации](symbols-0881.md#sym-880477)

<a id="sym-881560"></a>

## UDMMaterialEffectStackPresetSubsystem::SavePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialEffectStackPresetSubsystem.h, строка 23 · prototype

```
bool UDMMaterialEffectStackPresetSubsystem::SavePreset(const FString & InPresetName,const FDMMaterialEffectStackJson & InPreset) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880478)

<a id="sym-881561"></a>

## UDMMaterialEffectStackPresetSubsystem::LoadPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialEffectStackPresetSubsystem.h, строка 26 · prototype

```
bool UDMMaterialEffectStackPresetSubsystem::LoadPreset(const FString & InPresetName,FDMMaterialEffectStackJson & OutPreset) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880479)

<a id="sym-881562"></a>

## UDMMaterialEffectStackPresetSubsystem::RemovePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialEffectStackPresetSubsystem.h, строка 29 · prototype

```
bool UDMMaterialEffectStackPresetSubsystem::RemovePreset(const FString & InPresetName) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880480)

<a id="sym-881563"></a>

## UDMMaterialEffectStackPresetSubsystem::GetPresetNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialEffectStackPresetSubsystem.h, строка 32 · prototype

```
TArray<FString> UDMMaterialEffectStackPresetSubsystem::GetPresetNames() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880481)

<a id="sym-881564"></a>

## UDMMaterialFunctionFunctionLibrary::ApplyMetaData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialFunctionFunctionLibrary.h, строка 27 · prototype

```
void UDMMaterialFunctionFunctionLibrary::ApplyMetaData(const FFunctionExpressionInput & InFunctionInput,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0881.md#sym-880482)

<a id="sym-881565"></a>

## UDMMaterialFunctionFunctionLibrary::GetInputValueType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialFunctionFunctionLibrary.h, строка 30 · prototype

```
EDMValueType UDMMaterialFunctionFunctionLibrary::GetInputValueType(UMaterialExpressionFunctionInput * InFunctionInput)
```

[Разбор связанной реализации](symbols-0881.md#sym-880483)

<a id="sym-881566"></a>

## UDMMaterialFunctionFunctionLibrary::SetInputDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialFunctionFunctionLibrary.h, строка 32 · prototype

```
void UDMMaterialFunctionFunctionLibrary::SetInputDefault(UMaterialExpressionFunctionInput * InFunctionInput,UDMMaterialValue * InValue)
```

[Разбор связанной реализации](symbols-0881.md#sym-880484)

<a id="sym-881567"></a>

## UDMMaterialFunctionFunctionLibrary::SetInputDefault_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialFunctionFunctionLibrary.h, строка 35 · prototype

```
void UDMMaterialFunctionFunctionLibrary::SetInputDefault_Texture(UMaterialExpressionFunctionInput * InFunctionInput,UDMMaterialValueTexture * InTextureValue)
```

[Разбор связанной реализации](symbols-0881.md#sym-880485)

<a id="sym-881568"></a>

## UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialInstanceFunctionLibrary.h, строка 28 · prototype

```
TArray<FDMObjectMaterialProperty> UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties(AActor * InActor)
```

[Разбор связанной реализации](symbols-0881.md#sym-880514)

<a id="sym-881569"></a>

## UDMMaterialInstanceFunctionLibrary::SetMaterialInObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialInstanceFunctionLibrary.h, строка 30 · prototype

```
bool UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(FDMObjectMaterialProperty & InMaterialProperty,UDynamicMaterialInstance * InInstance)
```

[Разбор связанной реализации](symbols-0881.md#sym-880516)

<a id="sym-881570"></a>

## UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialInstanceFunctionLibrary.h, строка 32 · prototype

```
UDynamicMaterialModel * UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject(FDMObjectMaterialProperty & InMaterialProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880517)

<a id="sym-881571"></a>

## UDMMaterialModelFunctionLibrary::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 25 · prototype

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportMaterial(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880518)

<a id="sym-881572"></a>

## UDMMaterialModelFunctionLibrary::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 27 · prototype

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportMaterial(UDynamicMaterialModelBase * InMaterialModel,const FString & InSavePath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880519)

<a id="sym-881573"></a>

## UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 29 · prototype

```
UMaterial * UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880520)

<a id="sym-881574"></a>

## UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 31 · prototype

```
UMaterial * UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial(UDynamicMaterialModelBase * InMaterialModelBase,const FString & InSavePath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880521)

<a id="sym-881575"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 33 · prototype

```
UDynamicMaterialModel * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0881.md#sym-880522)

<a id="sym-881576"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 35 · prototype

```
UDynamicMaterialModel * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel(UDynamicMaterialModelDynamic * InMaterialModelDynamic,const FString & InSavePath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880523)

<a id="sym-881577"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 37 · prototype

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0881.md#sym-880524)

<a id="sym-881578"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 39 · prototype

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial(UDynamicMaterialModelDynamic * InMaterialModelDynamic,const FString & InSavePath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880525)

<a id="sym-881579"></a>

## UDMMaterialModelFunctionLibrary::IsModelValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 41 · prototype

```
bool UDMMaterialModelFunctionLibrary::IsModelValid(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880526)

<a id="sym-881580"></a>

## UDMMaterialModelFunctionLibrary::DuplicateModelBetweenMaterials

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 43 · prototype

```
bool UDMMaterialModelFunctionLibrary::DuplicateModelBetweenMaterials(UDynamicMaterialModel * InFromModel,UDynamicMaterialInstance * InToInstance)
```

[Разбор связанной реализации](symbols-0881.md#sym-880527)

<a id="sym-881581"></a>

## UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 45 · prototype

```
bool UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial(UDynamicMaterialModel * InFromModel,UDynamicMaterialInstance * InToInstance)
```

[Разбор связанной реализации](symbols-0881.md#sym-880528)

<a id="sym-881582"></a>

## UDMMaterialModelFunctionLibrary::RemoveAssetPrefix

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 47 · prototype

```
FString UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0881.md#sym-880529)

<a id="sym-881583"></a>

## UDMMaterialModelFunctionLibrary::CreatePreviewModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 49 · prototype

```
UDynamicMaterialModelBase * UDMMaterialModelFunctionLibrary::CreatePreviewModel(UDynamicMaterialModelBase * InOriginalModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880530)

<a id="sym-881584"></a>

## UDMMaterialModelFunctionLibrary::MirrorMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 55 · prototype

```
void UDMMaterialModelFunctionLibrary::MirrorMaterialModel(UDynamicMaterialModelBase * InSource,UDynamicMaterialModelBase * & InTarget)
```

[Разбор связанной реализации](symbols-0881.md#sym-880531)

Комментарий исходника

```
Ensures that the source model is entirely mirrored to the target model by updating
objects, rather than recreating them. Additions and removals are also propagated.
```

<a id="sym-881585"></a>

## UDMMaterialModelFunctionLibrary::FindSubobject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 57 · prototype

```
UObject * UDMMaterialModelFunctionLibrary::FindSubobject(UObject * InOuter,FStringView InPath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880532)

<a id="sym-881586"></a>

## UDMMaterialModelFunctionLibrary::FindSubobject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialModelFunctionLibrary.h, строка 60 · function

```
InClassName * UDMMaterialModelFunctionLibrary::FindSubobject(UObject * InOuter,FStringView InPath)
```

AST · строки 60–63

```
62 Возвращает Cast<InClassName>(FindSubobject(InOuter, InPath))
```

<a id="sym-881587"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 35 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(UDMMaterialSlot * InSlot,EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0881.md#sym-880535)

<a id="sym-881588"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 37 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialValue> InValueClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880536)

<a id="sym-881589"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_GlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 40 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_GlobalValue(UDMMaterialSlot * InSlot,UDMMaterialValue * InValue)
```

[Разбор связанной реализации](symbols-0881.md#sym-880537)

<a id="sym-881590"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 42 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(UDMMaterialSlot * InSlot,EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0881.md#sym-880538)

<a id="sym-881591"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 44 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialValue> InValueClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880539)

<a id="sym-881592"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 47 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot(UDMMaterialSlot * InTargetSlot,UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880540)

<a id="sym-881593"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 50 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880541)

<a id="sym-881594"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Blend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 53 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Blend(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageBlend> InBlendClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880542)

<a id="sym-881595"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 56 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880543)

<a id="sym-881596"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 59 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_UV(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880544)

<a id="sym-881597"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 61 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction(UDMMaterialSlot * InSlot,UMaterialFunctionInterface * InFunction=nullptr)
```

[Разбор связанной реализации](symbols-0881.md#sym-880545)

<a id="sym-881598"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 64 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880546)

<a id="sym-881599"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 66 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(UDMMaterialSlot * InSlot,TSubclassOf<UDMRenderTargetRenderer> InRendererClass)
```

[Разбор связанной реализации](symbols-0881.md#sym-880547)

<a id="sym-881600"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 69 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer(UDMMaterialSlot * InSlot,UDMMaterialStage * InNewBaseStage=nullptr,UDMMaterialStage * InNewMaskStage=nullptr)
```

[Разбор связанной реализации](symbols-0881.md#sym-880533)

<a id="sym-881601"></a>

## UDMMaterialSlotFunctionLibrary::AddTextureLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialSlotFunctionLibrary.h, строка 72 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddTextureLayer(UDMMaterialSlot * InSlot,UTexture * InTexture,EDMMaterialPropertyType InPropertyType,bool bInReplaceSlot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880534)

<a id="sym-881602"></a>

## UDMMaterialStageFunctionLibrary::FindDefaultStageOpacityInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialStageFunctionLibrary.h, строка 24 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageFunctionLibrary::FindDefaultStageOpacityInputValue(UDMMaterialStage * InStage)
```

[Разбор связанной реализации](symbols-0881.md#sym-880562)

<a id="sym-881603"></a>

## UDMMaterialStageFunctionLibrary::SetStageInputToRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMMaterialStageFunctionLibrary.h, строка 26 · prototype

```
void UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(UDMMaterialStage * InStage,TSubclassOf<UDMRenderTargetRenderer> InRendererClass,int32 InInputIndex)
```

[Разбор связанной реализации](symbols-0881.md#sym-880563)

<a id="sym-881604"></a>

## UDMTextureSetFunctionLibrary::AddTextureSetToModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Utils/DMTextureSetFunctionLibrary.h, строка 29 · prototype

```
bool UDMTextureSetFunctionLibrary::AddTextureSetToModel(UDynamicMaterialModelEditorOnlyData * InEditorOnlyData,UDMTextureSet * InTextureSet,bool bInReplaceSlots)
```

[Разбор связанной реализации](symbols-0881.md#sym-880588)

Комментарий исходника

```
Integrates a Texture Set with the given model's editor only data.
@param InEditorOnlyData The editor only data for the model.
@param InTextureSet The set to integrate.
@param bInReplaceSlots Whether to add to or completely replace slots.
@return True on success.
```

<a id="sym-881605"></a>

## FDMAlphaOneMinusPS::ShouldCompilePermutation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Private/DMAlphaOneMinusPS.cpp, строка 12 · function

```
bool FDMAlphaOneMinusPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами InParameters.Platform, ERHIFeatureLevel::ES3_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает IsFeatureLevelSupported(InParameters.Platform, ERHIFeatureLevel::ES3_1)
```

<a id="sym-881606"></a>

## FDMAlphaOneMinusPS::AllocateAndSetParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Private/DMAlphaOneMinusPS.cpp, строка 17 · function

```
FDMAlphaOneMinusPS::FParameters * FDMAlphaOneMinusPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,FRDGTextureRef InRGBATexture,FRDGTextureRef InOutputTexture)
```

AST · строки 17–24

```
19 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
20 Записывает в Parameters->InputTexture значение InRGBATexture
21 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
22 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{InOutputTexture, ERenderTargetLoadAction::ENoAction}
23 Возвращает Parameters
```

<a id="sym-881607"></a>

## FDynamicMaterialShadersModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Private/DynamicMaterialShadersModule.cpp, строка 8 · function

```
void FDynamicMaterialShadersModule::StartupModule()
```

AST · строки 8–18

```
10 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
11 Вызывает check(Plugin.IsValid())
13 Объявляет — const FString PluginShaderDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders"));
14 Вызывает AddShaderSourceDirectoryMapping(UE::DynamicMaterialShaders::Internal::VirtualShaderMountPoint, PluginShaderDir)
17 Вызывает FDMAlphaOneMinusPS::GetStaticType()
```

<a id="sym-881608"></a>

## FDynamicMaterialShadersModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Private/DynamicMaterialShadersModule.h, строка 15 · prototype

```
void FDynamicMaterialShadersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0882.md#sym-881607)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-881609"></a>

## FDMAlphaOneMinusPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Public/DMAlphaOneMinusPS.h, строка 15 · prototype

```
FDMAlphaOneMinusPS::SHADER_USE_PARAMETER_STRUCT(FDMAlphaOneMinusPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-881610"></a>

## FDMAlphaOneMinusPS::ShouldCompilePermutation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Public/DMAlphaOneMinusPS.h, строка 26 · prototype

```
bool FDMAlphaOneMinusPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

[Разбор связанной реализации](symbols-0882.md#sym-881605)

<a id="sym-881611"></a>

## FDMAlphaOneMinusPS::AllocateAndSetParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/Public/DMAlphaOneMinusPS.h, строка 28 · prototype

```
FParameters * FDMAlphaOneMinusPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,FRDGTextureRef InRGBATexture,FRDGTextureRef InOutputTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881606)

<a id="sym-881612"></a>

## UDMTextureSet::UDMTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 10 · function

```
UDMTextureSet::UDMTextureSet()
```

AST · строки 10–27

```
12 Объявляет — UEnum* MaterialPropertyEnum = StaticEnum<EDMTextureSetMaterialProperty>();
14 Вызывает Textures.Reserve(MaterialPropertyEnum->NumEnums())
16 Цикл — for (int32 Index = 0; Index < MaterialPropertyEnum->NumEnums(); ++Index)
18   Объявляет — const EDMTextureSetMaterialProperty MaterialProperty = static_cast<EDMTextureSetMaterialProperty>(MaterialPropertyEnum->GetValueByIndex(Index));
20   Если (MaterialProperty == EDMTextureSetMaterialProperty::None)
22     Выходит из ближайшего цикла или switch — break;
25   Вызывает Textures.Emplace(MaterialProperty)
```

<a id="sym-881613"></a>

## UDMTextureSet::HasMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 29 · function

```
bool UDMTextureSet::HasMaterialProperty(EDMTextureSetMaterialProperty InMaterialProperty) const
```

Возвращает результат Textures.Contains с аргументами InMaterialProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Textures.Contains(InMaterialProperty)
```

<a id="sym-881614"></a>

## UDMTextureSet::GetTextures

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 34 · function

```
const TMap<EDMTextureSetMaterialProperty,FDMMaterialTexture> & UDMTextureSet::GetTextures() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Textures
```

<a id="sym-881615"></a>

## UDMTextureSet::HasMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 39 · function

```
bool UDMTextureSet::HasMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty) const
```

AST · строки 39–47

```
41 Если (const FDMMaterialTexture* MaterialTexture = Textures.Find(InMaterialProperty))
43   Возвращает !MaterialTexture->Texture.IsNull()
46 Возвращает false
```

<a id="sym-881616"></a>

## UDMTextureSet::GetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 49 · function

```
bool UDMTextureSet::GetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty,FDMMaterialTexture & OutMaterialTexture) const
```

AST · строки 49–58

```
51 Если (const FDMMaterialTexture* MaterialTexture = Textures.Find(InMaterialProperty))
53   Записывает в OutMaterialTexture значение *MaterialTexture
54   Возвращает true
57 Возвращает false
```

<a id="sym-881617"></a>

## UDMTextureSet::GetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 60 · function

```
const FDMMaterialTexture * UDMTextureSet::GetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty) const
```

Возвращает результат Textures.Find с аргументами InMaterialProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Textures.Find(InMaterialProperty)
```

<a id="sym-881618"></a>

## UDMTextureSet::SetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 65 · function

```
void UDMTextureSet::SetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty,const FDMMaterialTexture & InMaterialTexture)
```

AST · строки 65–71

```
67 Если (FDMMaterialTexture* MaterialTexture = Textures.Find(InMaterialProperty))
69   Записывает в *MaterialTexture значение InMaterialTexture
```

<a id="sym-881619"></a>

## UDMTextureSet::ContainsTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Private/DMTextureSet.cpp, строка 73 · function

```
bool UDMTextureSet::ContainsTexture(UTexture * InTexture) const
```

AST · строки 73–89

```
75 Если (!IsValid(InTexture))
77   Возвращает false
80 Перебор — for (const TPair<EDMTextureSetMaterialProperty, FDMMaterialTexture>& TexturePair : Textures)
82   Если (TexturePair.Value.Texture == InTexture)
84     Возвращает true
88 Возвращает false
```

<a id="sym-881620"></a>

## UDMTextureSet::UDMTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 23 · prototype

```
UE_API UDMTextureSet::UDMTextureSet()
```

[Разбор связанной реализации](symbols-0882.md#sym-881612)

<a id="sym-881621"></a>

## UDMTextureSet::~UDMTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 25 · prototype

```
UDMTextureSet::~UDMTextureSet()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881622"></a>

## UDMTextureSet::HasMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 34 · prototype

```
UE_API bool UDMTextureSet::HasMaterialProperty(EDMTextureSetMaterialProperty InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881613)

Комментарий исходника

```
Checks whether a given Material Property exists in the Texture Map. Does not check whether
that a Texture is assigned to it.
@param InMaterialProperty The Material Property to check.
@return True if the property exists in the Texture Map.
```

<a id="sym-881623"></a>

## UDMTextureSet::GetTextures

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 39 · prototype

```
UE_API const TMap<EDMTextureSetMaterialProperty,FDMMaterialTexture> & UDMTextureSet::GetTextures() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881614)

Комментарий исходника

```
@return Gets the entire Texture Map.
```

<a id="sym-881624"></a>

## UDMTextureSet::HasMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 47 · prototype

```
UE_API bool UDMTextureSet::HasMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881615)

Комментарий исходника

```
Checks whether a given Material Property has a Texture assigned to it.
@param InMaterialProperty The Material Property to check.
@return True if the Material Property has an assigned Texture.
```

<a id="sym-881625"></a>

## UDMTextureSet::GetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 57 · prototype

```
UE_API bool UDMTextureSet::GetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty,FDMMaterialTexture & OutMaterialTexture) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881616)

Комментарий исходника

```
Gets the Material Texture associated with a Material Property. Does not check whether a Texture
is assigned to it.
@param InMaterialProperty The Material Property to check.
@param OutMaterialTexture The found Material Texture.
@return True if the Material Property exists within the Texture Map.
```

<a id="sym-881626"></a>

## UDMTextureSet::GetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 65 · prototype

```
UE_API const FDMMaterialTexture * UDMTextureSet::GetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881617)

Комментарий исходника

```
Gets the Material Texture associated with a Material Property. Does not check whether a Texture
is assigned to it.
@param InMaterialProperty The Material Property to check.
@return A pointer to the found Material Texture, if it exists, or nullptr.
```

<a id="sym-881627"></a>

## UDMTextureSet::SetMaterialTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 73 · prototype

```
UE_API void UDMTextureSet::SetMaterialTexture(EDMTextureSetMaterialProperty InMaterialProperty,const FDMMaterialTexture & InMaterialTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881618)

Комментарий исходника

```
Sets the Material Texture for a given Material Property. Can be used to unset Textures.
@param InMaterialProperty The Material Property to check.
@param InMaterialTexture The Material Texture to set on the given Material Property.
```

<a id="sym-881628"></a>

## UDMTextureSet::ContainsTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/Public/DMTextureSet.h, строка 81 · prototype

```
UE_API bool UDMTextureSet::ContainsTexture(UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881619)

Комментарий исходника

```
Checks the Texture Map to see if a given Texture exists within it.
@param InTexture The Texture to search for.
@return True if the Texture exits in the Texture Map.
```

<a id="sym-881629"></a>

## UAssetDefinition_DMTextureSet::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.cpp, строка 11 · function

```
FText UAssetDefinition_DMTextureSet::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DMTextureSet", "Material Designer Texture Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("DMTextureSet", "Material Designer Texture Set")
```

<a id="sym-881630"></a>

## UAssetDefinition_DMTextureSet::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.cpp, строка 16 · function

```
FText UAssetDefinition_DMTextureSet::GetAssetDisplayName(const FAssetData & InAssetData) const
```

Возвращает результат GetAssetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает GetAssetDisplayName()
```

<a id="sym-881631"></a>

## UAssetDefinition_DMTextureSet::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.cpp, строка 21 · function

```
TSoftClassPtr<> UAssetDefinition_DMTextureSet::GetAssetClass() const
```

Возвращает результат UDMTextureSet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UDMTextureSet::StaticClass()
```

<a id="sym-881632"></a>

## UAssetDefinition_DMTextureSet::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.cpp, строка 26 · function

```
FLinearColor UAssetDefinition_DMTextureSet::GetAssetColor() const
```

AST · строки 26–29

```
28 Возвращает FLinearColor(FColor(192, 64, 64))
```

<a id="sym-881633"></a>

## UAssetDefinition_DMTextureSet::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.cpp, строка 31 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMTextureSet::GetAssetCategories() const
```

AST · строки 31–38

```
33 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, LOCTEXT("AssetDefinition_DMTextureSetSubMenu", "Other"), ECategoryMenuType::Section) };
37 Возвращает Categories
```

<a id="sym-881634"></a>

## UAssetDefinition_DMTextureSet::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.h, строка 17 · prototype

```
FText UAssetDefinition_DMTextureSet::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881629)

Комментарий исходника

```
~ Begin UAssetDefinition Begin
```

<a id="sym-881635"></a>

## UAssetDefinition_DMTextureSet::GetAssetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.h, строка 18 · prototype

```
FText UAssetDefinition_DMTextureSet::GetAssetDisplayName(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881630)

<a id="sym-881636"></a>

## UAssetDefinition_DMTextureSet::GetAssetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DMTextureSet::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-881637"></a>

## UAssetDefinition_DMTextureSet::GetAssetColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.h, строка 20 · prototype

```
FLinearColor UAssetDefinition_DMTextureSet::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881632)

<a id="sym-881638"></a>

## UAssetDefinition_DMTextureSet::GetAssetCategories

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/AssetDefinition_DMTextureSet.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMTextureSet::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881633)

<a id="sym-881639"></a>

## UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetBlueprintFunctionLibrary.cpp, строка 18 · function

```
UDMTextureSet * UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssets(const TArray<FAssetData> & InAssets)
```

AST · строки 18–89

```
20 Если (InAssets.IsEmpty())
22   Возвращает nullptr
25 Объявляет — const UDMTextureSetSettings* TextureSetSettings = GetDefault<UDMTextureSetSettings>();
27 Если (!TextureSetSettings || TextureSetSettings->Filters.IsEmpty())
29   Возвращает nullptr
32 Объявляет — UDMTextureSet* TextureSet = Cast<UDMTextureSet>(GetMutableDefault<UDMTextureSetFactory>()->FactoryCreateNew( UDMTextureSet::StaticClass(), GetTransientPackage(), NAME_None, RF_Transactional, /* Context */ nullptr, GWarn ));
41 Если (!TextureSet)
43   Возвращает nullptr
46 Перебор — for (const FAssetData& Asset : InAssets)
48   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
50   Если (!AssetClass || !AssetClass->IsChildOf(UTexture::StaticClass()))
52     Переходит к следующей итерации — continue;
55   Объявляет — UTexture* Texture = Cast<UTexture>(Asset.GetAsset());
57   Если (!Texture)
59     Переходит к следующей итерации — continue;
62   Объявляет — const FString AssetName = Asset.AssetName.ToString();
64   Перебор — for (const FDMTextureSetFilter& Filter : TextureSetSettings->Filters)
66     Если (Filter.MaterialProperties.IsEmpty())
68       Переходит к следующей итерации — continue;
71     Если (!Filter.MatchesFilter(AssetName))
73       Переходит к следующей итерации — continue;
76     Перебор — for (const TPair<EDMTextureSetMaterialProperty, EDMTextureChannelMask>& Pair : Filter.MaterialProperties)
78       Если (TextureSet->HasMaterialTexture(Pair.Key))
80         Переходит к следующей итерации — continue;
83       Вызывает TextureSet->SetMaterialTexture(Pair.Key, {Texture, Pair.Value})
88 Возвращает TextureSet
```

<a id="sym-881640"></a>

## UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetBlueprintFunctionLibrary.cpp, строка 91 · function

```
void UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive(const TArray<FAssetData> & InAssets,FDMTextureSetBuilderOnComplete InOnComplete)
```

AST · строки 91–112

```
94 Объявляет — UDMTextureSet* TextureSet = CreateTextureSetFromAssets(InAssets);
96 Если (!TextureSet)
98   Вызывает InOnComplete.ExecuteIfBound(nullptr, /* Was Accepted */ false)
99   Завершает вызов без значения
102 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) .Title(LOCTEXT("TextureSetBuilder", "Material Designer Texture Set Builder")) [ SNew(SDMTextureSetBuilder, TextureSet, InAssets, InOnComplete) ];
111 Вызывает FSlateApplication::Get().AddWindow(Window, /* Show Immediately */ true)
```

<a id="sym-881641"></a>

## FDMTextureSetContentBrowserIntegration::GetPopulateExtenderDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegration.cpp, строка 7 · function

```
TMulticastDelegate<void (FMenuBuilder &,const TArray<FAssetData> &)>::RegistrationType & FDMTextureSetContentBrowserIntegration::GetPopulateExtenderDelegate()
```

Границы Ctags · строки 7–10

```
9 Возвращает PopulateMenuDelegate
```

<a id="sym-881642"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::Integrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 20 · function

```
void FDMTextureSetContentBrowserIntegrationPrivate::Integrate()
```

AST · строки 20–28

```
22 Вызывает FDMTextureSetStyle::Get()
24 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
25 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
26 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu))
27 Записывает в ContentBrowserHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-881643"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 30 · function

```
void FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate()
```

AST · строки 30–50

```
32 Если (!ContentBrowserHandle.IsValid())
34   Завершает вызов без значения
37 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
39   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
41   Вызывает CBMenuExtenderDelegates.RemoveAll( [](const FContentBrowserMenuExtender_SelectedAssets& InElement) { return InElement.GetHandle() == ContentBrowserHandle; } )
49 Вызывает ContentBrowserHandle.Reset()
```

<a id="sym-881644"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate::__anon2de86e440102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 43 · function

```
FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate::__anon2de86e440102(const FContentBrowserMenuExtender_SelectedAssets& InElement)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает InElement.GetHandle() == ContentBrowserHandle
```

<a id="sym-881645"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 52 · function

```
TSharedRef<FExtender> FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 52–93

```
54 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
55 Объявляет — bool bHasTexture = false;
57 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
59   Если (UClass* AssetClass = SelectedAsset.GetClass(EResolveClass::Yes))
61     Если (AssetClass->IsChildOf<UTexture>())
63       Записывает в bHasTexture значение true
64       Выходит из ближайшего цикла или switch — break;
69 Если (!bHasTexture)
71   Возвращает Extender
74 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [InSelectedAssets](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddSubMenu( LOCTEXT("TextureSetMenu", "Material Designer Texture Set"), LOCTEXT("TextureSetMenuTooltip", "Create and use Material Designer Texture Sets"), FNewMenuDelegate::CreateStatic(&FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu, InSelectedAssets), /* Close on click */ false, FSlateIconFinder::FindIconForClass(UTexture::StaticClass()) ); } ) )
92 Возвращает Extender
```

<a id="sym-881646"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu::__anon2de86e440202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 80 · function

```
FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu::__anon2de86e440202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 80–88

```
79 Захват лямбды — [InSelectedAssets]
81 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("TextureSetMenu", "Material Designer Texture Set"), LOCTEXT("TextureSetMenuTooltip", "Create and use Material Designer Texture Sets"), FNewMenuDelegate::CreateStatic(&FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu, InSelectedAssets), /* Close on click */ false, FSlateIconFinder::FindIconForClass(UTexture::StaticClass()) )
```

<a id="sym-881647"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 95 · function

```
void FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

AST · строки 95–105

```
97 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreateTextureSet", "Create From Selected Textures"), LOCTEXT("CreateTextureSetTooltip", "Creates an asset listing a group of textures and the material properties they are associated with."), FSlateIconFinder::FindIconForClass(UTexture::StaticClass()), FUIAction(FExecuteAction::CreateStatic(&FDMTextureSetContentBrowserIntegrationPrivate::CreateTextureSet, InSelectedAssets)) )
104 Вызывает PopulateMenuDelegate.Broadcast(InMenuBuilder, InSelectedAssets)
```

<a id="sym-881648"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 107 · function

```
void FDMTextureSetContentBrowserIntegrationPrivate::CreateTextureSet(TArray<FAssetData> InSelectedAssets)
```

AST · строки 107–121

```
109 Если (InSelectedAssets.IsEmpty())
111   Завершает вызов без значения
114 Вызывает UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive( InSelectedAssets, FDMTextureSetBuilderOnComplete::CreateStatic( &FDMTextureSetContentBrowserIntegrationPrivate::OnCreateTextureSetComplete, InSelectedAssets[0].PackagePath.ToString() ) )
```

<a id="sym-881649"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::OnCreateTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.cpp, строка 123 · function

```
void FDMTextureSetContentBrowserIntegrationPrivate::OnCreateTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,FString InPath)
```

AST · строки 123–149

```
125 Если (!InTextureSet || !bInAccepted)
127   Завершает вызов без значения
130 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
132 Объявляет — FString UniquePackageName;
133 Объявляет — FString UniqueAssetName;
135 Объявляет — const FString BasePackageName = InPath / TEXT("MDTS_NewTextureSet");
136 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), UniquePackageName, UniqueAssetName)
138 Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
140 Если (!Package)
142   Завершает вызов без значения
145 Вызывает InTextureSet->SetFlags(RF_Standalone | RF_Public)
146 Вызывает InTextureSet->Rename(*UniqueAssetName, Package, REN_DontCreateRedirectors)
148 Вызывает FAssetRegistryModule::AssetCreated(InTextureSet)
```

<a id="sym-881650"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::Integrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 19 · prototype

```
void FDMTextureSetContentBrowserIntegrationPrivate::Integrate()
```

[Разбор связанной реализации](symbols-0882.md#sym-881642)

<a id="sym-881651"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 21 · prototype

```
void FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate()
```

[Разбор связанной реализации](symbols-0882.md#sym-881643)

<a id="sym-881652"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 24 · prototype

```
TSharedRef<FExtender> FDMTextureSetContentBrowserIntegrationPrivate::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881645)

<a id="sym-881653"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 26 · prototype

```
void FDMTextureSetContentBrowserIntegrationPrivate::CreateMenu(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881647)

<a id="sym-881654"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 28 · prototype

```
void FDMTextureSetContentBrowserIntegrationPrivate::CreateTextureSet(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881648)

<a id="sym-881655"></a>

## FDMTextureSetContentBrowserIntegrationPrivate::OnCreateTextureSetComplete

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetContentBrowserIntegrationPrivate.h, строка 30 · prototype

```
void FDMTextureSetContentBrowserIntegrationPrivate::OnCreateTextureSetComplete(UDMTextureSet * InTextureSet,bool bInAccepted,FString InPath)
```

[Разбор связанной реализации](symbols-0882.md#sym-881649)

<a id="sym-881656"></a>

## UDMTextureSetFactory::UDMTextureSetFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFactory.cpp, строка 12 · function

```
UDMTextureSetFactory::UDMTextureSetFactory()
```

AST · строки 12–20

```
14 Записывает в SupportedClass значение UDMTextureSet::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bText значение false
```

<a id="sym-881657"></a>

## UDMTextureSetFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFactory.cpp, строка 22 · function

```
UObject * UDMTextureSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–31

```
25 Вызывает check(Class->IsChildOf(UDMTextureSet::StaticClass()))
27 Объявляет — UDMTextureSet* NewInstance = NewObject<UDMTextureSet>(InParent, Class, Name, Flags | RF_Transactional);
28 Вызывает check(NewInstance)
30 Возвращает NewInstance
```

<a id="sym-881658"></a>

## UDMTextureSetFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFactory.cpp, строка 33 · function

```
FText UDMTextureSetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UDMTextureSet", "Material Designer Texture Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("UDMTextureSet", "Material Designer Texture Set")
```

<a id="sym-881659"></a>

## UDMTextureSetFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFactory.cpp, строка 38 · function

```
FText UDMTextureSetFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "UDMTextureSetTooltip", "A set of textures which are associated with a material property.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("UDMTextureSetTooltip", "A set of textures which are associated with a material property.")
```

<a id="sym-881660"></a>

## FDMTextureSetFilter::FDMTextureSetFilter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFilter.cpp, строка 9 · function

```
FDMTextureSetFilter::FDMTextureSetFilter()
```

AST · строки 9–13

```
10 Инициализирует — : FilterStrings({TEXT("_")}) , MaterialProperties({{EDMTextureSetMaterialProperty::BaseColor, EDMTextureChannelMask::RGBA}})
12 Пустое тело функции.
```

<a id="sym-881661"></a>

## FDMTextureSetFilter::MatchesFilter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFilter.cpp, строка 15 · function

```
bool FDMTextureSetFilter::MatchesFilter(const FString & InAssetName) const
```

AST · строки 15–40

```
17 Объявляет — bool bOnlyMatchEndOfAssetName = false;
19 Если (UDMTextureSetSettings* Settings = UDMTextureSetSettings::Get())
21   Записывает в bOnlyMatchEndOfAssetName значение Settings->bOnlyMatchEndOfAssetName
24 Перебор — for (const FString& FilterString : FilterStrings)
26   Если (bOnlyMatchEndOfAssetName || FilterString.StartsWith(TEXT("_")))
28     Если (InAssetName.EndsWith(FilterString))
30       Возвращает true
33   Иначе
33     Если (InAssetName.Find(FilterString) != INDEX_NONE)
35       Возвращает true
39 Возвращает false
```

<a id="sym-881662"></a>

## FDMTextureSetFilter::FDMTextureSetFilter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFilter.h, строка 16 · prototype

```
FDMTextureSetFilter::FDMTextureSetFilter()
```

[Разбор связанной реализации](symbols-0882.md#sym-881660)

<a id="sym-881663"></a>

## FDMTextureSetFilter::MatchesFilter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetFilter.h, строка 37 · prototype

```
bool FDMTextureSetFilter::MatchesFilter(const FString & InAssetName) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881661)

Комментарий исходника

```
Checks the given asset name against the filter strings.
@param InAssetName The name of the asset
@return True if any filter string was matched.
```

<a id="sym-881664"></a>

## UDMTextureSetSettings::UDMTextureSetSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetSettings.cpp, строка 9 · function

```
UDMTextureSetSettings::UDMTextureSetSettings()
```

AST · строки 9–159

```
11 Записывает в CategoryName значение TEXT("Plugins")
12 Записывает в SectionName значение TEXT("Material Designer Texture Set")
14 Объявляет — int32 FilterCount = 0;
16 Объявляет — FDMTextureSetFilter BaseColor;
17 Записывает в BaseColor.FilterStrings значение {TEXT("Base_Color"), TEXT("BaseColor"), TEXT("Base_Colour"), TEXT("BaseColour"), TEXT("_BC"), TEXT("Diffuse"), TEXT("Albedo"), TEXT("_Diff"), TEXT("_D")}
18 Записывает в BaseColor.MaterialProperties значение {{EDMTextureSetMaterialProperty::BaseColor, EDMTextureChannelMask::RGBA}}
19 Операция — ++FilterCount
21 Объявляет — FDMTextureSetFilter Roughness;
22 Записывает в Roughness.FilterStrings значение {TEXT("Roughness"), TEXT("Rough"), TEXT("_R")}
23 Записывает в Roughness.MaterialProperties значение {{EDMTextureSetMaterialProperty::Roughness, EDMTextureChannelMask::RGBA}}
24 Операция — ++FilterCount
26 Объявляет — FDMTextureSetFilter Normal;
27 Записывает в Normal.FilterStrings значение {TEXT("Normal"), TEXT("Norm"), TEXT("_N"), TEXT("_Nor")}
28 Записывает в Normal.MaterialProperties значение {{EDMTextureSetMaterialProperty::Normal, EDMTextureChannelMask::RGBA}}
29 Операция — ++FilterCount
31 Объявляет — FDMTextureSetFilter Metallic;
32 Записывает в Metallic.FilterStrings значение {TEXT("Metallic"), TEXT("Metal"), TEXT("_M")}
33 Записывает в Metallic.MaterialProperties значение {{EDMTextureSetMaterialProperty::Metallic, EDMTextureChannelMask::RGBA}}
34 Операция — ++FilterCount
36 Объявляет — FDMTextureSetFilter AmbientOcclusion;
37 Записывает в AmbientOcclusion.FilterStrings значение {TEXT("AmbientOcclusion"), TEXT("Ambient_Occlusion"), TEXT("_AO")}
38 Записывает в AmbientOcclusion.MaterialProperties значение {{EDMTextureSetMaterialProperty::AmbientOcclusion, EDMTextureChannelMask::RGBA}}
39 Операция — ++FilterCount
41 Объявляет — FDMTextureSetFilter Specular;
42 Записывает в Specular.FilterStrings значение {TEXT("Specular"), TEXT("_S")}
43 Записывает в Specular.MaterialProperties значение {{EDMTextureSetMaterialProperty::Specular, EDMTextureChannelMask::RGBA}}
44 Операция — ++FilterCount
46 Объявляет — FDMTextureSetFilter Emissive;
47 Записывает в Emissive.FilterStrings значение {TEXT("Emissive"), TEXT("Emission"), TEXT("_E")}
48 Записывает в Emissive.MaterialProperties значение {{EDMTextureSetMaterialProperty::EmissiveColor, EDMTextureChannelMask::RGBA}}
49 Операция — ++FilterCount
51 Объявляет — FDMTextureSetFilter Opacity;
52 Записывает в Opacity.FilterStrings значение {TEXT("Opacity"), TEXT("_O"), TEXT("Alpha"), TEXT("_A")}
53 Записывает в Opacity.MaterialProperties значение {{EDMTextureSetMaterialProperty::Opacity, EDMTextureChannelMask::RGBA}}
54 Операция — ++FilterCount
56 Объявляет — FDMTextureSetFilter OpacityMask;
57 Записывает в OpacityMask.FilterStrings значение {TEXT("OpacityMask"), TEXT("Opacity_Mask"), TEXT("_OM"), TEXT("AlphaMask"), TEXT("Alpha_Mask"), TEXT("_AM")}
58 Записывает в OpacityMask.MaterialProperties значение {{EDMTextureSetMaterialProperty::OpacityMask, EDMTextureChannelMask::RGBA}}
59 Операция — ++FilterCount
61 Объявляет — FDMTextureSetFilter Displacement;
62 Записывает в Displacement.FilterStrings значение {TEXT("Displacement"), TEXT("_Disp"), TEXT("Height")}
63 Записывает в Displacement.MaterialProperties значение {{EDMTextureSetMaterialProperty::Displacement, EDMTextureChannelMask::RGBA}}
64 Операция — ++FilterCount
66 Объявляет — FDMTextureSetFilter WorldPositionOffset;
67 Записывает в WorldPositionOffset.FilterStrings значение {TEXT("WorldPositionOffset"), TEXT("World_Position_Offset"), TEXT("_WPO")}
68 Записывает в WorldPositionOffset.MaterialProperties значение {{EDMTextureSetMaterialProperty::WorldPositionOffset, EDMTextureChannelMask::RGBA}}
69 Операция — ++FilterCount
71 Объявляет — FDMTextureSetFilter PixelDepthOffset;
72 Записывает в PixelDepthOffset.FilterStrings значение {TEXT("PixelDepthOffset"), TEXT("Pixel_Depth_Offset"), TEXT("_PDO")}
73 Записывает в PixelDepthOffset.MaterialProperties значение {{EDMTextureSetMaterialProperty::PixelDepthOffset, EDMTextureChannelMask::RGBA}}
74 Операция — ++FilterCount
76 Объявляет — FDMTextureSetFilter SubsurfaceColor;
77 Записывает в SubsurfaceColor.FilterStrings значение {TEXT("SubsurfaceColor"), TEXT("SubsurfaceColour"), TEXT("Subsurface_Color"), TEXT("Subsurface_Coluor"), TEXT("_SC"), TEXT("_SS"), TEXT("_SSC")}
78 Записывает в SubsurfaceColor.MaterialProperties значение {{EDMTextureSetMaterialProperty::SubsurfaceColor, EDMTextureChannelMask::RGBA}}
79 Операция — ++FilterCount
81 Объявляет — FDMTextureSetFilter SurfaceThickness;
82 Записывает в SubsurfaceColor.FilterStrings значение {TEXT("SurfaceThickness"), TEXT("Surface_Thickness"), TEXT("_ST")}
83 Записывает в SubsurfaceColor.MaterialProperties значение {{EDMTextureSetMaterialProperty::SurfaceThickness, EDMTextureChannelMask::Red}}
84 Операция — ++FilterCount
86 Объявляет — FDMTextureSetFilter Anisotropy;
87 Записывает в Anisotropy.FilterStrings значение {TEXT("Anisotropy"), TEXT("_Ani")}
88 Записывает в Anisotropy.MaterialProperties значение {{EDMTextureSetMaterialProperty::Anisotropy, EDMTextureChannelMask::RGBA}}
89 Операция — ++FilterCount
91 Объявляет — FDMTextureSetFilter Refraction;
92 Записывает в Refraction.FilterStrings значение {TEXT("Refraction"), TEXT("_Ref")}
93 Записывает в Refraction.MaterialProperties значение {{EDMTextureSetMaterialProperty::Refraction, EDMTextureChannelMask::RGBA}}
94 Операция — ++FilterCount
96 Объявляет — FDMTextureSetFilter Tangent;
97 Записывает в Tangent.FilterStrings значение {TEXT("Tangent"), TEXT("_T")}
98 Записывает в Tangent.MaterialProperties значение {{EDMTextureSetMaterialProperty::Tangent, EDMTextureChannelMask::RGBA}}
99 Операция — ++FilterCount
101 Объявляет — FDMTextureSetFilter ORM;
102 Записывает в ORM.FilterStrings значение {TEXT("_ORM"), TEXT("OcclusionRoughnessMetallic")}
103 Записывает в ORM.MaterialProperties значение { {EDMTextureSetMaterialProperty::Opacity, EDMTextureChannelMask::Red}, {EDMTextureSetMaterialProperty::Roughness, EDMTextureChannelMask::Green}, {EDMTextureSetMaterialProperty::Metallic, EDMTextureChannelMask::Blue} }
108 Операция — ++FilterCount
110 Объявляет — FDMTextureSetFilter ORDp;
111 Записывает в ORDp.FilterStrings значение {TEXT("_ORDp"), TEXT("AmbientOcclusionRoughnessDisplacement")}
112 Записывает в ORDp.MaterialProperties значение { {EDMTextureSetMaterialProperty::AmbientOcclusion, EDMTextureChannelMask::Red}, {EDMTextureSetMaterialProperty::Roughness, EDMTextureChannelMask::Green}, {EDMTextureSetMaterialProperty::Displacement, EDMTextureChannelMask::Blue} }
117 Операция — ++FilterCount
119 Объявляет — FDMTextureSetFilter RM;
120 Записывает в RM.FilterStrings значение {TEXT("_RM"), TEXT("RoughnessMetallic")}
121 Записывает в RM.MaterialProperties значение { {EDMTextureSetMaterialProperty::Roughness, EDMTextureChannelMask::Red}, {EDMTextureSetMaterialProperty::Metallic, EDMTextureChannelMask::Green} }
125 Операция — ++FilterCount
127 Объявляет — FDMTextureSetFilter RMA;
128 Записывает в RMA.FilterStrings значение {TEXT("_RMA"), TEXT("RoughnessMetallicAmbientOcclusion")}
129 Записывает в RMA.MaterialProperties значение { {EDMTextureSetMaterialProperty::Roughness, EDMTextureChannelMask::Red}, {EDMTextureSetMaterialProperty::Metallic, EDMTextureChannelMask::Green}, {EDMTextureSetMaterialProperty::AmbientOcclusion, EDMTextureChannelMask::Blue} }
134 Операция — ++FilterCount
136 Вызывает Filters.Reserve(FilterCount)
138 Вызывает Filters.Add(MoveTemp(BaseColor))
139 Вызывает Filters.Add(MoveTemp(Roughness))
140 Вызывает Filters.Add(MoveTemp(Normal))
141 Вызывает Filters.Add(MoveTemp(Metallic))
142 Вызывает Filters.Add(MoveTemp(AmbientOcclusion))
143 Вызывает Filters.Add(MoveTemp(Specular))
144 Вызывает Filters.Add(MoveTemp(Emissive))
145 Вызывает Filters.Add(MoveTemp(Opacity))
146 Вызывает Filters.Add(MoveTemp(OpacityMask))
147 Вызывает Filters.Add(MoveTemp(Displacement))
148 Вызывает Filters.Add(MoveTemp(WorldPositionOffset))
149 Вызывает Filters.Add(MoveTemp(PixelDepthOffset))
150 Вызывает Filters.Add(MoveTemp(SubsurfaceColor))
151 Вызывает Filters.Add(MoveTemp(SurfaceThickness))
152 Вызывает Filters.Add(MoveTemp(Anisotropy))
153 Вызывает Filters.Add(MoveTemp(Refraction))
154 Вызывает Filters.Add(MoveTemp(Tangent))
155 Вызывает Filters.Add(MoveTemp(ORM))
156 Вызывает Filters.Add(MoveTemp(ORDp))
157 Вызывает Filters.Add(MoveTemp(RM))
158 Вызывает Filters.Add(MoveTemp(RMA))
```

<a id="sym-881665"></a>

## UDMTextureSetSettings::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetSettings.cpp, строка 161 · function

```
UDMTextureSetSettings * UDMTextureSetSettings::Get()
```

AST · строки 161–164

```
163 Возвращает GetMutableDefault<UDMTextureSetSettings>()
```

<a id="sym-881666"></a>

## UDMTextureSetSettings::UDMTextureSetSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetSettings.h, строка 20 · prototype

```
UDMTextureSetSettings::UDMTextureSetSettings()
```

[Разбор связанной реализации](symbols-0882.md#sym-881664)

<a id="sym-881667"></a>

## UDMTextureSetSettings::~UDMTextureSetSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetSettings.h, строка 21 · prototype

```
UDMTextureSetSettings::~UDMTextureSetSettings()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881668"></a>

## UDMTextureSetSettings::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetSettings.h, строка 23 · prototype

```
UDMTextureSetSettings * UDMTextureSetSettings::Get()
```

[Разбор связанной реализации](symbols-0882.md#sym-881665)

<a id="sym-881669"></a>

## FDMTextureSetStyle::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetStyle.cpp, строка 9 · function

```
const ISlateStyle & FDMTextureSetStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FDMTextureSetStyle Instance;
12 Возвращает Instance
```

<a id="sym-881670"></a>

## FDMTextureSetStyle::FDMTextureSetStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetStyle.cpp, строка 15 · function

```
FDMTextureSetStyle::FDMTextureSetStyle()
```

AST · строки 15–28

```
16 Инициализирует — : FSlateStyleSet(TEXT("DMTextureSetStyle"))
18 Вызывает Set("TextureSetConfig.Window.Background", new FSlateColorBrush( FStyleColors::Panel.GetSpecifiedColor()))
21 Вызывает Set("TextureSetConfig.Cell.Background", new FSlateRoundedBoxBrush( FStyleColors::Recessed.GetSpecifiedColor(), 6.0f, FStyleColors::Header.GetSpecifiedColor(), 2.0f))
25 Вызывает Set("TextureSetConfig.TextureNameHighlight.Background", new FSlateColorBrush(FStyleColors::Black.GetSpecifiedColor() * FLinearColor(1.f, 1.f, 1.f, 0.5f)))
27 Вызывает Set("TextureSetConfig.TextureNameHighlight.Color", FStyleColors::AccentWhite)
```

<a id="sym-881671"></a>

## FDMTextureSetStyle::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetStyle.h, строка 11 · prototype

```
const ISlateStyle & FDMTextureSetStyle::Get()
```

[Разбор связанной реализации](symbols-0882.md#sym-881669)

<a id="sym-881672"></a>

## FDMTextureSetStyle::FDMTextureSetStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetStyle.h, строка 13 · prototype

```
FDMTextureSetStyle::FDMTextureSetStyle()
```

[Разбор связанной реализации](symbols-0882.md#sym-881670)

<a id="sym-881673"></a>

## FDMTextureSetStyle::~FDMTextureSetStyle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DMTextureSetStyle.h, строка 15 · prototype

```
FDMTextureSetStyle::~FDMTextureSetStyle()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881674"></a>

## FDynamicMaterialTextureSetEditorModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DynamicMaterialTextureSetEditorModule.cpp, строка 9 · function

```
void FDynamicMaterialTextureSetEditorModule::StartupModule()
```

AST · строки 9–13

```
11 Вызывает FDMTextureSetStyle::Get()
12 Вызывает FDMTextureSetContentBrowserIntegrationPrivate::Integrate()
```

<a id="sym-881675"></a>

## FDynamicMaterialTextureSetEditorModule::ShutdownModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DynamicMaterialTextureSetEditorModule.cpp, строка 15 · function

```
void FDynamicMaterialTextureSetEditorModule::ShutdownModule()
```

Передаёт управление FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FDMTextureSetContentBrowserIntegrationPrivate::Disintegrate()
```

<a id="sym-881676"></a>

## FDynamicMaterialTextureSetEditorModule::StartupModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DynamicMaterialTextureSetEditorModule.h, строка 11 · prototype

```
void FDynamicMaterialTextureSetEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0882.md#sym-881674)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-881677"></a>

## FDynamicMaterialTextureSetEditorModule::ShutdownModule

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/DynamicMaterialTextureSetEditorModule.h, строка 12 · prototype

```
void FDynamicMaterialTextureSetEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0882.md#sym-881675)

<a id="sym-881678"></a>

## FDMTextureSetBuilderDragDropOperation::New

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.cpp, строка 7 · function

```
TSharedRef<FDMTextureSetBuilderDragDropOperation> FDMTextureSetBuilderDragDropOperation::New(const FAssetData & InAssetData,int32 InIndex,bool bInIsMaterialProperty)
```

AST · строки 7–17

```
9 Объявляет — TSharedRef<FDMTextureSetBuilderDragDropOperation> Operation = MakeShared<FDMTextureSetBuilderDragDropOperation>();
11 Вызывает Operation->Init({InAssetData}, {}, nullptr)
12 Записывает в Operation->Index значение InIndex
13 Записывает в Operation->bIsMaterialProperty значение bInIsMaterialProperty
15 Вызывает Operation->Construct()
16 Возвращает Operation
```

<a id="sym-881679"></a>

## FDMTextureSetBuilderDragDropOperation::GetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.cpp, строка 19 · function

```
int32 FDMTextureSetBuilderDragDropOperation::GetIndex() const
```

AST · строки 19–22

```
21 Возвращает Index
```

<a id="sym-881680"></a>

## FDMTextureSetBuilderDragDropOperation::IsMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.cpp, строка 24 · function

```
bool FDMTextureSetBuilderDragDropOperation::IsMaterialProperty() const
```

AST · строки 24–27

```
26 Возвращает bIsMaterialProperty
```

<a id="sym-881681"></a>

## FDMTextureSetBuilderDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.cpp, строка 29 · function

```
FCursorReply FDMTextureSetBuilderDragDropOperation::OnCursorQuery()
```

AST · строки 29–42

```
31 Если (bIsMaterialProperty)
33   Объявляет — const bool bOverwriteTexture = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
35   Если (bOverwriteTexture)
37     Возвращает FCursorReply::Cursor(EMouseCursor::Hand)
41 Возвращает FAssetDragDropOp::OnCursorQuery()
```

<a id="sym-881682"></a>

## FDMTextureSetBuilderDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.h, строка 10 · prototype

```
FDMTextureSetBuilderDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMTextureSetBuilderDragDropOperation,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-881683"></a>

## FDMTextureSetBuilderDragDropOperation::~FDMTextureSetBuilderDragDropOperation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.h, строка 14 · prototype

```
FDMTextureSetBuilderDragDropOperation::~FDMTextureSetBuilderDragDropOperation()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881684"></a>

## FDMTextureSetBuilderDragDropOperation::GetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.h, строка 16 · prototype

```
int32 FDMTextureSetBuilderDragDropOperation::GetIndex() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881679)

<a id="sym-881685"></a>

## FDMTextureSetBuilderDragDropOperation::IsMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.h, строка 18 · prototype

```
bool FDMTextureSetBuilderDragDropOperation::IsMaterialProperty() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881680)

<a id="sym-881686"></a>

## FDMTextureSetBuilderDragDropOperation::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderDragDropOperation.h, строка 21 · prototype

```
FCursorReply FDMTextureSetBuilderDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0882.md#sym-881681)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-881687"></a>

## FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 9 · function

```
FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry()
```

AST · строки 9–12

```
10 Инициализирует — : FDMTextureSetBuilderEntry(EDMTextureSetMaterialProperty::BaseColor, nullptr, EDMTextureChannelMask::RGBA)
11 Пустое тело функции.
```

<a id="sym-881688"></a>

## FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 14 · function

```
FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry(EDMTextureSetMaterialProperty InMaterialProperty,UTexture * InTexture,EDMTextureChannelMask InMask)
```

AST · строки 14–19

```
15 Инициализирует — : MaterialProperty(InMaterialProperty) , Texture(InTexture) , ChannelMask(InMask)
18 Пустое тело функции.
```

<a id="sym-881689"></a>

## FDMTextureSetBuilderEntryProvider::FDMTextureSetBuilderEntryProvider

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 21 · function

```
FDMTextureSetBuilderEntryProvider::FDMTextureSetBuilderEntryProvider(const TSharedRef<FDMTextureSetBuilderEntry> & InEntry)
```

AST · строки 21–24

```
22 Инициализирует — : Entry(InEntry)
23 Пустое тело функции.
```

<a id="sym-881690"></a>

## FDMTextureSetBuilderEntryProvider::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 26 · function

```
bool FDMTextureSetBuilderEntryProvider::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-881691"></a>

## FDMTextureSetBuilderEntryProvider::GetBaseStructure

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 31 · function

```
const UStruct * FDMTextureSetBuilderEntryProvider::GetBaseStructure() const
```

Возвращает результат FDMTextureSetBuilderEntry::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FDMTextureSetBuilderEntry::StaticStruct()
```

<a id="sym-881692"></a>

## FDMTextureSetBuilderEntryProvider::GetInstances

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 36 · function

```
void FDMTextureSetBuilderEntryProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 36–42

```
38 Вызывает OutInstances.Add(MakeShared<FStructOnScope>( FDMTextureSetBuilderEntry::StaticStruct(), reinterpret_cast<uint8*>(&Entry.Get()) ))
```

<a id="sym-881693"></a>

## FDMTextureSetBuilderEntryProvider::IsPropertyIndirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.cpp, строка 44 · function

```
bool FDMTextureSetBuilderEntryProvider::IsPropertyIndirection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-881694"></a>

## FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 21 · prototype

```
FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry()
```

[Разбор связанной реализации](symbols-0882.md#sym-881687)

<a id="sym-881695"></a>

## FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 23 · prototype

```
FDMTextureSetBuilderEntry::FDMTextureSetBuilderEntry(EDMTextureSetMaterialProperty InMaterialProperty,UTexture * InTexture,EDMTextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0882.md#sym-881688)

<a id="sym-881696"></a>

## FDMTextureSetBuilderEntryProvider::FDMTextureSetBuilderEntryProvider

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 38 · prototype

```
FDMTextureSetBuilderEntryProvider::FDMTextureSetBuilderEntryProvider(const TSharedRef<FDMTextureSetBuilderEntry> & InEntry)
```

[Разбор связанной реализации](symbols-0882.md#sym-881689)

<a id="sym-881697"></a>

## FDMTextureSetBuilderEntryProvider::~FDMTextureSetBuilderEntryProvider

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 40 · prototype

```
FDMTextureSetBuilderEntryProvider::~FDMTextureSetBuilderEntryProvider()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881698"></a>

## FDMTextureSetBuilderEntryProvider::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 43 · prototype

```
bool FDMTextureSetBuilderEntryProvider::IsValid() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881690)

Комментарий исходника

```
~ Begin IStructureDataProvider
```

<a id="sym-881699"></a>

## FDMTextureSetBuilderEntryProvider::GetBaseStructure

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 44 · prototype

```
const UStruct * FDMTextureSetBuilderEntryProvider::GetBaseStructure() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881691)

<a id="sym-881700"></a>

## FDMTextureSetBuilderEntryProvider::GetInstances

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 45 · prototype

```
void FDMTextureSetBuilderEntryProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881692)

<a id="sym-881701"></a>

## FDMTextureSetBuilderEntryProvider::IsPropertyIndirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/DMTextureSetBuilderEntry.h, строка 46 · prototype

```
bool FDMTextureSetBuilderEntryProvider::IsPropertyIndirection() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881693)

<a id="sym-881702"></a>

## SDMTextureSetBuilder::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 28 · function

```
void SDMTextureSetBuilder::Construct(const FArguments & InArgs,UDMTextureSet * InTextureSet,const TArray<FAssetData> & InAssets,FDMTextureSetBuilderOnComplete InOnComplete)
```

AST · строки 28–158

```
31 Вызывает TextureSet.Reset(InTextureSet)
32 Записывает в Assets значение InAssets
33 Записывает в OnComplete значение InOnComplete
35 Если (!IsValid(InTextureSet))
37   Вызывает OnComplete.ExecuteIfBound(nullptr, /* Was Accepted */ false)
38   Завершает вызов без значения
41 Объявляет — using namespace UE::DynamicMaterialEditor::TextureSet::Private;
43 Записывает в MaterialPropertyGrid значение SNew(SGridPanel)
44 Объявляет — int32 WidthIndex = 0;
45 Объявляет — int32 HeightIndex = 0;
47 Вызывает MaterialProperties.Reserve(InTextureSet->GetTextures().Num())
49 Перебор — for (const TPair<EDMTextureSetMaterialProperty, FDMMaterialTexture>& SetElement : InTextureSet->GetTextures())
51   Объявляет — TSharedRef<FDMTextureSetBuilderEntry> Entry = MakeShared<FDMTextureSetBuilderEntry>( SetElement.Key, SetElement.Value.Texture.LoadSynchronous(), SetElement.Value.TextureChannel );
57   Операция — MaterialPropertyGrid->AddSlot(WidthIndex, HeightIndex) .Padding(5.f) [ GenerateMaterialPropertyCell(Entry, MaterialProperties.Num()) ]
63   Вызывает MaterialProperties.Add(Entry)
65   Операция — ++WidthIndex
67   Если (WidthIndex == WidthMax)
69     Записывает в WidthIndex значение 0
70     Операция — ++HeightIndex
74 Записывает в UnassignedTextureGrid значение SNew(SGridPanel)
76 Вызывает CreateUnassignedTextureSlots()
78 Операция — ChildSlot [ SNew(SBorder) .Padding(5.f) .BorderImage(FDMTextureSetStyle::Get().GetBrush("TextureSetConfig.Window.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 0.f) [ MaterialPropertyGrid.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 0.f) [ SNew(SBorder) .Padding(5.f) .BorderImage(FDMTextureSetStyle::Get().GetBrush("TextureSetConfig.Cell.Background")) [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMTextureSetBuilder::OnAssetDraggedOver) .OnAssetsDropped(this, &SDMTextureSetBuilder::OnAssetsDropped) [ UnassignedTextureGrid.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(10.f, 5.f) [ SNew(SButton) .Text(LOCTEXT("Accept", "Accept")) .ContentPadding(FMargin(5.f, 3.f)) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .OnClicked(this, &SDMTextureSetBuilder::OnAcceptClicked) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(10.f, 5.f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ContentPadding(FMargin(5.f, 3.f)) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked(this, &SDMTextureSetBuilder::OnCancelClicked) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNullWidget::NullWidget ] ] ] ]
```

<a id="sym-881703"></a>

## SDMTextureSetBuilder::SwapTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 160 · function

```
void SDMTextureSetBuilder::SwapTexture(int32 InFromIndex,bool bInIsFromMaterialProperty,int32 InToIndex,bool bInIsToMaterialProperty)
```

AST · строки 160–215

```
162 Если (InFromIndex == InToIndex && bInIsFromMaterialProperty == bInIsToMaterialProperty)
164   Завершает вызов без значения
167 Объявляет — const bool bSwapTextures = !FSlateApplication::Get().GetModifierKeys().IsShiftDown();
169 Объявляет — TSharedPtr<SDMTextureSetBuilderCellBase> FromCell = GetCell(InFromIndex, bInIsFromMaterialProperty);
170 Объявляет — TSharedPtr<SDMTextureSetBuilderCellBase> ToCell = GetCell(InToIndex, bInIsToMaterialProperty);
172 Если (!FromCell.IsValid() || !ToCell.IsValid())
174   Завершает вызов без значения
177 Объявляет — UTexture* FromTexture = FromCell->GetTexture();
179 Если (bSwapTextures)
181   Объявляет — UTexture* ToTexture = ToCell->GetTexture();
183   Вызывает FromCell->SetTexture(ToTexture)
185   Если (bInIsFromMaterialProperty)
187     Записывает в MaterialProperties[InFromIndex]->Texture значение ToTexture
191 Вызывает ToCell->SetTexture(FromTexture)
193 Если (bInIsToMaterialProperty)
195   Записывает в MaterialProperties[InToIndex]->Texture значение FromTexture
198 Если (!bInIsFromMaterialProperty)
200   Вызывает UnassignedTextures.Remove(FromTexture)
203 Если (!bInIsToMaterialProperty)
205   Если (UnassignedTextures.Contains(FromTexture))
207     Вызывает UnassignedTextures.Add(FromTexture)
211 Если (!bInIsFromMaterialProperty || !bInIsToMaterialProperty || !bSwapTextures)
213   Вызывает CreateUnassignedTextureSlots()
```

<a id="sym-881704"></a>

## SDMTextureSetBuilder::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 217 · function

```
void SDMTextureSetBuilder::SetTexture(int32 InIndex,bool bInIsMaterialProperty,UTexture * InTexture)
```

AST · строки 217–241

```
219 Если (!IsValid(InTexture))
221   Завершает вызов без значения
224 Объявляет — TSharedPtr<SDMTextureSetBuilderCellBase> Cell = GetCell(InIndex, bInIsMaterialProperty);
226 Если (!Cell.IsValid())
228   Завершает вызов без значения
231 Вызывает Cell->SetTexture(InTexture)
233 Если (bInIsMaterialProperty)
235   Записывает в MaterialProperties[InIndex]->Texture значение InTexture
238 Вызывает Assets.AddUnique(FAssetData(InTexture))
240 Вызывает CreateUnassignedTextureSlots()
```

<a id="sym-881705"></a>

## SDMTextureSetBuilder::GenerateMaterialPropertyCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 243 · function

```
TSharedRef<SWidget> SDMTextureSetBuilder::GenerateMaterialPropertyCell(const TSharedRef<FDMTextureSetBuilderEntry> & InListItem,int32 InIndex)
```

AST · строки 243–246

```
245 Возвращает SNew(SDMTextureSetBuilderMaterialPropertyCell, SharedThis(this), InListItem, InIndex)
```

<a id="sym-881706"></a>

## SDMTextureSetBuilder::GenerateUnusedTextureCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 248 · function

```
TSharedRef<SWidget> SDMTextureSetBuilder::GenerateUnusedTextureCell(UTexture * InTexture,int32 InIndex)
```

AST · строки 248–251

```
250 Возвращает SNew(SDMTextureSetBuilderUnassignedTextureCell, SharedThis(this), InTexture, InIndex)
```

<a id="sym-881707"></a>

## SDMTextureSetBuilder::OnAcceptClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 253 · function

```
FReply SDMTextureSetBuilder::OnAcceptClicked()
```

AST · строки 253–282

```
255 Объявляет — UDMTextureSet* TextureSetObject = TextureSet.Get();
257 Если (!IsValid(TextureSetObject))
259   Возвращает FReply::Handled()
262 Перебор — for (const TPair<EDMTextureSetMaterialProperty, FDMMaterialTexture>& SetElement : TextureSet->GetTextures())
264   Вызывает TextureSet->SetMaterialTexture(SetElement.Key, {nullptr, EDMTextureChannelMask::RGBA})
267 Перебор — for (const TSharedRef<FDMTextureSetBuilderEntry>& Entry : MaterialProperties)
269   Если (!TextureSet->HasMaterialProperty(Entry->MaterialProperty))
271     Переходит к следующей итерации — continue;
274   Вызывает TextureSet->SetMaterialTexture(Entry->MaterialProperty, {Entry->Texture, Entry->ChannelMask})
277 Записывает в bAccepted значение true
279 Вызывает Close()
281 Возвращает FReply::Handled()
```

<a id="sym-881708"></a>

## SDMTextureSetBuilder::OnCancelClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 284 · function

```
FReply SDMTextureSetBuilder::OnCancelClicked()
```

AST · строки 284–289

```
286 Вызывает Close()
288 Возвращает FReply::Handled()
```

<a id="sym-881709"></a>

## SDMTextureSetBuilder::Close

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 291 · function

```
void SDMTextureSetBuilder::Close()
```

AST · строки 291–299

```
293 Если (TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()))
295   Вызывает CurrentWindow->RequestDestroyWindow()
298 Вызывает OnComplete.ExecuteIfBound(TextureSet.Get(), /* Was Accepted */ bAccepted)
```

<a id="sym-881710"></a>

## SDMTextureSetBuilder::CreateUnassignedTextureSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 301 · function

```
void SDMTextureSetBuilder::CreateUnassignedTextureSlots()
```

AST · строки 301–347

```
303 Объявляет — using namespace UE::DynamicMaterialEditor::TextureSet::Private;
305 Вызывает UnassignedTextures.Empty(TextureSet->GetTextures().Num())
306 Вызывает UnassignedTextureGrid->ClearChildren()
308 Объявляет — int32 WidthIndex = 0;
309 Объявляет — int32 HeightIndex = 0;
311 Перебор — for (const FAssetData& Asset : Assets)
313   Объявляет — UTexture* Texture = Cast<UTexture>(Asset.GetAsset());
315   Если (!Texture || IsTextureAssignedToMaterialProperty(Texture))
317     Переходит к следующей итерации — continue;
320   Операция — UnassignedTextureGrid->AddSlot(WidthIndex, HeightIndex) .Padding(5.f) [ GenerateUnusedTextureCell(Texture, UnassignedTextures.Num()) ]
326   Вызывает UnassignedTextures.Add(Texture)
328   Операция — ++WidthIndex
330   Если (WidthIndex == WidthMax)
332     Записывает в WidthIndex значение 0
333     Операция — ++HeightIndex
337 Если (UnassignedTextures.IsEmpty())
339   Операция — UnassignedTextureGrid->AddSlot(WidthIndex, HeightIndex) .Padding(5.f) [ GenerateUnusedTextureCell(nullptr, UnassignedTextures.Num()) ]
345   Вызывает UnassignedTextures.Add(nullptr)
```

<a id="sym-881711"></a>

## SDMTextureSetBuilder::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 349 · function

```
bool SDMTextureSetBuilder::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

AST · строки 349–362

```
351 Перебор — for (const FAssetData& Asset : InAssets)
353   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
355   Если (AssetClass && AssetClass->IsChildOf(UTexture::StaticClass()))
357     Возвращает true
361 Возвращает false
```

<a id="sym-881712"></a>

## SDMTextureSetBuilder::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 364 · function

```
void SDMTextureSetBuilder::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

AST · строки 364–384

```
366 Если (TSharedPtr<FDMTextureSetBuilderDragDropOperation> BuilderOperation = InDragDropEvent.GetOperationAs<FDMTextureSetBuilderDragDropOperation>())
368   Если (BuilderOperation->IsMaterialProperty())
370     Если (TSharedPtr<SDMTextureSetBuilderCellBase> FromCell = GetCell(BuilderOperation->GetIndex(), /* Is Material Property */ true))
372       Если (UTexture* Texture = FromCell->GetTexture())
374         Вызывает FromCell->SetTexture(nullptr)
376         Если (!UnassignedTextures.Contains(Texture))
378           Вызывает CreateUnassignedTextureSlots()
```

<a id="sym-881713"></a>

## SDMTextureSetBuilder::GetCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 386 · function

```
TSharedPtr<SDMTextureSetBuilderCellBase> SDMTextureSetBuilder::GetCell(int32 InIndex,bool bInIsMaterialProperty) const
```

AST · строки 386–398

```
388 Объявляет — FChildren* Children = bInIsMaterialProperty ? MaterialPropertyGrid->GetChildren() : UnassignedTextureGrid->GetChildren();
390 Операция — ;
392 Если (InIndex >= Children->Num())
394   Возвращает nullptr
397 Возвращает StaticCastSharedRef<SDMTextureSetBuilderCellBase>(Children->GetChildAt(InIndex))
```

<a id="sym-881714"></a>

## SDMTextureSetBuilder::GetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 400 · function

```
UTexture * SDMTextureSetBuilder::GetTexture(int32 InIndex,bool bInIsMaterialProperty) const
```

AST · строки 400–408

```
402 Если (TSharedPtr<SDMTextureSetBuilderCellBase> Cell = GetCell(InIndex, bInIsMaterialProperty))
404   Возвращает Cell->GetTexture()
407 Возвращает nullptr
```

<a id="sym-881715"></a>

## SDMTextureSetBuilder::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 410 · function

```
void SDMTextureSetBuilder::SetTexture(int32 InIndex,bool bInIsMaterialProperty,UTexture * InTexture) const
```

AST · строки 410–416

```
412 Если (TSharedPtr<SDMTextureSetBuilderCellBase> Cell = GetCell(InIndex, bInIsMaterialProperty))
414   Вызывает Cell->SetTexture(InTexture)
```

<a id="sym-881716"></a>

## SDMTextureSetBuilder::IsTextureAssignedToMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.cpp, строка 418 · function

```
bool SDMTextureSetBuilder::IsTextureAssignedToMaterialProperty(UTexture * InTexture) const
```

AST · строки 418–434

```
420 Объявляет — FChildren* Children = MaterialPropertyGrid->GetChildren();
421 Объявляет — const int32 ChildCount = Children->Num();
423 Цикл — for (int32 Index = 0; Index < ChildCount; ++Index)
425   Объявляет — TSharedRef<SDMTextureSetBuilderCellBase> Cell = StaticCastSharedRef<SDMTextureSetBuilderCellBase>(Children->GetChildAt(Index));
427   Если (Cell->GetTexture() == InTexture)
429     Возвращает true
433 Возвращает false
```

<a id="sym-881717"></a>

## SDMTextureSetBuilder::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 21 · function

```
SDMTextureSetBuilder::SLATE_BEGIN_ARGS(SDMTextureSetBuilder)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-881718"></a>

## SDMTextureSetBuilder::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 25 · prototype

```
void SDMTextureSetBuilder::Construct(const FArguments & InArgs,UDMTextureSet * InTextureSet,const TArray<FAssetData> & InAssets,FDMTextureSetBuilderOnComplete InOnComplete)
```

[Разбор связанной реализации](symbols-0882.md#sym-881702)

<a id="sym-881719"></a>

## SDMTextureSetBuilder::WasAccepted

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 27 · function

```
bool SDMTextureSetBuilder::WasAccepted() const
```

AST · строки 27–27

```
27 Возвращает bAccepted
```

<a id="sym-881720"></a>

## SDMTextureSetBuilder::SwapTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 29 · prototype

```
void SDMTextureSetBuilder::SwapTexture(int32 InFromIndex,bool bInIsFromMaterialProperty,int32 InToIndex,bool bInIsToMaterialProperty)
```

[Разбор связанной реализации](symbols-0882.md#sym-881703)

<a id="sym-881721"></a>

## SDMTextureSetBuilder::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 31 · prototype

```
void SDMTextureSetBuilder::SetTexture(int32 InIndex,bool bInIsMaterialProperty,UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881704)

<a id="sym-881722"></a>

## SDMTextureSetBuilder::GenerateMaterialPropertyCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 44 · prototype

```
TSharedRef<SWidget> SDMTextureSetBuilder::GenerateMaterialPropertyCell(const TSharedRef<FDMTextureSetBuilderEntry> & InListItem,int32 InIndex)
```

[Разбор связанной реализации](symbols-0882.md#sym-881705)

<a id="sym-881723"></a>

## SDMTextureSetBuilder::GenerateUnusedTextureCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 46 · prototype

```
TSharedRef<SWidget> SDMTextureSetBuilder::GenerateUnusedTextureCell(UTexture * InTexture,int32 InIndex)
```

[Разбор связанной реализации](symbols-0882.md#sym-881706)

<a id="sym-881724"></a>

## SDMTextureSetBuilder::OnAcceptClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 48 · prototype

```
FReply SDMTextureSetBuilder::OnAcceptClicked()
```

[Разбор связанной реализации](symbols-0882.md#sym-881707)

<a id="sym-881725"></a>

## SDMTextureSetBuilder::OnCancelClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 50 · prototype

```
FReply SDMTextureSetBuilder::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0882.md#sym-881708)

<a id="sym-881726"></a>

## SDMTextureSetBuilder::Close

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 52 · prototype

```
void SDMTextureSetBuilder::Close()
```

[Разбор связанной реализации](symbols-0882.md#sym-881709)

<a id="sym-881727"></a>

## SDMTextureSetBuilder::CreateUnassignedTextureSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 54 · prototype

```
void SDMTextureSetBuilder::CreateUnassignedTextureSlots()
```

[Разбор связанной реализации](symbols-0882.md#sym-881710)

<a id="sym-881728"></a>

## SDMTextureSetBuilder::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 56 · prototype

```
bool SDMTextureSetBuilder::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881711)

<a id="sym-881729"></a>

## SDMTextureSetBuilder::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 58 · prototype

```
void SDMTextureSetBuilder::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881712)

<a id="sym-881730"></a>

## SDMTextureSetBuilder::GetCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 60 · prototype

```
TSharedPtr<SDMTextureSetBuilderCellBase> SDMTextureSetBuilder::GetCell(int32 InIndex,bool bInIsMaterialProperty) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881713)

<a id="sym-881731"></a>

## SDMTextureSetBuilder::GetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 62 · prototype

```
UTexture * SDMTextureSetBuilder::GetTexture(int32 InIndex,bool bInIsMaterialProperty) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881714)

<a id="sym-881732"></a>

## SDMTextureSetBuilder::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 64 · prototype

```
void SDMTextureSetBuilder::SetTexture(int32 InIndex,bool bInIsMaterialProperty,UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881715)

<a id="sym-881733"></a>

## SDMTextureSetBuilder::IsTextureAssignedToMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilder.h, строка 66 · prototype

```
bool SDMTextureSetBuilder::IsTextureAssignedToMaterialProperty(UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881716)

<a id="sym-881734"></a>

## SDMTextureSetBuilderCellBase::SDMTextureSetBuilderCellBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 15 · function

```
SDMTextureSetBuilderCellBase::SDMTextureSetBuilderCellBase()
```

AST · строки 15–19

```
16 Инициализирует — : Index(-1) , bIsMaterialProperty(false)
18 Пустое тело функции.
```

<a id="sym-881735"></a>

## SDMTextureSetBuilderCellBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 21 · function

```
void SDMTextureSetBuilderCellBase::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,UTexture * InTexture,int32 InIndex,bool bInIsMaterialProperty)
```

AST · строки 21–28

```
24 Записывает в TextureSetBuilderWeak значение InTextureSetBuilder
25 Вызывает Texture.Reset(InTexture)
26 Записывает в Index значение InIndex
27 Записывает в bIsMaterialProperty значение bInIsMaterialProperty
```

<a id="sym-881736"></a>

## SDMTextureSetBuilderCellBase::GetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 30 · function

```
UTexture * SDMTextureSetBuilderCellBase::GetTexture() const
```

Возвращает результат Texture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Texture.Get()
```

<a id="sym-881737"></a>

## SDMTextureSetBuilderCellBase::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 35 · function

```
void SDMTextureSetBuilderCellBase::SetTexture(UTexture * InTexture)
```

Передаёт управление Texture.Reset с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Texture.Reset(InTexture)
```

<a id="sym-881738"></a>

## SDMTextureSetBuilderCellBase::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 40 · function

```
FReply SDMTextureSetBuilderCellBase::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 40–48

```
42 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && Texture.IsValid())
44   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
47 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-881739"></a>

## SDMTextureSetBuilderCellBase::OnDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 50 · function

```
FReply SDMTextureSetBuilderCellBase::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 50–59

```
52 Объявляет — const TSharedRef<FDMTextureSetBuilderDragDropOperation> Operation = FDMTextureSetBuilderDragDropOperation::New( FAssetData(Texture.Get()), Index, bIsMaterialProperty );
58 Возвращает FReply::Handled().BeginDragDrop(Operation)
```

<a id="sym-881740"></a>

## SDMTextureSetBuilderCellBase::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 61 · function

```
bool SDMTextureSetBuilderCellBase::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

AST · строки 61–74

```
63 Перебор — for (const FAssetData& Asset : InAssets)
65   Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
67   Если (AssetClass && AssetClass->IsChildOf(UTexture::StaticClass()))
69     Возвращает true
73 Возвращает false
```

<a id="sym-881741"></a>

## SDMTextureSetBuilderCellBase::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 76 · function

```
void SDMTextureSetBuilderCellBase::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

AST · строки 76–112

```
78 Если (TSharedPtr<SDMTextureSetBuilder> TextureSetBuilder = TextureSetBuilderWeak.Pin())
80   Если (TSharedPtr<FDMTextureSetBuilderDragDropOperation> BuilderOperation = InDragDropEvent.GetOperationAs<FDMTextureSetBuilderDragDropOperation>())
82     Вызывает TextureSetBuilder->SwapTexture( BuilderOperation->GetIndex(), BuilderOperation->IsMaterialProperty(), Index, bIsMaterialProperty )
89   Иначе
89     Если (TSharedPtr<FAssetDragDropOp> AssetOperation = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
91       Перебор — for (const FAssetData& Asset : AssetOperation->GetAssets())
93         Объявляет — UClass* AssetClass = Asset.GetClass(EResolveClass::Yes);
95         Если (AssetClass && AssetClass->IsChildOf(UTexture::StaticClass()))
97           Если (UTexture* AssetTexture = Cast<UTexture>(Asset.GetAsset()))
99             Вызывает TextureSetBuilder->SetTexture( Index, bIsMaterialProperty, AssetTexture )
106             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-881742"></a>

## SDMTextureSetBuilderCellBase::GetImageVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 114 · function

```
EVisibility SDMTextureSetBuilderCellBase::GetImageVisibility() const
```

AST · строки 114–117

```
116 Возвращает Texture.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-881743"></a>

## SDMTextureSetBuilderCellBase::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 119 · function

```
FText SDMTextureSetBuilderCellBase::GetToolTipText() const
```

AST · строки 119–131

```
121 Объявляет — UTexture* TextureObject = Texture.Get();
123 Если (!TextureObject)
125   Возвращает LOCTEXT("NoTexture", "Texture slot empty.")
128 Объявляет — const FText Format = LOCTEXT("TextureTooltipFormat", "{0}\n\nDrag to another slot to swap textures. Hold shift when dropping to overwrite.");
130 Возвращает FText::Format(Format, FText::FromString(TextureObject->GetPathName()))
```

<a id="sym-881744"></a>

## SDMTextureSetBuilderCellBase::GetTextureName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.cpp, строка 133 · function

```
FText SDMTextureSetBuilderCellBase::GetTextureName() const
```

AST · строки 133–143

```
135 Объявляет — UTexture* TextureObject = Texture.Get();
137 Если (!TextureObject)
139   Возвращает LOCTEXT("-", "-")
142 Возвращает FText::FromString(TextureObject->GetName())
```

<a id="sym-881745"></a>

## SDMTextureSetBuilderCellBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 16 · function

```
SDMTextureSetBuilderCellBase::SLATE_BEGIN_ARGS(SDMTextureSetBuilderCellBase)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-881746"></a>

## SDMTextureSetBuilderCellBase::SDMTextureSetBuilderCellBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 20 · prototype

```
SDMTextureSetBuilderCellBase::SDMTextureSetBuilderCellBase()
```

[Разбор связанной реализации](symbols-0882.md#sym-881734)

<a id="sym-881747"></a>

## SDMTextureSetBuilderCellBase::~SDMTextureSetBuilderCellBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 22 · prototype

```
SDMTextureSetBuilderCellBase::~SDMTextureSetBuilderCellBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881748"></a>

## SDMTextureSetBuilderCellBase::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 24 · prototype

```
void SDMTextureSetBuilderCellBase::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,UTexture * InTexture,int32 InIndex,bool bInIsMaterialProperty)
```

[Разбор связанной реализации](symbols-0882.md#sym-881735)

<a id="sym-881749"></a>

## SDMTextureSetBuilderCellBase::GetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 27 · prototype

```
UTexture * SDMTextureSetBuilderCellBase::GetTexture() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881736)

<a id="sym-881750"></a>

## SDMTextureSetBuilderCellBase::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 29 · prototype

```
void SDMTextureSetBuilderCellBase::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881737)

<a id="sym-881751"></a>

## SDMTextureSetBuilderCellBase::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 32 · prototype

```
FReply SDMTextureSetBuilderCellBase::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0882.md#sym-881738)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-881752"></a>

## SDMTextureSetBuilderCellBase::OnDragDetected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 33 · prototype

```
FReply SDMTextureSetBuilderCellBase::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0882.md#sym-881739)

<a id="sym-881753"></a>

## SDMTextureSetBuilderCellBase::OnAssetDraggedOver

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 42 · prototype

```
bool SDMTextureSetBuilderCellBase::OnAssetDraggedOver(TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881740)

<a id="sym-881754"></a>

## SDMTextureSetBuilderCellBase::OnAssetsDropped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 44 · prototype

```
void SDMTextureSetBuilderCellBase::OnAssetsDropped(const FDragDropEvent & InDragDropEvent,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881741)

<a id="sym-881755"></a>

## SDMTextureSetBuilderCellBase::GetImageVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 46 · prototype

```
EVisibility SDMTextureSetBuilderCellBase::GetImageVisibility() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881742)

<a id="sym-881756"></a>

## SDMTextureSetBuilderCellBase::GetToolTipText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 48 · prototype

```
FText SDMTextureSetBuilderCellBase::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881743)

<a id="sym-881757"></a>

## SDMTextureSetBuilderCellBase::GetTextureName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderCellBase.h, строка 50 · prototype

```
FText SDMTextureSetBuilderCellBase::GetTextureName() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881744)

<a id="sym-881758"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SDMTextureSetBuilderMaterialPropertyCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 37 · function

```
SDMTextureSetBuilderMaterialPropertyCell::SDMTextureSetBuilderMaterialPropertyCell()
```

AST · строки 37–40

```
38 Инициализирует — : MaterialBrush(FSlateMaterialBrush(FVector2D(120.f)))
39 Пустое тело функции.
```

<a id="sym-881759"></a>

## SDMTextureSetBuilderMaterialPropertyCell::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 42 · function

```
void SDMTextureSetBuilderMaterialPropertyCell::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,const TSharedRef<FDMTextureSetBuilderEntry> & InEntry,int32 InIndex)
```

AST · строки 42–147

```
45 Вызывает SDMTextureSetBuilderCellBase::Construct( SDMTextureSetBuilderCellBase::FArguments(), InTextureSetBuilder, InEntry->Texture, InIndex, /* Is Material Property */ true )
53 Записывает в Entry значение InEntry
55 Объявляет — UEnum* MaterialPropertyEnum = StaticEnum<EDMTextureSetMaterialProperty>();
57 Если (!MaterialPropertyEnum)
59   Завершает вызов без значения
62 Вызывает SetMaterialForChannelMask()
64 Записывает в EntryProvider значение MakeShared<FDMTextureSetBuilderEntryProvider>(InEntry)
66 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
68 Объявляет — FSinglePropertyParams InitParams;
69 Записывает в InitParams.NotifyHook значение this
70 Записывает в InitParams.NamePlacement значение EPropertyNamePlacement::Hidden
72 Объявляет — TSharedPtr<ISinglePropertyView> PropertyView = PropertyEditorModule.CreateSingleProperty( EntryProvider.ToSharedRef(), GET_MEMBER_NAME_CHECKED(FDMTextureSetBuilderEntry, ChannelMask), InitParams );
78 Если (!PropertyView.IsValid())
80   Завершает вызов без значения
83 Вызывает PropertyView->SetEnabled(TAttribute<bool>::CreateSP(this, &SDMTextureSetBuilderMaterialPropertyCell::GetPropertyEnabled))
85 Операция — ChildSlot [ SNew(SBorder) .Padding(10.f) .BorderImage(FDMTextureSetStyle::Get().GetBrush("TextureSetConfig.Cell.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(STextBlock) .Text(MaterialPropertyEnum->GetDisplayNameTextByValue(static_cast<int64>(Entry->MaterialProperty))) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(SAssetDropTarget) .OnAreAssetsAcceptableForDrop(this, &SDMTextureSetBuilderMaterialPropertyCell::OnAssetDraggedOver) .OnAssetsDropped(this, &SDMTextureSetBuilderMaterialPropertyCell::OnAssetsDropped) [ SNew(SOverlay) .ToolTipText(this, &SDMTextureSetBuilderMaterialPropertyCell::GetToolTipText) + SOverlay::Slot() [ SNew(SImage) .Image(&MaterialBrush) .DesiredSizeOverride(FVector2D(120.f)) .Visibility(this, &SDMTextureSetBuilderMaterialPropertyCell::GetImageVisibility) ] + SOverlay::Slot() .Padding(5.f) [ SNew(STextBlock) .Text(this, &SDMTextureSetBuilderMaterialPropertyCell::GetTextureName) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .WrapTextAt(110.f) .Font(FAppStyle::GetFontStyle("TinyText")) .Visibility(this, &SDMTextureSetBuilderMaterialPropertyCell::GetTextureNameVisibility) .HighlightText(this, &SDMTextureSetBuilderMaterialPropertyCell::GetTextureName) .HighlightColor(FDMTextureSetStyle::Get().GetColor(TEXT("TextureSetConfig.TextureNameHighlight.Color"))) .HighlightShape(FDMTextureSetStyle::Get().GetBrush(TEXT("TextureSetConfig.TextureNameHighlight.Background"))) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.f, 0.f, 0.f, 0.f) [ PropertyView.ToSharedRef() ] ] ]
```

<a id="sym-881760"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 149 · function

```
void SDMTextureSetBuilderMaterialPropertyCell::SetTexture(UTexture * InTexture)
```

AST · строки 149–159

```
151 Вызывает SDMTextureSetBuilderCellBase::SetTexture(InTexture)
153 Объявляет — using namespace UE::DynamicMaterial::TextureSet::Private;
155 Если (UMaterialInstanceDynamic* MIDObject = MID.Get())
157   Вызывает MIDObject->SetTextureParameterValue(Parameter_Texture, InTexture)
```

<a id="sym-881761"></a>

## SDMTextureSetBuilderMaterialPropertyCell::GetPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 161 · function

```
bool SDMTextureSetBuilderMaterialPropertyCell::GetPropertyEnabled() const
```

Возвращает результат Texture.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Texture.IsValid()
```

<a id="sym-881762"></a>

## SDMTextureSetBuilderMaterialPropertyCell::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 166 · function

```
void SDMTextureSetBuilderMaterialPropertyCell::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 166–172

```
168 Если (InPropertyThatChanged && InPropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(FDMTextureSetBuilderEntry, ChannelMask))
170   Вызывает SetMaterialForChannelMask()
```

<a id="sym-881763"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SetMaterialForChannelMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 174 · function

```
void SDMTextureSetBuilderMaterialPropertyCell::SetMaterialForChannelMask()
```

AST · строки 174–225

```
176 Объявляет — using namespace UE::DynamicMaterial::TextureSet::Private;
178 Объявляет — UMaterial* ParentMaterial = nullptr;
180 Выбор ветви — switch (Entry->ChannelMask)
182   Ветка EDMTextureChannelMask::Red
183     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_Red)
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EDMTextureChannelMask::Green
187     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_Green)
188     Выходит из ближайшего цикла или switch — break;
190   Ветка EDMTextureChannelMask::Blue
191     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_Blue)
192     Выходит из ближайшего цикла или switch — break;
194   Ветка EDMTextureChannelMask::Alpha
195     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_Alpha)
196     Выходит из ближайшего цикла или switch — break;
198   Ветка EDMTextureChannelMask::RGB
199     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_RGB)
200     Выходит из ближайшего цикла или switch — break;
202   Ветка EDMTextureChannelMask::RGBA
203     Записывает в ParentMaterial значение LoadObject<UMaterial>(GetTransientPackage(), Material_All)
204     Выходит из ближайшего цикла или switch — break;
207 Если (!ParentMaterial)
209   Завершает вызов без значения
212 Объявляет — UMaterialInstanceDynamic* MIDObject = MID.Get();
214 Если (!MIDObject || MIDObject->Parent != ParentMaterial)
216   Записывает в MIDObject значение UMaterialInstanceDynamic::Create(ParentMaterial, GetTransientPackage())
217   Вызывает MID.Reset(MIDObject)
220 Если (MIDObject)
222   Вызывает MIDObject->SetTextureParameterValue(Parameter_Texture, Texture.Get())
223   Вызывает MaterialBrush.SetMaterial(MIDObject)
```

<a id="sym-881764"></a>

## SDMTextureSetBuilderMaterialPropertyCell::GetTextureNameVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.cpp, строка 227 · function

```
EVisibility SDMTextureSetBuilderMaterialPropertyCell::GetTextureNameVisibility() const
```

AST · строки 227–232

```
229 Возвращает Texture.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-881765"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 18 · function

```
SDMTextureSetBuilderMaterialPropertyCell::SLATE_BEGIN_ARGS(SDMTextureSetBuilderMaterialPropertyCell)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-881766"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SDMTextureSetBuilderMaterialPropertyCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 22 · prototype

```
SDMTextureSetBuilderMaterialPropertyCell::SDMTextureSetBuilderMaterialPropertyCell()
```

[Разбор связанной реализации](symbols-0882.md#sym-881758)

<a id="sym-881767"></a>

## SDMTextureSetBuilderMaterialPropertyCell::~SDMTextureSetBuilderMaterialPropertyCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 24 · prototype

```
SDMTextureSetBuilderMaterialPropertyCell::~SDMTextureSetBuilderMaterialPropertyCell()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881768"></a>

## SDMTextureSetBuilderMaterialPropertyCell::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 26 · prototype

```
void SDMTextureSetBuilderMaterialPropertyCell::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,const TSharedRef<FDMTextureSetBuilderEntry> & InEntry,int32 InIndex)
```

[Разбор связанной реализации](symbols-0882.md#sym-881759)

<a id="sym-881769"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 30 · prototype

```
void SDMTextureSetBuilderMaterialPropertyCell::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881760)

Комментарий исходника

```
~ Begin SDMTextureSetBuilderCellBase
```

<a id="sym-881770"></a>

## SDMTextureSetBuilderMaterialPropertyCell::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 34 · prototype

```
void SDMTextureSetBuilderMaterialPropertyCell::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0882.md#sym-881762)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-881771"></a>

## SDMTextureSetBuilderMaterialPropertyCell::GetPropertyEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 43 · prototype

```
bool SDMTextureSetBuilderMaterialPropertyCell::GetPropertyEnabled() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881761)

<a id="sym-881772"></a>

## SDMTextureSetBuilderMaterialPropertyCell::SetMaterialForChannelMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 45 · prototype

```
void SDMTextureSetBuilderMaterialPropertyCell::SetMaterialForChannelMask()
```

[Разбор связанной реализации](symbols-0882.md#sym-881763)

<a id="sym-881773"></a>

## SDMTextureSetBuilderMaterialPropertyCell::GetTextureNameVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderMaterialPropertyCell.h, строка 47 · prototype

```
EVisibility SDMTextureSetBuilderMaterialPropertyCell::GetTextureNameVisibility() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881764)

<a id="sym-881774"></a>

## SDMTextureSetBuilderUnassignedTextureCell::SDMTextureSetBuilderUnassignedTextureCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.cpp, строка 16 · function

```
SDMTextureSetBuilderUnassignedTextureCell::SDMTextureSetBuilderUnassignedTextureCell()
```

AST · строки 16–19

```
17 Инициализирует — : TextureBrush(FSlateImageBrush((UObject*)nullptr, FVector2D(120.f)))
18 Пустое тело функции.
```

<a id="sym-881775"></a>

## SDMTextureSetBuilderUnassignedTextureCell::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.cpp, строка 21 · function

```
void SDMTextureSetBuilderUnassignedTextureCell::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,UTexture * InTexture,int32 InIndex)
```

AST · строки 21–81

```
24 Вызывает SDMTextureSetBuilderCellBase::Construct( SDMTextureSetBuilderCellBase::FArguments(), InTextureSetBuilder, InTexture, InIndex, /* Material Property */ false )
32 Записывает в TextureSetBuilderWeak значение InTextureSetBuilder
33 Записывает в Index значение InIndex
35 Вызывает TextureBrush.SetResourceObject(InTexture)
37 Операция — ChildSlot [ SNew(SVerticalBox) .Visibility(this, &SDMTextureSetBuilderUnassignedTextureCell::GetImageVisibility) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(STextBlock) .Text(LOCTEXT("Unassigned", "Unassigned")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(SOverlay) .ToolTipText(this, &SDMTextureSetBuilderUnassignedTextureCell::GetToolTipText) + SOverlay::Slot() [ SNew(SImage) .Image(&TextureBrush) .DesiredSizeOverride(FVector2D(120.f)) .Visibility(this, &SDMTextureSetBuilderUnassignedTextureCell::GetImageVisibility) ] + SOverlay::Slot() .Padding(5.f) [ SNew(STextBlock) .Text(this, &SDMTextureSetBuilderUnassignedTextureCell::GetTextureName) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .WrapTextAt(110.f) .Font(FAppStyle::GetFontStyle("TinyText")) .HighlightText(this, &SDMTextureSetBuilderUnassignedTextureCell::GetTextureName) .HighlightColor(FDMTextureSetStyle::Get().GetColor(TEXT("TextureSetConfig.TextureNameHighlight.Color"))) .HighlightShape(FDMTextureSetStyle::Get().GetBrush(TEXT("TextureSetConfig.TextureNameHighlight.Background"))) ] ] ]
```

<a id="sym-881776"></a>

## SDMTextureSetBuilderUnassignedTextureCell::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.cpp, строка 83 · function

```
void SDMTextureSetBuilderUnassignedTextureCell::SetTexture(UTexture * InTexture)
```

AST · строки 83–88

```
85 Вызывает SDMTextureSetBuilderCellBase::SetTexture(InTexture)
87 Вызывает TextureBrush.SetResourceObject(InTexture)
```

<a id="sym-881777"></a>

## SDMTextureSetBuilderUnassignedTextureCell::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.h, строка 14 · function

```
SDMTextureSetBuilderUnassignedTextureCell::SLATE_BEGIN_ARGS(SDMTextureSetBuilderUnassignedTextureCell)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-881778"></a>

## SDMTextureSetBuilderUnassignedTextureCell::SDMTextureSetBuilderUnassignedTextureCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.h, строка 18 · prototype

```
SDMTextureSetBuilderUnassignedTextureCell::SDMTextureSetBuilderUnassignedTextureCell()
```

[Разбор связанной реализации](symbols-0882.md#sym-881774)

<a id="sym-881779"></a>

## SDMTextureSetBuilderUnassignedTextureCell::~SDMTextureSetBuilderUnassignedTextureCell

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.h, строка 20 · prototype

```
SDMTextureSetBuilderUnassignedTextureCell::~SDMTextureSetBuilderUnassignedTextureCell()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-881780"></a>

## SDMTextureSetBuilderUnassignedTextureCell::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.h, строка 22 · prototype

```
void SDMTextureSetBuilderUnassignedTextureCell::Construct(const FArguments & InArgs,const TSharedRef<SDMTextureSetBuilder> & InTextureSetBuilder,UTexture * InTexture,int32 InIndex)
```

[Разбор связанной реализации](symbols-0882.md#sym-881775)

<a id="sym-881781"></a>

## SDMTextureSetBuilderUnassignedTextureCell::SetTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Private/Widgets/SDMTextureSetBuilderUnassignedTextureCell.h, строка 26 · prototype

```
void SDMTextureSetBuilderUnassignedTextureCell::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0882.md#sym-881776)

Комментарий исходника

```
~ Begin SDMTextureSetBuilderCellBase
```

<a id="sym-881782"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetBlueprintFunctionLibrary.h, строка 13 · prototype

```
DECLARE_DELEGATE_TwoParams(FDMTextureSetBuilderOnComplete,UDMTextureSet *,bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FDMTextureSetBuilderOnComplete,UDMTextureSet *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-881783"></a>

## UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetBlueprintFunctionLibrary.h, строка 30 · prototype

```
UDMTextureSet * UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssets(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0882.md#sym-881639)

Комментарий исходника

```
Uses the filters from the Texture Set Settings to create a Texture Set based on the given assets.
@param InAssets The texture assets to assign to the texture slot.
@return A new texture set or nullptr if no textures were filtered.
```

<a id="sym-881784"></a>

## UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetBlueprintFunctionLibrary.h, строка 38 · prototype

```
void UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive(const TArray<FAssetData> & InAssets,FDMTextureSetBuilderOnComplete InOnComplete)
```

[Разбор связанной реализации](symbols-0882.md#sym-881640)

Комментарий исходника

```
Uses the filters from the Texture Set Settings to create a Texture Set based on the given assets
and presents the user with a UI to confirm slot assignments.
@param InAssets The texture assets to assign to the texture slot.
@param InOnComplete Called when the interactive panel is closed, successful or not.
```

<a id="sym-881785"></a>

## FDMTextureSetContentBrowserIntegration::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetContentBrowserIntegration.h, строка 16 · prototype

```
FDMTextureSetContentBrowserIntegration::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPopulateMenu,FMenuBuilder & InMenuBuilder,const TArray<FAssetData> & InSelectedAssets)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPopulateMenu,FMenuBuilder & InMenuBuilder,const TArray<FAssetData> & InSelectedAssets). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-881786"></a>

## UDMTextureSetFactory::UDMTextureSetFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetFactory.h, строка 15 · prototype

```
UDMTextureSetFactory::UDMTextureSetFactory()
```

[Разбор связанной реализации](symbols-0882.md#sym-881656)

<a id="sym-881787"></a>

## UDMTextureSetFactory::FactoryCreateNew

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetFactory.h, строка 18 · prototype

```
UObject * UDMTextureSetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0882.md#sym-881657)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-881788"></a>

## UDMTextureSetFactory::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetFactory.h, строка 20 · prototype

```
FText UDMTextureSetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881658)

<a id="sym-881789"></a>

## UDMTextureSetFactory::GetToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/Public/DMTextureSetFactory.h, строка 21 · prototype

```
FText UDMTextureSetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881659)

<a id="sym-881790"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FEpicStageAppModule,EpicStageApp)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-881791"></a>

## FEpicStageAppModule::StartupModule

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.cpp, строка 8 · function

```
void FEpicStageAppModule::StartupModule()
```

AST · строки 8–28

```
10 Объявляет — IWebRemoteControlModule& WebRemoteControl = FModuleManager::LoadModuleChecked<IWebRemoteControlModule>("WebRemoteControl");
11 Вызывает RouteHandler.RegisterRoutes(WebRemoteControl)
13 Если (!IsRunningCommandlet())
15   Если (WebRemoteControl.IsWebSocketServerRunning())
17     Вызывает StageAppBeaconReceiver.Startup()
19   Иначе
22     Записывает в WebSocketServerStartedDelegate значение WebRemoteControl.OnWebSocketServerStarted().AddLambda([this](uint32) { StageAppBeaconReceiver.Startup(); })
```

<a id="sym-881792"></a>

## FEpicStageAppModule::StartupModule::__anone4f4f72e0102

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.cpp, строка 23 · function

```
FEpicStageAppModule::StartupModule::__anone4f4f72e0102(uint32)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [this]
24 Вызывает StageAppBeaconReceiver.Startup()
```

<a id="sym-881793"></a>

## FEpicStageAppModule::ShutdownModule

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.cpp, строка 30 · function

```
void FEpicStageAppModule::ShutdownModule()
```

AST · строки 30–43

```
32 Если (IWebRemoteControlModule* WebRemoteControl = FModuleManager::GetModulePtr<IWebRemoteControlModule>("WebRemoteControl"))
34   Вызывает RouteHandler.UnregisterRoutes(*WebRemoteControl)
36   Если (WebSocketServerStartedDelegate.IsValid())
38     Вызывает WebRemoteControl->OnWebSocketServerStarted().Remove(WebSocketServerStartedDelegate)
42 Вызывает StageAppBeaconReceiver.Shutdown()
```

<a id="sym-881794"></a>

## FEpicStageAppModule::StartupModule

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.h, строка 15 · prototype

```
void FEpicStageAppModule::StartupModule()
```

[Разбор связанной реализации](symbols-0882.md#sym-881791)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-881795"></a>

## FEpicStageAppModule::ShutdownModule

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/EpicStageApp.h, строка 16 · prototype

```
void FEpicStageAppModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0882.md#sym-881793)

<a id="sym-881796"></a>

## FStageAppBeaconReceiver::FStageAppBeaconReceiver

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 22 · function

```
FStageAppBeaconReceiver::FStageAppBeaconReceiver()
```

AST · строки 22–29

```
23 Инициализирует — : FDiscoveryBeaconReceiver( TEXT("StageAppBeaconResponder"), StageAppBeaconReceiverConstants::ProtocolIdentifier, StageAppBeaconReceiverConstants::ProtocolVersion )
28 Пустое тело функции.
```

<a id="sym-881797"></a>

## FStageAppBeaconReceiver::Startup

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 31 · function

```
void FStageAppBeaconReceiver::Startup()
```

AST · строки 31–36

```
33 Записывает в WebsocketPort значение GetDefault<URemoteControlSettings>()->RemoteControlWebSocketServerPort
35 Вызывает FDiscoveryBeaconReceiver::Startup()
```

<a id="sym-881798"></a>

## FStageAppBeaconReceiver::GetDiscoveryAddress

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 38 · function

```
bool FStageAppBeaconReceiver::GetDiscoveryAddress(FIPv4Address & OutAddress) const
```

AST · строки 38–50

```
40 Объявляет — const UStageAppSettings& Settings = *GetDefault<UStageAppSettings>();
41 Объявляет — FIPv4Address DiscoveryAddress;
42 Если (!FIPv4Address::Parse(Settings.DiscoveryEndpoint, DiscoveryAddress))
44   Вызывает UE_LOGF(LogRemoteControl, Error, "Failed to parse Stage App discovery endpoint address \"%ls\"", *Settings.DiscoveryEndpoint)
45   Возвращает false
48 Записывает в OutAddress значение DiscoveryAddress
49 Возвращает true
```

<a id="sym-881799"></a>

## FStageAppBeaconReceiver::GetDiscoveryPort

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 52 · function

```
int32 FStageAppBeaconReceiver::GetDiscoveryPort() const
```

AST · строки 52–56

```
54 Объявляет — const UStageAppSettings& Settings = *GetDefault<UStageAppSettings>();
55 Возвращает Settings.DiscoveryPort
```

<a id="sym-881800"></a>

## FStageAppBeaconReceiver::MakeBeaconResponse

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 58 · function

```
bool FStageAppBeaconReceiver::MakeBeaconResponse(uint8 BeaconProtocolVersion,FArrayReader & InMessageData,FArrayWriter & OutResponseData) const
```

AST · строки 58–68

```
60 Объявляет — const FString FriendlyName = GetFriendlyName();
63 Операция — OutResponseData << (uint32&)WebsocketPort
64 Операция — OutResponseData << (FString&)FriendlyName
67 Возвращает true
```

<a id="sym-881801"></a>

## FStageAppBeaconReceiver::GetFriendlyName

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.cpp, строка 70 · function

```
FString FStageAppBeaconReceiver::GetFriendlyName() const
```

AST · строки 70–85

```
72 Объявляет — FString FriendlyName;
74 Если (FParse::Value(FCommandLine::Get(), TEXT("-StageFriendlyName="), FriendlyName))
76   Возвращает FriendlyName
79 Если (FParse::Value(FCommandLine::Get(), TEXT("-CONCERTDISPLAYNAME="), FriendlyName))
81   Возвращает FriendlyName
84 Возвращает FApp::GetSessionOwner()
```

<a id="sym-881802"></a>

## FStageAppBeaconReceiver::FStageAppBeaconReceiver

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 15 · prototype

```
FStageAppBeaconReceiver::FStageAppBeaconReceiver()
```

[Разбор связанной реализации](symbols-0882.md#sym-881796)

<a id="sym-881803"></a>

## FStageAppBeaconReceiver::~FStageAppBeaconReceiver

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 16 · function

```
FStageAppBeaconReceiver::~FStageAppBeaconReceiver()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-881804"></a>

## FStageAppBeaconReceiver::Startup

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 20 · prototype

```
void FStageAppBeaconReceiver::Startup()
```

[Разбор связанной реализации](symbols-0882.md#sym-881797)

<a id="sym-881805"></a>

## FStageAppBeaconReceiver::GetDiscoveryAddress

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 23 · prototype

```
bool FStageAppBeaconReceiver::GetDiscoveryAddress(FIPv4Address & OutAddress) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881798)

<a id="sym-881806"></a>

## FStageAppBeaconReceiver::GetDiscoveryPort

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 24 · prototype

```
int32 FStageAppBeaconReceiver::GetDiscoveryPort() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881799)

<a id="sym-881807"></a>

## FStageAppBeaconReceiver::MakeBeaconResponse

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 25 · prototype

```
bool FStageAppBeaconReceiver::MakeBeaconResponse(uint8 BeaconProtocolVersion,FArrayReader & InMessageData,FArrayWriter & OutResponseData) const
```

[Разбор связанной реализации](symbols-0882.md#sym-881800)

<a id="sym-881808"></a>

## FStageAppBeaconReceiver::GetFriendlyName

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppBeaconReceiver.h, строка 30 · prototype

```
FString FStageAppBeaconReceiver::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881801)

Комментарий исходника

```
Get the name to report to apps searching for the engine.
```

<a id="sym-881809"></a>

## UStageAppFunctionLibrary::GetAPIVersion

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppLibrary.cpp, строка 7 · function

```
FString UStageAppFunctionLibrary::GetAPIVersion()
```

AST · строки 7–13

```
9 Возвращает FString::Printf(TEXT("%u.%u.%u"), FEpicStageAppAPIVersion::Major, FEpicStageAppAPIVersion::Minor, FEpicStageAppAPIVersion::Patch)
```

<a id="sym-881810"></a>

## UStageAppFunctionLibrary::GetRemoteControlWebInterfacePort

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppLibrary.cpp, строка 15 · function

```
int32 UStageAppFunctionLibrary::GetRemoteControlWebInterfacePort()
```

AST · строки 15–18

```
17 Возвращает static_cast<int32>(GetDefault<URemoteControlSettings>()->RemoteControlWebInterfacePort)
```

<a id="sym-881811"></a>

## FRCWebSocketNDisplayPreviewRendererCreateBody::FRCWebSocketNDisplayPreviewRendererCreateBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 85 · function

```
FRCWebSocketNDisplayPreviewRendererCreateBody::FRCWebSocketNDisplayPreviewRendererCreateBody()
```

AST · строки 85–88

```
87 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881812"></a>

## FRCWebSocketNDisplayPreviewRendererCreateBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 93 · function

```
FString FRCWebSocketNDisplayPreviewRendererCreateBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает TEXT("Parameters")
```

<a id="sym-881813"></a>

## FRCWebSocketNDisplayPreviewRendererSetRootBody::FRCWebSocketNDisplayPreviewRendererSetRootBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 116 · function

```
FRCWebSocketNDisplayPreviewRendererSetRootBody::FRCWebSocketNDisplayPreviewRendererSetRootBody()
```

AST · строки 116–119

```
118 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881814"></a>

## FRCWebSocketNDisplayPreviewRendererSetRootBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 124 · function

```
FString FRCWebSocketNDisplayPreviewRendererSetRootBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает TEXT("Parameters")
```

<a id="sym-881815"></a>

## FRCWebSocketNDisplayPreviewRendererDestroyBody::FRCWebSocketNDisplayPreviewRendererDestroyBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 147 · function

```
FRCWebSocketNDisplayPreviewRendererDestroyBody::FRCWebSocketNDisplayPreviewRendererDestroyBody()
```

AST · строки 147–150

```
149 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881816"></a>

## FRCWebSocketNDisplayPreviewRendererDestroyBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 155 · function

```
FString FRCWebSocketNDisplayPreviewRendererDestroyBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает TEXT("Parameters")
```

<a id="sym-881817"></a>

## FRCWebSocketNDisplayPreviewRenderBody::FRCWebSocketNDisplayPreviewRenderBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 193 · function

```
FRCWebSocketNDisplayPreviewRenderBody::FRCWebSocketNDisplayPreviewRenderBody()
```

AST · строки 193–196

```
195 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881818"></a>

## FRCWebSocketNDisplayPreviewRenderBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 201 · function

```
FString FRCWebSocketNDisplayPreviewRenderBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает TEXT("Parameters")
```

<a id="sym-881819"></a>

## FRCWebSocketNDisplayPreviewActorDragBeginBody::FRCWebSocketNDisplayPreviewActorDragBeginBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 218 · function

```
FRCWebSocketNDisplayPreviewActorDragBeginBody::FRCWebSocketNDisplayPreviewActorDragBeginBody()
```

AST · строки 218–221

```
220 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881820"></a>

## FRCWebSocketNDisplayPreviewActorDragBeginBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 226 · function

```
FString FRCWebSocketNDisplayPreviewActorDragBeginBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TEXT("Parameters")
```

<a id="sym-881821"></a>

## FRCWebSocketNDisplayPreviewActorDragMoveBody::FRCWebSocketNDisplayPreviewActorDragMoveBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 263 · function

```
FRCWebSocketNDisplayPreviewActorDragMoveBody::FRCWebSocketNDisplayPreviewActorDragMoveBody()
```

AST · строки 263–266

```
265 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881822"></a>

## FRCWebSocketNDisplayPreviewActorDragMoveBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 271 · function

```
FString FRCWebSocketNDisplayPreviewActorDragMoveBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает TEXT("Parameters")
```

<a id="sym-881823"></a>

## FRCWebSocketNDisplayPreviewActorDragEndBody::FRCWebSocketNDisplayPreviewActorDragEndBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 301 · function

```
FRCWebSocketNDisplayPreviewActorDragEndBody::FRCWebSocketNDisplayPreviewActorDragEndBody()
```

AST · строки 301–304

```
303 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881824"></a>

## FRCWebSocketNDisplayPreviewActorDragEndBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 309 · function

```
FString FRCWebSocketNDisplayPreviewActorDragEndBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает TEXT("Parameters")
```

<a id="sym-881825"></a>

## FRCWebSocketNDisplayPreviewActorCreateBody::FRCWebSocketNDisplayPreviewActorCreateBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 339 · function

```
FRCWebSocketNDisplayPreviewActorCreateBody::FRCWebSocketNDisplayPreviewActorCreateBody()
```

AST · строки 339–342

```
341 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881826"></a>

## FRCWebSocketNDisplayPreviewActorCreateBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 347 · function

```
FString FRCWebSocketNDisplayPreviewActorCreateBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает TEXT("Parameters")
```

<a id="sym-881827"></a>

## FRCWebSocketNDisplayActorDuplicateBody::FRCWebSocketNDisplayActorDuplicateBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 424 · function

```
FRCWebSocketNDisplayActorDuplicateBody::FRCWebSocketNDisplayActorDuplicateBody()
```

AST · строки 424–427

```
426 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881828"></a>

## FRCWebSocketNDisplayActorDuplicateBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 432 · function

```
FString FRCWebSocketNDisplayActorDuplicateBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает TEXT("Parameters")
```

<a id="sym-881829"></a>

## FRCWebSocketStageAppClientObjectCreateBody::FRCWebSocketStageAppClientObjectCreateBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 457 · function

```
FRCWebSocketStageAppClientObjectCreateBody::FRCWebSocketStageAppClientObjectCreateBody()
```

AST · строки 457–460

```
459 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881830"></a>

## FRCWebSocketStageAppClientObjectCreateBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 465 · function

```
FString FRCWebSocketStageAppClientObjectCreateBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает TEXT("Parameters")
```

<a id="sym-881831"></a>

## FRCWebSocketStageAppClientObjectDestroyBody::FRCWebSocketStageAppClientObjectDestroyBody

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 490 · function

```
FRCWebSocketStageAppClientObjectDestroyBody::FRCWebSocketStageAppClientObjectDestroyBody()
```

AST · строки 490–493

```
492 Вызывает AddStructParameter(ParametersFieldLabel())
```

<a id="sym-881832"></a>

## FRCWebSocketStageAppClientObjectDestroyBody::ParametersFieldLabel

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRequest.h, строка 498 · function

```
FString FRCWebSocketStageAppClientObjectDestroyBody::ParametersFieldLabel()
```

Возвращает результат TEXT с аргументами "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает TEXT("Parameters")
```

<a id="sym-881833"></a>

## FRCPreviewRendererCreatedEvent::FRCPreviewRendererCreatedEvent

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppResponse.h, строка 16 · function

```
FRCPreviewRendererCreatedEvent::FRCPreviewRendererCreatedEvent()
```

AST · строки 16–19

```
17 Инициализирует — : Type(TEXT("PreviewRendererCreated"))
18 Пустое тело функции.
```

<a id="sym-881834"></a>

## FRCPreviewRenderCompletedEvent::FRCPreviewRenderCompletedEvent

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppResponse.h, строка 56 · function

```
FRCPreviewRenderCompletedEvent::FRCPreviewRenderCompletedEvent()
```

AST · строки 56–59

```
57 Инициализирует — : Type(TEXT("PreviewRenderCompleted"))
58 Пустое тело функции.
```

<a id="sym-881835"></a>

## FRCActorDragCancelled::FRCActorDragCancelled

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppResponse.h, строка 112 · function

```
FRCActorDragCancelled::FRCActorDragCancelled()
```

AST · строки 112–115

```
113 Инициализирует — : Type(TEXT("ActorDragCancelled"))
114 Пустое тело функции.
```

<a id="sym-881836"></a>

## FRCRequestedActorsCreated::FRCRequestedActorsCreated

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppResponse.h, строка 138 · function

```
FRCRequestedActorsCreated::FRCRequestedActorsCreated()
```

AST · строки 138–141

```
139 Инициализирует — : Type(TEXT("RequestedActorsCreated"))
140 Пустое тело функции.
```

<a id="sym-881837"></a>

## FRCRequestedClientObjectCreated::FRCRequestedClientObjectCreated

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppResponse.h, строка 170 · function

```
FRCRequestedClientObjectCreated::FRCRequestedClientObjectCreated()
```

AST · строки 170–173

```
171 Инициализирует — : Type(TEXT("RequestedClientObjectCreated"))
172 Пустое тело функции.
```

<a id="sym-881838"></a>

## StageAppRouteHandlerUtils::GetProjectionSettingsFromWebSocketType

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 47 · function

```
void StageAppRouteHandlerUtils::GetProjectionSettingsFromWebSocketType(ERCWebSocketNDisplayPreviewRenderProjectionType InProjectionType,EDisplayClusterMeshProjectionType & OutProjectionType,bool & bOutIsOrthographic)
```

AST · строки 47–77

```
52 Выбор ветви — switch (InProjectionType)
54   Ветка ERCWebSocketNDisplayPreviewRenderProjectionType::Azimuthal
55     Записывает в OutProjectionType значение EDisplayClusterMeshProjectionType::Azimuthal
56     Записывает в bOutIsOrthographic значение false
57     Выходит из ближайшего цикла или switch — break;
59   Ветка ERCWebSocketNDisplayPreviewRenderProjectionType::Perspective
60     Записывает в OutProjectionType значение EDisplayClusterMeshProjectionType::Linear
61     Записывает в bOutIsOrthographic значение false
62     Выходит из ближайшего цикла или switch — break;
64   Ветка ERCWebSocketNDisplayPreviewRenderProjectionType::Orthographic
65     Записывает в OutProjectionType значение EDisplayClusterMeshProjectionType::Linear
66     Записывает в bOutIsOrthographic значение true
67     Выходит из ближайшего цикла или switch — break;
69   Ветка ERCWebSocketNDisplayPreviewRenderProjectionType::UV
70     Записывает в OutProjectionType значение EDisplayClusterMeshProjectionType::UV
71     Записывает в bOutIsOrthographic значение true
72     Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Вызывает checkf(false, TEXT("Unknown projection type %d"), EnumToUnderlyingType(InProjectionType))
```

<a id="sym-881839"></a>

## StageAppRouteHandlerUtils::GetInternalPreviewRenderType

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 82 · function

```
EDisplayClusterMeshProjectionOutput StageAppRouteHandlerUtils::GetInternalPreviewRenderType(ERCWebSocketNDisplayPreviewRenderType InRenderType)
```

AST · строки 82–96

```
84 Выбор ветви — switch (InRenderType)
86   Ветка ERCWebSocketNDisplayPreviewRenderType::Color
87     Возвращает EDisplayClusterMeshProjectionOutput::Color
89   Ветка ERCWebSocketNDisplayPreviewRenderType::Normals
90     Возвращает EDisplayClusterMeshProjectionOutput::Normals
92   Ветка default
93     Вызывает checkf(false, TEXT("Unknown projection type %d"), EnumToUnderlyingType(InRenderType))
94     Возвращает EDisplayClusterMeshProjectionOutput::Color
```

<a id="sym-881840"></a>

## StageAppRouteHandlerUtils::GetRootActorForLightCard

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 99 · function

```
ADisplayClusterRootActor * StageAppRouteHandlerUtils::GetRootActorForLightCard(AActor * InActor)
```

AST · строки 99–143

```
101 Объявляет — UWorld* World = InActor->GetWorld();
102 Если (!World)
104   Возвращает nullptr
107 Цикл — for (TActorIterator<ADisplayClusterRootActor> ActorIterator(World); ActorIterator; ++ActorIterator)
109   Объявляет — ADisplayClusterRootActor* RootActor = *ActorIterator;
110   Если (!RootActor)
112     Переходит к следующей итерации — continue;
115   Объявляет — const UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData();
116   Если (!ConfigData)
118     Переходит к следующей итерации — continue;
121   Объявляет — const FDisplayClusterConfigurationICVFX_VisibilityList& RootActorLightCards = ConfigData->StageSettings.Lightcard.ShowOnlyList;
124   Перебор — for (const FActorLayer& ActorLayer : RootActorLightCards.ActorLayers)
126     Если (InActor->Layers.Contains(ActorLayer.Name))
128       Возвращает RootActor
133   Если (RootActorLightCards.Actors.ContainsByPredicate([InActor](const TSoftObjectPtr<AActor>& Actor) { return InActor == Actor.Get(); }))
138     Возвращает RootActor
142 Возвращает nullptr
```

<a id="sym-881841"></a>

## StageAppRouteHandlerUtils::GetRootActorForLightCard::__anonce90113a0102

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 134 · function

```
StageAppRouteHandlerUtils::GetRootActorForLightCard::__anonce90113a0102(const TSoftObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [InActor]
135 Возвращает InActor == Actor.Get()
```

<a id="sym-881842"></a>

## FStageAppRouteHandler::FPerRendererData::FPerRendererData

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 150 · function

```
FStageAppRouteHandler::FPerRendererData::FPerRendererData(int32 RendererId)
```

Границы Ctags · строки 150–153

```
152 Пустое тело функции.
```

<a id="sym-881843"></a>

## FStageAppRouteHandler::FPerRendererData::GetLightCardHelper

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 155 · function

```
FDisplayClusterLightCardEditorHelper & FStageAppRouteHandler::FPerRendererData::GetLightCardHelper()
```

Границы Ctags · строки 155–164

```
157 Если (!LightCardHelper.IsValid())
159   Записывает в LightCardHelper значение MakeShared<FDisplayClusterLightCardEditorHelper>(RendererId)
160   Вызывает UpdateLightCardHelperSettings()
163 Возвращает *LightCardHelper
```

<a id="sym-881844"></a>

## FStageAppRouteHandler::FPerRendererData::GetPreviewSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 166 · function

```
const FRCWebSocketNDisplayPreviewRendererSettings & FStageAppRouteHandler::FPerRendererData::GetPreviewSettings() const
```

Границы Ctags · строки 166–169

```
168 Возвращает PreviewSettings
```

<a id="sym-881845"></a>

## FStageAppRouteHandler::FPerRendererData::SetPreviewSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 171 · function

```
void FStageAppRouteHandler::FPerRendererData::SetPreviewSettings(const FRCWebSocketNDisplayPreviewRendererSettings & NewSettings)
```

Границы Ctags · строки 171–175

```
173 Записывает в PreviewSettings значение NewSettings
174 Вызывает UpdateLightCardHelperSettings()
```

<a id="sym-881846"></a>

## FStageAppRouteHandler::FPerRendererData::GetSceneViewInitOptions

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 177 · function

```
bool FStageAppRouteHandler::FPerRendererData::GetSceneViewInitOptions(FSceneViewInitOptions & ViewInitOptions,bool bApplyActorRotation)
```

Границы Ctags · строки 177–221

```
179 Объявляет — ADisplayClusterRootActor* RootActorProxy = GetRootActorProxy();
180 Если (!RootActorProxy)
182   Возвращает false
185 Объявляет — USceneComponent* ViewOriginComponent = RootActorProxy->GetCommonViewPoint();
186 Если (!ViewOriginComponent)
188   Возвращает false
192 Объявляет — const bool bIsUVMode = GetLightCardHelper().GetProjectionMode() == EDisplayClusterMeshProjectionType::UV;
193 Объявляет — const FVector Location = bIsUVMode ? FVector::ZeroVector : ViewOriginComponent->GetComponentLocation();
194 Объявляет — FRotator Rotation;
196 Если (bIsUVMode)
198   Записывает в Rotation значение FVector::ForwardVector.Rotation()
200 Иначе
202   Если (bApplyActorRotation)
204     Записывает в Rotation значение FRotator(RootActorProxy->GetActorRotation().Quaternion() * PreviewSettings.Rotation.Quaternion())
206   Иначе
208     Записывает в Rotation значение PreviewSettings.Rotation
212 Вызывает GetLightCardHelper().GetSceneViewInitOptions( ViewInitOptions, PreviewSettings.FOV, PreviewSettings.Resolution, Location, Rotation )
220 Возвращает true
```

<a id="sym-881847"></a>

## FStageAppRouteHandler::FPerRendererData::UpdateDragSequenceNumber

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 223 · function

```
void FStageAppRouteHandler::FPerRendererData::UpdateDragSequenceNumber(int64 ReceivedSequenceNumber)
```

Границы Ctags · строки 223–229

```
225 Если (ReceivedSequenceNumber > SequenceNumber)
227   Записывает в SequenceNumber значение ReceivedSequenceNumber
```

<a id="sym-881848"></a>

## FStageAppRouteHandler::FPerRendererData::GetDragSequenceNumber

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 231 · function

```
int64 FStageAppRouteHandler::FPerRendererData::GetDragSequenceNumber() const
```

Границы Ctags · строки 231–234

```
233 Возвращает SequenceNumber
```

<a id="sym-881849"></a>

## FStageAppRouteHandler::FPerRendererData::GetRootActor

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 236 · function

```
ADisplayClusterRootActor * FStageAppRouteHandler::FPerRendererData::GetRootActor() const
```

Границы Ctags · строки 236–239

```
238 Возвращает IDisplayClusterScenePreview::Get().GetRendererRootActor(RendererId)
```

<a id="sym-881850"></a>

## FStageAppRouteHandler::FPerRendererData::UpdateLightCardHelperSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 241 · function

```
void FStageAppRouteHandler::FPerRendererData::UpdateLightCardHelperSettings()
```

Границы Ctags · строки 241–253

```
243 Если (FDisplayClusterLightCardEditorHelper* LightCardHelperPtr = LightCardHelper.Get())
245   Объявляет — EDisplayClusterMeshProjectionType ProjectionType;
246   Объявляет — bool bIsOrthographic;
248   Вызывает StageAppRouteHandlerUtils::GetProjectionSettingsFromWebSocketType(PreviewSettings.ProjectionType, ProjectionType, bIsOrthographic)
250   Вызывает LightCardHelperPtr->SetProjectionMode(ProjectionType)
251   Вызывает LightCardHelperPtr->SetIsOrthographic(bIsOrthographic)
```

<a id="sym-881851"></a>

## FStageAppRouteHandler::RegisterRoutes

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 258 · function

```
void FStageAppRouteHandler::RegisterRoutes(IWebRemoteControlModule & WebRemoteControl)
```

AST · строки 258–345

```
260 Записывает в RemoteControlModule значение &WebRemoteControl
261 Вызывает RemoteControlModule->OnWebSocketConnectionClosed().AddRaw(this, &FStageAppRouteHandler::HandleClientDisconnected)
263 Записывает в ImageWrapperModule значение &FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"))
265 Если (GEngine)
267   Вызывает RegisterEngineEvents()
269 Иначе
271   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStageAppRouteHandler::RegisterEngineEvents)
274 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Create a preview renderer for a specific nDisplay cluster"), TEXT("ndisplay.preview.renderer.create"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererCreate) ))
280 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Set the root DisplayCluster actor for an nDisplay preview renderer"), TEXT("ndisplay.preview.renderer.setroot"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererSetRoot) ))
286 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Destroy an nDisplay preview renderer"), TEXT("ndisplay.preview.renderer.destroy"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererDestroy) ))
292 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Change the configuration of an nDisplay preview renderer. Old values will be retained for any properties not explicitly included."), TEXT("ndisplay.preview.renderer.configure"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererConfigure) ))
298 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Request a preview render from an nDisplay preview renderer"), TEXT("ndisplay.preview.render"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender) ))
304 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Start dragging actors relative to a projected preview"), TEXT("ndisplay.preview.actor.drag.begin"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragBegin) ))
310 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Move the actors that are currently being dragged"), TEXT("ndisplay.preview.actor.drag.move"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragMove) ))
316 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Finish dragging the actors that are currently being dragged"), TEXT("ndisplay.preview.actor.drag.end"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragEnd) ))
322 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Create an actor positioned relative to the preview renderer's viewport"), TEXT("ndisplay.preview.actor.create"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorCreate) ))
328 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Duplicate existing actors"), TEXT("stageapp.actors.duplicate"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketStageAppActorsDuplicate) ))
334 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Create an object that will be kept alive until the client disconnects"), TEXT("stageapp.clientobject.create"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketStageAppClientObjectCreate) ))
340 Вызывает RegisterRoute(MakeUnique<FRemoteControlWebsocketRoute>( TEXT("Destroy an object that was created using the stageapp.clientobject.create route"), TEXT("stageapp.clientobject.destroy"), FWebSocketMessageDelegate::CreateRaw(this, &FStageAppRouteHandler::HandleWebSocketStageAppClientObjectDestroy) ))
```

<a id="sym-881852"></a>

## FStageAppRouteHandler::RegisterEngineEvents

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 347 · function

```
void FStageAppRouteHandler::RegisterEngineEvents()
```

AST · строки 347–358

```
349 Ветка препроцессора — #if WITH_EDITOR
350   Если (GEditor)
352     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
354       Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &FStageAppRouteHandler::OnTransactionStateChanged)
```

<a id="sym-881853"></a>

## FStageAppRouteHandler::UnregisterRoutes

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 360 · function

```
void FStageAppRouteHandler::UnregisterRoutes(IWebRemoteControlModule & WebRemoteControl)
```

AST · строки 360–377

```
362 Если (RemoteControlModule == &WebRemoteControl)
364   Перебор — for (const TUniquePtr<FRemoteControlWebsocketRoute>& Route : Routes)
366     Вызывает WebRemoteControl.UnregisterWebsocketRoute(*Route)
370 Если (DragTimeoutTickerHandle.IsValid())
372   Вызывает FTSTicker::RemoveTicker(DragTimeoutTickerHandle)
373   Вызывает DragTimeoutTickerHandle.Reset()
376 Вызывает UnregisterEngineEvents()
```

<a id="sym-881854"></a>

## FStageAppRouteHandler::UnregisterEngineEvents

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 379 · function

```
void FStageAppRouteHandler::UnregisterEngineEvents()
```

AST · строки 379–390

```
381 Ветка препроцессора — #if WITH_EDITOR
382   Если (GEditor)
384     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GEditor->Trans))
386       Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
```

<a id="sym-881855"></a>

## FStageAppRouteHandler::RegisterRoute

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 392 · function

```
void FStageAppRouteHandler::RegisterRoute(TUniquePtr<FRemoteControlWebsocketRoute> Route)
```

AST · строки 392–398

```
394 Вызывает checkSlow(RemoteControlModule)
396 Вызывает RemoteControlModule->RegisterWebsocketRoute(*Route)
397 Вызывает Routes.Emplace(MoveTemp(Route))
```

<a id="sym-881856"></a>

## FStageAppRouteHandler::FPerRendererData::GetRootActorProxy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 400 · function

```
ADisplayClusterRootActor * FStageAppRouteHandler::FPerRendererData::GetRootActorProxy() const
```

Границы Ctags · строки 400–405

```
404 Возвращает IDisplayClusterScenePreview::Get().GetRendererRootActorOrProxy(RendererId)
```

<a id="sym-881857"></a>

## FStageAppRouteHandler::SetRendererRootActorPath

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 407 · function

```
void FStageAppRouteHandler::SetRendererRootActorPath(const int32 RendererId,const FString & RootActorPath)
```

AST · строки 407–437

```
410 Объявляет — FDisplayClusterRootActorPropertyOverrides PropertyOverrides;
412 Записывает в PropertyOverrides.bPreviewICVFXFrustums значение false
413 Записывает в PropertyOverrides.bEnablePreviewTechvis значение false
414 Записывает в PropertyOverrides.bPreviewEnableOverlayMaterial значение false
415 Записывает в PropertyOverrides.bFreezePreviewRender значение false
417 Записывает в PropertyOverrides.bPreviewEnablePostProcess значение true
418 Записывает в PropertyOverrides.bPreviewEnable значение true
421 Записывает в PropertyOverrides.bPreviewEnableHoldoutComposite значение false
423 Записывает в PropertyOverrides.PreviewSetttingsSource значение EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor
426 Вызывает IDisplayClusterScenePreview::Get().SetRendererRootActorPath(RendererId, RootActorPath, PropertyOverrides, // When we use preview rendering for an external request with settings different from those used in the scene, // need to create a new DCRA actor and use it as a proxy for custom rendering. EDisplayClusterScenePreviewFlags::UseRootActorProxy // Move the RootActorProxy to the same position as in the scene to match the position of the StageActors in world space. | EDisplayClusterScenePreviewFlags::ProxyFollowSceneRootActor // Also proxy must render preview each frame | EDisplayClusterScenePreviewFlags::ProxyTickPreviewRenderer // Automatically update the renderer with stage actors belonging to the root actor in scene. | EDisplayClusterScenePreviewFlags::AutoUpdateStageActors )
```

<a id="sym-881858"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 439 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 439–466

```
441 Объявляет — FRCWebSocketNDisplayPreviewRendererCreateBody Body;
442 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
444   Завершает вызов без значения
447 Объявляет — IDisplayClusterScenePreview& PreviewModule = IDisplayClusterScenePreview::Get();
449 Объявляет — const int32 RendererId = PreviewModule.CreateRenderer();
450 Вызывает PerRendererDataMapsByClientId.FindOrAdd(WebSocketMessage.ClientId).Emplace(RendererId, RendererId)
452 Если (!Body.RootActorPath.IsEmpty())
454   Вызывает SetRendererRootActorPath(RendererId, Body.RootActorPath)
457 Вызывает ChangePreviewRendererSettings(WebSocketMessage.ClientId, RendererId, Body.Settings)
459 Объявляет — FRCPreviewRendererCreatedEvent Event;
460 Записывает в Event.RendererId значение RendererId
462 Объявляет — TArray<uint8> Payload;
463 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
465 Вызывает RemoteControlModule->SendWebsocketMessage(WebSocketMessage.ClientId, Payload)
```

<a id="sym-881859"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererSetRoot

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 468 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererSetRoot(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 468–477

```
470 Объявляет — FRCWebSocketNDisplayPreviewRendererSetRootBody Body;
471 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
473   Завершает вызов без значения
476 Вызывает SetRendererRootActorPath(Body.RendererId, Body.RootActorPath)
```

<a id="sym-881860"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererConfigure

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 479 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererConfigure(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 479–500

```
481 Объявляет — FRCWebSocketNDisplayPreviewRendererConfigureBody Body;
482 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
484   Завершает вызов без значения
487 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
488 Если (PerRendererData)
492   Записывает в Body.Settings значение PerRendererData->GetPreviewSettings()
493   Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
495     Завершает вызов без значения
499 Вызывает ChangePreviewRendererSettings(WebSocketMessage.ClientId, Body.RendererId, Body.Settings)
```

<a id="sym-881861"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererDestroy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 502 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 502–518

```
504 Объявляет — FRCWebSocketNDisplayPreviewRendererDestroyBody Body;
505 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
507   Завершает вызов без значения
510 Если (TClientIdToPerRendererDataMap* PerRendererDataMap = PerRendererDataMapsByClientId.Find(WebSocketMessage.ClientId))
513   Если (PerRendererDataMap->Remove(Body.RendererId) > 0)
515     Вызывает IDisplayClusterScenePreview::Get().DestroyRenderer(Body.RendererId)
```

<a id="sym-881862"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 520 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 520–670

```
522 Если (!ImageWrapperModule)
524   Завершает вызов без значения
527 Объявляет — FRCWebSocketNDisplayPreviewRenderBody Body;
528 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
530   Завершает вызов без значения
533 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
534 Если (!PerRendererData || PerRendererData->bIsRenderPending)
536   Завершает вызов без значения
539 Объявляет — const FRCWebSocketNDisplayPreviewRendererSettings& PreviewSettings = PerRendererData->GetPreviewSettings();
540 Объявляет — const FIntPoint Resolution = PreviewSettings.Resolution;
542 Если (Resolution.GetMin() <= 0)
545   Завершает вызов без значения
549 Объявляет — FDisplayClusterMeshProjectionRenderSettings RenderSettings;
550 Если (!PerRendererData->GetSceneViewInitOptions(RenderSettings.ViewInitOptions))
552   Завершает вызов без значения
555 Записывает в RenderSettings.RenderType значение StageAppRouteHandlerUtils::GetInternalPreviewRenderType(PreviewSettings.RenderType)
556 Вызывает RenderSettings.EngineShowFlags.SetSelectionOutline(false)
558 Объявляет — EDisplayClusterMeshProjectionType ProjectionType;
559 Объявляет — bool bIsOrthographic;
561 Вызывает StageAppRouteHandlerUtils::GetProjectionSettingsFromWebSocketType(PreviewSettings.ProjectionType, ProjectionType, bIsOrthographic)
562 Вызывает EngineShowFlagOrthographicOverride(!bIsOrthographic, RenderSettings.EngineShowFlags)
564 Объявляет — const FDisplayClusterLightCardEditorHelper& Helper = PerRendererData->GetLightCardHelper();
565 Вызывает Helper.ConfigureRenderProjectionSettings(RenderSettings)
566 Записывает в RenderSettings.PrimitiveFilter.ShouldRenderPrimitiveDelegate значение Helper.CreateDefaultShouldRenderPrimitiveFilter()
567 Записывает в RenderSettings.PrimitiveFilter.ShouldApplyProjectionDelegate значение Helper.CreateDefaultShouldApplyProjectionToPrimitiveFilter()
569 Объявляет — FSceneViewInitOptions ViewInitOptions = RenderSettings.ViewInitOptions;
570 Объявляет — const FGuid ClientId = WebSocketMessage.ClientId;
571 Объявляет — const int32 RendererId = Body.RendererId;
572 Объявляет — const int32 JpegQuality = PreviewSettings.JpegQuality;
573 Объявляет — const bool bIncludeActorPositions = PreviewSettings.IncludeActorPositions;
575 Записывает в PerRendererData->bIsRenderPending значение true
578 Вызывает IDisplayClusterScenePreview::Get().RenderQueued(Body.RendererId, RenderSettings, Resolution, FRenderResultDelegate::CreateLambda( [this, ViewInitOptions, ClientId, RendererId, ProjectionType, Resolution, JpegQuality, bIncludeActorPositions](FRenderTarget* RenderTarget) { FPerRendererData* PerRendererData = GetClientPerRendererData(ClientId, RendererId); if (PerRendererData) { PerRendererData->bIsRenderPending = false; } if (!RenderTarget) { // Render failed return; } // Read image data TArray<FColor> PixelData; RenderTarget->ReadPixels(PixelData); FImageView ImageView(PixelData.GetData(), Resolution.X, Resolution.Y, 1, ERawImageFormat::BGRA8, EGammaSpace::Linear); // Convert to JPEG TArray64<uint8> JpegData; ImageWrapperModule->CompressImage(JpegData, EImageFormat::JPEG, ImageView, JpegQuality); // Encode to Base64 FRCPreviewRenderCompletedEvent Event; Event.RendererId = RendererId; Event.ImageBase64 = FBase64::Encode(JpegData.GetData(), JpegData.Num()); Event.Resolution = Resolution; Event.IsRealTimeDisabled = !IDisplayClusterScenePreview::Get().IsRealTimePreviewEnabled(); if (PerRendererData) { Event.SequenceNumber = PerRendererData->GetDragSequenceNumber(); // Add the list of actors, if requested if (bIncludeActorPositions) { TArray<AActor*> Actors; if (IDisplayClusterScenePreview::Get().GetActorsInRendererScene(RendererId, false, Actors)) { const FSceneView View(ViewInitOptions); const bool bIsInUVMode = ProjectionType == EDisplayClusterMeshProjectionType::UV; for (const AActor* Actor : Actors) { if (!Actor) { continue; } FVector WorldPosition; if (const IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(Actor)) { // Only send UV actors in UV mode, and only send non-UV actors in non-UV modes if (StageActor->IsUVActor() != bIsInUVMode) { continue; } WorldPosition = StageActor->GetStageActorTransform().GetTranslation(); } else { WorldPosition = Actor->GetActorLocation(); } FRCPreviewRenderCompletedEventActorPosition ActorInfo; ActorInfo.Path = Actor->GetPathName(); PerRendererData->GetLightCardHelper().WorldToPixel( View, WorldPosition, ActorInfo.Position, ProjectionType // Pass this since the helper's projection mode made have changed since we kicked off the render ); // Normalize to the size of the texture ActorInfo.Position /= Resolution; Event.ActorPositions.Add(ActorInfo); } } } } // Send data back to the client TArray<uint8> Payload; WebRemoteControlUtils::SerializeMessage(Event, Payload); RemoteControlModule->SendWebsocketMessage(ClientId, Payload); } ))
```

<a id="sym-881863"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender::__anonce90113a0202

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 580 · function

```
FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender::__anonce90113a0202(FRenderTarget* RenderTarget)
```

Лямбда AST · строки 580–668

```
579 Захват лямбды — [this, ViewInitOptions, ClientId, RendererId, ProjectionType, Resolution, JpegQuality, bIncludeActorPositions]
581 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(ClientId, RendererId);
582 Если (PerRendererData)
584   Записывает в PerRendererData->bIsRenderPending значение false
587 Если (!RenderTarget)
590   Завершает вызов без значения
594 Объявляет — TArray<FColor> PixelData;
595 Вызывает RenderTarget->ReadPixels(PixelData)
596 Объявляет — FImageView ImageView(PixelData.GetData(), Resolution.X, Resolution.Y, 1, ERawImageFormat::BGRA8, EGammaSpace::Linear);
599 Объявляет — TArray64<uint8> JpegData;
600 Вызывает ImageWrapperModule->CompressImage(JpegData, EImageFormat::JPEG, ImageView, JpegQuality)
603 Объявляет — FRCPreviewRenderCompletedEvent Event;
604 Записывает в Event.RendererId значение RendererId
605 Записывает в Event.ImageBase64 значение FBase64::Encode(JpegData.GetData(), JpegData.Num())
606 Записывает в Event.Resolution значение Resolution
607 Записывает в Event.IsRealTimeDisabled значение !IDisplayClusterScenePreview::Get().IsRealTimePreviewEnabled()
609 Если (PerRendererData)
611   Записывает в Event.SequenceNumber значение PerRendererData->GetDragSequenceNumber()
614   Если (bIncludeActorPositions)
616     Объявляет — TArray<AActor*> Actors;
617     Если (IDisplayClusterScenePreview::Get().GetActorsInRendererScene(RendererId, false, Actors))
619       Объявляет — const FSceneView View(ViewInitOptions);
620       Объявляет — const bool bIsInUVMode = ProjectionType == EDisplayClusterMeshProjectionType::UV;
622       Перебор — for (const AActor* Actor : Actors)
624         Если (!Actor)
626           Переходит к следующей итерации — continue;
629         Объявляет — FVector WorldPosition;
630         Если (const IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(Actor))
633           Если (StageActor->IsUVActor() != bIsInUVMode)
635             Переходит к следующей итерации — continue;
638           Записывает в WorldPosition значение StageActor->GetStageActorTransform().GetTranslation()
640         Иначе
642           Записывает в WorldPosition значение Actor->GetActorLocation()
645         Объявляет — FRCPreviewRenderCompletedEventActorPosition ActorInfo;
646         Записывает в ActorInfo.Path значение Actor->GetPathName()
648         Вызывает PerRendererData->GetLightCardHelper().WorldToPixel( View, WorldPosition, ActorInfo.Position, ProjectionType // Pass this since the helper's projection mode made have changed since we kicked off the render )
656         Обновляет ActorInfo.Position операцией /= с Resolution
658         Вызывает Event.ActorPositions.Add(ActorInfo)
665 Объявляет — TArray<uint8> Payload;
666 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
667 Вызывает RemoteControlModule->SendWebsocketMessage(ClientId, Payload)
```

<a id="sym-881864"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragBegin

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 672 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragBegin(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 672–746

```
674 Объявляет — FRCWebSocketNDisplayPreviewActorDragBeginBody Body;
675 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
677   Завершает вызов без значения
680 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
681 Если (!PerRendererData)
683   Завершает вызов без значения
686 Если (!PerRendererData->DraggedActors.IsEmpty())
689   Завершает вызов без значения
692 Ветка препроцессора — #if WITH_EDITOR
693   Вызывает PerRendererData->TransactionId.Invalidate()
694   Если (GEditor && GEditor->Trans)
696     Если (GEditor->BeginTransaction(LOCTEXT("DragActorsTransaction", "Drag Actors with Stage App")) != INDEX_NONE)
698       Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - 1);
699       Если (ensure(Transaction))
701         Записывает в PerRendererData->TransactionId значение Transaction->GetId()
707 Вызывает PerRendererData->UpdateDragSequenceNumber(Body.SequenceNumber)
708 Записывает в PerRendererData->bHasDragMovedRecently значение true
710 Перебор — for (const FString& ActorPath : Body.Actors)
712   Если (AActor* Actor = FindObject<AActor>(nullptr, *ActorPath))
714     Если (!Actor || !Actor->Implements<UDisplayClusterStageActor>())
716       Переходит к следующей итерации — continue;
719     Вызывает PerRendererData->DraggedActors.Emplace(FDisplayClusterWeakStageActorPtr(Actor))
723 Если (!Body.PrimaryActor.IsEmpty())
725   Объявляет — AActor* PrimaryActor = FindObject<AActor>(nullptr, *Body.PrimaryActor);
727   Если (!PrimaryActor || !PrimaryActor->Implements<UDisplayClusterStageActor>())
729     Завершает вызов без значения
732   Записывает в PerRendererData->PrimaryActor значение FDisplayClusterWeakStageActorPtr(PrimaryActor)
734 Иначе
736   Вызывает PerRendererData->PrimaryActor.Reset()
739 Если (!DragTimeoutTickerHandle.IsValid())
741   Записывает в DragTimeoutTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw(this, &FStageAppRouteHandler::TimeOutDrags), CVarStageAppDragTimeoutCheckInterval.GetValueOnGameThread() )
```

<a id="sym-881865"></a>

## FStageAppRouteHandler::OnTransactionStateChanged

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 749 · function

```
void FStageAppRouteHandler::OnTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

AST · строки 749–769

```
751 Если (InTransactionState != ETransactionStateEventType::TransactionCanceled && InTransactionState != ETransactionStateEventType::TransactionFinalized)
753   Завершает вызов без значения
756 Перебор — for (TPair<FGuid, TClientIdToPerRendererDataMap>& ClientPair : PerRendererDataMapsByClientId)
758   Перебор — for (TClientIdToPerRendererDataMap::ElementType& PerRendererDataPair : ClientPair.Value)
760     Объявляет — FPerRendererData& PerRendererData = PerRendererDataPair.Value;
761     Если (PerRendererData.TransactionId == InTransactionContext.TransactionId)
764       Вызывает PerRendererData.TransactionId.Invalidate()
765       Вызывает EndActorDrag(PerRendererData, ClientPair.Key, PerRendererDataPair.Key, false)
```

<a id="sym-881866"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragMove

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 772 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragMove(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 772–790

```
774 Объявляет — FRCWebSocketNDisplayPreviewActorDragMoveBody Body;
775 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
777   Завершает вызов без значения
780 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
781 Если (!PerRendererData)
783   Завершает вызов без значения
786 Вызывает PerRendererData->UpdateDragSequenceNumber(Body.SequenceNumber)
787 Записывает в PerRendererData->bHasDragMovedRecently значение true
789 Вызывает DragActors(*PerRendererData, Body.DragPosition)
```

<a id="sym-881867"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragEnd

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 792 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragEnd(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 792–809

```
794 Объявляет — FRCWebSocketNDisplayPreviewActorDragEndBody Body;
795 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
797   Завершает вызов без значения
800 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
801 Если (!PerRendererData)
803   Завершает вызов без значения
806 Вызывает PerRendererData->UpdateDragSequenceNumber(Body.SequenceNumber)
807 Вызывает DragActors(*PerRendererData, Body.DragPosition)
808 Вызывает EndActorDrag(*PerRendererData, WebSocketMessage.ClientId, Body.RendererId, true)
```

<a id="sym-881868"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 811 · function

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST с фрагментами · строки 811–918

```
813 Объявляет — FRCWebSocketNDisplayPreviewActorCreateBody Body;
814 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
816   Завершает вызов без значения
819 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(WebSocketMessage.ClientId, Body.RendererId);
820 Если (!PerRendererData)
822   Завершает вызов без значения
825 Объявляет — ADisplayClusterRootActor* RootActor = PerRendererData->GetRootActor();
826 Если (!RootActor || !RootActor->GetWorld())
828   Завершает вызов без значения
831 Объявляет — ULevel* Level = RootActor->GetWorld()->GetCurrentLevel();
832 Если (!Level)
834   Завершает вызов без значения
837 Объявляет — UClass* ActorClass = StaticLoadClass(UObject::StaticClass(), nullptr, *Body.ActorClass);
838 Если (!ActorClass)
840   Завершает вызов без значения
843 Объявляет — const UDisplayClusterStageActorTemplate* Template = nullptr;
845 Если (!Body.TemplatePath.IsEmpty())
847   Если (Body.TemplatePath != TEXT("None"))
849     Записывает в Template значение Cast<UDisplayClusterStageActorTemplate>(StaticLoadObject(UDisplayClusterStageActorTemplate::StaticClass(), nullptr, *Body.TemplatePath))
852 Ветка препроцессора — #if WITH_EDITOR
853   Объявляет — else if (ActorClass == ADisplayClusterLightCardActor::StaticClass())
856   Записывает в Template значение IDisplayClusterLightCardEditor::Get().GetDefaultLightCardTemplate()
860 Объявляет — FDisplayClusterLightCardEditorHelper::FSpawnActorArgs SpawnArgs;
862 Записывает в SpawnArgs.ActorClass значение ActorClass
863 Записывает в SpawnArgs.ActorName значение FName(Body.ActorName)
864 Записывает в SpawnArgs.RootActor значение RootActor
865 Записывает в SpawnArgs.Template значение Template
866 Записывает в SpawnArgs.Level значение Level
867 Записывает в SpawnArgs.ProjectionMode значение PerRendererData->GetLightCardHelper().GetProjectionMode()
870 Ветка препроцессора — #if WITH_EDITOR
871   Объявляет — FScopedTransaction Transaction(LOCTEXT("SpawnActorTransaction", "Spawn Actor from Stage App"));
874 Объявляет — AActor* NewActor = FDisplayClusterLightCardEditorHelper::SpawnStageActor(SpawnArgs);
875 Если (!NewActor)
877   Завершает вызов без значения
880 Если (ADisplayClusterLightCardActor* LightCard = Cast<ADisplayClusterLightCardActor>(NewActor))
882   Если (Body.OverrideColor)
884     Записывает в LightCard->Color значение Body.Color
887   Вызывает LightCard->SetIsLightCardFlag(Body.bIsLightCardFlag)
891 Если (Body.OverridePosition && NewActor->Implements<UDisplayClusterStageActor>())
893   Объявляет — const FIntPoint& Resolution = PerRendererData->GetPreviewSettings().Resolution;
895   Объявляет — const FIntPoint PixelPos( FMath::RoundToInt(Body.Position.X * Resolution.X), FMath::RoundToInt(Body.Position.Y * Resolution.Y) );
900   Объявляет — FDisplayClusterLightCardEditorHelper& LightCardHelper = PerRendererData->GetLightCardHelper();
902   Объявляет — FSceneViewInitOptions ViewInitOptions;
903   Если (PerRendererData->GetSceneViewInitOptions(ViewInitOptions))
905     Объявляет — const FSceneView View(ViewInitOptions);
906     Вызывает LightCardHelper.MoveActorsToPixel({ NewActor }, PixelPos, View)
911 Объявляет — FRCRequestedActorsCreated Event;
912 Записывает в Event.RequestId значение Body.RequestId
913 Вызывает Event.ActorPaths.Add(NewActor->GetPathName())
915 Объявляет — TArray<uint8> Payload;
916 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
917 Вызывает RemoteControlModule->SendWebsocketMessage(WebSocketMessage.ClientId, Payload)
```

<a id="sym-881869"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppActorsDuplicate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 920 · function

```
void FStageAppRouteHandler::HandleWebSocketStageAppActorsDuplicate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 920–1005

```
922 Объявляет — FRCWebSocketNDisplayActorDuplicateBody Body;
923 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
925   Завершает вызов без значения
928 Объявляет — FRCRequestedActorsCreated Event;
930 Ветка препроцессора — #if WITH_EDITOR
931   Объявляет — TMap<UWorld*, FCachedActorLabels> ActorLabelsByWorld;
932   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateActors", "Duplicate Actors from Stage App"));
935 Перебор — for (const FString& ActorPath : Body.Actors)
937   Объявляет — AActor* Actor = FindObject<AActor>(nullptr, *ActorPath);
938   Если (!Actor)
940     Переходит к следующей итерации — continue;
943   Объявляет — UWorld* World = Actor->GetWorld();
944   Если (!World)
946     Переходит к следующей итерации — continue;
949   Объявляет — ULevel* Level = World->GetCurrentLevel();
950   Если (!Level)
952     Переходит к следующей итерации — continue;
955   Объявляет — const FName UniqueName = MakeUniqueObjectName(Level, Actor->GetClass());
956   Объявляет — AActor* NewActor = CastChecked<AActor>(StaticDuplicateObject(Actor, Level, UniqueName));
958   Ветка препроцессора — #if WITH_EDITOR
959     Вызывает Level->AddLoadedActor(NewActor)
961     Объявляет — FCachedActorLabels* ActorLabels = ActorLabelsByWorld.Find(World);
962     Если (!ActorLabels)
964       Записывает в ActorLabels значение &ActorLabelsByWorld.Emplace(World, World)
967     Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, NewActor->GetActorLabel(), ActorLabels)
968     Вызывает ActorLabels->Add(NewActor->GetActorLabel())
972   Если (ADisplayClusterLightCardActor* NewLightCard = Cast<ADisplayClusterLightCardActor>(NewActor))
975     Если (ADisplayClusterRootActor* RootActor = StageAppRouteHandlerUtils::GetRootActorForLightCard(Actor))
977       Вызывает NewLightCard->AddToRootActor(RootActor)
979       Ветка препроцессора — #if WITH_EDITOR
981         Вызывает RootActor->PostEditChange()
986   Ветка препроцессора — #if WITH_EDITOR
987     Если (GIsEditor)
989       Вызывает GEditor->BroadcastLevelActorAdded(NewActor)
993   Вызывает Event.ActorPaths.Add(NewActor->GetPathName())
997 Если (!Event.ActorPaths.IsEmpty())
999   Записывает в Event.RequestId значение Body.RequestId
1001   Объявляет — TArray<uint8> Payload;
1002   Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
1003   Вызывает RemoteControlModule->SendWebsocketMessage(WebSocketMessage.ClientId, Payload)
```

<a id="sym-881870"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppClientObjectCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1007 · function

```
void FStageAppRouteHandler::HandleWebSocketStageAppClientObjectCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 1007–1039

```
1009 Объявляет — FRCWebSocketStageAppClientObjectCreateBody Body;
1010 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
1012   Завершает вызов без значения
1015 Объявляет — UPackage* Package = CreatePackage(TEXT("/Engine/Transient/StageAppClientObjects"));
1016 Если (!Package)
1018   Завершает вызов без значения
1021 Объявляет — UObject* CreatedObject = NewObject<UObject>(Package, Body.ObjectClass, NAME_None, RF_Transient | RF_Public);
1022 Если (!CreatedObject)
1024   Завершает вызов без значения
1027 Вызывает CreatedObject->AddToRoot()
1028 Вызывает BoundObjectsByClientId.FindOrAdd(WebSocketMessage.ClientId).Add(CreatedObject)
1031 Объявляет — FRCRequestedClientObjectCreated Event;
1033 Записывает в Event.RequestId значение Body.RequestId
1034 Записывает в Event.ObjectPath значение CreatedObject->GetPathName()
1036 Объявляет — TArray<uint8> Payload;
1037 Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
1038 Вызывает RemoteControlModule->SendWebsocketMessage(WebSocketMessage.ClientId, Payload)
```

<a id="sym-881871"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppClientObjectDestroy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1041 · function

```
void FStageAppRouteHandler::HandleWebSocketStageAppClientObjectDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

AST · строки 1041–1069

```
1043 Объявляет — FRCWebSocketStageAppClientObjectDestroyBody Body;
1044 Если (!WebRemoteControlUtils::DeserializeMessage(WebSocketMessage.RequestPayload, Body))
1046   Завершает вызов без значения
1049 Если (TArray<UObject*>* ClientBoundObjects = BoundObjectsByClientId.Find(WebSocketMessage.ClientId))
1051   Цикл — for (auto BoundObjectIt = ClientBoundObjects->CreateIterator(); BoundObjectIt; ++BoundObjectIt)
1053     Объявляет — UObject* BoundObject = *BoundObjectIt;
1054     Если (!BoundObject)
1056       Вызывает BoundObjectIt.RemoveCurrentSwap()
1057       Переходит к следующей итерации — continue;
1060     Если (BoundObject->GetPathName() == Body.ObjectPath)
1062       Вызывает BoundObjectIt.RemoveCurrentSwap()
1063       Вызывает BoundObject->RemoveFromRoot()
1064       Вызывает BoundObject->ConditionalBeginDestroy()
1065       Завершает вызов без значения
```

<a id="sym-881872"></a>

## FStageAppRouteHandler::HandleClientDisconnected

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1071 · function

```
void FStageAppRouteHandler::HandleClientDisconnected(FGuid ClientId)
```

AST · строки 1071–1098

```
1074 Если (TClientIdToPerRendererDataMap* PerRendererDataMap = PerRendererDataMapsByClientId.Find(ClientId))
1076   Объявляет — IDisplayClusterScenePreview& PreviewModule = IDisplayClusterScenePreview::Get();
1077   Перебор — for (TClientIdToPerRendererDataMap::ElementType& PerRendererDataPair : *PerRendererDataMap)
1079     Вызывает EndActorDrag(PerRendererDataPair.Value, ClientId, PerRendererDataPair.Key, true)
1081     Вызывает PreviewModule.DestroyRenderer(PerRendererDataPair.Key)
1084   Вызывает PerRendererDataMapsByClientId.Remove(ClientId)
1088 Если (TArray<UObject*>* ClientBoundObjects = BoundObjectsByClientId.Find(ClientId))
1090   Перебор — for (UObject* BoundObject : *ClientBoundObjects)
1092     Вызывает BoundObject->RemoveFromRoot()
1093     Вызывает BoundObject->ConditionalBeginDestroy()
1096   Вызывает BoundObjectsByClientId.Remove(ClientId)
```

<a id="sym-881873"></a>

## FStageAppRouteHandler::ChangePreviewRendererSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1100 · function

```
void FStageAppRouteHandler::ChangePreviewRendererSettings(const FGuid & ClientId,int32 RendererId,const FRCWebSocketNDisplayPreviewRendererSettings & NewSettings)
```

AST · строки 1100–1109

```
1102 Объявляет — FPerRendererData* PerRendererData = GetClientPerRendererData(ClientId, RendererId);
1103 Если (!PerRendererData)
1105   Завершает вызов без значения
1108 Вызывает PerRendererData->SetPreviewSettings(NewSettings)
```

<a id="sym-881874"></a>

## FStageAppRouteHandler::GetClientPerRendererData

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1111 · function

```
FStageAppRouteHandler::FPerRendererData * FStageAppRouteHandler::GetClientPerRendererData(const FGuid & ClientId,int32 RendererId)
```

AST · строки 1111–1120

```
1113 Объявляет — TClientIdToPerRendererDataMap* PerRendererDataMap = PerRendererDataMapsByClientId.Find(ClientId);
1114 Если (!PerRendererDataMap)
1116   Возвращает nullptr
1119 Возвращает PerRendererDataMap->Find(RendererId)
```

<a id="sym-881875"></a>

## FStageAppRouteHandler::DragActors

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1122 · function

```
void FStageAppRouteHandler::DragActors(FPerRendererData & PerRendererData,FVector2D DragPosition)
```

AST · строки 1122–1170

```
1125 Объявляет — FSceneViewInitOptions ViewInitOptions;
1126 Если (!PerRendererData.GetSceneViewInitOptions(ViewInitOptions))
1128   Завершает вызов без значения
1131 Записывает в PerRendererData.LastDragPosition значение DragPosition
1133 Объявляет — const FSceneView View(ViewInitOptions);
1136 Объявляет — const FRCWebSocketNDisplayPreviewRendererSettings& PreviewSettings = PerRendererData.GetPreviewSettings();
1137 Объявляет — const FIntPoint& Resolution = PreviewSettings.Resolution;
1139 Объявляет — const FIntPoint PixelPos( FMath::RoundToInt(DragPosition.X * Resolution.X), FMath::RoundToInt(DragPosition.Y * Resolution.Y) );
1143 Объявляет — const FVector DragWidgetOffset = FVector::ZeroVector;
1145 Объявляет — FDisplayClusterLightCardEditorHelper& LightCardHelper = PerRendererData.GetLightCardHelper();
1147 Если (LightCardHelper.GetProjectionMode() == EDisplayClusterMeshProjectionType::UV)
1149   Вызывает LightCardHelper.DragUVActors( PerRendererData.DraggedActors, PixelPos, View, DragWidgetOffset, EAxisList::Type::XYZ, PerRendererData.PrimaryActor )
1158 Иначе
1160   Вызывает LightCardHelper.DragActors( PerRendererData.DraggedActors, PixelPos, View, FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical, DragWidgetOffset, EAxisList::Type::XYZ, PerRendererData.PrimaryActor )
```

<a id="sym-881876"></a>

## FStageAppRouteHandler::TimeOutDrags

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1172 · function

```
bool FStageAppRouteHandler::TimeOutDrags(float DeltaTime)
```

AST · строки 1172–1203

```
1174 Объявляет — bool bAnyDragsInProgress = false;
1175 Перебор — for (TPair<FGuid, TClientIdToPerRendererDataMap>& ClientPair : PerRendererDataMapsByClientId)
1177   Перебор — for (TClientIdToPerRendererDataMap::ElementType& PerRendererDataPair : ClientPair.Value)
1179     Объявляет — FPerRendererData& PerRendererData = PerRendererDataPair.Value;
1180     Если (PerRendererData.DraggedActors.IsEmpty())
1182       Переходит к следующей итерации — continue;
1185     Если (!PerRendererData.bHasDragMovedRecently)
1187       Вызывает EndActorDrag(PerRendererData, ClientPair.Key, PerRendererDataPair.Key, false)
1188       Переходит к следующей итерации — continue;
1191     Записывает в PerRendererData.bHasDragMovedRecently значение false
1192     Записывает в bAnyDragsInProgress значение true
1196 Если (!bAnyDragsInProgress)
1198   Вызывает DragTimeoutTickerHandle.Reset()
1199   Возвращает false
1202 Возвращает true
```

<a id="sym-881877"></a>

## FStageAppRouteHandler::EndActorDrag

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.cpp, строка 1205 · function

```
void FStageAppRouteHandler::EndActorDrag(FPerRendererData & PerRendererData,const FGuid & ClientId,int32 RendererId,bool bEndedByClient)
```

AST · строки 1205–1229

```
1207 Вызывает PerRendererData.DraggedActors.Empty()
1208 Записывает в PerRendererData.bHasDragMovedRecently значение false
1210 Ветка препроцессора — #if WITH_EDITOR
1211   Если (PerRendererData.TransactionId.IsValid())
1213     Вызывает PerRendererData.TransactionId.Invalidate()
1214     Вызывает GEditor->EndTransaction()
1218 Если (!bEndedByClient)
1221   Объявляет — FRCActorDragCancelled Event;
1222   Записывает в Event.RendererId значение RendererId
1224   Объявляет — TArray<uint8> Payload;
1225   Вызывает WebRemoteControlUtils::SerializeMessage(Event, Payload)
1227   Вызывает RemoteControlModule->SendWebsocketMessage(ClientId, Payload)
```

<a id="sym-881878"></a>

## FStageAppRouteHandler::FPerRendererData::FPerRendererData

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 24 · prototype

```
FStageAppRouteHandler::FPerRendererData::FPerRendererData(int RendererId)
```

Реализация для этой записи пока не установлена.

<a id="sym-881879"></a>

## FStageAppRouteHandler::FPerRendererData::GetLightCardHelper

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 48 · prototype

```
FDisplayClusterLightCardEditorHelper & FStageAppRouteHandler::FPerRendererData::GetLightCardHelper()
```

[Разбор связанной реализации](symbols-0882.md#sym-881843)

Комментарий исходника

```
Get or create a FDisplayClusterLightCardEditorHelper for this client preview renderer.
```

<a id="sym-881880"></a>

## FStageAppRouteHandler::FPerRendererData::GetPreviewSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 51 · prototype

```
const FRCWebSocketNDisplayPreviewRendererSettings & FStageAppRouteHandler::FPerRendererData::GetPreviewSettings() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881844)

Комментарий исходника

```
Get the preview settings to use for renders.
```

<a id="sym-881881"></a>

## FStageAppRouteHandler::FPerRendererData::SetPreviewSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 54 · prototype

```
void FStageAppRouteHandler::FPerRendererData::SetPreviewSettings(const FRCWebSocketNDisplayPreviewRendererSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0882.md#sym-881845)

Комментарий исходника

```
Change the preview settings to use for renders.
```

<a id="sym-881882"></a>

## FStageAppRouteHandler::FPerRendererData::GetSceneViewInitOptions

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 57 · prototype

```
bool FStageAppRouteHandler::FPerRendererData::GetSceneViewInitOptions(FSceneViewInitOptions & ViewInitOptions,bool bApplyActorRotation=true)
```

[Разбор связанной реализации](symbols-0882.md#sym-881846)

Комментарий исходника

```
Get the scene view init options to be used for preview renders based on the stored settings.
```

<a id="sym-881883"></a>

## FStageAppRouteHandler::FPerRendererData::UpdateDragSequenceNumber

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 60 · prototype

```
void FStageAppRouteHandler::FPerRendererData::UpdateDragSequenceNumber(int64 ReceivedSequenceNumber)
```

[Разбор связанной реализации](symbols-0882.md#sym-881847)

Комментарий исходника

```
Update the sequence number if the provided one is higher than the previous.
```

<a id="sym-881884"></a>

## FStageAppRouteHandler::FPerRendererData::GetDragSequenceNumber

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 63 · prototype

```
int64 FStageAppRouteHandler::FPerRendererData::GetDragSequenceNumber() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881848)

Комментарий исходника

```
Get the highest sequence number received from the client during a drag operation.
```

<a id="sym-881885"></a>

## FStageAppRouteHandler::FPerRendererData::GetRootActor

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 66 · prototype

```
ADisplayClusterRootActor * FStageAppRouteHandler::FPerRendererData::GetRootActor() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881849)

Комментарий исходника

```
Get DCRA from the scene that is used to render preview.
```

<a id="sym-881886"></a>

## FStageAppRouteHandler::FPerRendererData::GetRootActorProxy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 77 · prototype

```
ADisplayClusterRootActor * FStageAppRouteHandler::FPerRendererData::GetRootActorProxy() const
```

[Разбор связанной реализации](symbols-0882.md#sym-881856)

Комментарий исходника

```
Get the RootActorProxy that is used for rendering to the final texture.

This actor is used because of special rendering rules that differ from the RootActor settings in the scene,
which requires a separate RootActor instance to be created.
For example:
- DCRA in a scene may have settings that disable preview rendering (or even freeze it). But this app will always force this feature.
- An app can have custom DisplayDevice settings. However, the DCRA of the scene cannot be modified on this side.
- The app can have custom preview settings, such as "PreviewSceeenPercentage," to set its own image quality, etc.
```

<a id="sym-881887"></a>

## FStageAppRouteHandler::FPerRendererData::UpdateLightCardHelperSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 81 · prototype

```
void FStageAppRouteHandler::FPerRendererData::UpdateLightCardHelperSettings()
```

[Разбор связанной реализации](symbols-0882.md#sym-881850)

Комментарий исходника

```
Update LightCardHelper's settings based on the ones stored in PreviewSettings.
```

<a id="sym-881888"></a>

## FStageAppRouteHandler::RegisterRoutes

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 102 · prototype

```
void FStageAppRouteHandler::RegisterRoutes(IWebRemoteControlModule & WebRemoteControl)
```

[Разбор связанной реализации](symbols-0882.md#sym-881851)

Комментарий исходника

```
Registers the WebSocket routes with the provided WebRemoteControl module.
```

<a id="sym-881889"></a>

## FStageAppRouteHandler::UnregisterRoutes

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 105 · prototype

```
void FStageAppRouteHandler::UnregisterRoutes(IWebRemoteControlModule & WebRemoteControl)
```

[Разбор связанной реализации](symbols-0882.md#sym-881853)

Комментарий исходника

```
Unregisters the WebSocket routes with the provided WebRemoteControl module.
```

<a id="sym-881890"></a>

## FStageAppRouteHandler::RegisterEngineEvents

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 108 · prototype

```
void FStageAppRouteHandler::RegisterEngineEvents()
```

[Разбор связанной реализации](symbols-0882.md#sym-881852)

Комментарий исходника

```
Registers events that require the engine to be initialized first.
```

<a id="sym-881891"></a>

## FStageAppRouteHandler::UnregisterEngineEvents

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 111 · prototype

```
void FStageAppRouteHandler::UnregisterEngineEvents()
```

[Разбор связанной реализации](symbols-0882.md#sym-881854)

Комментарий исходника

```
Unregisters events that required the engine to be initialized first.
```

<a id="sym-881892"></a>

## FStageAppRouteHandler::RegisterRoute

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 115 · prototype

```
void FStageAppRouteHandler::RegisterRoute(TUniquePtr<FRemoteControlWebsocketRoute> Route)
```

[Разбор связанной реализации](symbols-0882.md#sym-881855)

Комментарий исходника

```
Register a WebSocket route with the WebRemoteControl module.
```

<a id="sym-881893"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 118 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881858)

Комментарий исходника

```
Handles creating a preview renderer.
```

<a id="sym-881894"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererSetRoot

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 121 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererSetRoot(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881859)

Комментарий исходника

```
Handles setting the root actor of a renderer.
```

<a id="sym-881895"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererConfigure

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 124 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererConfigure(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881860)

Комментарий исходника

```
Handles changing renderer settings.
```

<a id="sym-881896"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererDestroy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 127 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRendererDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881861)

Комментарий исходника

```
Handles destroying a preview renderer.
```

<a id="sym-881897"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 130 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewRender(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881862)

Комментарий исходника

```
Handles rendering a preview.
```

<a id="sym-881898"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragBegin

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 133 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragBegin(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881864)

Комментарий исходника

```
Handles beginning an actor drag operation.
```

<a id="sym-881899"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragMove

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 136 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragMove(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881866)

Комментарий исходника

```
Handles moving actors with a drag operation.
```

<a id="sym-881900"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragEnd

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 139 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorDragEnd(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881867)

Комментарий исходника

```
Handles ending an actor drag operation.
```

<a id="sym-881901"></a>

## FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 142 · prototype

```
void FStageAppRouteHandler::HandleWebSocketNDisplayPreviewActorCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881868)

Комментарий исходника

```
Handles creating an actor.
```

<a id="sym-881902"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppActorsDuplicate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 145 · prototype

```
void FStageAppRouteHandler::HandleWebSocketStageAppActorsDuplicate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881869)

Комментарий исходника

```
Handles duplicating actors.
```

<a id="sym-881903"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppClientObjectCreate

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 148 · prototype

```
void FStageAppRouteHandler::HandleWebSocketStageAppClientObjectCreate(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881870)

Комментарий исходника

```
Handles creating an object whose lifetime is tied to the lifetime of the requesting client's connection.
```

<a id="sym-881904"></a>

## FStageAppRouteHandler::HandleWebSocketStageAppClientObjectDestroy

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 151 · prototype

```
void FStageAppRouteHandler::HandleWebSocketStageAppClientObjectDestroy(const FRemoteControlWebSocketMessage & WebSocketMessage)
```

[Разбор связанной реализации](symbols-0882.md#sym-881871)

Комментарий исходника

```
Handles destroying an object whose lifetime is tied to the lifetime of the requesting client's connection.
```

<a id="sym-881905"></a>

## FStageAppRouteHandler::HandleClientDisconnected

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 154 · prototype

```
void FStageAppRouteHandler::HandleClientDisconnected(FGuid ClientId)
```

[Разбор связанной реализации](symbols-0882.md#sym-881872)

Комментарий исходника

```
Called when a client disconnects from the WebSocket server.
```

<a id="sym-881906"></a>

## FStageAppRouteHandler::OnTransactionStateChanged

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 160 · prototype

```
void FStageAppRouteHandler::OnTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

[Разбор связанной реализации](symbols-0882.md#sym-881865)

Комментарий исходника

```
Called when the state of an editor transaction changes.
```

<a id="sym-881907"></a>

## FStageAppRouteHandler::ChangePreviewRendererSettings

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 164 · prototype

```
void FStageAppRouteHandler::ChangePreviewRendererSettings(const FGuid & ClientId,int32 RendererId,const FRCWebSocketNDisplayPreviewRendererSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0882.md#sym-881873)

Комментарий исходника

```
Change the settings for a client's preview renderer.
```

<a id="sym-881908"></a>

## FStageAppRouteHandler::GetClientPerRendererData

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 167 · prototype

```
FPerRendererData * FStageAppRouteHandler::GetClientPerRendererData(const FGuid & ClientId,int32 RendererId)
```

[Разбор связанной реализации](symbols-0882.md#sym-881874)

Комментарий исходника

```
Get the nDisplay preview rendering data for the given client and renderer ID, or null if it's an invalid client/renderer ID.
```

<a id="sym-881909"></a>

## FStageAppRouteHandler::DragActors

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 170 · prototype

```
void FStageAppRouteHandler::DragActors(FPerRendererData & PreviewData,FVector2D DragPosition)
```

[Разбор связанной реализации](symbols-0882.md#sym-881875)

Комментарий исходника

```
Drag actors to the specified position.
```

<a id="sym-881910"></a>

## FStageAppRouteHandler::TimeOutDrags

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 173 · prototype

```
bool FStageAppRouteHandler::TimeOutDrags(float DeltaTime)
```

[Разбор связанной реализации](symbols-0882.md#sym-881876)

Комментарий исходника

```
Check if any actor drag operations have timed out, and if so, end them.
```

<a id="sym-881911"></a>

## FStageAppRouteHandler::EndActorDrag

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 176 · prototype

```
void FStageAppRouteHandler::EndActorDrag(FPerRendererData & PreviewData,const FGuid & ClientId,int32 RendererId,bool bEndedByClient)
```

[Разбор связанной реализации](symbols-0882.md#sym-881877)

Комментарий исходника

```
End a client's actor drag operation.
```

<a id="sym-881912"></a>

## FStageAppRouteHandler::SetRendererRootActorPath

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Private/StageAppRouteHandler.h, строка 179 · prototype

```
void FStageAppRouteHandler::SetRendererRootActorPath(const int32 RendererId,const FString & RootActorPath)
```

[Разбор связанной реализации](symbols-0882.md#sym-881857)

Комментарий исходника

```
Set root actor via path.
```

<a id="sym-881913"></a>

## UStageAppFunctionLibrary::GetAPIVersion

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppLibrary.h, строка 21 · prototype

```
FString UStageAppFunctionLibrary::GetAPIVersion()
```

[Разбор связанной реализации](symbols-0882.md#sym-881809)

Комментарий исходника

```
Get the current semantic version for the stage app API as a formatted string.
```

<a id="sym-881914"></a>

## UStageAppFunctionLibrary::GetRemoteControlWebInterfacePort

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppLibrary.h, строка 25 · prototype

```
int32 UStageAppFunctionLibrary::GetRemoteControlWebInterfacePort()
```

[Разбор связанной реализации](symbols-0882.md#sym-881810)

Комментарий исходника

```
Get the port number used to access the remote control web interface for this engine instance.
```

<a id="sym-881915"></a>

## UStageAppSettings::GetContainerName

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppSettings.h, строка 19 · function

```
FName UStageAppSettings::GetContainerName() const
```

AST · строки 19–22

```
21 Возвращает "Project"
```

<a id="sym-881916"></a>

## UStageAppSettings::GetCategoryName

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppSettings.h, строка 24 · function

```
FName UStageAppSettings::GetCategoryName() const
```

AST · строки 24–27

```
26 Возвращает "Plugins"
```

<a id="sym-881917"></a>

## UStageAppSettings::GetSectionName

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppSettings.h, строка 29 · function

```
FName UStageAppSettings::GetSectionName() const
```

AST · строки 29–32

```
31 Возвращает "Epic Stage App"
```

<a id="sym-881918"></a>

## UStageAppSettings::GetSectionText

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/Public/StageAppSettings.h, строка 34 · function

```
FText UStageAppSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "StageAppSettings", "StageAppSettingsSection", "Epic Stage App". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает NSLOCTEXT("StageAppSettings", "StageAppSettingsSection", "Epic Stage App")
```

<a id="sym-881919"></a>

## GetSample

Plugins/VirtualProduction/GeometryMask/Shaders/Private/GeometryMaskBlurCS.usf, строка 19 · function

```
float4 GetSample(float Weight,float Offset,float2 UV)
```

AST · строки 19–31

```
21 Объявляет — const float2 MinUV = float2(0, 0);
22 Объявляет — const float2 MaxUV = float2(1.0, 1.0);
23 Объявляет — const float2 Direction = BufferSizeAndDirection.zw;
24 Объявляет — const float2 BufferSize = BufferSizeAndDirection.xy;
25 Обновляет UV операцией *= с BufferSize
27 Объявляет — const float2 UVOffset = float2(Offset * BufferSize.x * Direction.x, Offset * BufferSize.y * Direction.y);
29 Возвращает (InputTexture.SampleLevel(InputSampler, clamp(UV + UVOffset, MinUV, MaxUV), 0) * Weight + InputTexture.SampleLevel(InputSampler, clamp(UV - UVOffset, MinUV, MaxUV), 0) * Weight)
```

<a id="sym-881920"></a>

## UGeometryMaskCanvas::PostEditChangeProperty

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 22 · function

```
void UGeometryMaskCanvas::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 22–40

```
24 Вызывает UObject::PostEditChangeProperty(InPropertyChangedEvent)
26 Объявляет — static TSet<FName> UpdateRenderParameterProperties = { ApplyBlurPropertyName, BlurStrengthPropertyName, ApplyFeatherPropertyName, OuterFeatherRadiusPropertyName, InnerFeatherRadiusPropertyName };
35 Объявляет — FName PropertyName = InPropertyChangedEvent.GetPropertyName();
36 Если (UpdateRenderParameterProperties.Contains(PropertyName))
38   Вызывает UpdateRenderParameters()
```

<a id="sym-881921"></a>

## UGeometryMaskCanvas::GetLevel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 43 · function

```
ULevel * UGeometryMaskCanvas::GetLevel() const
```

Возвращает результат CanvasId.Level.ResolveObjectPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает CanvasId.Level.ResolveObjectPtr()
```

<a id="sym-881922"></a>

## UGeometryMaskCanvas::GetWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 48 · function

```
const TArray<TWeakInterfacePtr<IGeometryMaskWriteInterface>> & UGeometryMaskCanvas::GetWriters() const
```

Границы Ctags · строки 48–51

```
50 Возвращает Writers
```

<a id="sym-881923"></a>

## UGeometryMaskCanvas::AddWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 53 · function

```
void UGeometryMaskCanvas::AddWriter(const TScriptInterface<IGeometryMaskWriteInterface> & InWriter)
```

AST · строки 53–77

```
55 Если (!ensure(InWriter))
57   Завершает вызов без значения
60 Вызывает RemoveInvalidWriters()
63 Если (Writers.IsEmpty())
65   Вызывает OnActivated().ExecuteIfBound()
68 Если (Writers.ContainsByPredicate([InWriter](const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InExistingWriter) { return InExistingWriter.IsValid() && InExistingWriter.GetObject() == InWriter.GetObject(); }))
73   Завершает вызов без значения
76 Вызывает Writers.Add(InWriter.GetObject())
```

<a id="sym-881924"></a>

## UGeometryMaskCanvas::AddWriter::__anon1ecb4bd00102

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 69 · function

```
UGeometryMaskCanvas::AddWriter::__anon1ecb4bd00102(const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InExistingWriter)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [InWriter]
70 Возвращает InExistingWriter.IsValid() && InExistingWriter.GetObject() == InWriter.GetObject()
```

<a id="sym-881925"></a>

## UGeometryMaskCanvas::AddWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 79 · function

```
void UGeometryMaskCanvas::AddWriters(const TArray<TScriptInterface<IGeometryMaskWriteInterface>> & InWriters)
```

AST · строки 79–91

```
81 Если (InWriters.IsEmpty())
83   Завершает вызов без значения
86 Вызывает RemoveInvalidWriters()
87 Перебор — for (const TScriptInterface<IGeometryMaskWriteInterface>& Writer : InWriters)
89   Вызывает AddWriter(Writer)
```

<a id="sym-881926"></a>

## UGeometryMaskCanvas::RemoveWriter

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 93 · function

```
void UGeometryMaskCanvas::RemoveWriter(const TScriptInterface<IGeometryMaskWriteInterface> & InWriter)
```

AST · строки 93–106

```
95 Если (!ensure(InWriter))
97   Завершает вызов без значения
100 Вызывает RemoveInvalidWriters()
102 Вызывает Writers.SetNum(Algo::RemoveIf(Writers, [InWriter](const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InExistingWriter) { return InExistingWriter.GetObject() == InWriter.GetObject(); }))
```

<a id="sym-881927"></a>

## UGeometryMaskCanvas::RemoveWriter::__anon1ecb4bd00202

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 103 · function

```
UGeometryMaskCanvas::RemoveWriter::__anon1ecb4bd00202(const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InExistingWriter)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [InWriter]
104 Возвращает InExistingWriter.GetObject() == InWriter.GetObject()
```

<a id="sym-881928"></a>

## UGeometryMaskCanvas::GetNumWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 108 · function

```
int32 UGeometryMaskCanvas::GetNumWriters() const
```

Возвращает результат Writers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Writers.Num()
```

<a id="sym-881929"></a>

## UGeometryMaskCanvas::IsDefaultCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 113 · function

```
bool UGeometryMaskCanvas::IsDefaultCanvas() const
```

Возвращает результат CanvasId.IsDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает CanvasId.IsDefault()
```

<a id="sym-881930"></a>

## UGeometryMaskCanvas::Free

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 118 · function

```
void UGeometryMaskCanvas::Free()
```

AST · строки 118–122

```
120 Вызывает Writers.Empty()
121 Вызывает OnDeactivated().ExecuteIfBound()
```

<a id="sym-881931"></a>

## UGeometryMaskCanvas::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 124 · function

```
UCanvasRenderTarget2D * UGeometryMaskCanvas::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 124–127

```
126 Возвращает nullptr
```

<a id="sym-881932"></a>

## UGeometryMaskCanvas::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 129 · function

```
UTextureRenderTarget2DArray * UGeometryMaskCanvas::GetRenderTarget() const
```

AST · строки 129–132

```
131 Возвращает CanvasResource ? CanvasResource->GetRenderTarget() : nullptr
```

<a id="sym-881933"></a>

## UGeometryMaskCanvas::GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 134 · function

```
int16 UGeometryMaskCanvas::GetRenderTargetSliceIndex() const
```

AST · строки 134–137

```
136 Возвращает CanvasResource ? CanvasResource->GetRenderTargetSliceIndex() : -1
```

<a id="sym-881934"></a>

## UGeometryMaskCanvas::BP_GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 139 · function

```
int32 UGeometryMaskCanvas::BP_GetRenderTargetSliceIndex() const
```

Возвращает результат GetRenderTargetSliceIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GetRenderTargetSliceIndex()
```

<a id="sym-881935"></a>

## UGeometryMaskCanvas::GetCanvasId

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 144 · function

```
const FGeometryMaskCanvasId & UGeometryMaskCanvas::GetCanvasId() const
```

Границы Ctags · строки 144–147

```
146 Возвращает CanvasId
```

<a id="sym-881936"></a>

## UGeometryMaskCanvas::GetCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 149 · function

```
FName UGeometryMaskCanvas::GetCanvasName() const
```

AST · строки 149–152

```
151 Возвращает CanvasName
```

<a id="sym-881937"></a>

## UGeometryMaskCanvas::IsBlurApplied

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 154 · function

```
bool UGeometryMaskCanvas::IsBlurApplied() const
```

AST · строки 154–157

```
156 Возвращает bApplyBlur
```

<a id="sym-881938"></a>

## UGeometryMaskCanvas::SetApplyBlur

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 159 · function

```
void UGeometryMaskCanvas::SetApplyBlur(const bool bInValue)
```

AST · строки 159–166

```
161 Если (bInValue != bApplyBlur)
163   Записывает в bApplyBlur значение bInValue
164   Вызывает UpdateRenderParameters()
```

<a id="sym-881939"></a>

## UGeometryMaskCanvas::GetBlurStrength

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 168 · function

```
double UGeometryMaskCanvas::GetBlurStrength() const
```

AST · строки 168–171

```
170 Возвращает BlurStrength
```

<a id="sym-881940"></a>

## UGeometryMaskCanvas::SetBlurStrength

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 173 · function

```
void UGeometryMaskCanvas::SetBlurStrength(const double InValue)
```

AST · строки 173–180

```
175 Если (!FMath::IsNearlyEqual(InValue, BlurStrength))
177   Записывает в BlurStrength значение InValue
178   Вызывает UpdateRenderParameters()
```

<a id="sym-881941"></a>

## UGeometryMaskCanvas::IsFeatherApplied

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 182 · function

```
bool UGeometryMaskCanvas::IsFeatherApplied() const
```

AST · строки 182–185

```
184 Возвращает bApplyFeather
```

<a id="sym-881942"></a>

## UGeometryMaskCanvas::SetApplyFeather

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 187 · function

```
void UGeometryMaskCanvas::SetApplyFeather(const bool bInValue)
```

AST · строки 187–194

```
189 Если (bInValue != bApplyFeather)
191   Записывает в bApplyFeather значение bInValue
192   Вызывает UpdateRenderParameters()
```

<a id="sym-881943"></a>

## UGeometryMaskCanvas::GetOuterFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 196 · function

```
int32 UGeometryMaskCanvas::GetOuterFeatherRadius() const
```

AST · строки 196–199

```
198 Возвращает OuterFeatherRadius
```

<a id="sym-881944"></a>

## UGeometryMaskCanvas::SetOuterFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 201 · function

```
void UGeometryMaskCanvas::SetOuterFeatherRadius(const int32 InValue)
```

AST · строки 201–208

```
203 Если (InValue != OuterFeatherRadius)
205   Записывает в OuterFeatherRadius значение InValue
206   Вызывает UpdateRenderParameters()
```

<a id="sym-881945"></a>

## UGeometryMaskCanvas::GetInnerFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 210 · function

```
int32 UGeometryMaskCanvas::GetInnerFeatherRadius() const
```

AST · строки 210–213

```
212 Возвращает InnerFeatherRadius
```

<a id="sym-881946"></a>

## UGeometryMaskCanvas::SetInnerFeatherRadius

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 215 · function

```
void UGeometryMaskCanvas::SetInnerFeatherRadius(const int32 InValue)
```

AST · строки 215–222

```
217 Если (InValue != InnerFeatherRadius)
219   Записывает в InnerFeatherRadius значение InValue
220   Вызывает UpdateRenderParameters()
```

<a id="sym-881947"></a>

## UGeometryMaskCanvas::GetColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 224 · function

```
EGeometryMaskColorChannel UGeometryMaskCanvas::GetColorChannel() const
```

AST · строки 224–227

```
226 Возвращает EGeometryMaskColorChannel::Red
```

<a id="sym-881948"></a>

## UGeometryMaskCanvas::RemoveInvalidWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 229 · function

```
void UGeometryMaskCanvas::RemoveInvalidWriters()
```

AST · строки 229–246

```
231 Если (Writers.IsEmpty())
233   Завершает вызов без значения
236 Вызывает Writers.SetNum(Algo::RemoveIf(Writers, [](const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InWriter) { return !InWriter.IsValid() || !IsValid(InWriter.GetObject()); }))
241 Если (Writers.IsEmpty())
244   Вызывает OnDeactivated().ExecuteIfBound()
```

<a id="sym-881949"></a>

## UGeometryMaskCanvas::RemoveInvalidWriters::__anon1ecb4bd00302

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 237 · function

```
UGeometryMaskCanvas::RemoveInvalidWriters::__anon1ecb4bd00302(const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InWriter)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — []
238 Возвращает !InWriter.IsValid() || !IsValid(InWriter.GetObject())
```

<a id="sym-881950"></a>

## UGeometryMaskCanvas::OnDrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 248 · function

```
void UGeometryMaskCanvas::OnDrawToCanvas(const FGeometryMaskDrawingContext & InDrawingContext,FSceneView & InView,FCanvas * InCanvas)
```

AST · строки 248–284

```
250 Если (!ensure(InCanvas))
252   Завершает вызов без значения
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGeometryMaskCanvas::OnDrawToCanvas)
258 Вызывает SortWriters()
260 Перебор — for (const TWeakInterfacePtr<IGeometryMaskWriteInterface>& WriterWeak : Writers)
262   Объявляет — IGeometryMaskWriteInterface* const Writer = WriterWeak.Get();
263   Если (!Writer || !Writer->IsMaskWriterEnabled())
265     Переходит к следующей итерации — continue;
270   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IGeometryMaskWriteInterface::OnDrawToCanvas)
271   Вызывает Writer->DrawToCanvas(InCanvas)
275   Если (UE::GeometryMask::FMaskWriter* MaskWriter = Writer->GetMaskWriter())
277     Вызывает MaskWriter->ForEachMaskPrimitive( [&InView](TNotNull<const UPrimitiveComponent*> InComponent) { InView.HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId()); })
```

<a id="sym-881951"></a>

## UGeometryMaskCanvas::OnDrawToCanvas::__anon1ecb4bd00402

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 279 · function

```
UGeometryMaskCanvas::OnDrawToCanvas::__anon1ecb4bd00402(TNotNull<const UPrimitiveComponent*> InComponent)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [&InView]
280 Вызывает InView.HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId())
```

<a id="sym-881952"></a>

## UGeometryMaskCanvas::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 286 · function

```
void UGeometryMaskCanvas::UpdateRenderParameters()
```

AST · строки 286–292

```
288 Если (CanvasResource)
290   Вызывает CanvasResource->UpdateRenderParameters(bApplyBlur, BlurStrength, bApplyFeather, OuterFeatherRadius, InnerFeatherRadius)
```

<a id="sym-881953"></a>

## UGeometryMaskCanvas::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 294 · function

```
void UGeometryMaskCanvas::Initialize(const ULevel * InLevel,FName InCanvasName)
```

AST · строки 294–296

```
295 Пустое тело функции.
```

<a id="sym-881954"></a>

## UGeometryMaskCanvas::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 298 · function

```
void UGeometryMaskCanvas::Initialize(const FInitParams & InInitParams)
```

AST · строки 298–306

```
300 Записывает в CanvasName значение InInitParams.CanvasName
301 Записывает в CanvasId значение FGeometryMaskCanvasId(InInitParams.Level, CanvasName)
303 Записывает в CanvasResource значение NewObject<UGeometryMaskCanvasResource>(this)
304 Вызывает CanvasResource->Initialize(InInitParams.RenderTarget, InInitParams.SliceIndex, InInitParams.SharedData)
305 Вызывает UpdateRenderParameters()
```

<a id="sym-881955"></a>

## UGeometryMaskCanvas::Update

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 308 · function

```
void UGeometryMaskCanvas::Update(const ULevel * InLevel,FSceneView & InView)
```

Передаёт управление RemoveInvalidWriters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает RemoveInvalidWriters()
```

<a id="sym-881956"></a>

## UGeometryMaskCanvas::GetSharedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 313 · function

```
TSharedPtr<FGeometryMaskCanvasSharedData> UGeometryMaskCanvas::GetSharedData() const
```

AST · строки 313–320

```
315 Если (CanvasResource)
317   Возвращает CanvasResource->GetSharedData()
319 Возвращает nullptr
```

<a id="sym-881957"></a>

## UGeometryMaskCanvas::AssignResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 322 · function

```
void UGeometryMaskCanvas::AssignResource(UGeometryMaskCanvasResource * InResource,const EGeometryMaskColorChannel InColorChannel)
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-881958"></a>

## UGeometryMaskCanvas::FreeResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 326 · function

```
void UGeometryMaskCanvas::FreeResource()
```

AST · строки 326–328

```
327 Пустое тело функции.
```

<a id="sym-881959"></a>

## UGeometryMaskCanvas::GetApplyBlurPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 330 · function

```
FName UGeometryMaskCanvas::GetApplyBlurPropertyName()
```

AST · строки 330–333

```
332 Возвращает ApplyBlurPropertyName
```

<a id="sym-881960"></a>

## UGeometryMaskCanvas::GetBlurStrengthPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 335 · function

```
FName UGeometryMaskCanvas::GetBlurStrengthPropertyName()
```

AST · строки 335–338

```
337 Возвращает BlurStrengthPropertyName
```

<a id="sym-881961"></a>

## UGeometryMaskCanvas::GetApplyFeatherPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 340 · function

```
FName UGeometryMaskCanvas::GetApplyFeatherPropertyName()
```

AST · строки 340–343

```
342 Возвращает ApplyFeatherPropertyName
```

<a id="sym-881962"></a>

## UGeometryMaskCanvas::GetOuterFeatherRadiusPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 345 · function

```
FName UGeometryMaskCanvas::GetOuterFeatherRadiusPropertyName()
```

AST · строки 345–348

```
347 Возвращает OuterFeatherRadiusPropertyName
```

<a id="sym-881963"></a>

## UGeometryMaskCanvas::GetInnerFeatherRadiusPropertyName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 350 · function

```
FName UGeometryMaskCanvas::GetInnerFeatherRadiusPropertyName()
```

AST · строки 350–353

```
352 Возвращает InnerFeatherRadiusPropertyName
```

<a id="sym-881964"></a>

## UGeometryMaskCanvas::SortWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 355 · function

```
void UGeometryMaskCanvas::SortWriters()
```

AST · строки 355–366

```
357 Вызывает Algo::SortBy(Writers, [](const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InWriter) { if (const IGeometryMaskWriteInterface* Writer = InWriter.Get()) { return Writer->GetParameters().OperationType; } return EGeometryMaskCompositeOperation::Num; })
```

<a id="sym-881965"></a>

## UGeometryMaskCanvas::SortWriters::__anon1ecb4bd00502

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvas.cpp, строка 358 · function

```
UGeometryMaskCanvas::SortWriters::__anon1ecb4bd00502(const TWeakInterfacePtr<IGeometryMaskWriteInterface>& InWriter)
```

Лямбда AST · строки 358–365

```
357 Захват лямбды — []
359 Если (const IGeometryMaskWriteInterface* Writer = InWriter.Get())
361   Возвращает Writer->GetParameters().OperationType
364 Возвращает EGeometryMaskCompositeOperation::Num
```

<a id="sym-881966"></a>

## AGeometryMaskCanvasActor::AGeometryMaskCanvasActor

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 11 · function

```
AGeometryMaskCanvasActor::AGeometryMaskCanvasActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–25

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PrimaryActorTick.bCanEverTick значение true
15 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
16 Вызывает SetActorTickEnabled(true)
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в bIsSpatiallyLoaded значение false
22 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
24 Записывает в Canvas значение nullptr
```

<a id="sym-881967"></a>

## AGeometryMaskCanvasActor::GetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 27 · function

```
UCanvasRenderTarget2D * AGeometryMaskCanvasActor::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-881968"></a>

## AGeometryMaskCanvasActor::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 32 · function

```
UTextureRenderTarget2DArray * AGeometryMaskCanvasActor::GetRenderTarget() const
```

AST · строки 32–35

```
34 Возвращает Canvas ? Canvas->GetRenderTarget() : nullptr
```

<a id="sym-881969"></a>

## AGeometryMaskCanvasActor::BeginPlay

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 37 · function

```
void AGeometryMaskCanvasActor::BeginPlay()
```

AST · строки 37–42

```
39 Вызывает Super::BeginPlay()
41 Вызывает TryResolveCanvas()
```

<a id="sym-881970"></a>

## AGeometryMaskCanvasActor::PostLoad

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 44 · function

```
void AGeometryMaskCanvasActor::PostLoad()
```

AST · строки 44–52

```
46 Вызывает Super::PostLoad()
48 Если (!HasAnyFlags(RF_ClassDefaultObject))
50   Вызывает TryResolveCanvas()
```

<a id="sym-881971"></a>

## AGeometryMaskCanvasActor::RerunConstructionScripts

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 55 · function

```
void AGeometryMaskCanvasActor::RerunConstructionScripts()
```

AST · строки 55–63

```
57 Вызывает Super::RerunConstructionScripts()
59 Если (!HasAnyFlags(RF_ClassDefaultObject))
61   Вызывает TryResolveCanvas()
```

<a id="sym-881972"></a>

## AGeometryMaskCanvasActor::TryResolveCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 66 · function

```
bool AGeometryMaskCanvasActor::TryResolveCanvas()
```

AST · строки 66–79

```
68 Если (!Canvas)
70   Если (UGeometryMaskWorldSubsystem* Subsystem = GetWorld()->GetSubsystem<UGeometryMaskWorldSubsystem>())
72     Записывает в Canvas значение Subsystem->GetNamedCanvas(GetLevel(), CanvasName, this)
76 Вызывает FindWriters()
78 Возвращает Canvas != nullptr
```

<a id="sym-881973"></a>

## AGeometryMaskCanvasActor::FindWriters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 81 · function

```
void AGeometryMaskCanvasActor::FindWriters()
```

AST · строки 81–107

```
84 Объявляет — TArray<AActor*> ChildActors;
85 Вызывает GetAttachedActors(ChildActors, true, true)
87 Объявляет — TArray<TScriptInterface<IGeometryMaskWriteInterface>> FoundWriters;
88 Вызывает FoundWriters.Reserve(ChildActors.Num())
90 Перебор — for (const TObjectPtr<AActor> ChildActor : ChildActors)
92   Если (ChildActor->Implements<UGeometryMaskWriteInterface>())
94     Вызывает FoundWriters.Add(ChildActor)
97   Вызывает FoundWriters.Append(ChildActor->GetComponentsByInterface(UGeometryMaskWriteInterface::StaticClass()))
100 Вызывает Writers.Reset()
101 Записывает в Writers значение FoundWriters
103 Если (Canvas)
105   Вызывает Canvas->AddWriters(Writers)
```

<a id="sym-881974"></a>

## AGeometryMaskCanvasActor::ForEachUsedCanvasName

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasActor.cpp, строка 109 · function

```
bool AGeometryMaskCanvasActor::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

Возвращает результат InFunc с аргументами CanvasName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает InFunc(CanvasName)
```

<a id="sym-881975"></a>

## UE::GeometryMask::Private::OverscanProjectionMatrix

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 26 · function

```
void UE::GeometryMask::Private::OverscanProjectionMatrix(FMatrix & InOutMatrix,const FIntPoint & InSize,const int32 InPadding)
```

AST · строки 26–38

```
28 Объявляет — const FVector2f Multiplier( static_cast<float>(InSize.X) / static_cast<float>(InSize.X + InPadding), static_cast<float>(InSize.Y) / static_cast<float>(InSize.Y + InPadding));
36 Обновляет InOutMatrix.M[0][0] операцией *= с Multiplier.X
37 Обновляет InOutMatrix.M[1][1] операцией *= с Multiplier.Y
```

<a id="sym-881976"></a>

## UGeometryMaskCanvasResource::UGeometryMaskCanvasResource

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 41 · function

```
UGeometryMaskCanvasResource::UGeometryMaskCanvasResource()
```

AST · строки 41–49

```
42 Инициализирует — : DefaultDrawingContext()
44 Объявляет — FGeometryMaskPostProcessParameters_Blur PostProcessParameters_Blur;
45 Записывает в PostProcess_Blur значение MakeShared<FGeometryMaskPostProcess_Blur>(PostProcessParameters_Blur)
47 Объявляет — FGeometryMaskPostProcessParameters_DistanceField PostProcessParameters_DistanceField;
48 Записывает в PostProcess_DistanceField значение MakeShared<FGeometryMaskPostProcess_DistanceField>(PostProcessParameters_DistanceField)
```

<a id="sym-881977"></a>

## UGeometryMaskCanvasResource::BeginDestroy

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 51 · function

```
void UGeometryMaskCanvasResource::BeginDestroy()
```

AST · строки 51–55

```
53 Вызывает Canvas.Reset()
54 Вызывает Super::BeginDestroy()
```

<a id="sym-881978"></a>

## UGeometryMaskCanvasResource::Initialize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 57 · function

```
void UGeometryMaskCanvasResource::Initialize(UTextureRenderTarget2DArray * InRenderTarget,int32 InSliceIndex,const TSharedPtr<FGeometryMaskCanvasSharedData> & InSharedData)
```

AST · строки 57–62

```
59 Записывает в RenderTarget значение InRenderTarget
60 Записывает в RenderTargetSliceIndex значение InSliceIndex
61 Записывает в SharedData значение InSharedData
```

<a id="sym-881979"></a>

## UGeometryMaskCanvasResource::GetNextAvailableColorChannel

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 64 · function

```
const EGeometryMaskColorChannel UGeometryMaskCanvasResource::GetNextAvailableColorChannel() const
```

AST · строки 64–67

```
66 Возвращает EGeometryMaskColorChannel::None
```

<a id="sym-881980"></a>

## UGeometryMaskCanvasResource::Checkout

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 69 · function

```
bool UGeometryMaskCanvasResource::Checkout(const EGeometryMaskColorChannel InColorChannel,const FGeometryMaskCanvasId & InRequestingCanvasId)
```

AST · строки 69–87

```
71 Если (!ensure(InColorChannel != EGeometryMaskColorChannel::Num && InColorChannel != EGeometryMaskColorChannel::None))
74   Возвращает false
77 Вызывает RemoveInvalidDrawingContexts()
79 Объявляет — FGeometryMaskDrawingContext* DrawingContext = GetDrawingContextForCanvas(InRequestingCanvasId);
80 Если (!ensure(DrawingContext))
83   Возвращает false
86 Возвращает true
```

<a id="sym-881981"></a>

## UGeometryMaskCanvasResource::Checkin

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 89 · function

```
bool UGeometryMaskCanvasResource::Checkin(const FGeometryMaskCanvasId & InRequestingCanvasId)
```

AST · строки 89–94

```
92 Вызывает RemoveInvalidDrawingContexts()
93 Возвращает false
```

<a id="sym-881982"></a>

## UGeometryMaskCanvasResource::Compact

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 96 · function

```
int32 UGeometryMaskCanvasResource::Compact()
```

AST · строки 96–99

```
98 Возвращает 0
```

<a id="sym-881983"></a>

## UGeometryMaskCanvasResource::GetNumChannelsUsed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 101 · function

```
int32 UGeometryMaskCanvasResource::GetNumChannelsUsed() const
```

AST · строки 101–104

```
103 Возвращает 1
```

<a id="sym-881984"></a>

## UGeometryMaskCanvasResource::IsAnyChannelUsed

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 106 · function

```
bool UGeometryMaskCanvasResource::IsAnyChannelUsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-881985"></a>

## UGeometryMaskCanvasResource::GetDependentCanvasIds

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 111 · function

```
TArray<FGeometryMaskCanvasId> UGeometryMaskCanvasResource::GetDependentCanvasIds() const
```

AST · строки 111–114

```
113 Возвращает {}
```

<a id="sym-881986"></a>

## UGeometryMaskCanvasResource::GetSharedData

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 116 · function

```
const TSharedPtr<FGeometryMaskCanvasSharedData> & UGeometryMaskCanvasResource::GetSharedData() const
```

Границы Ctags · строки 116–119

```
118 Возвращает SharedData
```

<a id="sym-881987"></a>

## UGeometryMaskCanvasResource::UpdateViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 121 · function

```
bool UGeometryMaskCanvasResource::UpdateViewportSize()
```

AST · строки 121–175

```
123 Если (!SharedData.IsValid())
125   Возвращает false
128 Записывает в SharedData->ViewportPadding значение FMath::Max(SharedData->ViewportPadding, GetRequiredViewportPadding())
131 Перебор — for (FGeometryMaskDrawingContext& DrawingContext : DrawingContextCache)
133   Записывает в SharedData->ViewportSize значение SharedData->ViewportSize.ComponentMax(DrawingContext.ViewportSize)
136 Если (SharedData->ViewportSize.Size() == 0)
138   Возвращает false
141 Записывает в MaxViewportSize значение SharedData->ViewportSize
143 Объявляет — const FIntPoint PaddedViewportSize = MaxViewportSize + SharedData->ViewportPadding;
144 Объявляет — int32 SizeX = PaddedViewportSize.X;
145 Объявляет — int32 SizeY = PaddedViewportSize.Y;
147 Если (const float RatioX = static_cast<float>(SizeX) / UE::GeometryMask::MaxTextureSize; RatioX > 1.0)
151   Записывает в SizeX значение UE::GeometryMask::MaxTextureSize
152   Обновляет SizeY операцией /= с RatioX
155 Если (const float RatioY = static_cast<float>(SizeY) / UE::GeometryMask::MaxTextureSize; RatioY > 1.0)
159   Записывает в SizeY значение UE::GeometryMask::MaxTextureSize
160   Обновляет SizeX операцией /= с RatioY
163 Записывает в SharedData->TextureSize значение FIntPoint(SizeX, SizeY)
165 Если (!RenderTarget || (RenderTarget->SizeX == SizeX && RenderTarget->SizeY == SizeY))
167   Возвращает false
171 Записывает в RenderTarget->SizeX значение SizeX
172 Записывает в RenderTarget->SizeY значение SizeY
173 Вызывает UE::GeometryMask::UpdateRenderTarget(RenderTarget)
174 Возвращает true
```

<a id="sym-881988"></a>

## UGeometryMaskCanvasResource::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 177 · function

```
void UGeometryMaskCanvasResource::UpdateRenderParameters(const EGeometryMaskColorChannel InColorChannel,const bool bInApplyBlur,const double InBlurStrength,bool bInApplyFeather,int32 InOuterFeatherRadius,int32 InInnerFeatherRadius)
```

Передаёт управление UpdateRenderParameters с аргументами bInApplyBlur, InBlurStrength, bInApplyFeather, InOuterFeatherRadius, InInnerFeatherRadius. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает UpdateRenderParameters(bInApplyBlur, InBlurStrength, bInApplyFeather, InOuterFeatherRadius, InInnerFeatherRadius)
```

<a id="sym-881989"></a>

## UGeometryMaskCanvasResource::UpdateRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 182 · function

```
void UGeometryMaskCanvasResource::UpdateRenderParameters(bool bInApplyBlur,double InBlurStrength,bool bInApplyFeather,int32 InOuterFeatherRadius,int32 InInnerFeatherRadius)
```

AST · строки 182–218

```
184 Если (RenderTargetSliceIndex < 0)
186   Вызывает UE_LOGF(LogGeometryMask, Error, "RenderTargetSliceIndex wasn't valid for setting shader parameters (was '%d', expected a valid index 0 or above", RenderTargetSliceIndex)
187   Завершает вызов без значения
190 Объявляет — FGeometryMaskPostProcessParameters_Blur BlurParameters = PostProcess_Blur->GetParameters();
192 Записывает в BlurParameters.SliceIndex значение RenderTargetSliceIndex
193 Записывает в BlurParameters.bApplyBlur значение bInApplyBlur && InBlurStrength > 0.0
194 Записывает в BlurParameters.BlurStrength значение InBlurStrength
196 Вызывает PostProcess_Blur->SetParameters(BlurParameters)
199 Объявляет — FGeometryMaskPostProcessParameters_DistanceField DFParameters = PostProcess_DistanceField->GetParameters();
201 Записывает в DFParameters.SliceIndex значение RenderTargetSliceIndex
202 Записывает в DFParameters.bCalculateDF значение bInApplyFeather && (InOuterFeatherRadius + InInnerFeatherRadius) > 0
203 Записывает в DFParameters.Radius значение FMath::Max(InOuterFeatherRadius, InInnerFeatherRadius)
205 Вызывает PostProcess_DistanceField->SetParameters(DFParameters)
208 Записывает в bApplyBlur значение BlurParameters.bApplyBlur
209 Записывает в bApplyDF значение DFParameters.bCalculateDF
211 Если (SharedData.IsValid())
213   Вызывает SharedData->Reset()
217 Вызывает UpdateViewportSize()
```

<a id="sym-881990"></a>

## UGeometryMaskCanvasResource::ResetRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 220 · function

```
void UGeometryMaskCanvasResource::ResetRenderParameters(EGeometryMaskColorChannel InColorChannel)
```

Передаёт управление ResetRenderParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает ResetRenderParameters()
```

<a id="sym-881991"></a>

## UGeometryMaskCanvasResource::ResetRenderParameters

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 225 · function

```
void UGeometryMaskCanvasResource::ResetRenderParameters()
```

Передаёт управление UpdateRenderParameters с аргументами /*bApplyBlur*/false, /*BlurStrength*/0.0, /*bApplyFeather*/false, /*OuterFeatherRadius*/0, /*InnerFeatherRadius*/0. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает UpdateRenderParameters(/*bApplyBlur*/false, /*BlurStrength*/0.0, /*bApplyFeather*/false, /*OuterFeatherRadius*/0, /*InnerFeatherRadius*/0)
```

<a id="sym-881992"></a>

## UGeometryMaskCanvasResource::SetViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 230 · function

```
void UGeometryMaskCanvasResource::SetViewportSize(FGeometryMaskDrawingContext & InDrawingContext,const FIntPoint & InViewportSize)
```

AST · строки 230–237

```
232 Если (InViewportSize.Size() > 0 && InDrawingContext.ViewportSize != InViewportSize)
234   Записывает в InDrawingContext.ViewportSize значение InViewportSize
235   Вызывает UpdateViewportSize()
```

<a id="sym-881993"></a>

## UGeometryMaskCanvasResource::GetMaxViewportSize

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 239 · function

```
const FIntPoint & UGeometryMaskCanvasResource::GetMaxViewportSize() const
```

Границы Ctags · строки 239–242

```
241 Возвращает MaxViewportSize
```

<a id="sym-881994"></a>

## UGeometryMaskCanvasResource::GetViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 244 · function

```
int32 UGeometryMaskCanvasResource::GetViewportPadding(const FGeometryMaskDrawingContext & InDrawingContext) const
```

Возвращает результат GetRequiredViewportPadding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает GetRequiredViewportPadding()
```

<a id="sym-881995"></a>

## UGeometryMaskCanvasResource::GetSharedViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 249 · function

```
int32 UGeometryMaskCanvasResource::GetSharedViewportPadding() const
```

AST · строки 249–252

```
251 Возвращает SharedData.IsValid() ? SharedData->ViewportPadding : 0
```

<a id="sym-881996"></a>

## UGeometryMaskCanvasResource::GetRequiredViewportPadding

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 254 · function

```
int32 UGeometryMaskCanvasResource::GetRequiredViewportPadding() const
```

AST · строки 254–275

```
256 Объявляет — int32 MaxFeatherRadius = 0;
258 Объявляет — const FGeometryMaskPostProcessParameters_DistanceField& DistanceFieldParameters = PostProcess_DistanceField->GetParameters();
259 Если (DistanceFieldParameters.bCalculateDF)
261   Записывает в MaxFeatherRadius значение FMath::Max(MaxFeatherRadius, DistanceFieldParameters.Radius)
265 Объявляет — int32 MaxBlurRadius = 0;
267 Объявляет — const FGeometryMaskPostProcessParameters_Blur& BlurParameters = PostProcess_Blur->GetParameters();
268 Если (BlurParameters.bApplyBlur)
270   Записывает в MaxBlurRadius значение FMath::Max(MaxBlurRadius, UE::GeometryMask::Internal::ComputeEffectiveKernelSize(BlurParameters.BlurStrength))
274 Возвращает FMath::Max(MaxFeatherRadius, MaxBlurRadius)
```

<a id="sym-881997"></a>

## UGeometryMaskCanvasResource::GetRenderTargetTexture

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 277 · function

```
UCanvasRenderTarget2D * UGeometryMaskCanvasResource::GetRenderTargetTexture()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 277–280

```
279 Возвращает nullptr
```

<a id="sym-881998"></a>

## UGeometryMaskCanvasResource::GetRenderTarget

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 282 · function

```
UTextureRenderTarget2DArray * UGeometryMaskCanvasResource::GetRenderTarget() const
```

AST · строки 282–285

```
284 Возвращает RenderTarget
```

<a id="sym-881999"></a>

## UGeometryMaskCanvasResource::GetRenderTargetSliceIndex

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 287 · function

```
int16 UGeometryMaskCanvasResource::GetRenderTargetSliceIndex() const
```

AST · строки 287–290

```
289 Возвращает RenderTargetSliceIndex
```

<a id="sym-882000"></a>

## UGeometryMaskCanvasResource::OnDrawToCanvas

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/Private/GeometryMaskCanvasResource.cpp, строка 292 · function

```
FOnGeometryMaskCanvasDraw & UGeometryMaskCanvasResource::OnDrawToCanvas()
```

Границы Ctags · строки 292–296

```
294 Объявляет — static FOnGeometryMaskCanvasDraw OnDrawToCanvasDelegate;
295 Возвращает OnDrawToCanvasDelegate
```

