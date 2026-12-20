# Записи 377001–378000

[По модулям](README.md) · [Предыдущий том](symbols-0377.md) · [Следующий том](symbols-0379.md)

<a id="sym-377001"></a>

## UNiagaraComponentPool::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 80 · prototype

```
void UNiagaraComponentPool::Cleanup(UWorld * World)
```

[Разбор связанной реализации](symbols-0370.md#sym-369947)

<a id="sym-377002"></a>

## UNiagaraComponentPool::ClearPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 83 · prototype

```
void UNiagaraComponentPool::ClearPool(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0370.md#sym-369948)

Комментарий исходника

```
Clear all free entires of the specified system.
```

<a id="sym-377003"></a>

## UNiagaraComponentPool::PrimePool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 85 · prototype

```
void UNiagaraComponentPool::PrimePool(UNiagaraSystem * Template,UWorld * World)
```

[Разбор связанной реализации](symbols-0370.md#sym-369949)

<a id="sym-377004"></a>

## UNiagaraComponentPool::CreateWorldParticleSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 86 · prototype

```
UNiagaraComponent * UNiagaraComponentPool::CreateWorldParticleSystem(UNiagaraSystem * Template,UWorld * World,ENCPoolMethod PoolingMethod)
```

[Разбор связанной реализации](symbols-0370.md#sym-369950)

<a id="sym-377005"></a>

## UNiagaraComponentPool::ReclaimWorldParticleSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 89 · prototype

```
void UNiagaraComponentPool::ReclaimWorldParticleSystem(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0370.md#sym-369951)

Комментарий исходника

```
Called when an in-use particle component is finished and wishes to be returned to the pool.
```

<a id="sym-377006"></a>

## UNiagaraComponentPool::PooledComponentDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 92 · prototype

```
void UNiagaraComponentPool::PooledComponentDestroyed(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0370.md#sym-369952)

Комментарий исходника

```
Notification that the component is being destroyed but has relevance to the component pool.
```

<a id="sym-377007"></a>

## UNiagaraComponentPool::RemoveComponentsBySystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 95 · prototype

```
void UNiagaraComponentPool::RemoveComponentsBySystem(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0370.md#sym-369953)

Комментарий исходника

```
Remove any components that are using this system.
```

<a id="sym-377008"></a>

## UNiagaraComponentPool::Dump

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 98 · prototype

```
void UNiagaraComponentPool::Dump()
```

[Разбор связанной реализации](symbols-0370.md#sym-369954)

Комментарий исходника

```
Dumps the current state of the pool to the log.
```

<a id="sym-377009"></a>

## FNiagaraComponentPropertyBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 19 · prototype

```
FNiagaraComponentPropertyBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-377010"></a>

## UNiagaraComponentRendererProperties::UNiagaraComponentRendererProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 54 · prototype

```
UNiagaraComponentRendererProperties::UNiagaraComponentRendererProperties()
```

[Разбор связанной реализации](symbols-0370.md#sym-369965)

<a id="sym-377011"></a>

## UNiagaraComponentRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 58 · prototype

```
void UNiagaraComponentRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0370.md#sym-369967)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377012"></a>

## UNiagaraComponentRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 59 · prototype

```
void UNiagaraComponentRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0370.md#sym-369969)

<a id="sym-377013"></a>

## UNiagaraComponentRendererProperties::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 60 · prototype

```
void UNiagaraComponentRendererProperties::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0370.md#sym-369974)

<a id="sym-377014"></a>

## UNiagaraComponentRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 63 · prototype

```
void UNiagaraComponentRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0370.md#sym-369975)

<a id="sym-377015"></a>

## UNiagaraComponentRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 66 · prototype

```
FNiagaraRenderer * UNiagaraComponentRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0370.md#sym-369976)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-377016"></a>

## UNiagaraComponentRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 67 · function

```
class:FNiagaraBoundsCalculator * UNiagaraComponentRendererProperties::CreateBoundsCalculator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–67

```
67 Возвращает nullptr
```

<a id="sym-377017"></a>

## UNiagaraComponentRendererProperties::IsSimTargetSupported

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 68 · function

```
bool UNiagaraComponentRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

AST · строки 68–68

```
68 Возвращает (InSimTarget == ENiagaraSimTarget::CPUSim)
```

<a id="sym-377018"></a>

## UNiagaraComponentRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 69 · function

```
void UNiagaraComponentRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

Границы Ctags · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-377019"></a>

## UNiagaraComponentRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 71 · prototype

```
void UNiagaraComponentRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & e)
```

[Разбор связанной реализации](symbols-0370.md#sym-369982)

<a id="sym-377020"></a>

## UNiagaraComponentRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 73 · prototype

```
void UNiagaraComponentRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369983)

<a id="sym-377021"></a>

## UNiagaraComponentRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 74 · prototype

```
void UNiagaraComponentRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369984)

<a id="sym-377022"></a>

## UNiagaraComponentRendererProperties::GetStackIcon

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 75 · prototype

```
const FSlateBrush * UNiagaraComponentRendererProperties::GetStackIcon() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369986)

<a id="sym-377023"></a>

## UNiagaraComponentRendererProperties::GetWidgetDisplayName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 76 · prototype

```
FText UNiagaraComponentRendererProperties::GetWidgetDisplayName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369987)

<a id="sym-377024"></a>

## UNiagaraComponentRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 78 · prototype

```
TArray<FNiagaraVariable> UNiagaraComponentRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369988)

<a id="sym-377025"></a>

## UNiagaraComponentRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 79 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraComponentRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0370.md#sym-369989)

<a id="sym-377026"></a>

## UNiagaraComponentRendererProperties::IsConvertible

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 142 · prototype

```
bool UNiagaraComponentRendererProperties::IsConvertible(const FNiagaraTypeDefinition & SourceType,const FNiagaraTypeDefinition & TargetType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369955)

<a id="sym-377027"></a>

## UNiagaraComponentRendererProperties::ToNiagaraType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 143 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::ToNiagaraType(FProperty * Property)
```

[Разбор связанной реализации](symbols-0370.md#sym-369956)

<a id="sym-377028"></a>

## UNiagaraComponentRendererProperties::GetFColorDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 144 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFColorDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369957)

<a id="sym-377029"></a>

## UNiagaraComponentRendererProperties::GetFRotatorDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 145 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFRotatorDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369958)

<a id="sym-377030"></a>

## UNiagaraComponentRendererProperties::GetFVector2DDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 146 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector2DDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369959)

<a id="sym-377031"></a>

## UNiagaraComponentRendererProperties::GetFVectorDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 147 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVectorDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369960)

<a id="sym-377032"></a>

## UNiagaraComponentRendererProperties::GetFVector4Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 148 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector4Def()
```

[Разбор связанной реализации](symbols-0370.md#sym-369961)

<a id="sym-377033"></a>

## UNiagaraComponentRendererProperties::GetFVector3fDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 149 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFVector3fDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369962)

<a id="sym-377034"></a>

## UNiagaraComponentRendererProperties::GetFQuatDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 150 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetFQuatDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369963)

<a id="sym-377035"></a>

## UNiagaraComponentRendererProperties::GetDoubleDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 151 · prototype

```
FNiagaraTypeDefinition UNiagaraComponentRendererProperties::GetDoubleDef()
```

[Разбор связанной реализации](symbols-0370.md#sym-369964)

<a id="sym-377036"></a>

## UNiagaraComponentRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 153 · prototype

```
void UNiagaraComponentRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0370.md#sym-369971)

<a id="sym-377037"></a>

## UNiagaraComponentRendererProperties::IsSupportedVariableForBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 156 · prototype

```
bool UNiagaraComponentRendererProperties::IsSupportedVariableForBinding(const FNiagaraVariableBase & InSourceForBinding,const FName & InTargetBindingName) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369972)

<a id="sym-377038"></a>

## UNiagaraComponentRendererProperties::NeedsSystemPostTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 159 · function

```
bool UNiagaraComponentRendererProperties::NeedsSystemPostTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-377039"></a>

## UNiagaraComponentRendererProperties::NeedsSystemCompletion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 160 · function

```
bool UNiagaraComponentRendererProperties::NeedsSystemCompletion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-377040"></a>

## UNiagaraComponentRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 163 · prototype

```
void UNiagaraComponentRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369968)

<a id="sym-377041"></a>

## UNiagaraComponentRendererProperties::CreateTemplateComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 168 · prototype

```
void UNiagaraComponentRendererProperties::CreateTemplateComponent()
```

[Разбор связанной реализации](symbols-0370.md#sym-369977)

<a id="sym-377042"></a>

## UNiagaraComponentRendererProperties::UpdateTemplateCoordinateSpace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 169 · prototype

```
void UNiagaraComponentRendererProperties::UpdateTemplateCoordinateSpace()
```

[Разбор связанной реализации](symbols-0370.md#sym-369978)

<a id="sym-377043"></a>

## UNiagaraComponentRendererProperties::UpdateSetterFunctions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 171 · prototype

```
void UNiagaraComponentRendererProperties::UpdateSetterFunctions()
```

[Разбор связанной реализации](symbols-0370.md#sym-369973)

<a id="sym-377044"></a>

## UNiagaraComponentRendererProperties::HasPropertyBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 173 · prototype

```
bool UNiagaraComponentRendererProperties::HasPropertyBinding(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369981)

<a id="sym-377045"></a>

## UNiagaraComponentRendererProperties::OnObjectsReplacedCallback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 177 · prototype

```
void UNiagaraComponentRendererProperties::OnObjectsReplacedCallback(const TMap<UObject *,UObject * > & ReplacementsMap)
```

[Разбор связанной реализации](symbols-0370.md#sym-369979)

Комментарий исходника

```
Callback for whenever any blueprint components are reinstanced
```

<a id="sym-377046"></a>

## UNiagaraComponentRendererProperties::OnObjectsReplacedInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentRendererProperties.h, строка 178 · prototype

```
void UNiagaraComponentRendererProperties::OnObjectsReplacedInternal(const TMap<UObject *,UObject * > & ReplacementsMap)
```

[Разбор связанной реализации](symbols-0370.md#sym-369980)

<a id="sym-377047"></a>

## FNiagaraComponentSettings::UpdateSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentSettings.h, строка 13 · prototype

```
void FNiagaraComponentSettings::UpdateSettings()
```

[Разбор связанной реализации](symbols-0371.md#sym-370002)

<a id="sym-377048"></a>

## FNiagaraComponentSettings::RequestUpdateSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentSettings.h, строка 14 · prototype

```
void FNiagaraComponentSettings::RequestUpdateSettings(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-0371.md#sym-370001)

<a id="sym-377049"></a>

## FNiagaraComponentSettings::IsSystemAllowedToRun

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentSettings.h, строка 15 · prototype

```
bool FNiagaraComponentSettings::IsSystemAllowedToRun(const UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0371.md#sym-370005)

<a id="sym-377050"></a>

## FNiagaraComponentSettings::IsEmitterAllowedToRun

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentSettings.h, строка 16 · prototype

```
bool FNiagaraComponentSettings::IsEmitterAllowedToRun(const FVersionedNiagaraEmitterData & EmitterData,const UNiagaraEmitter & NiagaraEmitter,const FGuid & EmitterHandleId)
```

[Разбор связанной реализации](symbols-0371.md#sym-370006)

<a id="sym-377051"></a>

## UNiagaraConvertInPlaceUtilityBase::Convert

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraConvertInPlaceUtilityBase.h, строка 22 · function

```
bool UNiagaraConvertInPlaceUtilityBase::Convert(UNiagaraScript * InOldScript,UNiagaraClipboardContent * InOldClipboardContent,UNiagaraScript * InNewScript,UNiagaraStackScriptHierarchyRoot * InHierarchyRoot,UNiagaraClipboardContent * InNewClipboardContent,UNiagaraNodeFunctionCall * InCallingNode,FText & OutMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-377052"></a>

## UNiagaraConvertInPlaceUtilityBase::UsesLegacyConversion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraConvertInPlaceUtilityBase.h, строка 25 · function

```
bool UNiagaraConvertInPlaceUtilityBase::UsesLegacyConversion()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-377053"></a>

## UNiagaraConvertInPlaceUtilityBase::ConvertInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraConvertInPlaceUtilityBase.h, строка 28 · function

```
bool UNiagaraConvertInPlaceUtilityBase::ConvertInputs(UNiagaraScript * InOldScript,UNiagaraClipboardContent * InOldClipboardContent,UNiagaraScript * InNewScript,UNiagaraClipboardContent * InNewClipboardContent,FText & OutMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-377054"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 25 · prototype

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const FNiagaraSystemInstance * Inst)
```

[Разбор связанной реализации](symbols-0371.md#sym-370067)

<a id="sym-377055"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 26 · prototype

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const FNiagaraSystemSimulation * Sim)
```

[Разбор связанной реализации](symbols-0371.md#sym-370068)

<a id="sym-377056"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 27 · prototype

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0371.md#sym-370069)

<a id="sym-377057"></a>

## FNiagaraCrashReporterScope::~FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 28 · prototype

```
FNiagaraCrashReporterScope::~FNiagaraCrashReporterScope()
```

[Разбор связанной реализации](symbols-0371.md#sym-370070)

<a id="sym-377058"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 36 · function

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const FNiagaraSystemInstance * Inst)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-377059"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 37 · function

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const FNiagaraSystemSimulation * Sim)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-377060"></a>

## FNiagaraCrashReporterScope::FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 38 · function

```
FNiagaraCrashReporterScope::FNiagaraCrashReporterScope(const UNiagaraSystem * System)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-377061"></a>

## FNiagaraCrashReporterScope::~FNiagaraCrashReporterScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCrashReporterHandler.h, строка 39 · prototype

```
FNiagaraCrashReporterScope::~FNiagaraCrashReporterScope()
```

[Разбор связанной реализации](symbols-0371.md#sym-370070)

<a id="sym-377062"></a>

## UNiagaraCullProxyComponent::CalcBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCullProxyComponent.h, строка 39 · prototype

```
FBoxSphereBounds UNiagaraCullProxyComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370072)

Комментарий исходника

```
UActorComponent Interface
```

<a id="sym-377063"></a>

## UNiagaraCullProxyComponent::CreateSceneProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCullProxyComponent.h, строка 40 · prototype

```
FPrimitiveSceneProxy * UNiagaraCullProxyComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370073)

<a id="sym-377064"></a>

## UNiagaraCullProxyComponent::RegisterCulledComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCullProxyComponent.h, строка 43 · prototype

```
bool UNiagaraCullProxyComponent::RegisterCulledComponent(UNiagaraComponent * Component,bool bForce)
```

[Разбор связанной реализации](symbols-0371.md#sym-370075)

<a id="sym-377065"></a>

## UNiagaraCullProxyComponent::UnregisterCulledComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCullProxyComponent.h, строка 44 · prototype

```
void UNiagaraCullProxyComponent::UnregisterCulledComponent(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0371.md#sym-370077)

<a id="sym-377066"></a>

## UNiagaraCullProxyComponent::TickCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCullProxyComponent.h, строка 46 · prototype

```
void UNiagaraCullProxyComponent::TickCullProxy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370074)

<a id="sym-377067"></a>

## UNiagaraDataChannel::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 53 · prototype

```
void UNiagaraDataChannel::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370079)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377068"></a>

## UNiagaraDataChannel::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 54 · prototype

```
void UNiagaraDataChannel::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370081)

<a id="sym-377069"></a>

## UNiagaraDataChannel::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 55 · prototype

```
void UNiagaraDataChannel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370082)

<a id="sym-377070"></a>

## UNiagaraDataChannel::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 56 · prototype

```
bool UNiagaraDataChannel::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370083)

<a id="sym-377071"></a>

## UNiagaraDataChannel::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 58 · prototype

```
void UNiagaraDataChannel::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0371.md#sym-370084)

<a id="sym-377072"></a>

## UNiagaraDataChannel::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 59 · prototype

```
void UNiagaraDataChannel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedDataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370086)

<a id="sym-377073"></a>

## UNiagaraDataChannel::GetAsset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 63 · function

```
const UNiagaraDataChannelAsset * UNiagaraDataChannel::GetAsset() const
```

AST · строки 63–63

```
63 Возвращает CastChecked<UNiagaraDataChannelAsset>(GetOuter())
```

<a id="sym-377074"></a>

## UNiagaraDataChannel::GetVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 64 · function

```
TConstArrayView<FNiagaraDataChannelVariable> UNiagaraDataChannel::GetVariables() const
```

AST · строки 64–64

```
64 Возвращает ChannelVariables
```

<a id="sym-377075"></a>

## UNiagaraDataChannel::KeepPreviousFrameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 67 · function

```
bool UNiagaraDataChannel::KeepPreviousFrameData() const
```

AST · строки 67–67

```
67 Возвращает bKeepPreviousFrameData
```

<a id="sym-377076"></a>

## UNiagaraDataChannel::GetAccessContextType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 70 · function

```
TNDCAccessContextType UNiagaraDataChannel::GetAccessContextType() const
```

AST · строки 70–70

```
70 Возвращает TNDCAccessContextType(FNDCAccessContextLegacy::StaticStruct())
```

<a id="sym-377077"></a>

## UNiagaraDataChannel::GetTransientAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 73 · prototype

```
FNDCAccessContextInst & UNiagaraDataChannel::GetTransientAccessContext() const
```

[Разбор связанной реализации](symbols-0378.md#sym-377088)

Комментарий исходника

```
Returns a pre allocated access context that you can use for accessing this data channel. Only safe to use from the game thread and it is not safe to hold onto this context after your access.
```

<a id="sym-377078"></a>

## UNiagaraDataChannel::CreateHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 76 · prototype

```
UNiagaraDataChannelHandler * UNiagaraDataChannel::CreateHandler(UWorld * OwningWorld) const
```

Явное объявление · строки 76–76

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-377079"></a>

## UNiagaraDataChannel::GetLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 78 · prototype

```
const FNiagaraDataChannelLayoutInfoPtr UNiagaraDataChannel::GetLayoutInfo() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370087)

<a id="sym-377080"></a>

## UNiagaraDataChannel::CreateGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 81 · prototype

```
FNiagaraDataChannelGameDataPtr UNiagaraDataChannel::CreateGameData() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370088)

Комментарий исходника

```
Creates a new GameData for this NDC.
```

<a id="sym-377081"></a>

## UNiagaraDataChannel::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 83 · prototype

```
bool UNiagaraDataChannel::IsValid() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370089)

<a id="sym-377082"></a>

## UNiagaraDataChannel::SetVerboseLogging

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 86 · function

```
void UNiagaraDataChannel::SetVerboseLogging(bool bValue)
```

Выполняет присваивание bVerboseLogging из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bVerboseLogging значение bValue
```

<a id="sym-377083"></a>

## UNiagaraDataChannel::GetVerboseLogging

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 87 · function

```
bool UNiagaraDataChannel::GetVerboseLogging() const
```

AST · строки 87–87

```
87 Возвращает bVerboseLogging
```

<a id="sym-377084"></a>

## UNiagaraDataChannel::ForEachDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 91 · prototype

```
void UNiagaraDataChannel::ForEachDataChannel(TFunc Func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-0371.md#sym-370259) · [строка 58](symbols-0371.md#sym-370261)

<a id="sym-377085"></a>

## UNiagaraDataChannel::ShouldEnforceTickGroupReadWriteOrder

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 93 · function

```
bool UNiagaraDataChannel::ShouldEnforceTickGroupReadWriteOrder() const
```

AST · строки 93–93

```
93 Возвращает bEnforceTickGroupReadWriteOrder
```

<a id="sym-377086"></a>

## UNiagaraDataChannel::GetFinalWriteTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 96 · function

```
ETickingGroup UNiagaraDataChannel::GetFinalWriteTickGroup() const
```

AST · строки 96–96

```
96 Возвращает FinalWriteTickGroup
```

<a id="sym-377087"></a>

## UNiagaraDataChannel::GetVersion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 100 · function

```
FGuid UNiagaraDataChannel::GetVersion() const
```

AST · строки 100–100

```
100 Возвращает VersionGuid
```

<a id="sym-377088"></a>

## UNiagaraDataChannel::GetTransientAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 146 · function

```
FNDCAccessContextInst & UNiagaraDataChannel::GetTransientAccessContext() const
```

Границы Ctags · строки 146–151

```
148 Вызывает check(IsInGameThread())
149 Вызывает TransientAccessContext.Init(GetAccessContextType())
150 Возвращает TransientAccessContext
```

<a id="sym-377089"></a>

## UNiagaraDataChannel::ForEachDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel.h, строка 154 · function

```
void UNiagaraDataChannel::ForEachDataChannel(TAction Func)
```

AST · строки 154–166

```
156 Цикл — for(TObjectIterator<UNiagaraDataChannel> It; It; ++It)
158   Объявляет — UNiagaraDataChannel* NDC = *It;
159   Если (NDC && NDC->HasAnyFlags(RF_ClassDefaultObject | RF_Transient) == false && Cast<UNiagaraDataChannelAsset>(NDC->GetOuter()) != nullptr)
163     Вызывает Func(*It)
```

<a id="sym-377090"></a>

## FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 19 · prototype

```
FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377091"></a>

## FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 21 · function

```
FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters(USceneComponent * Owner)
```

AST · строки 21–26

```
22 Инициализирует — : OwningComponent(Owner) , Location(FVector::ZeroVector) , bOverrideLocation(false)
25 Пустое тело функции.
```

<a id="sym-377092"></a>

## FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 28 · function

```
FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters(USceneComponent * Owner,FVector LocationOverride)
```

AST · строки 28–33

```
29 Инициализирует — : OwningComponent(Owner) , Location(LocationOverride) , bOverrideLocation(true)
32 Пустое тело функции.
```

<a id="sym-377093"></a>

## FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 35 · function

```
FNiagaraDataChannelSearchParameters::FNiagaraDataChannelSearchParameters(FVector InLocation)
```

AST · строки 35–40

```
36 Инициализирует — : OwningComponent(nullptr) , Location(InLocation) , bOverrideLocation(true)
39 Пустое тело функции.
```

<a id="sym-377094"></a>

## FNiagaraDataChannelSearchParameters::GetLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 42 · prototype

```
FVector FNiagaraDataChannelSearchParameters::GetLocation() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370092)

<a id="sym-377095"></a>

## FNiagaraDataChannelSearchParameters::GetOwner

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 43 · function

```
USceneComponent * FNiagaraDataChannelSearchParameters::GetOwner() const
```

AST · строки 43–43

```
43 Возвращает OwningComponent
```

<a id="sym-377096"></a>

## FNDCAccessContextBase::FNDCAccessContextBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 77 · prototype

```
FNDCAccessContextBase::FNDCAccessContextBase()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377097"></a>

## FNDCAccessContextBase::FNDCAccessContextBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 78 · function

```
FNDCAccessContextBase::FNDCAccessContextBase(USceneComponent * Owner)
```

AST · строки 78–82

```
79 Инициализирует — : OwningComponent(Owner) , bIsAutoLinkingSystem(false)
81 Пустое тело функции.
```

<a id="sym-377098"></a>

## FNDCAccessContextBase::GetOwner

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 84 · function

```
USceneComponent * FNDCAccessContextBase::GetOwner() const
```

AST · строки 84–84

```
84 Возвращает OwningComponent
```

<a id="sym-377099"></a>

## FNDCSpawnedSystemRef::FNDCSpawnedSystemRef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 103 · prototype

```
FNDCSpawnedSystemRef::FNDCSpawnedSystemRef()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377100"></a>

## FNDCSpawnedSystemRef::FNDCSpawnedSystemRef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 104 · prototype

```
FNDCSpawnedSystemRef::FNDCSpawnedSystemRef(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0371.md#sym-370090)

<a id="sym-377101"></a>

## FNDCSpawnedSystemRef::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 109 · function

```
UNiagaraComponent * FNDCSpawnedSystemRef::Get() const
```

Возвращает результат SpawnedSystem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает SpawnedSystem.Get()
```

<a id="sym-377102"></a>

## FNDCAccessContext::FNDCAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 121 · prototype

```
FNDCAccessContext::FNDCAccessContext()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377103"></a>

## FNDCAccessContext::FNDCAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 122 · function

```
FNDCAccessContext::FNDCAccessContext(USceneComponent * Owner)
```

AST · строки 122–125

```
123 Инициализирует — : FNDCAccessContextBase(Owner)
124 Пустое тело функции.
```

<a id="sym-377104"></a>

## FNDCAccessContext::FNDCAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 127 · function

```
FNDCAccessContext::FNDCAccessContext(USceneComponent * Owner,FVector LocationOverride)
```

AST · строки 127–133

```
128 Инициализирует — : FNDCAccessContextBase(Owner) , Location(LocationOverride) , bOverrideLocation(true) , bOverrideSystemToSpawn(false)
132 Пустое тело функции.
```

<a id="sym-377105"></a>

## FNDCAccessContext::FNDCAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 135 · function

```
FNDCAccessContext::FNDCAccessContext(FVector InLocation)
```

AST · строки 135–141

```
136 Инициализирует — : FNDCAccessContextBase(nullptr) , Location(InLocation) , bOverrideLocation(true) , bOverrideSystemToSpawn(false)
140 Пустое тело функции.
```

<a id="sym-377106"></a>

## FNDCAccessContext::GetLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 143 · prototype

```
FVector FNDCAccessContext::GetLocation() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370091)

<a id="sym-377107"></a>

## FNDCAccessContext::ForEachSpawnedSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 172 · prototype

```
void FNDCAccessContext::ForEachSpawnedSystem(TAction Func) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377127)

<a id="sym-377108"></a>

## FNDCAccessContext::GetSpawnedSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 175 · prototype

```
void FNDCAccessContext::GetSpawnedSystems(TContainerType & Container) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377128)

<a id="sym-377109"></a>

## FNDCAccessContextLegacy::FNDCAccessContextLegacy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 184 · prototype

```
FNDCAccessContextLegacy::FNDCAccessContextLegacy()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377110"></a>

## FNDCAccessContextLegacy::FNDCAccessContextLegacy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 185 · function

```
FNDCAccessContextLegacy::FNDCAccessContextLegacy(USceneComponent * Owner)
```

AST · строки 185–188

```
186 Инициализирует — : FNDCAccessContextBase(Owner)
187 Пустое тело функции.
```

<a id="sym-377111"></a>

## FNDCAccessContextLegacy::FNDCAccessContextLegacy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 190 · function

```
FNDCAccessContextLegacy::FNDCAccessContextLegacy(USceneComponent * Owner,FVector LocationOverride)
```

AST · строки 190–195

```
191 Инициализирует — : FNDCAccessContextBase(Owner) , Location(LocationOverride) , bOverrideLocation(true)
194 Пустое тело функции.
```

<a id="sym-377112"></a>

## FNDCAccessContextLegacy::FNDCAccessContextLegacy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 197 · function

```
FNDCAccessContextLegacy::FNDCAccessContextLegacy(FVector InLocation)
```

AST · строки 197–202

```
198 Инициализирует — : FNDCAccessContextBase(nullptr) , Location(InLocation) , bOverrideLocation(true)
201 Пустое тело функции.
```

<a id="sym-377113"></a>

## FNDCAccessContextLegacy::GetLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 204 · prototype

```
FVector FNDCAccessContextLegacy::GetLocation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-377114"></a>

## TNDCAccessContextType::TNDCAccessContextType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 219 · prototype

```
TNDCAccessContextType::TNDCAccessContextType()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377115"></a>

## TNDCAccessContextType::TNDCAccessContextType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 220 · function

```
TNDCAccessContextType::TNDCAccessContextType(UScriptStruct * InStruct)
```

AST · строки 220–224

```
221 Инициализирует — : AccessContextStruct(InStruct && InStruct->IsChildOf(FNDCAccessContextBase::StaticStruct()) ? InStruct : nullptr)
223 Вызывает check(AccessContextStruct)
```

<a id="sym-377116"></a>

## TNDCAccessContextType::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 226 · function

```
const UScriptStruct * TNDCAccessContextType::Get() const
```

AST · строки 226–226

```
226 Возвращает AccessContextStruct
```

<a id="sym-377117"></a>

## TNDCAccessContextType::Get_MutableInteropOnly

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 229 · function

```
UScriptStruct * TNDCAccessContextType::Get_MutableInteropOnly() const
```

AST · строки 229–229

```
229 Возвращает const_cast<UScriptStruct*>(AccessContextStruct)
```

<a id="sym-377118"></a>

## FNDCAccessContextInst::FNDCAccessContextInst

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 246 · prototype

```
FNDCAccessContextInst::FNDCAccessContextInst()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377119"></a>

## FNDCAccessContextInst::FNDCAccessContextInst

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 247 · function

```
FNDCAccessContextInst::FNDCAccessContextInst(TNDCAccessContextType AccessContextType)
```

AST · строки 247–250

```
249 Вызывает AccessContext.InitializeAs(AccessContextType.Get())
```

<a id="sym-377120"></a>

## FNDCAccessContextInst::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 252 · function

```
bool FNDCAccessContextInst::Init(TNDCAccessContextType ParamsType)
```

AST · строки 252–256

```
254 Вызывает AccessContext.InitializeAs(ParamsType.Get())
255 Возвращает AccessContext.IsValid()
```

<a id="sym-377121"></a>

## FNDCAccessContextInst::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 258 · prototype

```
bool FNDCAccessContextInst::operator ==(const FNDCAccessContextInst &) const
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-377122"></a>

## FNDCAccessContextInst::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 260 · function

```
void FNDCAccessContextInst::Reset()
```

Передаёт управление AccessContext.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает AccessContext.Reset()
```

<a id="sym-377123"></a>

## FNDCAccessContextInst::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 265 · function

```
bool FNDCAccessContextInst::IsValid() const
```

Возвращает результат AccessContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает AccessContext.IsValid()
```

<a id="sym-377124"></a>

## FNDCAccessContextInst::GetChecked

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 268 · function

```
T & FNDCAccessContextInst::GetChecked()
```

Границы Ctags · строки 268–268

```
268 Возвращает AccessContext.GetMutable<T>()
```

<a id="sym-377125"></a>

## FNDCAccessContextInst::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 271 · function

```
T * FNDCAccessContextInst::Get()
```

AST · строки 271–271

```
271 Возвращает AccessContext.GetMutablePtr<T>()
```

<a id="sym-377126"></a>

## FNDCAccessContextInst::GetScriptStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContext.h, строка 273 · function

```
const UScriptStruct * FNDCAccessContextInst::GetScriptStruct() const
```

Возвращает результат AccessContext.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает AccessContext.GetScriptStruct()
```

<a id="sym-377127"></a>

## FNDCAccessContext::ForEachSpawnedSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContextImpl.h, строка 8 · function

```
void FNDCAccessContext::ForEachSpawnedSystem(TAction Func) const
```

AST · строки 8–17

```
10 Перебор — for ( const FNDCSpawnedSystemRef& SysRef : SpawnedSystems )
12   Если (UNiagaraComponent* Comp = SysRef.Get())
14     Вызывает Func(Comp)
```

<a id="sym-377128"></a>

## FNDCAccessContext::GetSpawnedSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessContextImpl.h, строка 20 · function

```
void FNDCAccessContext::GetSpawnedSystems(TContainerType & Container) const
```

AST · строки 20–29

```
22 Перебор — for ( const FNDCSpawnedSystemRef& SysRef : SpawnedSystems )
24   Если (UNiagaraComponent* Comp = SysRef.Get())
26     Вызывает Container.Add(Comp)
```

<a id="sym-377129"></a>

## UNiagaraDataChannelReader::ReadData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 29 · prototype

```
bool UNiagaraDataChannelReader::ReadData(const FNiagaraVariableBase & Var,int32 Index,T & OutData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370097)

<a id="sym-377130"></a>

## UNiagaraDataChannelReader::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 33 · prototype

```
void UNiagaraDataChannelReader::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370093)

<a id="sym-377131"></a>

## UNiagaraDataChannelReader::InitAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 43 · prototype

```
bool UNiagaraDataChannelReader::InitAccess(FNiagaraDataChannelSearchParameters SearchParams,bool bReadPrevFrameData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370094)

Комментарий исходника

```
Call before each access to the data channel to grab the correct data to read.
NOTE: Init access is only to support legacy flows. Please use Begin Read.
```

<a id="sym-377132"></a>

## UNiagaraDataChannelReader::BeginRead

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 46 · prototype

```
bool UNiagaraDataChannelReader::BeginRead(FNDCAccessContextInst & AccessContext,bool bReadPrevFrameData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370095)

Комментарий исходника

```
Call before each access to the data channel to grab the correct data to read.
```

<a id="sym-377133"></a>

## UNiagaraDataChannelReader::Num

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 49 · prototype

```
int32 UNiagaraDataChannelReader::Num() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370096)

<a id="sym-377134"></a>

## UNiagaraDataChannelReader::ReadFloat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 52 · prototype

```
double UNiagaraDataChannelReader::ReadFloat(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370098)

<a id="sym-377135"></a>

## UNiagaraDataChannelReader::ReadVector2D

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 55 · prototype

```
FVector2D UNiagaraDataChannelReader::ReadVector2D(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370099)

<a id="sym-377136"></a>

## UNiagaraDataChannelReader::ReadVector

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 58 · prototype

```
FVector UNiagaraDataChannelReader::ReadVector(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370100)

<a id="sym-377137"></a>

## UNiagaraDataChannelReader::ReadVector4

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 61 · prototype

```
FVector4 UNiagaraDataChannelReader::ReadVector4(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370101)

<a id="sym-377138"></a>

## UNiagaraDataChannelReader::ReadQuat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 64 · prototype

```
FQuat UNiagaraDataChannelReader::ReadQuat(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370102)

<a id="sym-377139"></a>

## UNiagaraDataChannelReader::ReadLinearColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 67 · prototype

```
FLinearColor UNiagaraDataChannelReader::ReadLinearColor(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370103)

<a id="sym-377140"></a>

## UNiagaraDataChannelReader::ReadInt

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 70 · prototype

```
int32 UNiagaraDataChannelReader::ReadInt(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370104)

<a id="sym-377141"></a>

## UNiagaraDataChannelReader::ReadEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 73 · prototype

```
uint8 UNiagaraDataChannelReader::ReadEnum(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370105)

<a id="sym-377142"></a>

## UNiagaraDataChannelReader::ReadBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 76 · prototype

```
bool UNiagaraDataChannelReader::ReadBool(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370106)

<a id="sym-377143"></a>

## UNiagaraDataChannelReader::ReadPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 79 · prototype

```
FVector UNiagaraDataChannelReader::ReadPosition(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370107)

<a id="sym-377144"></a>

## UNiagaraDataChannelReader::ReadID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 82 · prototype

```
FNiagaraID UNiagaraDataChannelReader::ReadID(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370108)

<a id="sym-377145"></a>

## UNiagaraDataChannelReader::ReadSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 85 · prototype

```
FNiagaraSpawnInfo UNiagaraDataChannelReader::ReadSpawnInfo(FName VarName,int32 Index,bool & IsValid) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370109)

<a id="sym-377146"></a>

## UNiagaraDataChannelWriter::WriteData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 102 · function

```
void UNiagaraDataChannelWriter::WriteData(const FNiagaraVariableBase & Var,int32 Index,const T & InData)
```

AST · строки 102–111

```
104 Если (ensure(Data.IsValid()))
106   Если (FNiagaraDataChannelVariableBuffer* VarBuffer = Data->FindVariableBuffer(Var))
108     Вызывает VarBuffer->Write<T>(Index, InData)
```

<a id="sym-377147"></a>

## UNiagaraDataChannelWriter::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 113 · prototype

```
void UNiagaraDataChannelWriter::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370110)

<a id="sym-377148"></a>

