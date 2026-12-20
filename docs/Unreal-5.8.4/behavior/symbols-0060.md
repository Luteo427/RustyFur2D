# Записи 59001–60000

[По модулям](README.md) · [Предыдущий том](symbols-0059.md) · [Следующий том](symbols-0061.md)

<a id="sym-59001"></a>

## UOptimusDeformer::GetSubGraphReferenceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 184 · prototype

```
UE_API UOptimusNode * UOptimusDeformer::GetSubGraphReferenceNode(const UOptimusNodeSubGraph * InSubGraph) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58165)

Комментарий исходника

```
Returns the sub graph reference node that is uniquely associated with the given subgraph
```

<a id="sym-59002"></a>

## UOptimusDeformer::GetFunctionGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 189 · prototype

```
UE_API TArray<UOptimusFunctionNodeGraph * > UOptimusDeformer::GetFunctionGraphs(FName InAccessSpecifier=NAME_None) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58166)

Комментарий исходника

```
Returns all function graphs with the given access specifier. If InAccessSpecifier is None, it performs no filtering
```

<a id="sym-59003"></a>

## UOptimusDeformer::FindFunctionByGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 191 · prototype

```
UE_API UOptimusFunctionNodeGraph * UOptimusDeformer::FindFunctionByGuid(FGuid InFunctionGraphGuid)
```

[Разбор связанной реализации](symbols-0059.md#sym-58167)

<a id="sym-59004"></a>

## UOptimusDeformer::AddVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 194 · prototype

```
UE_API UOptimusVariableDescription * UOptimusDeformer::AddVariable(FOptimusDataTypeRef InDataTypeRef,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0059.md#sym-58168)

Комментарий исходника

```
Variables
```

<a id="sym-59005"></a>

## UOptimusDeformer::RemoveVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 199 · prototype

```
UE_API bool UOptimusDeformer::RemoveVariable(UOptimusVariableDescription * InVariableDesc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58169)

<a id="sym-59006"></a>

## UOptimusDeformer::RenameVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 203 · prototype

```
UE_API bool UOptimusDeformer::RenameVariable(UOptimusVariableDescription * InVariableDesc,FName InNewName,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58170)

<a id="sym-59007"></a>

## UOptimusDeformer::SetVariableDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 209 · prototype

```
UE_API bool UOptimusDeformer::SetVariableDataType(UOptimusVariableDescription * InVariableDesc,FOptimusDataTypeRef InDataType,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58171)

<a id="sym-59008"></a>

## UOptimusDeformer::GetNodesUsingVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 215 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingVariable(const UOptimusVariableDescription * InVariableDesc) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58172)

<a id="sym-59009"></a>

## UOptimusDeformer::GetVariables

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 220 · function

```
const TArray<UOptimusVariableDescription * > & UOptimusDeformer::GetVariables() const
```

Границы Ctags · строки 220–220

```
220 Возвращает Variables->Descriptions
```

<a id="sym-59010"></a>

## UOptimusDeformer::ResolveVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 222 · prototype

```
UE_API UOptimusVariableDescription * UOptimusDeformer::ResolveVariable(FName InVariableName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58173)

<a id="sym-59011"></a>

## UOptimusDeformer::AddResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 227 · prototype

```
UE_API UOptimusResourceDescription * UOptimusDeformer::AddResource(FOptimusDataTypeRef InDataTypeRef,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0059.md#sym-58179)

Комментарий исходника

```
Resources
```

<a id="sym-59012"></a>

## UOptimusDeformer::RemoveResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 232 · prototype

```
UE_API bool UOptimusDeformer::RemoveResource(UOptimusResourceDescription * InResourceDesc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58180)

<a id="sym-59013"></a>

## UOptimusDeformer::RenameResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 236 · prototype

```
UE_API bool UOptimusDeformer::RenameResource(UOptimusResourceDescription * InResourceDesc,FName InNewName,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58181)

<a id="sym-59014"></a>

## UOptimusDeformer::SetResourceDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 242 · prototype

```
UE_API bool UOptimusDeformer::SetResourceDataType(UOptimusResourceDescription * InResourceDesc,FOptimusDataTypeRef InDataType,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58182)

<a id="sym-59015"></a>

## UOptimusDeformer::SetResourceDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 248 · prototype

```
UE_API bool UOptimusDeformer::SetResourceDataDomain(UOptimusResourceDescription * InResourceDesc,const FOptimusDataDomain & InDataDomain,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58183)

<a id="sym-59016"></a>

## UOptimusDeformer::GetNodesUsingResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 254 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingResource(const UOptimusResourceDescription * InResourceDesc) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58184)

<a id="sym-59017"></a>

## UOptimusDeformer::GetResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 259 · function

```
const TArray<UOptimusResourceDescription * > & UOptimusDeformer::GetResources() const
```

Границы Ctags · строки 259–259

```
259 Возвращает Resources->Descriptions
```

<a id="sym-59018"></a>

## UOptimusDeformer::ResolveResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 261 · prototype

```
UE_API UOptimusResourceDescription * UOptimusDeformer::ResolveResource(FName InResourceName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58185)

<a id="sym-59019"></a>

## UOptimusDeformer::AddComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 266 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusDeformer::AddComponentBinding(const UOptimusComponentSource * InComponentSource,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0059.md#sym-58192)

Комментарий исходника

```
Component Bindings
```

<a id="sym-59020"></a>

## UOptimusDeformer::RemoveComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 271 · prototype

```
UE_API bool UOptimusDeformer::RemoveComponentBinding(UOptimusComponentSourceBinding * InBinding)
```

[Разбор связанной реализации](symbols-0059.md#sym-58195)

<a id="sym-59021"></a>

## UOptimusDeformer::RenameComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 275 · prototype

```
UE_API bool UOptimusDeformer::RenameComponentBinding(UOptimusComponentSourceBinding * InBinding,FName InNewName,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58197)

<a id="sym-59022"></a>

## UOptimusDeformer::SetComponentBindingSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 281 · prototype

```
UE_API bool UOptimusDeformer::SetComponentBindingSource(UOptimusComponentSourceBinding * InBinding,const UOptimusComponentSource * InComponentSource,bool bInForceChange=false)
```

[Разбор связанной реализации](symbols-0059.md#sym-58199)

<a id="sym-59023"></a>

## UOptimusDeformer::GetNodesUsingComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 287 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingComponentBinding(const UOptimusComponentSourceBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58200)

<a id="sym-59024"></a>

## UOptimusDeformer::GetComponentBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 292 · function

```
const TArray<UOptimusComponentSourceBinding * > & UOptimusDeformer::GetComponentBindings() const
```

Границы Ctags · строки 292–292

```
292 Возвращает Bindings->Bindings
```

<a id="sym-59025"></a>

## UOptimusDeformer::GetPrimaryComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 295 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusDeformer::GetPrimaryComponentBinding() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58203)

<a id="sym-59026"></a>

## UOptimusDeformer::ResolveComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 297 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusDeformer::ResolveComponentBinding(FName InBindingName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58204)

<a id="sym-59027"></a>

## UOptimusDeformer::Compile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 304 · prototype

```
UE_API bool UOptimusDeformer::Compile()
```

[Разбор связанной реализации](symbols-0059.md#sym-58207)

<a id="sym-59028"></a>

## UOptimusDeformer::GetCompileBeginDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 308 · function

```
FOptimusCompileBegin & UOptimusDeformer::GetCompileBeginDelegate()
```

Границы Ctags · строки 308–308

```
308 Возвращает CompileBeginDelegate
```

<a id="sym-59029"></a>

## UOptimusDeformer::GetCompileEndDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 310 · function

```
FOptimusCompileEnd & UOptimusDeformer::GetCompileEndDelegate()
```

Границы Ctags · строки 310–310

```
310 Возвращает CompileEndDelegate
```

<a id="sym-59030"></a>

## UOptimusDeformer::GetCompileMessageDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 312 · function

```
FOptimusGraphCompileMessageDelegate & UOptimusDeformer::GetCompileMessageDelegate()
```

Границы Ctags · строки 312–312

```
312 Возвращает CompileMessageDelegate
```

<a id="sym-59031"></a>

## UOptimusDeformer::SetAllInstancesCanbeActive

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 314 · prototype

```
UE_API void UOptimusDeformer::SetAllInstancesCanbeActive(bool bInCanBeActive) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58230)

<a id="sym-59032"></a>

## UOptimusDeformer::MarkModified

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 317 · prototype

```
UE_API void UOptimusDeformer::MarkModified()
```

[Разбор связанной реализации](symbols-0059.md#sym-58229)

Комментарий исходника

```
Mark the deformer as modified.
```

<a id="sym-59033"></a>

## UOptimusDeformer::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 320 · prototype

```
UE_API void UOptimusDeformer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58231)

Комментарий исходника

```
UObject overrides
```

<a id="sym-59034"></a>

## UOptimusDeformer::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 321 · prototype

```
UE_API void UOptimusDeformer::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58232)

<a id="sym-59035"></a>

## UOptimusDeformer::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 322 · prototype

```
UE_API void UOptimusDeformer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0059.md#sym-58242)

<a id="sym-59036"></a>

## UOptimusDeformer::PostRename

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 326 · prototype

```
UE_API void UOptimusDeformer::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58243)

Комментарий исходника

```
Whenever the asset is renamed/moved, generated classes parented to the old package
are not moved to the new package automatically (see FAssetRenameManager), so we
have to manually perform the move/rename, to avoid invalid reference to the old package
```

<a id="sym-59037"></a>

## UOptimusDeformer::GetAssetRegistryTags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 327 · prototype

```
UE_API void UOptimusDeformer::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58245)

<a id="sym-59038"></a>

## UOptimusDeformer::GetAssetRegistryTags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 329 · prototype

```
UE_API void UOptimusDeformer::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58244)

<a id="sym-59039"></a>

## UOptimusDeformer::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 332 · prototype

```
UE_API void UOptimusDeformer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58246)

<a id="sym-59040"></a>

## UOptimusDeformer::CreateSettingsInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 336 · prototype

```
UE_API UMeshDeformerInstanceSettings * UOptimusDeformer::CreateSettingsInstance(UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58247)

Комментарий исходника

```
UMeshDeformer overrides
```

<a id="sym-59041"></a>

## UOptimusDeformer::CreateInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 340 · prototype

```
UE_API UMeshDeformerInstance * UOptimusDeformer::CreateInstance(UMeshComponent * InMeshComponent,UMeshDeformerInstanceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0059.md#sym-58248)

<a id="sym-59042"></a>

## UOptimusDeformer::CreateOptimusInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 346 · prototype

```
UE_API UOptimusDeformerInstance * UOptimusDeformer::CreateOptimusInstance(UMeshComponent * InMeshComponent,UMeshDeformerInstanceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0059.md#sym-58249)

<a id="sym-59043"></a>

## UOptimusDeformer::IsSkeletalMeshHalfEdgeBufferRequired

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 352 · prototype

```
UE_API bool UOptimusDeformer::IsSkeletalMeshHalfEdgeBufferRequired() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58250)

Комментарий исходника

```
ISkeletalMeshHalfEdgeBufferAccessor overrides
```

<a id="sym-59044"></a>

## UOptimusDeformer::SetPreviewMesh

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 355 · prototype

```
UE_API void UOptimusDeformer::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-0059.md#sym-58251)

Комментарий исходника

```
IInterface_PreviewMeshProvider overrides
```

<a id="sym-59045"></a>

## UOptimusDeformer::GetPreviewMesh

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 356 · prototype

```
UE_API USkeletalMesh * UOptimusDeformer::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58252)

<a id="sym-59046"></a>

## UOptimusDeformer::ResolveCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 359 · prototype

```
UE_API IOptimusNodeGraphCollectionOwner * UOptimusDeformer::ResolveCollectionPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58253)

Комментарий исходника

```
IOptimusPathResolver overrides
```

<a id="sym-59047"></a>

## UOptimusDeformer::ResolveGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 360 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::ResolveGraphPath(const FString & InGraphPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58254)

<a id="sym-59048"></a>

## UOptimusDeformer::ResolveNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 361 · prototype

```
UE_API UOptimusNode * UOptimusDeformer::ResolveNodePath(const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58255)

<a id="sym-59049"></a>

## UOptimusDeformer::ResolvePinPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 362 · prototype

```
UE_API UOptimusNodePin * UOptimusDeformer::ResolvePinPath(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58256)

<a id="sym-59050"></a>

## UOptimusDeformer::GetCollectionOwner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 365 · function

```
IOptimusNodeGraphCollectionOwner * UOptimusDeformer::GetCollectionOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 365–365

```
365 Возвращает nullptr
```

<a id="sym-59051"></a>

## UOptimusDeformer::GetCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 366 · function

```
IOptimusNodeGraphCollectionOwner * UOptimusDeformer::GetCollectionRoot() const
```

AST · строки 366–366

```
366 Возвращает const_cast<UOptimusDeformer*>(this)
```

<a id="sym-59052"></a>

## UOptimusDeformer::GetCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 367 · function

```
FString UOptimusDeformer::GetCollectionPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает FString()
```

<a id="sym-59053"></a>

## UOptimusDeformer::GetGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 369 · function

```
const TArray<UOptimusNodeGraph * > & UOptimusDeformer::GetGraphs() const
```

Границы Ctags · строки 369–369

```
369 Возвращает Graphs
```

<a id="sym-59054"></a>

## UOptimusDeformer::FindGraphByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 371 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::FindGraphByName(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58257)

<a id="sym-59055"></a>

## UOptimusDeformer::CreateGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 373 · function

```
UOptimusNodeGraph * UOptimusDeformer::CreateGraph(EOptimusNodeGraphType InType,FName InName)
```

AST · строки 373–376

```
376 Возвращает CreateGraphDirect(InType, InName, TOptional<int32>())
```

<a id="sym-59056"></a>

## UOptimusDeformer::CreateGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 378 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::CreateGraphDirect(EOptimusNodeGraphType InType,FName InName,TOptional<int32> InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58258)

<a id="sym-59057"></a>

## UOptimusDeformer::AddGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 384 · prototype

```
UE_API bool UOptimusDeformer::AddGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58259)

<a id="sym-59058"></a>

## UOptimusDeformer::RemoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 389 · prototype

```
UE_API bool UOptimusDeformer::RemoveGraphDirect(UOptimusNodeGraph * InGraph,bool bDeleteGraph)
```

[Разбор связанной реализации](symbols-0059.md#sym-58260)

<a id="sym-59059"></a>

## UOptimusDeformer::MoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 394 · prototype

```
UE_API bool UOptimusDeformer::MoveGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58261)

<a id="sym-59060"></a>

## UOptimusDeformer::RenameGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 399 · prototype

```
UE_API bool UOptimusDeformer::RenameGraphDirect(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58262)

<a id="sym-59061"></a>

## UOptimusDeformer::RenameGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 404 · prototype

```
UE_API bool UOptimusDeformer::RenameGraph(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58263)

<a id="sym-59062"></a>

## UOptimusDeformer::CreateResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 434 · prototype

```
UE_API UOptimusResourceDescription * UOptimusDeformer::CreateResourceDirect(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58186)

Комментарий исходника

```
Create a resource owned by this deformer but does not add it to the list of known
resources. Call AddResource for that
```

<a id="sym-59063"></a>

## UOptimusDeformer::AddResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 439 · prototype

```
UE_API bool UOptimusDeformer::AddResourceDirect(UOptimusResourceDescription * InResourceDesc,const int32 InIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58187)

Комментарий исходника

```
Adds a resource that was created by this deformer and is owned by it.
```

<a id="sym-59064"></a>

## UOptimusDeformer::RemoveResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 444 · prototype

```
UE_API bool UOptimusDeformer::RemoveResourceDirect(UOptimusResourceDescription * InResourceDesc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58188)

<a id="sym-59065"></a>

## UOptimusDeformer::RenameResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 448 · prototype

```
UE_API bool UOptimusDeformer::RenameResourceDirect(UOptimusResourceDescription * InResourceDesc,FName InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58189)

<a id="sym-59066"></a>

## UOptimusDeformer::SetResourceDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 453 · prototype

```
UE_API bool UOptimusDeformer::SetResourceDataTypeDirect(UOptimusResourceDescription * InResourceDesc,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58190)

<a id="sym-59067"></a>

## UOptimusDeformer::SetResourceDataDomainDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 458 · prototype

```
UE_API bool UOptimusDeformer::SetResourceDataDomainDirect(UOptimusResourceDescription * InResourceDesc,const FOptimusDataDomain & InDataDomain)
```

[Разбор связанной реализации](symbols-0059.md#sym-58191)

<a id="sym-59068"></a>

## UOptimusDeformer::CreateVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 466 · prototype

```
UE_API UOptimusVariableDescription * UOptimusDeformer::CreateVariableDirect(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58174)

Комментарий исходника

```
Create a resource owned by this deformer but does not add it to the list of known
resources. Call AddResource for that
```

<a id="sym-59069"></a>

## UOptimusDeformer::AddVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 471 · prototype

```
UE_API bool UOptimusDeformer::AddVariableDirect(UOptimusVariableDescription * InVariableDesc,const int32 InIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58175)

Комментарий исходника

```
Adds a resource that was created by this deformer and is owned by it.
```

<a id="sym-59070"></a>

## UOptimusDeformer::RemoveVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 476 · prototype

```
UE_API bool UOptimusDeformer::RemoveVariableDirect(UOptimusVariableDescription * InVariableDesc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58176)

<a id="sym-59071"></a>

## UOptimusDeformer::RenameVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 480 · prototype

```
UE_API bool UOptimusDeformer::RenameVariableDirect(UOptimusVariableDescription * InVariableDesc,FName InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58177)

<a id="sym-59072"></a>

## UOptimusDeformer::SetVariableDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 485 · prototype

```
UE_API bool UOptimusDeformer::SetVariableDataTypeDirect(UOptimusVariableDescription * InResourceDesc,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58178)

<a id="sym-59073"></a>

## UOptimusDeformer::CreateComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 490 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusDeformer::CreateComponentBindingDirect(const UOptimusComponentSource * InComponentSource,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0059.md#sym-58193)

<a id="sym-59074"></a>

## UOptimusDeformer::AddComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 495 · prototype

```
UE_API bool UOptimusDeformer::AddComponentBindingDirect(UOptimusComponentSourceBinding * InComponentBinding,const int32 InIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58194)

<a id="sym-59075"></a>

## UOptimusDeformer::RemoveComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 500 · prototype

```
UE_API bool UOptimusDeformer::RemoveComponentBindingDirect(UOptimusComponentSourceBinding * InBinding)
```

[Разбор связанной реализации](symbols-0059.md#sym-58196)

<a id="sym-59076"></a>

## UOptimusDeformer::RenameComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 504 · prototype

```
UE_API bool UOptimusDeformer::RenameComponentBindingDirect(UOptimusComponentSourceBinding * InBinding,FName InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58198)

<a id="sym-59077"></a>

## UOptimusDeformer::SetComponentBindingSourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 508 · prototype

```
UE_API bool UOptimusDeformer::SetComponentBindingSourceDirect(UOptimusComponentSourceBinding * InBinding,const UOptimusComponentSource * InComponentSource)
```

[Разбор связанной реализации](symbols-0059.md#sym-58201)

<a id="sym-59078"></a>

## UOptimusDeformer::SetStatusFromDiagnostic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 513 · prototype

```
UE_API void UOptimusDeformer::SetStatusFromDiagnostic(EOptimusDiagnosticLevel InDiagnosticLevel)
```

[Разбор связанной реализации](symbols-0059.md#sym-58202)

<a id="sym-59079"></a>

## UOptimusDeformer::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 515 · prototype

```
UE_API void UOptimusDeformer::Notify(EOptimusGlobalNotifyType InNotifyType,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58228)

<a id="sym-59080"></a>

## UOptimusDeformer::PostLoadFixupMissingComponentBindingsCompat

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 528 · prototype

```
UE_API void UOptimusDeformer::PostLoadFixupMissingComponentBindingsCompat()
```

[Разбор связанной реализации](symbols-0059.md#sym-58236)

<a id="sym-59081"></a>

## UOptimusDeformer::PostLoadFixupMismatchedResourceDataDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 529 · prototype

```
UE_API void UOptimusDeformer::PostLoadFixupMismatchedResourceDataDomains()
```

[Разбор связанной реализации](symbols-0059.md#sym-58237)

<a id="sym-59082"></a>

## UOptimusDeformer::PostLoadRemoveDeprecatedExecutionNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 530 · prototype

```
UE_API void UOptimusDeformer::PostLoadRemoveDeprecatedExecutionNodes()
```

[Разбор связанной реализации](symbols-0059.md#sym-58238)

<a id="sym-59083"></a>

## UOptimusDeformer::PostLoadRemoveDeprecatedValueContainerGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 531 · prototype

```
UE_API void UOptimusDeformer::PostLoadRemoveDeprecatedValueContainerGeneratorClass()
```

[Разбор связанной реализации](symbols-0059.md#sym-58239)

<a id="sym-59084"></a>

## UOptimusDeformer::PostLoadMoveValueFromGraphDataInterfaceToDeformerValueMap

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 532 · prototype

```
UE_API void UOptimusDeformer::PostLoadMoveValueFromGraphDataInterfaceToDeformerValueMap()
```

[Разбор связанной реализации](symbols-0059.md#sym-58240)

<a id="sym-59085"></a>

## UOptimusDeformer::FindCompatibleBindingWithInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 535 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusDeformer::FindCompatibleBindingWithInterface(const UOptimusComputeDataInterface * InDataInterface) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58241)

Комментарий исходника

```
Find a compatible binding with the given data interface. Returns nullptr if no such binding exists
```

<a id="sym-59086"></a>

## UOptimusDeformer::ResolveGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 539 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::ResolveGraphPath(const FStringView InPath,FStringView & OutRemainingPath) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58226)

<a id="sym-59087"></a>

## UOptimusDeformer::ResolveNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 540 · prototype

```
UE_API UOptimusNode * UOptimusDeformer::ResolveNodePath(const FStringView InPath,FStringView & OutRemainingPath) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58227)

<a id="sym-59088"></a>

## UOptimusDeformer::GetUpdateGraphIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 541 · prototype

```
UE_API int32 UOptimusDeformer::GetUpdateGraphIndex() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58264)

<a id="sym-59089"></a>

## UOptimusDeformer::GetAllNodesOfClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 543 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusDeformer::GetAllNodesOfClass(UClass * InNodeClass) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58210)

<a id="sym-59090"></a>

## UOptimusDeformer::OnGraphRenamedOrRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 544 · prototype

```
UE_API void UOptimusDeformer::OnGraphRenamedOrRemoved(UOptimusNodeGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58211)

<a id="sym-59091"></a>

## UOptimusDeformer::UpdateFunctionReferenceNodeDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 545 · prototype

```
UE_API void UOptimusDeformer::UpdateFunctionReferenceNodeDisplayName(const FOptimusFunctionGraphIdentifier & InRenamedFunction)
```

[Разбор связанной реализации](symbols-0059.md#sym-58212)

<a id="sym-59092"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 549 · prototype

```
UE_API FOptimusNodeGraphCompilationResult UOptimusDeformer::CompileNodeGraphToComputeGraphs(const UOptimusNodeGraph * InNodeGraph,TFunction<void (EOptimusDiagnosticLevel,FText,const UObject *)> InErrorReporter)
```

[Разбор связанной реализации](symbols-0059.md#sym-58219)

Комментарий исходника

```
Compile a node graph to a compute graph. Returns one or two complete compute graphs if compilation succeeded.
```

<a id="sym-59093"></a>

## UOptimusDeformer::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 555 · prototype

```
UE_API void UOptimusDeformer::OnDataTypeChanged(FName InTypeName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58224)

<a id="sym-59094"></a>

## UOptimusDeformerDynamicInstanceManager::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 36 · prototype

```
void UOptimusDeformerDynamicInstanceManager::AllocateResources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58265)

Комментарий исходника

```
Called to allocate any persistent render resources
```

<a id="sym-59095"></a>

## UOptimusDeformerDynamicInstanceManager::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 39 · prototype

```
void UOptimusDeformerDynamicInstanceManager::ReleaseResources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58266)

Комментарий исходника

```
Called when persistent render resources should be released
```

<a id="sym-59096"></a>

## UOptimusDeformerDynamicInstanceManager::EnqueueWork

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 42 · prototype

```
void UOptimusDeformerDynamicInstanceManager::EnqueueWork(FEnqueueWorkDesc const & InDesc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58267)

Комментарий исходника

```
Enqueue the mesh deformer workload on a scene.
```

<a id="sym-59097"></a>

## UOptimusDeformerDynamicInstanceManager::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 45 · prototype

```
EMeshDeformerOutputBuffer UOptimusDeformerDynamicInstanceManager::GetOutputBuffers() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58268)

Комментарий исходника

```
Return the buffers that this deformer can potentially write to
```

<a id="sym-59098"></a>

## UOptimusDeformerDynamicInstanceManager::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 49 · prototype

```
bool UOptimusDeformerDynamicInstanceManager::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

[Разбор связанной реализации](symbols-0059.md#sym-58269)

Комментарий исходника

```
Readback the deformed geometry as mesh description
```

<a id="sym-59099"></a>

## UOptimusDeformerDynamicInstanceManager::GetInstanceForSourceDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 53 · prototype

```
UMeshDeformerInstance * UOptimusDeformerDynamicInstanceManager::GetInstanceForSourceDeformer()
```

[Разбор связанной реализации](symbols-0059.md#sym-58270)

Комментарий исходника

```
InstanceManager is an intermediate instance, call this function to get the instance for the deformer that created this instance manager
```

<a id="sym-59100"></a>

## UOptimusDeformerDynamicInstanceManager::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 56 · prototype

```
void UOptimusDeformerDynamicInstanceManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0059.md#sym-58272)

Комментарий исходника

```
Begin destroying the managaer
```

<a id="sym-59101"></a>

## UOptimusDeformerDynamicInstanceManager::OnObjectBeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 59 · prototype

```
void UOptimusDeformerDynamicInstanceManager::OnObjectBeginDestroy(IMeshDeformerProducer * InObject)
```

[Разбор связанной реализации](symbols-0059.md#sym-58271)

Комментарий исходника

```
Remove associated deformer instances when the object is removed
```

<a id="sym-59102"></a>

## UOptimusDeformerDynamicInstanceManager::AddProducerDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 62 · prototype

```
void UOptimusDeformerDynamicInstanceManager::AddProducerDeformer(IMeshDeformerProducer * InProducer,FGuid InInstanceGuid,UOptimusDeformer * InDeformer)
```

[Разбор связанной реализации](symbols-0059.md#sym-58273)

Комментарий исходника

```
Add a producer defomer to the manager (from game thread)
```

<a id="sym-59103"></a>

## UOptimusDeformerDynamicInstanceManager::GetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 65 · prototype

```
UOptimusDeformerInstance * UOptimusDeformerDynamicInstanceManager::GetDeformerInstance(FGuid InInstanceGuid)
```

[Разбор связанной реализации](symbols-0059.md#sym-58274)

Комментарий исходника

```
Get the object deformer given a guid
```

<a id="sym-59104"></a>

## UOptimusDeformerDynamicInstanceManager::EnqueueProducerDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerDynamicInstanceManager.h, строка 68 · prototype

```
void UOptimusDeformerDynamicInstanceManager::EnqueueProducerDeformer(FGuid InInstanceGuid,EOptimusDeformerExecutionPhase InExecutionPhase,int32 InExecutionGroup)
```

[Разбор связанной реализации](symbols-0059.md#sym-58275)

Комментарий исходника

```
Enqueue an object deformer instance to be executed later (from anim/physics... threads )
```

<a id="sym-59105"></a>

## FOptimusPersistentBufferPool::GetResourceBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 40 · prototype

```
void FOptimusPersistentBufferPool::GetResourceBuffers(FRDGBuilder & GraphBuilder,FName InResourceName,int32 InLODIndex,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FRDGBuffer * > & OutBuffers,bool & bOutJustAllocated)
```

Комментарий исходника

```
Get or allocate buffers for the given resource
If the buffer already exists but has different sizing characteristics the allocation fails. 
The number of buffers will equal the size of the InElementCount array.
But if the allocation fails, the returned array will be empty.
```

<a id="sym-59106"></a>

## FOptimusPersistentBufferPool::GetImplicitPersistentBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 50 · prototype

```
void FOptimusPersistentBufferPool::GetImplicitPersistentBuffers(FRDGBuilder & GraphBuilder,FName DataInterfaceName,int32 LODIndex,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FRDGBuffer * > & OutBuffers,bool & bOutJustAllocated)
```

[Разбор связанной реализации](symbols-0059.md#sym-58277)

<a id="sym-59107"></a>

## FOptimusPersistentBufferPool::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 61 · prototype

```
void FOptimusPersistentBufferPool::ReleaseResources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58280)

Комментарий исходника

```
Release _all_ resources allocated by this pool
```

<a id="sym-59108"></a>

## FOptimusPersistentBufferPool::AllocateBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 64 · prototype

```
void FOptimusPersistentBufferPool::AllocateBuffers(FRDGBuilder & GraphBuilder,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FOptimusPersistentStructuredBuffer> & OutResourceBuffers,TArray<FRDGBuffer * > & OutBuffers)
```

[Разбор связанной реализации](symbols-0059.md#sym-58278)

<a id="sym-59109"></a>

## FOptimusPersistentBufferPool::ValidateAndGetBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 73 · prototype

```
void FOptimusPersistentBufferPool::ValidateAndGetBuffers(FRDGBuilder & GraphBuilder,int32 InElementStride,TArray<int32> const & InElementCounts,const TArray<FOptimusPersistentStructuredBuffer> & InResourceBuffers,TArray<FRDGBuffer * > & OutBuffers) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58279)

<a id="sym-59110"></a>

## FOptimusDeformerInstanceExecInfo::FOptimusDeformerInstanceExecInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 93 · prototype

```
FOptimusDeformerInstanceExecInfo::FOptimusDeformerInstanceExecInfo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58281)

<a id="sym-59111"></a>

## FOptimusDeformerInstanceComponentBinding::GetActorComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 130 · prototype

```
TSoftObjectPtr<UActorComponent> FOptimusDeformerInstanceComponentBinding::GetActorComponent(AActor const * InActor) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58286)

Комментарий исходника

```
Get the component on an actor that matches the stored component name.
```

<a id="sym-59112"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 133 · prototype

```
bool FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(FString & InOutName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58282)

Комментарий исходника

```
Helpers to create ComponentName.
```

<a id="sym-59113"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 134 · prototype

```
FName FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58283)

<a id="sym-59114"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 135 · prototype

```
FName FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(UActorComponent const * InComponent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58284)

<a id="sym-59115"></a>

## FOptimusDeformerInstanceComponentBinding::GetActorComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 136 · prototype

```
TSoftObjectPtr<UActorComponent> FOptimusDeformerInstanceComponentBinding::GetActorComponent(AActor const * InActor,FString const & InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58285)

<a id="sym-59116"></a>

## UOptimusDeformerInstanceSettings::InitializeSettings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 164 · prototype

```
UE_API void UOptimusDeformerInstanceSettings::InitializeSettings(UOptimusDeformer * InDeformer,UMeshComponent * InPrimaryComponent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58287)

Комментарий исходника

```
Setup the object. This initializes the binding names and the primary binding component.
```

<a id="sym-59117"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 167 · prototype

```
UE_API void UOptimusDeformerInstanceSettings::GetComponentBindings(UOptimusDeformer * InDeformer,UMeshComponent * InPrimaryComponent,TArray<UActorComponent * > & OutComponentBindings) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58288)

Комментарий исходника

```
Get an array of recommended component bindings, based on the stored settings.
```

<a id="sym-59118"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindingByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 173 · prototype

```
UE_API UOptimusComponentSourceBinding const * UOptimusDeformerInstanceSettings::GetComponentBindingByName(FName InBindingName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58291)

Комментарий исходника

```
Get a full component source binding object by binding name. Used only by details customization.
```

<a id="sym-59119"></a>

## UOptimusDeformerInstance::SetMeshComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 191 · prototype

```
UE_API void UOptimusDeformerInstance::SetMeshComponent(UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58292)

Комментарий исходника

```
Set the Mesh Component that owns this instance.
Call once before first call to SetupFromDeformer().
```

<a id="sym-59120"></a>

## UOptimusDeformerInstance::SetInstanceSettings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 197 · prototype

```
UE_API void UOptimusDeformerInstance::SetInstanceSettings(UOptimusDeformerInstanceSettings * InInstanceSettings)
```

[Разбор связанной реализации](symbols-0059.md#sym-58293)

Комментарий исходника

```
Set the instance settings that control this deformer instance. The deformer instance is transient whereas
the settings are persistent.
```

<a id="sym-59121"></a>

## UOptimusDeformerInstance::SetupFromDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 204 · prototype

```
UE_API void UOptimusDeformerInstance::SetupFromDeformer(UOptimusDeformer * InDeformer)
```

[Разбор связанной реализации](symbols-0059.md#sym-58294)

Комментарий исходника

```
Setup the instance. 
Needs to be called after the UOptimusDeformer creates this instance, and whenever the instance is invalidated.
Invalidation happens whenever any bound Data Providers become invalid.
```

<a id="sym-59122"></a>

## UOptimusDeformerInstance::SetBoolVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 208 · prototype

```
UE_API bool UOptimusDeformerInstance::SetBoolVariable(FName InVariableName,bool InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58307)

Комментарий исходника

```
Set the value of a boolean variable.
```

<a id="sym-59123"></a>

## UOptimusDeformerInstance::SetBoolArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 211 · prototype

```
UE_API bool UOptimusDeformerInstance::SetBoolArrayVariable(FName InVariableName,const TArray<bool> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58308)

<a id="sym-59124"></a>

## UOptimusDeformerInstance::SetIntVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 215 · prototype

```
UE_API bool UOptimusDeformerInstance::SetIntVariable(FName InVariableName,int32 InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58309)

Комментарий исходника

```
Set the value of an integer variable.
```

<a id="sym-59125"></a>

## UOptimusDeformerInstance::SetIntArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 219 · prototype

```
UE_API bool UOptimusDeformerInstance::SetIntArrayVariable(FName InVariableName,const TArray<int32> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58310)

<a id="sym-59126"></a>

## UOptimusDeformerInstance::SetInt2Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 223 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt2Variable(FName InVariableName,const FIntPoint & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58311)

<a id="sym-59127"></a>

## UOptimusDeformerInstance::SetInt2ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 227 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt2ArrayVariable(FName InVariableName,const TArray<FIntPoint> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58312)

<a id="sym-59128"></a>

## UOptimusDeformerInstance::SetInt3Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 231 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt3Variable(FName InVariableName,const FIntVector & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58313)

<a id="sym-59129"></a>

## UOptimusDeformerInstance::SetInt3ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 235 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt3ArrayVariable(FName InVariableName,const TArray<FIntVector> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58314)

<a id="sym-59130"></a>

## UOptimusDeformerInstance::SetInt4Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 239 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt4Variable(FName InVariableName,const FIntVector4 & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58315)

<a id="sym-59131"></a>

## UOptimusDeformerInstance::SetInt4ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 243 · prototype

```
UE_API bool UOptimusDeformerInstance::SetInt4ArrayVariable(FName InVariableName,const TArray<FIntVector4> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58316)

<a id="sym-59132"></a>

## UOptimusDeformerInstance::SetFloatVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 247 · prototype

```
UE_API bool UOptimusDeformerInstance::SetFloatVariable(FName InVariableName,double InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58317)

<a id="sym-59133"></a>

## UOptimusDeformerInstance::SetFloatArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 250 · prototype

```
UE_API bool UOptimusDeformerInstance::SetFloatArrayVariable(FName InVariableName,const TArray<double> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58318)

<a id="sym-59134"></a>

## UOptimusDeformerInstance::SetVector2Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 253 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVector2Variable(FName InVariableName,const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58319)

<a id="sym-59135"></a>

## UOptimusDeformerInstance::SetVector2ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 256 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVector2ArrayVariable(FName InVariableName,const TArray<FVector2D> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58320)

<a id="sym-59136"></a>

## UOptimusDeformerInstance::SetVectorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 259 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVectorVariable(FName InVariableName,const FVector & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58321)

<a id="sym-59137"></a>

## UOptimusDeformerInstance::SetVectorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 262 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVectorArrayVariable(FName InVariableName,const TArray<FVector> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58322)

<a id="sym-59138"></a>

## UOptimusDeformerInstance::SetVector4Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 265 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVector4Variable(FName InVariableName,const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58323)

<a id="sym-59139"></a>

## UOptimusDeformerInstance::SetVector4ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 268 · prototype

```
UE_API bool UOptimusDeformerInstance::SetVector4ArrayVariable(FName InVariableName,const TArray<FVector4> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58324)

<a id="sym-59140"></a>

## UOptimusDeformerInstance::SetLinearColorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 271 · prototype

```
UE_API bool UOptimusDeformerInstance::SetLinearColorVariable(FName InVariableName,const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58325)

<a id="sym-59141"></a>

## UOptimusDeformerInstance::SetLinearColorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 274 · prototype

```
UE_API bool UOptimusDeformerInstance::SetLinearColorArrayVariable(FName InVariableName,const TArray<FLinearColor> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58326)

<a id="sym-59142"></a>

## UOptimusDeformerInstance::SetQuatVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 277 · prototype

```
UE_API bool UOptimusDeformerInstance::SetQuatVariable(FName InVariableName,const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58327)

<a id="sym-59143"></a>

## UOptimusDeformerInstance::SetQuatArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 280 · prototype

```
UE_API bool UOptimusDeformerInstance::SetQuatArrayVariable(FName InVariableName,const TArray<FQuat> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58328)

<a id="sym-59144"></a>

## UOptimusDeformerInstance::SetRotatorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 283 · prototype

```
UE_API bool UOptimusDeformerInstance::SetRotatorVariable(FName InVariableName,const FRotator & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58329)

<a id="sym-59145"></a>

## UOptimusDeformerInstance::SetRotatorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 286 · prototype

```
UE_API bool UOptimusDeformerInstance::SetRotatorArrayVariable(FName InVariableName,const TArray<FRotator> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58330)

<a id="sym-59146"></a>

## UOptimusDeformerInstance::SetTransformVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 290 · prototype

```
UE_API bool UOptimusDeformerInstance::SetTransformVariable(FName InVariableName,const FTransform & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58331)

Комментарий исходника

```
Set the value of a transform variable.
```

<a id="sym-59147"></a>

## UOptimusDeformerInstance::SetTransformArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 293 · prototype

```
UE_API bool UOptimusDeformerInstance::SetTransformArrayVariable(FName InVariableName,const TArray<FTransform> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58332)

<a id="sym-59148"></a>

## UOptimusDeformerInstance::SetNameVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 296 · prototype

```
UE_API bool UOptimusDeformerInstance::SetNameVariable(FName InVariableName,const FName & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58333)

<a id="sym-59149"></a>

## UOptimusDeformerInstance::SetNameArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 299 · prototype

```
UE_API bool UOptimusDeformerInstance::SetNameArrayVariable(FName InVariableName,const TArray<FName> & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58334)

<a id="sym-59150"></a>

## UOptimusDeformerInstance::EnqueueTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 303 · prototype

```
UE_API bool UOptimusDeformerInstance::EnqueueTriggerGraph(FName InTriggerGraphName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58335)

Комментарий исходника

```
Trigger a named trigger graph to run on the next tick
```

<a id="sym-59151"></a>

## UOptimusDeformerInstance::SetConstantValueDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 306 · prototype

```
UE_API void UOptimusDeformerInstance::SetConstantValueDirect(TSoftObjectPtr<UObject> InSourceObject,FOptimusValueContainerStruct const & InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58336)

Комментарий исходника

```
Directly set a graph constant value.
```

<a id="sym-59152"></a>

## UOptimusDeformerInstance::GetBufferPool

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 308 · function

```
FOptimusPersistentBufferPoolPtr UOptimusDeformerInstance::GetBufferPool() const
```

AST · строки 308–308

```
308 Возвращает BufferPool
```

<a id="sym-59153"></a>

## UOptimusDeformerInstance::SetCanBeActive

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 310 · prototype

```
UE_API void UOptimusDeformerInstance::SetCanBeActive(bool bInCanBeActive)
```

[Разбор связанной реализации](symbols-0059.md#sym-58295)

<a id="sym-59154"></a>

## UOptimusDeformerInstance::GetDataInterfacePropertyOverride

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 312 · prototype

```
UE_API FOptimusValueContainerStruct UOptimusDeformerInstance::GetDataInterfacePropertyOverride(const UComputeDataInterface * DataInterface,FName PinName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58296)

<a id="sym-59155"></a>

## UOptimusDeformerInstance::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 317 · prototype

```
UE_API const FShaderValueContainer & UOptimusDeformerInstance::GetShaderValue(const FOptimusValueIdentifier & InValueId) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58297)

<a id="sym-59156"></a>

## UOptimusDeformerInstance::GetMeshComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 327 · function

```
UMeshComponent * UOptimusDeformerInstance::GetMeshComponent() const
```

Возвращает результат MeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает MeshComponent.Get()
```

<a id="sym-59157"></a>

## UOptimusDeformerInstance::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 331 · prototype

```
UE_API void UOptimusDeformerInstance::AllocateResources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58298)

<a id="sym-59158"></a>

## UOptimusDeformerInstance::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 332 · prototype

```
UE_API void UOptimusDeformerInstance::ReleaseResources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58299)

<a id="sym-59159"></a>

## UOptimusDeformerInstance::EnqueueWork

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 333 · prototype

```
UE_API void UOptimusDeformerInstance::EnqueueWork(FEnqueueWorkDesc const & InDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-59160"></a>

## UOptimusDeformerInstance::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 334 · prototype

```
UE_API EMeshDeformerOutputBuffer UOptimusDeformerInstance::GetOutputBuffers() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58303)

<a id="sym-59161"></a>

## UOptimusDeformerInstance::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 336 · prototype

```
UE_API bool UOptimusDeformerInstance::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

[Разбор связанной реализации](symbols-0059.md#sym-58304)

<a id="sym-59162"></a>

## UOptimusDeformerInstance::GetInstanceForSourceDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformerInstance.h, строка 339 · function

```
UMeshDeformerInstance * UOptimusDeformerInstance::GetInstanceForSourceDeformer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 339–339

```
339 Возвращает this
```

<a id="sym-59163"></a>

## FOptimusCompilerDiagnostic::FOptimusCompilerDiagnostic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDiagnostic.h, строка 19 · prototype

```
FOptimusCompilerDiagnostic::FOptimusCompilerDiagnostic()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59164"></a>

## FOptimusCompilerDiagnostic::FOptimusCompilerDiagnostic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDiagnostic.h, строка 20 · prototype

```
FOptimusCompilerDiagnostic::FOptimusCompilerDiagnostic(const FOptimusCompilerDiagnostic &)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59165"></a>

## FOptimusCompilerDiagnostic::operator =

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDiagnostic.h, строка 21 · prototype

```
FOptimusCompilerDiagnostic & FOptimusCompilerDiagnostic::operator =(const FOptimusCompilerDiagnostic &)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-59166"></a>

## FOptimusExecutionDomain::FOptimusExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExecutionDomain.h, строка 27 · prototype

```
FOptimusExecutionDomain::FOptimusExecutionDomain()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59167"></a>

## FOptimusExecutionDomain::FOptimusExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExecutionDomain.h, строка 28 · function

```
FOptimusExecutionDomain::FOptimusExecutionDomain(FName InExecutionDomainName)
```

AST · строки 28–31

```
28 Инициализирует — : Type(EOptimusExecutionDomainType::DomainName), Name(InExecutionDomainName)
31 Пустое тело функции.
```

<a id="sym-59168"></a>

## FOptimusExecutionDomain::FOptimusExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExecutionDomain.h, строка 32 · function

```
FOptimusExecutionDomain::FOptimusExecutionDomain(const FString & InExpression)
```

AST · строки 32–35

```
32 Инициализирует — : Type(EOptimusExecutionDomainType::Expression), Expression(InExpression)
35 Пустое тело функции.
```

<a id="sym-59169"></a>

## FOptimusExecutionDomain::AsExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExecutionDomain.h, строка 37 · prototype

```
UE_API FString FOptimusExecutionDomain::AsExpression() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58337)

<a id="sym-59170"></a>

## FOptimusExecutionDomain::IsDefined

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExecutionDomain.h, строка 39 · prototype

```
UE_API bool FOptimusExecutionDomain::IsDefined() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58338)

<a id="sym-59171"></a>

## Optimus::Expression::FParseLocation::FParseLocation

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 18 · prototype

```
Optimus::Expression::FParseLocation::FParseLocation()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59172"></a>

## Optimus::Expression::FParseLocation::FParseLocation

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 19 · function

```
Optimus::Expression::FParseLocation::FParseLocation(int32 InStart,int32 InEndLocation)
```

AST · строки 19–22

```
19 Инициализирует — : Start(InStart), End(InEndLocation)
22 Пустое тело функции.
```

<a id="sym-59173"></a>

## Optimus::Expression::FParseLocation::FParseLocation

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 23 · function

```
Optimus::Expression::FParseLocation::FParseLocation(FStringView InParseRange,const TCHAR * InParseStart)
```

AST · строки 23–26

```
23 Инициализирует — : Start(static_cast<int32>(InParseRange.begin() - InParseStart)), End(static_cast<int32>(InParseRange.end() - InParseStart))
26 Пустое тело функции.
```

<a id="sym-59174"></a>

## Optimus::Expression::FParseLocation::Join

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 29 · function

```
FParseLocation Optimus::Expression::FParseLocation::Join(const FParseLocation & InLocation) const
```

AST · строки 29–32

```
31 Возвращает FParseLocation(FMath::Min(Start, InLocation.Start), FMath::Max(End, InLocation.End))
```

<a id="sym-59175"></a>

## Optimus::Expression::FParseError::FParseError

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 40 · prototype

```
Optimus::Expression::FParseError::FParseError()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59176"></a>

## Optimus::Expression::FParseError::FParseError

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 41 · function

```
Optimus::Expression::FParseError::FParseError(FString && InMessage,FParseLocation InLocation)
```

AST · строки 41–44

```
41 Инициализирует — : Message(MoveTemp(InMessage)), Location(InLocation)
44 Пустое тело функции.
```

<a id="sym-59177"></a>

## Optimus::Expression::FExpressionObject::ToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 55 · prototype

```
FString Optimus::Expression::FExpressionObject::ToString() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58343)

<a id="sym-59178"></a>

## Optimus::Expression::FExpressionObject::GetUsedConstants

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 58 · prototype

```
TSet<FName> Optimus::Expression::FExpressionObject::GetUsedConstants() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58344)

Комментарий исходника

```
Returns all named constants used by this expression
```

<a id="sym-59179"></a>

## Optimus::Expression::FExpressionObject::GetAsSingleConstant

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 60 · prototype

```
TOptional<FName> Optimus::Expression::FExpressionObject::GetAsSingleConstant() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58345)

<a id="sym-59180"></a>

## Optimus::Expression::FExpressionObject::Load

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 62 · prototype

```
void Optimus::Expression::FExpressionObject::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58346)

<a id="sym-59181"></a>

## Optimus::Expression::FExpressionObject::Save

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 63 · prototype

```
void Optimus::Expression::FExpressionObject::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58347)

<a id="sym-59182"></a>

## Optimus::Expression::FExpressionObject::FFunctionRef::FFunctionRef

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 81 · function

```
Optimus::Expression::FExpressionObject::FFunctionRef::FFunctionRef(int32 InIndex)
```

AST · строки 81–81

```
81 Инициализирует — : Index(InIndex)
81 Пустое тело функции.
```

<a id="sym-59183"></a>

## Optimus::Expression::FEngine::Parse

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 122 · prototype

```
UE_API FParseResult Optimus::Expression::FEngine::Parse(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator={} ) const
```

Комментарий исходника

```
Parse an expression and either receive an error or a expression execution object that
 matches this evaluator.
```

<a id="sym-59184"></a>

## Optimus::Expression::FEngine::Execute

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 131 · prototype

```
UE_API float Optimus::Expression::FEngine::Execute(const FExpressionObject & InExpressionObject,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58358)

Комментарий исходника

```
Executes the given expression object.
 \param InExpressionObject The parsed expression object to evaluate.
 \param InConstantEvaluator A function that returns the value of a given constant, if it's known, or none otherwise.
```

<a id="sym-59185"></a>

## Optimus::Expression::FEngine::Evaluate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 139 · prototype

```
UE_API TOptional<float> Optimus::Expression::FEngine::Evaluate(FStringView InExpression,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58359)

Комментарий исходника

```
Evaluate an expression directly and returns the result. If the expression is incorrectly
 formed, then the optional return value holds nothing.
```

<a id="sym-59186"></a>

## Optimus::Expression::FEngine::Verify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 146 · prototype

```
UE_API TOptional<FParseError> Optimus::Expression::FEngine::Verify(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator={} ) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58360)

Комментарий исходника

```
Verify an expression. Does not check for variable validity, only that the expression
 can be evaluated
```

<a id="sym-59187"></a>

## Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 172 · prototype

```
Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59188"></a>

## Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 174 · function

```
Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult(FToken && InToken,FStringView InTokenRange,const TCHAR * InExpression)
```

AST · строки 174–177

```
174 Инициализирует — : Result(TInPlaceType<FToken>(), MoveTemp(InToken)), Location(InTokenRange, InExpression)
177 Пустое тело функции.
```

<a id="sym-59189"></a>

## Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 179 · function

```
Optimus::Expression::FEngine::FTokenParseResult::FTokenParseResult(FString && InError,FStringView InTokenRange,const TCHAR * InExpression)
```

AST · строки 179–182

```
179 Инициализирует — : Result(TInPlaceType<FString>(), MoveTemp(InError)), Location(InTokenRange, InExpression)
182 Пустое тело функции.
```

<a id="sym-59190"></a>

## Optimus::Expression::FEngine::FTokenParseResult::IsError

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 184 · function

```
bool Optimus::Expression::FEngine::FTokenParseResult::IsError() const
```

AST · строки 184–184

```
184 Возвращает Result.IsType<FString>()
```

<a id="sym-59191"></a>

## Optimus::Expression::FEngine::FTokenParseResult::IsToken

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 185 · function

```
bool Optimus::Expression::FEngine::FTokenParseResult::IsToken() const
```

AST · строки 185–185

```
185 Возвращает Result.IsType<FToken>()
```

<a id="sym-59192"></a>

## Optimus::Expression::FEngine::FTokenParseResult::GetToken

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 187 · function

```
const FToken & Optimus::Expression::FEngine::FTokenParseResult::GetToken() const
```

Границы Ctags · строки 187–190

```
189 Возвращает Result.Get<FToken>()
```

<a id="sym-59193"></a>

## Optimus::Expression::FEngine::FTokenParseResult::GetParseError

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 192 · function

```
FParseError Optimus::Expression::FEngine::FTokenParseResult::GetParseError()
```

AST · строки 192–195

```
194 Возвращает FParseError(MoveTemp(Result.Get<FString>()), Location)
```

<a id="sym-59194"></a>

## Optimus::Expression::FEngine::ParseFloat

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 204 · prototype

```
UE_API FTokenParseResult Optimus::Expression::FEngine::ParseFloat(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0059.md#sym-58350)

Комментарий исходника

```
Parse a floating point value and return the result (or error). Same semantics
 apply as with ParseToken.
```

<a id="sym-59195"></a>

## Optimus::Expression::FEngine::ParseIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 212 · prototype

```
UE_API FTokenParseResult Optimus::Expression::FEngine::ParseIdentifier(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0059.md#sym-58351)

Комментарий исходника

```
Parse a constant reference and return the result (or error). Same semantics
 apply as with ParseToken.
```

<a id="sym-59196"></a>

## Optimus::Expression::FEngine::ParseToken

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 222 · prototype

```
UE_API FTokenParseResult Optimus::Expression::FEngine::ParseToken(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0059.md#sym-58352)

Комментарий исходника

```
Parse a single token from the beginning of the range, returning either the token
 or an error, if one was encountered.
 If the token was successfully parsed, then the given string view range gets updated
 with the new starting point at the end of the token just parsed
```

<a id="sym-59197"></a>

## Optimus::Expression::FEngine::TokenToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 228 · prototype

```
UE_API FString Optimus::Expression::FEngine::TokenToString(const FToken & InToken)
```

[Разбор связанной реализации](symbols-0059.md#sym-58349)

Комментарий исходника

```
Helper function to get a text version of a token.
```

<a id="sym-59198"></a>

## operator <<

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusExpressionEvaluator.h, строка 245 · function

```
FArchive & operator <<(FArchive & Ar,Optimus::Expression::FExpressionObject & InObject)
```

Границы Ctags · строки 245–256

```
247 Если (Ar.IsLoading())
249   Вызывает InObject.Load(Ar)
251 Иначе
253   Вызывает InObject.Save(Ar)
255 Возвращает Ar
```

<a id="sym-59199"></a>

## FOptimusFunctionGraphIdentifier::Resolve

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 27 · prototype

```
UOptimusFunctionNodeGraph * FOptimusFunctionGraphIdentifier::Resolve()
```

[Разбор связанной реализации](symbols-0058.md#sym-57723)

<a id="sym-59200"></a>

## FOptimusFunctionGraphIdentifier::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 29 · prototype

```
bool FOptimusFunctionGraphIdentifier::operator ==(const FOptimusFunctionGraphIdentifier & InOtherFunctionGraph) const
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-59201"></a>

## UOptimusFunctionNodeGraph::UOptimusFunctionNodeGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 46 · prototype

```
UE_API UOptimusFunctionNodeGraph::UOptimusFunctionNodeGraph()
```

[Разбор связанной реализации](symbols-0059.md#sym-58361)

<a id="sym-59202"></a>

## UOptimusFunctionNodeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 47 · prototype

```
UE_API void UOptimusFunctionNodeGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58362)

<a id="sym-59203"></a>

## UOptimusFunctionNodeGraph::GetNodeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 50 · prototype

```
UE_API FString UOptimusFunctionNodeGraph::GetNodeName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58363)

Комментарий исходника

```
The name to give the node based off of this graph
```

<a id="sym-59204"></a>

## UOptimusFunctionNodeGraph::Init

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 52 · prototype

```
UE_API void UOptimusFunctionNodeGraph::Init()
```

[Разбор связанной реализации](symbols-0059.md#sym-58364)

<a id="sym-59205"></a>

## UOptimusFunctionNodeGraph::GetGraphIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 53 · prototype

```
UE_API FOptimusFunctionGraphIdentifier UOptimusFunctionNodeGraph::GetGraphIdentifier() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58365)

<a id="sym-59206"></a>

## UOptimusFunctionNodeGraph::GetAccessSpecifierOptions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 63 · prototype

```
UE_API TArray<FName> UOptimusFunctionNodeGraph::GetAccessSpecifierOptions() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58366)

<a id="sym-59207"></a>

## UOptimusFunctionNodeGraph::GetHeaderWithGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 65 · prototype

```
UE_API FOptimusFunctionNodeGraphHeaderWithGuid UOptimusFunctionNodeGraph::GetHeaderWithGuid() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58367)

<a id="sym-59208"></a>

## UOptimusFunctionNodeGraph::GetGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 66 · prototype

```
UE_API FGuid UOptimusFunctionNodeGraph::GetGuid() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58368)

<a id="sym-59209"></a>

## UOptimusFunctionNodeGraph::GetGuidForGraphWithoutGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 70 · prototype

```
UE_API FGuid UOptimusFunctionNodeGraph::GetGuidForGraphWithoutGuid(TSoftObjectPtr<UOptimusFunctionNodeGraph> InGraph)
```

[Разбор связанной реализации](symbols-0059.md#sym-58369)

Комментарий исходника

```
Used for PostLoad fixup to ensure function references hold on to the same Guid that the graph
would get when it calls PostLoad()
```

<a id="sym-59210"></a>

## UOptimusFunctionNodeGraph::CanEditChange

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusFunctionNodeGraph.h, строка 75 · prototype

```
UE_API bool UOptimusFunctionNodeGraph::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58370)

Комментарий исходника

```
UObject override
```

<a id="sym-59211"></a>

## Optimus::FindObjectInPackageOrGlobal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 31 · function

```
T * Optimus::FindObjectInPackageOrGlobal(const FString & InObjectPath)
```

AST · строки 31–50

```
33 Объявляет — UPackage* Package = nullptr;
34 Объявляет — FString PackageName;
35 Объявляет — FString PackageObjectName = InObjectPath;
36 Если (InObjectPath.Split(TEXT("."), &PackageName, &PackageObjectName))
38   Записывает в Package значение FindPackage(nullptr, *PackageName)
41 Объявляет — T* FoundObject = FindObject<T>(Package, *PackageObjectName);
44 Если (FoundObject == nullptr)
46   Записывает в FoundObject значение FindFirstObject<T>(*InObjectPath, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Optimus::FindObjectInPackageOrGlobal"))
49 Возвращает FoundObject
```

<a id="sym-59212"></a>

## Optimus::GetUniqueNameForScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 54 · prototype

```
FName Optimus::GetUniqueNameForScope(UObject * InScopeObj,FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58384)

Комментарий исходника

```
Given an object scope, ensure that the given name is unique within that scope.
If the name is already unique, it will be returned unchanged.
```

<a id="sym-59213"></a>

## Optimus::FUniqueNameGenerator::FUniqueNameGenerator

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 63 · prototype

```
Optimus::FUniqueNameGenerator::FUniqueNameGenerator(UObject * InScopeObject)
```

[Разбор связанной реализации](symbols-0059.md#sym-58385)

<a id="sym-59214"></a>

## Optimus::FUniqueNameGenerator::GetUniqueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 64 · prototype

```
FName Optimus::FUniqueNameGenerator::GetUniqueName(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58386)

<a id="sym-59215"></a>

## Optimus::FBinaryObjectReader::FBinaryObjectReader

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 76 · function

```
Optimus::FBinaryObjectReader::FBinaryObjectReader(UObject * Obj,const TArray<uint8> & InBytes)
```

AST · строки 76–82

```
78 Инициализирует — : FObjectReader(const_cast<TArray<uint8>&>(InBytes))
80 Вызывает FObjectReader::SetWantBinaryPropertySerialization(true)
81 Вызывает Obj->Serialize(*this)
```

<a id="sym-59216"></a>

## Optimus::FBinaryObjectWriter::FBinaryObjectWriter

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 88 · function

```
Optimus::FBinaryObjectWriter::FBinaryObjectWriter(UObject * Obj,TArray<uint8> & OutBytes)
```

AST · строки 88–93

```
89 Инициализирует — : FObjectWriter(OutBytes)
91 Вызывает FObjectWriter::SetWantBinaryPropertySerialization(true)
92 Вызывает Obj->Serialize(*this)
```

<a id="sym-59217"></a>

## Optimus::GetSanitizedNameForHlsl

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 96 · prototype

```
FName Optimus::GetSanitizedNameForHlsl(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58387)

<a id="sym-59218"></a>

## Optimus::ConvertFTransformToFMatrix44f

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 98 · function

```
FMatrix44f Optimus::ConvertFTransformToFMatrix44f(const FTransform & InTransform)
```

AST · строки 98–101

```
100 Возвращает TransformConverter<FMatrix44f>::Convert<FMatrix44d>(InTransform.ToMatrixWithScale())
```

<a id="sym-59219"></a>

## Optimus::ConvertFTransformToFMatrix3x4

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 103 · prototype

```
const void Optimus::ConvertFTransformToFMatrix3x4(const FTransform & InTransform,FShaderValueContainerView OutShaderValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58388)

<a id="sym-59220"></a>

## Optimus::RenameObject

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 105 · prototype

```
bool Optimus::RenameObject(UObject * InObjectToRename,const TCHAR * InNewName,UObject * InNewOuter)
```

[Разбор связанной реализации](symbols-0059.md#sym-58389)

<a id="sym-59221"></a>

## Optimus::RemoveObject

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 108 · prototype

```
void Optimus::RemoveObject(UObject * InObjectToRemove)
```

[Разбор связанной реализации](symbols-0059.md#sym-58390)

Комментарий исходника

```
Use this function to remove objects during postload safely
```

<a id="sym-59222"></a>

## Optimus::GetClassObjectsInPackage

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 112 · prototype

```
TArray<UClass * > Optimus::GetClassObjectsInPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0059.md#sym-58391)

Комментарий исходника

```
Our generated classes are parented to the package, this is a utility function
to collect them
```

<a id="sym-59223"></a>

## Optimus::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 116 · prototype

```
FName Optimus::GetTypeName(UScriptStruct * InStruct,bool bInShouldGetUniqueNameForUserDefinedStruct=true)
```

[Разбор связанной реализации](symbols-0059.md#sym-58395)

Комментарий исходника

```
Return the unique type name for registry and kernel code generation if the bInShouldGetUniqueNameForUserDefinedStruct = true
Otherise, it returns the friendly name for user-facing shader text display
```

<a id="sym-59224"></a>

## Optimus::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 120 · prototype

```
FName Optimus::GetTypeName(const FAssetData & InStructAsset)
```

[Разбор связанной реализации](symbols-0059.md#sym-58396)

Комментарий исходника

```
Return the unique type name for registry and kernel code generation.
Similar to the UScriptStruct version (with bInShouldGetUniqueNameForUserDefinedStruct true) but doesn't require loading the asset.
```

<a id="sym-59225"></a>

## Optimus::GetTypeDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 123 · prototype

```
FText Optimus::GetTypeDisplayName(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0059.md#sym-58392)

Комментарий исходника

```
Return the display name for the struct to be shown in type pickers
```

<a id="sym-59226"></a>

## Optimus::GetMemberPropertyShaderName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 126 · prototype

```
FName Optimus::GetMemberPropertyShaderName(UScriptStruct * InStruct,const FProperty * InMemberProperty)
```

[Разбор связанной реализации](symbols-0059.md#sym-58393)

Комментарий исходника

```
Helper function to remove guids from member property names for user defined structs
```

<a id="sym-59227"></a>

## Optimus::ConvertObjectPathToShaderFilePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 129 · prototype

```
void Optimus::ConvertObjectPathToShaderFilePath(FString & InOutPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58397)

Комментарий исходника

```
Helpers to convert UObject path to a virtual shader paths.
```

<a id="sym-59228"></a>

## Optimus::ConvertShaderFilePathToObjectPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 131 · prototype

```
bool Optimus::ConvertShaderFilePathToObjectPath(FString & InOutPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58398)

Комментарий исходника

```
Helpers to convert a virtual shader path back to a UObject path. Returns false if the virtual shader path wasn't recognized as a UObject path.
```

<a id="sym-59229"></a>

## Optimus::GetCookedKernelSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 133 · prototype

```
FString Optimus::GetCookedKernelSource(const FString & InObjectPathName,const FString & InShaderSource,const FString & InKernelName,FIntVector InGroupSize,const TCHAR * InReadNumThreadsPerInvocationFunctionName,const TCHAR * InReadThreadIndexOffsetFunctionName,bool bInIsUnifiedDispatch)
```

[Разбор связанной реализации](symbols-0059.md#sym-58399)

<a id="sym-59230"></a>

## Optimus::GetKernelInternalNamespaceName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 143 · prototype

```
const TCHAR * Optimus::GetKernelInternalNamespaceName()
```

[Разбор связанной реализации](symbols-0059.md#sym-58400)

<a id="sym-59231"></a>

## Optimus::ParseExecutionDomainExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 145 · prototype

```
Expression::FParseResult Optimus::ParseExecutionDomainExpression(const FString & InExpression,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource)
```

[Разбор связанной реализации](symbols-0059.md#sym-58401)

<a id="sym-59232"></a>

## Optimus::IsExecutionDomainUnifiedDispatchOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 150 · prototype

```
TVariant<bool,FText> Optimus::IsExecutionDomainUnifiedDispatchOnly(const FString & InExpression,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource)
```

[Разбор связанной реализации](symbols-0059.md#sym-58403)

<a id="sym-59233"></a>

## Optimus::EvaluateExecutionDomainExpressionParseResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 155 · prototype

```
bool Optimus::EvaluateExecutionDomainExpressionParseResult(const TVariant<Expression::FExpressionObject,Expression::FParseError> & InParseResult,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource,TWeakObjectPtr<const UActorComponent> InWeakComponent,TArray<int32> & OutInvocationThreadCount)
```

[Разбор связанной реализации](symbols-0059.md#sym-58404)

<a id="sym-59234"></a>

## Optimus::FindMovedItemInNameArray

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 162 · prototype

```
bool Optimus::FindMovedItemInNameArray(const TArray<FName> & Old,const TArray<FName> & New,FName & OutSubjectName,FName & OutNextName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58406)

<a id="sym-59235"></a>

## Optimus::GenerateUniqueNameFromExistingNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 164 · prototype

```
FName Optimus::GenerateUniqueNameFromExistingNames(FName InBaseName,const TArray<FName> & InExistingNames)
```

[Разбор связанной реализации](symbols-0059.md#sym-58408)

<a id="sym-59236"></a>

## Optimus::MakeUniqueValueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 166 · prototype

```
FString Optimus::MakeUniqueValueName(const FString & InValueName,int32 InUniqueIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58409)

<a id="sym-59237"></a>

## Optimus::ExtractSourceValueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 167 · prototype

```
FString Optimus::ExtractSourceValueName(const FString & InUniqueValueName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58410)

<a id="sym-59238"></a>

## Optimus::IsSkinWeightProfileAvailable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 169 · prototype

```
bool Optimus::IsSkinWeightProfileAvailable(const FSkeletalMeshLODRenderData & InLODRenderData,FName InSkinWeightProfile)
```

[Разбор связанной реализации](symbols-0059.md#sym-58411)

<a id="sym-59239"></a>

## Optimus::RequestSkinWeightProfileForDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusHelpers.h, строка 171 · prototype

```
void Optimus::RequestSkinWeightProfileForDeformer(USkeletalMeshComponent * InSkeletalMeshComponent,FName InSkinWeightProfile,TOptional<int32> InLOD={})
```

[Разбор связанной реализации](symbols-0059.md#sym-58412)

<a id="sym-59240"></a>

## UOptimusKernelSource::SetSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusKernelSource.h, строка 16 · function

```
void UOptimusKernelSource::SetSource(FString const & InSource)
```

Выполняет присваивание Source из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в Source значение InSource
```

<a id="sym-59241"></a>

## UOptimusKernelSource::GetSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusKernelSource.h, строка 22 · function

```
FString UOptimusKernelSource::GetSource() const
```

AST · строки 22–25

```
24 Возвращает Source
```

<a id="sym-59242"></a>

## UOptimusNode::UOptimusNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 49 · prototype

```
UE_API UOptimusNode::UOptimusNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58414)

<a id="sym-59243"></a>

## UOptimusNode::~UOptimusNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 50 · prototype

```
UE_API UOptimusNode::~UOptimusNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58415)

<a id="sym-59244"></a>

## UOptimusNode::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 56 · prototype

```
FName UOptimusNode::GetNodeCategory() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-59245"></a>

## UOptimusNode::CanUserDeleteNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 59 · function

```
bool UOptimusNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-59246"></a>

## UOptimusNode::RecreatePinsFromPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 62 · function

```
void UOptimusNode::RecreatePinsFromPinDefinitions()
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-59247"></a>

## UOptimusNode::RenamePinFromPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 65 · function

```
void UOptimusNode::RenamePinFromPinDefinition(FName InOld,FName InNew)
```

Границы Ctags · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-59248"></a>

## UOptimusNode::UpdateDisplayNameFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 68 · function

```
void UOptimusNode::UpdateDisplayNameFromDataInterface()
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-59249"></a>

## UOptimusNode::GetNodeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 75 · prototype

```
UE_API FName UOptimusNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58416)

Комментарий исходника

```
Returns the node class name. This name is immutable for the given node class.
@return The node class name.
```

<a id="sym-59250"></a>

## UOptimusNode::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 82 · prototype

```
UE_API FText UOptimusNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58417)

Комментарий исходника

```
Returns the display name to use on the graphical node in the graph editor.
@return The display name to show to the user.
```

<a id="sym-59251"></a>

## UOptimusNode::SetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 89 · prototype

```
UE_API bool UOptimusNode::SetDisplayName(FText InDisplayName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58418)

Комментарий исходника

```
Set the display name for this node.
@param InDisplayName The display name to use. Can not be empty. 
@return true if the call was successful and the node name updated.
```

<a id="sym-59252"></a>

## UOptimusNode::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 95 · prototype

```
UE_API FText UOptimusNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58419)

Комментарий исходника

```
Returns the tool tip.
@return The tool tip to show to the user.
```

<a id="sym-59253"></a>

## UOptimusNode::SetGraphPosition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 103 · prototype

```
UE_API bool UOptimusNode::SetGraphPosition(const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58420)

Комментарий исходника

```
Sets the position in the graph UI that the node should be shown at.
@param InPosition The coordinates of the node's position.
@return true if setting the position was successful.
```

<a id="sym-59254"></a>

## UOptimusNode::GetGraphPosition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 110 · function

```
FVector2D UOptimusNode::GetGraphPosition() const
```

AST · строки 110–110

```
110 Возвращает GraphPosition
```

<a id="sym-59255"></a>

## UOptimusNode::GetNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 117 · prototype

```
UE_API FString UOptimusNode::GetNodePath() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58422)

Комментарий исходника

```
Returns the absolute path of the node. This can be passed to this graph collection root's
IOptimusPathResolver interface to resolve to a node object.
@return The absolute path of this node, rooted within the deformer.
```

<a id="sym-59256"></a>

## UOptimusNode::GetOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 120 · prototype

```
UE_API UOptimusNodeGraph * UOptimusNode::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58423)

Комментарий исходника

```
Returns the owning node graph of this node.
```

<a id="sym-59257"></a>

## UOptimusNode::GetPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 123 · function

```
TArrayView<UOptimusNodePin * const> UOptimusNode::GetPins() const
```

AST · строки 123–123

```
123 Возвращает Pins
```

<a id="sym-59258"></a>

## UOptimusNode::GetPinByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 126 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::GetPinByName(const FName & PinName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58424)

Комментарий исходника

```
Return the pin with a specific name
```

<a id="sym-59259"></a>

## UOptimusNode::GetPinsByDirection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 129 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNode::GetPinsByDirection(EOptimusNodePinDirection InDirection,bool bInRecursive) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58425)

Комментарий исходника

```
Returns the list of pins on this node filtered by direction
```

<a id="sym-59260"></a>

## UOptimusNode::CanConnectPinToPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 139 · prototype

```
UE_API bool UOptimusNode::CanConnectPinToPin(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58426)

Комментарий исходника

```
Preliminary check for whether valid connection can be made between two existing pins.
Can be overridden by derived nodes to add their own additional checks. 
@param InThisNodesPin The pin on this node that about to be connected
@param InOtherNodesPin The pin that is about to be connect to this node
@param OutReason The reason that the connection is cannot be made if it is invalid
@return true if the other Pin can be connected to the specified side of the node.
```

<a id="sym-59261"></a>

## UOptimusNode::CanConnectPinToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 153 · prototype

```
UE_API bool UOptimusNode::CanConnectPinToNode(const UOptimusNodePin * InOtherPin,EOptimusNodePinDirection InConnectionDirection,FString * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58427)

Комментарий исходника

```
Preliminary check for whether valid connection can be made between an existing pin and
a potentially existing pin on this node. 
@param InOtherPin The pin that is about to be connect to this node
@param InConnectionDirection The input/output side of the node to connect
@param OutReason The reason that the connection is cannot be made if it is invalid
@return true if the other Pin can be connected to the specified side of the node.
```

<a id="sym-59262"></a>

## UOptimusNode::GetDiagnosticLevel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 163 · function

```
EOptimusDiagnosticLevel UOptimusNode::GetDiagnosticLevel() const
```

AST · строки 163–163

```
163 Возвращает DiagnosticLevel
```

<a id="sym-59263"></a>

## UOptimusNode::SetDiagnosticLevel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 168 · prototype

```
UE_API void UOptimusNode::SetDiagnosticLevel(EOptimusDiagnosticLevel InDiagnosticLevel)
```

[Разбор связанной реализации](symbols-0059.md#sym-58428)

Комментарий исходника

```
Sets the node diagnostic level (e.g. error state).
```

<a id="sym-59264"></a>

## UOptimusNode::FindPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 174 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::FindPin(const FStringView InPinPath) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58429)

Комментарий исходника

```
Find the pin associated with the given dot-separated pin path.
@param InPinPath The path of the pin.
@return The pin object, if found, otherwise nullptr.
```

<a id="sym-59265"></a>

## UOptimusNode::FindPinFromPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 177 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::FindPinFromPath(const TArray<FName> & InPinPath) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58430)

Комментарий исходника

```
Find the pin from the given path array.
```

<a id="sym-59266"></a>

## UOptimusNode::FindPinFromProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 185 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::FindPinFromProperty(const FProperty * InRootProperty,const FProperty * InSubProperty) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58432)

Комментарий исходника

```
Find the pin associated with the given FProperty object(s).
@param InRootProperty The property representing the pin root we're interested in.
@param InSubProperty The property representing the actual pin the value changed on.
@return The pin object, if found, otherwise nullptr.
```

<a id="sym-59267"></a>

## UOptimusNode::GetAllNodeClasses

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 195 · prototype

```
UE_API TArray<UClass * > UOptimusNode::GetAllNodeClasses()
```

[Разбор связанной реализации](symbols-0059.md#sym-58433)

Комментарий исходника

```
Returns the class of all non-deprecated UOptimusNodeBase nodes that are defined,
in no particular order.
@return List of all classes that derive from UOptimusNodeBase.
```

<a id="sym-59268"></a>

## UOptimusNode::PostCreateNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 201 · prototype

```
UE_API void UOptimusNode::PostCreateNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58435)

Комментарий исходника

```
Called just after the node is created, either via direct creation or deletion undo.
By default it creates the pins representing connectable properties.
```

<a id="sym-59269"></a>

## UOptimusNode::PostDeserializeNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 207 · prototype

```
UE_API void UOptimusNode::PostDeserializeNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58436)

Комментарий исходника

```
Called just after the node is deserialized, either via loading or pasting.
It does not recreate the pins, instead it only initializes transient data.
```

<a id="sym-59270"></a>

## UOptimusNode::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 210 · prototype

```
UE_API void UOptimusNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58437)

Комментарий исходника

```
== UObject overrides
```

<a id="sym-59271"></a>

## UOptimusNode::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 214 · prototype

```
UE_API void UOptimusNode::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58438)

Комментарий исходника

```
Using "final" here to make sure all derive nodes have InitializeTransientData() automatically called on them during PostLoad(),
so please use PostLoadNodeSpecificData instead for any PostLoad fix-ups
```

<a id="sym-59272"></a>

## UOptimusNode::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 217 · prototype

```
UE_API void UOptimusNode::PostLoadNodeSpecificData()
```

[Разбор связанной реализации](symbols-0059.md#sym-58439)

Комментарий исходника

```
Derived nodes should override this function for any PostLoad fix-ups
```

<a id="sym-59273"></a>

## UOptimusNode::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 219 · prototype

```
UE_API void UOptimusNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58440)

<a id="sym-59274"></a>

## UOptimusNode::IsCreatedFromUI

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 220 · function

```
bool UOptimusNode::IsCreatedFromUI() const
```

AST · строки 220–220

```
220 Возвращает bCreatedFromUI
```

<a id="sym-59275"></a>

## UOptimusNode::GetAvailablePinNameStable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 247 · prototype

```
UE_API FName UOptimusNode::GetAvailablePinNameStable(const UObject * InNodeOrPin,FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58434)

Комментарий исходника

```
Returns a unique name for pin. If given the same pins to compare to, the output
name will always be the same, unlike Optimus::GetUniqueNameForScope, which gives
a different name each time it is called, use this function if pin names are generated during
an action instead of prior to an action. Though ideally there should be only one way to generate
pin names
```

<a id="sym-59276"></a>

## UOptimusNode::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 250 · prototype

```
UE_API UOptimusActionStack * UOptimusNode::GetActionStack() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58469)

Комментарий исходника

```
Return the action stack for this node.
```

<a id="sym-59277"></a>

## UOptimusNode::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 253 · prototype

```
UE_API void UOptimusNode::ConstructNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58442)

Комментарий исходника

```
Called when the node is being constructed
```

<a id="sym-59278"></a>

## UOptimusNode::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 256 · prototype

```
UE_API void UOptimusNode::InitializeTransientData()
```

[Разбор связанной реализации](symbols-0059.md#sym-58443)

Комментарий исходника

```
Allows the node to initialize any transient data that can be derived from serialized properties
```

<a id="sym-59279"></a>

## UOptimusNode::InitializePinsDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 259 · function

```
void UOptimusNode::InitializePinsDisplayName()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-59280"></a>

## UOptimusNode::ValidateConnection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 261 · function

```
bool UOptimusNode::ValidateConnection(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–268

```
267 Возвращает true
```

<a id="sym-59281"></a>

## UOptimusNode::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 274 · function

```
TOptional<FText> UOptimusNode::ValidateForCompile(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 274–277

```
276 Возвращает {}
```

<a id="sym-59282"></a>

## UOptimusNode::PreDuplicateRequirementActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 282 · function

```
void UOptimusNode::PreDuplicateRequirementActions(const UOptimusNodeGraph * InTargetGraph,FOptimusCompoundAction * InCompoundAction)
```

AST · строки 282–284

```
284 Пустое тело функции.
```

<a id="sym-59283"></a>

## UOptimusNode::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 286 · prototype

```
UE_API void UOptimusNode::ExportState(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58444)

<a id="sym-59284"></a>

## UOptimusNode::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 287 · prototype

```
UE_API void UOptimusNode::ImportState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58445)

<a id="sym-59285"></a>

## UOptimusNode::EnableDynamicPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 289 · prototype

```
UE_API void UOptimusNode::EnableDynamicPins()
```

[Разбор связанной реализации](symbols-0059.md#sym-58446)

<a id="sym-59286"></a>

## UOptimusNode::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 291 · function

```
void UOptimusNode::OnDataTypeChanged(FName InTypeName)
```

Границы Ctags · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-59287"></a>

## UOptimusNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 293 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddPin(FName InName,EOptimusNodePinDirection InDirection,const FOptimusDataDomain & InDataDomain,FOptimusDataTypeRef InDataType,UOptimusNodePin * InBeforePin=nullptr,UOptimusNodePin * InGroupingPin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58447)

<a id="sym-59288"></a>

## UOptimusNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 303 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddPin(const FOptimusParameterBinding & InBinding,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58448)

Комментарий исходника

```
Add a new pin based on a parameter binding definition. Only allowed for top-level pins.
```

<a id="sym-59289"></a>

## UOptimusNode::AddPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 310 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddPinDirect(FName InName,EOptimusNodePinDirection InDirection,const FOptimusDataDomain & InDataDomain,FOptimusDataTypeRef InDataType,UOptimusNodePin * InBeforePin=nullptr,UOptimusNodePin * InParentPin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58449)

Комментарий исходника

```
Create a pin and add it to the node in the location specified.
```

<a id="sym-59290"></a>

## UOptimusNode::AddPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 320 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddPinDirect(const FOptimusParameterBinding & InBinding,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58450)

Комментарий исходника

```
Add a new pin based on a parameter binding definition. Only allowed for top-level pins.
```

<a id="sym-59291"></a>

## UOptimusNode::AddGroupingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 328 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddGroupingPin(FName InName,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58451)

Комментарий исходника

```
Add a new grouping pin. This is a pin that takes no connections but is shown as
collapsible in the node UI.
```

<a id="sym-59292"></a>

## UOptimusNode::AddGroupingPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 334 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::AddGroupingPinDirect(FName InName,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58452)

<a id="sym-59293"></a>

## UOptimusNode::RemovePin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 341 · prototype

```
UE_API bool UOptimusNode::RemovePin(UOptimusNodePin * InPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58454)

Комментарий исходника

```
Remove a pin.
```

<a id="sym-59294"></a>

## UOptimusNode::RemovePinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 346 · prototype

```
UE_API bool UOptimusNode::RemovePinDirect(UOptimusNodePin * InPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58455)

Комментарий исходника

```
Remove the pin with no undo.
```

<a id="sym-59295"></a>

## UOptimusNode::MovePin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 351 · prototype

```
UE_API bool UOptimusNode::MovePin(UOptimusNodePin * InPinToMove,const UOptimusNodePin * InPinBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58456)

Комментарий исходника

```
Swap two sibling pins
```

<a id="sym-59296"></a>

## UOptimusNode::MovePinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 356 · prototype

```
UE_API bool UOptimusNode::MovePinDirect(UOptimusNodePin * InPinToMove,const UOptimusNodePin * InPinBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58457)

<a id="sym-59297"></a>

## UOptimusNode::MovePinToGroupPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 361 · prototype

```
UE_API bool UOptimusNode::MovePinToGroupPinDirect(UOptimusNodePin * InPinToMove,UOptimusNodePin * InGroupPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58458)

<a id="sym-59298"></a>

## UOptimusNode::SetPinDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 367 · prototype

```
UE_API bool UOptimusNode::SetPinDataType(UOptimusNodePin * InPin,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58459)

Комментарий исходника

```
Set the pin data type.
```

<a id="sym-59299"></a>

## UOptimusNode::SetPinDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 372 · prototype

```
UE_API bool UOptimusNode::SetPinDataTypeDirect(UOptimusNodePin * InPin,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58460)

<a id="sym-59300"></a>

## UOptimusNode::SetPinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 379 · prototype

```
UE_API bool UOptimusNode::SetPinName(UOptimusNodePin * InPin,FName InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58461)

Комментарий исходника

```
FIXME: Hoist to public
```

<a id="sym-59301"></a>

## UOptimusNode::SetPinNameDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 384 · prototype

```
UE_API bool UOptimusNode::SetPinNameDirect(UOptimusNodePin * InPin,FName InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58462)

<a id="sym-59302"></a>

## UOptimusNode::SetGraphPositionDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 392 · prototype

```
UE_API bool UOptimusNode::SetGraphPositionDirect(const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58421)

Комментарий исходника

```
@brief Set a new position of the node in the graph UI.
@param InPosition The coordinates of the new position.
@return true if the position setting was successful (i.e. the coordinates are valid).
```

<a id="sym-59303"></a>

## UOptimusNode::SetPinDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 397 · prototype

```
UE_API bool UOptimusNode::SetPinDataDomain(UOptimusNodePin * InPin,const FOptimusDataDomain & InDataDomain)
```

[Разбор связанной реализации](symbols-0059.md#sym-58463)

Комментарий исходника

```
Set the pin's resource context names.
```

<a id="sym-59304"></a>

## UOptimusNode::SetPinDataDomainDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 402 · prototype

```
UE_API bool UOptimusNode::SetPinDataDomainDirect(UOptimusNodePin * InPin,const FOptimusDataDomain & InDataDomain)
```

[Разбор связанной реализации](symbols-0059.md#sym-58464)

<a id="sym-59305"></a>

## UOptimusNode::SetPinExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 407 · prototype

```
UE_API void UOptimusNode::SetPinExpanded(const UOptimusNodePin * InPin,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0059.md#sym-58465)

<a id="sym-59306"></a>

## UOptimusNode::GetPinExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 408 · prototype

```
UE_API bool UOptimusNode::GetPinExpanded(const UOptimusNodePin * InPin) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58466)

<a id="sym-59307"></a>

## UOptimusNode::InsertPinIntoHierarchy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 414 · prototype

```
UE_API void UOptimusNode::InsertPinIntoHierarchy(UOptimusNodePin * InNewPin,UOptimusNodePin * InParentPin,UOptimusNodePin * InInsertBeforePin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58453)

<a id="sym-59308"></a>

## UOptimusNode::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 420 · prototype

```
UE_API void UOptimusNode::Notify(EOptimusGraphNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58441)

<a id="sym-59309"></a>

## UOptimusNode::CanNotify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 424 · function

```
bool UOptimusNode::CanNotify() const
```

AST · строки 424–427

```
426 Возвращает !bConstructingNode && bSendNotifications
```

<a id="sym-59310"></a>

## UOptimusNode::CreatePinsFromStructLayout

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 430 · prototype

```
UE_API void UOptimusNode::CreatePinsFromStructLayout(const UStruct * InStruct,UOptimusNodePin * InParentPin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58467)

<a id="sym-59311"></a>

## UOptimusNode::CreatePinFromProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode.h, строка 435 · prototype

```
UE_API UOptimusNodePin * UOptimusNode::CreatePinFromProperty(EOptimusNodePinDirection InDirection,const FProperty * InProperty,UOptimusNodePin * InParentPin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58468)

<a id="sym-59312"></a>

## Optimus::IsExecutionGraphType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 60 · function

```
bool Optimus::IsExecutionGraphType(EOptimusNodeGraphType InGraphType)
```

AST · строки 60–65

```
62 Возвращает InGraphType == EOptimusNodeGraphType::Setup || InGraphType == EOptimusNodeGraphType::Update || InGraphType == EOptimusNodeGraphType::ExternalTrigger
```

<a id="sym-59313"></a>

## UOptimusNodeGraph::GetFunctionGraphCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 85 · prototype

```
UE_API FString UOptimusNodeGraph::GetFunctionGraphCollectionPath(const FString & InFunctionName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58470)

Комментарий исходника

```
Function Graphs are addressed in a special way
```

<a id="sym-59314"></a>

## UOptimusNodeGraph::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 92 · prototype

```
UE_API void UOptimusNodeGraph::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58471)

Комментарий исходника

```
Check if the duplication took place at the asset level
if so, we have to recreate all constant/attribute nodes such that their class pointers
don't point to classes in the source asset. This can happen because generated class
in the source package/asset are not duplicated automatically to the new package/asset
```

<a id="sym-59315"></a>

## UOptimusNodeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 94 · prototype

```
UE_API void UOptimusNodeGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58473)

<a id="sym-59316"></a>

## UOptimusNodeGraph::GetParentGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 96 · prototype

```
UE_API UOptimusNodeGraph * UOptimusNodeGraph::GetParentGraph() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58474)

<a id="sym-59317"></a>

## UOptimusNodeGraph::IsValidUserGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 99 · prototype

```
UE_API bool UOptimusNodeGraph::IsValidUserGraphName(const FString & InGraphName,FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58475)

Комментарий исходника

```
Verify if the given name is a valid graph name.
```

<a id="sym-59318"></a>

## UOptimusNodeGraph::ConstructPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 104 · prototype

```
UE_API FString UOptimusNodeGraph::ConstructPath(const FString & GraphPath,const FString & NodeName,const FString & PinPath)
```

[Разбор связанной реализации](symbols-0059.md#sym-58476)

<a id="sym-59319"></a>

## UOptimusNodeGraph::GetGraphType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 107 · function

```
EOptimusNodeGraphType UOptimusNodeGraph::GetGraphType() const
```

AST · строки 107–107

```
107 Возвращает GraphType
```

<a id="sym-59320"></a>

## UOptimusNodeGraph::IsExecutionGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 110 · function

```
bool UOptimusNodeGraph::IsExecutionGraph() const
```

Возвращает результат Optimus::IsExecutionGraphType с аргументами GraphType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Optimus::IsExecutionGraphType(GraphType)
```

<a id="sym-59321"></a>

## UOptimusNodeGraph::IsFunctionGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 116 · function

```
bool UOptimusNodeGraph::IsFunctionGraph() const
```

Результат определяет оператор == для левого операнда GraphType и правого операнда EOptimusNodeGraphType::Function.

AST · строки 116–119

```
118 Возвращает GraphType == EOptimusNodeGraphType::Function
```

<a id="sym-59322"></a>

## UOptimusNodeGraph::IsReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 121 · prototype

```
UE_API bool UOptimusNodeGraph::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58477)

<a id="sym-59323"></a>

## UOptimusNodeGraph::GetGraphIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 124 · prototype

```
UE_API int32 UOptimusNodeGraph::GetGraphIndex() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58478)

<a id="sym-59324"></a>

## UOptimusNodeGraph::GetNotifyDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 130 · prototype

```
UE_API FOptimusGraphNotifyDelegate & UOptimusNodeGraph::GetNotifyDelegate()
```

[Разбор связанной реализации](symbols-0059.md#sym-58479)

Комментарий исходника

```
@brief Returns the modify event object that can listened to in case there are changes
to the graph that need to be reacted to.
@return The node core event object.
```

<a id="sym-59325"></a>

## UOptimusNodeGraph::AddNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 136 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddNode(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58493)

Комментарий исходника

```
TODO: Add magic connection from a pin.
```

<a id="sym-59326"></a>

## UOptimusNodeGraph::AddValueNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 142 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddValueNode(FOptimusDataTypeRef InDataTypeRef,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58494)

<a id="sym-59327"></a>

## UOptimusNodeGraph::AddDataInterfaceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 148 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddDataInterfaceNode(const TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58495)

<a id="sym-59328"></a>

## UOptimusNodeGraph::AddLoopTerminalNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 154 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusNodeGraph::AddLoopTerminalNodes(const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58497)

<a id="sym-59329"></a>

## UOptimusNodeGraph::AddCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 159 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddCommentNode(const FVector2D & InPosition,const FVector2D & InSize,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0059.md#sym-58500)

<a id="sym-59330"></a>

## UOptimusNodeGraph::AddCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 165 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddCommentNode(const FVector2D & InPosition,const FVector2D & InSize,const FLinearColor & InColor,bool bCreatedFromUI)
```

[Разбор связанной реализации](symbols-0059.md#sym-58501)

<a id="sym-59331"></a>

## UOptimusNodeGraph::AddFunctionReferenceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 173 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddFunctionReferenceNode(UOptimusFunctionNodeGraph * InFunctionGraph,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58503)

<a id="sym-59332"></a>

## UOptimusNodeGraph::AddResourceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 179 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddResourceNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58505)

<a id="sym-59333"></a>

## UOptimusNodeGraph::AddResourceGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 184 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddResourceGetNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58507)

<a id="sym-59334"></a>

## UOptimusNodeGraph::AddResourceSetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 189 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddResourceSetNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58509)

<a id="sym-59335"></a>

## UOptimusNodeGraph::AddVariableGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 194 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddVariableGetNode(UOptimusVariableDescription * InVariableDesc,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58511)

<a id="sym-59336"></a>

## UOptimusNodeGraph::AddComponentBindingGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 200 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddComponentBindingGetNode(UOptimusComponentSourceBinding * InComponentBinding,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58513)

<a id="sym-59337"></a>

## UOptimusNodeGraph::RemoveNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 207 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveNode(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58515)

<a id="sym-59338"></a>

## UOptimusNodeGraph::RemoveNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 212 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveNodes(const TArray<UOptimusNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0059.md#sym-58516)

<a id="sym-59339"></a>

## UOptimusNodeGraph::RemoveNodesAndCount

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 216 · prototype

```
UE_API int32 UOptimusNodeGraph::RemoveNodesAndCount(const TArray<UOptimusNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0059.md#sym-58517)

<a id="sym-59340"></a>

## UOptimusNodeGraph::DuplicateNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 221 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::DuplicateNode(UOptimusNode * InNode,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58519)

<a id="sym-59341"></a>

## UOptimusNodeGraph::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 229 · prototype

```
UE_API bool UOptimusNodeGraph::DuplicateNodes(const TArray<UOptimusNode * > & InNodes,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0059.md#sym-58521)

Комментарий исходника

```
Duplicate a collection of nodes from the same graph, using the InPosition position
to be the top-left origin of the pasted nodes.
```

<a id="sym-59342"></a>

## UOptimusNodeGraph::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 233 · prototype

```
UE_API bool UOptimusNodeGraph::DuplicateNodes(const TArray<UOptimusNode * > & InNodes,const FVector2D & InPosition,const FString & InActionName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58522)

<a id="sym-59343"></a>

## UOptimusNodeGraph::AddLink

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 240 · prototype

```
UE_API bool UOptimusNodeGraph::AddLink(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58524)

<a id="sym-59344"></a>

## UOptimusNodeGraph::RemoveLink

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 247 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveLink(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58525)

Комментарий исходника

```
@brief Removes a single link between two nodes.
FIXME: Use UOptimusNodeLink instead.
```

<a id="sym-59345"></a>

## UOptimusNodeGraph::RemoveAllLinks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 253 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveAllLinks(UOptimusNodePin * InNodePin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58526)

Комментарий исходника

```
@brief Removes all links to the given pin, whether it's an input or an output pin.
```

<a id="sym-59346"></a>

## UOptimusNodeGraph::ConvertCustomKernelToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 262 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::ConvertCustomKernelToFunction(UOptimusNode * InCustomKernel)
```

[Разбор связанной реализации](symbols-0059.md#sym-58528)

Комментарий исходника

```
Takes a custom kernel and converts to a packaged function. If the given node is not a
 custom kernel or cannot be converted, a nullptr is returned.
```

<a id="sym-59347"></a>

## UOptimusNodeGraph::ConvertFunctionToCustomKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 268 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::ConvertFunctionToCustomKernel(UOptimusNode * InKernelFunction)
```

[Разбор связанной реализации](symbols-0059.md#sym-58529)

Комментарий исходника

```
Takes a kernel function and unpackages to a custom kernel. If the given node is not a 
 kernel function or cannot be converted, a nullptr is returned.
```

<a id="sym-59348"></a>

## UOptimusNodeGraph::CollapseNodesToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 275 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::CollapseNodesToFunction(const TArray<UOptimusNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0059.md#sym-58530)

Комментарий исходника

```
Take a set of nodes and collapse them into a single function, replacing the given nodes
 with the new function node and returning it. A new function definition is made available
 as a new Function graph in the package.
```

<a id="sym-59349"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 281 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::CollapseNodesToSubGraph(const TArray<UOptimusNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0059.md#sym-58531)

Комментарий исходника

```
Take a set of nodes and collapse them into a subgraph, replacing the given nodes
 with a new subgraph node and returning it.
```

<a id="sym-59350"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 288 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusNodeGraph::ExpandCollapsedNodes(UOptimusNode * InGraphReferenceNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58538)

Комментарий исходника

```
Take a function or subgraph node and expand it in-place, replacing the given function 
 node. The function definition still remains, if a function node was expanded. If a
 sub-graph was expanded, the sub-graph is deleted.
```

<a id="sym-59351"></a>

## UOptimusNodeGraph::ConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 293 · prototype

```
UE_API bool UOptimusNodeGraph::ConvertToFunction(UOptimusNode * InSubGraphNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58543)

Комментарий исходника

```
Take a subgraph node convert it to a function in-place
```

<a id="sym-59352"></a>

## UOptimusNodeGraph::ConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 298 · prototype

```
UE_API bool UOptimusNodeGraph::ConvertToSubGraph(UOptimusNode * InFunctionNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58550)

Комментарий исходника

```
Take a function node convert it to a subgraph node in-place
```

<a id="sym-59353"></a>

## UOptimusNodeGraph::IsCustomKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 304 · prototype

```
UE_API bool UOptimusNodeGraph::IsCustomKernel(UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58557)

Комментарий исходника

```
Returns true if the node in question is a custom kernel node that can be converted to
a kernel function with ConvertCustomKernelToFunction.
```

<a id="sym-59354"></a>

## UOptimusNodeGraph::IsKernelFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 310 · prototype

```
UE_API bool UOptimusNodeGraph::IsKernelFunction(UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58558)

Комментарий исходника

```
Returns true if the node in question is a kernel function node that can be converted to
a custom kernel using ConvertFunctionToCustomKernel.
```

<a id="sym-59355"></a>

## UOptimusNodeGraph::IsFunctionReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 316 · prototype

```
UE_API bool UOptimusNodeGraph::IsFunctionReference(UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58559)

Комментарий исходника

```
Returns true if the node in question is a function reference node that can be expanded 
 into a group of nodes using ExpandFunctionToNodes.
```

<a id="sym-59356"></a>

## UOptimusNodeGraph::IsSubGraphReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 322 · prototype

```
UE_API bool UOptimusNodeGraph::IsSubGraphReference(UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58560)

Комментарий исходника

```
Returns true if the node in question is a function sub-graph node that can be expanded 
 into a group of nodes using ExpandFunctionToNodes.
```

<a id="sym-59357"></a>

## UOptimusNodeGraph::GetNodePair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 326 · prototype

```
UE_API UOptimusNodePair * UOptimusNodeGraph::GetNodePair(const UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58561)

Комментарий исходника

```
Returns the node pair given a IOptimusNodePairProvider
```

<a id="sym-59358"></a>

## UOptimusNodeGraph::GetNodeCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 330 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::GetNodeCounterpart(const UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58562)

Комментарий исходника

```
Returns the paired node for the given IOptimusNodePairProvider
```

<a id="sym-59359"></a>

## UOptimusNodeGraph::GetConnectedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 335 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNodeGraph::GetConnectedPins(const UOptimusNodePin * InNodePin) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58572)

Комментарий исходника

```
Returns all pins that have a _direct_ connection to this pin. If nothing is connected 
to this pin, it returns an empty array.
```

<a id="sym-59360"></a>

## UOptimusNodeGraph::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 342 · prototype

```
UE_API TArray<FOptimusRoutedNodePin> UOptimusNodeGraph::GetConnectedPinsWithRouting(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58573)

Комментарий исходника

```
See UOptimusNodePin::GetConnectedRoutedPins for information on what this function
 does.
```

<a id="sym-59361"></a>

## UOptimusNodeGraph::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 347 · prototype

```
UE_API TArray<FOptimusRoutedNodePin> UOptimusNodeGraph::GetConnectedPinsWithRouting(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext,EOptimusNodePinTraversalDirection Direction) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58574)

<a id="sym-59362"></a>

## UOptimusNodeGraph::GetComponentSourceBindingsForPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 356 · prototype

```
UE_API TSet<UOptimusComponentSourceBinding * > UOptimusNodeGraph::GetComponentSourceBindingsForPin(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58575)

Комментарий исходника

```
Get all unique component bindings that lead to this pin. Note that only pins with a zero or single bindings
 are considered valid. We return all of them however for error messaging.
```

<a id="sym-59363"></a>

## UOptimusNodeGraph::IsPinMutable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 362 · prototype

```
UE_API bool UOptimusNodeGraph::IsPinMutable(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58576)

Комментарий исходника

```
Check if a pin represents time varying data
```

<a id="sym-59364"></a>

## UOptimusNodeGraph::DoesNodeHaveMutableInput

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 368 · prototype

```
UE_API bool UOptimusNodeGraph::DoesNodeHaveMutableInput(const UOptimusNode * InNode,const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58577)

Комментарий исходника

```
Check if a Node has mutable input pins
```

<a id="sym-59365"></a>

## UOptimusNodeGraph::GetLoopEntryTerminalForPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 374 · prototype

```
UE_API TSet<FOptimusRoutedConstNode> UOptimusNodeGraph::GetLoopEntryTerminalForPin(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext={} ) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58578)

Комментарий исходника

```
Gather connected loop entry terminals
```

<a id="sym-59366"></a>

## UOptimusNodeGraph::GetLoopEntryTerminalForNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 380 · prototype

```
UE_API TSet<FOptimusRoutedConstNode> UOptimusNodeGraph::GetLoopEntryTerminalForNode(const UOptimusNode * InNode,const FOptimusPinTraversalContext & InContext={} ) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58579)

Комментарий исходника

```
Gather connected loop entry terminals
```

<a id="sym-59367"></a>

## UOptimusNodeGraph::GetPinLinks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 385 · prototype

```
UE_API TArray<const UOptimusNodeLink * > UOptimusNodeGraph::GetPinLinks(const UOptimusNodePin * InNodePin) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58580)

<a id="sym-59368"></a>

## UOptimusNodeGraph::DoesLinkFormCycle

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 391 · prototype

```
UE_API bool UOptimusNodeGraph::DoesLinkFormCycle(const UOptimusNode * InOutputNode,const UOptimusNode * InInputNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58583)

Комментарий исходника

```
Check to see if connecting these two nodes will form a graph cycle.
@param InOutputNode The node from which the link originates
@param InInputNode The node to which the link ends
@return True if connecting these two nodes will result in a graph cycle.
```

<a id="sym-59369"></a>

## UOptimusNodeGraph::ConnectAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 401 · prototype

```
UE_API bool UOptimusNodeGraph::ConnectAdderPin(IOptimusNodeAdderPinProvider * InTargetNode,const IOptimusNodeAdderPinProvider::FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58527)

Комментарий исходника

```
Add a new pin to the target node with the type of source pin
and connect the source pin to the new pin
@param InTargetNode The node to add the pin to, it has to have an adder pin
@param InSelectedAction The selected action that defines where the new pin should be added
@param InSourcePin The pin to create the new pin and to connect to the new pin
@return True if a new pin is created.
```

<a id="sym-59370"></a>

## UOptimusNodeGraph::GetAllNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 407 · function

```
const TArray<UOptimusNode * > & UOptimusNodeGraph::GetAllNodes() const
```

Границы Ctags · строки 407–407

```
407 Возвращает Nodes
```

<a id="sym-59371"></a>

## UOptimusNodeGraph::GetAllLinks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 408 · function

```
const TArray<UOptimusNodeLink * > & UOptimusNodeGraph::GetAllLinks() const
```

Границы Ctags · строки 408–408

```
408 Возвращает Links
```

<a id="sym-59372"></a>

## UOptimusNodeGraph::GetAllNodePairs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 409 · function

```
const TArray<UOptimusNodePair * > & UOptimusNodeGraph::GetAllNodePairs() const
```

Границы Ctags · строки 409–409

```
409 Возвращает NodePairs
```

<a id="sym-59373"></a>

## UOptimusNodeGraph::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 411 · prototype

```
UE_API UOptimusActionStack * UOptimusNodeGraph::GetActionStack() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58594)

<a id="sym-59374"></a>

## UOptimusNodeGraph::GetCollectionOwner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 414 · prototype

```
UE_API IOptimusNodeGraphCollectionOwner * UOptimusNodeGraph::GetCollectionOwner() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58595)

Комментарий исходника

```
IOptimusNodeGraphCollectionOwner overrides
```

<a id="sym-59375"></a>

## UOptimusNodeGraph::GetCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 415 · prototype

```
UE_API IOptimusNodeGraphCollectionOwner * UOptimusNodeGraph::GetCollectionRoot() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58596)

<a id="sym-59376"></a>

## UOptimusNodeGraph::GetCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 416 · prototype

```
UE_API FString UOptimusNodeGraph::GetCollectionPath() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58597)

<a id="sym-59377"></a>

## UOptimusNodeGraph::GetGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 419 · function

```
const TArray<UOptimusNodeGraph * > & UOptimusNodeGraph::GetGraphs() const
```

Границы Ctags · строки 419–419

```
419 Возвращает SubGraphs
```

<a id="sym-59378"></a>

## UOptimusNodeGraph::FindGraphByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 421 · prototype

```
UE_API UOptimusNodeGraph * UOptimusNodeGraph::FindGraphByName(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58598)

<a id="sym-59379"></a>

## UOptimusNodeGraph::CreateGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 423 · prototype

```
UE_API UOptimusNodeGraph * UOptimusNodeGraph::CreateGraphDirect(EOptimusNodeGraphType InType,FName InName,TOptional<int32> InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58599)

<a id="sym-59380"></a>

## UOptimusNodeGraph::AddGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 427 · prototype

```
UE_API bool UOptimusNodeGraph::AddGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58600)

<a id="sym-59381"></a>

## UOptimusNodeGraph::RemoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 430 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveGraphDirect(UOptimusNodeGraph * InGraph,bool bInDeleteGraph)
```

[Разбор связанной реализации](symbols-0059.md#sym-58601)

<a id="sym-59382"></a>

## UOptimusNodeGraph::MoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 435 · prototype

```
UE_API bool UOptimusNodeGraph::MoveGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

[Разбор связанной реализации](symbols-0059.md#sym-58602)

<a id="sym-59383"></a>

## UOptimusNodeGraph::RenameGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 440 · prototype

```
UE_API bool UOptimusNodeGraph::RenameGraphDirect(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58603)

<a id="sym-59384"></a>

## UOptimusNodeGraph::RenameGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 445 · prototype

```
UE_API bool UOptimusNodeGraph::RenameGraph(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58604)

<a id="sym-59385"></a>

## UOptimusNodeGraph::SetViewLocationAndZoom

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 453 · prototype

```
UE_API void UOptimusNodeGraph::SetViewLocationAndZoom(const FVector2D & InViewLocation,float InViewZoom)
```

[Разбор связанной реализации](symbols-0059.md#sym-58605)

Комментарий исходника

```
Set the graph view location and zoom, to ensure that the view location is stored between sessions and
graph switching.
```

<a id="sym-59386"></a>

## UOptimusNodeGraph::GetViewLocationAndZoom

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 457 · prototype

```
UE_API bool UOptimusNodeGraph::GetViewLocationAndZoom(FVector2D & OutViewLocation,float & OutViewZoom) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58606)

Комментарий исходника

```
Returns the graph view location and zoom, if set. If the location has never been set, this function returns
false and the resulting out values are left undefined.
```

<a id="sym-59387"></a>

## UOptimusNodeGraph::CreateNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 476 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::CreateNodeDirect(const UClass * InNodeClass,FName InName,TFunction<bool (UOptimusNode *)> InConfigureNodeFunc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58563)

Комментарий исходника

```
Direct edit functions. Used by the actions.
```

<a id="sym-59388"></a>

## UOptimusNodeGraph::AddNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 482 · prototype

```
UE_API bool UOptimusNodeGraph::AddNodeDirect(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58564)

<a id="sym-59389"></a>

## UOptimusNodeGraph::RemoveGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 486 · prototype

```
UE_API void UOptimusNodeGraph::RemoveGraph(UOptimusNodeGraph * InNodeGraph)
```

[Разбор связанной реализации](symbols-0059.md#sym-58518)

<a id="sym-59390"></a>

## UOptimusNodeGraph::RemoveNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 491 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveNodeDirect(UOptimusNode * InNode,bool bFailIfLinks=true)
```

[Разбор связанной реализации](symbols-0059.md#sym-58565)

Комментарий исходника

```
Remove a node directly. If a node still has connections this call will fail.
```

<a id="sym-59391"></a>

## UOptimusNodeGraph::AddNodePairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 495 · prototype

```
UE_API bool UOptimusNodeGraph::AddNodePairDirect(UOptimusNode * InFirstNode,UOptimusNode * InSecondNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58566)

<a id="sym-59392"></a>

## UOptimusNodeGraph::RemoveNodePairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 497 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveNodePairDirect(UOptimusNode * InFirstNode,UOptimusNode * InSecondNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58567)

<a id="sym-59393"></a>

## UOptimusNodeGraph::AddLinkDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 499 · prototype

```
UE_API bool UOptimusNodeGraph::AddLinkDirect(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58568)

<a id="sym-59394"></a>

## UOptimusNodeGraph::RemoveLinkDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 501 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveLinkDirect(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58569)

<a id="sym-59395"></a>

## UOptimusNodeGraph::RemoveAllLinksToPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 503 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveAllLinksToPinDirect(UOptimusNodePin * InNodePin)
```

[Разбор связанной реализации](symbols-0059.md#sym-58570)

<a id="sym-59396"></a>

## UOptimusNodeGraph::RemoveAllLinksToNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 505 · prototype

```
UE_API bool UOptimusNodeGraph::RemoveAllLinksToNodeDirect(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0059.md#sym-58571)

<a id="sym-59397"></a>

## UOptimusNodeGraph::SetGraphType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 508 · function

```
void UOptimusNodeGraph::SetGraphType(EOptimusNodeGraphType InType)
```

Выполняет присваивание GraphType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–511

```
510 Записывает в GraphType значение InType
```

<a id="sym-59398"></a>

## UOptimusNodeGraph::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 513 · prototype

```
UE_API void UOptimusNodeGraph::Notify(EOptimusGraphNotifyType InNotifyType,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58585)

<a id="sym-59399"></a>

## UOptimusNodeGraph::GlobalNotify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 514 · prototype

```
UE_API void UOptimusNodeGraph::GlobalNotify(EOptimusGlobalNotifyType InNotifyType,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58586)

<a id="sym-59400"></a>

## UOptimusNodeGraph::GetPathResolver

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 532 · prototype

```
UE_API IOptimusPathResolver * UOptimusNodeGraph::GetPathResolver() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58480)

<a id="sym-59401"></a>

## UOptimusNodeGraph::AddNodeInternal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 534 · prototype

```
UE_API UOptimusNode * UOptimusNodeGraph::AddNodeInternal(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition,TFunction<void (UOptimusNode *)> InNodeConfigFunc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58481)

<a id="sym-59402"></a>

## UOptimusNodeGraph::AddNodePairInternal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 540 · prototype

```
UE_API TArray<UOptimusNode * > UOptimusNodeGraph::AddNodePairInternal(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition,TFunction<void (UOptimusNode *)> InFirstNodeConfigFunc,TFunction<void (UOptimusNode *)> InSecondNodeConfigFunc)
```

[Разбор связанной реализации](symbols-0059.md#sym-58483)

<a id="sym-59403"></a>

## UOptimusNodeGraph::GatherRelatedObjects

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 547 · prototype

```
UE_API void UOptimusNodeGraph::GatherRelatedObjects(const TArray<UOptimusNode * > & InNodes,TArray<UOptimusNode * > & OutNodes,TArray<UOptimusNodePair * > & OutNodePairs,TArray<UOptimusNodeSubGraph * > & OutSubGraphs)
```

[Разбор связанной реализации](symbols-0059.md#sym-58486)

<a id="sym-59404"></a>

## UOptimusNodeGraph::DuplicateSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 554 · prototype

```
UE_API bool UOptimusNodeGraph::DuplicateSubGraph(UOptimusActionStack * InActionStack,const FString & InGraphOwnerPath,UOptimusNodeSubGraph * InSourceSubGraph,FName InNewGraphName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58487)

<a id="sym-59405"></a>

## UOptimusNodeGraph::RemoveNodePairByIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 561 · prototype

```
UE_API void UOptimusNodeGraph::RemoveNodePairByIndex(int32 NodePairIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58581)

<a id="sym-59406"></a>

## UOptimusNodeGraph::RemoveLinkByIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 563 · prototype

```
UE_API void UOptimusNodeGraph::RemoveLinkByIndex(int32 LinkIndex)
```

[Разбор связанной реализации](symbols-0059.md#sym-58582)

<a id="sym-59407"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 572 · prototype

```
UE_API TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToNode(const UOptimusNode * InNode,EOptimusNodePinDirection InDirection) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58587)

Комментарий исходника

```
Returns the indexes of all links that connect to the node. If a direction is specified
then only links coming into the node for that direction will be added (e.g. if Input
is specified, then only links going into the input pins will be considered).
@param InNode The node to retrieve all link connections for.
@param InDirection The pins the links should be connected into, or Unknown if not
direction is not important.
@return A list of indexes into the Links array of links to the given node.
```

<a id="sym-59408"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 578 · prototype

```
UE_API TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToNode(const UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58588)

<a id="sym-59409"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 583 · prototype

```
UE_API TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToPin(const UOptimusNodePin * InNodePin) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58589)

<a id="sym-59410"></a>

## UOptimusNodeGraph::ConstructSubGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 587 · prototype

```
UE_API FString UOptimusNodeGraph::ConstructSubGraphPath(const FString & InSubGraphName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58590)

<a id="sym-59411"></a>

## UOptimusNodeGraph::ConstructSubGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 588 · prototype

```
UE_API FString UOptimusNodeGraph::ConstructSubGraphPath(const FString & InGraphOwnerPath,const FString & InSubGraphName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58591)

<a id="sym-59412"></a>

## UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeGraph.h, строка 590 · prototype

```
UE_API void UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode()
```

[Разбор связанной реализации](symbols-0059.md#sym-58592)

<a id="sym-59413"></a>

## UOptimusNodeLink::UOptimusNodeLink

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeLink.h, строка 17 · prototype

```
UOptimusNodeLink::UOptimusNodeLink()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59414"></a>

## UOptimusNodeLink::GetNodeOutputPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeLink.h, строка 20 · function

```
UOptimusNodePin * UOptimusNodeLink::GetNodeOutputPin() const
```

AST · строки 20–20

```
20 Возвращает NodeOutputPin
```

<a id="sym-59415"></a>

## UOptimusNodeLink::GetNodeInputPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeLink.h, строка 23 · function

```
UOptimusNodePin * UOptimusNodeLink::GetNodeInputPin() const
```

AST · строки 23–23

```
23 Возвращает NodeInputPin
```

<a id="sym-59416"></a>

## UOptimusNodePair::UOptimusNodePair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 19 · prototype

```
UOptimusNodePair::UOptimusNodePair()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59417"></a>

## UOptimusNodePair::GetFirst

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 22 · function

```
UOptimusNode * UOptimusNodePair::GetFirst() const
```

AST · строки 22–22

```
22 Возвращает First
```

<a id="sym-59418"></a>

## UOptimusNodePair::GetSecond

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 25 · function

```
UOptimusNode * UOptimusNodePair::GetSecond() const
```

AST · строки 25–25

```
25 Возвращает Second
```

<a id="sym-59419"></a>

## UOptimusNodePair::Contains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 27 · prototype

```
UE_API bool UOptimusNodePair::Contains(const UOptimusNode * InFirst,const UOptimusNode * InSecond) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58607)

<a id="sym-59420"></a>

## UOptimusNodePair::Contains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 29 · prototype

```
UE_API bool UOptimusNodePair::Contains(const UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58608)

<a id="sym-59421"></a>

## UOptimusNodePair::GetNodeCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePair.h, строка 31 · prototype

```
UE_API UOptimusNode * UOptimusNodePair::GetNodeCounterpart(const UOptimusNode * InNode) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58609)

<a id="sym-59422"></a>

## UOptimusNodePin::UOptimusNodePin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 43 · prototype

```
UOptimusNodePin::UOptimusNodePin()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59423"></a>

## UOptimusNodePin::GetDirection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 47 · function

```
EOptimusNodePinDirection UOptimusNodePin::GetDirection() const
```

AST · строки 47–47

```
47 Возвращает Direction
```

<a id="sym-59424"></a>

## UOptimusNodePin::IsGroupingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 50 · function

```
bool UOptimusNodePin::IsGroupingPin() const
```

AST · строки 50–50

```
50 Возвращает bIsGroupingPin
```

<a id="sym-59425"></a>

## UOptimusNodePin::GetParentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 53 · prototype

```
UE_API UOptimusNodePin * UOptimusNodePin::GetParentPin()
```

[Разбор связанной реализации](symbols-0059.md#sym-58610)

Комментарий исходника

```
Returns the parent pin of this pin, or nullptr if it is the top-most pin.
```

<a id="sym-59426"></a>

## UOptimusNodePin::GetParentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 54 · prototype

```
UE_API const UOptimusNodePin * UOptimusNodePin::GetParentPin() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58611)

<a id="sym-59427"></a>

## UOptimusNodePin::GetNextPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 57 · prototype

```
UE_API UOptimusNodePin * UOptimusNodePin::GetNextPin()
```

[Разбор связанной реализации](symbols-0059.md#sym-58612)

Комментарий исходника

```
Returns the next sibling of this pin, or nullptr if it is the last pin of its siblings.
```

<a id="sym-59428"></a>

## UOptimusNodePin::GetNextPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 58 · prototype

```
UE_API const UOptimusNodePin * UOptimusNodePin::GetNextPin() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58613)

<a id="sym-59429"></a>

## UOptimusNodePin::GetRootPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 61 · prototype

```
UE_API UOptimusNodePin * UOptimusNodePin::GetRootPin()
```

[Разбор связанной реализации](symbols-0059.md#sym-58614)

Комментарий исходника

```
Returns the root pin of this pin hierarchy.
```

<a id="sym-59430"></a>

## UOptimusNodePin::GetRootPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 62 · prototype

```
UE_API const UOptimusNodePin * UOptimusNodePin::GetRootPin() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58615)

<a id="sym-59431"></a>

## UOptimusNodePin::GetOwningNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 65 · prototype

```
UE_API UOptimusNode * UOptimusNodePin::GetOwningNode() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58616)

Комментарий исходника

```
Returns the owning node of this pin and all its ancestors and children.
```

<a id="sym-59432"></a>

## UOptimusNodePin::GetPinNamePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 69 · prototype

```
UE_API TArray<FName> UOptimusNodePin::GetPinNamePath() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58617)

Комментарий исходника

```
Returns the array of pin names from the root pin to this pin. Can be used to to
easily traverse the pin hierarchy.
```

<a id="sym-59433"></a>

## UOptimusNodePin::GetUniqueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 73 · prototype

```
UE_API FName UOptimusNodePin::GetUniqueName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58618)

Комментарий исходника

```
Returns a unique name for this pin within the namespace of the owning node.
E.g: Direction.X
```

<a id="sym-59434"></a>

## UOptimusNodePin::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 76 · prototype

```
UE_API FText UOptimusNodePin::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58620)

Комментарий исходника

```
Returns a user-friendly display name for this pin
```

<a id="sym-59435"></a>

## UOptimusNodePin::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 79 · prototype

```
UE_API FText UOptimusNodePin::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58621)

Комментарий исходника

```
Returns a tooltip to use when hovering over the pin in the graph
```

<a id="sym-59436"></a>

## UOptimusNodePin::GetPinPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 83 · prototype

```
UE_API FString UOptimusNodePin::GetPinPath() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58622)

Комментарий исходника

```
Returns the path of the pin from the graph collection owner root.
E.g: SetupGraph/LinearBlendSkinning1.Direction.X
```

<a id="sym-59437"></a>

## UOptimusNodePin::SetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 86 · prototype

```
UE_API bool UOptimusNodePin::SetDisplayName(const FName & InDisplayName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58646)

Комментарий исходника

```
Set the display name of the node pin
```

<a id="sym-59438"></a>

## UOptimusNodePin::GetPinNamePathFromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 89 · prototype

```
UE_API TArray<FName> UOptimusNodePin::GetPinNamePathFromString(const FStringView InPinPathString)
```

[Разбор связанной реализации](symbols-0059.md#sym-58623)

Комментарий исходника

```
Returns a pin path from a string. Returns an empty array if string is invalid or empty.
```

<a id="sym-59439"></a>

## UOptimusNodePin::GetDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 92 · function

```
FOptimusDataTypeHandle UOptimusNodePin::GetDataType() const
```

Возвращает результат DataType.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает DataType.Resolve()
```

<a id="sym-59440"></a>

## UOptimusNodePin::GetDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 95 · function

```
const FOptimusDataDomain & UOptimusNodePin::GetDataDomain() const
```

Границы Ctags · строки 95–95

```
95 Возвращает DataDomain
```

<a id="sym-59441"></a>

## UOptimusNodePin::GetComponentSourceBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 99 · prototype

```
UE_API TSet<UOptimusComponentSourceBinding * > UOptimusNodePin::GetComponentSourceBindings(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58624)

Комментарий исходника

```
Return all component source bindings that flow into pin.
```

<a id="sym-59442"></a>

## UOptimusNodePin::GetComponentSourceBindingsRecursively

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 103 · prototype

```
UE_API TSet<UOptimusComponentSourceBinding * > UOptimusNodePin::GetComponentSourceBindingsRecursively(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58625)

Комментарий исходника

```
Return all component source bindings that flow into this input pin and its sub-pins.
```

<a id="sym-59443"></a>

## UOptimusNodePin::IsMutable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 107 · prototype

```
UE_API bool UOptimusNodePin::IsMutable(const FOptimusPinTraversalContext & InContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58626)

Комментарий исходника

```
Whether the data presented by the pin can change over time
```

<a id="sym-59444"></a>

## UOptimusNodePin::GetPropertyFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 113 · prototype

```
UE_API FProperty * UOptimusNodePin::GetPropertyFromPin() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58627)

Комментарий исходника

```
Returns the FProperty object for this pin. This can be used to directly address the
node data represented by this pin. Not all pins have an underlying resource so this can
return nullptr.
```

<a id="sym-59445"></a>

## UOptimusNodePin::GetValueAsString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 116 · prototype

```
UE_API FString UOptimusNodePin::GetValueAsString() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58629)

Комментарий исходника

```
Returns the current value of this pin, including sub-values if necessary, as a string.
```

<a id="sym-59446"></a>

## UOptimusNodePin::SetValueFromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 119 · prototype

```
UE_API bool UOptimusNodePin::SetValueFromString(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58630)

Комментарий исходника

```
Sets the value of this pin from a value string in an undoable fashion.
```

<a id="sym-59447"></a>

## UOptimusNodePin::SetValueFromStringDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 123 · prototype

```
UE_API bool UOptimusNodePin::SetValueFromStringDirect(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58631)

Комментарий исходника

```
Sets the value of this pin from a value string with no undo (although if a transaction
bracket is open, it will receive the modification).
```

<a id="sym-59448"></a>

## UOptimusNodePin::GetSubPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 127 · function

```
TArrayView<const TObjectPtr<UOptimusNodePin>> UOptimusNodePin::GetSubPins() const
```

Возвращает результат MakeArrayView с аргументами SubPins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает MakeArrayView(SubPins)
```

<a id="sym-59449"></a>

## UOptimusNodePin::GetSubPinsRecursively

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 131 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNodePin::GetSubPinsRecursively(bool bInIncludeThisPin=false) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58633)

Комментарий исходника

```
Returns all sub-pins of this pin, recursively. In the returned list, the parent pins
are listed before their child pins.
```

<a id="sym-59450"></a>

## UOptimusNodePin::GetConnectedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 136 · prototype

```
UE_API TArray<UOptimusNodePin * > UOptimusNodePin::GetConnectedPins() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58634)

Комментарий исходника

```
Returns all pins that have a _direct_ connection to this pin. If nothing is connected 
to this pin, it returns an empty array.
```

<a id="sym-59451"></a>

## UOptimusNodePin::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 148 · prototype

```
UE_API TArray<FOptimusRoutedNodePin> UOptimusNodePin::GetConnectedPinsWithRouting(const FOptimusPinTraversalContext & InContext={} ) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58635)

Комментарий исходника

```
Returns all pins that are connected to working nodes, traversing fully through any 
 router nodes. This is so that we can get a connection to an actual non-routing,
 working node. If there are no connections to this pin, it returns an empty array.
 Any connections that don't lead to a non-routing node are ignored.
 The routing assumes that we do not go higher up in the graph stack than the level
 at which we started (i.e. if this is called on a node inside of a sub-graph with
 an empty traversal context, and the connection leads to a return node and up into the
 graph that has a reference to that sub-graph, there are no more context levels to peel
 off and the connection will _not_ be included).
```

<a id="sym-59452"></a>

## UOptimusNodePin::CanCannect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 157 · prototype

```
UE_API bool UOptimusNodePin::CanCannect(const UOptimusNodePin * InOtherPin,FString * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58636)

Комментарий исходника

```
Ask this pin if it allows a connection from the other pin.
@param InOtherPin The other pin to connect to/from
@param OutReason An optional string that will contain the reason why the connection
cannot be made if this function returns false.
@return True if the connection can be made, false otherwise.
```

<a id="sym-59453"></a>

## UOptimusNodePin::SetIsExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 161 · prototype

```
UE_API void UOptimusNodePin::SetIsExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0059.md#sym-58637)

Комментарий исходника

```
Set the expansion state of this pin. This is purely driven by the UI and is not
an undoable operation. No notifications are sent if the state changes.
```

<a id="sym-59454"></a>

## UOptimusNodePin::GetIsExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 164 · prototype

```
UE_API bool UOptimusNodePin::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58638)

Комментарий исходника

```
Returns the stored expansion state
```

<a id="sym-59455"></a>

## UOptimusNodePin::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 167 · prototype

```
UE_API void UOptimusNodePin::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58639)

Комментарий исходника

```
UObject overrides
```

<a id="sym-59456"></a>

## UOptimusNodePin::InitializeWithData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 172 · prototype

```
UE_API void UOptimusNodePin::InitializeWithData(EOptimusNodePinDirection InDirection,FOptimusDataDomain InDataDomain,FOptimusDataTypeRef InDataTypeRef)
```

[Разбор связанной реализации](symbols-0059.md#sym-58640)

Комментарий исходника

```
Initialize the pin data from the given direction and property.
```

<a id="sym-59457"></a>

## UOptimusNodePin::InitializeWithGrouping

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 178 · prototype

```
UE_API void UOptimusNodePin::InitializeWithGrouping(EOptimusNodePinDirection InDirection)
```

[Разбор связанной реализации](symbols-0059.md#sym-58641)

<a id="sym-59458"></a>

## UOptimusNodePin::AddSubPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 182 · prototype

```
UE_API void UOptimusNodePin::AddSubPin(UOptimusNodePin * InSubPin,UOptimusNodePin * InBeforePin=nullptr)
```

[Разбор связанной реализации](symbols-0059.md#sym-58642)

<a id="sym-59459"></a>

## UOptimusNodePin::ClearSubPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 186 · prototype

```
UE_API void UOptimusNodePin::ClearSubPins()
```

[Разбор связанной реализации](symbols-0059.md#sym-58643)

<a id="sym-59460"></a>

## UOptimusNodePin::SetDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 188 · prototype

```
UE_API bool UOptimusNodePin::SetDataType(FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58644)

<a id="sym-59461"></a>

## UOptimusNodePin::SetName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 192 · prototype

```
UE_API bool UOptimusNodePin::SetName(FName InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58645)

<a id="sym-59462"></a>

## UOptimusNodePin::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 195 · prototype

```
UE_API void UOptimusNodePin::Notify(EOptimusGraphNotifyType InNotifyType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58647)

<a id="sym-59463"></a>

## UOptimusNodePin::GetPropertyValuePtr

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 198 · prototype

```
UE_API uint8 * UOptimusNodePin::GetPropertyValuePtr() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58628)

<a id="sym-59464"></a>

## UOptimusNodePin::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 200 · prototype

```
UE_API UOptimusActionStack * UOptimusNodePin::GetActionStack() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58648)

<a id="sym-59465"></a>

## UOptimusNodePin::VerifyValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodePin.h, строка 202 · prototype

```
UE_API bool UOptimusNodePin::VerifyValue(const FString & InStringValue) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58632)

<a id="sym-59466"></a>

## UOptimusNodeSubGraph::UOptimusNodeSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 28 · prototype

```
UE_API UOptimusNodeSubGraph::UOptimusNodeSubGraph()
```

[Разбор связанной реализации](symbols-0059.md#sym-58649)

<a id="sym-59467"></a>

## UOptimusNodeSubGraph::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 31 · prototype

```
UE_API FString UOptimusNodeSubGraph::GetBindingDeclaration(FName BindingName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58650)

Комментарий исходника

```
IOptimusParameterBindingProvider
```

<a id="sym-59468"></a>

## UOptimusNodeSubGraph::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 32 · prototype

```
UE_API bool UOptimusNodeSubGraph::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58651)

<a id="sym-59469"></a>

## UOptimusNodeSubGraph::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 33 · prototype

```
UE_API bool UOptimusNodeSubGraph::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58652)

<a id="sym-59470"></a>

## UOptimusNodeSubGraph::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 34 · prototype

```
UE_API EOptimusDataTypeUsageFlags UOptimusNodeSubGraph::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58653)

<a id="sym-59471"></a>

## UOptimusNodeSubGraph::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 36 · prototype

```
UE_API UOptimusComponentSourceBinding * UOptimusNodeSubGraph::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58654)

<a id="sym-59472"></a>

## UOptimusNodeSubGraph::GetTerminalNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 38 · prototype

```
UE_API UOptimusNode_GraphTerminal * UOptimusNodeSubGraph::GetTerminalNode(EOptimusTerminalType InTerminalType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58655)

<a id="sym-59473"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 40 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingArrayPasted,FName)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingArrayPasted,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59474"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 41 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingValueChanged,FName)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingValueChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59475"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 42 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingArrayItemAdded,FName)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingArrayItemAdded,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59476"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 43 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingArrayItemRemoved,FName)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingArrayItemRemoved,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59477"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 44 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingArrayCleared,FName)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingArrayCleared,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59478"></a>

## UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 45 · prototype

```
UOptimusNodeSubGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingArrayItemMoved,FName)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingArrayItemMoved,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59479"></a>

## UOptimusNodeSubGraph::GetOnBindingArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 47 · function

```
FOnBindingArrayPasted & UOptimusNodeSubGraph::GetOnBindingArrayPasted()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnBindingArrayPastedDelegate
```

<a id="sym-59480"></a>

## UOptimusNodeSubGraph::GetOnBindingValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 48 · function

```
FOnBindingValueChanged & UOptimusNodeSubGraph::GetOnBindingValueChanged()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnBindingValueChangedDelegate
```

<a id="sym-59481"></a>

## UOptimusNodeSubGraph::GetOnBindingArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 49 · function

```
FOnBindingArrayItemAdded & UOptimusNodeSubGraph::GetOnBindingArrayItemAdded()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnBindingArrayItemAddedDelegate
```

<a id="sym-59482"></a>

## UOptimusNodeSubGraph::GetOnBindingArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 50 · function

```
FOnBindingArrayItemRemoved & UOptimusNodeSubGraph::GetOnBindingArrayItemRemoved()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnBindingArrayItemRemovedDelegate
```

<a id="sym-59483"></a>

## UOptimusNodeSubGraph::GetOnBindingArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 51 · function

```
FOnBindingArrayCleared & UOptimusNodeSubGraph::GetOnBindingArrayCleared()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnBindingArrayClearedDelegate
```

<a id="sym-59484"></a>

## UOptimusNodeSubGraph::GetOnBindingArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 52 · function

```
FOnBindingArrayItemMoved & UOptimusNodeSubGraph::GetOnBindingArrayItemMoved()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnBindingArrayItemMovedDelegate
```

<a id="sym-59485"></a>

## UOptimusNodeSubGraph::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 56 · prototype

```
UE_API void UOptimusNodeSubGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58656)

Комментарий исходника

```
UObject overrides
```

<a id="sym-59486"></a>

## UOptimusNodeSubGraph::SanitizeBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 69 · prototype

```
UE_API void UOptimusNodeSubGraph::SanitizeBinding(FOptimusParameterBinding & InOutBinding,FName InOldName,bool bInAllowParameter)
```

[Разбор связанной реализации](symbols-0059.md#sym-58657)

<a id="sym-59487"></a>

## UOptimusNodeSubGraph::GetSanitizedBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 70 · prototype

```
UE_API FName UOptimusNodeSubGraph::GetSanitizedBindingName(FName InNewName,FName InOldName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58658)

<a id="sym-59488"></a>

## UOptimusNodeSubGraph::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 74 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58659)

<a id="sym-59489"></a>

## UOptimusNodeSubGraph::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 75 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58660)

<a id="sym-59490"></a>

## UOptimusNodeSubGraph::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 76 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58661)

<a id="sym-59491"></a>

## UOptimusNodeSubGraph::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 77 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58662)

<a id="sym-59492"></a>

## UOptimusNodeSubGraph::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 78 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58663)

<a id="sym-59493"></a>

## UOptimusNodeSubGraph::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNodeSubGraph.h, строка 79 · prototype

```
UE_API void UOptimusNodeSubGraph::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58664)

<a id="sym-59494"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOptimusCommentNodePropertyChanged,UOptimusNode_Comment *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOptimusCommentNodePropertyChanged,UOptimusNode_Comment *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59495"></a>

## UOptimusNode_Comment::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 26 · prototype

```
UE_API void UOptimusNode_Comment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58665)

<a id="sym-59496"></a>

## UOptimusNode_Comment::GetNodeCategory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 29 · function

```
FName UOptimusNode_Comment::GetNodeCategory() const
```

AST · строки 29–29

```
29 Возвращает NAME_None
```

<a id="sym-59497"></a>

## UOptimusNode_Comment::SetSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 31 · prototype

```
UE_API bool UOptimusNode_Comment::SetSize(const UE::Slate::FDeprecateVector2DParameter & InSize)
```

[Разбор связанной реализации](symbols-0059.md#sym-58666)

<a id="sym-59498"></a>

## UOptimusNode_Comment::GetSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 32 · function

```
const UE::Slate::FDeprecateVector2DResult & UOptimusNode_Comment::GetSize()
```

Границы Ctags · строки 32–32

```
32 Возвращает Size
```

<a id="sym-59499"></a>

## UOptimusNode_Comment::SetComment

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 33 · prototype

```
UE_API void UOptimusNode_Comment::SetComment(const FString & InNewComment)
```

[Разбор связанной реализации](symbols-0059.md#sym-58668)

<a id="sym-59500"></a>

## UOptimusNode_Comment::GetComment

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 34 · function

```
const FString & UOptimusNode_Comment::GetComment()
```

Границы Ctags · строки 34–34

```
34 Возвращает Comment
```

<a id="sym-59501"></a>

## UOptimusNode_Comment::GetOnPropertyChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 36 · function

```
FOnOptimusCommentNodePropertyChanged & UOptimusNode_Comment::GetOnPropertyChanged()
```

Границы Ctags · строки 36–36

```
36 Возвращает OnPropertyChangedDelegate
```

<a id="sym-59502"></a>

## UOptimusNode_Comment::SetSizeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusNode_Comment.h, строка 61 · prototype

```
UE_API bool UOptimusNode_Comment::SetSizeDirect(const FVector2f & InNewSize)
```

[Разбор связанной реализации](symbols-0059.md#sym-58667)

<a id="sym-59503"></a>

## FOptimusObjectVersion::FOptimusObjectVersion

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusObjectVersion.h, строка 11 · prototype

```
FOptimusObjectVersion::FOptimusObjectVersion()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-59504"></a>

## UOptimusResourceDescription::UOptimusResourceDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 29 · prototype

```
UOptimusResourceDescription::UOptimusResourceDescription()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59505"></a>

## UOptimusResourceDescription::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 33 · prototype

```
UE_API UOptimusDeformer * UOptimusResourceDescription::GetOwningDeformer() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58669)

Комментарий исходника

```
FIXME: Move to interface-based system.
```

<a id="sym-59506"></a>

## UOptimusResourceDescription::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 36 · prototype

```
UE_API int32 UOptimusResourceDescription::GetIndex() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58670)

Комментарий исходника

```
Returns the index of the variable within the container
```

<a id="sym-59507"></a>

## UOptimusResourceDescription::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 57 · prototype

```
UE_API void UOptimusResourceDescription::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58671)

Комментарий исходника

```
UObject overrides
```

<a id="sym-59508"></a>

## UOptimusResourceDescription::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 59 · prototype

```
UE_API void UOptimusResourceDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58672)

<a id="sym-59509"></a>

## UOptimusResourceDescription::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 60 · prototype

```
UE_API void UOptimusResourceDescription::PreEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58673)

<a id="sym-59510"></a>

## UOptimusResourceDescription::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 61 · prototype

```
UE_API void UOptimusResourceDescription::PostEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58674)

<a id="sym-59511"></a>

## UOptimusResourceDescription::IsValidComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 64 · prototype

```
UE_API bool UOptimusResourceDescription::IsValidComponentBinding() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58675)

<a id="sym-59512"></a>

## UOptimusResourceDescription::GetDataDomainFromComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusResourceDescription.h, строка 65 · prototype

```
UE_API FOptimusDataDomain UOptimusResourceDescription::GetDataDomainFromComponentBinding() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58676)

<a id="sym-59513"></a>

## UOptimusSource::SetSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 19 · prototype

```
UE_API void UOptimusSource::SetSource(const FString & InText)
```

[Разбор связанной реализации](symbols-0059.md#sym-58689)

<a id="sym-59514"></a>

## UOptimusSource::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 21 · prototype

```
UE_API void UOptimusSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58690)

<a id="sym-59515"></a>

## UOptimusSource::GetSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 25 · function

```
FString UOptimusSource::GetSource() const
```

AST · строки 25–25

```
25 Возвращает SourceText
```

<a id="sym-59516"></a>

## UOptimusSource::GetVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 26 · prototype

```
UE_API FString UOptimusSource::GetVirtualPath() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58691)

<a id="sym-59517"></a>

## UOptimusSource::GetNameForShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 31 · prototype

```
UE_API FString UOptimusSource::GetNameForShaderTextEditor() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58692)

<a id="sym-59518"></a>

## UOptimusSource::GetDeclarations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 32 · function

```
FString UOptimusSource::GetDeclarations() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FString()
```

<a id="sym-59519"></a>

## UOptimusSource::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 33 · function

```
FString UOptimusSource::GetShaderText() const
```

AST · строки 33–33

```
33 Возвращает SourceText
```

<a id="sym-59520"></a>

## UOptimusSource::SetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 34 · function

```
void UOptimusSource::SetShaderText(const FString & InText)
```

Передаёт управление SetSource с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает SetSource(InText)
```

<a id="sym-59521"></a>

## UOptimusSource::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusSource.h, строка 35 · prototype

```
UE_API bool UOptimusSource::IsShaderTextReadOnly() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58693)

<a id="sym-59522"></a>

## FOptimusValidatedName::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 26 · prototype

```
UE_API bool FOptimusValidatedName::IsValid(FString const & InName,FText * OutReason,FText const * InErrorCtx)
```

[Разбор связанной реализации](symbols-0059.md#sym-58694)

Комментарий исходника

```
Our default validation function. 
Returns true if InName is valid.
```

<a id="sym-59523"></a>

## FOptimusValidatedName::SerializeFromMismatchedTag

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 32 · prototype

```
UE_API bool FOptimusValidatedName::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0059.md#sym-58695)

Комментарий исходника

```
Allow serialization from a legacy FName or FString. 
Makes it easy to convert FName -> FOptimusValidateName.
```

<a id="sym-59524"></a>

## FOptimusValidatedName::operator FName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 35 · function

```
FOptimusValidatedName::operator FName() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Name
```

<a id="sym-59525"></a>

## FOptimusValidatedName::operator =

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 36 · function

```
FOptimusValidatedName & FOptimusValidatedName::operator =(FName const & RHS)
```

Границы Ctags · строки 36–36

```
36 Записывает в Name значение RHS
36 Возвращает *this
```

<a id="sym-59526"></a>

## FOptimusValidatedName::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 37 · function

```
bool FOptimusValidatedName::operator ==(FName const & RHS) const
```

Результат определяет оператор == для левого операнда Name и правого операнда RHS.

AST · строки 37–37

```
37 Возвращает Name == RHS
```

<a id="sym-59527"></a>

## FOptimusValidatedName::operator !=

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 38 · function

```
bool FOptimusValidatedName::operator !=(FName const & RHS) const
```

Результат определяет оператор != для левого операнда Name и правого операнда RHS.

AST · строки 38–38

```
38 Возвращает Name != RHS
```

<a id="sym-59528"></a>

## FOptimusValidatedName::ToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValidatedName.h, строка 39 · function

```
FString FOptimusValidatedName::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Name.ToString()
```

<a id="sym-59529"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValue.h, строка 15 · prototype

```
ENUM_CLASS_FLAGS(EOptimusValueUsage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-59530"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValue.h, строка 36 · function

```
uint32 GetTypeHash(const FOptimusValueIdentifier & InIdentifier)
```

AST · строки 36–39

```
38 Возвращает HashCombineFast(GetTypeHash(InIdentifier.Type), GetTypeHash(InIdentifier.Name))
```

<a id="sym-59531"></a>

## FOptimusValueIdentifier::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValue.h, строка 41 · function

```
bool FOptimusValueIdentifier::operator ==(FOptimusValueIdentifier const & InOther) const
```

AST · строки 41–44

```
43 Возвращает Type == InOther.Type && Name == InOther.Name
```

<a id="sym-59532"></a>

## UOptimusValueContainerGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 34 · prototype

```
UE_API void UOptimusValueContainerGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0059.md#sym-58696)

Комментарий исходника

```
UClass overrides
```

<a id="sym-59533"></a>

## UOptimusValueContainerGeneratorClass::GetClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 36 · prototype

```
UE_API UClass * UOptimusValueContainerGeneratorClass::GetClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58697)

<a id="sym-59534"></a>

## UOptimusValueContainerGeneratorClass::RefreshClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 41 · prototype

```
UE_API UClass * UOptimusValueContainerGeneratorClass::RefreshClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58698)

<a id="sym-59535"></a>

## UOptimusValueContainer::MakeValueContainerStruct

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 58 · prototype

```
UE_API FOptimusValueContainerStruct UOptimusValueContainer::MakeValueContainerStruct()
```

[Разбор связанной реализации](symbols-0059.md#sym-58701)

Комментарий исходника

```
Convert to the newer container type
```

<a id="sym-59536"></a>

## UOptimusValueContainer::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 61 · prototype

```
UE_API void UOptimusValueContainer::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58699)

<a id="sym-59537"></a>

## UOptimusValueContainer::MakeValueContainer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 63 · prototype

```
UOptimusValueContainer * UOptimusValueContainer::MakeValueContainer(UObject * InOwner,FOptimusDataTypeRef InDataTypeRef)
```

[Разбор связанной реализации](symbols-0059.md#sym-58700)

<a id="sym-59538"></a>

## UOptimusValueContainer::GetValueType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 65 · prototype

```
FOptimusDataTypeRef UOptimusValueContainer::GetValueType() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58702)

<a id="sym-59539"></a>

## UOptimusValueContainer::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainer.h, строка 66 · prototype

```
FShaderValueContainer UOptimusValueContainer::GetShaderValue() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58703)

<a id="sym-59540"></a>

## FOptimusValueContainerStruct::IsInitialized

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 19 · prototype

```
bool FOptimusValueContainerStruct::IsInitialized() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58704)

<a id="sym-59541"></a>

## FOptimusValueContainerStruct::SetType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 20 · prototype

```
void FOptimusValueContainerStruct::SetType(FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58705)

<a id="sym-59542"></a>

## FOptimusValueContainerStruct::SetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 21 · prototype

```
void FOptimusValueContainerStruct::SetValue(FOptimusDataTypeRef InDataType,TArrayView<const uint8> InValue)
```

[Разбор связанной реализации](symbols-0059.md#sym-58706)

<a id="sym-59543"></a>

## FOptimusValueContainerStruct::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 22 · prototype

```
FShaderValueContainer FOptimusValueContainerStruct::GetShaderValue(FOptimusDataTypeRef InDataType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58707)

<a id="sym-59544"></a>

## FOptimusValueContainerStruct::GetValueAsString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 23 · prototype

```
FString FOptimusValueContainerStruct::GetValueAsString() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58708)

<a id="sym-59545"></a>

## FOptimusValueContainerStruct::GetValueProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 26 · prototype

```
const FProperty * FOptimusValueContainerStruct::GetValueProperty() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58709)

<a id="sym-59546"></a>

## FOptimusValueContainerStruct::GetValueMemory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusValueContainerStruct.h, строка 27 · prototype

```
const uint8 * FOptimusValueContainerStruct::GetValueMemory() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58710)

<a id="sym-59547"></a>

## FOptimusVariableMetaDataEntry::FOptimusVariableMetaDataEntry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 27 · function

```
FOptimusVariableMetaDataEntry::FOptimusVariableMetaDataEntry()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-59548"></a>

## FOptimusVariableMetaDataEntry::FOptimusVariableMetaDataEntry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 28 · function

```
FOptimusVariableMetaDataEntry::FOptimusVariableMetaDataEntry(FName InKey,FString && InValue)
```

AST · строки 28–30

```
29 Инициализирует — : Key(InKey), Value(MoveTemp(InValue))
30 Пустое тело функции.
```

<a id="sym-59549"></a>

## UOptimusVariableDescription::SetDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 51 · prototype

```
UE_API void UOptimusVariableDescription::SetDataType(FOptimusDataTypeRef InDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58711)

Комментарий исходника

```
Set the data type, and recreate the backing data storage as well
```

<a id="sym-59550"></a>

## UOptimusVariableDescription::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 55 · prototype

```
UE_API UOptimusDeformer * UOptimusVariableDescription::GetOwningDeformer() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58712)

Комментарий исходника

```
FIXME: Move to interface-based system.
```

<a id="sym-59551"></a>

## UOptimusVariableDescription::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 58 · prototype

```
UE_API int32 UOptimusVariableDescription::GetIndex() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58713)

Комментарий исходника

```
Returns the index of the variable within the container
```

<a id="sym-59552"></a>

## UOptimusVariableDescription::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 80 · prototype

```
UE_API void UOptimusVariableDescription::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58714)

<a id="sym-59553"></a>

## UOptimusVariableDescription::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 82 · prototype

```
UE_API void UOptimusVariableDescription::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58715)

<a id="sym-59554"></a>

## UOptimusVariableDescription::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 83 · prototype

```
UE_API void UOptimusVariableDescription::PreEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58716)

<a id="sym-59555"></a>

## UOptimusVariableDescription::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusVariableDescription.h, строка 84 · prototype

```
UE_API void UOptimusVariableDescription::PostEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58717)

<a id="sym-59556"></a>

## FOptimusDeveloperModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.cpp, строка 7 · function

```
void FOptimusDeveloperModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-59557"></a>

## FOptimusDeveloperModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.cpp, строка 11 · function

```
void FOptimusDeveloperModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-59558"></a>

## IMPLEMENT_MODULE

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FOptimusDeveloperModule,OptimusDeveloper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-59559"></a>

## FOptimusDeveloperModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.h, строка 11 · prototype

```
void FOptimusDeveloperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0060.md#sym-59556)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-59560"></a>

## FOptimusDeveloperModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.h, строка 12 · prototype

```
void FOptimusDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0060.md#sym-59557)

<a id="sym-59561"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/Private/OptimusDeveloperModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOptimusDeveloper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-59562"></a>

## FFindInDeformerResult::FFindInDeformerResult

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/FindInDeformer.cpp, строка 12 · function

```
FFindInDeformerResult::FFindInDeformerResult(const FFindInGraphResult::FCreateParams & InCreateParams)
```

AST · строки 12–15

```
13 Инициализирует — : FFindInGraphResult(InCreateParams)
14 Пустое тело функции.
```

<a id="sym-59563"></a>

## FFindInDeformerResult::JumpToNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/FindInDeformer.cpp, строка 17 · function

```
void FFindInDeformerResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

AST · строки 17–26

```
19 Если (TSharedPtr<FOptimusEditor> OptimusEditor = StaticCastSharedPtr<FOptimusEditor>(AssetEditorToolkit.Pin()))
21   Если (TSharedPtr<SGraphEditor> GraphEditor = OptimusEditor->GetGraphEditorWidget())
23     Вызывает GraphEditor->JumpToNode(InNode, false)
```

<a id="sym-59564"></a>

## SFindInDeformer::MakeSearchResult

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/FindInDeformer.cpp, строка 32 · function

```
TSharedPtr<FFindInGraphResult> SFindInDeformer::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

AST · строки 32–35

```
34 Возвращает MakeShared<FFindInDeformerResult>(InParams)
```

<a id="sym-59565"></a>

## SFindInDeformer::GetGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/FindInDeformer.cpp, строка 37 · function

```
const UEdGraph * SFindInDeformer::GetGraph()
```

AST · строки 37–48

```
39 Если (TSharedPtr<FOptimusEditor> OptimusEditor = StaticCastSharedPtr<FOptimusEditor>(AssetEditorToolkitPtr.Pin()))
41   Если (TSharedPtr<SGraphEditor> GraphEditor = OptimusEditor->GetGraphEditorWidget())
43     Возвращает GraphEditor->GetCurrentGraph()
47 Возвращает nullptr
```

<a id="sym-59566"></a>

## SFindInDeformer::MatchTokensInNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/FindInDeformer.cpp, строка 50 · function

```
bool SFindInDeformer::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–54

```
53 Возвращает false
```

<a id="sym-59567"></a>

## FOptimusDeformerAssetActions::FOptimusDeformerAssetActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 15 · function

```
FOptimusDeformerAssetActions::FOptimusDeformerAssetActions(EAssetTypeCategories::Type InAssetCategoryBit)
```

AST · строки 15–18

```
15 Инициализирует — : AssetCategoryBit(InAssetCategoryBit)
17 Пустое тело функции.
```

<a id="sym-59568"></a>

## FOptimusDeformerAssetActions::GetName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 21 · function

```
FText FOptimusDeformerAssetActions::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "OptimusDeformerActions", "Deformer Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NSLOCTEXT("AssetTypeActions", "OptimusDeformerActions", "Deformer Graph")
```

<a id="sym-59569"></a>

## FOptimusDeformerAssetActions::GetTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 27 · function

```
FColor FOptimusDeformerAssetActions::GetTypeColor() const
```

AST · строки 27–30

```
29 Возвращает FColor::Blue
```

<a id="sym-59570"></a>

## FOptimusDeformerAssetActions::GetSupportedClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 33 · function

```
UClass * FOptimusDeformerAssetActions::GetSupportedClass() const
```

Возвращает результат UOptimusDeformer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UOptimusDeformer::StaticClass()
```

<a id="sym-59571"></a>

## FOptimusDeformerAssetActions::OpenAssetEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 39 · function

```
void FOptimusDeformerAssetActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 39–59

```
41 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
43 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
45   Если (UOptimusDeformer* OptimusDeformer = Cast<UOptimusDeformer>(*ObjIt))
47     Объявляет — const bool bBringToFrontIfOpen = true;
48     Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(OptimusDeformer, bBringToFrontIfOpen))
50       Вызывает EditorInstance->FocusWindow(OptimusDeformer)
52     Иначе
54       Объявляет — IOptimusEditorModule& OptimusEditorModule = FModuleManager::LoadModuleChecked<IOptimusEditorModule>("OptimusEditor");
55       Вызывает OptimusEditorModule.CreateEditor(Mode, EditWithinLevelEditor, OptimusDeformer)
```

<a id="sym-59572"></a>

## FOptimusDeformerAssetActions::GetCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 62 · function

```
uint32 FOptimusDeformerAssetActions::GetCategories()
```

AST · строки 62–65

```
64 Возвращает AssetCategoryBit
```

<a id="sym-59573"></a>

## FOptimusDeformerAssetActions::GetSubMenus

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 68 · function

```
const TArray<FText> & FOptimusDeformerAssetActions::GetSubMenus() const
```

Границы Ctags · строки 68–75

```
70 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("FOptimusDeformerAssetActions", "AnimDeformersSubMenu", "Deformers") };
74 Возвращает SubMenus
```

<a id="sym-59574"></a>

## FOptimusDeformerAssetActions::GetThumbnailOverlay

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.cpp, строка 78 · function

```
TSharedPtr<SWidget> FOptimusDeformerAssetActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 78–92

```
80 Объявляет — const FSlateBrush* Icon = FSlateIconFinder::FindIconBrushForClass(UOptimusDeformer::StaticClass());
80 Операция — ;
82 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Visibility(EVisibility::HitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image(Icon) ]
```

<a id="sym-59575"></a>

## FOptimusDeformerAssetActions::FOptimusDeformerAssetActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 14 · prototype

```
FOptimusDeformerAssetActions::FOptimusDeformerAssetActions(EAssetTypeCategories::Type InAssetCategoryBit=EAssetTypeCategories::Animation)
```

[Разбор связанной реализации](symbols-0060.md#sym-59567)

<a id="sym-59576"></a>

## FOptimusDeformerAssetActions::GetName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 18 · prototype

```
FText FOptimusDeformerAssetActions::GetName() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59568)

Комментарий исходника

```
IAssetTypeActions overrides
```

<a id="sym-59577"></a>

## FOptimusDeformerAssetActions::GetTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 19 · prototype

```
FColor FOptimusDeformerAssetActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59569)

<a id="sym-59578"></a>

## FOptimusDeformerAssetActions::GetSupportedClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 20 · prototype

```
UClass * FOptimusDeformerAssetActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59570)

<a id="sym-59579"></a>

## FOptimusDeformerAssetActions::OpenAssetEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 21 · prototype

```
void FOptimusDeformerAssetActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0060.md#sym-59571)

<a id="sym-59580"></a>

## FOptimusDeformerAssetActions::GetCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 25 · prototype

```
uint32 FOptimusDeformerAssetActions::GetCategories()
```

[Разбор связанной реализации](symbols-0060.md#sym-59572)

<a id="sym-59581"></a>

## FOptimusDeformerAssetActions::GetSubMenus

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 26 · prototype

```
const TArray<FText> & FOptimusDeformerAssetActions::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59573)

<a id="sym-59582"></a>

## FOptimusDeformerAssetActions::GetThumbnailOverlay

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerAssetActions.h, строка 27 · prototype

```
TSharedPtr<SWidget> FOptimusDeformerAssetActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59574)

<a id="sym-59583"></a>

## UOptimusDeformerFactory::UOptimusDeformerFactory

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.cpp, строка 12 · function

```
UOptimusDeformerFactory::UOptimusDeformerFactory()
```

AST · строки 12–17

```
14 Записывает в SupportedClass значение UOptimusDeformer::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-59584"></a>

## UOptimusDeformerFactory::FactoryCreateNew

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.cpp, строка 19 · function

```
UObject * UOptimusDeformerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * OutWarn)
```

AST · строки 19–34

```
28 Объявляет — UOptimusDeformer* Deformer = NewObject<UOptimusDeformer>(InParent, InClass, InName, InFlags);
31 Вызывает Deformer->AddComponentBinding(nullptr, UOptimusComponentSourceBinding::GetPrimaryBindingName())
33 Возвращает Deformer
```

<a id="sym-59585"></a>

## UOptimusDeformerFactory::GetMenuCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.cpp, строка 37 · function

```
uint32 UOptimusDeformerFactory::GetMenuCategories() const
```

AST · строки 37–40

```
39 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-59586"></a>

## UOptimusDeformerFactory::ShouldShowInNewMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.cpp, строка 43 · function

```
bool UOptimusDeformerFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-59587"></a>

## UOptimusDeformerFactory::UOptimusDeformerFactory

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.h, строка 19 · prototype

```
UOptimusDeformerFactory::UOptimusDeformerFactory()
```

[Разбор связанной реализации](symbols-0060.md#sym-59583)

<a id="sym-59588"></a>

## UOptimusDeformerFactory::GetDefaultNewAssetName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.h, строка 22 · function

```
FString UOptimusDeformerFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "DeformerGraph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("DeformerGraph")
```

<a id="sym-59589"></a>

## UOptimusDeformerFactory::FactoryCreateNew

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.h, строка 27 · prototype

```
UObject * UOptimusDeformerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * OutWarn)
```

[Разбор связанной реализации](symbols-0060.md#sym-59584)

<a id="sym-59590"></a>

## UOptimusDeformerFactory::GetMenuCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.h, строка 37 · prototype

```
uint32 UOptimusDeformerFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59585)

Комментарий исходника

```
Which category this object belongs to in the "New Asset" menu.
```

<a id="sym-59591"></a>

## UOptimusDeformerFactory::ShouldShowInNewMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDeformerFactory.h, строка 40 · prototype

```
bool UOptimusDeformerFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59586)

Комментарий исходника

```
Whether the object should be shown in the "New Asset" menu in the asset browser.
```

<a id="sym-59592"></a>

## FOptimusDataTypeRefCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 55 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusDataTypeRefCustomization::MakeInstance()
```

AST · строки 55–58

```
57 Возвращает MakeShared<FOptimusDataTypeRefCustomization>()
```

<a id="sym-59593"></a>

## FOptimusDataTypeRefCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 61 · function

```
void FOptimusDataTypeRefCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 61–122

```
68 Объявляет — auto GetUsageMask = [this, InPropertyHandle]() { if (UsageMaskOverride != EOptimusDataTypeUsageFlags::None) { return UsageMaskOverride; } EOptimusDataTypeUsageFlags UsageMask = EOptimusDataTypeUsageFlags::None; if (InPropertyHandle->HasMetaData(FName(TEXT("UseInResource")))) { UsageMask |= EOptimusDataTypeUsageFlags::Resource; } if (InPropertyHandle->HasMetaData(FName(TEXT("UseInVariable")))) { UsageMask |= EOptimusDataTypeUsageFlags::Variable; } if (InPropertyHandle->HasMetaData(FName(TEXT("UseInAnimAttribute")))) { UsageMask |= EOptimusDataTypeUsageFlags::AnimAttributes; } if (InPropertyHandle->HasMetaData(FName(TEXT("UseInPerBoneAnimAttribute")))) { UsageMask |= EOptimusDataTypeUsageFlags::PerBoneAnimAttribute; } if (InPropertyHandle->HasMetaData(FName(TEXT("UseInProperty")))) { UsageMask |= EOptimusDataTypeUsageFlags::Property; } return UsageMask; };
102 Записывает в TypeNameProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDataTypeRef, TypeName))
103 Записывает в TypeObjectProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDataTypeRef, TypeObject))
105 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SOptimusDataTypeSelector) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .CurrentDataType(this, &FOptimusDataTypeRefCustomization::GetCurrentDataType) .UsageMask_Lambda(GetUsageMask) .Font(InCustomizationUtils.GetRegularFont()) .OnDataTypeChanged(this, &FOptimusDataTypeRefCustomization::OnDataTypeChanged) ]
```

<a id="sym-59594"></a>

## FOptimusDataTypeRefCustomization::CustomizeHeader::__anonb406dc4c0102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 69 · function

```
FOptimusDataTypeRefCustomization::CustomizeHeader::__anonb406dc4c0102()
```

Лямбда AST · строки 69–99

```
68 Захват лямбды — [this, InPropertyHandle]
70 Если (UsageMaskOverride != EOptimusDataTypeUsageFlags::None)
72   Возвращает UsageMaskOverride
75 Объявляет — EOptimusDataTypeUsageFlags UsageMask = EOptimusDataTypeUsageFlags::None;
77 Если (InPropertyHandle->HasMetaData(FName(TEXT("UseInResource"))))
79   Обновляет UsageMask операцией |= с EOptimusDataTypeUsageFlags::Resource
81 Если (InPropertyHandle->HasMetaData(FName(TEXT("UseInVariable"))))
83   Обновляет UsageMask операцией |= с EOptimusDataTypeUsageFlags::Variable
85 Если (InPropertyHandle->HasMetaData(FName(TEXT("UseInAnimAttribute"))))
87   Обновляет UsageMask операцией |= с EOptimusDataTypeUsageFlags::AnimAttributes
89 Если (InPropertyHandle->HasMetaData(FName(TEXT("UseInPerBoneAnimAttribute"))))
91   Обновляет UsageMask операцией |= с EOptimusDataTypeUsageFlags::PerBoneAnimAttribute
93 Если (InPropertyHandle->HasMetaData(FName(TEXT("UseInProperty"))))
95   Обновляет UsageMask операцией |= с EOptimusDataTypeUsageFlags::Property
98 Возвращает UsageMask
```

<a id="sym-59595"></a>

## FOptimusDataTypeRefCustomization::CustomizeHeader::__anonb406dc4c0202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 114 · function

```
bool FOptimusDataTypeRefCustomization::CustomizeHeader::__anonb406dc4c0202()
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [InPropertyHandle]
115 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59596"></a>

## FOptimusDataTypeRefCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 125 · function

```
void FOptimusDataTypeRefCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 125–147

```
128 Объявляет — FDetailWidgetRow& DeclarationRow = InChildBuilder.AddCustomRow(LOCTEXT("Declaration", "Declaration"));
130 Операция — DeclarationRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget(LOCTEXT("Declaration", "Declaration")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(180.0f) [ SNew(SMultiLineEditableTextBox) .Text(this, &FOptimusDataTypeRefCustomization::GetDeclarationText) .Font(FCoreStyle::GetDefaultFontStyle("Mono", InCustomizationUtils.GetRegularFont().Size)) .IsReadOnly(true) ] ]
```

<a id="sym-59597"></a>

## FOptimusDataTypeRefCustomization::GetCurrentDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 150 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRefCustomization::GetCurrentDataType() const
```

AST · строки 150–155

```
152 Объявляет — FName TypeName;
153 Вызывает TypeNameProperty->GetValue(TypeName)
154 Возвращает FOptimusDataTypeRegistry::Get().FindType(TypeName)
```

<a id="sym-59598"></a>

## FOptimusDataTypeRefCustomization::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 159 · function

```
void FOptimusDataTypeRefCustomization::OnDataTypeChanged(FOptimusDataTypeHandle InDataType)
```

AST · строки 159–175

```
161 Если (!InDataType.IsValid())
164   Завершает вызов без значения
166 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetDataType", "Set Data Type"));
167 Записывает в CurrentDataType значение InDataType
173 Вызывает TypeObjectProperty->SetValue(InDataType.IsValid() ? InDataType->TypeObject.Get() : nullptr)
174 Вызывает TypeNameProperty->SetValue(InDataType.IsValid() ? InDataType->TypeName : NAME_None)
```

<a id="sym-59599"></a>

## FOptimusDataTypeRefCustomization::GetDeclarationText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 178 · function

```
FText FOptimusDataTypeRefCustomization::GetDeclarationText() const
```

AST · строки 178–213

```
180 Объявляет — FOptimusDataTypeHandle DataType = GetCurrentDataType();
182 Если (DataType.IsValid() && DataType->ShaderValueType.IsValid())
184   Объявляет — const FShaderValueTypeHandle& ValueType = DataType->ShaderValueType;
185   Объявляет — FText Declaration;
186   Если (ValueType->Type == EShaderFundamentalType::Struct)
188     Объявляет — TArray<FShaderValueTypeHandle> StructTypes = ValueType->GetMemberStructTypes();
189     Вызывает StructTypes.Add(ValueType)
192     Объявляет — TMap<FName, FName> FriendlyNameMap;
193     Перебор — for (const FShaderValueTypeHandle& TypeHandle : StructTypes )
195       Объявляет — const FOptimusDataTypeHandle DataTypeHandle = FOptimusDataTypeRegistry::Get().FindType(TypeHandle->Name);
196       Если (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(DataTypeHandle->TypeObject))
198         Записывает в FriendlyNameMap.Add(TypeHandle->Name) значение Optimus::GetTypeName(Struct, false)
202     Возвращает FText::FromString(ValueType->GetTypeDeclaration(FriendlyNameMap, true))
204   Иначе
206     Возвращает FText::FromString(ValueType->ToString())
209 Иначе
211   Возвращает FText::GetEmpty()
```

<a id="sym-59600"></a>

## FOptimusExecutionDomainCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 217 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusExecutionDomainCustomization::MakeInstance()
```

AST · строки 217–220

```
219 Возвращает MakeShared<FOptimusExecutionDomainCustomization>()
```

<a id="sym-59601"></a>

## FOptimusExecutionDomainCustomization::FOptimusExecutionDomainCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 223 · function

```
FOptimusExecutionDomainCustomization::FOptimusExecutionDomainCustomization()
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-59602"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 228 · function

```
void FOptimusExecutionDomainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 228–406

```
234 Объявляет — TArray<UObject*> OwningObjects;
235 Вызывает InPropertyHandle->GetOuterObjects(OwningObjects)
237 Записывает в WeakOwningObjects значение TArray<TWeakObjectPtr<UObject>>(OwningObjects)
239 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([InPropertyHandle]() { // Show the expression box if the domain is an expression (and all match), otherwise show the domain name drop down. if (TOptional<FOptimusExecutionDomain> DataDomain = TryGetSingleExecutionDomain(InPropertyHandle, DomainType|DomainExpression)) { return DataDomain->Type == EOptimusExecutionDomainType::Expression ? 1 : 0; } return 0; }) + SWidgetSwitcher::Slot() [ SAssignNew(ComboBox, SComboBox<FName>) .OptionsSource(&ContextNames) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .OnGenerateWidget_Lambda([this](FName InName) { return SNew(STextBlock) .Text(FormatContextName(InName)) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()); }) .OnSelectionChanged_Lambda([InPropertyHandle, this](FName InName, ESelectInfo::Type InSelectType) { // This is for the initial selection. if (InSelectType == ESelectInfo::Direct) { return; } FOptimusExecutionDomain ExecutionDomain; if (InName == ExpressionMarkerName) { if (TOptional<FOptimusExecutionDomain> ExecutionDomainOpt = TryGetSingleExecutionDomain(InPropertyHandle)) { ExecutionDomain = *ExecutionDomainOpt; ExecutionDomain.Expression = ExecutionDomain.Name.ToString(); } else { ExecutionDomain.Expression = FString(); } ExecutionDomain.Type = EOptimusExecutionDomainType::Expression; } else { ExecutionDomain.Type = EOptimusExecutionDomainType::DomainName; ExecutionDomain.Name = InName; } SetExecutionDomain(InPropertyHandle, ExecutionDomain); }) .OnComboBoxOpening(this, &FOptimusExecutionDomainCustomization::UpdateContextNames) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([InPropertyHandle, this]() { if (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle)) { return FormatContextName(ExecutionDomain->Name); } return LOCTEXT("MultipleValues", "Multiple Values"); }) .ColorAndOpacity_Lambda([InPropertyHandle, this]() { if (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle)) { if (!ExecutionDomain->IsDefined()) { return FSlateColor(FLinearColor::Red); } } return FSlateColor::UseStyle(); }) ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ SAssignNew(ExpressionTextBox, SEditableTextBox) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .HintText(LOCTEXT("ExpressionHint", "Expression...")) .Text_Lambda([InPropertyHandle, this]() -> FText { if (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle, DomainType|DomainExpression)) { return FText::FromString(ExecutionDomain->Expression); } return FText::GetEmpty(); }) .OnTextChanged_Lambda([this](const FText& InExpressionText) { using namespace Optimus::Expression; // Verify that the expression is correct. const FString Expression = InExpressionText.ToString(); if (TOptional<FParseError> ParseError = FEngine().Verify(Expression)) { ExpressionTextBox->SetError(ParseError->Message); } else { ExpressionTextBox->SetError(FString()); } }) .OnTextCommitted_Lambda([InPropertyHandle, this](const FText& InExpressionText, ETextCommit::Type) { using namespace Optimus::Expression; // Only commit the text if the expression parses. const FString Expression = InExpressionText.ToString(); if (!FEngine().Verify(Expression).IsSet()) { const FOptimusExecutionDomain ExpressionDomain(Expression); SetExecutionDomain(InPropertyHandle, ExpressionDomain, DomainType|DomainExpression); } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0, 0.0, 0.0, 0.0) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 2)) .OnClicked_Lambda([InPropertyHandle, this]() -> FReply { FOptimusExecutionDomain NamedDomain; NamedDomain.Type = EOptimusExecutionDomainType::DomainName; SetExecutionDomain(InPropertyHandle, NamedDomain, DomainType); // Making sure Expression option can be selected again ComboBox->ClearSelection(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("ClearExpression", "Clear Expression")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ] ]
```

<a id="sym-59603"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 247 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0302()
```

Лямбда AST · строки 247–254

```
246 Захват лямбды — [InPropertyHandle]
249 Если (TOptional<FOptimusExecutionDomain> DataDomain = TryGetSingleExecutionDomain(InPropertyHandle, DomainType|DomainExpression))
251   Возвращает DataDomain->Type == EOptimusExecutionDomainType::Expression ? 1 : 0
253 Возвращает 0
```

<a id="sym-59604"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 260 · function

```
bool FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0402()
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [InPropertyHandle]
261 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59605"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0502

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 264 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0502(FName InName)
```

Лямбда AST · строки 264–268

```
263 Захват лямбды — [this]
265 Возвращает SNew(STextBlock) .Text(FormatContextName(InName)) .Font(IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-59606"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0602

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 270 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0602(FName InName, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 270–299

```
269 Захват лямбды — [InPropertyHandle, this]
272 Если (InSelectType == ESelectInfo::Direct)
274   Завершает вызов без значения
277 Объявляет — FOptimusExecutionDomain ExecutionDomain;
278 Если (InName == ExpressionMarkerName)
280   Если (TOptional<FOptimusExecutionDomain> ExecutionDomainOpt = TryGetSingleExecutionDomain(InPropertyHandle))
282     Записывает в ExecutionDomain значение *ExecutionDomainOpt
284     Записывает в ExecutionDomain.Expression значение ExecutionDomain.Name.ToString()
286   Иначе
288     Записывает в ExecutionDomain.Expression значение FString()
290   Записывает в ExecutionDomain.Type значение EOptimusExecutionDomainType::Expression
292 Иначе
294   Записывает в ExecutionDomain.Type значение EOptimusExecutionDomainType::DomainName
295   Записывает в ExecutionDomain.Name значение InName
298 Вызывает SetExecutionDomain(InPropertyHandle, ExecutionDomain)
```

<a id="sym-59607"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0702

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 305 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0702()
```

Лямбда AST · строки 305–312

```
304 Захват лямбды — [InPropertyHandle, this]
306 Если (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle))
308   Возвращает FormatContextName(ExecutionDomain->Name)
311 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-59608"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0802

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 314 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0802()
```

Лямбда AST · строки 314–324

```
313 Захват лямбды — [InPropertyHandle, this]
315 Если (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle))
317   Если (!ExecutionDomain->IsDefined())
319     Возвращает FSlateColor(FLinearColor::Red)
323 Возвращает FSlateColor::UseStyle()
```

<a id="sym-59609"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0902

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 336 · function

```
bool FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0902()
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [InPropertyHandle]
337 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59610"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0a02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 342 · function

```
FText FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0a02()
```

Лямбда AST · строки 342–348

```
341 Захват лямбды — [InPropertyHandle, this]
343 Если (TOptional<FOptimusExecutionDomain> ExecutionDomain = TryGetSingleExecutionDomain(InPropertyHandle, DomainType|DomainExpression))
345   Возвращает FText::FromString(ExecutionDomain->Expression)
347 Возвращает FText::GetEmpty()
```

<a id="sym-59611"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0b02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 350 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0b02(const FText& InExpressionText)
```

Лямбда AST · строки 350–363

```
349 Захват лямбды — [this]
351 Объявляет — using namespace Optimus::Expression;
354 Объявляет — const FString Expression = InExpressionText.ToString();
355 Если (TOptional<FParseError> ParseError = FEngine().Verify(Expression))
357   Вызывает ExpressionTextBox->SetError(ParseError->Message)
359 Иначе
361   Вызывает ExpressionTextBox->SetError(FString())
```

<a id="sym-59612"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0c02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 365 · function

```
FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0c02(const FText& InExpressionText, ETextCommit::Type)
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — [InPropertyHandle, this]
366 Объявляет — using namespace Optimus::Expression;
369 Объявляет — const FString Expression = InExpressionText.ToString();
370 Если (!FEngine().Verify(Expression).IsSet())
372   Объявляет — const FOptimusExecutionDomain ExpressionDomain(Expression);
373   Вызывает SetExecutionDomain(InPropertyHandle, ExpressionDomain, DomainType|DomainExpression)
```

<a id="sym-59613"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0d02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 388 · function

```
FReply FOptimusExecutionDomainCustomization::CustomizeHeader::__anonb406dc4c0d02()
```

Лямбда AST · строки 388–397

```
387 Захват лямбды — [InPropertyHandle, this]
389 Объявляет — FOptimusExecutionDomain NamedDomain;
390 Записывает в NamedDomain.Type значение EOptimusExecutionDomainType::DomainName
391 Вызывает SetExecutionDomain(InPropertyHandle, NamedDomain, DomainType)
394 Вызывает ComboBox->ClearSelection()
396 Возвращает FReply::Handled()
```

<a id="sym-59614"></a>

## FOptimusExecutionDomainCustomization::FormatContextName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 408 · function

```
FText FOptimusExecutionDomainCustomization::FormatContextName(FName InName) const
```

AST · строки 408–420

```
410 Если (InName.IsNone())
412   Возвращает LOCTEXT("NoneName", "<None>")
414 Если (InName == ExpressionMarkerName)
416   Возвращает LOCTEXT("ExpressionName", "Expression...")
419 Возвращает FText::FromName(InName)
```

<a id="sym-59615"></a>

## FOptimusExecutionDomainCustomization::UpdateContextNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 422 · function

```
void FOptimusExecutionDomainCustomization::UpdateContextNames()
```

AST · строки 422–453

```
424 Объявляет — TSet<FName> CollectedContextNames;
425 Цикл — for (int32 Index = 0; Index < WeakOwningObjects.Num(); Index++)
427   Объявляет — TSet<FName> ProviderContextNames;
428   Если (const IOptimusExecutionDomainProvider* ExecutionDomainProvider = Cast<IOptimusExecutionDomainProvider>(WeakOwningObjects[Index]))
430     Если (Index == 0)
432       Вызывает CollectedContextNames.Append(ExecutionDomainProvider->GetExecutionDomains())
434     Иначе
436       Записывает в CollectedContextNames значение CollectedContextNames.Intersect(TSet<FName>{ExecutionDomainProvider->GetExecutionDomains()})
441 Записывает в ContextNames значение CollectedContextNames.Array()
442 Если (ContextNames.IsEmpty())
444   Вызывает ContextNames.Add(NAME_None)
446 Иначе
448   Вызывает ContextNames.Sort(FNameLexicalLess{})
449   Вызывает ContextNames.Add(ExpressionMarkerName)
452 Вызывает ComboBox->RefreshOptions()
```

<a id="sym-59616"></a>

## FOptimusExecutionDomainCustomization::SetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 455 · function

```
void FOptimusExecutionDomainCustomization::SetExecutionDomain(TSharedRef<IPropertyHandle> InPropertyHandle,const FOptimusExecutionDomain & InExecutionDomain,DomainFlags InSetFlags)
```

AST · строки 455–483

```
458 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetExecutionDomains", "Set Execution Domain"));
462 Объявляет — TArray<UObject *> OuterObjects;
463 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
464 Перебор — for (UObject *OuterObject: OuterObjects)
467   Вызывает OuterObject->Modify()
470 Вызывает InPropertyHandle->NotifyPreChange()
471 Объявляет — TArray<void*> RawDataPtrs;
472 Вызывает InPropertyHandle->AccessRawData(RawDataPtrs)
474 Перебор — for (void* RawPtr: RawDataPtrs)
476   Объявляет — FOptimusExecutionDomain* DstExecutionDomain = static_cast<FOptimusExecutionDomain*>(RawPtr);
477   Если (InSetFlags & DomainType)
477     Записывает в DstExecutionDomain->Type значение InExecutionDomain.Type
478   Если (InSetFlags & DomainName)
478     Записывает в DstExecutionDomain->Name значение InExecutionDomain.Name
479   Если (InSetFlags & DomainExpression)
479     Записывает в DstExecutionDomain->Expression значение InExecutionDomain.Expression
482 Вызывает InPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-59617"></a>

## FOptimusExecutionDomainCustomization::TryGetSingleExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 485 · function

```
TOptional<FOptimusExecutionDomain> FOptimusExecutionDomainCustomization::TryGetSingleExecutionDomain(TSharedRef<IPropertyHandle> InPropertyHandle,DomainFlags InCompareFlags,bool bInCheckMultiples)
```

AST · строки 485–522

```
488 Объявляет — TArray<const void *> RawDataPtrs;
489 Вызывает InPropertyHandle->AccessRawData(RawDataPtrs)
491 Объявляет — bool bItemsAreAllSame = false;
492 Объявляет — const FOptimusExecutionDomain* ComparatorExecutionDomain = nullptr;
493 Перебор — for (const void* RawPtr: RawDataPtrs)
496   Если (const FOptimusExecutionDomain* ExecutionDomain = static_cast<const FOptimusExecutionDomain*>(RawPtr))
498     Если (!ComparatorExecutionDomain)
500       Записывает в ComparatorExecutionDomain значение ExecutionDomain
501       Записывает в bItemsAreAllSame значение true
503     Иначе
505       Если (((InCompareFlags & DomainType) && ComparatorExecutionDomain->Type != ExecutionDomain->Type) || ((InCompareFlags & DomainName) && ComparatorExecutionDomain->Name != ExecutionDomain->Name) || ((InCompareFlags & DomainExpression) && ComparatorExecutionDomain->Expression != ExecutionDomain->Expression))
509         Записывает в bItemsAreAllSame значение false
510         Выходит из ближайшего цикла или switch — break;
516 Если (ComparatorExecutionDomain && (!bInCheckMultiples || bItemsAreAllSame))
518   Возвращает *ComparatorExecutionDomain
521 Возвращает {}
```

<a id="sym-59618"></a>

## FOptimusDataDomainCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 525 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusDataDomainCustomization::MakeInstance()
```

AST · строки 525–528

```
527 Возвращает MakeShared<FOptimusDataDomainCustomization>()
```

<a id="sym-59619"></a>

## FOptimusDataDomainCustomization::FOptimusDataDomainCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 530 · function

```
FOptimusDataDomainCustomization::FOptimusDataDomainCustomization()
```

AST · строки 530–534

```
530 Инициализирует — : ParameterMarker(MakeShared<TArray<FName>>()), ExpressionMarker(MakeShared<TArray<FName>>(TArray<FName>{ExpressionMarkerName}))
533 Пустое тело функции.
```

<a id="sym-59620"></a>

## FOptimusDataDomainCustomization::FormatDomainDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 537 · function

```
FText FOptimusDataDomainCustomization::FormatDomainDimensionNames(TSharedRef<TArray<FName>> InDimensionNames) const
```

AST · строки 537–552

```
541 Если (InDimensionNames == ParameterMarker)
543   Возвращает LOCTEXT("ParameterEntry", "Parameter")
545 Если (InDimensionNames == ExpressionMarker)
547   Возвращает LOCTEXT("ExpressionEntry", "Expression...")
550 Возвращает FText::FromString(Optimus::FormatDimensionNames(*InDimensionNames))
```

<a id="sym-59621"></a>

## FOptimusDataDomainCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 555 · function

```
void FOptimusDataDomainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 555–858

```
561 Объявляет — TArray<UObject*> OwningObjects;
562 Вызывает InPropertyHandle->GetOuterObjects(OwningObjects)
563 Вызывает GenerateDimensionNames(OwningObjects)
567 Объявляет — static TArray<TSharedRef<int32>> Multipliers;
568 Если (Multipliers.IsEmpty())
570   Перебор — for (int32 Multiplier: {1,2,3,4,8})
572     Вызывает Multipliers.Add(MakeShared<int32>(Multiplier))
575 Объявляет — TSharedRef<int32> InitialMultiplierSelection = MakeShared<int32>(INDEX_NONE);
576 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainMultiplier))
578   Перебор — for (TSharedRef<int32> Multiplier: Multipliers)
580     Если (DataDomain->Multiplier == *Multiplier)
582       Записывает в InitialMultiplierSelection значение Multiplier
587 Объявляет — TSharedRef<TArray<FName>> InitialDimensionSelection(MakeShared<TArray<FName>>());
588 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainDimensions))
590   Перебор — for (TSharedRef<TArray<FName>> Dimension: DomainDimensionNames)
592     Если (DataDomain->DimensionNames == *Dimension)
594       Записывает в InitialDimensionSelection значение Dimension
599 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainAll, /*CheckMultiples=*/false))
602   Вызывает OnDataDomainChangedDelegate.Broadcast(*DataDomain)
605 Объявляет — FText DimensionSelectorTooltipText;
606 Если (bAllowParameters)
608   Записывает в DimensionSelectorTooltipText значение LOCTEXT("DimensionNamesParameterListerToolTip", "Select a data domain dimension from the list of available dimensions.\nSelect Parameter to set this as a parameter pin.\nSelect Expression... to write a custom data domain dimension expression.")
610 Иначе
612   Записывает в DimensionSelectorTooltipText значение LOCTEXT("DimensionNamesListerToolTip", "Select a data domain dimension from the list of available dimensions.\nSelect Expression... to write a custom data domain dimension expression.")
615 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([InPropertyHandle]() { // Show the expression box if the domain is an expression (and all match), otherwise show the dimension names combo. if (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainExpression)) { return DataDomain->Type == EOptimusDataDomainType::Expression ? 1 : 0; } return 0; }) + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9) [ SAssignNew(DimensionalComboBox, SComboBox<TSharedRef<TArray<FName>>>) .ToolTipText(DimensionSelectorTooltipText) .OptionsSource(&DomainDimensionNames) .InitiallySelectedItem(InitialDimensionSelection) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .OnGenerateWidget_Lambda([this](TSharedRef<TArray<FName>> InNames) { return SNew(STextBlock) .Text(FormatDomainDimensionNames(InNames)) .Font(InNames->IsEmpty() ? IPropertyTypeCustomizationUtils::GetBoldFont() : IPropertyTypeCustomizationUtils::GetRegularFont()); }) .OnSelectionChanged_Lambda([InPropertyHandle, this](TSharedPtr<TArray<FName>> InNames, ESelectInfo::Type InSelectType) { // This is for the initial selection. if (InSelectType == ESelectInfo::Direct) { return; } FOptimusDataDomain DataDomain; if (InNames == ExpressionMarker) { FString Expression; if (TOptional<FOptimusDataDomain> DataDomainOpt = TryGetSingleDataDomain(InPropertyHandle)) { DataDomain = *DataDomainOpt; // FIXME: Should probably be a utility function. if (DataDomain.IsSingleton()) { DataDomain.Expression = "1"; } else if (DataDomain.IsMultiDimensional()) { DataDomain.Expression = DataDomain.DimensionNames[0].ToString(); } else { DataDomain.Expression = DataDomain.AsExpression().Get({}); } } else { DataDomain.Expression = FString(); } DataDomain.Type = EOptimusDataDomainType::Expression; } else { DataDomain.Type = EOptimusDataDomainType::Dimensional; DataDomain.DimensionNames = *InNames; } SetDataDomain(InPropertyHandle, DataDomain); }) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([InPropertyHandle, this]() { if (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainDimensions)) { switch(DataDomain->Type) { case EOptimusDataDomainType::Dimensional: if (DataDomain->DimensionNames.IsEmpty()) { return LOCTEXT("ParameterEntry", "Parameter"); } else { return FText::FromString(Optimus::FormatDimensionNames(DataDomain->DimensionNames)); } case EOptimusDataDomainType::Expression: return LOCTEXT("ExpressionEntry", "Expression...");; } return FText::GetEmpty(); } else { return LOCTEXT("MultipleValues", "Multiple Values"); } }) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboBox<TSharedRef<int32>>) .ToolTipText(LOCTEXT("MultiplierListerToolTip", "Select how many data values per entry for this dimensional resource")) .OptionsSource(&Multipliers) .InitiallySelectedItem(InitialMultiplierSelection) .Visibility_Lambda([InPropertyHandle]() -> EVisibility { // Only show if we're doing dimensional values, and only if there's a single level of dimension. // FIXME: Lift this restriction. if (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainDimensions)) { return (DataDomain->Type != EOptimusDataDomainType::Dimensional || DataDomain->DimensionNames.Num() != 1) ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .OnGenerateWidget_Lambda([this](TSharedRef<int32> Multiplier) { return SNew(STextBlock) .Text(FText::Format(LOCTEXT("MultiplyInteger", "x {0}"), FText::AsNumber(*Multiplier))) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()); }) .OnSelectionChanged_Lambda([InPropertyHandle, this](TSharedPtr<int32> InMultiplier, ESelectInfo::Type InSelectType) { // This is for the initial selection. if (InSelectType == ESelectInfo::Direct) { return; } FOptimusDataDomain DataDomainMultiplier; DataDomainMultiplier.Multiplier = *InMultiplier; SetDataDomain(InPropertyHandle, DataDomainMultiplier, DomainMultiplier); }) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([InPropertyHandle, this]() { if (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainMultiplier)) { return FText::Format(LOCTEXT("MultiplyInteger", "x {0}"), FText::AsNumber(DataDomain->Multiplier)); } else { return LOCTEXT("MultipleMultiplyValues", "---"); } }) ] ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ SAssignNew(ExpressionTextBox, SEditableTextBox) .IsEnabled_Lambda([InPropertyHandle]() -> bool { return InPropertyHandle->IsEditable(); }) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .HintText(LOCTEXT("ExpressionHint", "Expression...")) .Text_Lambda([InPropertyHandle, this]() -> FText { if (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainExpression)) { return FText::FromString(DataDomain->Expression); } return FText::GetEmpty(); }) .OnTextChanged_Lambda([this](const FText& InExpressionText) { using namespace Optimus::Expression; // Verify that the expression is correct. const FString Expression = InExpressionText.ToString(); if (TOptional<FParseError> ParseError = FEngine().Verify(Expression)) { ExpressionTextBox->SetError(ParseError->Message); } else { ExpressionTextBox->SetError(FString()); } }) .OnTextCommitted_Lambda([InPropertyHandle, this](const FText& InExpressionText, ETextCommit::Type) { using namespace Optimus::Expression; // Only commit the text if the expression parses. const FString Expression = InExpressionText.ToString(); if (!FEngine().Verify(Expression).IsSet()) { const FOptimusDataDomain ExpressionDomain(Expression); SetDataDomain(InPropertyHandle, ExpressionDomain, DomainType|DomainExpression); } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0, 0.0, 0.0, 0.0) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 2)) .OnClicked_Lambda([InPropertyHandle, this]() -> FReply { const FOptimusDataDomain DimensionalDomain; SetDataDomain(InPropertyHandle, DimensionalDomain, DomainType); // Making sure Expression option can be selected again DimensionalComboBox->ClearSelection(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("ClearExpression", "Clear Expression")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ] ]
```

<a id="sym-59622"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c0e02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 623 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c0e02()
```

Лямбда AST · строки 623–630

```
622 Захват лямбды — [InPropertyHandle]
625 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainExpression))
627   Возвращает DataDomain->Type == EOptimusDataDomainType::Expression ? 1 : 0
629 Возвращает 0
```

<a id="sym-59623"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c0f02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 642 · function

```
bool FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c0f02()
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [InPropertyHandle]
643 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59624"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1002

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 646 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1002(TSharedRef<TArray<FName>> InNames)
```

Лямбда AST · строки 646–650

```
645 Захват лямбды — [this]
647 Возвращает SNew(STextBlock) .Text(FormatDomainDimensionNames(InNames)) .Font(InNames->IsEmpty() ? IPropertyTypeCustomizationUtils::GetBoldFont() : IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-59625"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 652 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1102(TSharedPtr<TArray<FName>> InNames, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 652–693

```
651 Захват лямбды — [InPropertyHandle, this]
654 Если (InSelectType == ESelectInfo::Direct)
656   Завершает вызов без значения
659 Объявляет — FOptimusDataDomain DataDomain;
660 Если (InNames == ExpressionMarker)
662   Объявляет — FString Expression;
663   Если (TOptional<FOptimusDataDomain> DataDomainOpt = TryGetSingleDataDomain(InPropertyHandle))
665     Записывает в DataDomain значение *DataDomainOpt
667     Если (DataDomain.IsSingleton())
669       Записывает в DataDomain.Expression значение "1"
671     Иначе
671       Если (DataDomain.IsMultiDimensional())
673         Записывает в DataDomain.Expression значение DataDomain.DimensionNames[0].ToString()
675       Иначе
677         Записывает в DataDomain.Expression значение DataDomain.AsExpression().Get({})
680   Иначе
682     Записывает в DataDomain.Expression значение FString()
684   Записывает в DataDomain.Type значение EOptimusDataDomainType::Expression
686 Иначе
688   Записывает в DataDomain.Type значение EOptimusDataDomainType::Dimensional
689   Записывает в DataDomain.DimensionNames значение *InNames
692 Вызывает SetDataDomain(InPropertyHandle, DataDomain)
```

<a id="sym-59626"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 698 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1202()
```

Лямбда AST · строки 698–721

```
697 Захват лямбды — [InPropertyHandle, this]
699 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainDimensions))
701   Выбор ветви — switch(DataDomain->Type)
703     Ветка EOptimusDataDomainType::Dimensional
704       Если (DataDomain->DimensionNames.IsEmpty())
706         Возвращает LOCTEXT("ParameterEntry", "Parameter")
708       Иначе
710         Возвращает FText::FromString(Optimus::FormatDimensionNames(DataDomain->DimensionNames))
712     Ветка EOptimusDataDomainType::Expression
713       Возвращает LOCTEXT("ExpressionEntry", "Expression...")
713       Операция — ;
715   Возвращает FText::GetEmpty()
717 Иначе
719   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-59627"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 732 · function

```
EVisibility FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1302()
```

Лямбда AST · строки 732–740

```
731 Захват лямбды — [InPropertyHandle]
735 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainDimensions))
737   Возвращает (DataDomain->Type != EOptimusDataDomainType::Dimensional || DataDomain->DimensionNames.Num() != 1) ? EVisibility::Collapsed : EVisibility::Visible
739 Возвращает EVisibility::Collapsed
```

<a id="sym-59628"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 742 · function

```
bool FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1402()
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — [InPropertyHandle]
743 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59629"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1502

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 746 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1502(TSharedRef<int32> Multiplier)
```

Лямбда AST · строки 746–750

```
745 Захват лямбды — [this]
747 Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("MultiplyInteger", "x {0}"), FText::AsNumber(*Multiplier))) .Font(IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-59630"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1602

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 752 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1602(TSharedPtr<int32> InMultiplier, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 752–762

```
751 Захват лямбды — [InPropertyHandle, this]
754 Если (InSelectType == ESelectInfo::Direct)
756   Завершает вызов без значения
759 Объявляет — FOptimusDataDomain DataDomainMultiplier;
760 Записывает в DataDomainMultiplier.Multiplier значение *InMultiplier
761 Вызывает SetDataDomain(InPropertyHandle, DataDomainMultiplier, DomainMultiplier)
```

<a id="sym-59631"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1702

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 767 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1702()
```

Лямбда AST · строки 767–776

```
766 Захват лямбды — [InPropertyHandle, this]
768 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainMultiplier))
770   Возвращает FText::Format(LOCTEXT("MultiplyInteger", "x {0}"), FText::AsNumber(DataDomain->Multiplier))
772 Иначе
774   Возвращает LOCTEXT("MultipleMultiplyValues", "---")
```

<a id="sym-59632"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1802

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 789 · function

```
bool FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1802()
```

Лямбда AST · строки 789–791

```
788 Захват лямбды — [InPropertyHandle]
790 Возвращает InPropertyHandle->IsEditable()
```

<a id="sym-59633"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1902

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 795 · function

```
FText FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1902()
```

Лямбда AST · строки 795–801

```
794 Захват лямбды — [InPropertyHandle, this]
796 Если (TOptional<FOptimusDataDomain> DataDomain = TryGetSingleDataDomain(InPropertyHandle, DomainType|DomainExpression))
798   Возвращает FText::FromString(DataDomain->Expression)
800 Возвращает FText::GetEmpty()
```

<a id="sym-59634"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1a02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 803 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1a02(const FText& InExpressionText)
```

Лямбда AST · строки 803–816

```
802 Захват лямбды — [this]
804 Объявляет — using namespace Optimus::Expression;
807 Объявляет — const FString Expression = InExpressionText.ToString();
808 Если (TOptional<FParseError> ParseError = FEngine().Verify(Expression))
810   Вызывает ExpressionTextBox->SetError(ParseError->Message)
812 Иначе
814   Вызывает ExpressionTextBox->SetError(FString())
```

<a id="sym-59635"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1b02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 818 · function

```
FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1b02(const FText& InExpressionText, ETextCommit::Type)
```

Лямбда AST · строки 818–828

```
817 Захват лямбды — [InPropertyHandle, this]
819 Объявляет — using namespace Optimus::Expression;
822 Объявляет — const FString Expression = InExpressionText.ToString();
823 Если (!FEngine().Verify(Expression).IsSet())
825   Объявляет — const FOptimusDataDomain ExpressionDomain(Expression);
826   Вызывает SetDataDomain(InPropertyHandle, ExpressionDomain, DomainType|DomainExpression)
```

<a id="sym-59636"></a>

## FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1c02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 841 · function

```
FReply FOptimusDataDomainCustomization::CustomizeHeader::__anonb406dc4c1c02()
```

Лямбда AST · строки 841–849

```
840 Захват лямбды — [InPropertyHandle, this]
842 Объявляет — const FOptimusDataDomain DimensionalDomain;
843 Вызывает SetDataDomain(InPropertyHandle, DimensionalDomain, DomainType)
846 Вызывает DimensionalComboBox->ClearSelection()
848 Возвращает FReply::Handled()
```

<a id="sym-59637"></a>

## FOptimusDataDomainCustomization::SetAllowParameters

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 861 · function

```
void FOptimusDataDomainCustomization::SetAllowParameters(const bool bInAllowParameters)
```

AST · строки 861–875

```
863 Если (bInAllowParameters != bAllowParameters)
865   Записывает в bAllowParameters значение bInAllowParameters
866   Если (bInAllowParameters)
868     Вызывает DomainDimensionNames.Insert(ParameterMarker, 0)
870   Иначе
872     Вызывает DomainDimensionNames.RemoveAt(0)
```

<a id="sym-59638"></a>

## FOptimusDataDomainCustomization::GenerateDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 878 · function

```
void FOptimusDataDomainCustomization::GenerateDimensionNames(const TArray<UObject * > & InOwningObjects)
```

AST · строки 878–909

```
883 Вызывает DomainDimensionNames.Reset()
885 Если (bAllowParameters)
887   Вызывает DomainDimensionNames.Add(ParameterMarker)
890 Перебор — for (TArray<FName> Names: UOptimusComputeDataInterface::GetUniqueDomainDimensions())
892   Вызывает DomainDimensionNames.Add(MakeShared<TArray<FName>>(Names))
894 Вызывает DomainDimensionNames.Sort([](const TSharedRef<TArray<FName>>& A, const TSharedRef<TArray<FName>> &B) { // Compare up to the point that we have same number of members to compare. for (int32 Index = 0; Index < FMath::Min(A->Num(), B->Num()); Index++) { if ((*A)[Index] != (*B)[Index]) { return FNameLexicalLess()((*A)[Index], (*B)[Index]); } } // Otherwise the entry with fewer members goes first. return A->Num() < B->Num(); })
908 Вызывает DomainDimensionNames.Add(ExpressionMarker)
```

<a id="sym-59639"></a>

## FOptimusDataDomainCustomization::GenerateDimensionNames::__anonb406dc4c1d02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 895 · function

```
FOptimusDataDomainCustomization::GenerateDimensionNames::__anonb406dc4c1d02(const TSharedRef<TArray<FName>>& A, const TSharedRef<TArray<FName>> &B)
```

Лямбда AST · строки 895–906

```
894 Захват лямбды — []
897 Цикл — for (int32 Index = 0; Index < FMath::Min(A->Num(), B->Num()); Index++)
899   Если ((*A)[Index] != (*B)[Index])
901     Возвращает FNameLexicalLess()((*A)[Index], (*B)[Index])
905 Возвращает A->Num() < B->Num()
```

<a id="sym-59640"></a>

## FOptimusDataDomainCustomization::TryGetSingleDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 912 · function

```
TOptional<FOptimusDataDomain> FOptimusDataDomainCustomization::TryGetSingleDataDomain(TSharedRef<IPropertyHandle> InPropertyHandle,DomainFlags InCompareFlags,bool bInCheckMultiples)
```

AST · строки 912–953

```
918 Объявляет — TArray<const void *> RawDataPtrs;
919 Вызывает InPropertyHandle->AccessRawData(RawDataPtrs)
921 Объявляет — bool bItemsAreAllSame = false;
922 Объявляет — const FOptimusDataDomain* ComparatorDataDomain = nullptr;
923 Перебор — for (const void* RawPtr: RawDataPtrs)
926   Если (const FOptimusDataDomain* DataDomain = static_cast<const FOptimusDataDomain*>(RawPtr))
928     Если (!ComparatorDataDomain)
930       Записывает в ComparatorDataDomain значение DataDomain
931       Записывает в bItemsAreAllSame значение true
933     Иначе
935       Если (((InCompareFlags & DomainType) && ComparatorDataDomain->Type != DataDomain->Type) || ((InCompareFlags & DomainDimensions) && ComparatorDataDomain->DimensionNames != DataDomain->DimensionNames) || ((InCompareFlags & DomainMultiplier) && ComparatorDataDomain->Multiplier != DataDomain->Multiplier) || ((InCompareFlags & DomainExpression) && ComparatorDataDomain->Expression != DataDomain->Expression))
940         Записывает в bItemsAreAllSame значение false
941         Выходит из ближайшего цикла или switch — break;
947 Если (ComparatorDataDomain && (!bInCheckMultiples || bItemsAreAllSame))
949   Возвращает *ComparatorDataDomain
952 Возвращает {}
```

<a id="sym-59641"></a>

## FOptimusDataDomainCustomization::SetDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 956 · function

```
void FOptimusDataDomainCustomization::SetDataDomain(TSharedRef<IPropertyHandle> InPropertyHandle,const FOptimusDataDomain & InDataDomain,DomainFlags InSetFlags)
```

AST · строки 956–989

```
962 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetDataDomains", "Set Data Domain"));
966 Объявляет — TArray<UObject *> OuterObjects;
967 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
968 Перебор — for (UObject *OuterObject: OuterObjects)
971   Вызывает OuterObject->Modify()
974 Вызывает InPropertyHandle->NotifyPreChange()
975 Объявляет — TArray<void*> RawDataPtrs;
976 Вызывает InPropertyHandle->AccessRawData(RawDataPtrs)
978 Перебор — for (void* RawPtr: RawDataPtrs)
980   Объявляет — FOptimusDataDomain* DstDataDomain = static_cast<FOptimusDataDomain*>(RawPtr);
981   Если (InSetFlags & DomainType)
981     Записывает в DstDataDomain->Type значение InDataDomain.Type
982   Если (InSetFlags & DomainDimensions)
982     Записывает в DstDataDomain->DimensionNames значение InDataDomain.DimensionNames
983   Если (InSetFlags & DomainMultiplier)
983     Записывает в DstDataDomain->Multiplier значение InDataDomain.Multiplier
984   Если (InSetFlags & DomainExpression)
984     Записывает в DstDataDomain->Expression значение InDataDomain.Expression
987 Вызывает InPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
988 Вызывает OnDataDomainChangedDelegate.Broadcast(InDataDomain)
```

<a id="sym-59642"></a>

## FOptimusShaderTextCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 994 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusShaderTextCustomization::MakeInstance()
```

AST · строки 994–997

```
996 Возвращает MakeShared<FOptimusShaderTextCustomization>()
```

<a id="sym-59643"></a>

## FOptimusShaderTextCustomization::FOptimusShaderTextCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 999 · function

```
FOptimusShaderTextCustomization::FOptimusShaderTextCustomization()
```

AST · строки 999–1003

```
999 Инициализирует — : SyntaxHighlighter(FOptimusHLSLSyntaxHighlighter::Create())
1001 Пустое тело функции.
```

<a id="sym-59644"></a>

## FOptimusShaderTextCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1005 · function

```
void FOptimusShaderTextCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1005–1073

```
1011 Записывает в DeclarationsProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusShaderText, Declarations))
1012 Записывает в ShaderTextProperty значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusShaderText, ShaderText))
1014 Записывает в HorizontalScrollbar значение SNew(SScrollBar) .AlwaysShowScrollbar(true) .Orientation(Orient_Horizontal)
1019 Записывает в VerticalScrollbar значение SNew(SScrollBar) .AlwaysShowScrollbar(true) .Orientation(Orient_Vertical)
1024 Объявляет — const FTextBlockStyle &TextStyle = FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextEditor.NormalText");
1025 Объявляет — const FSlateFontInfo &Font = TextStyle.Font;
1027 Объявляет — const FText ShaderTextTitle = LOCTEXT("OptimusShaderTextTitle", "Shader Text");
1029 Операция — InHeaderRow .WholeRowContent() [ SAssignNew(ExpandableArea, SExpandableArea) .AreaTitle(ShaderTextTitle) .InitiallyCollapsed(true) .AllowAnimatedTransition(false) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FOptimusEditorStyle::Get().GetBrush("TextEditor.Border")) .BorderBackgroundColor(FLinearColor::Black) [ SNew(SGridPanel) .FillColumn(0, 1.0f) .FillRow(0, 1.0f) +SGridPanel::Slot(0, 0) [ SAssignNew(ShaderEditor, SMultiLineEditableText) .Font(Font) .TextStyle(&TextStyle) .Text(this, &FOptimusShaderTextCustomization::GetShaderText) .AutoWrapText(false) .IsReadOnly(true) .Marshaller(SyntaxHighlighter) .HScrollBar(HorizontalScrollbar) .VScrollBar(VerticalScrollbar) ] +SGridPanel::Slot(1, 0) [ VerticalScrollbar.ToSharedRef() ] +SGridPanel::Slot(0, 1) [ HorizontalScrollbar.ToSharedRef() ] ] ] ] ]
```

<a id="sym-59645"></a>

## FOptimusShaderTextCustomization::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1075 · function

```
FText FOptimusShaderTextCustomization::GetShaderText() const
```

AST · строки 1075–1080

```
1077 Объявляет — FString ShaderText;
1078 Вызывает ShaderTextProperty->GetValue(ShaderText)
1079 Возвращает FText::FromString(ShaderText)
```

<a id="sym-59646"></a>

## SOptimusParameterBindingValueWidget::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1086 · function

```
SOptimusParameterBindingValueWidget::SLATE_BEGIN_ARGS(SOptimusParameterBindingValueWidget)
```

AST · строки 1086–1086

```
1086 Пустое тело функции.
```

<a id="sym-59647"></a>

## SOptimusParameterBindingValueWidget::SOptimusParameterBindingValueWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1089 · function

```
SLATE_END_ARGS () SOptimusParameterBindingValueWidget::SOptimusParameterBindingValueWidget()
```

AST · строки 1089–1093

```
1090 Инициализирует — : CustomizationUtils (nullptr)
1091 Пустое тело функции.
```

<a id="sym-59648"></a>

## SOptimusParameterBindingValueWidget::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1094 · function

```
void SOptimusParameterBindingValueWidget::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InBindingPropertyHandle,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1094–1198

```
1096 Записывает в BindingPropertyHandle значение InBindingPropertyHandle
1097 Записывает в CustomizationUtils значение &InCustomizationUtils
1099 Объявляет — TSharedPtr<IPropertyHandle> DataTypeProperty = BindingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBinding, DataType));
1100 Объявляет — const TSharedPtr<IPropertyHandle> DataDomainProperty = BindingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBinding, DataDomain));
1102 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
1104 Объявляет — FDetailWidgetRow DataTypeHeaderRow;
1105 Записывает в DataTypeRefCustomizationInstance значение FOptimusDataTypeRefCustomization::MakeInstance()
1106 Вызывает DataTypeRefCustomizationInstance->CustomizeHeader(DataTypeProperty.ToSharedRef(), DataTypeHeaderRow, InCustomizationUtils)
1108 Объявляет — FDetailWidgetRow DataDomainHeaderRow;
1109 Записывает в DataDomainCustomizationInstance значение FOptimusDataDomainCustomization::MakeInstance()
1110 Вызывает StaticCastSharedPtr<FOptimusDataDomainCustomization>(DataDomainCustomizationInstance) ->OnDataDomainChangedDelegate.AddLambda([this, SelectedObjects](const FOptimusDataDomain& InDataDomain) { EOptimusDataTypeUsageFlags AllowedFlags = EOptimusDataTypeUsageFlags::None; for (TWeakObjectPtr<UObject> Object : SelectedObjects) { if (const IOptimusParameterBindingProvider* BindingProvider = Cast<const IOptimusParameterBindingProvider>(Object)) { if (AllowedFlags == EOptimusDataTypeUsageFlags::None) { AllowedFlags = BindingProvider->GetTypeUsageFlags(InDataDomain); } else { AllowedFlags &= BindingProvider->GetTypeUsageFlags(InDataDomain); } } } StaticCastSharedPtr<FOptimusDataTypeRefCustomization>(DataTypeRefCustomizationInstance)->SetUsageMaskOverride(AllowedFlags); })
1132 Вызывает DataDomainCustomizationInstance->CustomizeHeader(DataDomainProperty.ToSharedRef(), DataDomainHeaderRow, InCustomizationUtils)
1134 Записывает в ColumnSizeData значение MakeShared<FOptimusParameterBindingCustomization::FColumnSizeData>()
1136 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) +SSplitter::Slot() .Value(this, &SOptimusParameterBindingValueWidget::GetDataTypeColumnSize) .OnSlotResized(this, &SOptimusParameterBindingValueWidget::OnDataTypeColumnResized) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() // padding values grabbed from DetailWidgetConstants .Padding(0,0,10,0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ DataTypeHeaderRow.ValueContent().Widget ] ] ] +SSplitter::Slot() .Value(this, &SOptimusParameterBindingValueWidget::GetDataDomainColumnSize) .OnSlotResized(this, &SOptimusParameterBindingValueWidget::OnDataDomainColumnResized) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() // padding values grabbed from DetailWidgetConstants .Padding(12,0,10,0) [ DataDomainHeaderRow.ValueContent().Widget ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f,0.f) [ PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateLambda([this]() { // This is copied from FPropertyEditor::DeleteItem() // This action must be deferred until next tick so that we avoid accessing invalid data before we have a chance to tick CustomizationUtils->GetPropertyUtilities()->EnqueueDeferredAction( FSimpleDelegate::CreateSP(this, &SOptimusParameterBindingValueWidget::OnDeleteItem) ); }), LOCTEXT("OptimusParameterBindingRemoveButton", "Remove this Binding"), TAttribute<bool>::CreateLambda([this]() { return BindingPropertyHandle->IsEditable(); })) ] ]
```

<a id="sym-59649"></a>

## SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c1e02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1112 · function

```
SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c1e02(const FOptimusDataDomain& InDataDomain)
```

Лямбда AST · строки 1112–1131

```
1111 Захват лямбды — [this, SelectedObjects]
1113 Объявляет — EOptimusDataTypeUsageFlags AllowedFlags = EOptimusDataTypeUsageFlags::None;
1115 Перебор — for (TWeakObjectPtr<UObject> Object : SelectedObjects)
1117   Если (const IOptimusParameterBindingProvider* BindingProvider = Cast<const IOptimusParameterBindingProvider>(Object))
1119     Если (AllowedFlags == EOptimusDataTypeUsageFlags::None)
1121       Записывает в AllowedFlags значение BindingProvider->GetTypeUsageFlags(InDataDomain)
1123     Иначе
1125       Обновляет AllowedFlags операцией &= с BindingProvider->GetTypeUsageFlags(InDataDomain)
1130 Вызывает StaticCastSharedPtr<FOptimusDataTypeRefCustomization>(DataTypeRefCustomizationInstance)->SetUsageMaskOverride(AllowedFlags)
```

<a id="sym-59650"></a>

## SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c1f02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1184 · function

```
SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c1f02()
```

Лямбда AST · строки 1184–1190

```
1183 Захват лямбды — [this]
1187 Вызывает CustomizationUtils->GetPropertyUtilities()->EnqueueDeferredAction( FSimpleDelegate::CreateSP(this, &SOptimusParameterBindingValueWidget::OnDeleteItem) )
```

<a id="sym-59651"></a>

## SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c2002

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1193 · function

```
SOptimusParameterBindingValueWidget::Construct::__anonb406dc4c2002()
```

Лямбда AST · строки 1193–1195

```
1192 Захват лямбды — [this]
1194 Возвращает BindingPropertyHandle->IsEditable()
```

<a id="sym-59652"></a>

## SOptimusParameterBindingValueWidget::SetColumnSizeData

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1200 · function

```
void SOptimusParameterBindingValueWidget::SetColumnSizeData(TSharedPtr<FOptimusParameterBindingCustomization::FColumnSizeData> InData)
```

Выполняет присваивание ColumnSizeData из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1200–1203

```
1202 Записывает в ColumnSizeData значение InData
```

<a id="sym-59653"></a>

## SOptimusParameterBindingValueWidget::SetAllowParameters

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1205 · function

```
void SOptimusParameterBindingValueWidget::SetAllowParameters(const bool bInAllowParameters)
```

AST · строки 1205–1209

```
1207 Объявляет — TSharedPtr<FOptimusDataDomainCustomization> DataDomainCustomization = StaticCastSharedPtr<FOptimusDataDomainCustomization>(DataDomainCustomizationInstance);
1208 Вызывает DataDomainCustomization->SetAllowParameters(bInAllowParameters)
```

<a id="sym-59654"></a>

## SOptimusParameterBindingValueWidget::OnDeleteItem

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1213 · function

```
void SOptimusParameterBindingValueWidget::OnDeleteItem() const
```

AST · строки 1213–1231

```
1215 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = BindingPropertyHandle->GetParentHandle()->AsArray();
1217 Вызывает check(ArrayHandle.IsValid())
1219 Объявляет — int32 Index = BindingPropertyHandle->GetArrayIndex();
1221 Если (ArrayHandle.IsValid())
1223   Вызывает ArrayHandle->DeleteItem(Index)
1227 Если (BindingPropertyHandle->IsFavorite() || (BindingPropertyHandle->GetParentHandle() != nullptr && BindingPropertyHandle->GetParentHandle()->IsFavorite()))
1229   Вызывает CustomizationUtils->GetPropertyUtilities()->ForceRefresh()
```

<a id="sym-59655"></a>

## SOptimusParameterBindingValueWidget::GetDataTypeColumnSize

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1233 · function

```
float SOptimusParameterBindingValueWidget::GetDataTypeColumnSize() const
```

Возвращает результат ColumnSizeData->GetDataTypeColumnSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1233

```
1233 Возвращает ColumnSizeData->GetDataTypeColumnSize()
```

<a id="sym-59656"></a>

## SOptimusParameterBindingValueWidget::OnDataTypeColumnResized

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1234 · function

```
void SOptimusParameterBindingValueWidget::OnDataTypeColumnResized(float InSize) const
```

Передаёт управление ColumnSizeData->OnDataDomainColumnResized с аргументами InSize. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1234

```
1234 Вызывает ColumnSizeData->OnDataDomainColumnResized(InSize)
```

<a id="sym-59657"></a>

## SOptimusParameterBindingValueWidget::GetDataDomainColumnSize

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1235 · function

```
float SOptimusParameterBindingValueWidget::GetDataDomainColumnSize() const
```

Возвращает результат ColumnSizeData->GetDataDomainColumnSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1235

```
1235 Возвращает ColumnSizeData->GetDataDomainColumnSize()
```

<a id="sym-59658"></a>

## SOptimusParameterBindingValueWidget::OnDataDomainColumnResized

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1236 · function

```
void SOptimusParameterBindingValueWidget::OnDataDomainColumnResized(float InSize) const
```

AST · строки 1236–1236

```
1236 Вызывает ColumnSizeData ->OnDataDomainColumnResized(InSize)
```

<a id="sym-59659"></a>

## FOptimusParameterBindingCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1248 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusParameterBindingCustomization::MakeInstance()
```

AST · строки 1248–1251

```
1250 Возвращает MakeShared<FOptimusParameterBindingCustomization>()
```

<a id="sym-59660"></a>

## FOptimusParameterBindingCustomization::IsAtomicCheckBoxVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1253 · function

```
EVisibility FOptimusParameterBindingCustomization::IsAtomicCheckBoxVisible(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1253–1276

```
1255 Перебор — for (TWeakObjectPtr<UObject> Object : InSelectedObjects)
1257   Если (IOptimusParameterBindingProvider* BindingProvider = Cast<IOptimusParameterBindingProvider>(Object))
1259     Объявляет — TArray<const void *> RawData;
1261     Вызывает InPropertyHandle->AccessRawData(RawData)
1262     Если (RawData.Num() > 0)
1264       Объявляет — const FOptimusParameterBinding* Binding = static_cast<const FOptimusParameterBinding*>(RawData[0]);
1266       Если (Binding && Binding->Name != NAME_None)
1268         Возвращает BindingProvider->GetBindingSupportAtomicCheckBoxVisibility(Binding->Name) ? EVisibility::Visible : EVisibility::Collapsed
1271     Выходит из ближайшего цикла или switch — break;
1275 Возвращает EVisibility::Collapsed
```

<a id="sym-59661"></a>

## FOptimusParameterBindingCustomization::IsSupportReadCheckBoxVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1278 · function

```
EVisibility FOptimusParameterBindingCustomization::IsSupportReadCheckBoxVisible(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1278–1302

```
1281 Перебор — for (TWeakObjectPtr<UObject> Object : InSelectedObjects)
1283   Если (IOptimusParameterBindingProvider* BindingProvider = Cast<IOptimusParameterBindingProvider>(Object))
1285     Объявляет — TArray<const void *> RawData;
1287     Вызывает InPropertyHandle->AccessRawData(RawData)
1288     Если (RawData.Num() > 0)
1290       Объявляет — const FOptimusParameterBinding* Binding = static_cast<const FOptimusParameterBinding*>(RawData[0]);
1292       Если (Binding && Binding->Name != NAME_None)
1294         Возвращает BindingProvider->GetBindingSupportReadCheckBoxVisibility(Binding->Name) ? EVisibility::Visible : EVisibility::Collapsed
1297     Выходит из ближайшего цикла или switch — break;
1301 Возвращает EVisibility::Collapsed
```

<a id="sym-59662"></a>

## FOptimusParameterBindingCustomization::FOptimusParameterBindingCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1304 · function

```
FOptimusParameterBindingCustomization::FOptimusParameterBindingCustomization()
```

AST · строки 1304–1307

```
1305 Пустое тело функции.
```

<a id="sym-59663"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1309 · function

```
void FOptimusParameterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1309–1365

```
1314 Объявляет — TSharedRef<IPropertyHandle>& BindingPropertyHandle = InPropertyHandle;
1315 Объявляет — const TSharedPtr<IPropertyHandle> ValidatedNameProperty = BindingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBinding, Name));
1316 Объявляет — const TSharedPtr<IPropertyHandle> NameProperty = ValidatedNameProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusValidatedName, Name));
1318 Операция — InHeaderRow .NameContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0,0,10,0) [ SNew(SEditableTextBox) .IsEnabled_Lambda([NameProperty]() -> bool { return NameProperty->IsEditable(); }) .Font(InCustomizationUtils.GetRegularFont()) .Text_Lambda([NameProperty]() { FName Value; NameProperty->GetValue(Value); return FText::FromName(Value); }) .OnTextCommitted_Lambda([NameProperty](const FText& InText, ETextCommit::Type InTextCommit) { NameProperty->SetValue(FName(InText.ToString())); }) .OnVerifyTextChanged_Lambda([NameProperty](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("NameEmpty", "Name can't be empty."); return false; } FText FailureContext = LOCTEXT("NameFailure", "Name"); if (!FOptimusValidatedName::IsValid(InNewText.ToString(), &OutErrorMessage, &FailureContext)) { return false; } return true; }) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SOptimusParameterBindingValueWidget, BindingPropertyHandle, InCustomizationUtils) ]
```

<a id="sym-59664"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1328 · function

```
bool FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2102()
```

Лямбда AST · строки 1328–1330

```
1327 Захват лямбды — [NameProperty]
1329 Возвращает NameProperty->IsEditable()
```

<a id="sym-59665"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1333 · function

```
FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2202()
```

Лямбда AST · строки 1333–1337

```
1332 Захват лямбды — [NameProperty]
1334 Объявляет — FName Value;
1335 Вызывает NameProperty->GetValue(Value)
1336 Возвращает FText::FromName(Value)
```

<a id="sym-59666"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1339 · function

```
FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2302(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 1339–1341

```
1338 Захват лямбды — [NameProperty]
1340 Вызывает NameProperty->SetValue(FName(InText.ToString()))
```

<a id="sym-59667"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1343 · function

```
bool FOptimusParameterBindingCustomization::CustomizeHeader::__anonb406dc4c2402(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 1343–1357

```
1342 Захват лямбды — [NameProperty]
1344 Если (InNewText.IsEmpty())
1346   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Name can't be empty.")
1347   Возвращает false
1350 Объявляет — FText FailureContext = LOCTEXT("NameFailure", "Name");
1351 Если (!FOptimusValidatedName::IsValid(InNewText.ToString(), &OutErrorMessage, &FailureContext))
1353   Возвращает false
1356 Возвращает true
```

<a id="sym-59668"></a>

## FOptimusParameterBindingCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1367 · function

```
void FOptimusParameterBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1367–1450

```
1374 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
1376 Объявляет — auto GetDeclarationText = [SelectedObjects, InPropertyHandle]() { FString Declaration; for (TWeakObjectPtr<UObject> Object : SelectedObjects) { if (IOptimusParameterBindingProvider* BindingProvider = Cast<IOptimusParameterBindingProvider>(Object)) { TArray<const void *> RawData; InPropertyHandle->AccessRawData(RawData); if (ensure(RawData.Num() > 0)) { const FOptimusParameterBinding* Binding = static_cast<const FOptimusParameterBinding*>(RawData[0]); // During drag & reorder, we can have invalid bindings in the property if (Binding && Binding->Name != NAME_None) { if (Binding->DataType->ShaderValueType.IsValid()) { Declaration = BindingProvider->GetBindingDeclaration(Binding->Name); } else { Declaration = FString::Printf(TEXT("Type is not supported")); } } } break; } } return FText::FromString(Declaration); };
1410 Если (!GetDeclarationText().IsEmpty())
1412   Объявляет — FDetailWidgetRow& DeclarationRow = InChildBuilder.AddCustomRow(FText::GetEmpty());
1413   Операция — DeclarationRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget(LOCTEXT("Declaration", "Declaration")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(180.0f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda(GetDeclarationText) .Font(FCoreStyle::GetDefaultFontStyle("Mono",InCustomizationUtils.GetRegularFont().Size)) .IsReadOnly(true) ] ]
1432 Объявляет — auto IsAtomicRowVisible = [SelectedObjects, InPropertyHandle]() { return IsAtomicCheckBoxVisible(SelectedObjects, InPropertyHandle); };
1438 Объявляет — TSharedPtr<IPropertyHandle> SupportAtomicHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBinding, bSupportAtomicIfCompatibleDataType), false);
1439 Объявляет — IDetailPropertyRow& AtomicRow = InChildBuilder.AddProperty(SupportAtomicHandle.ToSharedRef());
1440 Вызывает AtomicRow.Visibility(TAttribute<EVisibility>::CreateLambda(IsAtomicRowVisible))
1442 Объявляет — auto IsSupportReadRowVisible = [SelectedObjects, InPropertyHandle]() { return IsSupportReadCheckBoxVisible(SelectedObjects, InPropertyHandle); };
1447 Объявляет — TSharedPtr<IPropertyHandle> SupportReadHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBinding, bSupportRead), false);
1448 Объявляет — IDetailPropertyRow& SupportReadRow = InChildBuilder.AddProperty(SupportReadHandle.ToSharedRef());
1449 Вызывает SupportReadRow.Visibility(TAttribute<EVisibility>::CreateLambda(IsSupportReadRowVisible))
```

<a id="sym-59669"></a>

## FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2502

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1377 · function

```
FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2502()
```

Лямбда AST · строки 1377–1408

```
1376 Захват лямбды — [SelectedObjects, InPropertyHandle]
1378 Объявляет — FString Declaration;
1380 Перебор — for (TWeakObjectPtr<UObject> Object : SelectedObjects)
1382   Если (IOptimusParameterBindingProvider* BindingProvider = Cast<IOptimusParameterBindingProvider>(Object))
1384     Объявляет — TArray<const void *> RawData;
1386     Вызывает InPropertyHandle->AccessRawData(RawData)
1387     Если (ensure(RawData.Num() > 0))
1389       Объявляет — const FOptimusParameterBinding* Binding = static_cast<const FOptimusParameterBinding*>(RawData[0]);
1391       Если (Binding && Binding->Name != NAME_None)
1393         Если (Binding->DataType->ShaderValueType.IsValid())
1395           Записывает в Declaration значение BindingProvider->GetBindingDeclaration(Binding->Name)
1397         Иначе
1399           Записывает в Declaration значение FString::Printf(TEXT("Type is not supported"))
1403     Выходит из ближайшего цикла или switch — break;
1407 Возвращает FText::FromString(Declaration)
```

<a id="sym-59670"></a>

## FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2602

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1433 · function

```
FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2602()
```

Лямбда AST · строки 1433–1435

```
1432 Захват лямбды — [SelectedObjects, InPropertyHandle]
1434 Возвращает IsAtomicCheckBoxVisible(SelectedObjects, InPropertyHandle)
```

<a id="sym-59671"></a>

## FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2702

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1443 · function

```
FOptimusParameterBindingCustomization::CustomizeChildren::__anonb406dc4c2702()
```

Лямбда AST · строки 1443–1445

```
1442 Захват лямбды — [SelectedObjects, InPropertyHandle]
1444 Возвращает IsSupportReadCheckBoxVisible(SelectedObjects, InPropertyHandle)
```

<a id="sym-59672"></a>

## FOptimusParameterBindingArrayBuilder::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1452 · function

```
TSharedRef<FOptimusParameterBindingArrayBuilder> FOptimusParameterBindingArrayBuilder::MakeInstance(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedPtr<FOptimusParameterBindingCustomization::FColumnSizeData> InColumnSizeData,const bool bInAllowParameters)
```

AST · строки 1452–1463

```
1458 Объявляет — TSharedRef<FOptimusParameterBindingArrayBuilder> Builder = MakeShared<FOptimusParameterBindingArrayBuilder>(InPropertyHandle, InColumnSizeData, bInAllowParameters);
1460 Вызывает Builder->OnGenerateArrayElementWidget( FOnGenerateArrayElementWidget::CreateSP(Builder, &FOptimusParameterBindingArrayBuilder::OnGenerateEntry))
1462 Возвращает Builder
```

<a id="sym-59673"></a>

## FOptimusParameterBindingArrayBuilder::FOptimusParameterBindingArrayBuilder

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1465 · function

```
FOptimusParameterBindingArrayBuilder::FOptimusParameterBindingArrayBuilder(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedPtr<FOptimusParameterBindingCustomization::FColumnSizeData> InColumnSizeData,const bool bInAllowParameters)
```

AST · строки 1465–1478

```
1469 Инициализирует — : FDetailArrayBuilder(InPropertyHandle, true, false, true), ArrayProperty(InPropertyHandle->AsArray()), ColumnSizeData(InColumnSizeData), bAllowParameters(bInAllowParameters)
1474 Если (!ColumnSizeData.IsValid())
1476   Записывает в ColumnSizeData значение MakeShared<FOptimusParameterBindingCustomization::FColumnSizeData>()
```

<a id="sym-59674"></a>

## FOptimusParameterBindingArrayBuilder::GenerateHeaderRowContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1480 · function

```
void FOptimusParameterBindingArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1480–1483

```
1481 Пустое тело функции.
```

<a id="sym-59675"></a>

## FOptimusParameterBindingArrayBuilder::GenerateWrapperStructHeaderRowContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1485 · function

```
void FOptimusParameterBindingArrayBuilder::GenerateWrapperStructHeaderRowContent(FDetailWidgetRow & NodeRow,TSharedRef<SWidget> NameContent)
```

AST · строки 1485–1499

```
1487 Вызывает FDetailArrayBuilder::GenerateHeaderRowContent(NodeRow)
1488 Вызывает NodeRow.ValueContent() .HAlign( HAlign_Left ) .VAlign( VAlign_Center ) // Value grabbed from SPropertyEditorArray::GetDesiredWidth .MinDesiredWidth(170.f) .MaxDesiredWidth(170.f)
1495 Операция — NodeRow.NameContent() [ NameContent ]
```

<a id="sym-59676"></a>

## FOptimusParameterBindingArrayBuilder::OnGenerateEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1502 · function

```
void FOptimusParameterBindingArrayBuilder::OnGenerateEntry(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder) const
```

AST · строки 1502–1534

```
1506 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(ElementProperty);
1507 Вызывает PropertyRow.ShowPropertyButtons(false)
1508 Вызывает PropertyRow.ShouldAutoExpand(false)
1511 Объявляет — const FResetToDefaultOverride ResetDefaultOverride = FResetToDefaultOverride::Create(TAttribute<bool>(false));
1512 Вызывает PropertyRow.OverrideResetToDefault(ResetDefaultOverride)
1514 Объявляет — TSharedPtr<SWidget> NameWidget;
1515 Объявляет — TSharedPtr<SWidget> ValueWidget;
1516 Вызывает PropertyRow.GetDefaultWidgets( NameWidget, ValueWidget)
1517 Операция — PropertyRow.CustomWidget(true) .NameContent() .HAlign(HAlign_Fill) [ NameWidget.ToSharedRef() ] .ValueContent() .HAlign(HAlign_Fill) [ ValueWidget.ToSharedRef() ]
1529 Объявляет — const TSharedPtr<SHorizontalBox> HBox = StaticCastSharedPtr<SHorizontalBox>(ValueWidget);
1530 Объявляет — const TSharedPtr<SWidget> InnerValueWidget = HBox->GetSlot(0).GetWidget();
1531 Объявляет — const TSharedPtr<SOptimusParameterBindingValueWidget> OptimusValueWidget = StaticCastSharedPtr<SOptimusParameterBindingValueWidget>(InnerValueWidget);
1532 Вызывает OptimusValueWidget->SetColumnSizeData(ColumnSizeData)
1533 Вызывает OptimusValueWidget->SetAllowParameters(bAllowParameters)
```

<a id="sym-59677"></a>

## FOptimusParameterBindingArrayCustomization::FOptimusParameterBindingArrayCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1536 · function

```
FOptimusParameterBindingArrayCustomization::FOptimusParameterBindingArrayCustomization()
```

AST · строки 1536–1539

```
1537 Инициализирует — : ColumnSizeData(MakeShared<FOptimusParameterBindingCustomization::FColumnSizeData>())
1538 Пустое тело функции.
```

<a id="sym-59678"></a>

## FOptimusParameterBindingArrayCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1541 · function

```
void FOptimusParameterBindingArrayCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1541–1550

```
1544 Объявляет — const bool bAllowParameters = InPropertyHandle->HasMetaData(UOptimusNode::PropertyMeta::AllowParameters);
1545 Объявляет — const TSharedPtr<IPropertyHandle> ArrayHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusParameterBindingArray, InnerArray), false);
1547 Записывает в ArrayBuilder значение FOptimusParameterBindingArrayBuilder::MakeInstance(ArrayHandle.ToSharedRef(), ColumnSizeData, bAllowParameters)
1549 Вызывает ArrayBuilder->GenerateWrapperStructHeaderRowContent(InHeaderRow,InPropertyHandle->CreatePropertyNameWidget())
```

<a id="sym-59679"></a>

## FOptimusParameterBindingArrayCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1552 · function

```
void FOptimusParameterBindingArrayCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1552–1556

```
1555 Вызывает InChildBuilder.AddCustomBuilder(ArrayBuilder.ToSharedRef())
```

<a id="sym-59680"></a>

## FOptimusValueContainerStructCustomization::FOptimusValueContainerStructCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1558 · function

```
FOptimusValueContainerStructCustomization::FOptimusValueContainerStructCustomization()
```

AST · строки 1558–1561

```
1560 Записывает в PropertyBagCustomization значение FPropertyBagDetails::MakeInstance()
```

<a id="sym-59681"></a>

## FOptimusValueContainerStructCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1563 · function

```
void FOptimusValueContainerStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1563–1576

```
1566 Объявляет — uint32 NumChildren = 0;
1567 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
1570 Если (NumChildren > 0)
1572   Записывает в InnerPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusValueContainerStruct, Value))
1574   Вызывает PropertyBagCustomization->CustomizeHeader(InnerPropertyHandle.ToSharedRef(), InHeaderRow, InCustomizationUtils)
```

<a id="sym-59682"></a>

## FOptimusValueContainerStructCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1578 · function

```
void FOptimusValueContainerStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1578–1585

```
1581 Если (InnerPropertyHandle)
1583   Вызывает PropertyBagCustomization->CustomizeChildren(InnerPropertyHandle.ToSharedRef(), InChildBuilder, InCustomizationUtils)
```

<a id="sym-59683"></a>

## FOptimusValidatedNameCustomization::FOptimusValidatedNameCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1588 · function

```
FOptimusValidatedNameCustomization::FOptimusValidatedNameCustomization()
```

AST · строки 1588–1590

```
1589 Пустое тело функции.
```

<a id="sym-59684"></a>

## FOptimusValidatedNameCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1592 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusValidatedNameCustomization::MakeInstance()
```

AST · строки 1592–1595

```
1594 Возвращает MakeShared<FOptimusValidatedNameCustomization>()
```

<a id="sym-59685"></a>

## FOptimusValidatedNameCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1597 · function

```
void FOptimusValidatedNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1597–1640

```
1602 Объявляет — const TSharedPtr<IPropertyHandle> NameProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusValidatedName, Name));
1604 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Font(InCustomizationUtils.GetRegularFont()) .Text_Lambda([NameProperty]() { FName Value; NameProperty->GetValue(Value); return FText::FromName(Value); }) .OnTextCommitted_Lambda([NameProperty](const FText& InText, ETextCommit::Type InTextCommit) { NameProperty->SetValue(FName(InText.ToString())); }) .OnVerifyTextChanged_Lambda([NameProperty](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("NameEmpty", "Name can't be empty."); return false; } FText FailureContext = LOCTEXT("NameFailure", "Name"); if (!FOptimusValidatedName::IsValid(InNewText.ToString(), &OutErrorMessage, &FailureContext)) { return false; } return true; }) ]
```

<a id="sym-59686"></a>

## FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2802

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1614 · function

```
FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2802()
```

Лямбда AST · строки 1614–1618

```
1613 Захват лямбды — [NameProperty]
1615 Объявляет — FName Value;
1616 Вызывает NameProperty->GetValue(Value)
1617 Возвращает FText::FromName(Value)
```

<a id="sym-59687"></a>

## FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2902

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1620 · function

```
FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2902(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 1620–1622

```
1619 Захват лямбды — [NameProperty]
1621 Вызывает NameProperty->SetValue(FName(InText.ToString()))
```

<a id="sym-59688"></a>

## FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2a02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1624 · function

```
bool FOptimusValidatedNameCustomization::CustomizeHeader::__anonb406dc4c2a02(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 1624–1638

```
1623 Захват лямбды — [NameProperty]
1625 Если (InNewText.IsEmpty())
1627   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Name can't be empty.")
1628   Возвращает false
1631 Объявляет — FText FailureContext = LOCTEXT("NameFailure", "Name");
1632 Если (!FOptimusValidatedName::IsValid(InNewText.ToString(), &OutErrorMessage, &FailureContext))
1634   Возвращает false
1637 Возвращает true
```

<a id="sym-59689"></a>

## FOptimusSourceDetailsCustomization::FOptimusSourceDetailsCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1643 · function

```
FOptimusSourceDetailsCustomization::FOptimusSourceDetailsCustomization()
```

AST · строки 1643–1646

```
1644 Инициализирует — : SyntaxHighlighter(FOptimusHLSLSyntaxHighlighter::Create())
1645 Пустое тело функции.
```

<a id="sym-59690"></a>

## FOptimusSourceDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1648 · function

```
TSharedRef<IDetailCustomization> FOptimusSourceDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOptimusSourceDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1651

```
1650 Возвращает MakeShareable(new FOptimusSourceDetailsCustomization)
```

<a id="sym-59691"></a>

## FOptimusSourceDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1653 · function

```
void FOptimusSourceDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1653–1684

```
1655 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
1656 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
1657 Если (ObjectsBeingCustomized.Num() > 1)
1659   Завершает вызов без значения
1661 Записывает в OptimusSource значение Cast<UOptimusSource>(ObjectsBeingCustomized[0].Get())
1662 Если (OptimusSource == nullptr)
1664   Завершает вызов без значения
1667 Объявляет — TSharedRef<IPropertyHandle> SourcePropertyHandle = DetailBuilder.GetProperty(TEXT("SourceText"));
1668 Если (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
1670   Вызывает DetailsView->HideFilterArea(true)
1672 Операция — DetailBuilder.EditDefaultProperty(SourcePropertyHandle)->CustomWidget() [ SNew(SBox) .HeightOverride(500) [ SAssignNew(SourceTextBox, SOptimusShaderTextDocumentTextBox) .Text(this, &FOptimusSourceDetailsCustomization::GetText) .IsReadOnly(false) .Marshaller(SyntaxHighlighter) .OnTextChanged(this, &FOptimusSourceDetailsCustomization::OnTextChanged) ] ]
```

<a id="sym-59692"></a>

## FOptimusSourceDetailsCustomization::GetText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1686 · function

```
FText FOptimusSourceDetailsCustomization::GetText() const
```

AST · строки 1686–1689

```
1688 Возвращает FText::FromString(OptimusSource->GetShaderText())
```

<a id="sym-59693"></a>

## FOptimusSourceDetailsCustomization::OnTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1691 · function

```
void FOptimusSourceDetailsCustomization::OnTextChanged(const FText & InValue)
```

AST · строки 1691–1694

```
1693 Вызывает OptimusSource->SetSource(InValue.ToString())
```

<a id="sym-59694"></a>

## FOptimusComponentSourceBindingDetailsCustomization::FOptimusComponentSourceBindingDetailsCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1697 · function

```
FOptimusComponentSourceBindingDetailsCustomization::FOptimusComponentSourceBindingDetailsCustomization()
```

AST · строки 1697–1700

```
1699 Пустое тело функции.
```

<a id="sym-59695"></a>

## FOptimusComponentSourceBindingDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1702 · function

```
TSharedRef<IDetailCustomization> FOptimusComponentSourceBindingDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOptimusComponentSourceBindingDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1702–1705

```
1704 Возвращает MakeShareable(new FOptimusComponentSourceBindingDetailsCustomization)
```

<a id="sym-59696"></a>

## FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1706 · function

```
void FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1706–1756

```
1708 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
1709 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
1710 Если (ObjectsBeingCustomized.Num() > 1)
1712   Завершает вызов без значения
1714 Записывает в OptimusSourceBinding значение Cast<UOptimusComponentSourceBinding>(ObjectsBeingCustomized[0].Get())
1715 Если (OptimusSourceBinding == nullptr)
1717   Завершает вызов без значения
1721 Объявляет — UOptimusComponentSource* CurrentSource = OptimusSourceBinding->ComponentType->GetDefaultObject<UOptimusComponentSource>();
1722 Объявляет — TSharedPtr<FString> CurrentSelection;
1723 Перебор — for (const UOptimusComponentSource* Source : UOptimusComponentSource::GetAllSources())
1725   Если (!OptimusSourceBinding->IsPrimaryBinding() || Source->IsUsableAsPrimarySource())
1727     Объявляет — TSharedPtr<FString> SourceName = MakeShared<FString>(Source->GetDisplayName().ToString());
1728     Если (Source == CurrentSource)
1730       Записывает в CurrentSelection значение SourceName
1732     Вызывает ComponentSources.Add(SourceName)
1735 Вызывает Algo::Sort(ComponentSources, [](TSharedPtr<FString> ItemA, TSharedPtr<FString> ItemB) { return ItemA->Compare(*ItemB) < 0; })
1740 Объявляет — TSharedRef<IPropertyHandle> SourcePropertyHandle = DetailBuilder.GetProperty(TEXT("ComponentType"));
1741 Операция — DetailBuilder.EditDefaultProperty(SourcePropertyHandle)->ShowPropertyButtons(false) .CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .NameContent() [ SourcePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextComboBox) .OptionsSource(&ComponentSources) .InitiallySelectedItem(CurrentSelection) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnSelectionChanged(this, &FOptimusComponentSourceBindingDetailsCustomization::ComponentSourceChanged) ]
```

<a id="sym-59697"></a>

## FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails::__anonb406dc4c2b02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1736 · function

```
FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails::__anonb406dc4c2b02(TSharedPtr<FString> ItemA, TSharedPtr<FString> ItemB)
```

Лямбда AST · строки 1736–1738

```
1735 Захват лямбды — []
1737 Возвращает ItemA->Compare(*ItemB) < 0
```

<a id="sym-59698"></a>

## FOptimusComponentSourceBindingDetailsCustomization::ComponentSourceChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1758 · function

```
void FOptimusComponentSourceBindingDetailsCustomization::ComponentSourceChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 1758–1769

```
1760 Перебор — for (const UOptimusComponentSource* Source : UOptimusComponentSource::GetAllSources())
1762   Если (*Selection == Source->GetDisplayName().ToString())
1764     Объявляет — UOptimusDeformer* Deformer = OptimusSourceBinding->GetOwningDeformer();
1765     Вызывает Deformer->SetComponentBindingSource(OptimusSourceBinding, Source)
1766     Завершает вызов без значения
```

<a id="sym-59699"></a>

## FOptimusResourceDescriptionDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1772 · function

```
TSharedRef<IDetailCustomization> FOptimusResourceDescriptionDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOptimusResourceDescriptionDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1772–1775

```
1774 Возвращает MakeShareable(new FOptimusResourceDescriptionDetailsCustomization)
```

<a id="sym-59700"></a>

## FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1778 · function

```
void FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 1778–1849

```
1782 Объявляет — TArray<TWeakObjectPtr<UObject>> ResourceDescriptionObjects;
1783 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ResourceDescriptionObjects)
1785 Объявляет — const UOptimusResourceDescription* ResourceDescription = Cast<UOptimusResourceDescription>(ResourceDescriptionObjects[0].Get());
1786 Если (ResourceDescription && ResourceDescription->GetOwningDeformer())
1788   Записывает в ComponentBindings значение ResourceDescription->GetOwningDeformer()->GetComponentBindings()
1791 Объявляет — TSharedPtr<IPropertyHandle> ComponentBindingProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_STRING_CHECKED(UOptimusResourceDescription, ComponentBinding));
1792 Объявляет — IDetailPropertyRow* ComponentBindingRow = InDetailBuilder.EditDefaultProperty(ComponentBindingProperty);
1794 Объявляет — UObject* SelectedBinding = nullptr;
1795 Вызывает ComponentBindingProperty->GetValue(SelectedBinding)
1797 Операция — ComponentBindingRow->CustomWidget() .NameContent() [ ComponentBindingProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboBox<UOptimusComponentSourceBinding*>) .OptionsSource(&ComponentBindings) .InitiallySelectedItem(Cast<UOptimusComponentSourceBinding>(SelectedBinding)) .OnGenerateWidget_Lambda([](const UOptimusComponentSourceBinding* InBinding) { return SNew(STextBlock).Text(FText::FromName(InBinding->BindingName)); }) .OnSelectionChanged_Lambda([ResourceDescriptionObjects, ComponentBindingProperty](UOptimusComponentSourceBinding* InBinding, ESelectInfo::Type InInfo) { if (InInfo != ESelectInfo::Direct) { ComponentBindingProperty->NotifyPreChange(); for (TWeakObjectPtr<UObject> ResourceDescriptionObject: ResourceDescriptionObjects) { UOptimusResourceDescription* ResourceDescription = Cast<UOptimusResourceDescription>(ResourceDescriptionObject.Get()); if (ResourceDescription) { ResourceDescription->ComponentBinding = InBinding; } } ComponentBindingProperty->NotifyPostChange(EPropertyChangeType::ValueSet); } }) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([ComponentBindingProperty]() { UObject* BindingObject = nullptr; FPropertyAccess::Result Result = ComponentBindingProperty->GetValue(BindingObject); if (Result == FPropertyAccess::MultipleValues) { return LOCTEXT("MultipleValues", "Multiple Values"); } else if (UOptimusComponentSourceBinding* Binding = Cast<UOptimusComponentSourceBinding>(BindingObject)) { return FText::FromName(Binding->BindingName); } else { return FText::GetEmpty(); } }) ] ]
```

<a id="sym-59701"></a>

## FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2c02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1808 · function

```
FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2c02(const UOptimusComponentSourceBinding* InBinding)
```

Лямбда AST · строки 1808–1810

```
1807 Захват лямбды — []
1809 Возвращает SNew(STextBlock).Text(FText::FromName(InBinding->BindingName))
```

<a id="sym-59702"></a>

## FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2d02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1812 · function

```
FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2d02(UOptimusComponentSourceBinding* InBinding, ESelectInfo::Type InInfo)
```

Лямбда AST · строки 1812–1826

```
1811 Захват лямбды — [ResourceDescriptionObjects, ComponentBindingProperty]
1813 Если (InInfo != ESelectInfo::Direct)
1815   Вызывает ComponentBindingProperty->NotifyPreChange()
1816   Перебор — for (TWeakObjectPtr<UObject> ResourceDescriptionObject: ResourceDescriptionObjects)
1818     Объявляет — UOptimusResourceDescription* ResourceDescription = Cast<UOptimusResourceDescription>(ResourceDescriptionObject.Get());
1819     Если (ResourceDescription)
1821       Записывает в ResourceDescription->ComponentBinding значение InBinding
1824   Вызывает ComponentBindingProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-59703"></a>

## FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2e02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1831 · function

```
FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails::__anonb406dc4c2e02()
```

Лямбда AST · строки 1831–1846

```
1830 Захват лямбды — [ComponentBindingProperty]
1832 Объявляет — UObject* BindingObject = nullptr;
1833 Объявляет — FPropertyAccess::Result Result = ComponentBindingProperty->GetValue(BindingObject);
1834 Если (Result == FPropertyAccess::MultipleValues)
1836   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
1838 Иначе
1838   Если (UOptimusComponentSourceBinding* Binding = Cast<UOptimusComponentSourceBinding>(BindingObject))
1840     Возвращает FText::FromName(Binding->BindingName)
1842   Иначе
1844     Возвращает FText::GetEmpty()
```

<a id="sym-59704"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1852 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusDeformerInstanceComponentBindingCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOptimusDeformerInstanceComponentBindingCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1852–1855

```
1854 Возвращает MakeShareable(new FOptimusDeformerInstanceComponentBindingCustomization)
```

<a id="sym-59705"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1858 · function

```
void FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 1858–2016

```
1864 Объявляет — const TSharedPtr<IPropertyHandle> BindingPropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ProviderName));
1865 Объявляет — const TSharedPtr<IPropertyHandle> ComponentPropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ComponentName));
1867 Объявляет — FName BindingName;
1868 Вызывает BindingPropertyHandle->GetValue(BindingName)
1870 Объявляет — FName SelectedComponentName;
1871 Вызывает ComponentPropertyHandle->GetValue(SelectedComponentName)
1873 Объявляет — TArray<UObject*> OuterObjects;
1874 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
1878 Объявляет — const UOptimusComponentSourceBinding* Binding = nullptr;
1879 Объявляет — FComponentHandle SelectedComponentHandle;
1881 Если (UOptimusDeformerInstanceSettings const* BindingProvider = Cast<UOptimusDeformerInstanceSettings>(OuterObjects[0]))
1883   Записывает в Binding значение BindingProvider->GetComponentBindingByName(BindingName)
1885   Если (Binding != nullptr)
1887     Объявляет — TArray<UActorComponent*> FilteredComponents;
1890     Вызывает FilteredComponents.Add(nullptr)
1893     Если (AActor const* OwningActor = BindingProvider->GetTypedOuter<AActor>())
1895       Вызывает OwningActor->GetComponents(Binding->GetComponentSource()->GetComponentClass(), FilteredComponents)
1899     Если (UBlueprintGeneratedClass const* OwningBlueprint = BindingProvider->GetTypedOuter<UBlueprintGeneratedClass>())
1901       Объявляет — const TArray<USCS_Node*>& ActorBlueprintNodes = OwningBlueprint->SimpleConstructionScript->GetAllNodes();
1902       Перебор — for (USCS_Node* Node : ActorBlueprintNodes)
1904         Если (Node->ComponentTemplate->IsA(Binding->GetComponentSource()->GetComponentClass()))
1906           Вызывает FilteredComponents.Add(Node->ComponentTemplate)
1912     Перебор — for (const UActorComponent* Component : FilteredComponents)
1915       Объявляет — FName Name = Component ? FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(Component) : FName();
1916       Вызывает ComponentNames.Add(Name)
1918       Объявляет — FSoftObjectPath Path = Component ? FSoftObjectPath::GetOrCreateIDForObject(Component) : FSoftObjectPath();
1919       Вызывает ComponentHandles.Add(MakeShared<FSoftObjectPath>(Path))
1921       Если (Name.ToString() == SelectedComponentName.ToString())
1923         Записывает в SelectedComponentHandle значение ComponentHandles.Last()
1929 Вызывает InHeaderRow .NameContent() [ ComponentPropertyHandle->CreatePropertyNameWidget(FText::FromName(BindingName)) ] .ValueContent() [ SNew(SComboBox<FComponentHandle>) .IsEnabled(Binding && !Binding->IsPrimaryBinding()) .OptionsSource(&ComponentHandles) .InitiallySelectedItem(SelectedComponentHandle) .OnGenerateWidget_Lambda([](const FComponentHandle InComponentHandle) { const UActorComponent* Component = Cast<UActorComponent>(InComponentHandle->ResolveObject()); return SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(Component ? FSlateIconFinder::FindIconBrushForClass(Component->GetClass(), TEXT("SCS.Component")) : nullptr) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(2.0f, 0, 0, 0) [ SNew(STextBlock) .Text(Component ? FText::FromName(FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(Component)) : LOCTEXT("AutoName", "Auto")) ]; }) .OnSelectionChanged_Lambda([ComponentPropertyHandle](const FComponentHandle InComponentHandle, ESelectInfo::Type InInfo) { if (InInfo != ESelectInfo::Direct) { const UActorComponent* Component = Cast<UActorComponent>(InComponentHandle->ResolveObject()); ComponentPropertyHandle->SetValue(FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(Component)); } }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image_Lambda([this, ComponentPropertyHandle]()-> const FSlateBrush* { FName Name; ComponentPropertyHandle->GetValue(Name); int32 Index = ComponentNames.Find(Name); const UActorComponent* Component = (Index == INDEX_NONE) ? nullptr : Cast<UActorComponent>(ComponentHandles[Index]->ResolveObject()); return Component ? FSlateIconFinder::FindIconBrushForClass(Component->GetClass(), TEXT("SCS.Component")) : nullptr; }) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(2.0f, 0, 0, 0) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([ComponentPropertyHandle]() { FName Name; ComponentPropertyHandle->GetValue(Name); return Name.IsNone() ? LOCTEXT("AutoName", "Auto") : FText::FromName(Name); }) ] ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([](TSharedPtr<IPropertyHandle> PropertyHandle) { const TSharedPtr<IPropertyHandle> ComponentPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ComponentName)); return PropertyHandle->GetIndexInArray() != 0 && ComponentPropertyHandle->CanResetToDefault(); }), FResetToDefaultHandler::CreateLambda([](TSharedPtr<IPropertyHandle> PropertyHandle) { TSharedPtr<IPropertyHandle> ComponentPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ComponentName)); ComponentPropertyHandle->ResetToDefault(); }) ))
```

<a id="sym-59706"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c2f02

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1941 · function

```
FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c2f02(const FComponentHandle InComponentHandle)
```

Лямбда AST · строки 1941–1961

```
1940 Захват лямбды — []
1942 Объявляет — const UActorComponent* Component = Cast<UActorComponent>(InComponentHandle->ResolveObject());
1944 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(Component ? FSlateIconFinder::FindIconBrushForClass(Component->GetClass(), TEXT("SCS.Component")) : nullptr) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(2.0f, 0, 0, 0) [ SNew(STextBlock) .Text(Component ? FText::FromName(FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(Component)) : LOCTEXT("AutoName", "Auto")) ]
```

<a id="sym-59707"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3002

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1963 · function

```
FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3002(const FComponentHandle InComponentHandle, ESelectInfo::Type InInfo)
```

Лямбда AST · строки 1963–1969

```
1962 Захват лямбды — [ComponentPropertyHandle]
1964 Если (InInfo != ESelectInfo::Direct)
1966   Объявляет — const UActorComponent* Component = Cast<UActorComponent>(InComponentHandle->ResolveObject());
1967   Вызывает ComponentPropertyHandle->SetValue(FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(Component))
```

<a id="sym-59708"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1978 · function

```
const FSlateBrush * FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3102()
```

Лямбда AST · строки 1978–1985

```
1977 Захват лямбды — [this, ComponentPropertyHandle]
1979 Объявляет — FName Name;
1980 Вызывает ComponentPropertyHandle->GetValue(Name)
1982 Объявляет — int32 Index = ComponentNames.Find(Name);
1983 Объявляет — const UActorComponent* Component = (Index == INDEX_NONE) ? nullptr : Cast<UActorComponent>(ComponentHandles[Index]->ResolveObject());
1984 Возвращает Component ? FSlateIconFinder::FindIconBrushForClass(Component->GetClass(), TEXT("SCS.Component")) : nullptr
```

<a id="sym-59709"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 1996 · function

```
FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3202()
```

Лямбда AST · строки 1996–2000

```
1995 Захват лямбды — [ComponentPropertyHandle]
1997 Объявляет — FName Name;
1998 Вызывает ComponentPropertyHandle->GetValue(Name)
1999 Возвращает Name.IsNone() ? LOCTEXT("AutoName", "Auto") : FText::FromName(Name)
```

<a id="sym-59710"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 2006 · function

```
FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3302(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 2006–2009

```
2005 Захват лямбды — []
2007 Объявляет — const TSharedPtr<IPropertyHandle> ComponentPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ComponentName));
2008 Возвращает PropertyHandle->GetIndexInArray() != 0 && ComponentPropertyHandle->CanResetToDefault()
```

<a id="sym-59711"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.cpp, строка 2011 · function

```
FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader::__anonb406dc4c3402(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 2011–2014

```
2010 Захват лямбды — []
2012 Объявляет — TSharedPtr<IPropertyHandle> ComponentPropertyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptimusDeformerInstanceComponentBinding, ComponentName));
2013 Вызывает ComponentPropertyHandle->ResetToDefault()
```

<a id="sym-59712"></a>

## FOptimusDataTypeRefCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusDataTypeRefCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59592)

<a id="sym-59713"></a>

## FOptimusDataTypeRefCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 32 · prototype

```
void FOptimusDataTypeRefCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59593)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59714"></a>

## FOptimusDataTypeRefCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 38 · prototype

```
void FOptimusDataTypeRefCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59596)

<a id="sym-59715"></a>

## FOptimusDataTypeRefCustomization::SetUsageMaskOverride

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 44 · function

```
void FOptimusDataTypeRefCustomization::SetUsageMaskOverride(EOptimusDataTypeUsageFlags InOverride)
```

Выполняет присваивание UsageMaskOverride из InOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в UsageMaskOverride значение InOverride
```

<a id="sym-59716"></a>

## FOptimusDataTypeRefCustomization::GetCurrentDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 51 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRefCustomization::GetCurrentDataType() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59597)

<a id="sym-59717"></a>

## FOptimusDataTypeRefCustomization::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 52 · prototype

```
void FOptimusDataTypeRefCustomization::OnDataTypeChanged(FOptimusDataTypeHandle InDataType)
```

[Разбор связанной реализации](symbols-0060.md#sym-59598)

<a id="sym-59718"></a>

## FOptimusDataTypeRefCustomization::GetDeclarationText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 54 · prototype

```
FText FOptimusDataTypeRefCustomization::GetDeclarationText() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59599)

<a id="sym-59719"></a>

## FOptimusExecutionDomainCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 69 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusExecutionDomainCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59600)

<a id="sym-59720"></a>

## FOptimusExecutionDomainCustomization::FOptimusExecutionDomainCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 71 · prototype

```
FOptimusExecutionDomainCustomization::FOptimusExecutionDomainCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59601)

<a id="sym-59721"></a>

## FOptimusExecutionDomainCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 74 · prototype

```
void FOptimusExecutionDomainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59602)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59722"></a>

## FOptimusExecutionDomainCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 79 · function

```
void FOptimusExecutionDomainCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 79–83

```
83 Пустое тело функции.
```

<a id="sym-59723"></a>

## FOptimusExecutionDomainCustomization::FormatContextName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 97 · prototype

```
FText FOptimusExecutionDomainCustomization::FormatContextName(FName InName) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59614)

<a id="sym-59724"></a>

## FOptimusExecutionDomainCustomization::UpdateContextNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 101 · prototype

```
void FOptimusExecutionDomainCustomization::UpdateContextNames()
```

[Разбор связанной реализации](symbols-0060.md#sym-59615)

<a id="sym-59725"></a>

## FOptimusExecutionDomainCustomization::SetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 103 · prototype

```
void FOptimusExecutionDomainCustomization::SetExecutionDomain(TSharedRef<IPropertyHandle> InPropertyHandle,const FOptimusExecutionDomain & InExecutionDomain,DomainFlags InSetFlags=DomainAll)
```

[Разбор связанной реализации](symbols-0060.md#sym-59616)

<a id="sym-59726"></a>

## FOptimusExecutionDomainCustomization::TryGetSingleExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 109 · prototype

```
TOptional<FOptimusExecutionDomain> FOptimusExecutionDomainCustomization::TryGetSingleExecutionDomain(TSharedRef<IPropertyHandle> InPropertyHandle,DomainFlags InCompareFlags=DomainAll,bool bInCheckMultiples=true)
```

[Разбор связанной реализации](symbols-0060.md#sym-59617)

<a id="sym-59727"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 123 · prototype

```
ENUM_CLASS_FLAGS(FOptimusExecutionDomainCustomization::DomainFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-59728"></a>

## FOptimusDataDomainCustomization::DECLARE_EVENT_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 130 · prototype

```
FOptimusDataDomainCustomization::DECLARE_EVENT_OneParam(FOptimusDataDomainCustomization,FOnDataDomainChanged,const FOptimusDataDomain &)
```

Явное объявление · строки 130–130

```
Объявляет событие. Аргументы объявления — (FOptimusDataDomainCustomization,FOnDataDomainChanged,const FOptimusDataDomain &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-59729"></a>

## FOptimusDataDomainCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 132 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusDataDomainCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59618)

<a id="sym-59730"></a>

## FOptimusDataDomainCustomization::FOptimusDataDomainCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 134 · prototype

```
FOptimusDataDomainCustomization::FOptimusDataDomainCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59619)

<a id="sym-59731"></a>

## FOptimusDataDomainCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 137 · prototype

```
void FOptimusDataDomainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59621)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59732"></a>

## FOptimusDataDomainCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 142 · function

```
void FOptimusDataDomainCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 142–146

```
146 Пустое тело функции.
```

<a id="sym-59733"></a>

## FOptimusDataDomainCustomization::SetAllowParameters

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 148 · prototype

```
void FOptimusDataDomainCustomization::SetAllowParameters(const bool bInAllowParameters)
```

[Разбор связанной реализации](symbols-0060.md#sym-59637)

<a id="sym-59734"></a>

## FOptimusDataDomainCustomization::FormatDomainDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 164 · prototype

```
FText FOptimusDataDomainCustomization::FormatDomainDimensionNames(TSharedRef<TArray<FName>> InDimensionNames) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59620)

<a id="sym-59735"></a>

## FOptimusDataDomainCustomization::GenerateDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 168 · prototype

```
void FOptimusDataDomainCustomization::GenerateDimensionNames(const TArray<UObject * > & InOwningObjects)
```

[Разбор связанной реализации](symbols-0060.md#sym-59638)

<a id="sym-59736"></a>

## FOptimusDataDomainCustomization::TryGetSingleDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 172 · prototype

```
TOptional<FOptimusDataDomain> FOptimusDataDomainCustomization::TryGetSingleDataDomain(TSharedRef<IPropertyHandle> InPropertyHandle,DomainFlags InCompareFlags=DomainAll,bool bInCheckMultiples=true)
```

[Разбор связанной реализации](symbols-0060.md#sym-59640)

<a id="sym-59737"></a>

## FOptimusDataDomainCustomization::SetDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 178 · prototype

```
void FOptimusDataDomainCustomization::SetDataDomain(TSharedRef<IPropertyHandle> InPropertyHandle,const FOptimusDataDomain & InDataDomain,DomainFlags InSetFlags=DomainAll)
```

[Разбор связанной реализации](symbols-0060.md#sym-59641)

<a id="sym-59738"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 194 · prototype

```
ENUM_CLASS_FLAGS(FOptimusDataDomainCustomization::DomainFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-59739"></a>

## FOptimusShaderTextCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 200 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusShaderTextCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59642)

<a id="sym-59740"></a>

## FOptimusShaderTextCustomization::FOptimusShaderTextCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 202 · prototype

```
FOptimusShaderTextCustomization::FOptimusShaderTextCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59643)

<a id="sym-59741"></a>

## FOptimusShaderTextCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 205 · prototype

```
void FOptimusShaderTextCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59644)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59742"></a>

## FOptimusShaderTextCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 210 · function

```
void FOptimusShaderTextCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 210–213

```
213 Пустое тело функции.
```

<a id="sym-59743"></a>

## FOptimusShaderTextCustomization::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 227 · prototype

```
FText FOptimusShaderTextCustomization::GetShaderText() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59645)

<a id="sym-59744"></a>

## FOptimusParameterBindingCustomization::FColumnSizeData::FColumnSizeData

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 236 · function

```
FOptimusParameterBindingCustomization::FColumnSizeData::FColumnSizeData()
```

AST · строки 236–236

```
236 Инициализирует — : DataTypeColumnSize(0.5f) , DataDomainColumnSize(0.5f)
236 Пустое тело функции.
```

<a id="sym-59745"></a>

## FOptimusParameterBindingCustomization::FColumnSizeData::GetDataTypeColumnSize

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 238 · function

```
float FOptimusParameterBindingCustomization::FColumnSizeData::GetDataTypeColumnSize() const
```

AST · строки 238–238

```
238 Возвращает DataTypeColumnSize
```

<a id="sym-59746"></a>

## FOptimusParameterBindingCustomization::FColumnSizeData::OnDataTypeColumnResized

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 239 · function

```
void FOptimusParameterBindingCustomization::FColumnSizeData::OnDataTypeColumnResized(float InSize)
```

Выполняет присваивание DataTypeColumnSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–239

```
239 Записывает в DataTypeColumnSize значение InSize
```

<a id="sym-59747"></a>

## FOptimusParameterBindingCustomization::FColumnSizeData::GetDataDomainColumnSize

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 240 · function

```
float FOptimusParameterBindingCustomization::FColumnSizeData::GetDataDomainColumnSize() const
```

AST · строки 240–240

```
240 Возвращает DataDomainColumnSize
```

<a id="sym-59748"></a>

## FOptimusParameterBindingCustomization::FColumnSizeData::OnDataDomainColumnResized

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 241 · function

```
void FOptimusParameterBindingCustomization::FColumnSizeData::OnDataDomainColumnResized(float InSize)
```

Выполняет присваивание DataDomainColumnSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–241

```
241 Записывает в DataDomainColumnSize значение InSize
```

<a id="sym-59749"></a>

## FOptimusParameterBindingCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 247 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusParameterBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59659)

<a id="sym-59750"></a>

## FOptimusParameterBindingCustomization::IsAtomicCheckBoxVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 248 · prototype

```
EVisibility FOptimusParameterBindingCustomization::IsAtomicCheckBoxVisible(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0060.md#sym-59660)

<a id="sym-59751"></a>

## FOptimusParameterBindingCustomization::IsSupportReadCheckBoxVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 249 · prototype

```
EVisibility FOptimusParameterBindingCustomization::IsSupportReadCheckBoxVisible(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0060.md#sym-59661)

<a id="sym-59752"></a>

## FOptimusParameterBindingCustomization::FOptimusParameterBindingCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 251 · prototype

```
FOptimusParameterBindingCustomization::FOptimusParameterBindingCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59662)

<a id="sym-59753"></a>

## FOptimusParameterBindingCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 254 · prototype

```
void FOptimusParameterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59663)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59754"></a>

## FOptimusParameterBindingCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 259 · prototype

```
void FOptimusParameterBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59668)

<a id="sym-59755"></a>

## FOptimusParameterBindingArrayBuilder::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 271 · prototype

```
TSharedRef<FOptimusParameterBindingArrayBuilder> FOptimusParameterBindingArrayBuilder::MakeInstance(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedPtr<FOptimusParameterBindingCustomization::FColumnSizeData> InColumnSizeData,const bool bInAllowParameters)
```

[Разбор связанной реализации](symbols-0060.md#sym-59672)

<a id="sym-59756"></a>

## FOptimusParameterBindingArrayBuilder::FOptimusParameterBindingArrayBuilder

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 276 · prototype

```
FOptimusParameterBindingArrayBuilder::FOptimusParameterBindingArrayBuilder(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedPtr<FOptimusParameterBindingCustomization::FColumnSizeData> InColumnSizeData,const bool bInAllowParameters)
```

[Разбор связанной реализации](symbols-0060.md#sym-59673)

<a id="sym-59757"></a>

## FOptimusParameterBindingArrayBuilder::GenerateHeaderRowContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 282 · prototype

```
void FOptimusParameterBindingArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0060.md#sym-59674)

Комментарий исходника

```
FDetailArrayBuilder Interface
```

<a id="sym-59758"></a>

## FOptimusParameterBindingArrayBuilder::GenerateWrapperStructHeaderRowContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 285 · prototype

```
void FOptimusParameterBindingArrayBuilder::GenerateWrapperStructHeaderRowContent(FDetailWidgetRow & NodeRow,TSharedRef<SWidget> NameContent)
```

[Разбор связанной реализации](symbols-0060.md#sym-59675)

Комментарий исходника

```
Used by FOptimusParameterBindingArrayCustomization
```

<a id="sym-59759"></a>

## FOptimusParameterBindingArrayBuilder::OnGenerateEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 288 · prototype

```
void FOptimusParameterBindingArrayBuilder::OnGenerateEntry(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59676)

<a id="sym-59760"></a>

## FOptimusParameterBindingArrayCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 301 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusParameterBindingArrayCustomization::MakeInstance()
```

AST · строки 301–304

```
303 Возвращает MakeShared<FOptimusParameterBindingArrayCustomization>()
```

<a id="sym-59761"></a>

## FOptimusParameterBindingArrayCustomization::FOptimusParameterBindingArrayCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 306 · prototype

```
FOptimusParameterBindingArrayCustomization::FOptimusParameterBindingArrayCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59677)

<a id="sym-59762"></a>

## FOptimusParameterBindingArrayCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 309 · prototype

```
void FOptimusParameterBindingArrayCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59678)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59763"></a>

## FOptimusParameterBindingArrayCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 314 · prototype

```
void FOptimusParameterBindingArrayCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59679)

<a id="sym-59764"></a>

## FOptimusValueContainerStructCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 328 · function

```
TSharedRef<IPropertyTypeCustomization> FOptimusValueContainerStructCustomization::MakeInstance()
```

AST · строки 328–331

```
330 Возвращает MakeShared<FOptimusValueContainerStructCustomization>()
```

<a id="sym-59765"></a>

## FOptimusValueContainerStructCustomization::FOptimusValueContainerStructCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 333 · prototype

```
FOptimusValueContainerStructCustomization::FOptimusValueContainerStructCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59680)

<a id="sym-59766"></a>

## FOptimusValueContainerStructCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 335 · prototype

```
void FOptimusValueContainerStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59681)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59767"></a>

## FOptimusValueContainerStructCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 340 · prototype

```
void FOptimusValueContainerStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59682)

<a id="sym-59768"></a>

## FOptimusValidatedNameCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 354 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusValidatedNameCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59684)

<a id="sym-59769"></a>

## FOptimusValidatedNameCustomization::FOptimusValidatedNameCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 356 · prototype

```
FOptimusValidatedNameCustomization::FOptimusValidatedNameCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59683)

<a id="sym-59770"></a>

## FOptimusValidatedNameCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 359 · prototype

```
void FOptimusValidatedNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59685)

Комментарий исходника

```
IPropertyTypeCustomization overrides
```

<a id="sym-59771"></a>

## FOptimusValidatedNameCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 364 · function

```
void FOptimusValidatedNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 364–368

```
368 Пустое тело функции.
```

<a id="sym-59772"></a>

## FOptimusSourceDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 377 · prototype

```
TSharedRef<IDetailCustomization> FOptimusSourceDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59690)

<a id="sym-59773"></a>

## FOptimusSourceDetailsCustomization::FOptimusSourceDetailsCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 380 · prototype

```
FOptimusSourceDetailsCustomization::FOptimusSourceDetailsCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59689)

<a id="sym-59774"></a>

## FOptimusSourceDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 383 · prototype

```
void FOptimusSourceDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0060.md#sym-59691)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-59775"></a>

## FOptimusSourceDetailsCustomization::GetText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 392 · prototype

```
FText FOptimusSourceDetailsCustomization::GetText() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59692)

<a id="sym-59776"></a>

## FOptimusSourceDetailsCustomization::OnTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 393 · prototype

```
void FOptimusSourceDetailsCustomization::OnTextChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-0060.md#sym-59693)

<a id="sym-59777"></a>

## FOptimusComponentSourceBindingDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 401 · prototype

```
TSharedRef<IDetailCustomization> FOptimusComponentSourceBindingDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59695)

<a id="sym-59778"></a>

## FOptimusComponentSourceBindingDetailsCustomization::FOptimusComponentSourceBindingDetailsCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 404 · prototype

```
FOptimusComponentSourceBindingDetailsCustomization::FOptimusComponentSourceBindingDetailsCustomization()
```

[Разбор связанной реализации](symbols-0060.md#sym-59694)

<a id="sym-59779"></a>

## FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 407 · prototype

```
void FOptimusComponentSourceBindingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0060.md#sym-59696)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-59780"></a>

## FOptimusComponentSourceBindingDetailsCustomization::ComponentSourceChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 411 · prototype

```
void FOptimusComponentSourceBindingDetailsCustomization::ComponentSourceChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0060.md#sym-59698)

Комментарий исходника

```
Handle combo box selection.
```

<a id="sym-59781"></a>

## FOptimusResourceDescriptionDetailsCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 426 · prototype

```
TSharedRef<IDetailCustomization> FOptimusResourceDescriptionDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59699)

<a id="sym-59782"></a>

## FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 430 · prototype

```
void FOptimusResourceDescriptionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0060.md#sym-59700)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-59783"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::MakeInstance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 444 · prototype

```
TSharedRef<IPropertyTypeCustomization> FOptimusDeformerInstanceComponentBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0060.md#sym-59704)

<a id="sym-59784"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::FOptimusDeformerInstanceComponentBindingCustomization

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 447 · prototype

```
FOptimusDeformerInstanceComponentBindingCustomization::FOptimusDeformerInstanceComponentBindingCustomization()
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-59785"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 450 · prototype

```
void FOptimusDeformerInstanceComponentBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0060.md#sym-59705)

Комментарий исходника

```
-- IPropertyTypeCustomization overrides
```

<a id="sym-59786"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::CustomizeChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 455 · function

```
void FOptimusDeformerInstanceComponentBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 455–459

```
459 Пустое тело функции.
```

<a id="sym-59787"></a>

## FOptimusDeformerInstanceComponentBindingCustomization::ComponentsReplaced

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusDetailsCustomization.h, строка 461 · prototype

```
void FOptimusDeformerInstanceComponentBindingCustomization::ComponentsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-59788"></a>

## FOptimusEditor::FOptimusEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 69 · function

```
FOptimusEditor::FOptimusEditor()
```

AST · строки 69–72

```
70 Пустое тело функции.
```

<a id="sym-59789"></a>

## FOptimusEditor::~FOptimusEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 75 · function

```
FOptimusEditor::~FOptimusEditor()
```

AST · строки 75–90

```
77 Если (DeformerObject)
79   Вызывает DeformerObject->GetCompileBeginDelegate().RemoveAll(this)
80   Вызывает DeformerObject->GetCompileEndDelegate().RemoveAll(this)
81   Вызывает DeformerObject->GetCompileMessageDelegate().RemoveAll(this)
82   Вызывает DeformerObject->GetNotifyDelegate().RemoveAll(this)
85 Если (PersonaToolkit.IsValid())
87   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
88   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-59790"></a>

## FOptimusEditor::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 93 · function

```
void FOptimusEditor::Construct(const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost,UOptimusDeformer * InDeformerObject)
```

AST · строки 93–198

```
98 Записывает в DeformerObject значение InDeformerObject
100 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
102 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
103 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP(this, &FOptimusEditor::HandlePreviewSceneCreated)
104 Записывает в PersonaToolkitArgs.bPreviewMeshCanUseDifferentSkeleton значение true
105 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InDeformerObject, PersonaToolkitArgs)
107 Вызывает PersonaToolkit->GetPreviewScene()->SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode::Animation)
111 Вызывает PersonaToolkit->GetPreviewScene()->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &FOptimusEditor::HandlePreviewMeshChanged))
119 Записывает в EditorGraph значение NewObject<UOptimusEditorGraph>( DeformerObject, UOptimusEditorGraph::StaticClass(), NAME_None, RF_Transient)
122 Записывает в EditorGraph->Schema значение UOptimusEditorGraphSchema::StaticClass()
125 Записывает в EditorGraph->WeakEditor значение SharedThis(this)
127 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
128 Объявляет — constexpr bool bCreateDefaultToolbar = true;
132 Вызывает InitAssetEditor(InMode, InToolkitHost, OptimusEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InDeformerObject)
135 Вызывает BindCommands()
138 Вызывает AddApplicationMode(FOptimusEditorMode::ModeId,MakeShareable(new FOptimusEditorMode(SharedThis(this))))
142 Вызывает CreateMessageLog()
144 Вызывает CreateWidgets()
146 Вызывает SetCurrentMode(FOptimusEditorMode::ModeId)
148 Вызывает RegisterToolbar()
152 Перебор — for (UOptimusNodeGraph* Graph: DeformerObject->GetGraphs())
154   Если (Graph->GetGraphType() == EOptimusNodeGraphType::Update)
156     Записывает в PreviousEditedNodeGraph значение UpdateGraph = Graph
157     Выходит из ближайшего цикла или switch — break;
160 Вызывает SetEditGraph(UpdateGraph)
164 Вызывает DeformerObject->GetActionStack()->SetTransactionScopeFunctions( [](UObject* InTransactObject, const FString& Title)->int32 { int32 TransactionId = INDEX_NONE; if (GEditor && GEditor->Trans) { InTransactObject->SetFlags(RF_Transactional); TransactionId = GEditor->BeginTransaction(TEXT(""), FText::FromString(Title), InTransactObject); InTransactObject->Modify(); } return TransactionId; }, [](int32 InTransactionId) { if (GEditor && GEditor->Trans && InTransactionId >= 0) { // For reasons I cannot fathom, EndTransaction returns the active index upon // entry, rather than the active index on exit. Which makes it one higher than // the index we got from BeginTransaction ¯\_(ツ)_/¯ int32 TransactionId = GEditor->EndTransaction(); check(InTransactionId == (TransactionId - 1)); } } )
188 Вызывает DeformerObject->GetNotifyDelegate().AddSP(this, &FOptimusEditor::OnDeformerModified)
190 Вызывает DeformerObject->GetCompileBeginDelegate().AddSP(this, &FOptimusEditor::CompileBegin)
191 Вызывает DeformerObject->GetCompileEndDelegate().AddSP(this, &FOptimusEditor::CompileEnd)
192 Вызывает DeformerObject->GetCompileMessageDelegate().AddSP(this, &FOptimusEditor::OnCompileMessage)
194 Если (PersonaToolkit->GetPreviewMesh())
196   Вызывает HandlePreviewMeshChanged(nullptr, PersonaToolkit->GetPreviewMesh())
```

<a id="sym-59791"></a>

## FOptimusEditor::Construct::__anonbb71e9b40102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 165 · function

```
int32 FOptimusEditor::Construct::__anonbb71e9b40102(UObject* InTransactObject, const FString& Title)
```

Лямбда AST · строки 165–174

```
165 Захват лямбды — []
166 Объявляет — int32 TransactionId = INDEX_NONE;
167 Если (GEditor && GEditor->Trans)
169   Вызывает InTransactObject->SetFlags(RF_Transactional)
170   Записывает в TransactionId значение GEditor->BeginTransaction(TEXT(""), FText::FromString(Title), InTransactObject)
171   Вызывает InTransactObject->Modify()
173 Возвращает TransactionId
```

<a id="sym-59792"></a>

## FOptimusEditor::Construct::__anonbb71e9b40202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 175 · function

```
FOptimusEditor::Construct::__anonbb71e9b40202(int32 InTransactionId)
```

Лямбда AST · строки 175–184

```
175 Захват лямбды — []
176 Если (GEditor && GEditor->Trans && InTransactionId >= 0)
181   Объявляет — int32 TransactionId = GEditor->EndTransaction();
182   Вызывает check(InTransactionId == (TransactionId - 1))
```

<a id="sym-59793"></a>

## FOptimusEditor::GetDeformer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 201 · function

```
UOptimusDeformer * FOptimusEditor::GetDeformer() const
```

AST · строки 201–204

```
203 Возвращает DeformerObject
```

<a id="sym-59794"></a>

## FOptimusEditor::GetMessageLog

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 207 · function

```
TSharedRef<IMessageLogListing> FOptimusEditor::GetMessageLog() const
```

Возвращает результат CompilerResultsListing.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает CompilerResultsListing.ToSharedRef()
```

<a id="sym-59795"></a>

## FOptimusEditor::GetGraphCollectionRootName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 213 · function

```
FText FOptimusEditor::GetGraphCollectionRootName() const
```

AST · строки 213–216

```
215 Возвращает FText::FromName(DeformerObject->GetFName())
```

<a id="sym-59796"></a>

## FOptimusEditor::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 219 · function

```
UOptimusActionStack * FOptimusEditor::GetActionStack() const
```

Возвращает результат DeformerObject->GetActionStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает DeformerObject->GetActionStack()
```

<a id="sym-59797"></a>

## FOptimusEditor::InspectObject

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 225 · function

```
void FOptimusEditor::InspectObject(UObject * InObject)
```

AST · строки 225–232

```
228 Вызывает PropertyDetailsWidget->SetObject(InObject, /*bForceRefresh=*/true)
231 Вызывает GetTabManager()->TryInvokeTab(FPersonaTabs::DetailsID)
```

<a id="sym-59798"></a>

## FOptimusEditor::InspectObjects

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 235 · function

```
void FOptimusEditor::InspectObjects(const TArray<UObject * > & InObjects)
```

AST · строки 235–241

```
237 Вызывает PropertyDetailsWidget->SetObjects(InObjects, /*bForceRefresh=*/true)
240 Вызывает GetTabManager()->TryInvokeTab(FPersonaTabs::DetailsID)
```

<a id="sym-59799"></a>

## FOptimusEditor::GetToolkitFName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 244 · function

```
FName FOptimusEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DeformerGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FName("DeformerGraphEditor")
```

<a id="sym-59800"></a>

## FOptimusEditor::GetBaseToolkitName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 250 · function

```
FText FOptimusEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Deformer Graph Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает LOCTEXT("AppLabel", "Deformer Graph Editor")
```

<a id="sym-59801"></a>

## FOptimusEditor::GetWorldCentricTabPrefix

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 256 · function

```
FString FOptimusEditor::GetWorldCentricTabPrefix() const
```

AST · строки 256–259

```
258 Возвращает LOCTEXT("WorldCentricTabPrefix", "Deformer Graph Editor ").ToString()
```

<a id="sym-59802"></a>

## FOptimusEditor::GetWorldCentricTabColorScale

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 262 · function

```
FLinearColor FOptimusEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.2f, 0.6f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FLinearColor(0.2f, 0.2f, 0.6f, 0.5f)
```

<a id="sym-59803"></a>

## FOptimusEditor::OnClose

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 268 · function

```
void FOptimusEditor::OnClose()
```

AST · строки 268–273

```
270 Вызывает StoreCurrentViewLocation()
272 Вызывает IOptimusEditor::OnClose()
```

<a id="sym-59804"></a>

## FOptimusEditor::SetEditGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 276 · function

```
bool FOptimusEditor::SetEditGraph(UOptimusNodeGraph * InNodeGraph)
```

AST · строки 276–310

```
278 Если (ensure(InNodeGraph))
280   Записывает в PreviousEditedNodeGraph значение EditorGraph->NodeGraph
283   Вызывает StoreCurrentViewLocation()
285   Вызывает GraphEditorWidget->ClearSelectionSet()
287   Вызывает EditorGraph->Reset()
288   Вызывает EditorGraph->InitFromNodeGraph(InNodeGraph)
292   Объявляет — FVector2D Location;
293   Объявляет — float Zoom;
294   Если (InNodeGraph->GetViewLocationAndZoom(Location, Zoom))
296     Вызывает GraphEditorWidget->SetViewLocation(UE::Slate::FDeprecateVector2DParameter(Location), Zoom)
298   Иначе
300     Вызывает GraphEditorWidget->ZoomToFit(false)
303   Вызывает RefreshEvent.Broadcast()
304   Возвращает true
306 Иначе
308   Возвращает false
```

<a id="sym-59805"></a>

## FOptimusEditor::AddReferencedObjects

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 313 · function

```
void FOptimusEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 313–316

```
314 Пустое тело функции.
```

<a id="sym-59806"></a>

## FOptimusEditor::Compile

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 319 · function

```
void FOptimusEditor::Compile()
```

AST · строки 319–327

```
321 Если (DeformerObject->Compile())
```

<a id="sym-59807"></a>

## FOptimusEditor::ZoomToFitGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 329 · function

```
void FOptimusEditor::ZoomToFitGraph()
```

AST · строки 329–337

```
331 Если (GraphEditorWidget)
334   Объявляет — constexpr bool bOnlySelection = true;
335   Вызывает GraphEditorWidget->ZoomToFit(bOnlySelection)
```

<a id="sym-59808"></a>

## FOptimusEditor::CanCompile

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 339 · function

```
bool FOptimusEditor::CanCompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–342

```
341 Возвращает true
```

<a id="sym-59809"></a>

## FOptimusEditor::CompileBegin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 345 · function

```
void FOptimusEditor::CompileBegin(UOptimusDeformer * InDeformer)
```

AST · строки 345–353

```
347 Вызывает RemoveDataProviders()
349 Вызывает Diagnostics.Reset()
350 Вызывает OnDiagnosticsUpdated().Broadcast()
352 Вызывает CompilerResultsListing->ClearMessages()
```

<a id="sym-59810"></a>

## FOptimusEditor::CompileEnd

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 356 · function

```
void FOptimusEditor::CompileEnd(UOptimusDeformer * InDeformer)
```

Передаёт управление InstallDataProviders без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает InstallDataProviders()
```

<a id="sym-59811"></a>

## FOptimusEditor::OnCompileMessage

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 362 · function

```
void FOptimusEditor::OnCompileMessage(FOptimusCompilerDiagnostic const & Diagnostic)
```

AST · строки 362–430

```
364 Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
365 Если (Diagnostic.Level == EOptimusDiagnosticLevel::Warning)
367   Записывает в Severity значение EMessageSeverity::Warning
369 Иначе
369   Если (Diagnostic.Level == EOptimusDiagnosticLevel::Error)
371     Записывает в Severity значение EMessageSeverity::Error
374 Если (Diagnostic.Line != INDEX_NONE)
376   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(Severity, Diagnostic.Message);
378   Если (UObject const* TokenObject = Diagnostic.Object.Get())
382     Вызывает Message->AddToken(FActionToken::Create( LOCTEXT("OpenInShaderTextEditor", "Open in shader text editor."), FText::FromString(TokenObject->GetName()), FOnActionTokenExecuted::CreateLambda([Event = OnSelectedNodesChanged(), TabManagerPtr = GetTabManager(), TokenObject] { TabManagerPtr->TryInvokeTab(FOptimusEditorShaderTextEditorTabSummoner::TabId); UObject* MutableTokenObject = const_cast<UObject*>(TokenObject); Event.Broadcast({ MutableTokenObject }); }) ))
393   Иначе
393     Если (!Diagnostic.AbsoluteFilePath.IsEmpty())
396       Если (ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::LoadModulePtr<ISourceCodeAccessModule>("SourceCodeAccess"))
398         Вызывает Message->AddToken(FActionToken::Create( LOCTEXT("OpenInExternalEditor", "Open in external text editor."), FText::FromString(Diagnostic.AbsoluteFilePath), FOnActionTokenExecuted::CreateLambda([SourceCodeAccessModule, Path = Diagnostic.AbsoluteFilePath, Line = Diagnostic.Line, Column = Diagnostic.ColumnStart] { SourceCodeAccessModule->GetAccessor().OpenFileAtLine(Path, Line, Column); }) ))
409   Вызывает CompilerResultsListing->AddMessage(Message, false)
411 Иначе
413   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(Severity, Diagnostic.Message);
415   Если (UObject const* TokenObject = Diagnostic.Object.Get())
419     Объявляет — static auto DummyActivation = [](const TSharedRef<class IMessageToken>&) {};
420     Вызывает Message->AddToken(FUObjectToken::Create(TokenObject)->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda(DummyActivation)))
423   Вызывает CompilerResultsListing->AddMessage(Message, false)
427 Вызывает Diagnostics.Add(Diagnostic)
429 Вызывает OnDiagnosticsUpdated().Broadcast()
```

<a id="sym-59812"></a>

## FOptimusEditor::OnCompileMessage::__anonbb71e9b40302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 386 · function

```
FOptimusEditor::OnCompileMessage::__anonbb71e9b40302
```

Лямбда AST · строки 386–390

```
385 Захват лямбды — [Event = OnSelectedNodesChanged(), TabManagerPtr = GetTabManager(), TokenObject]
387 Вызывает TabManagerPtr->TryInvokeTab(FOptimusEditorShaderTextEditorTabSummoner::TabId)
388 Объявляет — UObject* MutableTokenObject = const_cast<UObject*>(TokenObject);
389 Вызывает Event.Broadcast({ MutableTokenObject })
```

<a id="sym-59813"></a>

## FOptimusEditor::OnCompileMessage::__anonbb71e9b40402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 402 · function

```
FOptimusEditor::OnCompileMessage::__anonbb71e9b40402
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [SourceCodeAccessModule, Path = Diagnostic.AbsoluteFilePath, Line = Diagnostic.Line, Column = Diagnostic.ColumnStart]
403 Вызывает SourceCodeAccessModule->GetAccessor().OpenFileAtLine(Path, Line, Column)
```

<a id="sym-59814"></a>

## FOptimusEditor::OnCompileMessage::__anonbb71e9b40502

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 419 · function

```
FOptimusEditor::OnCompileMessage::__anonbb71e9b40502(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — []
419 Пустое тело функции.
```

<a id="sym-59815"></a>

## FOptimusEditor::InstallDataProviders

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 433 · function

```
void FOptimusEditor::InstallDataProviders()
```

AST · строки 433–436

```
434 Пустое тело функции.
```

<a id="sym-59816"></a>

## FOptimusEditor::RemoveDataProviders

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 439 · function

```
void FOptimusEditor::RemoveDataProviders()
```

AST · строки 439–442

```
440 Пустое тело функции.
```

<a id="sym-59817"></a>

## FOptimusEditor::SelectAllNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 445 · function

```
void FOptimusEditor::SelectAllNodes()
```

Передаёт управление GraphEditorWidget->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает GraphEditorWidget->SelectAllNodes()
```

<a id="sym-59818"></a>

## FOptimusEditor::CanSelectAllNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 451 · function

```
bool FOptimusEditor::CanSelectAllNodes() const
```

Возвращает результат GraphEditorWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает GraphEditorWidget.IsValid()
```

<a id="sym-59819"></a>

## FOptimusEditor::DeleteSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 457 · function

```
void FOptimusEditor::DeleteSelectedNodes()
```

AST · строки 457–480

```
459 Объявляет — TArray<UOptimusNode*> NodesToDelete;
460 Перебор — for (UOptimusNode* ModelNode : GetSelectedModelNodes())
462   Если (ModelNode->CanUserDeleteNode())
464     Вызывает NodesToDelete.Add(ModelNode)
468 Если (NodesToDelete.IsEmpty())
470   Завершает вызов без значения
473 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(GraphEditorWidget->GetCurrentGraph());
474 Если (Graph)
476   Вызывает Graph->GetModelGraph()->RemoveNodes(NodesToDelete)
479 Вызывает GraphEditorWidget->ClearSelectionSet()
```

<a id="sym-59820"></a>

## FOptimusEditor::CanDeleteSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 483 · function

```
bool FOptimusEditor::CanDeleteSelectedNodes() const
```

AST · строки 483–505

```
485 Если (IsGraphReadOnly())
487   Возвращает false
490 Если (GraphEditorWidget->GetSelectedNodes().IsEmpty())
492   Возвращает false
495 Перебор — for (UObject* Object : GraphEditorWidget->GetSelectedNodes())
497   Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object);
498   Если (GraphNode && !GraphNode->CanUserDeleteNode())
500     Возвращает false
504 Возвращает true
```

<a id="sym-59821"></a>

## FOptimusEditor::CopySelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 508 · function

```
void FOptimusEditor::CopySelectedNodes() const
```

AST · строки 508–513

```
510 Объявляет — FOptimusEditorClipboard& Clipboard = FOptimusEditorModule::Get().GetClipboard();
512 Вызывает Clipboard.SetClipboardFromNodes(GetSelectedModelNodes())
```

<a id="sym-59822"></a>

## FOptimusEditor::CanCopyNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 516 · function

```
bool FOptimusEditor::CanCopyNodes() const
```

AST · строки 516–533

```
518 Если (GraphEditorWidget->GetSelectedNodes().IsEmpty())
520   Возвращает false
523 Перебор — for (UObject* Object : GraphEditorWidget->GetSelectedNodes())
525   Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object);
526   Если (GraphNode && !GraphNode->CanDuplicateNode())
528     Возвращает false
532 Возвращает true
```

<a id="sym-59823"></a>

## FOptimusEditor::CutSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 536 · function

```
void FOptimusEditor::CutSelectedNodes() const
```

AST · строки 536–548

```
538 Объявляет — FOptimusEditorClipboard& Clipboard = FOptimusEditorModule::Get().GetClipboard();
540 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
541 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
542 Вызывает Clipboard.SetClipboardFromNodes(ModelNodes)
544 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), {});
545 Объявляет — int32 NumCut = ModelGraph->RemoveNodesAndCount(ModelNodes);
546 Объявляет — const FString& ActionTitle = NumCut == 1 ? TEXT("Cut Node") : FString::Printf(TEXT("Cut %d Nodes"), NumCut);
547 Вызывает ActionScope.SetTitle(ActionTitle)
```

<a id="sym-59824"></a>

## FOptimusEditor::CanCutNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 551 · function

```
bool FOptimusEditor::CanCutNodes() const
```

AST · строки 551–554

```
553 Возвращает CanDeleteSelectedNodes() && CanCopyNodes()
```

<a id="sym-59825"></a>

## FOptimusEditor::PasteNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 557 · function

```
void FOptimusEditor::PasteNodes() const
```

AST · строки 557–569

```
559 Объявляет — const FOptimusEditorClipboard& Clipboard = FOptimusEditorModule::Get().GetClipboard();
560 Объявляет — const UOptimusNodeGraph* TransientGraph = Clipboard.GetGraphFromClipboardContent(DeformerObject->GetPackage());
561 Если (!TransientGraph)
563   Завершает вызов без значения
566 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
567 Вызывает ModelGraph->DuplicateNodes( TransientGraph->GetAllNodes(), GraphEditorWidget->GetPasteLocation2f(), TEXT("Paste"))
```

<a id="sym-59826"></a>

## FOptimusEditor::CanPasteNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 572 · function

```
bool FOptimusEditor::CanPasteNodes()
```

AST · строки 572–580

```
574 Если (IsGraphReadOnly())
576   Возвращает false
579 Возвращает FOptimusEditorModule::Get().GetClipboard().HasValidClipboardContent()
```

<a id="sym-59827"></a>

## FOptimusEditor::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 583 · function

```
void FOptimusEditor::DuplicateNodes() const
```

AST · строки 583–589

```
585 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
586 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
588 Вызывает ModelGraph->DuplicateNodes(ModelNodes, GraphEditorWidget->GetPasteLocation2f())
```

<a id="sym-59828"></a>

## FOptimusEditor::CanDuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 592 · function

```
bool FOptimusEditor::CanDuplicateNodes() const
```

AST · строки 592–595

```
594 Возвращает CanCopyNodes() && !IsGraphReadOnly()
```

<a id="sym-59829"></a>

## FOptimusEditor::PackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 598 · function

```
void FOptimusEditor::PackageNodes()
```

AST · строки 598–612

```
600 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Package Nodes"));
601 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
602 Объявляет — TArray<UObject*> NewNodes;
603 Перебор — for (UOptimusNode* ModelNode: GetSelectedModelNodes())
605   Объявляет — UOptimusNode* NewNode = ModelGraph->ConvertCustomKernelToFunction(ModelNode);
606   Если (NewNode)
608     Вызывает NewNodes.Add(NewNode)
611 Вызывает InspectObjects(NewNodes)
```

<a id="sym-59830"></a>

## FOptimusEditor::CanPackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 615 · function

```
bool FOptimusEditor::CanPackageNodes() const
```

AST · строки 615–633

```
617 Если (IsGraphReadOnly())
619   Возвращает false
622 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
623 Объявляет — const UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
624 Перебор — for (UOptimusNode* ModelNode: ModelNodes)
626   Если (!ModelGraph->IsCustomKernel(ModelNode))
628     Возвращает false
632 Возвращает !ModelNodes.IsEmpty()
```

<a id="sym-59831"></a>

## FOptimusEditor::UnpackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 636 · function

```
void FOptimusEditor::UnpackageNodes()
```

AST · строки 636–650

```
638 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Unpackage Nodes"));
639 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
640 Объявляет — TArray<UObject*> NewNodes;
641 Перебор — for (UOptimusNode* ModelNode: GetSelectedModelNodes())
643   Объявляет — UOptimusNode* NewNode = ModelGraph->ConvertFunctionToCustomKernel(ModelNode);
644   Если (NewNode)
646     Вызывает NewNodes.Add(NewNode)
649 Вызывает InspectObjects(NewNodes)
```

<a id="sym-59832"></a>

## FOptimusEditor::CanUnpackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 653 · function

```
bool FOptimusEditor::CanUnpackageNodes() const
```

AST · строки 653–671

```
655 Если (IsGraphReadOnly())
657   Возвращает false
660 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
661 Объявляет — const UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
662 Перебор — for (UOptimusNode* ModelNode: ModelNodes)
664   Если (!ModelGraph->IsKernelFunction(ModelNode))
666     Возвращает false
670 Возвращает !ModelNodes.IsEmpty()
```

<a id="sym-59833"></a>

## FOptimusEditor::CollapseNodesToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 674 · function

```
void FOptimusEditor::CollapseNodesToFunction()
```

AST · строки 674–679

```
676 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
677 Объявляет — UOptimusNode* CollapseNode = ModelGraph->CollapseNodesToFunction(GetSelectedModelNodes());
678 Вызывает InspectObject(CollapseNode)
```

<a id="sym-59834"></a>

## FOptimusEditor::CollapseNodesToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 682 · function

```
void FOptimusEditor::CollapseNodesToSubGraph()
```

AST · строки 682–687

```
684 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
685 Объявляет — UOptimusNode* CollapseNode = ModelGraph->CollapseNodesToSubGraph(GetSelectedModelNodes());
686 Вызывает InspectObject(CollapseNode)
```

<a id="sym-59835"></a>

## FOptimusEditor::CanCollapseNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 690 · function

```
bool FOptimusEditor::CanCollapseNodes() const
```

AST · строки 690–697

```
692 Если (IsGraphReadOnly())
694   Возвращает false
696 Возвращает CanCopyNodes()
```

<a id="sym-59836"></a>

## FOptimusEditor::ExpandCollapsedNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 700 · function

```
void FOptimusEditor::ExpandCollapsedNode()
```

AST · строки 700–710

```
702 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
703 Объявляет — TArray<UObject*> NewNodes;
704 Перебор — for (UOptimusNode* ModelNode: GetSelectedModelNodes())
708   Вызывает ModelGraph->ExpandCollapsedNodes(ModelNode)
```

<a id="sym-59837"></a>

## FOptimusEditor::CanExpandCollapsedNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 713 · function

```
bool FOptimusEditor::CanExpandCollapsedNode() const
```

AST · строки 713–740

```
715 Если (IsGraphReadOnly())
717   Возвращает false
720 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
724 Если (ModelNodes.Num() != 1)
726   Возвращает false
729 Объявляет — const UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
730 Перебор — for (UOptimusNode* ModelNode: ModelNodes)
732   Если (!ModelGraph->IsFunctionReference(ModelNode) && !ModelGraph->IsSubGraphReference(ModelNode))
735     Возвращает false
739 Возвращает !ModelNodes.IsEmpty()
```

<a id="sym-59838"></a>

## FOptimusEditor::ConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 742 · function

```
void FOptimusEditor::ConvertToFunction()
```

AST · строки 742–750

```
744 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Convert to Functions"));
745 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
746 Перебор — for (UOptimusNode* ModelNode: GetSelectedModelNodes())
748   Вызывает ModelGraph->ConvertToFunction(ModelNode)
```

<a id="sym-59839"></a>

## FOptimusEditor::CanConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 752 · function

```
bool FOptimusEditor::CanConvertToFunction() const
```

AST · строки 752–770

```
754 Если (IsGraphReadOnly())
756   Возвращает false
759 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
760 Объявляет — const UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
761 Перебор — for (UOptimusNode* ModelNode: ModelNodes)
763   Если (!ModelGraph->IsSubGraphReference(ModelNode))
765     Возвращает false
769 Возвращает !ModelNodes.IsEmpty()
```

<a id="sym-59840"></a>

## FOptimusEditor::ConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 772 · function

```
void FOptimusEditor::ConvertToSubGraph()
```

AST · строки 772–780

```
774 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Convert to SubGraphs"));
775 Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
776 Перебор — for (UOptimusNode* ModelNode: GetSelectedModelNodes())
778   Вызывает ModelGraph->ConvertToSubGraph(ModelNode)
```

<a id="sym-59841"></a>

## FOptimusEditor::CanConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 782 · function

```
bool FOptimusEditor::CanConvertToSubGraph() const
```

AST · строки 782–800

```
784 Если (IsGraphReadOnly())
786   Возвращает false
789 Объявляет — const TArray<UOptimusNode*> ModelNodes = GetSelectedModelNodes();
790 Объявляет — const UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
791 Перебор — for (UOptimusNode* ModelNode: ModelNodes)
793   Если (!ModelGraph->IsFunctionReference(ModelNode))
795     Возвращает false
799 Возвращает !ModelNodes.IsEmpty()
```

<a id="sym-59842"></a>

## FOptimusEditor::OnCreateComment

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 802 · function

```
void FOptimusEditor::OnCreateComment()
```

AST · строки 802–808

```
805 Объявляет — const FVector2f CurrentMouseGraphPosition = GraphEditorWidget->GetPasteLocation2f();
806 Объявляет — FOptimusGraphSchemaAction_NewCommentNode NewCommentNodeAction;
807 Вызывает NewCommentNodeAction.PerformAction(EditorGraph, nullptr, CurrentMouseGraphPosition, true)
```

<a id="sym-59843"></a>

## FOptimusEditor::OnFindInDeformer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 810 · function

```
void FOptimusEditor::OnFindInDeformer()
```

AST · строки 810–814

```
812 Вызывает TabManager->TryInvokeTab(FOptimusEditorFindTabSummoner::TabId)
813 Вызывает FindResults->FocusForUse()
```

<a id="sym-59844"></a>

## FOptimusEditor::SubscribeToGraphNotifies

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 816 · function

```
void FOptimusEditor::SubscribeToGraphNotifies(UOptimusNodeGraph * Graph,const FOnGraphNotified & OnGraphNotifiedDelegate)
```

AST · строки 816–827

```
818 Если (IsValid(Graph))
820   Объявляет — TSet<TWeakObjectPtr<UOptimusNodeGraph>>& Graphs = GraphSubscribers.FindOrAdd(OnGraphNotifiedDelegate.GetHandle());
821   Если (!Graphs.Contains(Graph))
823     Вызывает Graphs.Add(Graph)
824     Вызывает Graph->GetNotifyDelegate().Add(OnGraphNotifiedDelegate)
```

<a id="sym-59845"></a>

## FOptimusEditor::UnsubscribeToGraphNotifies

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 829 · function

```
void FOptimusEditor::UnsubscribeToGraphNotifies(FDelegateHandle DelegateHandle)
```

AST · строки 829–843

```
831 Если (TSet<TWeakObjectPtr<UOptimusNodeGraph>>* Graphs = GraphSubscribers.Find(DelegateHandle))
833   Перебор — for (TWeakObjectPtr<UOptimusNodeGraph> Graph : *Graphs)
835     Если (Graph.IsValid())
837       Вызывает Graph->GetNotifyDelegate().Remove(DelegateHandle)
841   Вызывает GraphSubscribers.Remove(DelegateHandle)
```

<a id="sym-59846"></a>

## FOptimusEditor::OnSelectedNodesChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 845 · function

```
void FOptimusEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 845–899

```
847 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
848 Объявляет — TSet<UEdGraphNode*> SelectedNodes;
850 Перебор — for (UObject* Object : NewSelection)
852   Объявляет — UObject* ObjectToShow;
853   Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object))
855     Записывает в ObjectToShow значение OptimusEditor::FindModelNodeFromGraphNode(GraphNode)
856     Вызывает SelectedNodes.Add(GraphNode)
858   Иначе
860     Записывает в ObjectToShow значение Object
863   Если (const IOptimusAlternativeSelectedObjectProvider* AlternativeObjectProvider = Cast<IOptimusAlternativeSelectedObjectProvider>(ObjectToShow))
865     Записывает в ObjectToShow значение AlternativeObjectProvider->GetObjectToShowWhenSelected()
868   Вызывает SelectedObjects.AddUnique(ObjectToShow)
872 Вызывает EditorGraph->SetSelectedNodes(SelectedNodes)
874 Если (SelectedObjects.IsEmpty())
877   Вызывает SelectedObjects.Add(DeformerObject)
880 Вызывает PropertyDetailsWidget->SetObjects(SelectedObjects, /*bForceRefresh=*/true)
883 Вызывает GetTabManager()->TryInvokeTab(FPersonaTabs::DetailsID)
885 Если (SelectedObjects.ContainsByPredicate( [](const TWeakObjectPtr<UObject>& InObject) { if (IOptimusShaderTextProvider* ShaderTextProvider = Cast<IOptimusShaderTextProvider>(InObject.Get())) { return true; } return false; }))
895   Вызывает GetTabManager()->TryInvokeTab(FOptimusEditorShaderTextEditorTabSummoner::TabId)
898 Вызывает SelectedNodesChangedEvent.Broadcast(SelectedObjects)
```

<a id="sym-59847"></a>

## FOptimusEditor::OnSelectedNodesChanged::__anonbb71e9b40602

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 887 · function

```
FOptimusEditor::OnSelectedNodesChanged::__anonbb71e9b40602(const TWeakObjectPtr<UObject>& InObject)
```

Лямбда AST · строки 887–893

```
886 Захват лямбды — []
888 Если (IOptimusShaderTextProvider* ShaderTextProvider = Cast<IOptimusShaderTextProvider>(InObject.Get()))
890   Возвращает true
892 Возвращает false
```

<a id="sym-59848"></a>

## FOptimusEditor::OnNodeDoubleClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 902 · function

```
void FOptimusEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

AST · строки 902–933

```
904 Объявляет — UOptimusNode* ModelNode = OptimusEditor::FindModelNodeFromGraphNode(Node);
905 Если (IOptimusNodeGraphProvider* GraphProvider = Cast<IOptimusNodeGraphProvider>(ModelNode))
907   Объявляет — UOptimusNodeGraph* GraphToShow = GraphProvider->GetNodeGraphToShow();
908   Объявляет — UOptimusNodeGraph* CurrentGraph = ModelNode->GetOwningGraph();
910   Если (GraphToShow)
912     Если (CurrentGraph->GetCollectionRoot() == GraphToShow->GetCollectionRoot())
914       Вызывает SetEditGraph(GraphToShow)
916     Иначе
916       Если (UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(GraphToShow->GetCollectionRoot()))
918         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Deformer)
920         Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(Deformer);
922         Если (FoundAssetEditor.IsValid())
924           Вызывает FoundAssetEditor->BringToolkitToFront()
926           Объявляет — TSharedPtr<FOptimusEditor> OptimusEditorForExternalGraph = StaticCastSharedPtr<FOptimusEditor>(FoundAssetEditor);
928           Вызывает OptimusEditorForExternalGraph->SetEditGraph(GraphToShow)
```

<a id="sym-59849"></a>

## FOptimusEditor::OnNodeTitleCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 936 · function

```
void FOptimusEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 936–947

```
938 Если (UOptimusNode_Comment* CommentNode = Cast<UOptimusNode_Comment>(OptimusEditor::FindModelNodeFromGraphNode(NodeBeingChanged)))
940   Объявляет — FString NewComment = NewText.ToString();
941   Если (CommentNode->GetComment() != NewComment)
943     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("OptimusEditorChangeCommentNodeComment_Transaction", "Change Comment Text"));
944     Вызывает CommentNode->SetComment(NewText.ToString())
```

<a id="sym-59850"></a>

## FOptimusEditor::OnVerifyNodeTextCommit

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 950 · function

```
bool FOptimusEditor::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 950–957

```
952 Если (UOptimusEditorGraphNode_Comment* CommentGraphNode = Cast<UOptimusEditorGraphNode_Comment>(NodeBeingChanged))
954   Возвращает true
956 Возвращает false
```

<a id="sym-59851"></a>

## FOptimusEditor::OnSpawnGraphNodeByShortcut

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 960 · function

```
FReply FOptimusEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–963

```
962 Возвращает FReply::Handled()
```

<a id="sym-59852"></a>

## FOptimusEditor::RegisterToolbar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 966 · function

```
void FOptimusEditor::RegisterToolbar()
```

AST · строки 966–992

```
968 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
969 Объявляет — UToolMenu* ToolBar;
970 Объявляет — FName ParentName;
971 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
972 Если (ToolMenus->IsMenuRegistered(MenuName))
974   Записывает в ToolBar значение ToolMenus->ExtendMenu(MenuName)
976 Иначе
978   Записывает в ToolBar значение UToolMenus::Get()->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar)
981 Объявляет — const FOptimusEditorCommands& Commands = FOptimusEditorCommands::Get();
982 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
984 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Compile", TAttribute<FText>(), InsertAfterAssetSection);
985 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, TAttribute<FText>(), TAttribute<FText>(this, &FOptimusEditor::GetCompileStatusTooltip), TAttribute<FSlateIcon>(this, &FOptimusEditor::GetCompileStatusIcon)))
```

<a id="sym-59853"></a>

## FOptimusEditor::BindCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 995 · function

```
void FOptimusEditor::BindCommands()
```

AST · строки 995–1007

```
997 Объявляет — const FOptimusEditorCommands& Commands = FOptimusEditorCommands::Get();
999 Вызывает ToolkitCommands->MapAction( Commands.Compile, FExecuteAction::CreateSP(this, &FOptimusEditor::Compile), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanCompile))
1004 Вызывает ToolkitCommands->MapAction( Commands.ZoomToFitGraph, FExecuteAction::CreateSP(this, &FOptimusEditor::ZoomToFitGraph))
```

<a id="sym-59854"></a>

## FOptimusEditor::HandlePreviewSceneCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1009 · function

```
void FOptimusEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 1009–1031

```
1012 Объявляет — AAnimationEditorPreviewActor* Actor = InPreviewScene->GetWorld()->SpawnActor<AAnimationEditorPreviewActor>(AAnimationEditorPreviewActor::StaticClass(), FTransform::Identity);
1013 Вызывает Actor->SetFlags(RF_Transient)
1014 Вызывает InPreviewScene->SetActor(Actor)
1016 Записывает в SkeletalMeshComponent значение NewObject<UDebugSkelMeshComponent>(Actor)
1017 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
1019   Вызывает SkeletalMeshComponent->SetMobility(EComponentMobility::Static)
1021 Записывает в SkeletalMeshComponent->bSelectable значение false
1022 Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
1024 Вызывает SkeletalMeshComponent->SetMeshDeformer(DeformerObject)
1026 Вызывает InPreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity)
1027 Вызывает InPreviewScene->SetPreviewMeshComponent(SkeletalMeshComponent)
1029 Вызывает InPreviewScene->SetAllowMeshHitProxies(false)
1030 Вызывает InPreviewScene->SetAdditionalMeshesSelectable(false)
```

<a id="sym-59855"></a>

## FOptimusEditor::HandlePreviewMeshChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1034 · function

```
void FOptimusEditor::HandlePreviewMeshChanged(USkeletalMesh * InOldPreviewMesh,USkeletalMesh * InNewPreviewMesh)
```

AST · строки 1034–1060

```
1039 Вызывает InstallDataProviders()
1041 Объявляет — USkeleton* Skeleton = InNewPreviewMesh ? InNewPreviewMesh->GetSkeleton() : nullptr;
1043 Если (Skeleton)
1045   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
1046   Записывает в EditableSkeleton значение SkeletonEditorModule.CreateEditableSkeleton(Skeleton)
1048 Иначе
1050   Вызывает EditableSkeleton.Reset()
1052 Вызывает GetPersonaToolkit()->GetPreviewScene()->SetEditableSkeleton(EditableSkeleton)
1056 Если (InOldPreviewMesh != InNewPreviewMesh || InNewPreviewMesh == nullptr)
1058   Вызывает GetPersonaToolkit()->GetPreviewScene()->DeselectAll()
```

<a id="sym-59856"></a>

## FOptimusEditor::CreateMessageLog

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1063 · function

```
void FOptimusEditor::CreateMessageLog()
```

AST · строки 1063–1079

```
1065 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1066 Объявляет — const FName LogName("LogOptimusCompiler");
1067 Если (MessageLogModule.IsRegisteredLogListing(LogName))
1069   Записывает в CompilerResultsListing значение MessageLogModule.GetLogListing(LogName)
1071 Иначе
1073   Объявляет — FMessageLogInitializationOptions LogInitOptions;
1074   Записывает в LogInitOptions.bShowInLogWindow значение false
1075   Записывает в CompilerResultsListing значение MessageLogModule.CreateLogListing(LogName, LogInitOptions)
1078 Вызывает CompilerResultsListing->OnMessageTokenClicked().AddSP(this, &FOptimusEditor::HandleMessageTokenClicked)
```

<a id="sym-59857"></a>

## FOptimusEditor::HandleMessageTokenClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1082 · function

```
void FOptimusEditor::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 1082–1104

```
1084 Если (InMessageToken->GetType() == EMessageToken::Object)
1086   Объявляет — const TSharedRef<FUObjectToken> ObjectToken = StaticCastSharedRef<FUObjectToken>(InMessageToken);
1088   Объявляет — UOptimusNode *Node = Cast<UOptimusNode>(ObjectToken->GetObject().Get());
1089   Если (Node)
1092     Если (Node->GetOwningGraph() != EditorGraph->NodeGraph)
1094       Вызывает SetEditGraph(Node->GetOwningGraph())
1098     Объявляет — UEdGraphNode* GraphNode = EditorGraph->FindGraphNodeFromModelNode(Node);
1099     Вызывает EditorGraph->SetSelectedNodes({GraphNode})
1101     Вызывает InspectObject(Node)
```

<a id="sym-59858"></a>

## FOptimusEditor::HandleDetailsCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1107 · function

```
void FOptimusEditor::HandleDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

AST · строки 1107–1113

```
1111 Записывает в PropertyDetailsWidget значение InDetailsView
1112 Вызывает PropertyDetailsWidget->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &FOptimusEditor::IsPropertyReadOnly))
```

<a id="sym-59859"></a>

## FOptimusEditor::HandleViewportCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1116 · function

```
void FOptimusEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

AST · строки 1116–1122

```
1120 Записывает в ViewportWidget значение InPersonaViewport
1121 Записывает в ViewportWidget->GetViewportClient().EngineShowFlags.ShaderPrint значение 1
```

<a id="sym-59860"></a>

## FOptimusEditor::CreateWidgets

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1126 · function

```
void FOptimusEditor::CreateWidgets()
```

AST · строки 1126–1134

```
1129 Записывает в GraphEditorWidget значение CreateGraphEditorWidget()
1130 Вызывает GraphEditorWidget->SetViewLocation(FVector2f::ZeroVector, 1)
1132 Записывает в FindResults значение SNew(SFindInDeformer, SharedThis(this))
```

<a id="sym-59861"></a>

## FOptimusEditor::CreateGraphEditorWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1137 · function

```
TSharedRef<SGraphEditor> FOptimusEditor::CreateGraphEditorWidget()
```

AST · строки 1137–1282

```
1139 Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
1142 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &FOptimusEditor::SelectAllNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanSelectAllNodes) )
1147 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FOptimusEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanDeleteSelectedNodes) )
1152 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FOptimusEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanCopyNodes) )
1157 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FOptimusEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanCutNodes) )
1162 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FOptimusEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanPasteNodes) )
1167 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FOptimusEditor::DuplicateNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanDuplicateNodes) )
1171 Ветка препроцессора — #if 0
1173   Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().ConvertToKernelFunction, FExecuteAction::CreateSP(this, &FOptimusEditor::PackageNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanPackageNodes) )
1178   Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().ConvertFromKernelFunction, FExecuteAction::CreateSP(this, &FOptimusEditor::UnpackageNodes), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanUnpackageNodes) )
1183   Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().CollapseNodesToFunction, FExecuteAction::CreateSP(this, &FOptimusEditor::CollapseNodesToFunction), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanCollapseNodes) )
1189 Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().CollapseNodesToSubGraph, FExecuteAction::CreateSP(this, &FOptimusEditor::CollapseNodesToSubGraph), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanCollapseNodes) )
1194 Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().ExpandCollapsedNode, FExecuteAction::CreateSP(this, &FOptimusEditor::ExpandCollapsedNode), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanExpandCollapsedNode) )
1199 Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().ConvertToFunction, FExecuteAction::CreateSP(this, &FOptimusEditor::ConvertToFunction), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanConvertToFunction) )
1204 Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().ConvertToSubGraph, FExecuteAction::CreateSP(this, &FOptimusEditor::ConvertToSubGraph), FCanExecuteAction::CreateSP(this, &FOptimusEditor::CanConvertToSubGraph) )
1210 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &FOptimusEditor::OnCreateComment) )
1214 Вызывает GraphEditorCommands->MapAction(FOptimusEditorGraphCommands::Get().FindInDeformer, FExecuteAction::CreateSP(this, &FOptimusEditor::OnFindInDeformer))
1216 Ветка препроцессора — #if 0
1219   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignTop) )
1223   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignMiddle) )
1227   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignBottom) )
1231   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignLeft) )
1235   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignCenter) )
1239   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignRight) )
1243   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &FMaterialEditor::OnStraightenConnections) )
1248   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &FMaterialEditor::OnDistributeNodesH) )
1252   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &FMaterialEditor::OnDistributeNodesV) )
1258 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
1259 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FOptimusEditor::OnSelectedNodesChanged)
1260 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FOptimusEditor::OnNodeDoubleClicked)
1261 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FOptimusEditor::OnNodeTitleCommitted)
1262 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FOptimusEditor::OnVerifyNodeTextCommit)
1263 Записывает в InEvents.OnSpawnNodeByShortcutAtLocation значение SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateSP( this, &FOptimusEditor::OnSpawnGraphNodeByShortcut, static_cast<UEdGraph*>(EditorGraph))
1269 Объявляет — TSharedPtr<SWidget> TitleBarWidget = SNew(SOptimusGraphTitleBar) .OptimusEditor(SharedThis(this)) .OnGraphCrumbClickedEvent_Lambda([this](UOptimusNodeGraph* InNodeGraph) { SetEditGraph(InNodeGraph);});
1273 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(this, &FOptimusEditor::IsGraphEditable) .DisplayAsReadOnly(this, &FOptimusEditor::IsGraphReadOnly) .TitleBar(TitleBarWidget) .Appearance(this, &FOptimusEditor::GetGraphAppearance) .GraphToEdit(EditorGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false)
```

<a id="sym-59862"></a>

## FOptimusEditor::CreateGraphEditorWidget::__anonbb71e9b40702

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1271 · function

```
FOptimusEditor::CreateGraphEditorWidget::__anonbb71e9b40702(UOptimusNodeGraph* InNodeGraph)
```

Лямбда AST · строки 1271–1271

```
1271 Захват лямбды — [this]
1271 Вызывает SetEditGraph(InNodeGraph)
```

<a id="sym-59863"></a>

## FOptimusEditor::GetGraphAppearance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1285 · function

```
FGraphAppearanceInfo FOptimusEditor::GetGraphAppearance() const
```

AST · строки 1285–1290

```
1287 Объявляет — FGraphAppearanceInfo Appearance;
1288 Записывает в Appearance.CornerText значение LOCTEXT("AppearanceCornerText_DeformerGraph", "DEFORMER GRAPH")
1289 Возвращает Appearance
```

<a id="sym-59864"></a>

## FOptimusEditor::IsGraphReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1292 · function

```
bool FOptimusEditor::IsGraphReadOnly() const
```

AST · строки 1292–1295

```
1294 Возвращает EditorGraph->GetModelGraph()->IsReadOnly()
```

<a id="sym-59865"></a>

## FOptimusEditor::IsGraphEditable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1297 · function

```
bool FOptimusEditor::IsGraphEditable() const
```

AST · строки 1297–1300

```
1299 Возвращает !IsGraphReadOnly()
```

<a id="sym-59866"></a>

## FOptimusEditor::IsPropertyReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1302 · function

```
bool FOptimusEditor::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 1302–1321

```
1304 Объявляет — const TArray<TWeakObjectPtr<UObject>>& DetailsSelectedObjects = PropertyDetailsWidget->GetSelectedObjects();
1305 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : DetailsSelectedObjects)
1307   Если (!SelectedObject.IsValid())
1309     Переходит к следующей итерации — continue;
1313   Если (UOptimusNodeGraph* OwnerGraph = SelectedObject->GetTypedOuter<UOptimusNodeGraph>())
1315     Возвращает OwnerGraph->IsReadOnly()
1320 Возвращает false
```

<a id="sym-59867"></a>

## FOptimusEditor::GetSelectedModelNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1324 · function

```
TArray<UOptimusNode * > FOptimusEditor::GetSelectedModelNodes() const
```

AST · строки 1324–1329

```
1326 Объявляет — TArray<UOptimusNode*> Nodes = EditorGraph->GetSelectedModelNodes();
1328 Возвращает Nodes
```

<a id="sym-59868"></a>

## FOptimusEditor::GetBoundsForSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1331 · function

```
bool FOptimusEditor::GetBoundsForSelectedNodes(FSlateRect & Rect)
```

AST · строки 1331–1335

```
1333 Объявляет — constexpr float BoundPadding = 50.0f;
1334 Возвращает GraphEditorWidget->GetBoundsForSelectedNodes(Rect, BoundPadding)
```

<a id="sym-59869"></a>

## FOptimusEditor::StoreCurrentViewLocation

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1338 · function

```
void FOptimusEditor::StoreCurrentViewLocation()
```

AST · строки 1338–1348

```
1340 Если (EditorGraph->NodeGraph)
1342   Объявляет — FVector2f Location;
1343   Объявляет — float Zoom;
1345   Вызывает GraphEditorWidget->GetViewLocation(Location, Zoom)
1346   Вызывает EditorGraph->NodeGraph->SetViewLocationAndZoom(FDeprecateSlateVector2D(Location), Zoom)
```

<a id="sym-59870"></a>

## FOptimusEditor::OnDeformerModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1351 · function

```
void FOptimusEditor::OnDeformerModified(EOptimusGlobalNotifyType InNotifyType,UObject * InModifiedObject)
```

AST · строки 1351–1428

```
1356 Выбор ветви — switch (InNotifyType)
1358   Ветка EOptimusGlobalNotifyType::GraphAdded
1359     Если (UOptimusNodeGraph* Graph = Cast<UOptimusNodeGraph>(InModifiedObject))
1361       Если (Optimus::IsExecutionGraphType(Graph->GetGraphType()))
1363         Вызывает SetEditGraph(Graph)
1366     Вызывает RefreshEvent.Broadcast()
1367     Выходит из ближайшего цикла или switch — break;
1369   Ветка EOptimusGlobalNotifyType::GraphIndexChanged
1370   Ветка EOptimusGlobalNotifyType::GraphRenamed
1371     Вызывает RefreshEvent.Broadcast()
1372     Выходит из ближайшего цикла или switch — break;
1374   Ветка EOptimusGlobalNotifyType::ComponentBindingAdded
1375   Ветка EOptimusGlobalNotifyType::ResourceAdded
1376   Ветка EOptimusGlobalNotifyType::VariableAdded
1377     Вызывает InspectObject(InModifiedObject)
1378     Вызывает RefreshEvent.Broadcast()
1379     Выходит из ближайшего цикла или switch — break;
1381   Ветка EOptimusGlobalNotifyType::ComponentBindingRemoved
1382   Ветка EOptimusGlobalNotifyType::ResourceRemoved
1383   Ветка EOptimusGlobalNotifyType::VariableRemoved
1384     Вызывает InspectObject(UpdateGraph)
1385     Вызывает RefreshEvent.Broadcast()
1386     Выходит из ближайшего цикла или switch — break;
1388   Ветка EOptimusGlobalNotifyType::ComponentBindingRenamed
1389   Ветка EOptimusGlobalNotifyType::ComponentBindingIndexChanged
1390   Ветка EOptimusGlobalNotifyType::ComponentBindingSourceChanged
1391   Ветка EOptimusGlobalNotifyType::ResourceRenamed
1392   Ветка EOptimusGlobalNotifyType::ResourceIndexChanged
1393   Ветка EOptimusGlobalNotifyType::VariableRenamed
1394   Ветка EOptimusGlobalNotifyType::VariableIndexChanged
1395   Ветка EOptimusGlobalNotifyType::NodeTypeAdded
1396   Ветка EOptimusGlobalNotifyType::NodeTypeRemoved
1397     Вызывает RefreshEvent.Broadcast()
1398     Выходит из ближайшего цикла или switch — break;
1400   Ветка EOptimusGlobalNotifyType::ConstantValueChanged
1401     Выходит из ближайшего цикла или switch — break;
1403   Ветка EOptimusGlobalNotifyType::DataTypeChanged
1404     Вызывает OnDataTypeChanged()
1405     Выходит из ближайшего цикла или switch — break;
1407   Ветка EOptimusGlobalNotifyType::GraphRemoved
1411     Объявляет — UOptimusNodeGraph* RemovedGraph = Cast<UOptimusNodeGraph>(InModifiedObject);
1412     Если (EditorGraph->NodeGraph == RemovedGraph)
1414       Если (ensure(PreviousEditedNodeGraph))
1416         Вызывает SetEditGraph(PreviousEditedNodeGraph)
1418       Записывает в PreviousEditedNodeGraph значение UpdateGraph
1420     Иначе
1420       Если (PreviousEditedNodeGraph == RemovedGraph)
1422         Записывает в PreviousEditedNodeGraph значение UpdateGraph
1424     Вызывает RefreshEvent.Broadcast()
1425     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-59871"></a>

## FOptimusEditor::OnFinishedChangingProperties

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1431 · function

```
void FOptimusEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1431–1459

```
1433 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
1435   Объявляет — FProperty* Property = PropertyChangedEvent.Property;
1437   Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); Index++ )
1439     Если (const UOptimusNode* ModelNode = Cast<const UOptimusNode>(PropertyChangedEvent.GetObjectBeingEdited(Index)))
1441       Объявляет — UOptimusNodeGraph* ModelGraph = ModelNode->GetOwningGraph();
1442       Если (UpdateGraph && UpdateGraph == ModelGraph)
1444         Объявляет — const UOptimusNodePin* ModelPin = ModelNode->FindPinFromProperty( PropertyChangedEvent.MemberProperty, PropertyChangedEvent.Property);
1448         Если (ModelPin)
1450           Если (UOptimusEditorGraphNode* GraphNode = EditorGraph->FindOptimusGraphNodeFromModelNode(ModelNode))
1452             Вызывает GraphNode->SynchronizeGraphPinValueWithModelPin(ModelPin)
```

<a id="sym-59872"></a>

## FOptimusEditor::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1461 · function

```
void FOptimusEditor::OnDataTypeChanged()
```

AST · строки 1461–1467

```
1463 Если (PropertyDetailsWidget)
1465   Вызывает PropertyDetailsWidget->ForceRefresh()
```

<a id="sym-59873"></a>

## FOptimusEditor::GetCompileStatusIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1469 · function

```
FSlateIcon FOptimusEditor::GetCompileStatusIcon() const
```

AST · строки 1469–1491

```
1471 Объявляет — static const FName CompileStatusBackground("Toolbar.CompileStatus.Background");
1472 Объявляет — static const FName CompileStatusModified("Toolbar.CompileStatus.Overlay.Modified");
1473 Объявляет — static const FName CompileStatusHasError("Toolbar.CompileStatus.Overlay.Error");
1474 Объявляет — static const FName CompileStatusCompiled("Toolbar.CompileStatus.Overlay.Good");
1475 Объявляет — static const FName CompileStatusCompiledWithWarnings("Toolbar.CompileStatus.Overlay.Warning");
1477 Объявляет — const FName StyleSetName = FOptimusEditorStyle::Get().GetStyleSetName();
1479 Выбор ветви — switch (DeformerObject->GetStatus())
1481   Ветка default
1482   Ветка EOptimusDeformerStatus::Modified
1483     Возвращает FSlateIcon(StyleSetName, CompileStatusBackground, NAME_None, CompileStatusModified)
1484   Ветка EOptimusDeformerStatus::HasErrors
1485     Возвращает FSlateIcon(StyleSetName, CompileStatusBackground, NAME_None, CompileStatusHasError)
1486   Ветка EOptimusDeformerStatus::Compiled
1487     Возвращает FSlateIcon(StyleSetName, CompileStatusBackground, NAME_None, CompileStatusCompiled)
1488   Ветка EOptimusDeformerStatus::CompiledWithWarnings
1489     Возвращает FSlateIcon(StyleSetName, CompileStatusBackground, NAME_None, CompileStatusCompiledWithWarnings)
```

<a id="sym-59874"></a>

## FOptimusEditor::GetCompileStatusTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.cpp, строка 1493 · function

```
FText FOptimusEditor::GetCompileStatusTooltip() const
```

AST · строки 1493–1507

```
1495 Выбор ветви — switch (DeformerObject->GetStatus())
1497   Ветка default
1498   Ветка EOptimusDeformerStatus::Modified
1499     Возвращает LOCTEXT("GraphStatusTooltip_Modified", "Deformer graph has been modified and needs to be recompiled in order to update the deformation result.")
1500   Ветка EOptimusDeformerStatus::HasErrors
1501     Возвращает LOCTEXT("GraphStatusTooltip_HasErrors", "Deformer graph has errors which need to be fixed.")
1502   Ветка EOptimusDeformerStatus::Compiled
1503     Возвращает LOCTEXT("GraphStatusTooltip_Compiled", "Deformer graph is compiled and corresponds to the deformation result.")
1504   Ветка EOptimusDeformerStatus::CompiledWithWarnings
1505     Возвращает LOCTEXT("GraphStatusTooltip_CompiledWithWarnings", "Deformer graph is compiled with warnings, these warnings will likely not affect the deformation result but should be fixed regardless.")
```

<a id="sym-59875"></a>

## FOptimusEditor::FOptimusEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 46 · prototype

```
FOptimusEditor::FOptimusEditor()
```

[Разбор связанной реализации](symbols-0060.md#sym-59788)

<a id="sym-59876"></a>

## FOptimusEditor::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 49 · prototype

```
void FOptimusEditor::Construct(const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost,UOptimusDeformer * InDeformerObject)
```

[Разбор связанной реализации](symbols-0060.md#sym-59790)

<a id="sym-59877"></a>

## FOptimusEditor::GetGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 57 · function

```
UOptimusEditorGraph * FOptimusEditor::GetGraph() const
```

AST · строки 57–60

```
59 Возвращает EditorGraph
```

<a id="sym-59878"></a>

## FOptimusEditor::GetDeformerInterface

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 63 · function

```
Interface * FOptimusEditor::GetDeformerInterface()
```

AST · строки 63–66

```
65 Возвращает Cast<Interface>(DeformerObject)
```

<a id="sym-59879"></a>

## FOptimusEditor::GetDeformer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 67 · prototype

```
UOptimusDeformer * FOptimusEditor::GetDeformer() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59793)

<a id="sym-59880"></a>

## FOptimusEditor::GetPersonaToolkit

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 69 · function

```
TSharedRef<IPersonaToolkit> FOptimusEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-59881"></a>

## FOptimusEditor::GetMessageLog

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 74 · prototype

```
TSharedRef<IMessageLogListing> FOptimusEditor::GetMessageLog() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59794)

<a id="sym-59882"></a>

## FOptimusEditor::GetGraphCollectionRootName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 76 · prototype

```
FText FOptimusEditor::GetGraphCollectionRootName() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59795)

<a id="sym-59883"></a>

## FOptimusEditor::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 78 · prototype

```
UOptimusActionStack * FOptimusEditor::GetActionStack() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59796)

<a id="sym-59884"></a>

## FOptimusEditor::InspectObject

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 82 · prototype

```
void FOptimusEditor::InspectObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0060.md#sym-59797)

Комментарий исходника

```
@brief Set object to view in the details panel.
@param InObject  The object to view and edit in the details panel.
```

<a id="sym-59885"></a>

## FOptimusEditor::InspectObjects

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 86 · prototype

```
void FOptimusEditor::InspectObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0060.md#sym-59798)

Комментарий исходника

```
@brief Set a group of object to view in the details panel.
@param InObject  The objects to view and edit in the details panel.
```

<a id="sym-59886"></a>

## FOptimusEditor::GetToolkitFName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 89 · prototype

```
FName FOptimusEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59799)

Комментарий исходника

```
IToolkit overrides
```

<a id="sym-59887"></a>

## FOptimusEditor::GetBaseToolkitName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 90 · prototype

```
FText FOptimusEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59800)

<a id="sym-59888"></a>

## FOptimusEditor::GetWorldCentricTabPrefix

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 91 · prototype

```
FString FOptimusEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59801)

<a id="sym-59889"></a>

## FOptimusEditor::GetWorldCentricTabColorScale

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 92 · prototype

```
FLinearColor FOptimusEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59802)

<a id="sym-59890"></a>

## FOptimusEditor::OnClose

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 95 · prototype

```
void FOptimusEditor::OnClose()
```

[Разбор связанной реализации](symbols-0060.md#sym-59803)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface.
```

<a id="sym-59891"></a>

## FOptimusEditor::SetEditGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 99 · prototype

```
bool FOptimusEditor::SetEditGraph(UOptimusNodeGraph * InNodeGraph)
```

[Разбор связанной реализации](symbols-0060.md#sym-59804)

Комментарий исходника

```
--
```

<a id="sym-59892"></a>

## FOptimusEditor::DECLARE_EVENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 101 · prototype

```
FOptimusEditor::DECLARE_EVENT(FOptimusEditor,FOnRefreshEvent)
```

Явное объявление · строки 101–101

```
Объявляет событие. Аргументы объявления — (FOptimusEditor,FOnRefreshEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-59893"></a>

## FOptimusEditor::OnRefresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 102 · function

```
FOnRefreshEvent & FOptimusEditor::OnRefresh()
```

Границы Ctags · строки 102–102

```
102 Возвращает RefreshEvent
```

<a id="sym-59894"></a>

## FOptimusEditor::AddReferencedObjects

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 105 · prototype

```
void FOptimusEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0060.md#sym-59805)

Комментарий исходника

```
FGCObject overrides
```

<a id="sym-59895"></a>

## FOptimusEditor::GetReferencerName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 106 · function

```
FString FOptimusEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FOptimusEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TEXT("FOptimusEditor")
```

<a id="sym-59896"></a>

## FOptimusEditor::Compile

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 114 · prototype

```
void FOptimusEditor::Compile()
```

[Разбор связанной реализации](symbols-0060.md#sym-59806)

Комментарий исходника

```
----------------------------------------------------------------------------------------
Editor commands
```

<a id="sym-59897"></a>

## FOptimusEditor::ZoomToFitGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 115 · prototype

```
void FOptimusEditor::ZoomToFitGraph()
```

[Разбор связанной реализации](symbols-0060.md#sym-59807)

<a id="sym-59898"></a>

## FOptimusEditor::CanCompile

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 117 · prototype

```
bool FOptimusEditor::CanCompile() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59808)

<a id="sym-59899"></a>

## FOptimusEditor::CompileBegin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 119 · prototype

```
void FOptimusEditor::CompileBegin(UOptimusDeformer * InDeformer)
```

[Разбор связанной реализации](symbols-0060.md#sym-59809)

<a id="sym-59900"></a>

## FOptimusEditor::CompileEnd

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 120 · prototype

```
void FOptimusEditor::CompileEnd(UOptimusDeformer * InDeformer)
```

[Разбор связанной реализации](symbols-0060.md#sym-59810)

<a id="sym-59901"></a>

## FOptimusEditor::OnCompileMessage

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 123 · prototype

```
void FOptimusEditor::OnCompileMessage(FOptimusCompilerDiagnostic const & Diagnostic)
```

[Разбор связанной реализации](symbols-0060.md#sym-59811)

Комментарий исходника

```
Called for every compilation result. There may be multiple calls for each Compile.
```

<a id="sym-59902"></a>

## FOptimusEditor::InstallDataProviders

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 125 · prototype

```
void FOptimusEditor::InstallDataProviders()
```

[Разбор связанной реализации](symbols-0060.md#sym-59815)

<a id="sym-59903"></a>

## FOptimusEditor::RemoveDataProviders

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 126 · prototype

```
void FOptimusEditor::RemoveDataProviders()
```

[Разбор связанной реализации](symbols-0060.md#sym-59816)

<a id="sym-59904"></a>

## FOptimusEditor::SelectAllNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 132 · prototype

```
void FOptimusEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0060.md#sym-59817)

Комментарий исходника

```
Select all nodes in the visible graph
```

<a id="sym-59905"></a>

## FOptimusEditor::CanSelectAllNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 135 · prototype

```
bool FOptimusEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59818)

Комментарий исходника

```
Returns \c true if all the nodes can be selected.
```

<a id="sym-59906"></a>

## FOptimusEditor::DeleteSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 138 · prototype

```
void FOptimusEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0060.md#sym-59819)

Комментарий исходника

```
Delete all selected nodes in the graph
```

<a id="sym-59907"></a>

## FOptimusEditor::CanDeleteSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 141 · prototype

```
bool FOptimusEditor::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59820)

Комментарий исходника

```
Returns \c true if all the nodes can be selected.
```

<a id="sym-59908"></a>

## FOptimusEditor::CopySelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 143 · prototype

```
void FOptimusEditor::CopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59821)

<a id="sym-59909"></a>

## FOptimusEditor::CanCopyNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 144 · prototype

```
bool FOptimusEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59822)

<a id="sym-59910"></a>

## FOptimusEditor::CutSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 146 · prototype

```
void FOptimusEditor::CutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59823)

<a id="sym-59911"></a>

## FOptimusEditor::CanCutNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 147 · prototype

```
bool FOptimusEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59824)

<a id="sym-59912"></a>

## FOptimusEditor::PasteNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 149 · prototype

```
void FOptimusEditor::PasteNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59825)

<a id="sym-59913"></a>

## FOptimusEditor::CanPasteNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 150 · prototype

```
bool FOptimusEditor::CanPasteNodes()
```

[Разбор связанной реализации](symbols-0060.md#sym-59826)

<a id="sym-59914"></a>

## FOptimusEditor::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 152 · prototype

```
void FOptimusEditor::DuplicateNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59827)

<a id="sym-59915"></a>

## FOptimusEditor::CanDuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 153 · prototype

```
bool FOptimusEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59828)

<a id="sym-59916"></a>

## FOptimusEditor::PackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 155 · prototype

```
void FOptimusEditor::PackageNodes()
```

[Разбор связанной реализации](symbols-0060.md#sym-59829)

<a id="sym-59917"></a>

## FOptimusEditor::CanPackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 156 · prototype

```
bool FOptimusEditor::CanPackageNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59830)

<a id="sym-59918"></a>

## FOptimusEditor::UnpackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 158 · prototype

```
void FOptimusEditor::UnpackageNodes()
```

[Разбор связанной реализации](symbols-0060.md#sym-59831)

<a id="sym-59919"></a>

## FOptimusEditor::CanUnpackageNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 159 · prototype

```
bool FOptimusEditor::CanUnpackageNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59832)

<a id="sym-59920"></a>

## FOptimusEditor::CollapseNodesToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 161 · prototype

```
void FOptimusEditor::CollapseNodesToFunction()
```

[Разбор связанной реализации](symbols-0060.md#sym-59833)

<a id="sym-59921"></a>

## FOptimusEditor::CollapseNodesToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 162 · prototype

```
void FOptimusEditor::CollapseNodesToSubGraph()
```

[Разбор связанной реализации](symbols-0060.md#sym-59834)

<a id="sym-59922"></a>

## FOptimusEditor::CanCollapseNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 163 · prototype

```
bool FOptimusEditor::CanCollapseNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59835)

<a id="sym-59923"></a>

## FOptimusEditor::ExpandCollapsedNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 165 · prototype

```
void FOptimusEditor::ExpandCollapsedNode()
```

[Разбор связанной реализации](symbols-0060.md#sym-59836)

<a id="sym-59924"></a>

## FOptimusEditor::CanExpandCollapsedNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 166 · prototype

```
bool FOptimusEditor::CanExpandCollapsedNode() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59837)

<a id="sym-59925"></a>

## FOptimusEditor::ConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 168 · prototype

```
void FOptimusEditor::ConvertToFunction()
```

[Разбор связанной реализации](symbols-0060.md#sym-59838)

<a id="sym-59926"></a>

## FOptimusEditor::CanConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 169 · prototype

```
bool FOptimusEditor::CanConvertToFunction() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59839)

<a id="sym-59927"></a>

## FOptimusEditor::ConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 171 · prototype

```
void FOptimusEditor::ConvertToSubGraph()
```

[Разбор связанной реализации](symbols-0060.md#sym-59840)

<a id="sym-59928"></a>

## FOptimusEditor::CanConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 172 · prototype

```
bool FOptimusEditor::CanConvertToSubGraph() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59841)

<a id="sym-59929"></a>

## FOptimusEditor::OnCreateComment

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 174 · prototype

```
void FOptimusEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0060.md#sym-59842)

<a id="sym-59930"></a>

## FOptimusEditor::OnFindInDeformer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 176 · prototype

```
void FOptimusEditor::OnFindInDeformer()
```

[Разбор связанной реализации](symbols-0060.md#sym-59843)

<a id="sym-59931"></a>

## FOptimusEditor::OnSelectedNodesChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 180 · prototype

```
void FOptimusEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0060.md#sym-59846)

Комментарий исходника

```
----------------------------------------------------------------------------------------
Graph event listeners
```

<a id="sym-59932"></a>

## FOptimusEditor::OnNodeDoubleClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 181 · prototype

```
void FOptimusEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0060.md#sym-59848)

<a id="sym-59933"></a>

## FOptimusEditor::OnNodeTitleCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 182 · prototype

```
void FOptimusEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0060.md#sym-59849)

<a id="sym-59934"></a>

## FOptimusEditor::OnVerifyNodeTextCommit

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 183 · prototype

```
bool FOptimusEditor::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0060.md#sym-59850)

<a id="sym-59935"></a>

## FOptimusEditor::OnSpawnGraphNodeByShortcut

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 184 · prototype

```
FReply FOptimusEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0060.md#sym-59851)

<a id="sym-59936"></a>

## FOptimusEditor::DECLARE_DELEGATE_ThreeParams

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 189 · prototype

```
FOptimusEditor::DECLARE_DELEGATE_ThreeParams(FOnGraphNotified,EOptimusGraphNotifyType,UOptimusNodeGraph *,UObject *)
```

Явное объявление · строки 189–189

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphNotified,EOptimusGraphNotifyType,UOptimusNodeGraph *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-59937"></a>

## FOptimusEditor::SubscribeToGraphNotifies

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 190 · prototype

```
void FOptimusEditor::SubscribeToGraphNotifies(UOptimusNodeGraph * Graph,const FOnGraphNotified & OnGraphNotifiedDelegate)
```

[Разбор связанной реализации](symbols-0060.md#sym-59844)

<a id="sym-59938"></a>

## FOptimusEditor::UnsubscribeToGraphNotifies

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 191 · prototype

```
void FOptimusEditor::UnsubscribeToGraphNotifies(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0060.md#sym-59845)

<a id="sym-59939"></a>

## FOptimusEditor::DECLARE_EVENT_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 195 · prototype

```
FOptimusEditor::DECLARE_EVENT_OneParam(FOptimusEditor,FOnSelectedNodesChanged,const TArray<TWeakObjectPtr<UObject>> &)
```

Явное объявление · строки 195–195

```
Объявляет событие. Аргументы объявления — (FOptimusEditor,FOnSelectedNodesChanged,const TArray<TWeakObjectPtr<UObject>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-59940"></a>

## FOptimusEditor::OnSelectedNodesChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 196 · function

```
FOnSelectedNodesChanged & FOptimusEditor::OnSelectedNodesChanged()
```

Границы Ctags · строки 196–196

```
196 Возвращает SelectedNodesChangedEvent
```

<a id="sym-59941"></a>

## FOptimusEditor::DECLARE_EVENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 199 · prototype

```
FOptimusEditor::DECLARE_EVENT(FOptimusEditor,FOnDiagnosticsUpdated)
```

Явное объявление · строки 199–199

```
Объявляет событие. Аргументы объявления — (FOptimusEditor,FOnDiagnosticsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-59942"></a>

## FOptimusEditor::OnDiagnosticsUpdated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 200 · function

```
FOnDiagnosticsUpdated & FOptimusEditor::OnDiagnosticsUpdated()
```

Границы Ctags · строки 200–200

```
200 Возвращает DiagnosticsUpdatedEvent
```

<a id="sym-59943"></a>

## FOptimusEditor::AddCompilationDiagnostic

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 202 · function

```
void FOptimusEditor::AddCompilationDiagnostic(const FOptimusCompilerDiagnostic & InDiagnostic)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-59944"></a>

## FOptimusEditor::GetCompilationDiagnostics

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 203 · function

```
const TArray<FOptimusCompilerDiagnostic> & FOptimusEditor::GetCompilationDiagnostics() const
```

Границы Ctags · строки 203–203

```
203 Возвращает Diagnostics
```

<a id="sym-59945"></a>

## FOptimusEditor::RegisterToolbar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 207 · prototype

```
void FOptimusEditor::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0060.md#sym-59852)

Комментарий исходника

```
Toolbar and command helpers
```

<a id="sym-59946"></a>

## FOptimusEditor::BindCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 209 · prototype

```
void FOptimusEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0060.md#sym-59853)

<a id="sym-59947"></a>

## FOptimusEditor::HandlePreviewSceneCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 213 · prototype

```
void FOptimusEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0060.md#sym-59854)

Комментарий исходника

```
Handlers for created tabs
```

<a id="sym-59948"></a>

## FOptimusEditor::HandlePreviewMeshChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 214 · prototype

```
void FOptimusEditor::HandlePreviewMeshChanged(USkeletalMesh * InOldPreviewMesh,USkeletalMesh * InNewPreviewMesh)
```

[Разбор связанной реализации](symbols-0060.md#sym-59855)

<a id="sym-59949"></a>

## FOptimusEditor::HandleDetailsCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 215 · prototype

```
void FOptimusEditor::HandleDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-0060.md#sym-59858)

<a id="sym-59950"></a>

## FOptimusEditor::HandleViewportCreated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 216 · prototype

```
void FOptimusEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

[Разбор связанной реализации](symbols-0060.md#sym-59859)

<a id="sym-59951"></a>

## FOptimusEditor::GetGraphEditorWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 219 · function

```
TSharedPtr<SGraphEditor> FOptimusEditor::GetGraphEditorWidget() const
```

AST · строки 219–219

```
219 Возвращает GraphEditorWidget
```

<a id="sym-59952"></a>

## FOptimusEditor::GetFindResultsWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 222 · function

```
TSharedPtr<SFindInDeformer> FOptimusEditor::GetFindResultsWidget() const
```

AST · строки 222–222

```
222 Возвращает FindResults
```

<a id="sym-59953"></a>

## FOptimusEditor::GetBoundsForSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 224 · prototype

```
bool FOptimusEditor::GetBoundsForSelectedNodes(FSlateRect & Rect)
```

[Разбор связанной реализации](symbols-0060.md#sym-59868)

<a id="sym-59954"></a>

## FOptimusEditor::CreateMessageLog

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 227 · prototype

```
void FOptimusEditor::CreateMessageLog()
```

[Разбор связанной реализации](symbols-0060.md#sym-59856)

<a id="sym-59955"></a>

## FOptimusEditor::HandleMessageTokenClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 228 · prototype

```
void FOptimusEditor::HandleMessageTokenClicked(const TSharedRef<class IMessageToken> & InMessageToken)
```

[Разбор связанной реализации](symbols-0060.md#sym-59857)

<a id="sym-59956"></a>

## FOptimusEditor::CreateWidgets

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 229 · prototype

```
void FOptimusEditor::CreateWidgets()
```

[Разбор связанной реализации](symbols-0060.md#sym-59860)

<a id="sym-59957"></a>

## FOptimusEditor::CreateGraphEditorWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 230 · prototype

```
TSharedRef<SGraphEditor> FOptimusEditor::CreateGraphEditorWidget()
```

[Разбор связанной реализации](symbols-0060.md#sym-59861)

<a id="sym-59958"></a>

## FOptimusEditor::GetGraphAppearance

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 231 · prototype

```
FGraphAppearanceInfo FOptimusEditor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59863)

<a id="sym-59959"></a>

## FOptimusEditor::IsGraphReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 232 · prototype

```
bool FOptimusEditor::IsGraphReadOnly() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59864)

<a id="sym-59960"></a>

## FOptimusEditor::IsGraphEditable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 233 · prototype

```
bool FOptimusEditor::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59865)

<a id="sym-59961"></a>

## FOptimusEditor::IsPropertyReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 234 · prototype

```
bool FOptimusEditor::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59866)

<a id="sym-59962"></a>

## FOptimusEditor::GetSelectedModelNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 236 · prototype

```
TArray<UOptimusNode * > FOptimusEditor::GetSelectedModelNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59867)

<a id="sym-59963"></a>

## FOptimusEditor::StoreCurrentViewLocation

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 238 · prototype

```
void FOptimusEditor::StoreCurrentViewLocation()
```

[Разбор связанной реализации](symbols-0060.md#sym-59869)

<a id="sym-59964"></a>

## FOptimusEditor::OnDeformerModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 240 · prototype

```
void FOptimusEditor::OnDeformerModified(EOptimusGlobalNotifyType InNotifyType,UObject * InModifiedObject)
```

[Разбор связанной реализации](symbols-0060.md#sym-59870)

<a id="sym-59965"></a>

## FOptimusEditor::OnFinishedChangingProperties

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 246 · prototype

```
void FOptimusEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0060.md#sym-59871)

Комментарий исходника

```
Called when the inspector has changed a value.
```

<a id="sym-59966"></a>

## FOptimusEditor::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 248 · prototype

```
void FOptimusEditor::OnDataTypeChanged()
```

[Разбор связанной реализации](symbols-0060.md#sym-59872)

<a id="sym-59967"></a>

## FOptimusEditor::GetCompileStatusIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 251 · prototype

```
FSlateIcon FOptimusEditor::GetCompileStatusIcon() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59873)

<a id="sym-59968"></a>

## FOptimusEditor::GetCompileStatusTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditor.h, строка 252 · prototype

```
FText FOptimusEditor::GetCompileStatusTooltip() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59874)

<a id="sym-59969"></a>

## CollectClassDefiners

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 23 · function

```
TArray<const IOptimusGeneratedClassDefiner * > CollectClassDefiners(const TArray<UOptimusNode * > & InNodes,const TArray<UOptimusNodeSubGraph * > InSubGraphs)
```

AST · строки 23–57

```
25 Объявляет — TArray<const IOptimusGeneratedClassDefiner*> ClassDefiners;
27 Объявляет — TArray<UOptimusNode*> NodesToScanForClassDefiner = InNodes;
29 Объявляет — TQueue<UOptimusNodeGraph*> SubGraphQueue;
30 Перебор — for (UOptimusNodeSubGraph* SubGraph : InSubGraphs)
32   Вызывает SubGraphQueue.Enqueue(SubGraph)
35 Объявляет — UOptimusNodeGraph* WorkingSubGraph;
36 Цикл с условием — while (SubGraphQueue.Dequeue(WorkingSubGraph))
38   Вызывает NodesToScanForClassDefiner.Append(WorkingSubGraph->GetAllNodes())
39   Перебор — for (UOptimusNodeGraph* const SubGraph : WorkingSubGraph->GetGraphs())
41     Вызывает SubGraphQueue.Enqueue(SubGraph)
45 Перебор — for (UOptimusNode* Node: NodesToScanForClassDefiner)
50   Если (const IOptimusGeneratedClassDefiner* ClassDefiner = Cast<IOptimusGeneratedClassDefiner>(Node))
52     Вызывает ClassDefiners.Add(ClassDefiner)
56 Возвращает ClassDefiners
```

<a id="sym-59970"></a>

## FOptimusEditorClipboard::SetClipboardFromNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 59 · function

```
void FOptimusEditorClipboard::SetClipboardFromNodes(const TArray<UOptimusNode * > & InNodes)
```

AST · строки 59–178

```
61 Если (InNodes.IsEmpty())
63   Завершает вызов без значения
66 Объявляет — TArray<UOptimusNode*> NodesToConsider;
67 Объявляет — TArray<UOptimusNodePair*> NodePairsToConsider;
68 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToConsider;
70 Объявляет — UOptimusNodeGraph* Graph = InNodes[0]->GetOwningGraph();
72 Вызывает Graph->GatherRelatedObjects(InNodes, NodesToConsider, NodePairsToConsider, SubGraphsToConsider)
74 Объявляет — TArray<const IOptimusGeneratedClassDefiner*> ClassDefiners = CollectClassDefiners(NodesToConsider, SubGraphsToConsider);
77 Объявляет — const FExportObjectInnerContext Context;
78 Объявляет — FStringOutputDevice Archive;
81 Вызывает UnMarkAllObjects(OBJECTMARK_TagExp)
86 Перебор — for (const IOptimusGeneratedClassDefiner* ClassDefiner : ClassDefiners)
88   Объявляет — const UOptimusNode* Node = Cast<UOptimusNode>(ClassDefiner);
89   Если (ensure(Node))
91     Вызывает Archive.Logf(TEXT("GeneratedClass Class=%s GeneratorPath=%s %s\n"), *Node->GetClass()->GetPathName(), *ClassDefiner->GetAssetPathForClassDefiner().ToString(), *ClassDefiner->GetClassCreationString())
99 Перебор — for (UOptimusNodeSubGraph* SubGraph : SubGraphsToConsider)
101   Вызывает UExporter::ExportToOutputDevice( &Context, SubGraph, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Graph)
114 Объявляет — TSet<UOptimusNode*> NodesToCopy;
115 Вызывает NodesToCopy.Reserve(NodesToConsider.Num())
116 Перебор — for (UOptimusNode* Node: NodesToConsider)
118   Если (!ensure(Node->GetOwningGraph() == Graph))
120     Переходит к следующей итерации — continue;
123   Вызывает UExporter::ExportToOutputDevice( &Context, Node, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Graph)
134   Вызывает NodesToCopy.Add(Node)
137 Перебор — for (UOptimusNodePair* NodePair : NodePairsToConsider)
139   Вызывает UExporter::ExportToOutputDevice( &Context, NodePair, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Graph)
152 Перебор — for (UOptimusNodeLink* Link: Graph->GetAllLinks())
154   Если (ensure(Link->GetNodeOutputPin() != nullptr))
156     Объявляет — const UOptimusNode *OutputNode = Link->GetNodeOutputPin()->GetOwningNode();
157     Объявляет — const UOptimusNode *InputNode = Link->GetNodeInputPin()->GetOwningNode();
161     Если (NodesToCopy.Contains(OutputNode) && NodesToCopy.Contains(InputNode))
163       Вызывает UExporter::ExportToOutputDevice( &Context, Link, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Graph)
177 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-59971"></a>

## FOptimusEditorClipboard::GetGraphFromClipboardContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 181 · function

```
UOptimusNodeGraph * FOptimusEditorClipboard::GetGraphFromClipboardContent(UPackage * InTargetPackage)
```

AST · строки 181–202

```
186 Объявляет — FString ClipboardText;
187 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
191 Если (CanCreateObjectsFromText(*ClipboardText))
194   Объявляет — const FName UniqueClipboardGraphName = MakeUniqueObjectName(GetTransientPackage(), UOptimusNodeGraph::StaticClass(), FName("ClipboardGraph"));
195   Объявляет — UOptimusNodeGraph* Graph = NewObject<UOptimusNodeGraph>(GetTransientPackage(), UniqueClipboardGraphName, RF_Transient);
197   Вызывает ProcessObjectBuffer(InTargetPackage, Graph, *ClipboardText)
198   Возвращает Graph
201 Возвращает nullptr
```

<a id="sym-59972"></a>

## FOptimusEditorClipboard::HasValidClipboardContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 205 · function

```
bool FOptimusEditorClipboard::HasValidClipboardContent()
```

AST · строки 205–211

```
208 Объявляет — FString ClipboardText;
209 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
210 Возвращает CanCreateObjectsFromText(*ClipboardText)
```

<a id="sym-59973"></a>

## FOptimusEditorClipboard::CanCreateObjectsFromText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 214 · function

```
bool FOptimusEditorClipboard::CanCreateObjectsFromText(const TCHAR * InBuffer)
```

AST · строки 214–238

```
218 Вызывает FParse::Next( &InBuffer )
221 Объявляет — FString StrLine;
222 Цикл с условием — while (FParse::Line(&InBuffer,StrLine))
224   Объявляет — const TCHAR* Str = *StrLine;
225   Если (FParse::Command(&Str, TEXT("Begin")) && FParse::Command(&Str,TEXT("Object")))
227     Объявляет — UClass* ObjClass = nullptr;
228     Если (ParseObject<UClass>(Str, TEXT("Class="), ObjClass, nullptr))
230       Если (CanCreateClass(ObjClass))
232         Возвращает true
237 Возвращает false
```

<a id="sym-59974"></a>

## FOptimusEditorClipboard::ProcessObjectBuffer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 241 · function

```
bool FOptimusEditorClipboard::ProcessObjectBuffer(UPackage * InPackage,UObject * InRootOuter,const TCHAR * InBuffer)
```

AST · строки 241–403

```
247 Вызывает FParse::Next(&InBuffer)
249 Объявляет — FObjectInstancingGraph InstancingGraph;
250 Объявляет — TMap<TPair<FName /*ObjectName*/, UObject* /*Outer*/>, UObject*> ObjectMap;
251 Объявляет — TArray<UObject*> CurrentObjectStack;
252 Объявляет — TArray<UObject*> CreatedObjects;
253 Объявляет — TMap<FName, UClass*> GeneratedClasses;
254 Вызывает CurrentObjectStack.Push(InRootOuter)
256 Объявляет — auto ParseObjectCommand = [](const TCHAR** Str, const TCHAR* Match) -> bool { const TCHAR* Tmp = *Str; if (FParse::Command(Str, Match) && FParse::Command(Str, TEXT("Object"))) { return true; } *Str = Tmp; return false; };
266 Объявляет — auto ParseCommand = [](const TCHAR** Str, const TCHAR* Match) -> bool { const TCHAR* Tmp = *Str; if (FParse::Command(Str, Match)) { return true; } *Str = Tmp; return false; };
278 Объявляет — FString LineStr;
279 Цикл с условием — while (FParse::Line(&InBuffer, LineStr))
281   Объявляет — const TCHAR* LineBuffer = *LineStr;
283   Если (ParseObjectCommand(&LineBuffer, TEXT("Begin")))
286     Объявляет — FName ObjectName;
287     Если (!FParse::Value(LineBuffer, TEXT("Name="), ObjectName))
289       Возвращает false
292     Объявляет — UClass *ObjectClass = nullptr;
293     Объявляет — bool bInvalidObject = false;
294     Если (!ParseObject<UClass>(LineBuffer, TEXT("Class="), ObjectClass, nullptr, &bInvalidObject) && bInvalidObject)
298       Объявляет — FName ClassName;
299       Операция — (void)FParse::Value(LineBuffer, TEXT("Class="), ClassName)
300       Объявляет — UClass **ObjectClassResult = GeneratedClasses.Find(ClassName);
301       Если (!ObjectClassResult)
304         Возвращает false
307       Записывает в ObjectClass значение *ObjectClassResult
311     Если (ObjectClass)
313       Объявляет — UObject* CreatedObject = NewObject<UObject>(CurrentObjectStack.Last(), ObjectClass, ObjectName, RF_NoFlags, nullptr, true, &InstancingGraph);
315       Вызывает ObjectMap.Add(MakeTuple(ObjectName, CurrentObjectStack.Last()), CreatedObject)
316       Вызывает CreatedObjects.Add(CreatedObject)
320       Вызывает CurrentObjectStack.Push(CreatedObject)
323     Иначе
323       Если (UObject **FoundObject = ObjectMap.Find(MakeTuple(ObjectName, CurrentObjectStack.Last())))
325         Вызывает CurrentObjectStack.Push(*FoundObject)
327       Иначе
330         Возвращает false
333   Иначе
333     Если (ParseObjectCommand(&LineBuffer, TEXT("End")))
335       Вызывает CurrentObjectStack.Pop()
337     Иначе
337       Если (ParseCommand(&LineBuffer, TEXT("GeneratedClass")))
339         Объявляет — FName ClassName;
340         Если (!FParse::Value(LineBuffer, TEXT("Class="), ClassName))
342           Возвращает false
345         Объявляет — FString GeneratorPath;
346         Если (!FParse::Value(LineBuffer, TEXT("GeneratorPath="), GeneratorPath))
348           Возвращает false
352         Объявляет — FTopLevelAssetPath GeneratorAssetPath(GeneratorPath);
353         Объявляет — UClass* GeneratorClass = FindObject<UClass>(GeneratorAssetPath);
354         Если (!GeneratorClass)
356           Возвращает false
358         Объявляет — IOptimusGeneratedClassDefiner* ClassDefiner = Cast<IOptimusGeneratedClassDefiner>(GeneratorClass->GetDefaultObject(true));
359         Если (!ClassDefiner)
361           Возвращает false
364         Объявляет — UClass* GeneratedClass = ClassDefiner->GetClassFromCreationString(InPackage, LineBuffer);
365         Если (!GeneratedClass)
367           Возвращает false
369         Вызывает GeneratedClasses.Add(ClassName, GeneratedClass)
372       Иначе
372         Если (!CurrentObjectStack.IsEmpty())
374           Объявляет — UObject* PropertyObject = CurrentObjectStack.Last();
375           Объявляет — FImportObjectParams ImportParams;
377           Записывает в ImportParams.DestData значение reinterpret_cast<uint8*>(PropertyObject)
378           Записывает в ImportParams.SourceText значение LineBuffer
379           Записывает в ImportParams.ObjectStruct значение PropertyObject->GetClass()
380           Записывает в ImportParams.SubobjectRoot значение PropertyObject
381           Записывает в ImportParams.SubobjectOuter значение PropertyObject
382           Записывает в ImportParams.Warn значение GWarn
383           Записывает в ImportParams.Depth значение 0
384           Записывает в ImportParams.LineNumber значение 0
385           Записывает в ImportParams.InInstanceGraph значение &InstancingGraph
386           Записывает в ImportParams.bShouldCallEditChange значение false
388           Вызывает ImportObjectProperties(ImportParams)
394 Цикл — for (int32 Index = 0; Index < CreatedObjects.Num(); Index++)
396   Если (!ProcessPostCreateObject(InRootOuter, CreatedObjects[Index]))
398     Возвращает false
402 Возвращает true
```

<a id="sym-59975"></a>

## FOptimusEditorClipboard::ProcessObjectBuffer::__anon79ff5c040102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 257 · function

```
bool FOptimusEditorClipboard::ProcessObjectBuffer::__anon79ff5c040102(const TCHAR** Str, const TCHAR* Match)
```

Лямбда AST · строки 257–265

```
256 Захват лямбды — []
258 Объявляет — const TCHAR* Tmp = *Str;
259 Если (FParse::Command(Str, Match) && FParse::Command(Str, TEXT("Object")))
261   Возвращает true
263 Записывает в *Str значение Tmp
264 Возвращает false
```

<a id="sym-59976"></a>

## FOptimusEditorClipboard::ProcessObjectBuffer::__anon79ff5c040202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 267 · function

```
bool FOptimusEditorClipboard::ProcessObjectBuffer::__anon79ff5c040202(const TCHAR** Str, const TCHAR* Match)
```

Лямбда AST · строки 267–275

```
266 Захват лямбды — []
268 Объявляет — const TCHAR* Tmp = *Str;
269 Если (FParse::Command(Str, Match))
271   Возвращает true
273 Записывает в *Str значение Tmp
274 Возвращает false
```

<a id="sym-59977"></a>

## FOptimusEditorClipboard::CanCreateClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 406 · function

```
bool FOptimusEditorClipboard::CanCreateClass(const UClass * InClass)
```

AST · строки 406–413

```
408 Возвращает InClass->IsChildOf(UOptimusNode::StaticClass()) || InClass == UOptimusNodePin::StaticClass() || InClass == UOptimusNodeLink::StaticClass() || InClass == UOptimusNodePair::StaticClass() || InClass == UOptimusNodeSubGraph::StaticClass()
```

<a id="sym-59978"></a>

## FOptimusEditorClipboard::ProcessPostCreateObject

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorClipboard.cpp, строка 416 · function

```
bool FOptimusEditorClipboard::ProcessPostCreateObject(UObject * InRootOuter,UObject * InNewObject)
```

AST · строки 416–468

```
418 Если (InNewObject->GetOuter() == InRootOuter && InRootOuter->IsA<UOptimusNodeGraph>())
420   Объявляет — UOptimusNodeGraph* Graph = Cast<UOptimusNodeGraph>(InRootOuter);
421   Если (InNewObject->IsA<UOptimusNode>())
423     Объявляет — UOptimusNode* Node = Cast<UOptimusNode>(InNewObject);
425     Вызывает Node->PostDeserializeNode()
427     Возвращает Graph->AddNodeDirect(Node)
429   Иначе
429     Если (InNewObject->IsA<UOptimusNodeLink>())
431       Объявляет — const UOptimusNodeLink* Link = Cast<UOptimusNodeLink>(InNewObject);
433       Возвращает Graph->AddLinkDirect(Link->GetNodeOutputPin(), Link->GetNodeInputPin())
435     Иначе
435       Если (InNewObject->IsA<UOptimusNodePair>())
437         Объявляет — const UOptimusNodePair* NodePair = Cast<UOptimusNodePair>(InNewObject);
439         Возвращает Graph->AddNodePairDirect(NodePair->GetFirst(), NodePair->GetSecond())
441       Иначе
441         Если (InNewObject->IsA<UOptimusNodeSubGraph>())
443           Объявляет — UOptimusNodeSubGraph* SubGraph = Cast<UOptimusNodeSubGraph>(InNewObject);
446           Объявляет — TQueue<UOptimusNodeGraph*> SubGraphQueue;
447           Вызывает SubGraphQueue.Enqueue(SubGraph)
448           Объявляет — UOptimusNodeGraph* WorkingSubGraph;
449           Цикл с условием — while(SubGraphQueue.Dequeue(WorkingSubGraph))
451             Перебор — for (UOptimusNode* Node : WorkingSubGraph->GetAllNodes())
453               Вызывает Node->PostDeserializeNode()
456             Перебор — for (UOptimusNodeGraph* SubGraphToAdd : WorkingSubGraph->GetGraphs())
458               Вызывает SubGraphQueue.Enqueue(SubGraphToAdd)
463           Возвращает Graph->AddGraphDirect(SubGraph, INDEX_NONE)
467 Возвращает true
```

<a id="sym-59979"></a>

## FOptimusEditorCommands::FOptimusEditorCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorCommands.cpp, строка 11 · function

```
FOptimusEditorCommands::FOptimusEditorCommands()
```

AST · строки 11–20

```
12 Инициализирует — : TCommands<FOptimusEditorCommands>( "OptimusEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "DeformerGraphEditor", "Deformer Graph Editor"), // Localized context name for displaying NAME_None, FAppStyle::GetAppStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-59980"></a>

## FOptimusEditorCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorCommands.cpp, строка 23 · function

```
void FOptimusEditorCommands::RegisterCommands()
```

AST с фрагментами · строки 23–27

```
25 Вызывает UI_COMMAND(Compile, "Compile", "Compile the current deformer graph into a compute kernel graph.", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
26 Вызывает UI_COMMAND(ZoomToFitGraph, "ZoomToFitGraph", "Fit the graph in the editor viewport.", EUserInterfaceActionType::None, FInputChord(EKeys::F))
```

<a id="sym-59981"></a>

## FOptimusEditorCommands::FOptimusEditorCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorCommands.h, строка 13 · prototype

```
FOptimusEditorCommands::FOptimusEditorCommands()
```

[Разбор связанной реализации](symbols-0060.md#sym-59979)

<a id="sym-59982"></a>

## FOptimusEditorCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorCommands.h, строка 16 · prototype

```
void FOptimusEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0060.md#sym-59980)

Комментарий исходника

```
TCommands<> overrides
```

<a id="sym-59983"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorDelegates.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOptimusOpenGraphEvent,UOptimusNodeGraph *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusOpenGraphEvent,UOptimusNodeGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-59984"></a>

## UOptimusEditorGraph::UOptimusEditorGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 27 · function

```
UOptimusEditorGraph::UOptimusEditorGraph()
```

AST · строки 27–30

```
29 Вызывает AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UOptimusEditorGraph::HandleThisGraphModified))
```

<a id="sym-59985"></a>

## UOptimusEditorGraph::InitFromNodeGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 33 · function

```
void UOptimusEditorGraph::InitFromNodeGraph(UOptimusNodeGraph * InNodeGraph)
```

AST · строки 33–73

```
35 Записывает в NodeGraph значение InNodeGraph
38 Перебор — for (UOptimusNode* ModelNode : InNodeGraph->GetAllNodes())
40   Если (ensure(ModelNode != nullptr))
42     Объявляет — UEdGraphNode* GraphNode = AddGraphNodeFromModelNode(ModelNode);
47 Перебор — for (const UOptimusNodeLink* Link : InNodeGraph->GetAllLinks())
49   Если (!ensure(Link->GetNodeOutputPin() != nullptr && Link->GetNodeInputPin() != nullptr))
51     Переходит к следующей итерации — continue;
54   Объявляет — UEdGraphNode* OutputGraphNode = FindGraphNodeFromModelNode(Link->GetNodeOutputPin()->GetOwningNode());
55   Объявляет — UEdGraphNode* InputGraphNode = FindGraphNodeFromModelNode(Link->GetNodeInputPin()->GetOwningNode());
57   Если (OutputGraphNode == nullptr || InputGraphNode == nullptr)
59     Переходит к следующей итерации — continue;
62   Объявляет — FName OutputPinName = Link->GetNodeOutputPin()->GetUniqueName();
63   Объявляет — FName InputPinName = Link->GetNodeInputPin()->GetUniqueName();
65   Объявляет — UEdGraphPin* OutputPin = OutputGraphNode->FindPin(OutputPinName);
66   Объявляет — UEdGraphPin* InputPin = InputGraphNode->FindPin(InputPinName);
68   Вызывает OutputPin->MakeLinkTo(InputPin)
72 Вызывает InNodeGraph->GetNotifyDelegate().AddUObject(this, &UOptimusEditorGraph::HandleNodeGraphModified)
```

<a id="sym-59986"></a>

## UOptimusEditorGraph::Reset

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 76 · function

```
void UOptimusEditorGraph::Reset()
```

AST · строки 76–94

```
78 Если (NodeGraph == nullptr)
80   Завершает вызов без значения
83 Вызывает NodeGraph->GetNotifyDelegate().RemoveAll(this)
85 Вызывает SelectedNodes.Reset()
86 Записывает в NodeGraph значение nullptr
88 Объявляет — TArray<UEdGraphNode*> NodesToRemove(Nodes);
89 Перебор — for (UEdGraphNode* GraphNode : NodesToRemove)
91   Вызывает RemoveNode(GraphNode, true)
93 Вызывает NotifyGraphChanged()
```

<a id="sym-59987"></a>

## UOptimusEditorGraph::GetSelectedModelNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 97 · function

```
const TArray<UOptimusNode * > UOptimusEditorGraph::GetSelectedModelNodes() const
```

AST · строки 97–110

```
99 Объявляет — TArray<UOptimusNode*> SelectedModelNodes;
101 Перебор — for (UEdGraphNode* GraphNode: GetSelectedNodes())
103   Если (UOptimusNode* ModelNode = OptimusEditor::FindModelNodeFromGraphNode(GraphNode))
105     Вызывает SelectedModelNodes.Add(ModelNode)
109 Возвращает SelectedModelNodes
```

<a id="sym-59988"></a>

## UOptimusEditorGraph::HandleGraphNodeMoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 112 · function

```
void UOptimusEditorGraph::HandleGraphNodeMoved()
```

AST · строки 112–166

```
114 Ветка препроцессора — #if WITH_EDITOR
117   Если (GEditor)
119     Вызывает GEditor->CancelTransaction(0)
124 Если (SelectedNodes.Num() == 0)
126   Завершает вызов без значения
129 Объявляет — TSet<UEdGraphNode*> MovedNodes;
130 Перебор — for (UEdGraphNode* SelectedNode : SelectedNodes)
132   Вызывает MovedNodes.Add(SelectedNode)
133   Если (UOptimusEditorGraphNode_Comment* CommentNode = Cast<UOptimusEditorGraphNode_Comment>(SelectedNode))
135     Цикл — for (FCommentNodeSet::TConstIterator NodeIt(CommentNode->GetNodesUnderComment()); NodeIt; ++NodeIt)
137       Если (UEdGraphNode* NodeUnderComment = Cast<UEdGraphNode>(*NodeIt))
139         Вызывает MovedNodes.Add(NodeUnderComment)
145 Объявляет — FString ActionTitle;
146 Если (MovedNodes.Num() == 1)
148   Записывает в ActionTitle значение TEXT("Move Node")
150 Иначе
152   Записывает в ActionTitle значение FString::Printf(TEXT("Move %d Nodes"), MovedNodes.Num())
155 Объявляет — FOptimusActionScope Scope(*GetModelGraph()->GetActionStack(), ActionTitle);
156 Перебор — for (UEdGraphNode* MovedNode : MovedNodes)
158   Объявляет — FVector2D Position(MovedNode->NodePosX, MovedNode->NodePosY);
160   Объявляет — UOptimusNode* ModelNode = OptimusEditor::FindModelNodeFromGraphNode(MovedNode);
161   Если (ModelNode)
163     Вызывает ModelNode->SetGraphPosition(Position)
```

<a id="sym-59989"></a>

## UOptimusEditorGraph::GetBoundsForSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 168 · function

```
bool UOptimusEditorGraph::GetBoundsForSelectedNodes(FSlateRect & Rect)
```

AST · строки 168–176

```
170 Если (!WeakEditor.IsValid())
172   Возвращает false
175 Возвращает WeakEditor.Pin()->GetBoundsForSelectedNodes(Rect)
```

<a id="sym-59990"></a>

## UOptimusEditorGraph::RefreshVisualNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 178 · function

```
void UOptimusEditorGraph::RefreshVisualNode(UOptimusEditorGraphNode * InGraphNode)
```

AST · строки 178–191

```
181 Вызывает InGraphNode->UpdateTopLevelPins()
185 Объявляет — FEdGraphEditAction EditAction;
186 Записывает в EditAction.Graph значение this
187 Записывает в EditAction.Action значение GRAPHACTION_AddNode
188 Записывает в EditAction.bUserInvoked значение false
189 Вызывает EditAction.Nodes.Add(InGraphNode)
190 Вызывает NotifyGraphChanged(EditAction)
```

<a id="sym-59991"></a>

## UOptimusEditorGraph::GetGraphTypeIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 194 · function

```
const FSlateBrush * UOptimusEditorGraph::GetGraphTypeIcon(const UOptimusNodeGraph * InModelGraph)
```

AST · строки 194–215

```
198 Выбор ветви — switch(InModelGraph->GetGraphType())
200   Ветка EOptimusNodeGraphType::Setup
201     Возвращает FOptimusEditorStyle::Get().GetBrush(TEXT("GraphType.Setup"))
202   Ветка EOptimusNodeGraphType::Update
203     Возвращает FOptimusEditorStyle::Get().GetBrush(TEXT("GraphType.Update"))
204   Ветка EOptimusNodeGraphType::ExternalTrigger
205     Возвращает FOptimusEditorStyle::Get().GetBrush(TEXT("GraphType.Trigger"))
206   Ветка EOptimusNodeGraphType::SubGraph
207     Возвращает FOptimusEditorStyle::Get().GetBrush(TEXT("GraphType.SubGraph"))
208   Ветка EOptimusNodeGraphType::Function
209     Возвращает FAppStyle::Get().GetBrush(TEXT("GraphEditor.Function_16x"))
210   Ветка default
211     Вызывает checkNoEntry()
212     Выходит из ближайшего цикла или switch — break;
214 Возвращает nullptr
```

<a id="sym-59992"></a>

## UOptimusEditorGraph::HandleThisGraphModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 218 · function

```
void UOptimusEditorGraph::HandleThisGraphModified(const FEdGraphEditAction & InEditAction)
```

AST · строки 218–253

```
220 Выбор ветви — switch (InEditAction.Action)
222   Ветка GRAPHACTION_SelectNode
224     Вызывает SelectedNodes.Reset()
225     Перебор — for (const UEdGraphNode* Node : InEditAction.Nodes)
227       Объявляет — UOptimusEditorGraphNode* GraphNode = Cast<UOptimusEditorGraphNode>( const_cast<UEdGraphNode*>(Node));
229       Если (GraphNode != nullptr)
231         Вызывает SelectedNodes.Add(GraphNode)
234     Выходит из ближайшего цикла или switch — break;
236   Ветка GRAPHACTION_RemoveNode
238     Перебор — for (const UEdGraphNode* Node : InEditAction.Nodes)
240       Объявляет — UOptimusEditorGraphNode* GraphNode = Cast<UOptimusEditorGraphNode>( const_cast<UEdGraphNode*>(Node));
242       Если (GraphNode != nullptr)
244         Вызывает SelectedNodes.Remove(GraphNode)
247     Выходит из ближайшего цикла или switch — break;
250   Ветка default
251     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-59993"></a>

## UOptimusEditorGraph::HandleNodeGraphModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 256 · function

```
void UOptimusEditorGraph::HandleNodeGraphModified(EOptimusGraphNotifyType InNotifyType,UOptimusNodeGraph * InNodeGraph,UObject * InSubject)
```

AST · строки 256–461

```
258 Выбор ветви — switch (InNotifyType)
260   Ветка EOptimusGraphNotifyType::NodeAdded
262     Объявляет — UOptimusNode *ModelNode = Cast<UOptimusNode>(InSubject);
264     Если (ensure(ModelNode))
266       Вызывает AddGraphNodeFromModelNode(ModelNode)
268     Выходит из ближайшего цикла или switch — break;
271   Ветка EOptimusGraphNotifyType::NodeRemoved
273     Объявляет — const UOptimusNode* ModelNode = Cast<UOptimusNode>(InSubject);
275     Объявляет — UEdGraphNode* GraphNode = FindGraphNodeFromModelNode(ModelNode);
277     Если (ensure(GraphNode))
279       Вызывает RemoveGraphNode(GraphNode)
281     Выходит из ближайшего цикла или switch — break;
284   Ветка EOptimusGraphNotifyType::LinkAdded
285   Ветка EOptimusGraphNotifyType::LinkRemoved
287     Объявляет — const UOptimusNodeLink *ModelNodeLink = Cast<UOptimusNodeLink>(InSubject);
288     Объявляет — const UOptimusEditorGraphNode* OutputGraphNode = FindOptimusGraphNodeFromModelNode(ModelNodeLink->GetNodeOutputPin()->GetOwningNode());
289     Объявляет — const UOptimusEditorGraphNode* InputGraphNode = FindOptimusGraphNodeFromModelNode(ModelNodeLink->GetNodeInputPin()->GetOwningNode());
291     Если (ensure(OutputGraphNode) && ensure(InputGraphNode))
293       Объявляет — UEdGraphPin *OutputGraphPin = OutputGraphNode->FindGraphPinFromModelPin(ModelNodeLink->GetNodeOutputPin());
294       Объявляет — UEdGraphPin* InputGraphPin = InputGraphNode->FindGraphPinFromModelPin(ModelNodeLink->GetNodeInputPin());
296       Если (ensure(OutputGraphPin) && ensure(InputGraphPin))
298         Если (InNotifyType == EOptimusGraphNotifyType::LinkAdded)
300           Вызывает OutputGraphPin->MakeLinkTo(InputGraphPin)
302         Иначе
304           Вызывает OutputGraphPin->BreakLinkTo(InputGraphPin)
308     Выходит из ближайшего цикла или switch — break;
311   Ветка EOptimusGraphNotifyType::NodeDisplayNameChanged
313     Объявляет — const UOptimusNode* ModelNode = Cast<UOptimusNode>(InSubject);
314     Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelNode);
316     Вызывает GraphNode->SyncGraphNodeNameWithModelNodeName()
318     Выходит из ближайшего цикла или switch — break;
320   Ветка EOptimusGraphNotifyType::NodePositionChanged
322     Объявляет — const UOptimusNode* ModelNode = Cast<UOptimusNode>(InSubject);
323     Объявляет — UEdGraphNode* GraphNode = FindGraphNodeFromModelNode(ModelNode);
325     Если (ensure(GraphNode))
327       Записывает в GraphNode->NodePosX значение FMath::RoundToInt(ModelNode->GetGraphPosition().X)
328       Записывает в GraphNode->NodePosY значение FMath::RoundToInt(ModelNode->GetGraphPosition().Y)
331     Если (UOptimusEditorGraphNode_Comment* CommentGraphNode = Cast<UOptimusEditorGraphNode_Comment>(GraphNode))
334       Вызывает CommentGraphNode->OnPositionChanged()
336     Выходит из ближайшего цикла или switch — break;
339   Ветка EOptimusGraphNotifyType::NodeDiagnosticLevelChanged
341     Объявляет — const UOptimusNode* ModelNode = Cast<UOptimusNode>(InSubject);
342     Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelNode);
344     Вызывает GraphNode->SyncDiagnosticStateWithModelNode()
346     Выходит из ближайшего цикла или switch — break;
349   Ветка EOptimusGraphNotifyType::PinAdded
351     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
352     Если (ensure(ModelPin))
354       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
356       Если (ensure(GraphNode))
358         Вызывает GraphNode->ModelPinAdded(ModelPin)
361     Выходит из ближайшего цикла или switch — break;
364   Ветка EOptimusGraphNotifyType::PinRemoved
366     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
367     Если (ensure(ModelPin))
369       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
371       Если (ensure(GraphNode))
373         Вызывает GraphNode->ModelPinRemoved(ModelPin)
376     Выходит из ближайшего цикла или switch — break;
379   Ветка EOptimusGraphNotifyType::PinMoved
381     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
382     Если (ensure(ModelPin))
384       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
386       Если (ensure(GraphNode))
388         Вызывает GraphNode->ModelPinMoved(ModelPin)
391     Выходит из ближайшего цикла или switch — break;
394   Ветка EOptimusGraphNotifyType::PinRenamed
396     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
397     Если (ensure(ModelPin))
399       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
401       Если (ensure(GraphNode))
403         Вызывает GraphNode->SynchronizeGraphPinNameWithModelPin(ModelPin)
406     Выходит из ближайшего цикла или switch — break;
409   Ветка EOptimusGraphNotifyType::PinValueChanged
414     Объявляет — const UOptimusNodePin *ModelPin = Cast<UOptimusNodePin>(InSubject);
415     Если (ensure(ModelPin))
417       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
419       Если (ensure(GraphNode))
421         Вызывает GraphNode->SynchronizeGraphPinValueWithModelPin(ModelPin)
424     Выходит из ближайшего цикла или switch — break;
427   Ветка EOptimusGraphNotifyType::PinTypeChanged
429   Ветка EOptimusGraphNotifyType::PinDataDomainChanged
433     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
434     Если (ensure(ModelPin))
436       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
438       Если (ensure(GraphNode))
440         Вызывает GraphNode->SynchronizeGraphPinTypeWithModelPin(ModelPin)
443     Выходит из ближайшего цикла или switch — break;
446   Ветка EOptimusGraphNotifyType::PinExpansionChanged
448     Объявляет — const UOptimusNodePin* ModelPin = Cast<UOptimusNodePin>(InSubject);
449     Если (ensure(ModelPin))
451       Объявляет — UOptimusEditorGraphNode* GraphNode = FindOptimusGraphNodeFromModelNode(ModelPin->GetOwningNode());
453       Если (ensure(GraphNode))
455         Вызывает GraphNode->SynchronizeGraphPinExpansionWithModelPin(ModelPin)
458     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-59994"></a>

## UOptimusEditorGraph::AddGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 464 · function

```
UEdGraphNode * UOptimusEditorGraph::AddGraphNodeFromModelNode(UOptimusNode * InModelNode)
```

AST · строки 464–502

```
466 Объявляет — UEdGraphNode* GraphNode = nullptr;
468 Объявляет — const bool bIsCreatedFromUI = InModelNode->IsCreatedFromUI();
470 Если (UOptimusNode_Comment* CommentNode = Cast<UOptimusNode_Comment>(InModelNode))
472   Объявляет — FGraphNodeCreator<UOptimusEditorGraphNode_Comment> NodeCreator(*this);
474   Объявляет — UOptimusEditorGraphNode_Comment* CommentGraphNode = bIsCreatedFromUI ? NodeCreator.CreateUserInvokedNode(false) : NodeCreator.CreateNode(false);
478   Вызывает CommentGraphNode->Construct(CommentNode)
479   Вызывает NodeCreator.Finalize()
481   Записывает в GraphNode значение CommentGraphNode
483 Иначе
485   Объявляет — FGraphNodeCreator<UOptimusEditorGraphNode> NodeCreator(*this);
487   Объявляет — UOptimusEditorGraphNode* OptimusGraphNode = bIsCreatedFromUI ? NodeCreator.CreateUserInvokedNode(false) : NodeCreator.CreateNode(false);
491   Вызывает OptimusGraphNode->Construct(InModelNode)
492   Вызывает NodeCreator.Finalize()
494   Записывает в GraphNode значение OptimusGraphNode
498 Вызывает GraphNodeToModelNodeMap.Add(GraphNode, InModelNode)
499 Вызывает ModelNodeToGraphNodeMap.Add(InModelNode, GraphNode)
501 Возвращает GraphNode
```

<a id="sym-59995"></a>

## UOptimusEditorGraph::RemoveGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 504 · function

```
bool UOptimusEditorGraph::RemoveGraphNode(UEdGraphNode * NodeToRemove,bool bBreakAllLinks)
```

AST · строки 504–512

```
506 Объявляет — UOptimusNode* ModelNode = GraphNodeToModelNodeMap[NodeToRemove].Get();
508 Вызывает ModelNodeToGraphNodeMap.Remove(ModelNode)
509 Вызывает GraphNodeToModelNodeMap.Remove(NodeToRemove)
511 Возвращает RemoveNode(NodeToRemove, bBreakAllLinks)
```

<a id="sym-59996"></a>

## UOptimusEditorGraph::FindOptimusGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 515 · function

```
UOptimusEditorGraphNode * UOptimusEditorGraph::FindOptimusGraphNodeFromModelNode(const UOptimusNode * InModelNode)
```

AST · строки 515–518

```
517 Возвращает Cast<UOptimusEditorGraphNode>(FindGraphNodeFromModelNode(InModelNode))
```

<a id="sym-59997"></a>

## UOptimusEditorGraph::FindGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 520 · function

```
UEdGraphNode * UOptimusEditorGraph::FindGraphNodeFromModelNode(const UOptimusNode * InModelNode)
```

AST · строки 520–523

```
522 Возвращает ModelNodeToGraphNodeMap.FindRef(InModelNode).Get()
```

<a id="sym-59998"></a>

## UOptimusEditorGraph::FindModelNodeFromGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.cpp, строка 525 · function

```
UOptimusNode * UOptimusEditorGraph::FindModelNodeFromGraphNode(const UEdGraphNode * InGraphNode)
```

AST · строки 525–528

```
527 Возвращает GraphNodeToModelNodeMap.FindRef(InGraphNode).Get()
```

<a id="sym-59999"></a>

## UOptimusEditorGraph::UOptimusEditorGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 25 · prototype

```
UOptimusEditorGraph::UOptimusEditorGraph()
```

[Разбор связанной реализации](symbols-0060.md#sym-59984)

<a id="sym-60000"></a>

## UOptimusEditorGraph::InitFromNodeGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 27 · prototype

```
void UOptimusEditorGraph::InitFromNodeGraph(UOptimusNodeGraph * InNodeGraph)
```

[Разбор связанной реализации](symbols-0060.md#sym-59985)