## UNiagaraDataChannelWriter::InitWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 123 · prototype

```
bool UNiagaraDataChannelWriter::InitWrite(FNiagaraDataChannelSearchParameters SearchParams,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370111)

Комментарий исходника

```
Call before each batch of writes to allocate the data we'll be writing to.
NOTE: Init Write is only to support legacy flows. Please use Begin Write.
```

<a id="sym-377149"></a>

## UNiagaraDataChannelWriter::BeginWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 126 · prototype

```
bool UNiagaraDataChannelWriter::BeginWrite(FNDCAccessContextInst & AccessContext,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370112)

Комментарий исходника

```
Call before each batch of writes to allocate the data we'll be writing to.
```

<a id="sym-377150"></a>

## UNiagaraDataChannelWriter::Num

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 129 · prototype

```
int32 UNiagaraDataChannelWriter::Num() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370113)

<a id="sym-377151"></a>

## UNiagaraDataChannelWriter::WriteFloat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 132 · prototype

```
void UNiagaraDataChannelWriter::WriteFloat(FName VarName,int32 Index,double InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370114)

<a id="sym-377152"></a>

## UNiagaraDataChannelWriter::WriteVector2D

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 135 · prototype

```
void UNiagaraDataChannelWriter::WriteVector2D(FName VarName,int32 Index,FVector2D InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370115)

<a id="sym-377153"></a>

## UNiagaraDataChannelWriter::WriteVector

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 138 · prototype

```
void UNiagaraDataChannelWriter::WriteVector(FName VarName,int32 Index,FVector InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370116)

<a id="sym-377154"></a>

## UNiagaraDataChannelWriter::WriteVector4

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 141 · prototype

```
void UNiagaraDataChannelWriter::WriteVector4(FName VarName,int32 Index,FVector4 InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370117)

<a id="sym-377155"></a>

## UNiagaraDataChannelWriter::WriteQuat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 144 · prototype

```
void UNiagaraDataChannelWriter::WriteQuat(FName VarName,int32 Index,FQuat InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370118)

<a id="sym-377156"></a>

## UNiagaraDataChannelWriter::WriteLinearColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 147 · prototype

```
void UNiagaraDataChannelWriter::WriteLinearColor(FName VarName,int32 Index,FLinearColor InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370119)

<a id="sym-377157"></a>

## UNiagaraDataChannelWriter::WriteInt

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 150 · prototype

```
void UNiagaraDataChannelWriter::WriteInt(FName VarName,int32 Index,int32 InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370120)

<a id="sym-377158"></a>

## UNiagaraDataChannelWriter::WriteEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 153 · prototype

```
void UNiagaraDataChannelWriter::WriteEnum(FName VarName,int32 Index,uint8 InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370121)

<a id="sym-377159"></a>

## UNiagaraDataChannelWriter::WriteBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 156 · prototype

```
void UNiagaraDataChannelWriter::WriteBool(FName VarName,int32 Index,bool InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370122)

<a id="sym-377160"></a>

## UNiagaraDataChannelWriter::WriteSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 159 · prototype

```
void UNiagaraDataChannelWriter::WriteSpawnInfo(FName VarName,int32 Index,FNiagaraSpawnInfo InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370123)

<a id="sym-377161"></a>

## UNiagaraDataChannelWriter::WritePosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 162 · prototype

```
void UNiagaraDataChannelWriter::WritePosition(FName VarName,int32 Index,FVector InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370124)

<a id="sym-377162"></a>

## UNiagaraDataChannelWriter::WriteID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 165 · prototype

```
void UNiagaraDataChannelWriter::WriteID(FName VarName,int32 Index,FNiagaraID InData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370125)

<a id="sym-377163"></a>

## FNDCAccessorBase::IsInitialized

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 274 · function

```
bool FNDCAccessorBase::IsInitialized() const
```

AST · строки 274–274

```
274 Возвращает CachedLayout.IsValid() && !CachedLayout.IsUnique()
```

<a id="sym-377164"></a>

## FNDCAccessorBase::IsInitialized

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 275 · function

```
bool FNDCAccessorBase::IsInitialized(UNiagaraDataChannel * NDC) const
```

AST · строки 275–275

```
275 Возвращает CachedLayout.IsValid() && !CachedLayout.IsUnique() && NDC && CachedLayout == NDC->GetLayoutInfo()
```

<a id="sym-377165"></a>

## FNDCAccessorBase::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 278 · prototype

```
void FNDCAccessorBase::Init(const UNiagaraDataChannel * DataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370128)

Комментарий исходника

```
Initialize the writer and update cached layout information.
```

<a id="sym-377166"></a>

## FNDCVarAccessorBase::FNDCVarAccessorBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 299 · prototype

```
FNDCVarAccessorBase::FNDCVarAccessorBase(FNDCAccessorBase & Owner,FNiagaraVariableBase InVariable,bool bInIsRequired)
```

[Разбор связанной реализации](symbols-0371.md#sym-370126)

<a id="sym-377167"></a>

## FNDCVarAccessorBase::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 300 · prototype

```
void FNDCVarAccessorBase::Init(const UNiagaraDataChannel * DataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370127)

<a id="sym-377168"></a>

## FNDCVarAccessorBase::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 301 · function

```
bool FNDCVarAccessorBase::IsValid() const
```

Результат определяет оператор != для левого операнда VarOffset и правого операнда INDEX_NONE.

AST · строки 301–301

```
301 Возвращает VarOffset != INDEX_NONE
```

<a id="sym-377169"></a>

## FNDCVarAccessorBase::ValidateLayout

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 306 · function

```
void FNDCVarAccessorBase::ValidateLayout() const
```

AST · строки 306–306

```
306 Вызывает checkf(WeakNDC->IsValid() && WeakNDC->GetLayoutInfo() == DebugCachedLayout, TEXT("NDC Variable being accessed with stale layout info."))
```

<a id="sym-377170"></a>

## FNDCVarAccessorBase::ValidateLayout

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 308 · function

```
void FNDCVarAccessorBase::ValidateLayout() const
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-377171"></a>

## FNDCVarAccessorBase::WriteInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 312 · function

```
bool FNDCVarAccessorBase::WriteInternal(const FNiagaraDataChannelGameDataPtr & Data,int32 Index,const T & InValue)
```

AST · строки 312–319

```
314 Если (VarOffset != INDEX_NONE)
316   Возвращает Data->Write<T>(VarOffset, Index, InValue)
318 Возвращает false
```

<a id="sym-377172"></a>

## FNDCVarAccessorBase::ReadInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 322 · function

```
bool FNDCVarAccessorBase::ReadInternal(const FNiagaraDataChannelGameDataPtr & Data,int32 Index,T & OutValue,bool bPreviousFrame)
```

AST · строки 322–329

```
324 Если (VarOffset != INDEX_NONE)
326   Возвращает Data->Read<T>(VarOffset, Index, OutValue, bPreviousFrame)
328 Возвращает false
```

<a id="sym-377173"></a>

## FNDCWriterBase::BeginWrite_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 346 · prototype

```
bool FNDCWriterBase::BeginWrite_Internal(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,TContext & AccessContext,int32 InCount,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

[Разбор связанной реализации](symbols-0378.md#sym-377195)

<a id="sym-377174"></a>

## FNDCWriterBase::BeginWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 353 · prototype

```
UE_API bool FNDCWriterBase::BeginWrite(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,FNDCAccessContextInst & AccessContext,int32 InCount,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370130)

Комментарий исходника

```
Finds the correct target NDC data using the current AccessContext.
Allocates enough space in the target NDC data.
Refreshes internal layout info if needed.
```

<a id="sym-377175"></a>

## FNDCWriterBase::BeginWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 356 · prototype

```
UE_API bool FNDCWriterBase::BeginWrite(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,FNiagaraDataChannelSearchParameters SearchParams,int32 InCount,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370131)

Комментарий исходника

```
Legacy version taking an old FNiagaraDataChannelSearchParameters struct. Works for legacy code but will not support newer NDC types or features.
```

<a id="sym-377176"></a>

## FNDCWriterBase::EndWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 359 · prototype

```
UE_API void FNDCWriterBase::EndWrite()
```

[Разбор связанной реализации](symbols-0371.md#sym-370129)

Комментарий исходника

```
Finalizes the write and free/reset any data.
```

<a id="sym-377177"></a>

## FNDCScopedWriter::FNDCScopedWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 372 · function

```
FNDCScopedWriter::FNDCScopedWriter(TNDCWriterType & InWriter)
```

AST · строки 372–372

```
372 Инициализирует — : Writer(InWriter)
372 Пустое тело функции.
```

<a id="sym-377178"></a>

## FNDCScopedWriter::~FNDCScopedWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 373 · function

```
FNDCScopedWriter::~FNDCScopedWriter()
```

Передаёт управление Writer.EndWrite без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–373

```
373 Вызывает Writer.EndWrite()
```

<a id="sym-377179"></a>

## FNDCScopedWriter::operator ->

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 374 · function

```
TNDCWriterType * FNDCScopedWriter::operator ->()
```

Применяет унарный оператор & к Writer и возвращает результат.

AST · строки 374–374

```
374 Возвращает &Writer
```

<a id="sym-377180"></a>

## FNDCReaderBase::BeginRead_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 385 · prototype

```
bool FNDCReaderBase::BeginRead_Internal(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,TContext & SearchParams,bool bInPreviousFrame)
```

[Разбор связанной реализации](symbols-0378.md#sym-377196)

<a id="sym-377181"></a>

## FNDCReaderBase::BeginRead

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 390 · prototype

```
UE_API bool FNDCReaderBase::BeginRead(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,FNDCAccessContextInst & AccessContext,bool bInPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370132)

Комментарий исходника

```
Finds the correct source NDC data using the current AccessContext.
```

<a id="sym-377182"></a>

## FNDCReaderBase::BeginRead

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 393 · prototype

```
UE_API bool FNDCReaderBase::BeginRead(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,FNiagaraDataChannelSearchParameters SearchParams,bool bInPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370133)

Комментарий исходника

```
Legacy version taking an old FNiagaraDataChannelSearchParameters struct. Works for legacy code but will not support newer NDC types or features.
```

<a id="sym-377183"></a>

## FNDCReaderBase::EndRead

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 396 · prototype

```
UE_API void FNDCReaderBase::EndRead()
```

[Разбор связанной реализации](symbols-0371.md#sym-370134)

Комментарий исходника

```
Finalizes the read and free/reset any data.
```

<a id="sym-377184"></a>

## FNDCReaderBase::Num

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 398 · prototype

```
UE_API int32 FNDCReaderBase::Num() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370135)

<a id="sym-377185"></a>

## FNDCScopedReader::FNDCScopedReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 409 · function

```
FNDCScopedReader::FNDCScopedReader(TNDCReaderType & InReader)
```

AST · строки 409–409

```
409 Инициализирует — : Reader(InReader)
409 Пустое тело функции.
```

<a id="sym-377186"></a>

## FNDCScopedReader::~FNDCScopedReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 410 · function

```
FNDCScopedReader::~FNDCScopedReader()
```

Передаёт управление Reader.EndRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–410

```
410 Вызывает Reader.EndRead()
```

<a id="sym-377187"></a>

## FNDCScopedReader::operator ->

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 411 · function

```
TNDCReaderType * FNDCScopedReader::operator ->()
```

Применяет унарный оператор & к Reader и возвращает результат.

AST · строки 411–411

```
411 Возвращает &Reader
```

<a id="sym-377188"></a>

## FNDCVarWriter::FNDCVarWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 420 · function

```
FNDCVarWriter::FNDCVarWriter(FNDCWriterBase & Owner,FName VarName,bool bInIsRequired)
```

AST · строки 420–422

```
421 Инициализирует — : FNDCVarAccessorBase(Owner, FNiagaraVariableBase(FNiagaraTypeHelper::GetTypeDef<T>(), VarName), bInIsRequired)
422 Пустое тело функции.
```

<a id="sym-377189"></a>

## FNDCVarWriter::Write

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 424 · function

```
bool FNDCVarWriter::Write(const FNiagaraDataChannelGameDataPtr & Data,int32 Index,const typename TNiagaraTypeHelper<T>::TLWCType & InValue,int32 StartIndex,int32 Count)
```

AST · строки 424–431

```
426 Если (Index >= 0 && Index < Count)
428   Возвращает WriteInternal<typename TNiagaraTypeHelper<T>::TLWCType>(Data, StartIndex + Index, InValue)
430 Возвращает false
```

<a id="sym-377190"></a>

## FNDCVarReader::FNDCVarReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 439 · function

```
FNDCVarReader::FNDCVarReader(FNDCReaderBase & Owner,FName VarName,bool bInIsRequired)
```

AST · строки 439–441

```
440 Инициализирует — : FNDCVarAccessorBase(Owner, FNiagaraVariableBase(FNiagaraTypeHelper::GetTypeDef<T>(), VarName), bInIsRequired)
441 Пустое тело функции.
```

<a id="sym-377191"></a>

## FNDCVarReader::Read

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 443 · function

```
bool FNDCVarReader::Read(const FNiagaraDataChannelGameDataPtr & Data,int32 Index,typename TNiagaraTypeHelper<T>::TLWCType & OutValue,bool bPreviousFrame)
```

AST · строки 443–446

```
445 Возвращает ReadInternal<typename TNiagaraTypeHelper<T>::TLWCType>(Data, Index, OutValue, bPreviousFrame)
```

<a id="sym-377192"></a>

## FNDCPackedData::GetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 476 · function

```
int32 FNDCPackedData::GetData()
```

AST · строки 476–476

```
476 Возвращает static_cast<int32>(PackedData)
```

<a id="sym-377193"></a>

## FNDCPackedData::Set

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 482 · function

```
void FNDCPackedData::Set(T Value)
```

AST · строки 482–505

```
484 Операция — static_assert(std::is_integral_v<T>, "Must use integral types for NDC packed data.");
485 Операция — static_assert(!std::is_signed_v<T>, "Signed values not supported currently but could be.");
486 Операция — static_assert(Shift < 32, "Shift cannot exceeded size of packed uint32.");
487 Операция — static_assert(NumBits > 0, "Cannot pack zero bits.");
488 Операция — static_assert(NumBits < 32, "Cannot pack more bits that the underlying uint32.");
489 Операция — static_assert(Shift + NumBits < 32, "Cannot pack more bits that the underlying uint32.");
491 Объявляет — uint32 V;
492 Если (std::is_same_v<T,bool>)
494   Операция — static_assert(NumBits == 1, "Bools should be packed into one bit.");
495   Записывает в V значение !!Value
497 Иначе
499   Записывает в V значение Value
502 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
503 Обновляет PackedData операцией &= с ~(Mask << Shift)
504 Обновляет PackedData операцией |= с (V & Mask) << Shift
```

<a id="sym-377194"></a>

## FNDCPackedData::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessor.h, строка 508 · function

```
T FNDCPackedData::Get()
```

AST · строки 508–528

```
510 Операция — static_assert(std::is_integral_v<T>, "Must use integral types for NDC packed data.");
511 Операция — static_assert(!std::is_signed_v<T>, "Signed values not supported currently but could be.");
512 Операция — static_assert(Shift < 32, "Shift cannot exceeded size of packed uint32.");
513 Операция — static_assert(NumBits > 0, "Cannot pack zero bits.");
514 Операция — static_assert(NumBits < 32, "Cannot pack more bits that the underlying uint32.");
515 Операция — static_assert(Shift + NumBits < 32, "Cannot pack more bits that the underlying uint32.");
517 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
518 Объявляет — uint32 V = (PackedData >> Shift) & Mask;
519 Если (std::is_same_v<T,bool>)
521   Операция — static_assert(NumBits == 1, "Bools should be packed into one bit.");
522   Возвращает V != 0
524 Иначе
526   Возвращает V
```

<a id="sym-377195"></a>

## FNDCWriterBase::BeginWrite_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessorImpl.h, строка 16 · function

```
bool FNDCWriterBase::BeginWrite_Internal(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,TContext & AccessContext,int32 InCount,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

AST · строки 16–59

```
18 Вызывает ensureMsgf(Data.IsValid() == false, TEXT("NDC Writer with non-null data on BeginWrite. Possible EndWrite was not called after previous write."))
20 Объявляет — const FNiagaraDataChannelLayoutInfoPtr NDCLayout = DataChannel->GetLayoutInfo();
22 Если (CachedLayout != NDCLayout)
24   Вызывает Init(DataChannel)
25   Записывает в CachedLayout значение NDCLayout
28 Ветка препроцессора — #if DEBUG_NDC_ACCESS
29   Перебор — for (FNDCVarAccessorBase* Var : VariableAccessors)
31     Вызывает Var->ValidateLayout()
35 Вызывает check(IsInGameThread())
36 Объявляет — UWorld* World = (WorldContextObject != nullptr) ? GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull) : nullptr;
37 Если (World && InCount > 0 && CachedLayout.IsValid())
39   Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World))
41     Если (UNiagaraDataChannelHandler* Handler = WorldMan->FindDataChannelHandler(DataChannel))
43       Если (FNiagaraDataChannelDataPtr DestData = Handler->FindData(AccessContext, ENiagaraResourceAccess::WriteOnly))
46         Записывает в Data значение DestData->GetGameDataForWriteGT(InCount, bVisibleToGame, bVisibleToCPU, bVisibleToGPU, DebugSource)
49         Записывает в StartIndex значение Data->Num()
50         Записывает в Count значение InCount
51         Вызывает Data->SetNum(StartIndex + InCount)
53         Возвращает true
58 Возвращает false
```

<a id="sym-377196"></a>

## FNDCReaderBase::BeginRead_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAccessorImpl.h, строка 62 · function

```
bool FNDCReaderBase::BeginRead_Internal(const UObject * WorldContextObject,const UNiagaraDataChannel * DataChannel,TContext & Context,bool bInPreviousFrame)
```

AST · строки 62–99

```
64 Вызывает ensureMsgf(Data.IsValid() == false, TEXT("NDC Reader with non-null data on BeginRead. Possible EndRead was not called after previous read."))
66 Объявляет — const FNiagaraDataChannelLayoutInfoPtr NDCLayout = DataChannel->GetLayoutInfo();
68 Если (CachedLayout != NDCLayout)
70   Вызывает Init(DataChannel)
71   Записывает в CachedLayout значение NDCLayout
74 Ветка препроцессора — #if DEBUG_NDC_ACCESS
75   Перебор — for (FNDCVarAccessorBase* Var : VariableAccessors)
77     Вызывает Var->ValidateLayout()
81 Вызывает check(IsInGameThread())
82 Объявляет — UWorld* World = (WorldContextObject != nullptr) ? GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull) : nullptr;
83 Если (World && CachedLayout.IsValid())
85   Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World))
87     Если (UNiagaraDataChannelHandler* Handler = WorldMan->FindDataChannelHandler(DataChannel))
89       Если (FNiagaraDataChannelDataPtr NDCData = Handler->FindData(Context, ENiagaraResourceAccess::ReadOnly))
91         Записывает в Data значение NDCData->GetGameData()->AsShared()
92         Записывает в bPreviousFrame значение bInPreviousFrame
93         Возвращает true
98 Возвращает false
```

<a id="sym-377197"></a>

## UNiagaraDataChannelAsset::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAsset.h, строка 33 · prototype

```
void UNiagaraDataChannelAsset::PreEditChange(class FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0371.md#sym-370136)

<a id="sym-377198"></a>

## UNiagaraDataChannelAsset::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAsset.h, строка 34 · prototype

```
void UNiagaraDataChannelAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0371.md#sym-370137)

<a id="sym-377199"></a>

## UNiagaraDataChannelAsset::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelAsset.h, строка 37 · function

```
UNiagaraDataChannel * UNiagaraDataChannelAsset::Get() const
```

AST · строки 37–37

```
37 Возвращает DataChannel
```

<a id="sym-377200"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelCommon.h, строка 68 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnNewNiagaraDataChannelPublish,const FNiagaraDataChannelUpdateContext &,NewDataContext)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewNiagaraDataChannelPublish,const FNiagaraDataChannelUpdateContext &,NewDataContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-377201"></a>

## FNiagaraDataChannelDataProxy::~FNiagaraDataChannelDataProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 27 · prototype

```
FNiagaraDataChannelDataProxy::~FNiagaraDataChannelDataProxy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370163)

<a id="sym-377202"></a>

## FNiagaraDataChannelDataProxy::GetDebugName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 62 · function

```
const TCHAR * FNiagaraDataChannelDataProxy::GetDebugName() const
```

AST · строки 62–62

```
62 Возвращает *DebugName
```

<a id="sym-377203"></a>

## FNiagaraDataChannelDataProxy::GetDebugName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 64 · function

```
const TCHAR * FNiagaraDataChannelDataProxy::GetDebugName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-377204"></a>

## FNiagaraDataChannelDataProxy::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 67 · prototype

```
void FNiagaraDataChannelDataProxy::BeginFrame(FNiagaraGpuComputeDispatchInterface * DispatchInterface,FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0371.md#sym-370167)

<a id="sym-377205"></a>

## FNiagaraDataChannelDataProxy::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 68 · prototype

```
void FNiagaraDataChannelDataProxy::EndFrame(FNiagaraGpuComputeDispatchInterface * DispatchInterface,FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0371.md#sym-370168)

<a id="sym-377206"></a>

## FNiagaraDataChannelDataProxy::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 69 · prototype

```
void FNiagaraDataChannelDataProxy::Reset()
```

[Разбор связанной реализации](symbols-0371.md#sym-370166)

<a id="sym-377207"></a>

## FNiagaraDataChannelDataProxy::PrepareForWriteAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 71 · prototype

```
FNiagaraDataBufferRef FNiagaraDataChannelDataProxy::PrepareForWriteAccess(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0371.md#sym-370170)

<a id="sym-377208"></a>

## FNiagaraDataChannelDataProxy::EndWriteAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 72 · prototype

```
void FNiagaraDataChannelDataProxy::EndWriteAccess(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0371.md#sym-370171)

<a id="sym-377209"></a>

## FNiagaraDataChannelDataProxy::PrepareForReadAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 74 · prototype

```
FNiagaraDataBufferRef FNiagaraDataChannelDataProxy::PrepareForReadAccess(FRDGBuilder & GraphBuilder,bool bCurrentFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370172)

<a id="sym-377210"></a>

## FNiagaraDataChannelDataProxy::EndReadAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 75 · prototype

```
void FNiagaraDataChannelDataProxy::EndReadAccess(FRDGBuilder & GraphBuilder,bool bCurrentFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370173)

<a id="sym-377211"></a>

## FNiagaraDataChannelDataProxy::AllocateBufferForCPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 78 · prototype

```
FNiagaraDataBufferRef FNiagaraDataChannelDataProxy::AllocateBufferForCPU(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,int32 AllocationSize,bool bPublishToGame,bool bPublishToCPU,FVector3f LWCTile)
```

[Разбор связанной реализации](symbols-0371.md#sym-370176)

<a id="sym-377212"></a>

## FNiagaraDataChannelDataProxy::AddBuffersFromCPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 79 · prototype

```
void FNiagaraDataChannelDataProxy::AddBuffersFromCPU(const TArray<FNiagaraDataBufferRef> & BuffersFromCPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370177)

<a id="sym-377213"></a>

## FNiagaraDataChannelDataProxy::AddGPUAllocationForNextTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 80 · prototype

```
void FNiagaraDataChannelDataProxy::AddGPUAllocationForNextTick(int32 AllocationCount)
```

[Разбор связанной реализации](symbols-0371.md#sym-370178)

<a id="sym-377214"></a>

## FNiagaraDataChannelDataProxy::GetCurrentData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 82 · function

```
FNiagaraDataBufferRef FNiagaraDataChannelDataProxy::GetCurrentData() const
```

AST · строки 82–82

```
82 Возвращает CurrFrameData
```

<a id="sym-377215"></a>

## FNiagaraDataChannelDataProxy::GetPrevFrameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 83 · function

```
FNiagaraDataBufferRef FNiagaraDataChannelDataProxy::GetPrevFrameData() const
```

AST · строки 83–83

```
83 Возвращает PrevFrameData
```

<a id="sym-377216"></a>

## FNiagaraDataChannelDataProxy::AddTransition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 85 · prototype

```
void FNiagaraDataChannelDataProxy::AddTransition(FRDGBuilder & GraphBuilder,ERHIAccess AccessBefore,ERHIAccess AccessAfter,FNiagaraDataBuffer * Buffer)
```

[Разбор связанной реализации](symbols-0371.md#sym-370174)

<a id="sym-377217"></a>

## FNiagaraDataChannelDataProxy::OnAddedToDispatcher

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 88 · prototype

```
void FNiagaraDataChannelDataProxy::OnAddedToDispatcher(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370164)

Комментарий исходника

```
Perform and bookkeeping required when we remove a proxy from a dispatcher.
```

<a id="sym-377218"></a>

## FNiagaraDataChannelDataProxy::OnRemovedFromDispatcher

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 89 · prototype

```
void FNiagaraDataChannelDataProxy::OnRemovedFromDispatcher(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370165)

<a id="sym-377219"></a>

## FNiagaraDataChannelData::FNiagaraDataChannelData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 103 · prototype

```
FNiagaraDataChannelData FNiagaraDataChannelData::FNiagaraDataChannelData()
```

Реализация для этой записи пока не установлена.

<a id="sym-377220"></a>

## FNiagaraDataChannelData::~FNiagaraDataChannelData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 104 · prototype

```
FNiagaraDataChannelData::~FNiagaraDataChannelData()
```

[Разбор связанной реализации](symbols-0371.md#sym-370139)

<a id="sym-377221"></a>

## FNiagaraDataChannelData::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 106 · prototype

```
void FNiagaraDataChannelData::Init(UNiagaraDataChannelHandler * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370141)

<a id="sym-377222"></a>

## FNiagaraDataChannelData::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 107 · prototype

```
void FNiagaraDataChannelData::Reset()
```

[Разбор связанной реализации](symbols-0371.md#sym-370142)

<a id="sym-377223"></a>

## FNiagaraDataChannelData::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 109 · prototype

```
void FNiagaraDataChannelData::BeginFrame(UNiagaraDataChannelHandler * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370144)

<a id="sym-377224"></a>

## FNiagaraDataChannelData::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 110 · prototype

```
void FNiagaraDataChannelData::EndFrame(UNiagaraDataChannelHandler * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370145)

<a id="sym-377225"></a>

## FNiagaraDataChannelData::ConsumePublishRequests

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 111 · prototype

```
int32 FNiagaraDataChannelData::ConsumePublishRequests(UNiagaraDataChannelHandler * Owner,const ETickingGroup & TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370147)

<a id="sym-377226"></a>

## FNiagaraDataChannelData::GetGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 113 · prototype

```
FNiagaraDataChannelGameData * FNiagaraDataChannelData::GetGameData()
```

[Разбор связанной реализации](symbols-0371.md#sym-370149)

<a id="sym-377227"></a>

## FNiagaraDataChannelData::GetCPUData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 114 · prototype

```
FNiagaraDataBufferRef FNiagaraDataChannelData::GetCPUData(bool bPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370148)

<a id="sym-377228"></a>

## FNiagaraDataChannelData::GetRTProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 115 · function

```
FNiagaraDataChannelDataProxyPtr FNiagaraDataChannelData::GetRTProxy()
```

AST · строки 115–115

```
115 Возвращает RTProxy
```

<a id="sym-377229"></a>

## FNiagaraDataChannelData::Publish

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 118 · prototype

```
void FNiagaraDataChannelData::Publish(const FNiagaraDataChannelPublishRequest & Request)
```

[Разбор связанной реализации](symbols-0371.md#sym-370150)

Комментарий исходника

```
Adds a request to publish some data into the channel on the next tick.
```

<a id="sym-377230"></a>

## FNiagaraDataChannelData::PublishFromGPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 120 · prototype

```
void FNiagaraDataChannelData::PublishFromGPU(const FNiagaraDataChannelPublishRequest & Request)
```

[Разбор связанной реализации](symbols-0371.md#sym-370151)

<a id="sym-377231"></a>

## FNiagaraDataChannelData::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 122 · prototype

```
const FNiagaraDataSetCompiledData & FNiagaraDataChannelData::GetCompiledData(ENiagaraSimTarget SimTarget)
```

[Разбор связанной реализации](symbols-0371.md#sym-370152)

<a id="sym-377232"></a>

## FNiagaraDataChannelData::SetLwcTile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 124 · function

```
void FNiagaraDataChannelData::SetLwcTile(FVector3f InLwcTile)
```

Выполняет присваивание LwcTile из InLwcTile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в LwcTile значение InLwcTile
```

<a id="sym-377233"></a>

## FNiagaraDataChannelData::GetLwcTile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 125 · function

```
FVector3f FNiagaraDataChannelData::GetLwcTile() const
```

AST · строки 125–125

```
125 Возвращает LwcTile
```

<a id="sym-377234"></a>

## FNiagaraDataChannelData::GetBufferForCPUWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 128 · prototype

```
FNiagaraDataBuffer * FNiagaraDataChannelData::GetBufferForCPUWrite()
```

[Разбор связанной реализации](symbols-0371.md#sym-370153)

Комментарий исходника

```
This will get a buffer from the CPU dataset intended to be written to on the CPU.
```

<a id="sym-377235"></a>

## FNiagaraDataChannelData::DestroyRenderThreadProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 130 · prototype

```
void FNiagaraDataChannelData::DestroyRenderThreadProxy(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370160)

<a id="sym-377236"></a>

## FNiagaraDataChannelData::RegisterGPUSpawningReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 132 · function

```
void FNiagaraDataChannelData::RegisterGPUSpawningReader()
```

AST · строки 132–132

```
132 Операция — ++NumGPUSpawningReaders
```

<a id="sym-377237"></a>

## FNiagaraDataChannelData::UnregisterGPUSpawningReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 133 · function

```
void FNiagaraDataChannelData::UnregisterGPUSpawningReader()
```

AST · строки 133–133

```
133 Операция — --NumGPUSpawningReaders
```

<a id="sym-377238"></a>

## FNiagaraDataChannelData::NumRegisteredGPUSpawningReaders

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 134 · function

```
int32 FNiagaraDataChannelData::NumRegisteredGPUSpawningReaders() const
```

AST · строки 134–134

```
134 Возвращает NumGPUSpawningReaders
```

<a id="sym-377239"></a>

## FNiagaraDataChannelData::IsLayoutValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 137 · prototype

```
bool FNiagaraDataChannelData::IsLayoutValid(UNiagaraDataChannelHandler * Owner) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370154)

Комментарий исходника

```
Returns if this data is still valid. This can return false in cases where the owning data channel has been modified for example.
```

<a id="sym-377240"></a>

## FNiagaraDataChannelData::HasData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 140 · prototype

```
bool FNiagaraDataChannelData::HasData() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370155)

Комментарий исходника

```
Return true if data has been written to this NDC data for the current frame.
```

<a id="sym-377241"></a>

## FNiagaraDataChannelData::GetGameDataForWriteGT

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 143 · prototype

```
FNiagaraDataChannelGameDataPtr FNiagaraDataChannelData::GetGameDataForWriteGT(int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370156)

Комментарий исходника

```
Returns a game data buffer into which we can write Count valuse on the Game Thread.
```

<a id="sym-377242"></a>

## FNiagaraDataChannelData::CreateRenderThreadProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 147 · prototype

```
void FNiagaraDataChannelData::CreateRenderThreadProxy(UNiagaraDataChannelHandler * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370161)

<a id="sym-377243"></a>

## FNiagaraDataChannelData::FlushPendingGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 149 · prototype

```
void FNiagaraDataChannelData::FlushPendingGameData(int32 Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370158)

<a id="sym-377244"></a>

## FNiagaraDataChannelData::FlushAllPendingGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelData.h, строка 150 · prototype

```
void FNiagaraDataChannelData::FlushAllPendingGameData()
```

[Разбор связанной реализации](symbols-0371.md#sym-370159)

<a id="sym-377245"></a>

## FNiagaraDataChannelDebugUtilities::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 14 · prototype

```
void FNiagaraDataChannelDebugUtilities::BeginFrame(FNiagaraWorldManager * WorldMan,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370179)

<a id="sym-377246"></a>

## FNiagaraDataChannelDebugUtilities::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 15 · prototype

```
void FNiagaraDataChannelDebugUtilities::EndFrame(FNiagaraWorldManager * WorldMan,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370180)

<a id="sym-377247"></a>

## FNiagaraDataChannelDebugUtilities::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 16 · prototype

```
void FNiagaraDataChannelDebugUtilities::Tick(FNiagaraWorldManager * WorldMan,float DeltaSeconds,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370181)

<a id="sym-377248"></a>

## FNiagaraDataChannelDebugUtilities::FindDataChannelHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 18 · prototype

```
UNiagaraDataChannelHandler * FNiagaraDataChannelDebugUtilities::FindDataChannelHandler(FNiagaraWorldManager * WorldMan,UNiagaraDataChannel * DataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370182)

<a id="sym-377249"></a>

## FNiagaraDataChannelDebugUtilities::LogWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 20 · prototype

```
void FNiagaraDataChannelDebugUtilities::LogWrite(const FNiagaraDataChannelPublishRequest & WriteRequest,const UNiagaraDataChannel * DataChannel,const ETickingGroup & TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370183)

<a id="sym-377250"></a>

## FNiagaraDataChannelDebugUtilities::DumpAllWritesToLog

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 21 · prototype

```
void FNiagaraDataChannelDebugUtilities::DumpAllWritesToLog()
```

[Разбор связанной реализации](symbols-0371.md#sym-370184)

<a id="sym-377251"></a>

## FNiagaraDataChannelDebugUtilities::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 23 · prototype

```
FNiagaraDataChannelDebugUtilities & FNiagaraDataChannelDebugUtilities::Get()
```

[Разбор связанной реализации](symbols-0371.md#sym-370185)

<a id="sym-377252"></a>

## FNiagaraDataChannelDebugUtilities::TearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 24 · prototype

```
void FNiagaraDataChannelDebugUtilities::TearDown()
```

[Разбор связанной реализации](symbols-0371.md#sym-370186)

<a id="sym-377253"></a>

## FNiagaraDataChannelDebugUtilities::ToJson

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 43 · prototype

```
FString FNiagaraDataChannelDebugUtilities::ToJson(FNiagaraDataChannelGameData * Data)
```

[Разбор связанной реализации](symbols-0371.md#sym-370187)

<a id="sym-377254"></a>

## FNiagaraDataChannelDebugUtilities::TickGroupToString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelDebugUtilities.h, строка 44 · prototype

```
FString FNiagaraDataChannelDebugUtilities::TickGroupToString(const ETickingGroup & TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370188)

<a id="sym-377255"></a>

## UNiagaraDataChannelLibrary::GetNiagaraDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 29 · prototype

```
UE_API UNiagaraDataChannelHandler * UNiagaraDataChannelLibrary::GetNiagaraDataChannel(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370190)

<a id="sym-377256"></a>

## UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 50 · prototype

```
UE_API UNiagaraDataChannelWriter * UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNiagaraDataChannelSearchParameters SearchParams,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370191)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Initializes and returns the Niagara Data Channel writer to write N elements to the given data channel.
This function is now legacy and and will soon be deprecated. Please use the new non-legacy function.

@param WorldContextObject	World to execute in
@param Channel				The channel to write to
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read or write like the islands data channel type.
@param Count					The number of elements to write 
@param bVisibleToGame	If true, the data written to this data channel is visible to Blueprint and C++ logic reading from it
@param bVisibleToCPU	If true, the data written to this data channel is visible to Niagara CPU emitters
@param bVisibleToGPU	If true, the data written to this data channel is visible to Niagara GPU emitters
@param DebugSource	Instigator for this write, used in the debug hud to track writes to the data channel from different sources
```

<a id="sym-377257"></a>

## UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 65 · prototype

```
UE_API UNiagaraDataChannelReader * UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannel(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNiagaraDataChannelSearchParameters SearchParams,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370192)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Initializes and returns the Niagara Data Channel reader for the given data channel.
This function is now legacy and and will soon be deprecated. Please use the new non-legacy function.

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read or write like the islands data channel type.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
```

<a id="sym-377258"></a>

## UNiagaraDataChannelLibrary::GetDataChannelElementCount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 80 · prototype

```
UE_API int32 UNiagaraDataChannelLibrary::GetDataChannelElementCount(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNiagaraDataChannelSearchParameters SearchParams,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370193)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Returns the number of readable elements in the given data channel
This function is now legacy and and will soon be deprecated. Please use the new non-legacy function.

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read or write like the islands data channel type.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
```

<a id="sym-377259"></a>

## UNiagaraDataChannelLibrary::SubscribeToNiagaraDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 93 · prototype

```
UE_API void UNiagaraDataChannelLibrary::SubscribeToNiagaraDataChannel(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNiagaraDataChannelSearchParameters SearchParams,const FOnNewNiagaraDataChannelPublish & UpdateDelegate,int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370209)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Subscribes to a single data channel and calls a delegate every times new data is written to the data channel.

@param WorldContextObject	World to execute in
@param Channel				The channel to subscribe to for updates
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read - only used by some types of data channels, like the island types.
@param UpdateDelegate		The delegate to be called when new data is available in the data channel. Can be called multiple times per tick.
@param UnsubscribeToken		This token can be used to unsubscribe from the data channel.
```

<a id="sym-377260"></a>

## UNiagaraDataChannelLibrary::UnsubscribeFromNiagaraDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 103 · prototype

```
UE_API void UNiagaraDataChannelLibrary::UnsubscribeFromNiagaraDataChannel(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,const int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370211)

Комментарий исходника

```
Removes a prior registration from a data channel

@param WorldContextObject	World to execute in
@param Channel				The channel to unsubscribe from
@param UnsubscribeToken		The token returned from the subscription call
```

<a id="sym-377261"></a>

## UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannelSingle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 119 · prototype

```
UE_API void UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannelSingle(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,int32 Index,FNiagaraDataChannelSearchParameters SearchParams,bool bReadPreviousFrame,ENiagartaDataChannelReadResult & ReadResult)
```

[Разбор связанной реализации](symbols-0371.md#sym-370194)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Reads a single entry from the given data channel, if possible.

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param Index					The data index to read from
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read or write like the islands data channel type.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
@param ReadResult			Used by Blueprint for the return value
```

<a id="sym-377262"></a>

## UNiagaraDataChannelLibrary::WriteToNiagaraDataChannelSingle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 133 · prototype

```
UE_API void UNiagaraDataChannelLibrary::WriteToNiagaraDataChannelSingle(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNiagaraDataChannelSearchParameters SearchParams,bool bVisibleToBlueprint,bool bVisibleToNiagaraCPU,bool bVisibleToNiagaraGPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370195)

Комментарий исходника

```
LEGACY FUNCTION: Please use non-legacy version.
Writes a single element to a Niagara Data Channel. The element won't be immediately visible to readers, as it needs to be processed first. The earliest point it can be read is in the next tick group.

@param WorldContextObject	World to execute in
@param Channel				The channel to write to
@param SearchParams			Parameters used when retrieving a specific set of Data Channel Data to read or write like the islands data channel type.
@param bVisibleToBlueprint	If true, the data written to this data channel is visible to Blueprint and C++ logic reading from it
@param bVisibleToNiagaraCPU	If true, the data written to this data channel is visible to Niagara CPU emitters
@param bVisibleToNiagaraGPU	If true, the data written to this data channel is visible to Niagara GPU emitters
```

<a id="sym-377263"></a>

## UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannel_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 148 · prototype

```
UE_API UNiagaraDataChannelReader * UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannel_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNDCAccessContextInst & AccessContext,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370197)

Комментарий исходника

```
Initializes and returns the Niagara Data Channel reader for the given data channel.

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
```

<a id="sym-377264"></a>

## UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 163 · prototype

```
UE_API UNiagaraDataChannelWriter * UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNDCAccessContextInst & AccessContext,int32 Count,bool bVisibleToBlueprint,bool bVisibleToNiagaraCPU,bool bVisibleToNiagaraGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370196)

Комментарий исходника

```
Initializes and returns the Niagara Data Channel writer to write N elements to the given data channel.

@param WorldContextObject	World to execute in
@param Channel				The channel to write to
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param Count					The number of elements to write 
@param bVisibleToGame	If true, the data written to this data channel is visible to Blueprint and C++ logic reading from it
@param bVisibleToCPU	If true, the data written to this data channel is visible to Niagara CPU emitters
@param bVisibleToGPU	If true, the data written to this data channel is visible to Niagara GPU emitters
@param DebugSource	Instigator for this write, used in the debug hud to track writes to the data channel from different sources
```

<a id="sym-377265"></a>

## UNiagaraDataChannelLibrary::GetDataChannelElementCount_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 176 · prototype

```
UE_API int32 UNiagaraDataChannelLibrary::GetDataChannelElementCount_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNDCAccessContextInst & AccessContext,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370198)

Комментарий исходника

```
Returns the number of readable elements in the given data channel

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
```

<a id="sym-377266"></a>

## UNiagaraDataChannelLibrary::SubscribeToNiagaraDataChannel_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 188 · prototype

```
UE_API void UNiagaraDataChannelLibrary::SubscribeToNiagaraDataChannel_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNDCAccessContextInst & AccessContext,const FOnNewNiagaraDataChannelPublish & UpdateDelegate,int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370210)

Комментарий исходника

```
Subscribes to a single data channel and calls a delegate every times new data is written to the data channel.

@param WorldContextObject	World to execute in
@param Channel				The channel to subscribe to for updates
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param UpdateDelegate		The delegate to be called when new data is available in the data channel. Can be called multiple times per tick.
@param UnsubscribeToken		This token can be used to unsubscribe from the data channel.
```

<a id="sym-377267"></a>

## UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 203 · prototype

```
UE_API void UNiagaraDataChannelLibrary::ReadFromNiagaraDataChannelSingle_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,int32 Index,FNDCAccessContextInst & AccessContext,bool bReadPreviousFrame,ENiagartaDataChannelReadResult & ReadResult)
```

[Разбор связанной реализации](symbols-0371.md#sym-370199)

Комментарий исходника

```
Reads a single entry from the given data channel, if possible.

@param WorldContextObject	World to execute in
@param Channel				The channel to read from
@param Index					The data index to read from
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param bReadPreviousFrame	True if this reader will read the previous frame's data. If false, we read the current frame.
							Reading the current frame allows for zero latency reads, but any data elements that are generated after this reader is used are missed.
							Reading the previous frame's data introduces a frame of latency but ensures we never miss any data as we have access to the whole frame.
@param ReadResult			Used by Blueprint for the return value
```

<a id="sym-377268"></a>

## UNiagaraDataChannelLibrary::WriteToNiagaraDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 216 · prototype

```
UE_API void UNiagaraDataChannelLibrary::WriteToNiagaraDataChannelSingle_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannelAsset * Channel,FNDCAccessContextInst & AccessContext,bool bVisibleToBlueprint,bool bVisibleToNiagaraCPU,bool bVisibleToNiagaraGPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370200)

Комментарий исходника

```
Writes a single element to a Niagara Data Channel. The element won't be immediately visible to readers, as it needs to be processed first. The earliest point it can be read is in the next tick group.

@param WorldContextObject	World to execute in
@param Channel				The channel to write to
@param AccessContext			Context allowing passing of NDC type specific information between the caller and internal Data Channel that can control internal routing and help feedback information to the caller.
@param bVisibleToBlueprint	If true, the data written to this data channel is visible to Blueprint and C++ logic reading from it
@param bVisibleToNiagaraCPU	If true, the data written to this data channel is visible to Niagara CPU emitters
@param bVisibleToNiagaraGPU	If true, the data written to this data channel is visible to Niagara GPU emitters
```

<a id="sym-377269"></a>

## UNiagaraDataChannelLibrary::FindDataChannelHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 218 · prototype

```
UE_API UNiagaraDataChannelHandler * UNiagaraDataChannelLibrary::FindDataChannelHandler(const UObject * WorldContextObject,const UNiagaraDataChannel * Channel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370212)

<a id="sym-377270"></a>

## UNiagaraDataChannelLibrary::CreateDataChannelWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 219 · prototype

```
UE_API UNiagaraDataChannelWriter * UNiagaraDataChannelLibrary::CreateDataChannelWriter(const UObject * WorldContextObject,const UNiagaraDataChannel * Channel,FNiagaraDataChannelSearchParameters SearchParams,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370213)

<a id="sym-377271"></a>

## UNiagaraDataChannelLibrary::CreateDataChannelReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 220 · prototype

```
UE_API UNiagaraDataChannelReader * UNiagaraDataChannelLibrary::CreateDataChannelReader(const UObject * WorldContextObject,const UNiagaraDataChannel * Channel,FNiagaraDataChannelSearchParameters SearchParams,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370214)

<a id="sym-377272"></a>

## UNiagaraDataChannelLibrary::CreateDataChannelWriter_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 222 · prototype

```
UE_API UNiagaraDataChannelWriter * UNiagaraDataChannelLibrary::CreateDataChannelWriter_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannel * Channel,FNDCAccessContextInst & AccessContext,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU,const FString & DebugSource)
```

[Разбор связанной реализации](symbols-0371.md#sym-370215)

<a id="sym-377273"></a>

## UNiagaraDataChannelLibrary::CreateDataChannelReader_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 223 · prototype

```
UE_API UNiagaraDataChannelReader * UNiagaraDataChannelLibrary::CreateDataChannelReader_WithContext(const UObject * WorldContextObject,const UNiagaraDataChannel * Channel,FNDCAccessContextInst & AccessContext,bool bReadPreviousFrame)
```

[Разбор связанной реализации](symbols-0371.md#sym-370216)

<a id="sym-377274"></a>

## UNiagaraDataChannelLibrary::GetUsableAccessContextFromNDC

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 228 · prototype

```
UE_API FNDCAccessContextInst & UNiagaraDataChannelLibrary::GetUsableAccessContextFromNDC(const UNiagaraDataChannelAsset * DataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370217)

Комментарий исходника

```
Returns the access context for use when accessing a Niagara Data channel.
```

<a id="sym-377275"></a>

## UNiagaraDataChannelLibrary::GetUsableAccessContextFromNDCRef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 232 · prototype

```
UE_API FNDCAccessContextInst & UNiagaraDataChannelLibrary::GetUsableAccessContextFromNDCRef(const FNiagaraDataChannelReference & NDCRef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370218)

Комментарий исходника

```
Returns the access context for use when accessing a Niagara Data channel.
```

<a id="sym-377276"></a>

## UNiagaraDataChannelLibrary::PrepareAccessContextFromNDCRef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 240 · prototype

```
UE_API FNDCAccessContextInst & UNiagaraDataChannelLibrary::PrepareAccessContextFromNDCRef(FNiagaraDataChannelReference & NDCRef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370219)

Комментарий исходника

```
Prepares an Access Context ready for accessing a Niagara Data Channel. 
If the passed Data Channel Reference has a valid custom AccessContext then it's values will be applied. Otherwise the defaults will be used.
Allows optional setting for the members of the Access Context. Transient properties are shown by default but properties to modify can be selected in the details panel.
```

<a id="sym-377277"></a>

## UNiagaraDataChannelLibrary::MakeNDCAccessContextInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 244 · prototype

```
UE_API FNDCAccessContextInst UNiagaraDataChannelLibrary::MakeNDCAccessContextInstance(UScriptStruct * ContextStruct)
```

[Разбор связанной реализации](symbols-0371.md#sym-370201)

Комментарий исходника

```
Creates a new NDCAccessContext with a specified internal struct type. Struct must be a child of FNDCAccessContextBase.
```

<a id="sym-377278"></a>

## UNiagaraDataChannelLibrary::GetMembersInNDCAccessContextInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 250 · prototype

```
UE_API void UNiagaraDataChannelLibrary::GetMembersInNDCAccessContextInstance(const FNDCAccessContextInst & AccessContext,UScriptStruct * ContextStruct)
```

[Разбор связанной реализации](symbols-0371.md#sym-370203)

Комментарий исходника

```
Gets the members from the internal Struct of an FNDCAccessContextIns. Expanded on compile into individual per property calls to GetSinglePropertyInNDCAccessContextInstance.
```

<a id="sym-377279"></a>

## UNiagaraDataChannelLibrary::SetMembersInNDCAccessContextInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 256 · prototype

```
UE_API void UNiagaraDataChannelLibrary::SetMembersInNDCAccessContextInstance(FNDCAccessContextInst & AccessContext,UScriptStruct * ContextStruct)
```

[Разбор связанной реализации](symbols-0371.md#sym-370202)

Комментарий исходника

```
Sets the members in the internal Struct of an FNDCAccessContextIns. Expanded on compile into individual per property calls to SetSinglePropertyInNDCAccessContextInstance.
```

<a id="sym-377280"></a>

## UNiagaraDataChannelLibrary::GetSinglePropertyInNDCAccessContextInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 262 · prototype

```
UE_API void UNiagaraDataChannelLibrary::GetSinglePropertyInNDCAccessContextInstance(const FNDCAccessContextInst & AccessContext,UScriptStruct * ContextStruct,FName PropertyName,int32 & Value)
```

[Разбор связанной реализации](symbols-0371.md#sym-370204)

Комментарий исходника

```
Gets a specific property within the internal data of an FNDCAccessContextInst.
```

<a id="sym-377281"></a>

## UNiagaraDataChannelLibrary::SetSinglePropertyInNDCAccessContextInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 268 · prototype

```
UE_API void UNiagaraDataChannelLibrary::SetSinglePropertyInNDCAccessContextInstance(FNDCAccessContextInst & AccessContext,UScriptStruct * ContextStruct,FName PropertyName,const int32 & Value)
```

[Разбор связанной реализации](symbols-0371.md#sym-370205)

Комментарий исходника

```
Sets a specific property within the internal data of an FNDCAccessContextInst.
```

<a id="sym-377282"></a>

## UNiagaraDataChannelLibrary::DECLARE_FUNCTION

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 271 · prototype

```
UNiagaraDataChannelLibrary::DECLARE_FUNCTION(execMakeNDCAccessContextInstance)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-377283"></a>

## UNiagaraDataChannelLibrary::DECLARE_FUNCTION

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 272 · prototype

```
UNiagaraDataChannelLibrary::DECLARE_FUNCTION(execGetSinglePropertyInNDCAccessContextInstance)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-377284"></a>

## UNiagaraDataChannelLibrary::DECLARE_FUNCTION

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelFunctionLibrary.h, строка 273 · prototype

```
UNiagaraDataChannelLibrary::DECLARE_FUNCTION(execSetSinglePropertyInNDCAccessContextInstance)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-377285"></a>

## FNiagaraDataChannelGameData::FNiagaraDataChannelGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 26 · prototype

```
FNiagaraDataChannelGameData::FNiagaraDataChannelGameData(const FNiagaraDataChannelLayoutInfoPtr & InLayoutInfo)
```

[Разбор связанной реализации](symbols-0371.md#sym-370220)

<a id="sym-377286"></a>

## FNiagaraDataChannelGameData::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 27 · prototype

```
void FNiagaraDataChannelGameData::Init(const FNiagaraDataChannelLayoutInfoPtr & InLayoutInfo)
```

[Разбор связанной реализации](symbols-0371.md#sym-370221)

<a id="sym-377287"></a>

## FNiagaraDataChannelGameData::Empty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 28 · prototype

```
void FNiagaraDataChannelGameData::Empty()
```

[Разбор связанной реализации](symbols-0371.md#sym-370222)

<a id="sym-377288"></a>

## FNiagaraDataChannelGameData::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 29 · prototype

```
void FNiagaraDataChannelGameData::Reset()
```

[Разбор связанной реализации](symbols-0371.md#sym-370223)

<a id="sym-377289"></a>

## FNiagaraDataChannelGameData::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 30 · prototype

```
void FNiagaraDataChannelGameData::BeginFrame()
```

[Разбор связанной реализации](symbols-0371.md#sym-370224)

<a id="sym-377290"></a>

## FNiagaraDataChannelGameData::SetNum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 31 · prototype

```
void FNiagaraDataChannelGameData::SetNum(int32 NewNum)
```

[Разбор связанной реализации](symbols-0371.md#sym-370225)

<a id="sym-377291"></a>

## FNiagaraDataChannelGameData::Reserve

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 32 · prototype

```
void FNiagaraDataChannelGameData::Reserve(int32 NewNum)
```

[Разбор связанной реализации](symbols-0371.md#sym-370226)

<a id="sym-377292"></a>

## FNiagaraDataChannelGameData::Num

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 33 · function

```
int32 FNiagaraDataChannelGameData::Num() const
```

AST · строки 33–33

```
33 Возвращает NumElements
```

<a id="sym-377293"></a>

## FNiagaraDataChannelGameData::Max

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 34 · function

```
int32 FNiagaraDataChannelGameData::Max() const
```

AST · строки 34–34

```
34 Возвращает MaxElements
```

<a id="sym-377294"></a>

## FNiagaraDataChannelGameData::PrevNum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 35 · function

```
int32 FNiagaraDataChannelGameData::PrevNum() const
```

AST · строки 35–35

```
35 Возвращает PrevNumElements
```

<a id="sym-377295"></a>

## FNiagaraDataChannelGameData::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 37 · function

```
int32 FNiagaraDataChannelGameData::Add(int32 Count=1)
```

AST · строки 37–42

```
39 Объявляет — int32 Ret = NumElements;
40 Вызывает SetNum(Ret + Count)
41 Возвращает Ret
```

<a id="sym-377296"></a>

## FNiagaraDataChannelGameData::FindVariableBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 44 · prototype

```
FNiagaraDataChannelVariableBuffer * FNiagaraDataChannelGameData::FindVariableBuffer(const FNiagaraVariableBase & Var)
```

[Разбор связанной реализации](symbols-0371.md#sym-370227)

<a id="sym-377297"></a>

## FNiagaraDataChannelGameData::WriteToDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 46 · prototype

```
void FNiagaraDataChannelGameData::WriteToDataSet(FNiagaraDataBuffer * DestBuffer,int32 DestStartIdx,FVector3f SimulationLwcTile)
```

[Разбор связанной реализации](symbols-0371.md#sym-370228)

<a id="sym-377298"></a>

## FNiagaraDataChannelGameData::AppendFromGameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 48 · prototype

```
void FNiagaraDataChannelGameData::AppendFromGameData(const FNiagaraDataChannelGameData & GameData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370230)

<a id="sym-377299"></a>

## FNiagaraDataChannelGameData::AppendFromDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 50 · prototype

```
void FNiagaraDataChannelGameData::AppendFromDataSet(const FNiagaraDataBuffer * SrcBuffer,FVector3f SimulationLwcTile)
```

[Разбор связанной реализации](symbols-0371.md#sym-370231)

<a id="sym-377300"></a>

## FNiagaraDataChannelGameData::GetLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 52 · function

```
const FNiagaraDataChannelLayoutInfoPtr & FNiagaraDataChannelGameData::GetLayoutInfo() const
```

Границы Ctags · строки 52–52

```
52 Возвращает LayoutInfo
```

<a id="sym-377301"></a>

## FNiagaraDataChannelGameData::GetVariableBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 54 · function

```
const TConstArrayView<FNiagaraDataChannelVariableBuffer> FNiagaraDataChannelGameData::GetVariableBuffers() const
```

AST · строки 54–54

```
54 Возвращает VariableData
```

<a id="sym-377302"></a>

## FNiagaraDataChannelGameData::SetFromSimCache

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 55 · prototype

```
void FNiagaraDataChannelGameData::SetFromSimCache(const FNiagaraVariableBase & SourceVar,TConstArrayView<uint8> Data,int32 Size)
```

[Разбор связанной реализации](symbols-0371.md#sym-370233)

<a id="sym-377303"></a>

## FNiagaraDataChannelGameData::Write

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 58 · function

```
bool FNiagaraDataChannelGameData::Write(int32 VarIndex,int32 Index,const T & InValue)
```

AST · строки 58–66

```
60 Если (VariableData.IsValidIndex(VarIndex))
62   Объявляет — FNiagaraDataChannelVariableBuffer& VarBuffer = VariableData[VarIndex];
63   Возвращает VarBuffer.Write<T>(Index, InValue)
65 Возвращает false
```

<a id="sym-377304"></a>

## FNiagaraDataChannelGameData::Read

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelGameData.h, строка 69 · function

```
bool FNiagaraDataChannelGameData::Read(int32 VarIndex,int32 Index,T & OutValue,bool bPreviousFrame)
```

AST · строки 69–77

```
71 Если (VariableData.IsValidIndex(VarIndex))
73   Объявляет — FNiagaraDataChannelVariableBuffer& VarBuffer = VariableData[VarIndex];
74   Возвращает VarBuffer.Read<T>(Index, OutValue, bPreviousFrame)
76 Возвращает false
```

<a id="sym-377305"></a>

## UNiagaraDataChannelHandler::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 30 · prototype

```
void UNiagaraDataChannelHandler::BeginDestroy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370234)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377306"></a>

## UNiagaraDataChannelHandler::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 31 · prototype

```
bool UNiagaraDataChannelHandler::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0371.md#sym-370235)

<a id="sym-377307"></a>

## UNiagaraDataChannelHandler::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 34 · prototype

```
void UNiagaraDataChannelHandler::Init(const UNiagaraDataChannel * InChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370236)

<a id="sym-377308"></a>

## UNiagaraDataChannelHandler::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 36 · prototype

```
void UNiagaraDataChannelHandler::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370237)

<a id="sym-377309"></a>

## UNiagaraDataChannelHandler::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 38 · prototype

```
void UNiagaraDataChannelHandler::BeginFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370238)

<a id="sym-377310"></a>

## UNiagaraDataChannelHandler::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 40 · prototype

```
void UNiagaraDataChannelHandler::EndFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370239)

<a id="sym-377311"></a>

## UNiagaraDataChannelHandler::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 42 · prototype

```
void UNiagaraDataChannelHandler::Tick(float DeltaTime,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370240)

<a id="sym-377312"></a>

## UNiagaraDataChannelHandler::FindData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 47 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler::FindData(FNiagaraDataChannelSearchParameters SearchParams,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370252)

Комментарий исходника

```
Legacy FindData that supports old FNiagaraDataChannelSearchParameters path.
```

<a id="sym-377313"></a>

## UNiagaraDataChannelHandler::FindData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 53 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler::FindData(FNDCAccessContextInst & AccessContext,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370253)

Комментарий исходника

```
Finds the correct internal data for this data channel and the given access context. For example in some cases this may require a search of several elements of data that correspond to different spacial regions.
This shared ptr provides access to Game level data, CPU simulation data and a render thread proxy that can be given to the RT and provides access to GPUSimulaiton data.
```

<a id="sym-377314"></a>

## UNiagaraDataChannelHandler::GetDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 55 · function

```
const UNiagaraDataChannel * UNiagaraDataChannelHandler::GetDataChannel() const
```

AST · строки 55–60

```
57 Объявляет — const UNiagaraDataChannel* Ret = DataChannel.Get();
58 Вызывает check(Ret)
59 Возвращает Ret
```

<a id="sym-377315"></a>

## UNiagaraDataChannelHandler::OnDataChannelLayoutChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 62 · prototype

```
void UNiagaraDataChannelHandler::OnDataChannelLayoutChanged()
```

[Разбор связанной реализации](symbols-0371.md#sym-370241)

<a id="sym-377316"></a>

## UNiagaraDataChannelHandler::GetDataChannelWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 65 · prototype

```
UNiagaraDataChannelWriter * UNiagaraDataChannelHandler::GetDataChannelWriter()
```

[Разбор связанной реализации](symbols-0371.md#sym-370242)

<a id="sym-377317"></a>

## UNiagaraDataChannelHandler::GetDataChannelReader

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 68 · prototype

```
UNiagaraDataChannelReader * UNiagaraDataChannelHandler::GetDataChannelReader()
```

[Разбор связанной реализации](symbols-0371.md#sym-370243)

<a id="sym-377318"></a>

## UNiagaraDataChannelHandler::SubscribeToDataChannelUpdates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 73 · prototype

```
void UNiagaraDataChannelHandler::SubscribeToDataChannelUpdates(FOnNewNiagaraDataChannelPublish UpdateDelegate,FNiagaraDataChannelSearchParameters SearchParams,int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370245)

Комментарий исходника

```
The provided delegate will be called whenever new entries are added to the relevant data channel. This means the delegate can be called multiple times per tick.
This is only relevant for data published to the game thread, so no gpu data or data that's only visible to niagara systems.
```

<a id="sym-377319"></a>

## UNiagaraDataChannelHandler::SubscribeToDataChannelUpdates_WithContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 78 · prototype

```
void UNiagaraDataChannelHandler::SubscribeToDataChannelUpdates_WithContext(FOnNewNiagaraDataChannelPublish UpdateDelegate,FNDCAccessContextInst & AccessContext,int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370244)

Комментарий исходника

```
The provided delegate will be called whenever new entries are added to the relevant data channel. This means the delegate can be called multiple times per tick.
This is only relevant for data published to the game thread, so no gpu data or data that's only visible to niagara systems.
```

<a id="sym-377320"></a>

## UNiagaraDataChannelHandler::UnsubscribeFromDataChannelUpdates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 81 · prototype

```
void UNiagaraDataChannelHandler::UnsubscribeFromDataChannelUpdates(const int32 & UnsubscribeToken)
```

[Разбор связанной реализации](symbols-0371.md#sym-370246)

<a id="sym-377321"></a>

## UNiagaraDataChannelHandler::GetChannelTyped

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 84 · function

```
T * UNiagaraDataChannelHandler::GetChannelTyped() const
```

AST · строки 84–84

```
84 Возвращает Cast<T>(DataChannel)
```

<a id="sym-377322"></a>

## UNiagaraDataChannelHandler::CreateData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 86 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler::CreateData()
```

[Разбор связанной реализации](symbols-0371.md#sym-370247)

<a id="sym-377323"></a>

## UNiagaraDataChannelHandler::GetCurrentTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 89 · function

```
ETickingGroup UNiagaraDataChannelHandler::GetCurrentTickGroup()
```

AST · строки 89–89

```
89 Возвращает CurrentTG
```

<a id="sym-377324"></a>

## UNiagaraDataChannelHandler::NotifySubscribers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 91 · prototype

```
void UNiagaraDataChannelHandler::NotifySubscribers(FNiagaraDataChannelData * Source,int32 StartIndex,int32 NumNewElements)
```

[Разбор связанной реализации](symbols-0371.md#sym-370248)

<a id="sym-377325"></a>

## UNiagaraDataChannelHandler::OnComputeDispatchInterfaceDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 92 · prototype

```
void UNiagaraDataChannelHandler::OnComputeDispatchInterfaceDestroyed(FNiagaraGpuComputeDispatchInterface * InComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370249)

<a id="sym-377326"></a>

## UNiagaraDataChannelHandler::ForEachNDCData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 95 · prototype

```
void UNiagaraDataChannelHandler::ForEachNDCData(TAction Func)
```

[Разбор связанной реализации](symbols-0378.md#sym-377331)

<a id="sym-377327"></a>

## UNiagaraDataChannelHandler::GetTransientAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 98 · prototype

```
FNDCAccessContextInst & UNiagaraDataChannelHandler::GetTransientAccessContext() const
```

[Разбор связанной реализации](symbols-0378.md#sym-377330)

Комментарий исходника

```
Returns a pre allocated access context that you can use for accessing this data channel. Only safe to use from the game thread and it is not safe to hold onto this context after your access.
```

<a id="sym-377328"></a>

## UNiagaraDataChannelHandler::SetOwningWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 100 · function

```
void UNiagaraDataChannelHandler::SetOwningWorld(FNiagaraWorldManager * InOwner)
```

Выполняет присваивание OwningWorld из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в OwningWorld значение InOwner
```

<a id="sym-377329"></a>

## UNiagaraDataChannelHandler::VerifyAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 105 · prototype

```
void UNiagaraDataChannelHandler::VerifyAccessContext(FNDCAccessContextInst & AccessContext)
```

[Разбор связанной реализации](symbols-0371.md#sym-370251)

<a id="sym-377330"></a>

## UNiagaraDataChannelHandler::GetTransientAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 146 · function

```
FNDCAccessContextInst & UNiagaraDataChannelHandler::GetTransientAccessContext() const
```

Границы Ctags · строки 146–151

```
148 Вызывает check(IsInGameThread())
149 Вызывает TransientAccessContext.Init(AccessContextType)
150 Возвращает TransientAccessContext
```

<a id="sym-377331"></a>

## UNiagaraDataChannelHandler::ForEachNDCData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelHandler.h, строка 154 · function

```
void UNiagaraDataChannelHandler::ForEachNDCData(TAction Func)
```

AST · строки 154–164

```
156 Вызывает check(IsInGameThread())
157 Перебор — for(auto& WeakData : WeakDataArray)
159   Если (FNiagaraDataChannelDataPtr DataPtr = WeakData.Pin())
161     Вызывает Func(DataPtr)
```

<a id="sym-377332"></a>

## FNiagaraDataChannelGameDataLayout::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 24 · prototype

```
void FNiagaraDataChannelGameDataLayout::Init(TConstArrayView<FNiagaraDataChannelVariable> Variables)
```

[Разбор связанной реализации](symbols-0371.md#sym-370254)

<a id="sym-377333"></a>

## FNiagaraDataChannelLayoutInfo::FNiagaraDataChannelLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 30 · prototype

```
FNiagaraDataChannelLayoutInfo::FNiagaraDataChannelLayoutInfo(const UNiagaraDataChannel * DataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370255)

<a id="sym-377334"></a>

## FNiagaraDataChannelLayoutInfo::~FNiagaraDataChannelLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 31 · prototype

```
FNiagaraDataChannelLayoutInfo::~FNiagaraDataChannelLayoutInfo()
```

[Разбор связанной реализации](symbols-0371.md#sym-370256)

<a id="sym-377335"></a>

## FNiagaraDataChannelLayoutInfo::GetDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 33 · function

```
const FNiagaraDataSetCompiledData & FNiagaraDataChannelLayoutInfo::GetDataSetCompiledData() const
```

Границы Ctags · строки 33–33

```
33 Возвращает CompiledData
```

<a id="sym-377336"></a>

## FNiagaraDataChannelLayoutInfo::GetDataSetCompiledDataGPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 34 · function

```
const FNiagaraDataSetCompiledData & FNiagaraDataChannelLayoutInfo::GetDataSetCompiledDataGPU() const
```

Границы Ctags · строки 34–34

```
34 Возвращает CompiledDataGPU
```

<a id="sym-377337"></a>

## FNiagaraDataChannelLayoutInfo::GetGameDataLayout

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 35 · function

```
const FNiagaraDataChannelGameDataLayout & FNiagaraDataChannelLayoutInfo::GetGameDataLayout() const
```

Границы Ctags · строки 35–35

```
35 Возвращает GameDataLayout
```

<a id="sym-377338"></a>

## FNiagaraDataChannelLayoutInfo::KeepPreviousFrameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelLayoutInfo.h, строка 38 · function

```
bool FNiagaraDataChannelLayoutInfo::KeepPreviousFrameData() const
```

AST · строки 38–38

```
38 Возвращает bKeepPreviousFrameData
```

<a id="sym-377339"></a>

## FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelPublishRequest.h, строка 42 · prototype

```
FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377340"></a>

## FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelPublishRequest.h, строка 43 · function

```
FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest(FNiagaraDataBufferRef InData)
```

AST · строки 43–46

```
44 Инициализирует — : Data(InData)
45 Пустое тело функции.
```

<a id="sym-377341"></a>

## FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelPublishRequest.h, строка 48 · function

```
FNiagaraDataChannelPublishRequest::FNiagaraDataChannelPublishRequest(FNiagaraDataBufferRef InData,bool bInVisibleToGame,bool bInVisibleToCPUSims,bool bInVisibleToGPUSims,FVector3f InLwcTile)
```

AST · строки 48–51

```
49 Инициализирует — : Data(InData), bVisibleToGame(bInVisibleToGame), bVisibleToCPUSims(bInVisibleToCPUSims), bVisibleToGPUSims(bInVisibleToGPUSims), LwcTile(InLwcTile)
50 Пустое тело функции.
```

<a id="sym-377342"></a>

## FNiagaraDataChannelReference::GetDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 16 · function

```
UNiagaraDataChannelAsset * FNiagaraDataChannelReference::GetDataChannel() const
```

AST · строки 16–16

```
16 Возвращает DataChannel
```

<a id="sym-377343"></a>

## FNiagaraDataChannelReference::GetAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 18 · prototype

```
const FNDCAccessContextInst & FNiagaraDataChannelReference::GetAccessContext() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370288)

Комментарий исходника

```
Returns the internal access context instance. Can be invalid.
```

<a id="sym-377344"></a>

## FNiagaraDataChannelReference::GetUsableAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 20 · prototype

```
FNDCAccessContextInst & FNiagaraDataChannelReference::GetUsableAccessContext() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370289)

Комментарий исходника

```
Returns a usable access context for accessing the referenced NDC. If the internal context is valid it will include it's input data.
```

<a id="sym-377345"></a>

## FNiagaraDataChannelReference::SetDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 21 · prototype

```
void FNiagaraDataChannelReference::SetDataChannel(UNiagaraDataChannelAsset * InDataChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370291)

Комментарий исходника

```
Returns a usable access context for accessing the referenced NDC. If the internal context is valid it will include it's input data.
```

<a id="sym-377346"></a>

## FNiagaraDataChannelReference::OnValueChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 22 · prototype

```
void FNiagaraDataChannelReference::OnValueChanged()
```

[Разбор связанной реализации](symbols-0371.md#sym-370292)

<a id="sym-377347"></a>

## FNiagaraDataChannelReference::InitAccessContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelReference.h, строка 36 · prototype

```
void FNiagaraDataChannelReference::InitAccessContext(bool bTransferExisting=true) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370290)

<a id="sym-377348"></a>

## FNiagaraDataChannelVariable::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariable.h, строка 11 · prototype

```
FNiagaraDataChannelVariable::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-377349"></a>

## FNiagaraDataChannelVariable::IsAllowedType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariable.h, строка 21 · prototype

```
bool FNiagaraDataChannelVariable::IsAllowedType(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0371.md#sym-370294)

<a id="sym-377350"></a>

## FNiagaraDataChannelVariable::ToDataChannelType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariable.h, строка 24 · prototype

```
FNiagaraTypeDefinition FNiagaraDataChannelVariable::ToDataChannelType(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0371.md#sym-370295)

<a id="sym-377351"></a>

## FNiagaraDataChannelVariableBuffer::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 15 · function

```
void FNiagaraDataChannelVariableBuffer::Init(const FNiagaraVariableBase & Var)
```

AST · строки 15–26

```
18 Если (Var.GetType() == FNiagaraTypeDefinition::GetPositionDef())
20   Записывает в Size значение FNiagaraTypeHelper::GetVectorDef().GetSize()
22 Иначе
24   Записывает в Size значение Var.GetSizeInBytes()
```

<a id="sym-377352"></a>

## FNiagaraDataChannelVariableBuffer::Empty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 28 · function

```
void FNiagaraDataChannelVariableBuffer::Empty()
```

AST · строки 28–32

```
30 Вызывает PrevData.Empty()
31 Вызывает Data.Empty()
```

<a id="sym-377353"></a>

## FNiagaraDataChannelVariableBuffer::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 34 · function

```
void FNiagaraDataChannelVariableBuffer::Reset()
```

AST · строки 34–38

```
36 Вызывает PrevData.Reset()
37 Вызывает Data.Reset()
```

<a id="sym-377354"></a>

## FNiagaraDataChannelVariableBuffer::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 40 · function

```
void FNiagaraDataChannelVariableBuffer::BeginFrame(bool bKeepPrevious)
```

AST · строки 40–47

```
42 Если (bKeepPrevious)
44   Вызывает Swap(Data, PrevData)
46 Вызывает Data.Reset()
```

<a id="sym-377355"></a>

## FNiagaraDataChannelVariableBuffer::Write

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 50 · function

```
bool FNiagaraDataChannelVariableBuffer::Write(int32 Index,const T & InData)
```

AST · строки 50–61

```
52 Вызывает check(sizeof(T) == Size)
53 Если (Index >= 0 && Index < Num())
55   Объявляет — T* Dest = reinterpret_cast<T*>(Data.GetData()) + Index;
56   Записывает в *Dest значение InData
58   Возвращает true
60 Возвращает false
```

<a id="sym-377356"></a>

## FNiagaraDataChannelVariableBuffer::Read

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 64 · function

```
bool FNiagaraDataChannelVariableBuffer::Read(int32 Index,T & OutData,bool bPreviousFrameData) const
```

AST · строки 64–82

```
66 Вызывает check(sizeof(T) == Size)
71 Объявляет — int32 NumElems = bPreviousFrameData ? PrevNum() : Num();
72 Если (Index >= 0 && Index < NumElems)
74   Объявляет — const uint8* DataPtr = bPreviousFrameData ? PrevData.GetData() : Data.GetData();
75   Объявляет — const T* Src = reinterpret_cast<const T*>(DataPtr) + Index;
76   Записывает в OutData значение *Src
78   Возвращает true
80 Записывает в OutData значение T()
81 Возвращает false
```

<a id="sym-377357"></a>

## FNiagaraDataChannelVariableBuffer::SetNum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 84 · function

```
void FNiagaraDataChannelVariableBuffer::SetNum(int32 Num)
```

Передаёт управление Data.SetNumZeroed с аргументами Size * Num. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Data.SetNumZeroed(Size * Num)
```

<a id="sym-377358"></a>

## FNiagaraDataChannelVariableBuffer::Reserve

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 89 · function

```
void FNiagaraDataChannelVariableBuffer::Reserve(int32 Num)
```

Передаёт управление Data.Reserve с аргументами Size * Num. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Data.Reserve(Size * Num)
```

<a id="sym-377359"></a>

## FNiagaraDataChannelVariableBuffer::Num

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 94 · function

```
int32 FNiagaraDataChannelVariableBuffer::Num() const
```

AST · строки 94–94

```
94 Возвращает Data.Num() / Size
```

<a id="sym-377360"></a>

## FNiagaraDataChannelVariableBuffer::PrevNum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 95 · function

```
int32 FNiagaraDataChannelVariableBuffer::PrevNum() const
```

AST · строки 95–95

```
95 Возвращает PrevData.Num() / Size
```

<a id="sym-377361"></a>

## FNiagaraDataChannelVariableBuffer::GetElementSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannelVariableBuffer.h, строка 97 · function

```
int32 FNiagaraDataChannelVariableBuffer::GetElementSize() const
```

AST · строки 97–97

```
97 Возвращает Size
```

<a id="sym-377362"></a>

## FNDCGameplayBurstAttachmentSettings::UseAttachedPathForComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 79 · prototype

```
bool FNDCGameplayBurstAttachmentSettings::UseAttachedPathForComponent(const USceneComponent * Component,bool bForce) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370304)

Комментарий исходника

```
Tests the given component against the attachment settings and returns true if spawned data and FX should be attached to the component.
```

<a id="sym-377363"></a>

## UNiagaraDataChannel_GameplayBurst::CreateHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 97 · prototype

```
UNiagaraDataChannelHandler * UNiagaraDataChannel_GameplayBurst::CreateHandler(UWorld * OwningWorld) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370298)

<a id="sym-377364"></a>

## UNiagaraDataChannel_GameplayBurst::GetAccessContextType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 99 · function

```
TNDCAccessContextType UNiagaraDataChannel_GameplayBurst::GetAccessContextType() const
```

AST · строки 99–99

```
99 Возвращает TNDCAccessContextType(FNDCAccessContext_GameplayBurst::StaticStruct())
```

<a id="sym-377365"></a>

## UNiagaraDataChannel_GameplayBurst::GetAttachmentSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 100 · function

```
const FNDCGameplayBurstAttachmentSettings & UNiagaraDataChannel_GameplayBurst::GetAttachmentSettings() const
```

Границы Ctags · строки 100–100

```
100 Возвращает AttachmentSettings
```

<a id="sym-377366"></a>

## UNiagaraDataChannel_GameplayBurst::GetGridCellSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 101 · function

```
FVector UNiagaraDataChannel_GameplayBurst::GetGridCellSize() const
```

AST · строки 101–101

```
101 Возвращает CellSize
```

<a id="sym-377367"></a>

## UNiagaraDataChannel_GameplayBurst::GetSystemBoundsPadding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 102 · function

```
FVector UNiagaraDataChannel_GameplayBurst::GetSystemBoundsPadding() const
```

AST · строки 102–102

```
102 Возвращает SystemBoundsPadding
```

<a id="sym-377368"></a>

## FNDCMapEntry_GameplayBurst::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 137 · prototype

```
void FNDCMapEntry_GameplayBurst::Init(FNDCAccessContextInst & AccessContext,UNiagaraDataChannelHandler_MapBase * InOwner,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370299)

<a id="sym-377369"></a>

## FNDCMapEntry_GameplayBurst::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 138 · prototype

```
void FNDCMapEntry_GameplayBurst::Reset(const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370300)

<a id="sym-377370"></a>

## FNDCMapEntry_GameplayBurst::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 139 · prototype

```
bool FNDCMapEntry_GameplayBurst::BeginFrame(float DeltaTime,FNiagaraWorldManager * OwningWorld,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370301)

<a id="sym-377371"></a>

## UNiagaraDataChannelHandler_GameplayBurst::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 153 · prototype

```
void UNiagaraDataChannelHandler_GameplayBurst::Init(const UNiagaraDataChannel * InChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370303)

<a id="sym-377372"></a>

## UNiagaraDataChannelHandler_GameplayBurst::GetMapEntryType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 156 · function

```
TNDCMapEntryType UNiagaraDataChannelHandler_GameplayBurst::GetMapEntryType() const
```

AST · строки 156–156

```
156 Возвращает TNDCMapEntryType(FNDCMapEntry_GameplayBurst::StaticStruct())
```

<a id="sym-377373"></a>

## UNiagaraDataChannelHandler_GameplayBurst::GenerateKey

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_GameplayBurst.h, строка 159 · prototype

```
void UNiagaraDataChannelHandler_GameplayBurst::GenerateKey(FNDCAccessContextInst & AccessContext,FNDCMapKeyWriter & KeyWriter) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370305)

Комментарий исходника

```
Generates a map key for the given access context. Each unique key generated will store it's own map entry and spawned FX.
```

<a id="sym-377374"></a>

## UNiagaraDataChannel_Global::CreateHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 17 · prototype

```
UNiagaraDataChannelHandler * UNiagaraDataChannel_Global::CreateHandler(UWorld * OwningWorld) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370306)

<a id="sym-377375"></a>

## UNiagaraDataChannelHandler_Global::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 30 · prototype

```
void UNiagaraDataChannelHandler_Global::Init(const UNiagaraDataChannel * InChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370308)

<a id="sym-377376"></a>

## UNiagaraDataChannelHandler_Global::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 31 · prototype

```
void UNiagaraDataChannelHandler_Global::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370309)

<a id="sym-377377"></a>

## UNiagaraDataChannelHandler_Global::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 32 · prototype

```
void UNiagaraDataChannelHandler_Global::BeginFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370310)

<a id="sym-377378"></a>

## UNiagaraDataChannelHandler_Global::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 33 · prototype

```
void UNiagaraDataChannelHandler_Global::EndFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370311)

<a id="sym-377379"></a>

## UNiagaraDataChannelHandler_Global::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 34 · prototype

```
void UNiagaraDataChannelHandler_Global::Tick(float DeltaTime,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370312)

<a id="sym-377380"></a>

## UNiagaraDataChannelHandler_Global::FindData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Global.h, строка 35 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler_Global::FindData(FNiagaraDataChannelSearchParameters SearchParams,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370313)

<a id="sym-377381"></a>

## FNDCIsland::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 33 · prototype

```
FNDCIsland::UE_NONCOPYABLE(FNDCIsland)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-377382"></a>

## FNDCIsland::~FNDCIsland

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 37 · prototype

```
FNDCIsland::~FNDCIsland()
```

[Разбор связанной реализации](symbols-0371.md#sym-370329)

<a id="sym-377383"></a>

## FNDCIsland::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 39 · prototype

```
void FNDCIsland::Init(UNiagaraDataChannelHandler_Islands * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370330)

<a id="sym-377384"></a>

## FNDCIsland::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 40 · prototype

```
void FNDCIsland::BeginFrame()
```

[Разбор связанной реализации](symbols-0371.md#sym-370333)

<a id="sym-377385"></a>

## FNDCIsland::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 41 · prototype

```
void FNDCIsland::EndFrame()
```

[Разбор связанной реализации](symbols-0371.md#sym-370334)

<a id="sym-377386"></a>

## FNDCIsland::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 42 · prototype

```
void FNDCIsland::Tick(const ETickingGroup & TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370335)

<a id="sym-377387"></a>

## FNDCIsland::Contains

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 44 · prototype

```
bool FNDCIsland::Contains(FVector Point)
```

[Разбор связанной реализации](symbols-0371.md#sym-370336)

<a id="sym-377388"></a>

## FNDCIsland::DistanceToPoint

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 45 · prototype

```
double FNDCIsland::DistanceToPoint(FVector Point)
```

[Разбор связанной реализации](symbols-0371.md#sym-370337)

<a id="sym-377389"></a>

## FNDCIsland::Intersects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 46 · prototype

```
bool FNDCIsland::Intersects(const FBoxSphereBounds & CheckBounds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370338)

<a id="sym-377390"></a>

## FNDCIsland::IsHandlerSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 47 · prototype

```
bool FNDCIsland::IsHandlerSystem(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0371.md#sym-370339)

<a id="sym-377391"></a>

## FNDCIsland::TryGrow

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 53 · prototype

```
bool FNDCIsland::TryGrow(FVector Point,FVector PerElementExtents,FVector MaxIslandExtents)
```

[Разбор связанной реализации](symbols-0371.md#sym-370342)

Комментарий исходника

```
Attempt to grow this island such that it could contain the given point and element bounds. 
Returns true if growing succeeded and false if this island cannot contain this point.
```

<a id="sym-377392"></a>

## FNDCIsland::Grow

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 55 · prototype

```
void FNDCIsland::Grow(const FBoxSphereBounds & NewBounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-377393"></a>

## FNDCIsland::OnAcquired

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 57 · prototype

```
void FNDCIsland::OnAcquired(FVector Location)
```

[Разбор связанной реализации](symbols-0371.md#sym-370331)

<a id="sym-377394"></a>

## FNDCIsland::OnReleased

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 58 · prototype

```
void FNDCIsland::OnReleased()
```

[Разбор связанной реализации](symbols-0371.md#sym-370332)

<a id="sym-377395"></a>

## FNDCIsland::IsBeingUsed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 59 · prototype

```
bool FNDCIsland::IsBeingUsed() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370340)

<a id="sym-377396"></a>

## FNDCIsland::GetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 61 · function

```
FNiagaraDataChannelDataPtr FNDCIsland::GetData() const
```

AST · строки 61–61

```
61 Возвращает Data
```

<a id="sym-377397"></a>

## FNDCIsland::DebugDrawBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 63 · prototype

```
void FNDCIsland::DebugDrawBounds()
```

[Разбор связанной реализации](symbols-0371.md#sym-370343)

<a id="sym-377398"></a>

## FNDCIslandDebugDrawSettings::FNDCIslandDebugDrawSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 94 · function

```
FNDCIslandDebugDrawSettings::FNDCIslandDebugDrawSettings()
```

AST · строки 94–97

```
95 Инициализирует — : bEnabled(false) , bShowIslandBounds(false)
97 Пустое тело функции.
```

<a id="sym-377399"></a>

## FNDCIslandDebugDrawSettings::ShowBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 105 · function

```
bool FNDCIslandDebugDrawSettings::ShowBounds() const
```

AST · строки 105–105

```
105 Возвращает bEnabled && bShowIslandBounds
```

<a id="sym-377400"></a>

## UNiagaraDataChannel_Islands::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 119 · prototype

```
void UNiagaraDataChannel_Islands::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370314)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377401"></a>

## UNiagaraDataChannel_Islands::CreateHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 122 · prototype

```
UNiagaraDataChannelHandler * UNiagaraDataChannel_Islands::CreateHandler(UWorld * OwningWorld) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370318)

<a id="sym-377402"></a>

## UNiagaraDataChannel_Islands::AsyncLoadSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 124 · prototype

```
void UNiagaraDataChannel_Islands::AsyncLoadSystems() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370316)

<a id="sym-377403"></a>

## UNiagaraDataChannel_Islands::GetMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 126 · function

```
ENiagraDataChannel_IslandMode UNiagaraDataChannel_Islands::GetMode() const
```

AST · строки 126–126

```
126 Возвращает Mode
```

<a id="sym-377404"></a>

## UNiagaraDataChannel_Islands::GetInitialExtents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 127 · function

```
FVector UNiagaraDataChannel_Islands::GetInitialExtents() const
```

AST · строки 127–127

```
127 Возвращает InitialExtents
```

<a id="sym-377405"></a>

## UNiagaraDataChannel_Islands::GetMaxExtents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 128 · function

```
FVector UNiagaraDataChannel_Islands::GetMaxExtents() const
```

AST · строки 128–128

```
128 Возвращает MaxExtents
```

<a id="sym-377406"></a>

## UNiagaraDataChannel_Islands::GetPerElementExtents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 129 · function

```
FVector UNiagaraDataChannel_Islands::GetPerElementExtents() const
```

AST · строки 129–129

```
129 Возвращает PerElementExtents
```

<a id="sym-377407"></a>

## UNiagaraDataChannel_Islands::GetSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 131 · prototype

```
TConstArrayView<TObjectPtr<UNiagaraSystem>> UNiagaraDataChannel_Islands::GetSystems() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370315)

<a id="sym-377408"></a>

## UNiagaraDataChannel_Islands::GetIslandPoolSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 132 · function

```
int32 UNiagaraDataChannel_Islands::GetIslandPoolSize() const
```

AST · строки 132–132

```
132 Возвращает IslandPoolSize
```

<a id="sym-377409"></a>

## UNiagaraDataChannel_Islands::GetDebugDrawSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 133 · function

```
const FNDCIslandDebugDrawSettings & UNiagaraDataChannel_Islands::GetDebugDrawSettings() const
```

Границы Ctags · строки 133–133

```
133 Возвращает DebugDrawSettings
```

<a id="sym-377410"></a>

## UNiagaraDataChannel_Islands::PostLoadSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 181 · prototype

```
void UNiagaraDataChannel_Islands::PostLoadSystems() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370317)

<a id="sym-377411"></a>

## UNiagaraDataChannelHandler_Islands::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 194 · prototype

```
void UNiagaraDataChannelHandler_Islands::Init(const UNiagaraDataChannel * InChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370320)

<a id="sym-377412"></a>

## UNiagaraDataChannelHandler_Islands::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 195 · prototype

```
void UNiagaraDataChannelHandler_Islands::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370321)

<a id="sym-377413"></a>

## UNiagaraDataChannelHandler_Islands::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 196 · prototype

```
void UNiagaraDataChannelHandler_Islands::BeginFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370322)

<a id="sym-377414"></a>

## UNiagaraDataChannelHandler_Islands::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 197 · prototype

```
void UNiagaraDataChannelHandler_Islands::EndFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370323)

<a id="sym-377415"></a>

## UNiagaraDataChannelHandler_Islands::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 198 · prototype

```
void UNiagaraDataChannelHandler_Islands::Tick(float DeltaTime,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370324)

<a id="sym-377416"></a>

## UNiagaraDataChannelHandler_Islands::FindData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 199 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler_Islands::FindData(FNiagaraDataChannelSearchParameters SearchParams,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370325)

<a id="sym-377417"></a>

## UNiagaraDataChannelHandler_Islands::FindOrCreateIsland

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 216 · prototype

```
FNDCIsland * UNiagaraDataChannelHandler_Islands::FindOrCreateIsland(const FNiagaraDataChannelSearchParameters & SearchParams,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370326)

Комментарий исходника

```
Gets the correct island for the given location.
```

<a id="sym-377418"></a>

## UNiagaraDataChannelHandler_Islands::ActivateNewIsland

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Islands.h, строка 219 · prototype

```
int32 UNiagaraDataChannelHandler_Islands::ActivateNewIsland(FVector Location)
```

[Разбор связанной реализации](symbols-0371.md#sym-370327)

Комментарий исходника

```
Initializes and adds a new island to the ActiveIslands list. Either retrieving from the free pool of existing inactive islands or creating a new one.
```

<a id="sym-377419"></a>

## FNDCMapEntryBase::~FNDCMapEntryBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 27 · prototype

```
FNDCMapEntryBase::~FNDCMapEntryBase()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377420"></a>

## FNDCMapEntryBase::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 36 · prototype

```
void FNDCMapEntryBase::Init(FNDCAccessContextInst & AccessContext,UNiagaraDataChannelHandler_MapBase * InOwner,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370355)

Комментарий исходника

```
Initializes a new map entry after creation or re-activation. 

@Param Access Context: Access context used to trigger creation/re-use of this entry.
@Param Key: The Key generated for this entry. Some Entry types may encode data in their key that can be used in other ways.
```

<a id="sym-377421"></a>

## FNDCMapEntryBase::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 42 · prototype

```
void FNDCMapEntryBase::Reset(const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370356)

Комментарий исходника

```
Called as the entry becomes inactive and is moved to the free pool. Performs bookkeeping like freeing large allocations etc but can cache any constant or expensive intermediate data.
@Param Key: The Key generated for this entry. Some Entry types may encode data in their key that can be used in other ways.
```

<a id="sym-377422"></a>

## FNDCMapEntryBase::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 47 · prototype

```
void FNDCMapEntryBase::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370357)

Комментарий исходника

```
Cleans up a map entry just before it is destroyed.
```

<a id="sym-377423"></a>

## FNDCMapEntryBase::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 57 · prototype

```
bool FNDCMapEntryBase::BeginFrame(float DeltaTime,FNiagaraWorldManager * OwningWorld,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370358)

Комментарий исходника

```
Perform any bookkeeping needed at the beginning of each frame.

@Param DeltaTime: The time in seconds from this world tick from the previous.
@Param OwningWorld: The world manager that owns this entry and it's owning handler.
@Param Key: The Key generated for this entry. Some Entry types may encode data in their key that can be used in other ways.
@Return True if the entry is still in use. False if this entry is unused and we can return it to the free entries pool.
```

<a id="sym-377424"></a>

## FNDCMapEntryBase::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 66 · prototype

```
void FNDCMapEntryBase::EndFrame(float DeltaTime,FNiagaraWorldManager * OwningWorld,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370359)

Комментарий исходника

```
Perform any bookkeeping needed at the end of each frame.

@Param DeltaTime: The time in seconds from this world tick from the previous.
@Param OwningWorld: The world manager that owns this entry and it's owning handler.
@Param Key: The Key generated for this entry. Some Entry types may encode data in their key that can be used in other ways.
```

<a id="sym-377425"></a>

## FNDCMapEntryBase::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 76 · prototype

```
void FNDCMapEntryBase::Tick(float DeltaTime,ETickingGroup TickGroup,FNiagaraWorldManager * OwningWorld,const FNDCMapKey & Key)
```

[Разбор связанной реализации](symbols-0371.md#sym-370360)

Комментарий исходника

```
Perform per tick group processing. Called once per TickGroup.

@Param DeltaTime: The time in seconds from this world tick from the previous.
@Param TickGroup: The current Tick Group being processed.
@Param OwningWorld: The world manager that owns this entry and it's owning handler.
@Param Key: The Key generated for this entry. Some Entry types may encode data in their key that can be used in other ways.
```

<a id="sym-377426"></a>

## FNDCMapEntryBase::SpawnSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 78 · prototype

```
UNiagaraComponent * FNDCMapEntryBase::SpawnSystem(FNDCAccessContext_MapBase & AccessContext,UObject * System,USceneComponent * AttacheParent,FVector Location,FVector BoundExtents,bool bActivate)
```

[Разбор связанной реализации](symbols-0371.md#sym-370361)

<a id="sym-377427"></a>

## FNDCMapEntryBase::GetOwner

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 81 · function

```
T * FNDCMapEntryBase::GetOwner() const
```

AST · строки 81–81

```
81 Возвращает CastChecked<T>(Owner)
```

<a id="sym-377428"></a>

## FNDCMapEntryBase::GetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 83 · function

```
const FNiagaraDataChannelDataPtr & FNDCMapEntryBase::GetData() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Data
```

<a id="sym-377429"></a>

## FNDCMapEntryBase::GetLastUsedTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 85 · function

```
float FNDCMapEntryBase::GetLastUsedTime() const
```

AST · строки 85–85

```
85 Возвращает LastUsedTime
```

<a id="sym-377430"></a>

## FNDCMapEntryBase::GetSpawnedSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 87 · function

```
const TArray<TObjectPtr<UNiagaraComponent>> & FNDCMapEntryBase::GetSpawnedSystems()
```

Границы Ctags · строки 87–87

```
87 Возвращает SpawnedComponents
```

<a id="sym-377431"></a>

## TNDCMapEntryType::TNDCMapEntryType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 110 · function

```
TNDCMapEntryType::TNDCMapEntryType(UScriptStruct * InStruct)
```

AST · строки 110–114

```
111 Инициализирует — :EntryStruct(InStruct->IsChildOf(FNDCMapEntryBase::StaticStruct()) ? InStruct : nullptr)
113 Вызывает check(EntryStruct)
```

<a id="sym-377432"></a>

## TNDCMapEntryType::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 116 · function

```
const UScriptStruct * TNDCMapEntryType::Get() const
```

AST · строки 116–116

```
116 Возвращает EntryStruct
```

<a id="sym-377433"></a>

## FNDCMapEntry::FNDCMapEntry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 130 · prototype

```
FNDCMapEntry::FNDCMapEntry()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377434"></a>

## FNDCMapEntry::FNDCMapEntry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 131 · function

```
FNDCMapEntry::FNDCMapEntry(TNDCMapEntryType EntryType,int32 InIndex)
```

AST · строки 131–135

```
132 Инициализирует — : Index(InIndex)
134 Вызывает EntryData.InitializeAs(EntryType.Get())
```

<a id="sym-377435"></a>

## FNDCMapEntry::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 138 · function

```
T & FNDCMapEntry::Get()
```

Границы Ctags · строки 138–138

```
138 Возвращает EntryData.GetMutable<T>()
```

<a id="sym-377436"></a>

## FNDCMapEntry::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 141 · function

```
const T & FNDCMapEntry::Get() const
```

Границы Ctags · строки 141–141

```
141 Возвращает EntryData.Get<T>()
```

<a id="sym-377437"></a>

## FNDCMapEntry::GetIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 143 · function

```
int32 FNDCMapEntry::GetIndex() const
```

AST · строки 143–143

```
143 Возвращает Index
```

<a id="sym-377438"></a>

## FNDCMapEntry::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 145 · function

```
bool FNDCMapEntry::IsValid() const
```

Возвращает результат EntryData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает EntryData.IsValid()
```

<a id="sym-377439"></a>

## FNDCMapKey::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 164 · prototype

```
bool FNDCMapKey::operator ==(const FNDCMapKey &) const
```

Явное объявление · строки 164–164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-377440"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 169 · function

```
uint32 GetTypeHash(const FNDCMapKey & MapKey)
```

AST · строки 169–172

```
171 Возвращает GetArrayHash(MapKey.KeyData.GetData(), MapKey.KeyData.Num())
```

<a id="sym-377441"></a>

## FNDCMapKeyWriter::FNDCMapKeyWriter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 180 · function

```
FNDCMapKeyWriter::FNDCMapKeyWriter(FNDCMapKey & InKey)
```

AST · строки 180–182

```
181 Инициализирует — : DestKey(InKey)
182 Пустое тело функции.
```

<a id="sym-377442"></a>

## FNDCMapKeyWriter::operator <<

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 184 · function

```
void FNDCMapKeyWriter::operator <<(const FName & N)
```

AST · строки 184–187

```
186 Операция — *this << N.GetComparisonIndex().ToUnstableInt()
```

<a id="sym-377443"></a>

## FNDCMapKeyWriter::operator <<

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 189 · function

```
void FNDCMapKeyWriter::operator <<(const FNiagaraSystemCollectionData & SystemCollecton)
```

AST · строки 189–195

```
191 Перебор — for(const TObjectPtr<UNiagaraSystem>& System : SystemCollecton.GetSystems())
193   Операция — *this << System->GetFName()
```

<a id="sym-377444"></a>

## FNDCMapKeyWriter::operator <<

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 198 · function

```
void FNDCMapKeyWriter::operator <<(const T & V)
```

AST · строки 198–204

```
200 Операция — static_assert(TIsPODType<T>::Value, "FNDCMapKeyWriter can only handle POD types.");
201 Объявляет — int32 CurrNum = DestKey.KeyData.Num();
202 Вызывает DestKey.KeyData.AddUninitialized(sizeof(T))
203 Вызывает FMemory::Memcpy(DestKey.KeyData.GetData() + CurrNum, &V, sizeof(T))
```

<a id="sym-377445"></a>

## UNiagaraDataChannel_MapBase::GetDefaultSystemToSpawn

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 225 · function

```
UObject * UNiagaraDataChannel_MapBase::GetDefaultSystemToSpawn() const
```

AST · строки 225–225

```
225 Возвращает DefaultSystemToSpawn
```

<a id="sym-377446"></a>

## UNiagaraDataChannelHandler_MapBase::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 240 · prototype

```
void UNiagaraDataChannelHandler_MapBase::Init(const UNiagaraDataChannel * InChannel)
```

[Разбор связанной реализации](symbols-0371.md#sym-370345)

<a id="sym-377447"></a>

## UNiagaraDataChannelHandler_MapBase::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 241 · prototype

```
void UNiagaraDataChannelHandler_MapBase::Cleanup()
```

[Разбор связанной реализации](symbols-0371.md#sym-370346)

<a id="sym-377448"></a>

## UNiagaraDataChannelHandler_MapBase::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 242 · prototype

```
void UNiagaraDataChannelHandler_MapBase::BeginFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370347)

<a id="sym-377449"></a>

## UNiagaraDataChannelHandler_MapBase::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 243 · prototype

```
void UNiagaraDataChannelHandler_MapBase::EndFrame(float DeltaTime)
```

[Разбор связанной реализации](symbols-0371.md#sym-370349)

<a id="sym-377450"></a>

## UNiagaraDataChannelHandler_MapBase::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 244 · prototype

```
void UNiagaraDataChannelHandler_MapBase::Tick(float DeltaTime,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-0371.md#sym-370350)

<a id="sym-377451"></a>

## UNiagaraDataChannelHandler_MapBase::FindData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 246 · prototype

```
FNiagaraDataChannelDataPtr UNiagaraDataChannelHandler_MapBase::FindData(FNDCAccessContextInst & AccessContext,ENiagaraResourceAccess AccessType)
```

[Разбор связанной реализации](symbols-0371.md#sym-370351)

<a id="sym-377452"></a>

## UNiagaraDataChannelHandler_MapBase::GetWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 248 · function

```
UWorld * UNiagaraDataChannelHandler_MapBase::GetWorld() const
```

Возвращает результат OwningWorld->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает OwningWorld->GetWorld()
```

<a id="sym-377453"></a>

## UNiagaraDataChannelHandler_MapBase::GetSystemToSpawn

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 250 · prototype

```
UObject * UNiagaraDataChannelHandler_MapBase::GetSystemToSpawn(FNDCAccessContextInst & AccessContext) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370352)

<a id="sym-377454"></a>

## UNiagaraDataChannelHandler_MapBase::GetMapEntryType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 254 · prototype

```
TNDCMapEntryType UNiagaraDataChannelHandler_MapBase::GetMapEntryType() const
```

Явное объявление · строки 254–254

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-377455"></a>

## UNiagaraDataChannelHandler_MapBase::GenerateKey

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 257 · prototype

```
void UNiagaraDataChannelHandler_MapBase::GenerateKey(FNDCAccessContextInst & AccessContext,FNDCMapKeyWriter & KeyWriter) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370353)

Комментарий исходника

```
Generates a map key for the given access context.
```

<a id="sym-377456"></a>

## UNiagaraDataChannelHandler_MapBase::FindOrAddEntry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataChannel_Map.h, строка 259 · prototype

```
FNDCMapEntry & UNiagaraDataChannelHandler_MapBase::FindOrAddEntry(FNDCAccessContextInst & AccessContext)
```

[Разбор связанной реализации](symbols-0371.md#sym-370354)

<a id="sym-377457"></a>

## FNiagaraDataInterfaceEmitterBinding::Resolve

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 34 · prototype

```
FNiagaraEmitterInstance * FNiagaraDataInterfaceEmitterBinding::Resolve(const FNiagaraSystemInstance * SystemInstance,const UNiagaraDataInterface * DataInterface) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370859)

Комментарий исходника

```
Resolves the emitter binding, this can return nullptr if we failed to resolve
```

<a id="sym-377458"></a>

## FNiagaraDataInterfaceEmitterBinding::Resolve

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 37 · prototype

```
UNiagaraEmitter * FNiagaraDataInterfaceEmitterBinding::Resolve(const UNiagaraDataInterface * DataInterface) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370865)

Комментарий исходника

```
Resolves the emitter binding for a data interface.
```

<a id="sym-377459"></a>

## FNiagaraDataInterfaceEmitterBinding::ResolveHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 40 · prototype

```
const FNiagaraEmitterHandle * FNiagaraDataInterfaceEmitterBinding::ResolveHandle(const UNiagaraDataInterface * DataInterface) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370861)

Комментарий исходника

```
Resolves the binding to an FNiagaraEmitterHandle or nullptr if it's invalid.
```

<a id="sym-377460"></a>

## FNiagaraDataInterfaceEmitterBinding::ResolveHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 43 · prototype

```
const FNiagaraEmitterHandle * FNiagaraDataInterfaceEmitterBinding::ResolveHandle(const UNiagaraSystem * OwnerSystem,const FNiagaraEmitterHandle * OwnerEmitter) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370864)

Комментарий исходника

```
Resolves the binding to an FNiagaraEmitterHandle or nullptr if it's invalid.
```

<a id="sym-377461"></a>

## FNiagaraDataInterfaceEmitterBinding::ResolveUniqueName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 46 · prototype

```
FString FNiagaraDataInterfaceEmitterBinding::ResolveUniqueName(const UNiagaraDataInterface * DataInterface) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370866)

Комментарий исходника

```
Resolves the emitter name
```

<a id="sym-377462"></a>

## FNiagaraDataInterfaceEmitterBinding::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceEmitterBinding.h, строка 48 · function

```
bool FNiagaraDataInterfaceEmitterBinding::operator ==(const FNiagaraDataInterfaceEmitterBinding & Other) const
```

AST · строки 48–51

```
50 Возвращает BindingMode == Other.BindingMode && EmitterName == Other.EmitterName
```

<a id="sym-377463"></a>

## FNDIPhysicsAssetElementOffset::FNDIPhysicsAssetElementOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 20 · function

```
FNDIPhysicsAssetElementOffset::FNDIPhysicsAssetElementOffset(const uint32 InBoxOffset,const uint32 InSphereOffset,const uint32 InCapsuleOffset,const uint32 InNumElements)
```

AST · строки 20–22

```
20 Инициализирует — : BoxOffset(InBoxOffset), SphereOffset(InSphereOffset), CapsuleOffset(InCapsuleOffset), NumElements(InNumElements)
22 Пустое тело функции.
```

<a id="sym-377464"></a>

## FNDIPhysicsAssetElementOffset::FNDIPhysicsAssetElementOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 24 · function

```
FNDIPhysicsAssetElementOffset::FNDIPhysicsAssetElementOffset()
```

AST · строки 24–26

```
24 Инициализирует — : BoxOffset(0), SphereOffset(0), CapsuleOffset(0), NumElements(0)
26 Пустое тело функции.
```

<a id="sym-377465"></a>

## FNDIPhysicsAssetBuffer::InitRHI

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 53 · prototype

```
void FNDIPhysicsAssetBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0369.md#sym-368299)

Комментарий исходника

```
Init the buffer
```

<a id="sym-377466"></a>

## FNDIPhysicsAssetBuffer::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 56 · prototype

```
void FNDIPhysicsAssetBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0369.md#sym-368300)

Комментарий исходника

```
Release the buffer
```

<a id="sym-377467"></a>

## FNDIPhysicsAssetBuffer::GetFriendlyName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 59 · function

```
FString FNDIPhysicsAssetBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FNDIPhysicsAssetBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TEXT("FNDIPhysicsAssetBuffer")
```

<a id="sym-377468"></a>

## FNDIPhysicsAssetData::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 78 · prototype

```
void FNDIPhysicsAssetData::Init(class UNiagaraDataInterfacePhysicsAsset * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368303)

Комментарий исходника

```
Initialize the cpu datas
```

<a id="sym-377469"></a>

## FNDIPhysicsAssetData::Update

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 81 · prototype

```
void FNDIPhysicsAssetData::Update(class UNiagaraDataInterfacePhysicsAsset * Interface,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368304)

Комментарий исходника

```
Update the gpu datas
```

<a id="sym-377470"></a>

## FNDIPhysicsAssetData::Release

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 84 · prototype

```
void FNDIPhysicsAssetData::Release()
```

[Разбор связанной реализации](symbols-0369.md#sym-368301)

Комментарий исходника

```
Release the buffers
```

<a id="sym-377471"></a>

## UNiagaraDataInterfacePhysicsAsset::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 133 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368319)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377472"></a>

## UNiagaraDataInterfacePhysicsAsset::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 134 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0369.md#sym-368320)

<a id="sym-377473"></a>

## UNiagaraDataInterfacePhysicsAsset::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 137 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368332)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-377474"></a>

## UNiagaraDataInterfacePhysicsAsset::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 138 · function

```
bool UNiagaraDataInterfacePhysicsAsset::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 138–138

```
138 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-377475"></a>

## UNiagaraDataInterfacePhysicsAsset::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 139 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368312)

<a id="sym-377476"></a>

## UNiagaraDataInterfacePhysicsAsset::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 140 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368314)

<a id="sym-377477"></a>

## UNiagaraDataInterfacePhysicsAsset::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 141 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368316)

<a id="sym-377478"></a>

## UNiagaraDataInterfacePhysicsAsset::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 142 · function

```
int32 UNiagaraDataInterfacePhysicsAsset::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIPhysicsAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает sizeof(FNDIPhysicsAssetData)
```

<a id="sym-377479"></a>

## UNiagaraDataInterfacePhysicsAsset::Equals

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 143 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368318)

<a id="sym-377480"></a>

## UNiagaraDataInterfacePhysicsAsset::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 144 · function

```
bool UNiagaraDataInterfacePhysicsAsset::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-377481"></a>

## UNiagaraDataInterfacePhysicsAsset::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 145 · function

```
bool UNiagaraDataInterfacePhysicsAsset::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–145

```
145 Возвращает true
```

<a id="sym-377482"></a>

## UNiagaraDataInterfacePhysicsAsset::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 146 · prototype

```
ETickingGroup UNiagaraDataInterfacePhysicsAsset::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368313)

<a id="sym-377483"></a>

## UNiagaraDataInterfacePhysicsAsset::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 150 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368344)

<a id="sym-377484"></a>

## UNiagaraDataInterfacePhysicsAsset::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 151 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368345)

<a id="sym-377485"></a>

## UNiagaraDataInterfacePhysicsAsset::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 152 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368346)

<a id="sym-377486"></a>

## UNiagaraDataInterfacePhysicsAsset::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 153 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368343)

<a id="sym-377487"></a>

## UNiagaraDataInterfacePhysicsAsset::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 155 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368347)

<a id="sym-377488"></a>

## UNiagaraDataInterfacePhysicsAsset::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 156 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368348)

<a id="sym-377489"></a>

## UNiagaraDataInterfacePhysicsAsset::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 158 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368349)

<a id="sym-377490"></a>

## UNiagaraDataInterfacePhysicsAsset::ExtractSourceComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 161 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::ExtractSourceComponent(FNiagaraSystemInstance * SystemInstance,FTransform & LocalTransform)
```

[Разбор связанной реализации](symbols-0369.md#sym-368310)

Комментарий исходника

```
Extract the source component
```

<a id="sym-377491"></a>

## UNiagaraDataInterfacePhysicsAsset::GetNumBoxes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 164 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetNumBoxes(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368333)

Комментарий исходника

```
Get the number of boxes
```

<a id="sym-377492"></a>

## UNiagaraDataInterfacePhysicsAsset::GetNumSpheres

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 167 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetNumSpheres(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368334)

Комментарий исходника

```
Get the number of spheres
```

<a id="sym-377493"></a>

## UNiagaraDataInterfacePhysicsAsset::GetNumCapsules

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 170 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetNumCapsules(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368335)

Комментарий исходника

```
Get the number of capsules
```

<a id="sym-377494"></a>

## UNiagaraDataInterfacePhysicsAsset::GetElementPoint

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 173 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetElementPoint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368338)

Комментарий исходника

```
Get the element point
```

<a id="sym-377495"></a>

## UNiagaraDataInterfacePhysicsAsset::GetElementDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 176 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetElementDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368339)

Комментарий исходника

```
Get the element distance
```

<a id="sym-377496"></a>

## UNiagaraDataInterfacePhysicsAsset::GetClosestElement

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 179 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetClosestElement(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368337)

Комментарий исходника

```
Get the closest element
```

<a id="sym-377497"></a>

## UNiagaraDataInterfacePhysicsAsset::GetClosestPoint

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 182 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetClosestPoint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368336)

Комментарий исходника

```
Get the closest point
```

<a id="sym-377498"></a>

## UNiagaraDataInterfacePhysicsAsset::GetClosestDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 185 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetClosestDistance(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368340)

Комментарий исходника

```
Get the closest distance
```

<a id="sym-377499"></a>

## UNiagaraDataInterfacePhysicsAsset::GetTexturePoint

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 188 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetTexturePoint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368341)

Комментарий исходника

```
Get the closest texture point
```

<a id="sym-377500"></a>

## UNiagaraDataInterfacePhysicsAsset::GetProjectionPoint

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 191 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetProjectionPoint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368342)

Комментарий исходника

```
Get the projection point
```

<a id="sym-377501"></a>

## UNiagaraDataInterfacePhysicsAsset::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 195 · prototype

```
void UNiagaraDataInterfacePhysicsAsset::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368321)

<a id="sym-377502"></a>

## UNiagaraDataInterfacePhysicsAsset::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 198 · prototype

```
bool UNiagaraDataInterfacePhysicsAsset::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368317)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-377503"></a>

## FNDIPhysicsAssetProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 205 · function

```
int32 FNDIPhysicsAssetProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIPhysicsAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает sizeof(FNDIPhysicsAssetData)
```

<a id="sym-377504"></a>

## FNDIPhysicsAssetProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 208 · prototype

```
void FNDIPhysicsAssetProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368305)

Комментарий исходника

```
Get the data that will be passed to render
```

<a id="sym-377505"></a>

## FNDIPhysicsAssetProxy::InitializePerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 211 · prototype

```
void FNDIPhysicsAssetProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368306)

Комментарий исходника

```
Initialize the Proxy data buffer
```

<a id="sym-377506"></a>

## FNDIPhysicsAssetProxy::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 214 · prototype

```
void FNDIPhysicsAssetProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368307)

Комментарий исходника

```
Destroy the proxy data if necessary
```

<a id="sym-377507"></a>

## FNDIPhysicsAssetProxy::PreStage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 217 · prototype

```
void FNDIPhysicsAssetProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368308)

Комментарий исходника

```
Launch all pre stage functions
```

<a id="sym-377508"></a>

## INiagaraPhysicsAssetDICollectorInterface::GENERATED_IINTERFACE_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfacePhysicsAsset.h, строка 231 · prototype

```
INiagaraPhysicsAssetDICollectorInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-377509"></a>

## FNDIRigidMeshCollisionElementOffset::FNDIRigidMeshCollisionElementOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 19 · function

```
FNDIRigidMeshCollisionElementOffset::FNDIRigidMeshCollisionElementOffset(const uint32 InBoxOffset,const uint32 InSphereOffset,const uint32 InCapsuleOffset,const uint32 InNumElements)
```

AST · строки 19–21

```
19 Инициализирует — : BoxOffset(InBoxOffset), SphereOffset(InSphereOffset), CapsuleOffset(InCapsuleOffset), NumElements(InNumElements)
21 Пустое тело функции.
```

<a id="sym-377510"></a>

## FNDIRigidMeshCollisionElementOffset::FNDIRigidMeshCollisionElementOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 23 · function

```
FNDIRigidMeshCollisionElementOffset::FNDIRigidMeshCollisionElementOffset()
```

AST · строки 23–25

```
23 Инициализирует — : BoxOffset(0), SphereOffset(0), CapsuleOffset(0), NumElements(0)
25 Пустое тело функции.
```

<a id="sym-377511"></a>

## FNDIRigidMeshCollisionArrays::FNDIRigidMeshCollisionArrays

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 49 · prototype

```
FNDIRigidMeshCollisionArrays::FNDIRigidMeshCollisionArrays()
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-377512"></a>

## FNDIRigidMeshCollisionArrays::FNDIRigidMeshCollisionArrays

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 50 · function

```
FNDIRigidMeshCollisionArrays::FNDIRigidMeshCollisionArrays(uint32 Num)
```

AST · строки 50–54

```
51 Инициализирует — : MaxPrimitives(Num)
53 Вызывает Reset()
```

<a id="sym-377513"></a>

## FNDIRigidMeshCollisionArrays::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 56 · function

```
void FNDIRigidMeshCollisionArrays::Reset()
```

AST · строки 56–68

```
58 Записывает в ElementOffsets значение FNDIRigidMeshCollisionElementOffset()
59 Вызывает CurrentTransform.Init(FVector4f(0, 0, 0, 0), 3 * MaxPrimitives)
60 Вызывает CurrentInverse.Init(FVector4f(0, 0, 0, 0), 3 * MaxPrimitives)
61 Вызывает PreviousTransform.Init(FVector4f(0, 0, 0, 0), 3 * MaxPrimitives)
62 Вызывает PreviousInverse.Init(FVector4f(0, 0, 0, 0), 3 * MaxPrimitives)
63 Вызывает ElementExtent.Init(FVector4f(0, 0, 0, 0), MaxPrimitives)
64 Вызывает MeshScale.Init(FVector4f(0, 0, 0, 0), MaxPrimitives)
65 Вызывает PhysicsType.Init(0, MaxPrimitives)
66 Вызывает ComponentIdIndex.Init(INDEX_NONE, MaxPrimitives)
67 Вызывает UniqueCompnentId.Reset()
```

<a id="sym-377514"></a>

## FNDIRigidMeshCollisionBuffer::InitRHI

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 77 · prototype

```
void FNDIRigidMeshCollisionBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0372.md#sym-371774)

Комментарий исходника

```
Init the buffer
```

<a id="sym-377515"></a>

## FNDIRigidMeshCollisionBuffer::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 80 · prototype

```
void FNDIRigidMeshCollisionBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0372.md#sym-371775)

Комментарий исходника

```
Release the buffer
```

<a id="sym-377516"></a>

## FNDIRigidMeshCollisionBuffer::GetFriendlyName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 83 · function

```
FString FNDIRigidMeshCollisionBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FNDIRigidMeshCollisionBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает TEXT("FNDIRigidMeshCollisionBuffer")
```

<a id="sym-377517"></a>

## FNDIRigidMeshCollisionBuffer::SetMaxNumPrimitives

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 109 · function

```
void FNDIRigidMeshCollisionBuffer::SetMaxNumPrimitives(uint32 Num)
```

AST · строки 109–113

```
111 Записывает в MaxNumPrimitives значение Num
112 Записывает в MaxNumTransforms значение 2 * Num
```

<a id="sym-377518"></a>

## FNDIRigidMeshCollisionData::FNDIRigidMeshCollisionData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 119 · function

```
FNDIRigidMeshCollisionData::FNDIRigidMeshCollisionData(const FNiagaraSystemInstance * InSystemInstance,bool InHasScriptedFindActor)
```

AST · строки 119–122

```
120 Инициализирует — : SystemInstance(InSystemInstance) , bHasScriptedFindActor(InHasScriptedFindActor)
122 Пустое тело функции.
```

<a id="sym-377519"></a>

## FNDIRigidMeshCollisionData::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 125 · prototype

```
void FNDIRigidMeshCollisionData::Init(int32 MaxNumPrimitives)
```

[Разбор связанной реализации](symbols-0372.md#sym-371784)

Комментарий исходника

```
Initialize the cpu datas
```

<a id="sym-377520"></a>

## FNDIRigidMeshCollisionData::Update

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 128 · prototype

```
void FNDIRigidMeshCollisionData::Update(UNiagaraDataInterfaceRigidMeshCollisionQuery * Interface)
```

[Разбор связанной реализации](symbols-0372.md#sym-371785)

Комментарий исходника

```
Update the gpu datas
```

<a id="sym-377521"></a>

## FNDIRigidMeshCollisionData::ReleaseBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 131 · prototype

```
void FNDIRigidMeshCollisionData::ReleaseBuffers()
```

[Разбор связанной реализации](symbols-0372.md#sym-371776)

Комментарий исходника

```
Release the buffers
```

<a id="sym-377522"></a>

## FNDIRigidMeshCollisionData::HasActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 133 · prototype

```
bool FNDIRigidMeshCollisionData::HasActors() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371778)

<a id="sym-377523"></a>

## FNDIRigidMeshCollisionData::ShouldRunGlobalSearch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 134 · prototype

```
bool FNDIRigidMeshCollisionData::ShouldRunGlobalSearch(UNiagaraDataInterfaceRigidMeshCollisionQuery * Interface) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371779)

<a id="sym-377524"></a>

## FNDIRigidMeshCollisionData::MergeActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 137 · prototype

```
void FNDIRigidMeshCollisionData::MergeActors(FMergedActorArray & MergedActors) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371780)

<a id="sym-377525"></a>

## FNDIRigidMeshCollisionData::TrimMissingActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 139 · prototype

```
bool FNDIRigidMeshCollisionData::TrimMissingActors()
```

[Разбор связанной реализации](symbols-0372.md#sym-371782)

<a id="sym-377526"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 236 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371807)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377527"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 237 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371808)

<a id="sym-377528"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 240 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371813)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-377529"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 241 · function

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 241–241

```
241 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-377530"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 243 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371795)

<a id="sym-377531"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 245 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371799)

<a id="sym-377532"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 246 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371802)

<a id="sym-377533"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 247 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371804)

<a id="sym-377534"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 248 · function

```
int32 UNiagaraDataInterfaceRigidMeshCollisionQuery::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIRigidMeshCollisionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает sizeof(FNDIRigidMeshCollisionData)
```

<a id="sym-377535"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::Equals

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 249 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371806)

<a id="sym-377536"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 250 · function

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-377537"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 251 · function

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–251

```
251 Возвращает true
```

<a id="sym-377538"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 252 · prototype

```
ETickingGroup UNiagaraDataInterfaceRigidMeshCollisionQuery::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371800)

<a id="sym-377539"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 254 · function

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::RequiresEarlyViewData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–254

```
254 Возвращает true
```

<a id="sym-377540"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 258 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371816)

<a id="sym-377541"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 259 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371817)

<a id="sym-377542"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 260 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371818)

<a id="sym-377543"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 262 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371814)

<a id="sym-377544"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 263 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371815)

<a id="sym-377545"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 265 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0372.md#sym-371821)

<a id="sym-377546"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 267 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371819)

<a id="sym-377547"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 268 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371820)

<a id="sym-377548"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 270 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371822)

<a id="sym-377549"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::UpdateSourceActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 272 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::UpdateSourceActors(FNiagaraSystemInstance * SystemInstance,FNDIRigidMeshCollisionData & InstanceData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-377550"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetExplicitActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 274 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::GetExplicitActors(FNDIRigidMeshCollisionData & InstanceData)
```

[Разбор связанной реализации](symbols-0372.md#sym-371829)

<a id="sym-377551"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::FindActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 275 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::FindActors(UWorld * World,FNDIRigidMeshCollisionData & InstanceData,ECollisionChannel Channel,const FVector & OverlapLocation,const FVector & OverlapExtent,const FQuat & OverlapRotation) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371828)

<a id="sym-377552"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GlobalFindActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 278 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::GlobalFindActors(UWorld * World,FNDIRigidMeshCollisionData & InstanceData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371827)

<a id="sym-377553"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::FindActorsCPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 280 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::FindActorsCPU(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371830)

<a id="sym-377554"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetNumElementsCPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 281 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetNumElementsCPU(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371831)

<a id="sym-377555"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::IsWorldPositionInsideCombinedBoundsCPU

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 282 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::IsWorldPositionInsideCombinedBoundsCPU(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371832)

<a id="sym-377556"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 285 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0372.md#sym-371833)

<a id="sym-377557"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 290 · prototype

```
void UNiagaraDataInterfaceRigidMeshCollisionQuery::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371809)

<a id="sym-377558"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 293 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371805)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-377559"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::FilterComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 295 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::FilterComponent(const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371824)

<a id="sym-377560"></a>

## UNiagaraDataInterfaceRigidMeshCollisionQuery::FilterActor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 296 · prototype

```
bool UNiagaraDataInterfaceRigidMeshCollisionQuery::FilterActor(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371825)

<a id="sym-377561"></a>

## UNiagaraDIRigidMeshCollisionFunctionLibrary::SetSourceActors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceRigidMeshCollisionQuery.h, строка 310 · prototype

```
void UNiagaraDIRigidMeshCollisionFunctionLibrary::SetSourceActors(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<AActor * > & SourceActors)
```

[Разбор связанной реализации](symbols-0372.md#sym-371836)

<a id="sym-377562"></a>

## FNiagaraDataInterfaceUtilities::ForEachVMFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 24 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachVMFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,const UNiagaraSystem * NiagaraSystem,TFunction<bool (const UNiagaraScript *,const FVMExternalFunctionBindingInfo &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368962)

Комментарий исходника

```
Finds all VM function calls made using the runtime resolved data interface.
The same function call made be made multiple times across different scripts so you may see the same function multiple times
The action should return True to continue iteration or False to stop
```

<a id="sym-377563"></a>

## FNiagaraDataInterfaceUtilities::ForEachVMFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 25 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachVMFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,UNiagaraComponent * Component,TFunction<bool (const UNiagaraScript *,const FVMExternalFunctionBindingInfo &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368963)

<a id="sym-377564"></a>

## FNiagaraDataInterfaceUtilities::ForEachVMFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 26 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachVMFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,const FNiagaraSystemInstance * SystemInstance,TFunction<bool (const UNiagaraScript *,const FVMExternalFunctionBindingInfo &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368964)

<a id="sym-377565"></a>

## FNiagaraDataInterfaceUtilities::ForEachGpuFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 31 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachGpuFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,const UNiagaraSystem * NiagaraSystem,TFunction<bool (const UNiagaraScript *,const FNiagaraDataInterfaceGeneratedFunction &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368965)

Комментарий исходника

```
Finds all Gpu function calls made using the runtime resolved data interface.
The same function call made be made multiple times across different scripts so you may see the same function multiple times
The action should return True to continue iteration or False to stop
```

<a id="sym-377566"></a>

## FNiagaraDataInterfaceUtilities::ForEachGpuFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 32 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachGpuFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,UNiagaraComponent * Component,TFunction<bool (const UNiagaraScript *,const FNiagaraDataInterfaceGeneratedFunction &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368966)

<a id="sym-377567"></a>

## FNiagaraDataInterfaceUtilities::ForEachGpuFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 33 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachGpuFunction(UNiagaraDataInterface * ResolvedRuntimeDataInterface,const FNiagaraSystemInstance * SystemInstance,TFunction<bool (const UNiagaraScript *,const FNiagaraDataInterfaceGeneratedFunction &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368967)

<a id="sym-377568"></a>

## FNiagaraDataInterfaceUtilities::ForEachDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 37 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachDataInterface(const FNiagaraSystemInstance * SystemInstance,TFunction<bool (const FNiagaraVariableBase Variable,UNiagaraDataInterface * DataInterface)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368968)

Комментарий исходника

```
Loops over all data interfaces inside the SystemInstance
The action should return True to continue iteration or False to stop
```

<a id="sym-377569"></a>

## FNiagaraDataInterfaceUtilities::ForEachDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 40 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachDataInterface(const FNiagaraSystemInstance * SystemInstance,TFunction<bool (const FDataInterfaceUsageContext &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368969)

Комментарий исходника

```
Loops over all data interfaces inside the SystemInstance
The action should return True to continue iteration or False to stop
```

<a id="sym-377570"></a>

## FNiagaraDataInterfaceUtilities::ForEachDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 43 · prototype

```
void FNiagaraDataInterfaceUtilities::ForEachDataInterface(const UNiagaraSystem * NiagaraSystem,TFunction<bool (const FDataInterfaceUsageContext &)> Action)
```

[Разбор связанной реализации](symbols-0369.md#sym-368970)

Комментарий исходника

```
Loops over all data interfaces inside the NiagaraSystem
The action should return True to continue iteration or False to stop
```

<a id="sym-377571"></a>

## FNiagaraDataInterfaceHlslGenerationContext::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 51 · function

```
FNiagaraDataInterfaceHlslGenerationContext::DECLARE_DELEGATE_RetVal_OneParam(FString,FGetSanitizedFunctionParameters,const FNiagaraFunctionSignature &)
```

Границы Ctags · строки 51–61

```
60 Пустое тело функции.
```

<a id="sym-377572"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetFunctionInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 74 · function

```
const FNiagaraDataInterfaceGeneratedFunction & FNiagaraDataInterfaceHlslGenerationContext::GetFunctionInfo() const
```

Возвращает результат индексирования ParameterInfo.GeneratedFunctions значением FunctionInstanceIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ParameterInfo.GeneratedFunctions.

Границы Ctags · строки 74–74

```
74 Возвращает ParameterInfo.GeneratedFunctions[FunctionInstanceIndex]
```

<a id="sym-377573"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetFunctionSignature

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 75 · function

```
const FNiagaraFunctionSignature & FNiagaraDataInterfaceHlslGenerationContext::GetFunctionSignature() const
```

Возвращает результат индексирования Signatures значением FunctionInstanceIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Signatures.

Границы Ctags · строки 75–75

```
75 Возвращает Signatures[FunctionInstanceIndex]
```

<a id="sym-377574"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetSanitizedFunctionParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 77 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetSanitizedFunctionParameters(const FNiagaraFunctionSignature & Signature) const
```

Возвращает результат GetSanitizedFunctionParametersDelegate.Execute с аргументами Signature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает GetSanitizedFunctionParametersDelegate.Execute(Signature)
```

<a id="sym-377575"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetFunctionSignatureSymbol

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 78 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetFunctionSignatureSymbol(const FNiagaraFunctionSignature & Signature) const
```

Возвращает результат GetFunctionSignatureSymbolDelegate.Execute с аргументами Signature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает GetFunctionSignatureSymbolDelegate.Execute(Signature)
```

<a id="sym-377576"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetStructHlslTypeName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 79 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetStructHlslTypeName(const FNiagaraTypeDefinition & Type) const
```

Возвращает результат GetStructHlslTypeNameDelegate.Execute с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GetStructHlslTypeNameDelegate.Execute(Type)
```

<a id="sym-377577"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetPropertyHlslTypeName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 80 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetPropertyHlslTypeName(const FProperty * Property) const
```

Возвращает результат GetPropertyHlslTypeNameDelegate.Execute с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает GetPropertyHlslTypeNameDelegate.Execute(Property)
```

<a id="sym-377578"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetSanitizedSymbolName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 81 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetSanitizedSymbolName(FStringView SymbolName,bool bCollapsNamespaces=false) const
```

Возвращает результат GetSanitizedSymbolNameDelegate.Execute с аргументами SymbolName, bCollapsNamespaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает GetSanitizedSymbolNameDelegate.Execute(SymbolName, bCollapsNamespaces)
```

<a id="sym-377579"></a>

## FNiagaraDataInterfaceHlslGenerationContext::GetHlslDefaultForType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataInterfaceUtilities.h, строка 82 · function

```
FString FNiagaraDataInterfaceHlslGenerationContext::GetHlslDefaultForType(const FNiagaraTypeDefinition & Type) const
```

Возвращает результат GetHlslDefaultForTypeDelegate.Execute с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GetHlslDefaultForTypeDelegate.Execute(Type)
```

<a id="sym-377580"></a>

## FNiagaraDataSetReadback::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 17 · prototype

```
FNiagaraDataSetReadback::DECLARE_DELEGATE_OneParam(FOnReadbackReady,const FNiagaraDataSetReadback &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReadbackReady,const FNiagaraDataSetReadback &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-377581"></a>

## FNiagaraDataSetReadback::IsReady

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 20 · function

```
bool FNiagaraDataSetReadback::IsReady() const
```

Результат определяет оператор == для левого операнда PendingReadbacks и правого операнда 0.

AST · строки 20–20

```
20 Возвращает PendingReadbacks == 0
```

<a id="sym-377582"></a>

## FNiagaraDataSetReadback::SetReadbackRead

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 21 · prototype

```
void FNiagaraDataSetReadback::SetReadbackRead(FOnReadbackReady InOnReadbackReady)
```

[Разбор связанной реализации](symbols-0373.md#sym-372410)

<a id="sym-377583"></a>

## FNiagaraDataSetReadback::GetSourceName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 23 · function

```
FName FNiagaraDataSetReadback::GetSourceName() const
```

AST · строки 23–23

```
23 Возвращает SourceName
```

<a id="sym-377584"></a>

## FNiagaraDataSetReadback::GetDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 25 · function

```
const FNiagaraDataSet & FNiagaraDataSetReadback::GetDataSet() const
```

Границы Ctags · строки 25–25

```
25 Вызывает check(IsReady())
25 Возвращает DataSet
```

<a id="sym-377585"></a>

## FNiagaraDataSetReadback::GetParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 26 · function

```
const FNiagaraParameterStore & FNiagaraDataSetReadback::GetParameterStore() const
```

Границы Ctags · строки 26–26

```
26 Вызывает check(IsReady())
26 Возвращает ParameterStore
```

<a id="sym-377586"></a>

## FNiagaraDataSetReadback::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 28 · prototype

```
void FNiagaraDataSetReadback::EnqueueReadback(FNiagaraEmitterInstance * EmitterInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372411)

<a id="sym-377587"></a>

## FNiagaraDataSetReadback::ImmediateReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 29 · prototype

```
void FNiagaraDataSetReadback::ImmediateReadback(FNiagaraEmitterInstance * EmitterInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372414)

<a id="sym-377588"></a>

## FNiagaraDataSetReadback::ReadbackCompleteInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 32 · prototype

```
void FNiagaraDataSetReadback::ReadbackCompleteInternal()
```

[Разбор связанной реализации](symbols-0373.md#sym-372416)

<a id="sym-377589"></a>

## FNiagaraDataSetReadback::GPUReadbackInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 33 · prototype

```
void FNiagaraDataSetReadback::GPUReadbackInternal(FRHICommandListImmediate & RHICmdList,FNiagaraGpuComputeDispatchInterface * DispatchInterface,FNiagaraComputeExecutionContext * GPUContext)
```

[Разбор связанной реализации](symbols-0373.md#sym-372418)

<a id="sym-377590"></a>

## FNiagaraDataBufferReadback::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 52 · prototype

```
FNiagaraDataBufferReadback::DECLARE_DELEGATE_OneParam(FOnReadbackComplete,TSharedRef<FNiagaraDataBufferReadback>)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReadbackComplete,TSharedRef<FNiagaraDataBufferReadback>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-377591"></a>

## FNiagaraDataBufferReadback::GetOnReadbackComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 55 · function

```
FOnReadbackComplete & FNiagaraDataBufferReadback::GetOnReadbackComplete()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnReadbackComplete
```

<a id="sym-377592"></a>

## FNiagaraDataBufferReadback::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 57 · prototype

```
void FNiagaraDataBufferReadback::EnqueueReadback(FRHICommandList & RHICmdList,FNiagaraDataBufferRef InDataBuffer,FNiagaraGpuReadbackManager * ReadbackManager,FNiagaraGPUInstanceCountManager & InstanceCountManager)
```

[Разбор связанной реализации](symbols-0373.md#sym-372420)

<a id="sym-377593"></a>

## FNiagaraDataBufferReadback::ReadResultsToDataBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 59 · prototype

```
void FNiagaraDataBufferReadback::ReadResultsToDataBuffer(FNiagaraDataBuffer * DestBuffer) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372423)

<a id="sym-377594"></a>

## FNiagaraDataBufferReadback::ReadbackCompleteInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 62 · prototype

```
void FNiagaraDataBufferReadback::ReadbackCompleteInternal()
```

[Разбор связанной реализации](symbols-0373.md#sym-372421)

<a id="sym-377595"></a>

## FNiagaraDataBufferReadback::GPUReadbackInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 63 · prototype

```
void FNiagaraDataBufferReadback::GPUReadbackInternal(FRHICommandList & RHICmdList,FNiagaraGpuReadbackManager * ReadbackManager,FNiagaraGPUInstanceCountManager & InstanceCountManager,FNiagaraDataBufferRef SrcDataBuffer)
```

[Разбор связанной реализации](symbols-0373.md#sym-372424)

<a id="sym-377596"></a>

## FNiagaraDataBufferReadback::GatherResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDataSetReadback.h, строка 65 · prototype

```
void FNiagaraDataBufferReadback::GatherResults(int32 InstanceCount,const float * FloatData,const int32 * Int32Data,const FFloat16 * HalfData,int32 FloatStride,int32 Int32Stride,int32 HalfStride,int32 NumFloatComponents,int32 NumInt32Components,int32 NumHalfComponents)
```

[Разбор связанной реализации](symbols-0373.md#sym-372426)

<a id="sym-377597"></a>

## FNiagaraOutlinerSystemInstanceData::FNiagaraOutlinerSystemInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 133 · function

```
FNiagaraOutlinerSystemInstanceData::FNiagaraOutlinerSystemInstanceData()
```

AST · строки 133–145

```
134 Инициализирует — : bPendingKill(false) , bUsingCullProxy(false) , TickGroup(0) , GpuTickStage(ENiagaraGpuComputeTickStage::First) , bIsSolo(false) , bRequiresGlobalDistanceField(false) , bRequiresDepthBuffer(false) , bRequiresEarlyViewData(false) , bRequiresViewUniformBuffer(false) , bRequiresRayTracingScene(false) , bRequiresCurrentFrameNDC(false)
145 Пустое тело функции.
```

<a id="sym-377598"></a>

## FNiagaraDebuggerRequestConnection::FNiagaraDebuggerRequestConnection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 236 · function

```
FNiagaraDebuggerRequestConnection::FNiagaraDebuggerRequestConnection()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-377599"></a>

## FNiagaraDebuggerRequestConnection::FNiagaraDebuggerRequestConnection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 238 · function

```
FNiagaraDebuggerRequestConnection::FNiagaraDebuggerRequestConnection(const FGuid & InSessionId,const FGuid & InInstanceId)
```

AST · строки 238–241

```
239 Инициализирует — : SessionId(InSessionId) , InstanceId(InInstanceId)
241 Пустое тело функции.
```

<a id="sym-377600"></a>

## FNiagaraDebuggerAcceptConnection::FNiagaraDebuggerAcceptConnection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 256 · function

```
FNiagaraDebuggerAcceptConnection::FNiagaraDebuggerAcceptConnection()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-377601"></a>

## FNiagaraDebuggerAcceptConnection::FNiagaraDebuggerAcceptConnection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 258 · function

```
FNiagaraDebuggerAcceptConnection::FNiagaraDebuggerAcceptConnection(const FGuid & InSessionId,const FGuid & InInstanceId)
```

AST · строки 258–261

```
259 Инициализирует — : SessionId(InSessionId) , InstanceId(InInstanceId)
261 Пустое тело функции.
```

<a id="sym-377602"></a>

## FNiagaraDebuggerConnectionClosed::FNiagaraDebuggerConnectionClosed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 276 · function

```
FNiagaraDebuggerConnectionClosed::FNiagaraDebuggerConnectionClosed()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-377603"></a>

## FNiagaraDebuggerConnectionClosed::FNiagaraDebuggerConnectionClosed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 278 · function

```
FNiagaraDebuggerConnectionClosed::FNiagaraDebuggerConnectionClosed(const FGuid & InSessionId,const FGuid & InInstanceId)
```

AST · строки 278–281

```
279 Инициализирует — : SessionId(InSessionId) , InstanceId(InInstanceId)
281 Пустое тело функции.
```

<a id="sym-377604"></a>

## FNiagaraDebuggerExecuteConsoleCommand::FNiagaraDebuggerExecuteConsoleCommand

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 296 · function

```
FNiagaraDebuggerExecuteConsoleCommand::FNiagaraDebuggerExecuteConsoleCommand()
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-377605"></a>

## FNiagaraDebuggerExecuteConsoleCommand::FNiagaraDebuggerExecuteConsoleCommand

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 298 · function

```
FNiagaraDebuggerExecuteConsoleCommand::FNiagaraDebuggerExecuteConsoleCommand(FString InCommand,bool bInRequiresWorld)
```

AST · строки 298–301

```
299 Инициализирует — : Command(InCommand) , bRequiresWorld(bInRequiresWorld)
301 Пустое тело функции.
```

<a id="sym-377606"></a>

## FNiagaraDebuggerOutlinerUpdate::FNiagaraDebuggerOutlinerUpdate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 313 · function

```
FNiagaraDebuggerOutlinerUpdate::FNiagaraDebuggerOutlinerUpdate()
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-377607"></a>

## FNiagaraDebugHUDVariable::BuildVariableString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 389 · prototype

```
FString FNiagaraDebugHUDVariable::BuildVariableString(const TArray<FNiagaraDebugHUDVariable> & Variables)
```

[Разбор связанной реализации](symbols-0373.md#sym-372672)

<a id="sym-377608"></a>

## FNiagaraDebugHUDVariable::InitFromString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 390 · prototype

```
void FNiagaraDebugHUDVariable::InitFromString(const FString & VariablesString,TArray<FNiagaraDebugHUDVariable> & OutVariables)
```

[Разбор связанной реализации](symbols-0373.md#sym-372673)

<a id="sym-377609"></a>

## FNiagaraDebugHUDSettingsData::FNiagaraDebugHUDSettingsData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 448 · prototype

```
FNiagaraDebugHUDSettingsData::FNiagaraDebugHUDSettingsData()
```

[Разбор связанной реализации](symbols-0373.md#sym-372669)

<a id="sym-377610"></a>

## FNiagaraDebugHUDSettingsData::IsEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 450 · function

```
bool FNiagaraDebugHUDSettingsData::IsEnabled() const
```

AST · строки 450–457

```
452 Ветка препроцессора — #if WITH_EDITORONLY_DATA
453   Возвращает bHudEnabled && (!GIsEditor || bWidgetEnabled)
454   Ветка препроцессора — #else
455     Возвращает bHudEnabled
```

<a id="sym-377611"></a>

## UNiagaraDebugHUDSettings::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 821 · prototype

```
void UNiagaraDebugHUDSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372670)

<a id="sym-377612"></a>

## UNiagaraDebugHUDSettings::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 823 · prototype

```
UNiagaraDebugHUDSettings::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 823–823

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-377613"></a>

## UNiagaraDebugHUDSettings::NotifyPropertyChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 829 · prototype

```
void UNiagaraDebugHUDSettings::NotifyPropertyChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372671)

<a id="sym-377614"></a>

## UNiagaraDebugHUDSettings::NotifyPreChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 830 · function

```
void UNiagaraDebugHUDSettings::NotifyPreChange(FProperty *)
```

AST · строки 830–830

```
830 Пустое тело функции.
```

<a id="sym-377615"></a>

## UNiagaraDebugHUDSettings::NotifyPostChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 831 · function

```
void UNiagaraDebugHUDSettings::NotifyPostChange(const FPropertyChangedEvent &,FProperty *)
```

Передаёт управление NotifyPropertyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 831–831

```
831 Вызывает NotifyPropertyChanged()
```

<a id="sym-377616"></a>

## UNiagaraDebugHUDSettings::NotifyPreChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 832 · function

```
void UNiagaraDebugHUDSettings::NotifyPreChange(class FEditPropertyChain *)
```

AST · строки 832–832

```
832 Пустое тело функции.
```

<a id="sym-377617"></a>

## UNiagaraDebugHUDSettings::NotifyPostChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 833 · function

```
void UNiagaraDebugHUDSettings::NotifyPostChange(const FPropertyChangedEvent &,class FEditPropertyChain *)
```

Передаёт управление NotifyPropertyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 833–833

```
833 Вызывает NotifyPropertyChanged()
```

<a id="sym-377618"></a>

## FNiagaraDebugMessage::FNiagaraDebugMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 927 · function

```
FNiagaraDebugMessage::FNiagaraDebugMessage()
```

AST · строки 927–930

```
928 Инициализирует — : Type(ENiagaraDebugMessageType::Error) , Lifetime(0.0f)
930 Пустое тело функции.
```

<a id="sym-377619"></a>

## FNiagaraDebugMessage::FNiagaraDebugMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 931 · function

```
FNiagaraDebugMessage::FNiagaraDebugMessage(ENiagaraDebugMessageType InType,const FString & InMessage,float InLifetime)
```

AST · строки 931–935

```
932 Инициализирует — : Type(InType) , Message(InMessage) , Lifetime(InLifetime)
935 Пустое тело функции.
```

<a id="sym-377620"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 939 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnNiagaraDebuggerClientSimCacheCapture,const FNiagaraSystemSimCacheCaptureRequest &,TObjectPtr<UNiagaraSimCache>)
```

Явное объявление · строки 939–939

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNiagaraDebuggerClientSimCacheCapture,const FNiagaraSystemSimCacheCaptureRequest &,TObjectPtr<UNiagaraSimCache>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-377621"></a>

## DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 940 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNiagaraDebuggerClientOutlinerCapture,const FNiagaraOutlinerData &)
```

Явное объявление · строки 940–940

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNiagaraDebuggerClientOutlinerCapture,const FNiagaraOutlinerData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-377622"></a>

## INiagaraDebuggerClient::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 945 · prototype

```
UE_API INiagaraDebuggerClient * INiagaraDebuggerClient::Get()
```

[Разбор связанной реализации](symbols-0373.md#sym-372668)

<a id="sym-377623"></a>

## INiagaraDebuggerClient::ExecConsoleCommand

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 947 · prototype

```
void INiagaraDebuggerClient::ExecConsoleCommand(const FNiagaraDebuggerExecuteConsoleCommand & Message)
```

Явное объявление · строки 947–947

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377624"></a>

## INiagaraDebuggerClient::UpdateDebugHUDSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 948 · prototype

```
void INiagaraDebuggerClient::UpdateDebugHUDSettings(const FNiagaraDebugHUDSettingsData & Message)
```

Явное объявление · строки 948–948

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377625"></a>

## INiagaraDebuggerClient::GetSimpleClientInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 949 · prototype

```
void INiagaraDebuggerClient::GetSimpleClientInfo(FNiagaraSimpleClientInfo & OutClientInfo)
```

Явное объявление · строки 949–949

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377626"></a>

## INiagaraDebuggerClient::UpdateOutlinerSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 950 · prototype

```
void INiagaraDebuggerClient::UpdateOutlinerSettings(const FNiagaraOutlinerCaptureSettings & Message,FOnNiagaraDebuggerClientOutlinerCapture OnCapture)
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377627"></a>

## INiagaraDebuggerClient::SimCacheCaptureRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDebuggerCommon.h, строка 951 · prototype

```
void INiagaraDebuggerClient::SimCacheCaptureRequest(const FNiagaraSystemSimCacheCaptureRequest & Message,FOnNiagaraDebuggerClientSimCacheCapture OnCapture)
```

Явное объявление · строки 951–951

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377628"></a>

## UNiagaraDecalRendererProperties::UNiagaraDecalRendererProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 24 · prototype

```
UNiagaraDecalRendererProperties::UNiagaraDecalRendererProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372676)

<a id="sym-377629"></a>

## UNiagaraDecalRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 27 · prototype

```
void UNiagaraDecalRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372677)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377630"></a>

## UNiagaraDecalRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 28 · prototype

```
void UNiagaraDecalRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0373.md#sym-372678)

<a id="sym-377631"></a>

## UNiagaraDecalRendererProperties::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 29 · prototype

```
void UNiagaraDecalRendererProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0373.md#sym-372679)

<a id="sym-377632"></a>

## UNiagaraDecalRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 31 · prototype

```
void UNiagaraDecalRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372680)

<a id="sym-377633"></a>

## UNiagaraDecalRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 35 · prototype

```
void UNiagaraDecalRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0373.md#sym-372681)

<a id="sym-377634"></a>

## UNiagaraDecalRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 38 · prototype

```
FNiagaraRenderer * UNiagaraDecalRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0373.md#sym-372682)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-377635"></a>

## UNiagaraDecalRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 39 · prototype

```
class:FNiagaraBoundsCalculator * UNiagaraDecalRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0373.md#sym-372688)

<a id="sym-377636"></a>

## UNiagaraDecalRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 40 · prototype

```
void UNiagaraDecalRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372689)

<a id="sym-377637"></a>

## UNiagaraDecalRendererProperties::IsSimTargetSupported

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 41 · function

```
bool UNiagaraDecalRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

AST · строки 41–41

```
41 Возвращает InSimTarget == ENiagaraSimTarget::CPUSim || SourceMode == ENiagaraRendererSourceDataMode::Emitter
```

<a id="sym-377638"></a>

## UNiagaraDecalRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 43 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraDecalRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0373.md#sym-372693)

<a id="sym-377639"></a>

## UNiagaraDecalRendererProperties::GetStackIcon

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 44 · prototype

```
const FSlateBrush * UNiagaraDecalRendererProperties::GetStackIcon() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372694)

<a id="sym-377640"></a>

## UNiagaraDecalRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 45 · prototype

```
void UNiagaraDecalRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372695)

<a id="sym-377641"></a>

## UNiagaraDecalRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 46 · prototype

```
void UNiagaraDecalRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372696)

<a id="sym-377642"></a>

## UNiagaraDecalRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 47 · prototype

```
TArray<FNiagaraVariable> UNiagaraDecalRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372697)

<a id="sym-377643"></a>

## UNiagaraDecalRendererProperties::RenameVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 48 · prototype

```
void UNiagaraDecalRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372698)

<a id="sym-377644"></a>

## UNiagaraDecalRendererProperties::RemoveVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 49 · prototype

```
void UNiagaraDecalRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372699)

<a id="sym-377645"></a>

## UNiagaraDecalRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 51 · prototype

```
void UNiagaraDecalRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372690)

<a id="sym-377646"></a>

## UNiagaraDecalRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 52 · prototype

```
void UNiagaraDecalRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0373.md#sym-372691)

<a id="sym-377647"></a>

## UNiagaraDecalRendererProperties::GetCurrentSourceMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 53 · function

```
ENiagaraRendererSourceDataMode UNiagaraDecalRendererProperties::GetCurrentSourceMode() const
```

AST · строки 53–53

```
53 Возвращает SourceMode
```

<a id="sym-377648"></a>

## UNiagaraDecalRendererProperties::PopulateRequiredBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 54 · prototype

```
bool UNiagaraDecalRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0373.md#sym-372692)

<a id="sym-377649"></a>

## UNiagaraDecalRendererProperties::NeedsMIDsForMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 55 · function

```
bool UNiagaraDecalRendererProperties::NeedsMIDsForMaterials() const
```

Возвращает результат MaterialParameters.HasAnyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает MaterialParameters.HasAnyBindings()
```

<a id="sym-377650"></a>

## UNiagaraDecalRendererProperties::SupportsDebugDraw

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 57 · function

```
bool UNiagaraDecalRendererProperties::SupportsDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-377651"></a>

## UNiagaraDecalRendererProperties::UpdateMICs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 61 · prototype

```
void UNiagaraDecalRendererProperties::UpdateMICs()
```

[Разбор связанной реализации](symbols-0373.md#sym-372700)

<a id="sym-377652"></a>

## UNiagaraDecalRendererProperties::GetMaterial

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 63 · prototype

```
UMaterialInterface * UNiagaraDecalRendererProperties::GetMaterial(const FNiagaraEmitterInstance * InEmitter) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372701)

<a id="sym-377653"></a>

## UNiagaraDecalRendererProperties::GetDefaultOrientation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 65 · function

```
const FQuat4f UNiagaraDecalRendererProperties::GetDefaultOrientation()
```

AST · строки 65–65

```
65 Возвращает FRotator3f(-90.0f, 0.0f, 90.0f).Quaternion()
```

<a id="sym-377654"></a>

## UNiagaraDecalRendererProperties::GetDefaultDecalSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 66 · function

```
const FVector3f UNiagaraDecalRendererProperties::GetDefaultDecalSize()
```

Возвращает результат FVector3f с аргументами 50.0f, 50.0f, 50.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает FVector3f(50.0f, 50.0f, 50.0f)
```

<a id="sym-377655"></a>

## UNiagaraDecalRendererProperties::GetDefaultDecalFade

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 67 · function

```
const float UNiagaraDecalRendererProperties::GetDefaultDecalFade()
```

AST · строки 67–67

```
67 Возвращает 1.0f
```

<a id="sym-377656"></a>

## UNiagaraDecalRendererProperties::GetDefaultDecalSortOrder

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 68 · function

```
const int32 UNiagaraDecalRendererProperties::GetDefaultDecalSortOrder()
```

AST · строки 68–68

```
68 Возвращает 0
```

<a id="sym-377657"></a>

## UNiagaraDecalRendererProperties::GetDefaultDecalVisible

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 69 · function

```
const FNiagaraBool UNiagaraDecalRendererProperties::GetDefaultDecalVisible()
```

Возвращает результат FNiagaraBool с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FNiagaraBool(true)
```

<a id="sym-377658"></a>

## UNiagaraDecalRendererProperties::GetDecalOrientationVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 71 · prototype

```
FNiagaraVariable UNiagaraDecalRendererProperties::GetDecalOrientationVariable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372702)

<a id="sym-377659"></a>

## UNiagaraDecalRendererProperties::GetDecalSizeVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 72 · prototype

```
FNiagaraVariable UNiagaraDecalRendererProperties::GetDecalSizeVariable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372703)

<a id="sym-377660"></a>

## UNiagaraDecalRendererProperties::GetDecalFadeVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 73 · prototype

```
FNiagaraVariable UNiagaraDecalRendererProperties::GetDecalFadeVariable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372704)

<a id="sym-377661"></a>

## UNiagaraDecalRendererProperties::GetDecalVisibleVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDecalRendererProperties.h, строка 74 · prototype

```
FNiagaraVariable UNiagaraDecalRendererProperties::GetDecalVisibleVariable()
```

[Разбор связанной реализации](symbols-0373.md#sym-372705)

<a id="sym-377662"></a>

## FNiagaraDeferredMethodQueue::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDeferredMethodQueue.h, строка 13 · prototype

```
FNiagaraDeferredMethodQueue::DECLARE_DELEGATE(FMethod)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-377663"></a>

## FNiagaraDeferredMethodQueue::Enqueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDeferredMethodQueue.h, строка 15 · function

```
void FNiagaraDeferredMethodQueue::Enqueue(const FMethod & Func)
```

Передаёт управление Queue.Add с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Queue.Add(Func)
```

<a id="sym-377664"></a>

## FNiagaraDeferredMethodQueue::Enqueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDeferredMethodQueue.h, строка 20 · function

```
void FNiagaraDeferredMethodQueue::Enqueue(FMethod && Func)
```

AST · строки 20–23

```
22 Вызывает Queue.Add(MoveTemp(Func))
```

<a id="sym-377665"></a>

## FNiagaraDeferredMethodQueue::ExecuteAndClear

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraDeferredMethodQueue.h, строка 25 · function

```
void FNiagaraDeferredMethodQueue::ExecuteAndClear()
```

AST · строки 25–32

```
27 Перебор — for (auto& Method : Queue)
29   Вызывает Method.ExecuteIfBound()
31 Вызывает Queue.Reset()
```

<a id="sym-377666"></a>

## FNiagaraGraphViewSettings::FNiagaraGraphViewSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 19 · function

```
FNiagaraGraphViewSettings::FNiagaraGraphViewSettings()
```

AST · строки 19–24

```
20 Инициализирует — : Location(FVector2f::ZeroVector) , Zoom(0.0f) , bIsValid(false)
23 Пустое тело функции.
```

<a id="sym-377667"></a>

## FNiagaraGraphViewSettings::FNiagaraGraphViewSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 26 · function

```
FNiagaraGraphViewSettings::FNiagaraGraphViewSettings(const UE::Slate::FDeprecateVector2DParameter & InLocation,float InZoom)
```

AST · строки 26–31

```
27 Инициализирует — : Location(InLocation) , Zoom(InZoom) , bIsValid(true)
30 Пустое тело функции.
```

<a id="sym-377668"></a>

## FNiagaraGraphViewSettings::GetLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 33 · function

```
const FDeprecateSlateVector2D & FNiagaraGraphViewSettings::GetLocation() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Location
```

<a id="sym-377669"></a>

## FNiagaraGraphViewSettings::GetZoom

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 34 · function

```
float FNiagaraGraphViewSettings::GetZoom() const
```

AST · строки 34–34

```
34 Возвращает Zoom
```

<a id="sym-377670"></a>

## FNiagaraGraphViewSettings::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 35 · function

```
bool FNiagaraGraphViewSettings::IsValid() const
```

AST · строки 35–35

```
35 Возвращает bIsValid
```

<a id="sym-377671"></a>

## UNiagaraEditorDataBase::PostLoadFromOwner

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 55 · function

```
void UNiagaraEditorDataBase::PostLoadFromOwner(UObject * InOwner)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-377672"></a>

## UNiagaraEditorDataBase::OnPersistentDataChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 57 · function

```
FSimpleMulticastDelegate & UNiagaraEditorDataBase::OnPersistentDataChanged()
```

Границы Ctags · строки 57–57

```
57 Возвращает PersistentDataChangedDelegate
```

<a id="sym-377673"></a>

## UNiagaraEditorParametersAdapterBase::SynchronizeParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorDataBase.h, строка 81 · function

```
TArray<TTuple<FName,FName>> UNiagaraEditorParametersAdapterBase::SynchronizeParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitionsBase * > TargetDefinitions,const TArray<UNiagaraParameterDefinitionsBase * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

AST · строки 81–89

```
88 Возвращает TArray<TTuple<FName, FName>>()
```

<a id="sym-377674"></a>

## ANiagaraEditorPreviewActor::ANiagaraEditorPreviewActor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 51 · prototype

```
ANiagaraEditorPreviewActor::ANiagaraEditorPreviewActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0373.md#sym-372707)

<a id="sym-377675"></a>

## ANiagaraEditorPreviewActor::PostRegisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 54 · prototype

```
void ANiagaraEditorPreviewActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0373.md#sym-372708)

<a id="sym-377676"></a>

## ANiagaraEditorPreviewActor::PostUnregisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 55 · prototype

```
void ANiagaraEditorPreviewActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0373.md#sym-372709)

<a id="sym-377677"></a>

## ANiagaraEditorPreviewActor::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 58 · prototype

```
void ANiagaraEditorPreviewActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372710)

Комментарий исходника

```
AActor interface
```

<a id="sym-377678"></a>

## ANiagaraEditorPreviewActor::ShouldTickIfViewportsOnly

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 59 · function

```
bool ANiagaraEditorPreviewActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-377679"></a>

## ANiagaraEditorPreviewActor::GetReferencedContentObjects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 61 · prototype

```
bool ANiagaraEditorPreviewActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372712)

<a id="sym-377680"></a>

## ANiagaraEditorPreviewActor::CalculateLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 66 · prototype

```
void ANiagaraEditorPreviewActor::CalculateLocation(float MotionTime,FVector & OutLocation)
```

Явное объявление · строки 66–66

```
66 Объявляет событие ANiagaraEditorPreviewActor::CalculateLocation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-377681"></a>

## ANiagaraEditorPreviewActor::CalculateRotation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 69 · prototype

```
void ANiagaraEditorPreviewActor::CalculateRotation(float MotionTime,FQuat & OutRotation)
```

Явное объявление · строки 69–69

```
69 Объявляет событие ANiagaraEditorPreviewActor::CalculateRotation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-377682"></a>

## ANiagaraEditorPreviewActor::InternalCalculateLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEditorPreviewActor.h, строка 72 · prototype

```
TOptional<FVector> ANiagaraEditorPreviewActor::InternalCalculateLocation(float MotionTime)
```

[Разбор связанной реализации](symbols-0373.md#sym-372711)

<a id="sym-377683"></a>

## FNiagaraEmptyUAVPoolScopedAccess::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 13 · prototype

```
FNiagaraEmptyUAVPoolScopedAccess::UE_NONCOPYABLE(FNiagaraEmptyUAVPoolScopedAccess)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-377684"></a>

## FNiagaraEmptyUAVPoolScopedAccess::~FNiagaraEmptyUAVPoolScopedAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 16 · prototype

```
FNiagaraEmptyUAVPoolScopedAccess::~FNiagaraEmptyUAVPoolScopedAccess()
```

[Разбор связанной реализации](symbols-0374.md#sym-373012)

<a id="sym-377685"></a>

## FNiagaraEmptyRDGUAVPoolScopedAccess::FNiagaraEmptyRDGUAVPoolScopedAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 28 · prototype

```
FNiagaraEmptyRDGUAVPoolScopedAccess::FNiagaraEmptyRDGUAVPoolScopedAccess(class FNiagaraEmptyUAVPool * EmptyUAVPool)
```

[Разбор связанной реализации](symbols-0374.md#sym-373013)

<a id="sym-377686"></a>

## FNiagaraEmptyRDGUAVPoolScopedAccess::~FNiagaraEmptyRDGUAVPoolScopedAccess

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 29 · prototype

```
FNiagaraEmptyRDGUAVPoolScopedAccess::~FNiagaraEmptyRDGUAVPoolScopedAccess()
```

[Разбор связанной реализации](symbols-0374.md#sym-373014)

<a id="sym-377687"></a>

## FNiagaraEmptyUAVPool::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 55 · prototype

```
void FNiagaraEmptyUAVPool::Tick()
```

[Разбор связанной реализации](symbols-0374.md#sym-373015)

Комментарий исходника

```
Must be called before we start to use the UAV pool for a given scene render.
```

<a id="sym-377688"></a>

## FNiagaraEmptyUAVPool::GetEmptyUAVFromPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 61 · prototype

```
FRHIUnorderedAccessView * FNiagaraEmptyUAVPool::GetEmptyUAVFromPool(FRHICommandList & RHICmdList,EPixelFormat Format,ENiagaraEmptyUAVType Type)
```

[Разбор связанной реализации](symbols-0374.md#sym-373016)

Комментарий исходника

```
Grab a temporary empty RW buffer from the pool.
Note: When doing this outside of Niagara you must be within a FNiagaraUAVPoolAccessScope.
```

<a id="sym-377689"></a>

## FNiagaraEmptyUAVPool::GetEmptyRDGUAVFromPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 67 · prototype

```
FRDGBufferUAVRef FNiagaraEmptyUAVPool::GetEmptyRDGUAVFromPool(FRDGBuilder & GraphBuilder,EPixelFormat Format)
```

[Разбор связанной реализации](symbols-0374.md#sym-373018)

Комментарий исходника

```
Grab a temporary empty RDG Buffer UAV from the pool.
Note: When doing this outside of Niagara you must be within a FNiagaraUAVPoolAccessScope.
```

<a id="sym-377690"></a>

## FNiagaraEmptyUAVPool::GetEmptyRDGUAVFromPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 72 · prototype

```
FRDGTextureUAVRef FNiagaraEmptyUAVPool::GetEmptyRDGUAVFromPool(FRDGBuilder & GraphBuilder,EPixelFormat Format,ETextureDimension TextureDimension)
```

[Разбор связанной реализации](symbols-0374.md#sym-373019)

Комментарий исходника

```
Grab a temporary empty RDG Texture UAV from the pool.
Note: When doing this outside of Niagara you must be within a FNiagaraUAVPoolAccessScope.
```

<a id="sym-377691"></a>

## FNiagaraEmptyUAVPool::ResetEmptyUAVPools

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 76 · prototype

```
void FNiagaraEmptyUAVPool::ResetEmptyUAVPools()
```

[Разбор связанной реализации](symbols-0374.md#sym-373017)

Комментарий исходника

```
Returns all used UAVs back to the pool.
```

<a id="sym-377692"></a>

## FNiagaraEmptyUAVPool::ResetEmptyRDGUAVPools

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 79 · prototype

```
void FNiagaraEmptyUAVPool::ResetEmptyRDGUAVPools()
```

[Разбор связанной реализации](symbols-0374.md#sym-373020)

Комментарий исходника

```
Returns all the RDG UAVs back to the pool.
```

<a id="sym-377693"></a>

## FNiagaraEmptyUAVPool::FEmptyUAV::~FEmptyUAV

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 84 · prototype

```
FNiagaraEmptyUAVPool::FEmptyUAV::~FEmptyUAV()
```

[Разбор связанной реализации](symbols-0374.md#sym-373021)

<a id="sym-377694"></a>

## FNiagaraEmptyUAVPool::FEmptyUAVPool::~FEmptyUAVPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraEmptyUAVPool.h, строка 93 · prototype

```
FNiagaraEmptyUAVPool::FEmptyUAVPool::~FEmptyUAVPool()
```

[Разбор связанной реализации](symbols-0374.md#sym-373022)

<a id="sym-377695"></a>

## UNiagaraFunctionLibrary::SpawnSystemAtLocationWithParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 83 · prototype

```
UNiagaraComponent * UNiagaraFunctionLibrary::SpawnSystemAtLocationWithParams(const FFXSystemSpawnParameters & SpawnParams)
```

[Разбор связанной реализации](symbols-0374.md#sym-373027)

<a id="sym-377696"></a>

## UNiagaraFunctionLibrary::SpawnSystemAttachedWithParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 86 · prototype

```
UNiagaraComponent * UNiagaraFunctionLibrary::SpawnSystemAttachedWithParams(const FFXSystemSpawnParameters & SpawnParams)
```

[Разбор связанной реализации](symbols-0374.md#sym-373030)

<a id="sym-377697"></a>

## UNiagaraFunctionLibrary::SpawnSystemAtLocation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 93 · prototype

```
UNiagaraComponent * UNiagaraFunctionLibrary::SpawnSystemAtLocation(const UObject * WorldContextObject,class UNiagaraSystem * SystemTemplate,FVector Location,FRotator Rotation=FRotator::ZeroRotator,FVector Scale=FVector (1.f),bool bAutoDestroy=true,bool bAutoActivate=true,ENCPoolMethod PoolingMethod=ENCPoolMethod::None,bool bPreCullCheck=true)
```

[Разбор связанной реализации](symbols-0374.md#sym-373026)

Комментарий исходника

```
Spawns a Niagara System at the specified world location/rotation
@return			The spawned UNiagaraComponent
```

<a id="sym-377698"></a>

## UNiagaraFunctionLibrary::SpawnSystemAttached

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 96 · prototype

```
UNiagaraComponent * UNiagaraFunctionLibrary::SpawnSystemAttached(UNiagaraSystem * SystemTemplate,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,EAttachLocation::Type LocationType,bool bAutoDestroy,bool bAutoActivate=true,ENCPoolMethod PoolingMethod=ENCPoolMethod::None,bool bPreCullCheck=true)
```

[Разбор связанной реализации](symbols-0374.md#sym-373028)

<a id="sym-377699"></a>

## UNiagaraFunctionLibrary::SpawnSystemAttached

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 98 · prototype

```
UNiagaraComponent * UNiagaraFunctionLibrary::SpawnSystemAttached(UNiagaraSystem * SystemTemplate,USceneComponent * AttachToComponent,FName AttachPointName,FVector Location,FRotator Rotation,FVector Scale,EAttachLocation::Type LocationType,bool bAutoDestroy,ENCPoolMethod PoolingMethod,bool bAutoActivate=true,bool bPreCullCheck=true)
```

[Разбор связанной реализации](symbols-0374.md#sym-373029)

<a id="sym-377700"></a>

## UNiagaraFunctionLibrary::OverrideSystemUserVariableStaticMeshComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 102 · prototype

```
void UNiagaraFunctionLibrary::OverrideSystemUserVariableStaticMeshComponent(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373032)

Комментарий исходника

```
Sets a Niagara StaticMesh parameter by name, overriding locally if necessary.
```

<a id="sym-377701"></a>

## UNiagaraFunctionLibrary::OverrideSystemUserVariableStaticMesh

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 105 · prototype

```
void UNiagaraFunctionLibrary::OverrideSystemUserVariableStaticMesh(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0374.md#sym-373033)

<a id="sym-377702"></a>

## UNiagaraFunctionLibrary::GetSkeletalMeshDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 108 · prototype

```
class:UNiagaraDataInterfaceSkeletalMesh * UNiagaraFunctionLibrary::GetSkeletalMeshDataInterface(UNiagaraComponent * NiagaraSystem,const FString & OverrideName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373034)

Комментарий исходника

```
Get the skeletal mesh data interface by name .
```

<a id="sym-377703"></a>

## UNiagaraFunctionLibrary::OverrideSystemUserVariableSkeletalMeshComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 112 · prototype

```
void UNiagaraFunctionLibrary::OverrideSystemUserVariableSkeletalMeshComponent(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373035)

Комментарий исходника

```
Sets a Niagara StaticMesh parameter by name, overriding locally if necessary.
```

<a id="sym-377704"></a>

## UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceSamplingRegions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 116 · prototype

```
void UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceSamplingRegions(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,const TArray<FName> & SamplingRegions)
```

[Разбор связанной реализации](symbols-0374.md#sym-373036)

Комментарий исходника

```
Sets the SamplingRegion to use on the skeletal mesh data interface, this is destructive as it modifies the data interface.
```

<a id="sym-377705"></a>

## UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceFilteredBones

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 120 · prototype

```
void UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceFilteredBones(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,const TArray<FName> & FilteredBones)
```

[Разбор связанной реализации](symbols-0374.md#sym-373037)

Комментарий исходника

```
Sets the Filtered Bones to use on the skeletal mesh data interface, this is destructive as it modifies the data interface.
```

<a id="sym-377706"></a>

## UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceFilteredSockets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 124 · prototype

```
void UNiagaraFunctionLibrary::SetSkeletalMeshDataInterfaceFilteredSockets(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,const TArray<FName> & FilteredSockets)
```

[Разбор связанной реализации](symbols-0374.md#sym-373038)

Комментарий исходника

```
Sets the Filtered Sockets to use on the skeletal mesh data interface, this is destructive as it modifies the data interface.
```

<a id="sym-377707"></a>

## UNiagaraFunctionLibrary::SetSceneCapture2DDataInterfaceManagedMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 128 · prototype

```
void UNiagaraFunctionLibrary::SetSceneCapture2DDataInterfaceManagedMode(UNiagaraComponent * NiagaraSystem,const FName & DIName,ESceneCaptureSource ManagedCaptureSource,FIntPoint ManagedTextureSize,ETextureRenderTargetFormat ManagedTextureFormat,ECameraProjectionMode::Type ManagedProjectionType,float ManagedFOVAngle,float ManagedOrthoWidth,bool bManagedCaptureEveryFrame,bool bManagedCaptureOnMovement,const TArray<AActor * > & ShowOnlyActors,float ManagedLODDistanceFactor=1.0f)
```

[Разбор связанной реализации](symbols-0374.md#sym-373039)

Комментарий исходника

```
Sets managed mode parameters for the Scene capture 2D  data interface, this is destructive as it modifies the data interface.
```

<a id="sym-377708"></a>

## UNiagaraFunctionLibrary::SetTextureObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 142 · prototype

```
void UNiagaraFunctionLibrary::SetTextureObject(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UTexture * Texture)
```

[Разбор связанной реализации](symbols-0374.md#sym-373040)

Комментарий исходника

```
Overrides the Texture Object for a Niagara Texture Data Interface User Parameter.
```

<a id="sym-377709"></a>

## UNiagaraFunctionLibrary::SetTexture2DArrayObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 146 · prototype

```
void UNiagaraFunctionLibrary::SetTexture2DArrayObject(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,class UTexture2DArray * Texture)
```

[Разбор связанной реализации](symbols-0374.md#sym-373041)

Комментарий исходника

```
Overrides the 2D Array Texture for a Niagara 2D Array Texture Data Interface User Parameter.
```

<a id="sym-377710"></a>

## UNiagaraFunctionLibrary::SetVolumeTextureObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 150 · prototype

```
void UNiagaraFunctionLibrary::SetVolumeTextureObject(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UVolumeTexture * Texture)
```

[Разбор связанной реализации](symbols-0374.md#sym-373042)

Комментарий исходника

```
Overrides the Volume Texture for a Niagara Volume Texture Data Interface User Parameter.
```

<a id="sym-377711"></a>

## UNiagaraFunctionLibrary::GetAllUserParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 154 · prototype

```
TArray<FNiagaraUserParameterInfo> UNiagaraFunctionLibrary::GetAllUserParameters(UNiagaraSystem * NiagaraSystem)
```

[Разбор связанной реализации](symbols-0374.md#sym-373043)

Комментарий исходника

```
Returns basic info on all user parameters of a niagara system.
```

<a id="sym-377712"></a>

## UNiagaraFunctionLibrary::GetAllEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 158 · prototype

```
TArray<FNiagaraMinimalEmitterInfo> UNiagaraFunctionLibrary::GetAllEmitters(UNiagaraSystem * NiagaraSystem)
```

[Разбор связанной реализации](symbols-0374.md#sym-373044)

Комментарий исходника

```
Returns basic info on all emitters of a niagara system.
```

<a id="sym-377713"></a>

## UNiagaraFunctionLibrary::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 161 · prototype

```
UNiagaraDataInterface * UNiagaraFunctionLibrary::GetDataInterface(UClass * DIClass,UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373046)

Комментарий исходника

```
Finds an array interface of the given class.
```

<a id="sym-377714"></a>

## UNiagaraFunctionLibrary::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 165 · function

```
TDIType * UNiagaraFunctionLibrary::GetDataInterface(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

AST · строки 165–168

```
167 Возвращает (TDIType*)GetDataInterface(TDIType::StaticClass(), NiagaraSystem, OverrideName)
```

<a id="sym-377715"></a>

## UNiagaraFunctionLibrary::GetNiagaraParameterCollection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 175 · prototype

```
UNiagaraParameterCollectionInstance * UNiagaraFunctionLibrary::GetNiagaraParameterCollection(UObject * WorldContextObject,UNiagaraParameterCollection * Collection)
```

[Разбор связанной реализации](symbols-0374.md#sym-373047)

<a id="sym-377716"></a>

## UNiagaraFunctionLibrary::CreateNiagaraParameterCollectionInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 182 · prototype

```
UNiagaraParameterCollectionInstance * UNiagaraFunctionLibrary::CreateNiagaraParameterCollectionInstance(UObject * WorldContextObject,UNiagaraParameterCollection * ParentCollection)
```

[Разбор связанной реализации](symbols-0374.md#sym-373048)

Комментарий исходника

```
Create a parameter collection instance for the provided parameter collection.
This can return null if not in a game world or your passed in a null collection.
```

<a id="sym-377717"></a>

## UNiagaraFunctionLibrary::GetVectorVMFastPathOps

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 184 · prototype

```
const TArray<FNiagaraFunctionSignature> & UNiagaraFunctionLibrary::GetVectorVMFastPathOps(bool bIgnoreConsoleVariable=false)
```

[Разбор связанной реализации](symbols-0374.md#sym-373049)

<a id="sym-377718"></a>

## UNiagaraFunctionLibrary::DefineFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 185 · prototype

```
bool UNiagaraFunctionLibrary::DefineFunctionHLSL(const FNiagaraFunctionSignature & FunctionSignature,FString & HlslOutput)
```

[Разбор связанной реализации](symbols-0374.md#sym-373050)

<a id="sym-377719"></a>

## UNiagaraFunctionLibrary::GetVectorVMFastPathExternalFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 187 · prototype

```
bool UNiagaraFunctionLibrary::GetVectorVMFastPathExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0374.md#sym-373065)

<a id="sym-377720"></a>

## UNiagaraFunctionLibrary::SetComponentNiagaraGPURayTracedCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 194 · prototype

```
void UNiagaraFunctionLibrary::SetComponentNiagaraGPURayTracedCollisionGroup(UObject * WorldContextObject,UPrimitiveComponent * Primitive,int32 CollisionGroup)
```

[Разбор связанной реализации](symbols-0374.md#sym-373067)

Комментарий исходника

```
Sets the Niagara GPU ray traced collision group for the give primitive component.
```

<a id="sym-377721"></a>

## UNiagaraFunctionLibrary::SetActorNiagaraGPURayTracedCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 198 · prototype

```
void UNiagaraFunctionLibrary::SetActorNiagaraGPURayTracedCollisionGroup(UObject * WorldContextObject,AActor * Actor,int32 CollisionGroup)
```

[Разбор связанной реализации](symbols-0374.md#sym-373068)

Комментарий исходника

```
Sets the Niagara GPU ray traced collision group for all primitive components on the given actor.
```

<a id="sym-377722"></a>

## UNiagaraFunctionLibrary::AcquireNiagaraGPURayTracedCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 202 · prototype

```
int32 UNiagaraFunctionLibrary::AcquireNiagaraGPURayTracedCollisionGroup(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0374.md#sym-373070)

Комментарий исходника

```
Returns a free collision group for use in HWRT collision group filtering. Returns -1 on failure.
```

<a id="sym-377723"></a>

## UNiagaraFunctionLibrary::ReleaseNiagaraGPURayTracedCollisionGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 206 · prototype

```
void UNiagaraFunctionLibrary::ReleaseNiagaraGPURayTracedCollisionGroup(UObject * WorldContextObject,int32 CollisionGroup)
```

[Разбор связанной реализации](symbols-0374.md#sym-373071)

Комментарий исходника

```
Releases a collision group back to the system for use by ohers.
```

<a id="sym-377724"></a>

## UNiagaraFunctionLibrary::InitVectorVMFastPathOps

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraFunctionLibrary.h, строка 208 · prototype

```
void UNiagaraFunctionLibrary::InitVectorVMFastPathOps()
```

[Разбор связанной реализации](symbols-0374.md#sym-373066)

<a id="sym-377725"></a>

## FNiagaraGpuComputeDataManagerTickContext::FNiagaraGpuComputeDataManagerTickContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 12 · function

```
FNiagaraGpuComputeDataManagerTickContext::FNiagaraGpuComputeDataManagerTickContext(FRDGBuilder & InGraphBuilder)
```

AST · строки 12–15

```
13 Инициализирует — : GraphBuilder(InGraphBuilder)
14 Пустое тело функции.
```

<a id="sym-377726"></a>

## FNiagaraGpuComputeDataManagerTickContext::GetGraphBuilder

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 17 · function

```
FRDGBuilder & FNiagaraGpuComputeDataManagerTickContext::GetGraphBuilder() const
```

Границы Ctags · строки 17–17

```
17 Возвращает GraphBuilder
```

<a id="sym-377727"></a>

## FNiagaraGpuComputeDataManager::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 28 · prototype

```
FNiagaraGpuComputeDataManager::UE_NONCOPYABLE(FNiagaraGpuComputeDataManager)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-377728"></a>

## FNiagaraGpuComputeDataManager::FNiagaraGpuComputeDataManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 31 · function

```
FNiagaraGpuComputeDataManager::FNiagaraGpuComputeDataManager(FNiagaraGpuComputeDispatchInterface * InOwnerInterface)
```

AST · строки 31–34

```
32 Инициализирует — : InternalOwnerInterface(InOwnerInterface)
33 Пустое тело функции.
```

<a id="sym-377729"></a>

## FNiagaraGpuComputeDataManager::~FNiagaraGpuComputeDataManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 35 · prototype

```
FNiagaraGpuComputeDataManager::~FNiagaraGpuComputeDataManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377730"></a>

## FNiagaraGpuComputeDataManager::GetOwnerInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 37 · function

```
FNiagaraGpuComputeDispatchInterface * FNiagaraGpuComputeDataManager::GetOwnerInterface() const
```

AST · строки 37–37

```
37 Возвращает InternalOwnerInterface
```

<a id="sym-377731"></a>

## FNiagaraGpuComputeDataManager::BeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 45 · function

```
void FNiagaraGpuComputeDataManager::BeginFrame(FNiagaraGpuComputeDataManagerTickContext & Context)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-377732"></a>

## FNiagaraGpuComputeDataManager::EndFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 46 · function

```
void FNiagaraGpuComputeDataManager::EndFrame(FNiagaraGpuComputeDataManagerTickContext & Context)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-377733"></a>

## FNiagaraGpuComputeDataManager::PreTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDataManager.h, строка 47 · function

```
void FNiagaraGpuComputeDataManager::PreTick(FNiagaraGpuComputeDataManagerTickContext & Context,ENiagaraGpuComputeTickStage::Type TickStage)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-377734"></a>

## FNiagaraGpuComputeDebugInterface::FNiagaraGpuComputeDebugInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDebugInterface.h, строка 22 · function

```
FNiagaraGpuComputeDebugInterface::FNiagaraGpuComputeDebugInterface(FNiagaraGpuComputeDebug * InComputeDebug)
```

AST · строки 22–25

```
23 Инициализирует — : ComputeDebug(InComputeDebug)
24 Пустое тело функции.
```

<a id="sym-377735"></a>

## FNiagaraGpuComputeDebugInterface::AddTexture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDebugInterface.h, строка 29 · prototype

```
void FNiagaraGpuComputeDebugInterface::AddTexture(FRDGBuilder & GraphBuilder,FNiagaraSystemInstanceID SystemInstanceID,FName SourceName,FRDGTextureRef Texture,FVector2D PreviewDisplayRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0374.md#sym-373241)

Комментарий исходника

```
Add a texture to visualize
```

<a id="sym-377736"></a>

## FNiagaraGpuComputeDebugInterface::AddAttributeTexture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDebugInterface.h, строка 34 · prototype

```
void FNiagaraGpuComputeDebugInterface::AddAttributeTexture(FRDGBuilder & GraphBuilder,FNiagaraSystemInstanceID SystemInstanceID,FName SourceName,FRDGTextureRef Texture,FIntPoint NumTextureAttributes,FIntVector4 AttributeIndices,FVector2D PreviewDisplayRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0374.md#sym-373242)

Комментарий исходника

```
Add a texture to visualize that contains a number of attributes and select which attributes to push into RGBA where -1 means ignore that channel
The first -1 in the attribute indices list will also limit the number of attributes we attempt to read.
NumTextureAttributes in this version is meant for a 2D atlas
```

<a id="sym-377737"></a>

## FNiagaraGpuComputeDebugInterface::AddAttributeTexture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDebugInterface.h, строка 39 · prototype

```
void FNiagaraGpuComputeDebugInterface::AddAttributeTexture(FRDGBuilder & GraphBuilder,FNiagaraSystemInstanceID SystemInstanceID,FName SourceName,FRDGTextureRef Texture,FIntVector4 NumTextureAttributes,FIntVector4 AttributeIndices,FVector2D PreviewDisplayRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0374.md#sym-373243)

Комментарий исходника

```
Add a texture to visualize that contains a number of attributes and select which attributes to push into RGBA where -1 means ignore that channel
The first -1 in the attribute indices list will also limit the number of attributes we attempt to read
NumTextureAttributes in this version is meant for a 3D atlas
```

<a id="sym-377738"></a>

## FNiagaraGpuComputeDispatchInterface::DECLARE_EVENT_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 34 · prototype

```
FNiagaraGpuComputeDispatchInterface::DECLARE_EVENT_OneParam(FNiagaraGpuComputeDispatchInterface,FOnPreInitViewsEvent,FRDGBuilder &)
```

Явное объявление · строки 34–34

```
Объявляет событие. Аргументы объявления — (FNiagaraGpuComputeDispatchInterface,FOnPreInitViewsEvent,FRDGBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-377739"></a>

## FNiagaraGpuComputeDispatchInterface::DECLARE_EVENT_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 35 · prototype

```
FNiagaraGpuComputeDispatchInterface::DECLARE_EVENT_OneParam(FNiagaraGpuComputeDispatchInterface,FOnPostPreRenderEvent,FRDGBuilder &)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (FNiagaraGpuComputeDispatchInterface,FOnPostPreRenderEvent,FRDGBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-377740"></a>

## FNiagaraGpuComputeDispatchInterface::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 37 · prototype

```
FNiagaraGpuComputeDispatchInterface * FNiagaraGpuComputeDispatchInterface::Get(class UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373385)

<a id="sym-377741"></a>

## FNiagaraGpuComputeDispatchInterface::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 38 · prototype

```
FNiagaraGpuComputeDispatchInterface * FNiagaraGpuComputeDispatchInterface::Get(class FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0374.md#sym-373386)

<a id="sym-377742"></a>

## FNiagaraGpuComputeDispatchInterface::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 39 · prototype

```
FNiagaraGpuComputeDispatchInterface * FNiagaraGpuComputeDispatchInterface::Get(class FFXSystemInterface * FXSceneInterface)
```

[Разбор связанной реализации](symbols-0374.md#sym-373387)

<a id="sym-377743"></a>

## FNiagaraGpuComputeDispatchInterface::FNiagaraGpuComputeDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 41 · prototype

```
FNiagaraGpuComputeDispatchInterface::FNiagaraGpuComputeDispatchInterface(EShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0374.md#sym-373383)

<a id="sym-377744"></a>

## FNiagaraGpuComputeDispatchInterface::~FNiagaraGpuComputeDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 42 · prototype

```
FNiagaraGpuComputeDispatchInterface::~FNiagaraGpuComputeDispatchInterface()
```

[Разбор связанной реализации](symbols-0374.md#sym-373384)

<a id="sym-377745"></a>

## FNiagaraGpuComputeDispatchInterface::GetShaderPlatform

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 45 · function

```
EShaderPlatform FNiagaraGpuComputeDispatchInterface::GetShaderPlatform() const
```

AST · строки 45–45

```
45 Возвращает ShaderPlatform
```

<a id="sym-377746"></a>

## FNiagaraGpuComputeDispatchInterface::GetFeatureLevel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 47 · function

```
ERHIFeatureLevel::Type FNiagaraGpuComputeDispatchInterface::GetFeatureLevel() const
```

AST · строки 47–47

```
47 Возвращает FeatureLevel
```

<a id="sym-377747"></a>

## FNiagaraGpuComputeDispatchInterface::AddGpuComputeProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 50 · prototype

```
void FNiagaraGpuComputeDispatchInterface::AddGpuComputeProxy(FNiagaraSystemGpuComputeProxy * ComputeProxy)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377748"></a>

## FNiagaraGpuComputeDispatchInterface::RemoveGpuComputeProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 52 · prototype

```
void FNiagaraGpuComputeDispatchInterface::RemoveGpuComputeProxy(FNiagaraSystemGpuComputeProxy * ComputeProxy)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377749"></a>

## FNiagaraGpuComputeDispatchInterface::AddNDCDataProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 55 · prototype

```
void FNiagaraGpuComputeDispatchInterface::AddNDCDataProxy(FNiagaraDataChannelDataProxyPtr NDCDataProxy)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377750"></a>

## FNiagaraGpuComputeDispatchInterface::RemoveNDCDataProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 57 · prototype

```
void FNiagaraGpuComputeDispatchInterface::RemoveNDCDataProxy(FNiagaraDataChannelDataProxyPtr NDCDataProxy)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377751"></a>

## FNiagaraGpuComputeDispatchInterface::AddSortedGPUSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 67 · prototype

```
bool FNiagaraGpuComputeDispatchInterface::AddSortedGPUSimulation(FRHICommandListBase & RHICmdList,struct FNiagaraGPUSortInfo & SortInfo)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377752"></a>

## FNiagaraGpuComputeDispatchInterface::AddSortedGPUSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 70 · function

```
bool FNiagaraGpuComputeDispatchInterface::AddSortedGPUSimulation(struct FNiagaraGPUSortInfo & SortInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-377753"></a>

## FNiagaraGpuComputeDispatchInterface::GetDataManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 73 · function

```
const TManager * FNiagaraGpuComputeDispatchInterface::GetDataManager() const
```

AST · строки 73–87

```
75 Вызывает check(IsInParallelRenderingThread())
77 Объявляет — UE::TScopeLock ScopeLock(ComputeManagerGuard);
78 Объявляет — const FName ManagerName = TManager::GetManagerName();
79 Перебор — for (auto& DataManager : GpuDataManagers)
81   Если (DataManager.Key == ManagerName)
83     Возвращает static_cast<const TManager*>(DataManager.Value.Get())
86 Возвращает nullptr
```

<a id="sym-377754"></a>

## FNiagaraGpuComputeDispatchInterface::GetOrCreateDataManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 91 · function

```
TManager & FNiagaraGpuComputeDispatchInterface::GetOrCreateDataManager()
```

Границы Ctags · строки 91–108

```
93 Вызывает check(IsInParallelRenderingThread())
95 Объявляет — UE::TScopeLock ScopeLock(ComputeManagerGuard);
96 Объявляет — const FName ManagerName = TManager::GetManagerName();
97 Перебор — for (auto& DataManager : GpuDataManagers)
99   Если (DataManager.Key == ManagerName)
101     Возвращает *static_cast<TManager*>(DataManager.Value.Get())
105 Объявляет — TManager* Manager = new TManager(this);
106 Вызывает GpuDataManagers.Emplace(ManagerName, Manager)
107 Возвращает *Manager
```

<a id="sym-377755"></a>

## FNiagaraGpuComputeDispatchInterface::GetSimulationSceneViews

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 114 · function

```
TConstStridedView<FSceneView> FNiagaraGpuComputeDispatchInterface::GetSimulationSceneViews() const
```

AST · строки 114–114

```
114 Возвращает SimulationSceneViews
```

<a id="sym-377756"></a>

## FNiagaraGpuComputeDispatchInterface::GetGlobalDistanceFieldData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 120 · prototype

```
const FGlobalDistanceFieldParameterData * FNiagaraGpuComputeDispatchInterface::GetGlobalDistanceFieldData() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377757"></a>

## FNiagaraGpuComputeDispatchInterface::GetGPUInstanceCounterManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 123 · function

```
FNiagaraGPUInstanceCountManager & FNiagaraGpuComputeDispatchInterface::GetGPUInstanceCounterManager()
```

Границы Ctags · строки 123–123

```
123 Вызывает check(IsInParallelRenderingThread())
123 Возвращает GPUInstanceCounterManager
```

<a id="sym-377758"></a>

## FNiagaraGpuComputeDispatchInterface::GetGPUInstanceCounterManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 124 · function

```
const FNiagaraGPUInstanceCountManager & FNiagaraGpuComputeDispatchInterface::GetGPUInstanceCounterManager() const
```

Границы Ctags · строки 124–124

```
124 Вызывает check(IsInParallelRenderingThread())
124 Возвращает GPUInstanceCounterManager
```

<a id="sym-377759"></a>

## FNiagaraGpuComputeDispatchInterface::GetGpuComputeDebugInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 128 · prototype

```
FNiagaraGpuComputeDebugInterface FNiagaraGpuComputeDispatchInterface::GetGpuComputeDebugInterface() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373388)

Комментарий исходника

```
Public interface to Niagara compute debugging.
```

<a id="sym-377760"></a>

## FNiagaraGpuComputeDispatchInterface::GetGpuComputeDebugPrivate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 131 · function

```
FNiagaraGpuComputeDebug * FNiagaraGpuComputeDispatchInterface::GetGpuComputeDebugPrivate() const
```

Возвращает результат GpuComputeDebugPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает GpuComputeDebugPtr.Get()
```

<a id="sym-377761"></a>

## FNiagaraGpuComputeDispatchInterface::GetGPUProfiler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 136 · prototype

```
class:FNiagaraGPUProfilerInterface * FNiagaraGpuComputeDispatchInterface::GetGPUProfiler() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377762"></a>

## FNiagaraGpuComputeDispatchInterface::GetGpuReadbackManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 140 · function

```
FNiagaraGpuReadbackManager * FNiagaraGpuComputeDispatchInterface::GetGpuReadbackManager() const
```

Возвращает результат GpuReadbackManagerPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает GpuReadbackManagerPtr.Get()
```

<a id="sym-377763"></a>

## FNiagaraGpuComputeDispatchInterface::GetEmptyUAVPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 144 · function

```
FNiagaraEmptyUAVPool * FNiagaraGpuComputeDispatchInterface::GetEmptyUAVPool() const
```

Возвращает результат EmptyUAVPoolPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает EmptyUAVPoolPtr.Get()
```

<a id="sym-377764"></a>

## FNiagaraGpuComputeDispatchInterface::GetEmptyUAVFromPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 148 · function

```
FRHIUnorderedAccessView * FNiagaraGpuComputeDispatchInterface::GetEmptyUAVFromPool(FRHICommandList & RHICmdList,EPixelFormat Format,ENiagaraEmptyUAVType Type) const
```

Возвращает результат EmptyUAVPoolPtr->GetEmptyUAVFromPool с аргументами RHICmdList, Format, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает EmptyUAVPoolPtr->GetEmptyUAVFromPool(RHICmdList, Format, Type)
```

<a id="sym-377765"></a>

## FNiagaraGpuComputeDispatchInterface::GetBlackTexture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 151 · prototype

```
FRDGTextureRef FNiagaraGpuComputeDispatchInterface::GetBlackTexture(FRDGBuilder & GraphBuilder,ETextureDimension TextureDimension) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373389)

Комментарий исходника

```
Helper function to return an RDG Texture where the texture contains 0 for all channels.
```

<a id="sym-377766"></a>

## FNiagaraGpuComputeDispatchInterface::GetBlackTextureSRV

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 154 · prototype

```
FRDGTextureSRVRef FNiagaraGpuComputeDispatchInterface::GetBlackTextureSRV(FRDGBuilder & GraphBuilder,ETextureDimension TextureDimension) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373390)

Комментарий исходника

```
Helper function to return a RDG Texture SRV where the texture contains 0 for all channels.
```

<a id="sym-377767"></a>

## FNiagaraGpuComputeDispatchInterface::GetEmptyTextureUAV

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 157 · prototype

```
FRDGTextureUAVRef FNiagaraGpuComputeDispatchInterface::GetEmptyTextureUAV(FRDGBuilder & GraphBuilder,EPixelFormat Format,ETextureDimension TextureDimension) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373391)

Комментарий исходника

```
Helper function to return a RDG Texture UAV you don't care about the contents of or the results, i.e. to use as a dummy binding.
```

<a id="sym-377768"></a>

## FNiagaraGpuComputeDispatchInterface::GetEmptyBufferUAV

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 160 · prototype

```
FRDGBufferUAVRef FNiagaraGpuComputeDispatchInterface::GetEmptyBufferUAV(FRDGBuilder & GraphBuilder,EPixelFormat Format) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373392)

Комментарий исходника

```
Helper function to return a Buffer UAV you don't care about the contents of or the results, i.e. to use as a dummy binding.
```

<a id="sym-377769"></a>

## FNiagaraGpuComputeDispatchInterface::GetEmptyBufferSRV

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 163 · prototype

```
FRDGBufferSRVRef FNiagaraGpuComputeDispatchInterface::GetEmptyBufferSRV(FRDGBuilder & GraphBuilder,EPixelFormat Format) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373393)

Комментарий исходника

```
Helper function to return a Buffer SRV which will contain 1 element of 0 value, i.e. to use as a dummy binding.
```

<a id="sym-377770"></a>

## FNiagaraGpuComputeDispatchInterface::FlushPendingTicks_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 169 · prototype

```
void FNiagaraGpuComputeDispatchInterface::FlushPendingTicks_GameThread()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377771"></a>

## FNiagaraGpuComputeDispatchInterface::FlushAndWait_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 175 · prototype

```
void FNiagaraGpuComputeDispatchInterface::FlushAndWait_GameThread()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377772"></a>

## FNiagaraGpuComputeDispatchInterface::AddDebugReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 178 · prototype

```
void FNiagaraGpuComputeDispatchInterface::AddDebugReadback(FNiagaraSystemInstanceID InstanceID,TSharedPtr<FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe> DebugInfo,FNiagaraComputeExecutionContext * Context)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377773"></a>

## FNiagaraGpuComputeDispatchInterface::ProcessDebugReadbacks

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 181 · prototype

```
void FNiagaraGpuComputeDispatchInterface::ProcessDebugReadbacks(FRHICommandList & RHICmdList,bool bWaitCompletion)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377774"></a>

## FNiagaraGpuComputeDispatchInterface::GetAsyncGpuTraceHelper

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 183 · prototype

```
FNiagaraAsyncGpuTraceHelper & FNiagaraGpuComputeDispatchInterface::GetAsyncGpuTraceHelper() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-377775"></a>

## FNiagaraGpuComputeDispatchInterface::IsOutsideSceneRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 185 · function

```
bool FNiagaraGpuComputeDispatchInterface::IsOutsideSceneRenderer() const
```

AST · строки 185–185

```
185 Возвращает bIsOutsideSceneRenderer
```

<a id="sym-377776"></a>

## FNiagaraGpuComputeDispatchInterface::IsFirstViewFamily

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 187 · function

```
bool FNiagaraGpuComputeDispatchInterface::IsFirstViewFamily() const
```

AST · строки 187–187

```
187 Возвращает bIsFirstViewFamily
```

<a id="sym-377777"></a>

## FNiagaraGpuComputeDispatchInterface::IsLastViewFamily

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 188 · function

```
bool FNiagaraGpuComputeDispatchInterface::IsLastViewFamily() const
```

AST · строки 188–188

```
188 Возвращает bIsLastViewFamily
```

<a id="sym-377778"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 196 · prototype

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRDGBuilder & GraphBuilder,FRHIBuffer * Buffer,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377782)

Комментарий исходника

```
Notify that a GPU resource was modified that will impact MultiGPU rendering.
bRequiredForSimulation	- When true we require this resource for simulation passes
bRequiredForRendering	- When true we require this resource for rendering passes
```

<a id="sym-377779"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 197 · prototype

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRDGBuilder & GraphBuilder,FRHITexture * Texture,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377783)

<a id="sym-377780"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 200 · prototype

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRHICommandList & RHICmdList,FRHIBuffer * Buffer,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377784)

<a id="sym-377781"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 202 · prototype

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRHICommandList & RHICmdList,FRHITexture * Texture,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

[Разбор связанной реализации](symbols-0378.md#sym-377785)

<a id="sym-377782"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 204 · function

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRDGBuilder & GraphBuilder,FRHIBuffer * Buffer,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-377783"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 205 · function

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRDGBuilder & GraphBuilder,FRHITexture * Texture,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-377784"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 208 · function

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRHICommandList & RHICmdList,FRHIBuffer * Buffer,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-377785"></a>

## FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 210 · function

```
void FNiagaraGpuComputeDispatchInterface::MultiGPUResourceModified(FRHICommandList & RHICmdList,FRHITexture * Texture,bool bRequiredForSimulation,bool bRequiredForRendering) const
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-377786"></a>

## FNiagaraGpuComputeDispatchInterface::GetOnPreInitViewsEvent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 216 · function

```
FOnPreInitViewsEvent & FNiagaraGpuComputeDispatchInterface::GetOnPreInitViewsEvent()
```

Границы Ctags · строки 216–216

```
216 Вызывает check(IsInRenderingThread())
216 Возвращает OnPreInitViewsEvent
```

<a id="sym-377787"></a>

## FNiagaraGpuComputeDispatchInterface::GetOnPreRenderEvent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 221 · function

```
FOnPostPreRenderEvent & FNiagaraGpuComputeDispatchInterface::GetOnPreRenderEvent()
```

Границы Ctags · строки 221–221

```
221 Вызывает check(IsInRenderingThread())
221 Возвращает OnPreRenderEvent
```

<a id="sym-377788"></a>

## FNiagaraGpuComputeDispatchInterface::GetOnPostRenderEvent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuComputeDispatchInterface.h, строка 226 · function

```
FOnPostPreRenderEvent & FNiagaraGpuComputeDispatchInterface::GetOnPostRenderEvent()
```

Границы Ctags · строки 226–226

```
226 Вызывает check(IsInRenderingThread())
226 Возвращает OnPostRenderEvent
```

<a id="sym-377789"></a>

## FNiagaraGpuReadbackManager::FRDGBufferRequest::FRDGBufferRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 25 · function

```
FNiagaraGpuReadbackManager::FRDGBufferRequest::FRDGBufferRequest()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-377790"></a>

## FNiagaraGpuReadbackManager::FRDGBufferRequest::FRDGBufferRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 26 · function

```
FNiagaraGpuReadbackManager::FRDGBufferRequest::FRDGBufferRequest(FRDGBufferRef InBuffer,uint32 InOffset,uint32 InSize)
```

AST · строки 26–26

```
26 Инициализирует — : Buffer(InBuffer), Offset(InOffset), Size(InSize)
26 Пустое тело функции.
```

<a id="sym-377791"></a>

## FNiagaraGpuReadbackManager::FBufferRequest::FBufferRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 35 · function

```
FNiagaraGpuReadbackManager::FBufferRequest::FBufferRequest()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-377792"></a>

## FNiagaraGpuReadbackManager::FBufferRequest::FBufferRequest

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 36 · function

```
FNiagaraGpuReadbackManager::FBufferRequest::FBufferRequest(FRHIBuffer * InBuffer,uint32 InOffset,uint32 InSize)
```

AST · строки 36–36

```
36 Инициализирует — : Buffer(InBuffer), Offset(InOffset), Size(InSize)
36 Пустое тело функции.
```

<a id="sym-377793"></a>

## FNiagaraGpuReadbackManager::FNiagaraGpuReadbackManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 44 · prototype

```
FNiagaraGpuReadbackManager::FNiagaraGpuReadbackManager()
```

[Разбор связанной реализации](symbols-0374.md#sym-373394)

<a id="sym-377794"></a>

## FNiagaraGpuReadbackManager::~FNiagaraGpuReadbackManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 45 · prototype

```
FNiagaraGpuReadbackManager::~FNiagaraGpuReadbackManager()
```

[Разбор связанной реализации](symbols-0374.md#sym-373395)

<a id="sym-377795"></a>

## FNiagaraGpuReadbackManager::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 48 · prototype

```
void FNiagaraGpuReadbackManager::Tick(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373396)

Комментарий исходника

```
Tick call which polls for completed readbacks
```

<a id="sym-377796"></a>

## FNiagaraGpuReadbackManager::TickInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 52 · prototype

```
void FNiagaraGpuReadbackManager::TickInternal(FRHICommandListImmediate & RHICmdList,bool bAssumeGpuIdle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373397)

Комментарий исходника

```
Internal tick impl
```

<a id="sym-377797"></a>

## FNiagaraGpuReadbackManager::WaitCompletion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 56 · prototype

```
void FNiagaraGpuReadbackManager::WaitCompletion(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373398)

Комментарий исходника

```
Wait for all pending readbacks to complete
```

<a id="sym-377798"></a>

## FNiagaraGpuReadbackManager::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 59 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadback(FRDGBuilder & GraphBuilder,FRDGBufferRef Buffer,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373399)

Комментарий исходника

```
Enqueue a readback of a single buffer
```

<a id="sym-377799"></a>

## FNiagaraGpuReadbackManager::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 60 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadback(FRDGBuilder & GraphBuilder,FRDGBufferRef Buffer,uint32 Offset,uint32 NumBytes,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373400)

<a id="sym-377800"></a>

## FNiagaraGpuReadbackManager::EnqueueReadbacks

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 63 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadbacks(FRDGBuilder & GraphBuilder,TConstArrayView<FRDGBufferRef> Buffers,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373402)

Комментарий исходника

```
Enqueue a readback of multiple buffers
```

<a id="sym-377801"></a>

## FNiagaraGpuReadbackManager::EnqueueReadbacks

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 64 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadbacks(FRDGBuilder & GraphBuilder,TConstArrayView<FRDGBufferRequest> BufferRequest,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373404)

<a id="sym-377802"></a>

## FNiagaraGpuReadbackManager::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 68 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadback(FRHICommandList & RHICmdList,FRHIBuffer * Buffer,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373406)

Комментарий исходника

```
-TODO:RDG:Deprecate these calls
UE_DEPRECATED(5.1, "Support for legacy shaders bindings will be removed in a future release, please upgrade your data interface.")
```

<a id="sym-377803"></a>

## FNiagaraGpuReadbackManager::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 70 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadback(FRHICommandList & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 NumBytes,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373407)

Комментарий исходника

```
UE_DEPRECATED(5.1, "Support for legacy shaders bindings will be removed in a future release, please upgrade your data interface.")
```

<a id="sym-377804"></a>

## FNiagaraGpuReadbackManager::EnqueueReadbacks

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 74 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadbacks(FRHICommandList & RHICmdList,TConstArrayView<FRHIBuffer * > Buffers,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373408)

Комментарий исходника

```
-TODO:RDG:Deprecate these calls
UE_DEPRECATED(5.1, "Support for legacy shaders bindings will be removed in a future release, please upgrade your data interface.")
```

<a id="sym-377805"></a>

## FNiagaraGpuReadbackManager::EnqueueReadbacks

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraGpuReadbackManager.h, строка 76 · prototype

```
void FNiagaraGpuReadbackManager::EnqueueReadbacks(FRHICommandList & RHICmdList,TConstArrayView<FBufferRequest> BufferRequest,FCompletionCallback Callback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373409)

Комментарий исходника

```
UE_DEPRECATED(5.1, "Support for legacy shaders bindings will be removed in a future release, please upgrade your data interface.")
```

<a id="sym-377806"></a>

## UNiagaraLightRendererProperties::UNiagaraLightRendererProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 21 · prototype

```
UNiagaraLightRendererProperties::UNiagaraLightRendererProperties()
```

[Разбор связанной реализации](symbols-0374.md#sym-373462)

<a id="sym-377807"></a>

## UNiagaraLightRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 24 · prototype

```
void UNiagaraLightRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0374.md#sym-373463)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377808"></a>

## UNiagaraLightRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 25 · prototype

```
void UNiagaraLightRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0374.md#sym-373464)

<a id="sym-377809"></a>

## UNiagaraLightRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 27 · prototype

```
void UNiagaraLightRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373465)

<a id="sym-377810"></a>

## UNiagaraLightRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 31 · prototype

```
void UNiagaraLightRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0374.md#sym-373466)

<a id="sym-377811"></a>

## UNiagaraLightRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 34 · prototype

```
FNiagaraRenderer * UNiagaraLightRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0374.md#sym-373467)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-377812"></a>

## UNiagaraLightRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 35 · prototype

```
class:FNiagaraBoundsCalculator * UNiagaraLightRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0374.md#sym-373473)

<a id="sym-377813"></a>

## UNiagaraLightRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 36 · prototype

```
void UNiagaraLightRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373474)

<a id="sym-377814"></a>

## UNiagaraLightRendererProperties::IsSimTargetSupported

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 37 · function

```
bool UNiagaraLightRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

AST · строки 37–37

```
37 Возвращает InSimTarget == ENiagaraSimTarget::CPUSim || SourceMode == ENiagaraRendererSourceDataMode::Emitter
```

<a id="sym-377815"></a>

## UNiagaraLightRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 39 · prototype

```
TArray<FNiagaraVariable> UNiagaraLightRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373481)

<a id="sym-377816"></a>

## UNiagaraLightRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 40 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraLightRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0374.md#sym-373482)

<a id="sym-377817"></a>

## UNiagaraLightRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 41 · prototype

```
void UNiagaraLightRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373483)

<a id="sym-377818"></a>

## UNiagaraLightRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 42 · prototype

```
void UNiagaraLightRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FText> & OutErrors,TArray<FText> & OutWarnings,TArray<FText> & OutInfo) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373484)

<a id="sym-377819"></a>

## UNiagaraLightRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 44 · prototype

```
void UNiagaraLightRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0374.md#sym-373479)

<a id="sym-377820"></a>

## UNiagaraLightRendererProperties::GetCurrentSourceMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 45 · function

```
ENiagaraRendererSourceDataMode UNiagaraLightRendererProperties::GetCurrentSourceMode() const
```

AST · строки 45–45

```
45 Возвращает SourceMode
```

<a id="sym-377821"></a>

## UNiagaraLightRendererProperties::PopulateRequiredBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 46 · prototype

```
bool UNiagaraLightRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0374.md#sym-373480)

<a id="sym-377822"></a>

## UNiagaraLightRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 47 · prototype

```
void UNiagaraLightRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0374.md#sym-373475)

<a id="sym-377823"></a>

## UNiagaraLightRendererProperties::SupportsDebugDraw

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 49 · function

```
bool UNiagaraLightRendererProperties::SupportsDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-377824"></a>

## UNiagaraLightRendererProperties::GetDefaultColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 53 · prototype

```
FLinearColor UNiagaraLightRendererProperties::GetDefaultColor()
```

[Разбор связанной реализации](symbols-0374.md#sym-373476)

<a id="sym-377825"></a>

## UNiagaraLightRendererProperties::GetDefaultRadius

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 54 · prototype

```
float UNiagaraLightRendererProperties::GetDefaultRadius()
```

[Разбор связанной реализации](symbols-0374.md#sym-373477)

<a id="sym-377826"></a>

## UNiagaraLightRendererProperties::GetDefaultVolumetricScattering

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraLightRendererProperties.h, строка 55 · prototype

```
float UNiagaraLightRendererProperties::GetDefaultVolumetricScattering()
```

[Разбор связанной реализации](symbols-0374.md#sym-373478)

<a id="sym-377827"></a>

## FNiagaraMeshRendererMeshPropertiesBase::IsNearlyEqual

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererMeshProperties.h, строка 93 · function

```
bool FNiagaraMeshRendererMeshPropertiesBase::IsNearlyEqual(const FNiagaraMeshRendererMeshPropertiesBase & Rhs,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 93–101

```
95 Возвращает Mesh == Rhs.Mesh && Scale.Equals(Rhs.Scale, Tolerance) && Rotation.Equals(Rhs.Rotation, Tolerance) && PivotOffset.Equals(Rhs.PivotOffset, Tolerance) && PivotOffsetSpace == Rhs.PivotOffsetSpace
```

<a id="sym-377828"></a>

## FNiagaraMeshRendererMeshPropertiesBase::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererMeshProperties.h, строка 103 · function

```
bool FNiagaraMeshRendererMeshPropertiesBase::operator ==(const FNiagaraMeshRendererMeshPropertiesBase & Rhs) const
```

Возвращает результат IsNearlyEqual с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает IsNearlyEqual(Rhs)
```

<a id="sym-377829"></a>

## FNiagaraMeshRendererMeshProperties::FNiagaraMeshRendererMeshProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererMeshProperties.h, строка 114 · prototype

```
FNiagaraMeshRendererMeshProperties::FNiagaraMeshRendererMeshProperties()
```

[Разбор связанной реализации](symbols-0374.md#sym-373506)

<a id="sym-377830"></a>

## FNiagaraMeshRendererMeshProperties::ResolveRenderableMesh

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererMeshProperties.h, строка 160 · prototype

```
FNiagaraRenderableMeshPtr FNiagaraMeshRendererMeshProperties::ResolveRenderableMesh(const FNiagaraEmitterInstance * EmitterInstance) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373508)

Комментарий исходника

```
Resolve renderable mesh.
```

<a id="sym-377831"></a>

## FNiagaraMeshRendererMeshProperties::HasValidRenderableMesh

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererMeshProperties.h, строка 163 · prototype

```
bool FNiagaraMeshRendererMeshProperties::HasValidRenderableMesh() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373507)

Комментарий исходника

```
Is the renderable mesh potentially valid or not.
```

<a id="sym-377832"></a>

## FNiagaraMeshMaterialOverride::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 62 · prototype

```
FNiagaraMeshMaterialOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-377833"></a>

## FNiagaraMeshMaterialOverride::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 67 · prototype

```
bool FNiagaraMeshMaterialOverride::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0374.md#sym-373505)

Комментарий исходника

```
Used to upgrade a serialized FNiagaraParameterStore property to our own struct
```

<a id="sym-377834"></a>

## FNiagaraMeshMaterialOverride::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 77 · function

```
bool FNiagaraMeshMaterialOverride::operator ==(const FNiagaraMeshMaterialOverride & Other) const
```

AST · строки 77–80

```
79 Возвращает UserParamBinding == Other.UserParamBinding && ExplicitMat == Other.ExplicitMat
```

<a id="sym-377835"></a>

## UNiagaraMeshRendererProperties::UNiagaraMeshRendererProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 131 · prototype

```
UNiagaraMeshRendererProperties::UNiagaraMeshRendererProperties()
```

[Разбор связанной реализации](symbols-0374.md#sym-373509)

<a id="sym-377836"></a>

## UNiagaraMeshRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 134 · prototype

```
void UNiagaraMeshRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0374.md#sym-373539)

Комментарий исходника

```
UObject Interface
```

<a id="sym-377837"></a>

## UNiagaraMeshRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 135 · prototype

```
void UNiagaraMeshRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0374.md#sym-373512)

<a id="sym-377838"></a>

## UNiagaraMeshRendererProperties::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 136 · prototype

```
void UNiagaraMeshRendererProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373513)

<a id="sym-377839"></a>

## UNiagaraMeshRendererProperties::GetResourceSizeEx

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 137 · prototype

```
void UNiagaraMeshRendererProperties::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0374.md#sym-373514)

<a id="sym-377840"></a>

## UNiagaraMeshRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 139 · prototype

```
void UNiagaraMeshRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373546)

<a id="sym-377841"></a>

## UNiagaraMeshRendererProperties::RenameVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 140 · prototype

```
void UNiagaraMeshRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373547)

<a id="sym-377842"></a>

## UNiagaraMeshRendererProperties::RemoveVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 141 · prototype

```
void UNiagaraMeshRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373548)

<a id="sym-377843"></a>

## UNiagaraMeshRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 145 · prototype

```
void UNiagaraMeshRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0374.md#sym-373515)

<a id="sym-377844"></a>

## UNiagaraMeshRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 148 · prototype

```
FNiagaraRenderer * UNiagaraMeshRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0374.md#sym-373510)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-377845"></a>

## UNiagaraMeshRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 149 · prototype

```
class:FNiagaraBoundsCalculator * UNiagaraMeshRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0374.md#sym-373511)

<a id="sym-377846"></a>

## UNiagaraMeshRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 150 · prototype

```
void UNiagaraMeshRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373531)

<a id="sym-377847"></a>

## UNiagaraMeshRendererProperties::GetUsedMeshes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 151 · prototype

```
void UNiagaraMeshRendererProperties::GetUsedMeshes(const FNiagaraEmitterInstance * InEmitter,TArray<UObject * > & OutMeshes) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373533)

<a id="sym-377848"></a>

## UNiagaraMeshRendererProperties::GetStreamingMeshInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 152 · prototype

```
void UNiagaraMeshRendererProperties::GetStreamingMeshInfo(const FBoxSphereBounds & OwnerBounds,const FNiagaraEmitterInstance * InEmitter,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373536)

<a id="sym-377849"></a>

## UNiagaraMeshRendererProperties::GetVertexFactoryType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 153 · prototype

```
const FVertexFactoryType * UNiagaraMeshRendererProperties::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373530)

<a id="sym-377850"></a>

## UNiagaraMeshRendererProperties::IsSimTargetSupported

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 154 · function

```
bool UNiagaraMeshRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-377851"></a>

## UNiagaraMeshRendererProperties::PopulateRequiredBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 155 · prototype

```
bool UNiagaraMeshRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0374.md#sym-373538)

<a id="sym-377852"></a>

## UNiagaraMeshRendererProperties::CollectPSOPrecacheData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 156 · prototype

```
void UNiagaraMeshRendererProperties::CollectPSOPrecacheData(const FNiagaraEmitterInstance * InEmitter,FPSOPrecacheParamsList & OutParams) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373534)

<a id="sym-377853"></a>

## UNiagaraMeshRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 159 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraMeshRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0374.md#sym-373540)

<a id="sym-377854"></a>

## UNiagaraMeshRendererProperties::GetAdditionalVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 160 · prototype

```
void UNiagaraMeshRendererProperties::GetAdditionalVariables(TArray<FNiagaraVariableBase> & OutArray) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373541)

<a id="sym-377855"></a>

## UNiagaraMeshRendererProperties::GetRendererWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 161 · prototype

```
void UNiagaraMeshRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373542)

<a id="sym-377856"></a>

## UNiagaraMeshRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 162 · prototype

```
void UNiagaraMeshRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373543)

<a id="sym-377857"></a>

## UNiagaraMeshRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 163 · prototype

```
void UNiagaraMeshRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373544)

<a id="sym-377858"></a>

## UNiagaraMeshRendererProperties::GetRendererMaterialUsageFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 164 · prototype

```
void UNiagaraMeshRendererProperties::GetRendererMaterialUsageFeedback(TArray<FNiagaraRendererFeedback> & OutFeedback) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373545)

<a id="sym-377859"></a>

## UNiagaraMeshRendererProperties::CheckMaterialUsage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 165 · prototype

```
void UNiagaraMeshRendererProperties::CheckMaterialUsage()
```

[Разбор связанной реализации](symbols-0374.md#sym-373549)

<a id="sym-377860"></a>

## UNiagaraMeshRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 166 · prototype

```
TArray<FNiagaraVariable> UNiagaraMeshRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373537)

<a id="sym-377861"></a>

## UNiagaraMeshRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 168 · prototype

```
void UNiagaraMeshRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0374.md#sym-373519)

<a id="sym-377862"></a>

## UNiagaraMeshRendererProperties::OnMeshChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 172 · prototype

```
void UNiagaraMeshRendererProperties::OnMeshChanged()
```

[Разбор связанной реализации](symbols-0374.md#sym-373521)

Комментарий исходника

```
Old function should not be called by user code but is in some instances
```

<a id="sym-377863"></a>

## UNiagaraMeshRendererProperties::OnMeshChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 174 · prototype

```
void UNiagaraMeshRendererProperties::OnMeshChanged(UObject * MeshObject)
```

[Разбор связанной реализации](symbols-0374.md#sym-373522)

Комментарий исходника

```
Internal API call for handling mesh changes (reimport / modification / etc)
```

<a id="sym-377864"></a>

## UNiagaraMeshRendererProperties::RemoveMeshChangedHandlers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 176 · prototype

```
void UNiagaraMeshRendererProperties::RemoveMeshChangedHandlers()
```

[Разбор связанной реализации](symbols-0374.md#sym-373523)

Комментарий исходника

```
Internal API to remove all of the mesh changed handlers
```

<a id="sym-377865"></a>

## UNiagaraMeshRendererProperties::UpdateMICs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 179 · prototype

```
void UNiagaraMeshRendererProperties::UpdateMICs()
```

[Разбор связанной реализации](symbols-0374.md#sym-373524)

<a id="sym-377866"></a>

## UNiagaraMeshRendererProperties::GetCurrentSourceMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 181 · function

```
ENiagaraRendererSourceDataMode UNiagaraMeshRendererProperties::GetCurrentSourceMode() const
```

AST · строки 181–181

```
181 Возвращает SourceMode
```

<a id="sym-377867"></a>

## UNiagaraMeshRendererProperties::ApplyMaterialOverrides

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 184 · prototype

```
void UNiagaraMeshRendererProperties::ApplyMaterialOverrides(const FNiagaraEmitterInstance * EmitterInstance,TArray<UMaterialInterface * > & InOutMaterials) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373526)

<a id="sym-377868"></a>

## UNiagaraMeshRendererProperties::ForEachMesh

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 187 · prototype

```
void UNiagaraMeshRendererProperties::ForEachMesh(FNiagaraSystemInstance * SystemInstance,TFunction<void (int32)> NumMeshesDelegate,TFunction<void (const FNiagaraMeshRendererMeshProperties &)> IterateDelegate) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373528)

Комментарий исходника

```
INiagaraRenderableMeshArrayInterface BEGIN
```

<a id="sym-377869"></a>

## UNiagaraMeshRendererProperties::GetMeshArrayInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 190 · prototype

```
const INiagaraRenderableMeshArrayInterface * UNiagaraMeshRendererProperties::GetMeshArrayInterface(const FNiagaraEmitterInstance * EmitterInstance) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373529)

<a id="sym-377870"></a>

## UNiagaraMeshRendererProperties::InitBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 437 · prototype

```
void UNiagaraMeshRendererProperties::InitBindings()
```

[Разбор связанной реализации](symbols-0374.md#sym-373516)

<a id="sym-377871"></a>

## UNiagaraMeshRendererProperties::SetPreviousBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 438 · prototype

```
void UNiagaraMeshRendererProperties::SetPreviousBindings(const FVersionedNiagaraEmitterBase & SrcEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0374.md#sym-373517)

<a id="sym-377872"></a>

## UNiagaraMeshRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 439 · prototype

```
void UNiagaraMeshRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0374.md#sym-373518)

<a id="sym-377873"></a>

## UNiagaraMeshRendererProperties::NeedsMIDsForMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 440 · function

```
bool UNiagaraMeshRendererProperties::NeedsMIDsForMaterials() const
```

Возвращает результат MaterialParameters.HasAnyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает MaterialParameters.HasAnyBindings()
```

<a id="sym-377874"></a>

## UNiagaraMeshRendererProperties::ChangeRequiresMeshListRebuild

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 442 · prototype

```
bool UNiagaraMeshRendererProperties::ChangeRequiresMeshListRebuild(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0374.md#sym-373550)

<a id="sym-377875"></a>

## UNiagaraMeshRendererProperties::RebuildMeshList

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 443 · prototype

```
void UNiagaraMeshRendererProperties::RebuildMeshList()
```

[Разбор связанной реализации](symbols-0374.md#sym-373551)

<a id="sym-377876"></a>

## UNiagaraMeshRendererProperties::GetBoundAttribute

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMeshRendererProperties.h, строка 445 · prototype

```
FNiagaraVariable UNiagaraMeshRendererProperties::GetBoundAttribute(const FNiagaraVariableAttributeBinding * Binding) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373553)

<a id="sym-377877"></a>

## UNiagaraMessageDataBase::UNiagaraMessageDataBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageDataBase.h, строка 14 · prototype

```
UNiagaraMessageDataBase::UNiagaraMessageDataBase()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-377878"></a>

## UNiagaraMessageDataBase::GetAllowDismissal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageDataBase.h, строка 16 · function

```
bool UNiagaraMessageDataBase::GetAllowDismissal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-377879"></a>

## UNiagaraMessageDataBase::Equals

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageDataBase.h, строка 19 · prototype

```
bool UNiagaraMessageDataBase::Equals(const UNiagaraMessageDataBase * Other) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373554)

<a id="sym-377880"></a>

## FNiagaraMessageStore::GetMessages

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 15 · prototype

```
const TMap<FGuid,TObjectPtr<UNiagaraMessageDataBase>> & FNiagaraMessageStore::GetMessages() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373555)

<a id="sym-377881"></a>

## FNiagaraMessageStore::SetMessages

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 16 · prototype

```
void FNiagaraMessageStore::SetMessages(const TMap<FGuid,TObjectPtr<UNiagaraMessageDataBase>> & InMessageKeyToMessageMap)
```

[Разбор связанной реализации](symbols-0374.md#sym-373556)

<a id="sym-377882"></a>

## FNiagaraMessageStore::AddMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 17 · prototype

```
void FNiagaraMessageStore::AddMessage(const FGuid & MessageKey,UNiagaraMessageDataBase * NewMessage)
```

[Разбор связанной реализации](symbols-0374.md#sym-373557)

<a id="sym-377883"></a>

## FNiagaraMessageStore::RemoveMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 18 · prototype

```
void FNiagaraMessageStore::RemoveMessage(const FGuid & MessageKey)
```

[Разбор связанной реализации](symbols-0374.md#sym-373558)

<a id="sym-377884"></a>

## FNiagaraMessageStore::DismissMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 19 · prototype

```
void FNiagaraMessageStore::DismissMessage(const FGuid & MessageKey)
```

[Разбор связанной реализации](symbols-0374.md#sym-373559)

<a id="sym-377885"></a>

## FNiagaraMessageStore::IsMessageDismissed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 20 · prototype

```
bool FNiagaraMessageStore::IsMessageDismissed(const FGuid & MessageKey)
```

[Разбор связанной реализации](symbols-0374.md#sym-373560)

<a id="sym-377886"></a>

## FNiagaraMessageStore::HasDismissedMessages

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 21 · prototype

```
bool FNiagaraMessageStore::HasDismissedMessages() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373561)

<a id="sym-377887"></a>

## FNiagaraMessageStore::ClearDismissedMessages

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 22 · prototype

```
void FNiagaraMessageStore::ClearDismissedMessages()
```

[Разбор связанной реализации](symbols-0374.md#sym-373562)

<a id="sym-377888"></a>

## FNiagaraMessageSourceAndStore::FNiagaraMessageSourceAndStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 38 · prototype

```
FNiagaraMessageSourceAndStore::FNiagaraMessageSourceAndStore(UObject & InSource,FNiagaraMessageStore & InStore)
```

[Разбор связанной реализации](symbols-0374.md#sym-373563)

<a id="sym-377889"></a>

## FNiagaraMessageSourceAndStore::GetSource

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 40 · prototype

```
UObject * FNiagaraMessageSourceAndStore::GetSource() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373564)

<a id="sym-377890"></a>

## FNiagaraMessageSourceAndStore::GetStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraMessageStore.h, строка 42 · prototype

```
FNiagaraMessageStore * FNiagaraMessageSourceAndStore::GetStore() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373565)

<a id="sym-377891"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 45 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams(int32,FScriptCompiler,const FNiagaraCompileRequestDataBase *,const FNiagaraCompileRequestDuplicateDataBase *,const FNiagaraCompileOptions &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FScriptCompiler,const FNiagaraCompileRequestDataBase *,const FNiagaraCompileRequestDuplicateDataBase *,const FNiagaraCompileOptions &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-377892"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 46 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedPtr<FNiagaraVMExecutableData>,FCheckCompilationResult,int32,bool,FNiagaraScriptCompileMetrics &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FNiagaraVMExecutableData>,FCheckCompilationResult,int32,bool,FNiagaraScriptCompileMetrics &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-377893"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 47 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_TwoParams(CompileRequestPtr,FOnPrecompile,UObject *,FGuid)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (CompileRequestPtr,FOnPrecompile,UObject *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-377894"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_FiveParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 48 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_FiveParams(CompileRequestDuplicatePtr,FOnPrecompileDuplicate,const FNiagaraCompileRequestDataBase *,UNiagaraSystem *,UNiagaraEmitter *,UNiagaraScript *,FGuid)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (CompileRequestDuplicatePtr,FOnPrecompileDuplicate,const FNiagaraCompileRequestDataBase *,UNiagaraSystem *,UNiagaraEmitter *,UNiagaraScript *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-377895"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 49 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_TwoParams(GraphCachedDataPtr,FOnCacheGraphTraversal,const UObject *,FGuid)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (GraphCachedDataPtr,FOnCacheGraphTraversal,const UObject *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-377896"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 51 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_ThreeParams(FNiagaraCompilationTaskHandle,FOnRequestCompileSystem,UNiagaraSystem *,bool,const ITargetPlatform *)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FNiagaraCompilationTaskHandle,FOnRequestCompileSystem,UNiagaraSystem *,bool,const ITargetPlatform *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-377897"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal_FourParams

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 52 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal_FourParams(bool,FOnPollSystemCompile,FNiagaraCompilationTaskHandle,FNiagaraSystemAsyncCompileResults &,bool,bool)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnPollSystemCompile,FNiagaraCompilationTaskHandle,FNiagaraSystemAsyncCompileResults &,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-377898"></a>

## INiagaraModule::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 53 · prototype

```
INiagaraModule::DECLARE_DELEGATE_OneParam(FOnAbortSystemCompile,FNiagaraCompilationTaskHandle)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAbortSystemCompile,FNiagaraCompilationTaskHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-377899"></a>

## INiagaraModule::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 56 · prototype

```
INiagaraModule::DECLARE_DELEGATE_RetVal(void,FOnProcessQueue)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FOnProcessQueue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-377900"></a>

## INiagaraModule::StartupModule

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 59 · prototype

```
void INiagaraModule::StartupModule()
```

[Разбор связанной реализации](symbols-0374.md#sym-373570)

<a id="sym-377901"></a>

## INiagaraModule::ShutdownModule

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 60 · prototype

```
void INiagaraModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0374.md#sym-373585)

<a id="sym-377902"></a>

## INiagaraModule::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 63 · prototype

```
INiagaraModule & INiagaraModule::Get()
```

[Разбор связанной реализации](symbols-0374.md#sym-373586)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-377903"></a>

## INiagaraModule::ShutdownRenderingResources

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 65 · prototype

```
void INiagaraModule::ShutdownRenderingResources()
```

[Разбор связанной реализации](symbols-0374.md#sym-373584)

<a id="sym-377904"></a>

## INiagaraModule::OnPostEngineInit

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 67 · prototype

```
void INiagaraModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0374.md#sym-373573)

<a id="sym-377905"></a>

## INiagaraModule::OnPreExit

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 68 · prototype

```
void INiagaraModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0374.md#sym-373575)

<a id="sym-377906"></a>

## INiagaraModule::OnWorldTickStart

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 70 · prototype

```
void INiagaraModule::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0374.md#sym-373577)

<a id="sym-377907"></a>

## INiagaraModule::OnBeginFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 71 · prototype

```
void INiagaraModule::OnBeginFrame()
```

[Разбор связанной реализации](symbols-0374.md#sym-373582)

<a id="sym-377908"></a>

## INiagaraModule::OnPostGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 72 · prototype

```
void INiagaraModule::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-0374.md#sym-373581)

<a id="sym-377909"></a>

## INiagaraModule::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 73 · prototype

```
void INiagaraModule::OnWorldBeginTearDown(UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373583)

<a id="sym-377910"></a>

## INiagaraModule::SetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 75 · prototype

```
FDelegateHandle INiagaraModule::SetOnProcessShaderCompilationQueue(FOnProcessQueue InOnProcessQueue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373640)

<a id="sym-377911"></a>

## INiagaraModule::ResetOnProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 76 · prototype

```
void INiagaraModule::ResetOnProcessShaderCompilationQueue(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373641)

<a id="sym-377912"></a>

## INiagaraModule::ProcessShaderCompilationQueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 77 · prototype

```
void INiagaraModule::ProcessShaderCompilationQueue()
```

[Разбор связанной реализации](symbols-0374.md#sym-373642)

<a id="sym-377913"></a>

## INiagaraModule::GetDebuggerClient

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 80 · function

```
FNiagaraDebuggerClient * INiagaraModule::GetDebuggerClient()
```

Возвращает результат DebuggerClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает DebuggerClient.Get()
```

<a id="sym-377914"></a>

## INiagaraModule::GetMergeManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 84 · prototype

```
const INiagaraMergeManager & INiagaraModule::GetMergeManager() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373587)

<a id="sym-377915"></a>

## INiagaraModule::RegisterMergeManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 86 · prototype

```
void INiagaraModule::RegisterMergeManager(TSharedRef<INiagaraMergeManager> InMergeManager)
```

[Разбор связанной реализации](symbols-0374.md#sym-373588)

<a id="sym-377916"></a>

## INiagaraModule::UnregisterMergeManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 88 · prototype

```
void INiagaraModule::UnregisterMergeManager(TSharedRef<INiagaraMergeManager> InMergeManager)
```

[Разбор связанной реализации](symbols-0374.md#sym-373589)

<a id="sym-377917"></a>

## INiagaraModule::GetEditorOnlyDataUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 90 · prototype

```
const INiagaraEditorOnlyDataUtilities & INiagaraModule::GetEditorOnlyDataUtilities() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373590)

<a id="sym-377918"></a>

## INiagaraModule::RegisterEditorOnlyDataUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 91 · prototype

```
void INiagaraModule::RegisterEditorOnlyDataUtilities(TSharedRef<INiagaraEditorOnlyDataUtilities> InEditorOnlyDataUtilities)
```

[Разбор связанной реализации](symbols-0374.md#sym-373591)

<a id="sym-377919"></a>

## INiagaraModule::UnregisterEditorOnlyDataUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 92 · prototype

```
void INiagaraModule::UnregisterEditorOnlyDataUtilities(TSharedRef<INiagaraEditorOnlyDataUtilities> InEditorOnlyDataUtilities)
```

[Разбор связанной реализации](symbols-0374.md#sym-373592)

<a id="sym-377920"></a>

## INiagaraModule::GetVerseReflectionUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 94 · prototype

```
const INiagaraVerseReflectionUtilities * INiagaraModule::GetVerseReflectionUtilities() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373593)

<a id="sym-377921"></a>

## INiagaraModule::RegisterVerseReflectionUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 95 · prototype

```
void INiagaraModule::RegisterVerseReflectionUtilities(TSharedRef<INiagaraVerseReflectionUtilities> InUtilities)
```

[Разбор связанной реализации](symbols-0374.md#sym-373594)

<a id="sym-377922"></a>

## INiagaraModule::UnregisterVerseReflectionUtilities

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 96 · prototype

```
void INiagaraModule::UnregisterVerseReflectionUtilities(TSharedRef<INiagaraVerseReflectionUtilities> InUtilities)
```

[Разбор связанной реализации](symbols-0374.md#sym-373595)

<a id="sym-377923"></a>

## INiagaraModule::StartScriptCompileJob

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 98 · prototype

```
int32 INiagaraModule::StartScriptCompileJob(const FNiagaraCompileRequestDataBase * InCompileData,const FNiagaraCompileRequestDuplicateDataBase * InCompileDuplicateData,const FNiagaraCompileOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-0374.md#sym-373596)

<a id="sym-377924"></a>

## INiagaraModule::GetCompileJobResult

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 99 · prototype

```
TSharedPtr<FNiagaraVMExecutableData> INiagaraModule::GetCompileJobResult(int32 JobID,bool bWait,FNiagaraScriptCompileMetrics & Metrics)
```

[Разбор связанной реализации](symbols-0374.md#sym-373597)

<a id="sym-377925"></a>

## INiagaraModule::RegisterScriptCompiler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 101 · prototype

```
FDelegateHandle INiagaraModule::RegisterScriptCompiler(FScriptCompiler ScriptCompiler)
```

[Разбор связанной реализации](symbols-0374.md#sym-373598)

<a id="sym-377926"></a>

## INiagaraModule::UnregisterScriptCompiler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 102 · prototype

```
void INiagaraModule::UnregisterScriptCompiler(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373599)

<a id="sym-377927"></a>

## INiagaraModule::RegisterCompileResultDelegate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 104 · prototype

```
FDelegateHandle INiagaraModule::RegisterCompileResultDelegate(FCheckCompilationResult ResultDelegate)
```

[Разбор связанной реализации](symbols-0374.md#sym-373600)

<a id="sym-377928"></a>

## INiagaraModule::UnregisterCompileResultDelegate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 105 · prototype

```
void INiagaraModule::UnregisterCompileResultDelegate(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373601)

<a id="sym-377929"></a>

## INiagaraModule::Precompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 107 · prototype

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> INiagaraModule::Precompile(UObject * InObj,FGuid Version)
```

[Разбор связанной реализации](symbols-0374.md#sym-373602)

<a id="sym-377930"></a>

## INiagaraModule::PrecompileDuplicate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 108 · prototype

```
TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> INiagaraModule::PrecompileDuplicate(const FNiagaraCompileRequestDataBase * OwningSystemRequestData,UNiagaraSystem * OwningSystem,UNiagaraEmitter * OwningEmitter,UNiagaraScript * TargetScript,FGuid TargetVersion)
```

[Разбор связанной реализации](symbols-0374.md#sym-373603)

<a id="sym-377931"></a>

## INiagaraModule::RegisterPrecompiler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 114 · prototype

```
FDelegateHandle INiagaraModule::RegisterPrecompiler(FOnPrecompile PreCompiler)
```

[Разбор связанной реализации](symbols-0374.md#sym-373605)

<a id="sym-377932"></a>

## INiagaraModule::UnregisterPrecompiler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 115 · prototype

```
void INiagaraModule::UnregisterPrecompiler(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373606)

<a id="sym-377933"></a>

## INiagaraModule::RegisterPrecompileDuplicator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 116 · prototype

```
FDelegateHandle INiagaraModule::RegisterPrecompileDuplicator(FOnPrecompileDuplicate PreCompileDuplicator)
```

[Разбор связанной реализации](symbols-0374.md#sym-373607)

<a id="sym-377934"></a>

## INiagaraModule::UnregisterPrecompileDuplicator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 117 · prototype

```
void INiagaraModule::UnregisterPrecompileDuplicator(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373608)

<a id="sym-377935"></a>

## INiagaraModule::CacheGraphTraversal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 119 · prototype

```
TSharedPtr<FNiagaraGraphCachedDataBase,ESPMode::ThreadSafe> INiagaraModule::CacheGraphTraversal(const UObject * InObj,FGuid Version)
```

[Разбор связанной реализации](symbols-0374.md#sym-373604)

<a id="sym-377936"></a>

## INiagaraModule::RegisterGraphTraversalCacher

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 120 · prototype

```
FDelegateHandle INiagaraModule::RegisterGraphTraversalCacher(FOnCacheGraphTraversal PreCompiler)
```

[Разбор связанной реализации](symbols-0374.md#sym-373609)

<a id="sym-377937"></a>

## INiagaraModule::UnregisterGraphTraversalCacher

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 121 · prototype

```
void INiagaraModule::UnregisterGraphTraversalCacher(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373610)

<a id="sym-377938"></a>

## INiagaraModule::RequestCompileSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 123 · prototype

```
FNiagaraCompilationTaskHandle INiagaraModule::RequestCompileSystem(UNiagaraSystem * System,bool bForce,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0374.md#sym-373611)

<a id="sym-377939"></a>

## INiagaraModule::RegisterRequestCompileSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 124 · prototype

```
FDelegateHandle INiagaraModule::RegisterRequestCompileSystem(FOnRequestCompileSystem RequestCompileSystemCallback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373612)

<a id="sym-377940"></a>

## INiagaraModule::UnregisterRequestCompileSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 125 · prototype

```
void INiagaraModule::UnregisterRequestCompileSystem(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373613)

<a id="sym-377941"></a>

## INiagaraModule::PollSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 127 · prototype

```
bool INiagaraModule::PollSystemCompile(FNiagaraCompilationTaskHandle,FNiagaraSystemAsyncCompileResults &,bool,bool)
```

[Разбор связанной реализации](symbols-0374.md#sym-373614)

<a id="sym-377942"></a>

## INiagaraModule::RegisterPollSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 128 · prototype

```
FDelegateHandle INiagaraModule::RegisterPollSystemCompile(FOnPollSystemCompile PollSystemCompileCallback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373615)

<a id="sym-377943"></a>

## INiagaraModule::UnregisterPollSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 129 · prototype

```
void INiagaraModule::UnregisterPollSystemCompile(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373616)

<a id="sym-377944"></a>

## INiagaraModule::AbortSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 131 · prototype

```
void INiagaraModule::AbortSystemCompile(FNiagaraCompilationTaskHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373617)

<a id="sym-377945"></a>

## INiagaraModule::RegisterAbortSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 132 · prototype

```
FDelegateHandle INiagaraModule::RegisterAbortSystemCompile(FOnAbortSystemCompile AbortSystemCompileCallback)
```

[Разбор связанной реализации](symbols-0374.md#sym-373618)

<a id="sym-377946"></a>

## INiagaraModule::UnregisterAbortSystemCompile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 133 · prototype

```
void INiagaraModule::UnregisterAbortSystemCompile(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0374.md#sym-373619)

<a id="sym-377947"></a>

## INiagaraModule::OnAssetLoaded

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 135 · prototype

```
void INiagaraModule::OnAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-0374.md#sym-373620)

<a id="sym-377948"></a>

## INiagaraModule::RequestRefreshDataChannels

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 138 · function

```
void INiagaraModule::RequestRefreshDataChannels()
```

Выполняет присваивание bDataChannelRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bDataChannelRefreshRequested значение true
```

<a id="sym-377949"></a>

## INiagaraModule::RefreshDataChannels

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 139 · prototype

```
void INiagaraModule::RefreshDataChannels()
```

[Разбор связанной реализации](symbols-0374.md#sym-373578)

<a id="sym-377950"></a>

## INiagaraModule::GetInternalAssetTagDefinitions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 142 · prototype

```
const TArray<const FNiagaraAssetTagDefinition * > & INiagaraModule::GetInternalAssetTagDefinitions() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373580)

<a id="sym-377951"></a>

## INiagaraModule::RegisterInternalAssetTagDefinitions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 144 · prototype

```
void INiagaraModule::RegisterInternalAssetTagDefinitions()
```

[Разбор связанной реализации](symbols-0374.md#sym-373662)

<a id="sym-377952"></a>

## INiagaraModule::GeneratePerfBaselines

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 147 · prototype

```
void INiagaraModule::GeneratePerfBaselines(TArray<UNiagaraEffectType * > & BaselinesToGenerate)
```

[Разбор связанной реализации](symbols-0374.md#sym-373663)

<a id="sym-377953"></a>

## INiagaraModule::ToggleStatPerfBaselines

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 149 · prototype

```
bool INiagaraModule::ToggleStatPerfBaselines(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-377954"></a>

## INiagaraModule::RenderStatPerfBaselines

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 150 · prototype

```
int32 INiagaraModule::RenderStatPerfBaselines(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-377955"></a>

## INiagaraModule::UseGlobalFXBudget

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 153 · function

```
bool INiagaraModule::UseGlobalFXBudget()
```

AST · строки 153–153

```
153 Возвращает bUseGlobalFXBudget
```

<a id="sym-377956"></a>

## INiagaraModule::OnUseGlobalFXBudgetChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 154 · prototype

```
void INiagaraModule::OnUseGlobalFXBudgetChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-0374.md#sym-373567)

<a id="sym-377957"></a>

## INiagaraModule::DataChannelsEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 156 · function

```
bool INiagaraModule::DataChannelsEnabled()
```

AST · строки 156–156

```
156 Возвращает bDataChannelsEnabled
```

<a id="sym-377958"></a>

## INiagaraModule::OnDataChannelsEnabledChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 157 · prototype

```
void INiagaraModule::OnDataChannelsEnabledChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-0374.md#sym-373568)

<a id="sym-377959"></a>

## INiagaraModule::GetGlobalSpawnCountScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 159 · function

```
float INiagaraModule::GetGlobalSpawnCountScale()
```

AST · строки 159–159

```
159 Возвращает EngineGlobalSpawnCountScale
```

<a id="sym-377960"></a>

## INiagaraModule::GetGlobalSystemCountScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 160 · function

```
float INiagaraModule::GetGlobalSystemCountScale()
```

AST · строки 160–160

```
160 Возвращает EngineGlobalSystemCountScale
```

<a id="sym-377961"></a>

## INiagaraModule::GetVar_Engine_WorldDeltaTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 165 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_WorldDeltaTime()
```

Границы Ctags · строки 165–165

```
165 Возвращает Engine_WorldDeltaTime
```

<a id="sym-377962"></a>

## INiagaraModule::GetVar_Engine_DeltaTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 166 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_DeltaTime()
```

Границы Ctags · строки 166–166

```
166 Возвращает Engine_DeltaTime
```

<a id="sym-377963"></a>

## INiagaraModule::GetVar_Engine_InvDeltaTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 167 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_InvDeltaTime()
```

Границы Ctags · строки 167–167

```
167 Возвращает Engine_InvDeltaTime
```

<a id="sym-377964"></a>

## INiagaraModule::GetVar_Engine_Time

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 168 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Time()
```

Границы Ctags · строки 168–168

```
168 Возвращает Engine_Time
```

<a id="sym-377965"></a>

## INiagaraModule::GetVar_Engine_RealTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 169 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_RealTime()
```

Границы Ctags · строки 169–169

```
169 Возвращает Engine_RealTime
```

<a id="sym-377966"></a>

## INiagaraModule::GetVar_Engine_QualityLevel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 170 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_QualityLevel()
```

Границы Ctags · строки 170–170

```
170 Возвращает Engine_QualityLevel
```

<a id="sym-377967"></a>

## INiagaraModule::GetVar_Engine_Owner_Position

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 172 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_Position()
```

Границы Ctags · строки 172–172

```
172 Возвращает Engine_Owner_Position
```

<a id="sym-377968"></a>

## INiagaraModule::GetVar_Engine_Owner_Velocity

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 173 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_Velocity()
```

Границы Ctags · строки 173–173

```
173 Возвращает Engine_Owner_Velocity
```

<a id="sym-377969"></a>

## INiagaraModule::GetVar_Engine_Owner_XAxis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 174 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_XAxis()
```

Границы Ctags · строки 174–174

```
174 Возвращает Engine_Owner_XAxis
```

<a id="sym-377970"></a>

## INiagaraModule::GetVar_Engine_Owner_YAxis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 175 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_YAxis()
```

Границы Ctags · строки 175–175

```
175 Возвращает Engine_Owner_YAxis
```

<a id="sym-377971"></a>

## INiagaraModule::GetVar_Engine_Owner_ZAxis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 176 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_ZAxis()
```

Границы Ctags · строки 176–176

```
176 Возвращает Engine_Owner_ZAxis
```

<a id="sym-377972"></a>

## INiagaraModule::GetVar_Engine_Owner_Scale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 177 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_Scale()
```

Границы Ctags · строки 177–177

```
177 Возвращает Engine_Owner_Scale
```

<a id="sym-377973"></a>

## INiagaraModule::GetVar_Engine_Owner_Rotation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 178 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_Rotation()
```

Границы Ctags · строки 178–178

```
178 Возвращает Engine_Owner_Rotation
```

<a id="sym-377974"></a>

## INiagaraModule::GetVar_Engine_Owner_LWC_Tile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 179 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_LWC_Tile()
```

Границы Ctags · строки 179–179

```
179 Возвращает Engine_Owner_LWC_Tile
```

<a id="sym-377975"></a>

## INiagaraModule::GetVar_Engine_ExecIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 180 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_ExecIndex()
```

Границы Ctags · строки 180–180

```
180 Возвращает Engine_ExecIndex
```

<a id="sym-377976"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 182 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorld()
```

Границы Ctags · строки 182–182

```
182 Возвращает Engine_Owner_SystemLocalToWorld
```

<a id="sym-377977"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 183 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocal()
```

Границы Ctags · строки 183–183

```
183 Возвращает Engine_Owner_SystemWorldToLocal
```

<a id="sym-377978"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorldTransposed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 184 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorldTransposed()
```

Границы Ctags · строки 184–184

```
184 Возвращает Engine_Owner_SystemLocalToWorldTransposed
```

<a id="sym-377979"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocalTransposed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 185 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocalTransposed()
```

Границы Ctags · строки 185–185

```
185 Возвращает Engine_Owner_SystemWorldToLocalTransposed
```

<a id="sym-377980"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorldNoScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 186 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemLocalToWorldNoScale()
```

Границы Ctags · строки 186–186

```
186 Возвращает Engine_Owner_SystemLocalToWorldNoScale
```

<a id="sym-377981"></a>

## INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocalNoScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 187 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_SystemWorldToLocalNoScale()
```

Границы Ctags · строки 187–187

```
187 Возвращает Engine_Owner_SystemWorldToLocalNoScale
```

<a id="sym-377982"></a>

## INiagaraModule::GetVar_Engine_Owner_TimeSinceRendered

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 189 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_TimeSinceRendered()
```

Границы Ctags · строки 189–189

```
189 Возвращает Engine_Owner_TimeSinceRendered
```

<a id="sym-377983"></a>

## INiagaraModule::GetVar_Engine_Owner_LODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 190 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_LODDistance()
```

Границы Ctags · строки 190–190

```
190 Возвращает Engine_Owner_LODDistance
```

<a id="sym-377984"></a>

## INiagaraModule::GetVar_Engine_Owner_LODDistanceFraction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 191 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_LODDistanceFraction()
```

Границы Ctags · строки 191–191

```
191 Возвращает Engine_Owner_LODDistanceFraction
```

<a id="sym-377985"></a>

## INiagaraModule::GetVar_Engine_Owner_ExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 193 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Owner_ExecutionState()
```

Границы Ctags · строки 193–193

```
193 Возвращает Engine_Owner_ExecutionState
```

<a id="sym-377986"></a>

## INiagaraModule::GetVar_Engine_ExecutionCount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 195 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_ExecutionCount()
```

Границы Ctags · строки 195–195

```
195 Возвращает Engine_ExecutionCount
```

<a id="sym-377987"></a>

## INiagaraModule::GetVar_Engine_Emitter_NumParticles

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 196 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_NumParticles()
```

Границы Ctags · строки 196–196

```
196 Возвращает Engine_Emitter_NumParticles
```

<a id="sym-377988"></a>

## INiagaraModule::GetVar_Engine_Emitter_SimulationPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 197 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_SimulationPosition()
```

Границы Ctags · строки 197–197

```
197 Возвращает Engine_Emitter_SimulationPosition
```

<a id="sym-377989"></a>

## INiagaraModule::GetVar_Engine_Emitter_TotalSpawnedParticles

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 198 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_TotalSpawnedParticles()
```

Границы Ctags · строки 198–198

```
198 Возвращает Engine_Emitter_TotalSpawnedParticles
```

<a id="sym-377990"></a>

## INiagaraModule::GetVar_Engine_Emitter_SpawnCountScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 199 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_SpawnCountScale()
```

Границы Ctags · строки 199–199

```
199 Возвращает Engine_Emitter_SpawnCountScale
```

<a id="sym-377991"></a>

## INiagaraModule::GetVar_Engine_Emitter_InstanceSeed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 200 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_InstanceSeed()
```

Границы Ctags · строки 200–200

```
200 Возвращает Engine_Emitter_InstanceSeed
```

<a id="sym-377992"></a>

## INiagaraModule::GetVar_Engine_Emitter_ID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 201 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_Emitter_ID()
```

Границы Ctags · строки 201–201

```
201 Возвращает Engine_Emitter_ID
```

<a id="sym-377993"></a>

## INiagaraModule::GetVar_Engine_System_TickCount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 202 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_TickCount()
```

Границы Ctags · строки 202–202

```
202 Возвращает Engine_System_TickCount
```

<a id="sym-377994"></a>

## INiagaraModule::GetVar_Engine_System_NumEmittersAlive

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 203 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_NumEmittersAlive()
```

Границы Ctags · строки 203–203

```
203 Возвращает Engine_System_NumEmittersAlive
```

<a id="sym-377995"></a>

## INiagaraModule::GetVar_Engine_System_SignificanceIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 204 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_SignificanceIndex()
```

Границы Ctags · строки 204–204

```
204 Возвращает Engine_System_SignificanceIndex
```

<a id="sym-377996"></a>

## INiagaraModule::GetVar_Engine_System_RandomSeed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 205 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_RandomSeed()
```

Границы Ctags · строки 205–205

```
205 Возвращает Engine_System_RandomSeed
```

<a id="sym-377997"></a>

## INiagaraModule::GetVar_Engine_System_CurrentTimeStep

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 207 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_CurrentTimeStep()
```

Границы Ctags · строки 207–207

```
207 Возвращает Engine_System_CurrentTimeStep
```

<a id="sym-377998"></a>

## INiagaraModule::GetVar_Engine_System_NumTimeSteps

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 208 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_NumTimeSteps()
```

Границы Ctags · строки 208–208

```
208 Возвращает Engine_System_NumTimeSteps
```

<a id="sym-377999"></a>

## INiagaraModule::GetVar_Engine_System_TimeStepFraction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 209 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_TimeStepFraction()
```

Границы Ctags · строки 209–209

```
209 Возвращает Engine_System_TimeStepFraction
```

<a id="sym-378000"></a>

## INiagaraModule::GetVar_Engine_System_NumParticles

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraModule.h, строка 210 · function

```
const FNiagaraVariable & INiagaraModule::GetVar_Engine_System_NumParticles()
```

Границы Ctags · строки 210–210

```
210 Возвращает Engine_System_NumParticles
```

