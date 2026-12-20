# Записи 335001–336000

[По модулям](README.md) · [Предыдущий том](symbols-0335.md) · [Следующий том](symbols-0337.md)

<a id="sym-335001"></a>

## UPCGToolset::SetGraphDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 89 · prototype

```
bool UPCGToolset::SetGraphDescription(UPCGGraph * Graph,const FString & Description)
```

[Разбор связанной реализации](symbols-0335.md#sym-334753)

Комментарий исходника

```
Set the description of a PCGGraph

@param Graph - Graph to set description of.
@param Description - New description of graph
@return boolean representing success/failed
```

<a id="sym-335002"></a>

## UPCGToolset::ListGraphInstances

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 98 · prototype

```
TArray<FPCGGraphInstanceInfo> UPCGToolset::ListGraphInstances()
```

[Разбор связанной реализации](symbols-0335.md#sym-334754)

Комментарий исходника

```
Gets all actors with a PCG graph instance in the scene.

@return Array of FPCGGraphInstanceInfo for all actors with a graph instance
```

<a id="sym-335003"></a>

## UPCGToolset::SpawnGraphInstance

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 112 · prototype

```
FPCGGraphInstanceInfo UPCGToolset::SpawnGraphInstance(UPCGGraph * Graph,const FString & Name,const FTransform & Transform,const FString & JsonParams="")
```

[Разбор связанной реализации](symbols-0335.md#sym-334755)

<a id="sym-335004"></a>

## UPCGToolset::ExecuteGraphInstance

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 122 · prototype

```
UPCGExecuteGraphInstanceAsyncResult * UPCGToolset::ExecuteGraphInstance(const APCGVolume * PCGVolume)
```

[Разбор связанной реализации](symbols-0335.md#sym-334788)

Комментарий исходника

```
Executes the graph instance and returns any issues encountered during execution.

@param PCGVolume - The PCG Volume whose graph instance to execute.
@return Array of messages emitted while executing the graph instance (empty on success with no issues)
```

<a id="sym-335005"></a>

## UPCGToolset::GetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 131 · prototype

```
FInstancedPropertyBag UPCGToolset::GetGraphInstanceParams(const APCGVolume * PCGVolume)
```

[Разбор связанной реализации](symbols-0335.md#sym-334756)

Комментарий исходника

```
Gets the graph instance params of a specific actor, actor MUST have a graph instance

@param PCGVolume - The actor to get graph instance params from
@return FInstancedPropertyBag containing the filtered graph instance parameters
```

<a id="sym-335006"></a>

## UPCGToolset::SetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 141 · prototype

```
bool UPCGToolset::SetGraphInstanceParams(const APCGVolume * PCGVolume,const FString & JsonParams)
```

[Разбор связанной реализации](symbols-0335.md#sym-334757)

Комментарий исходника

```
Sets the graph instance params of a specific actor, actor MUST have a graph instance

@param PCGVolume - The actor to set graph instance params for
@param JsonParams - JSON string representing JsonObject for the params to set. MUST be in format: {{"property_1_name": "property_1_value"}, ...}
@return boolean representing success/failed
```

<a id="sym-335007"></a>

## UPCGToolset::ResetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 151 · prototype

```
bool UPCGToolset::ResetGraphInstanceParams(const APCGVolume * PCGVolume,const TArray<FName> & ParamNames)
```

[Разбор связанной реализации](symbols-0335.md#sym-334758)

Комментарий исходника

```
Resets the given graph instance params back to the graph's default values. Actor MUST have a graph instance.

@param PCGVolume - The actor to reset graph instance params for.
@param ParamNames - Names of the parameters to reset.
@return boolean representing success/failed
```

<a id="sym-335008"></a>

## UPCGToolset::ListNativeNodes

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 161 · prototype

```
TArray<FString> UPCGToolset::ListNativeNodes(const bool bCommonOnly=true)
```

[Разбор связанной реализации](symbols-0335.md#sym-334759)

Комментарий исходника

```
Returns a list of available native PCG node type names.

@param bCommonOnly Whether to only return the commonly used Native nodes. Only use bCommonOnly = false if the user specifically asks for it.
@return Array of native node type names
```

<a id="sym-335009"></a>

## UPCGToolset::ListAvailableSubgraphs

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 170 · prototype

```
TArray<FString> UPCGToolset::ListAvailableSubgraphs()
```

[Разбор связанной реализации](symbols-0335.md#sym-334760)

Комментарий исходника

```
Lists the PCG graphs that can be used with the Subgraph native node. Only these graphs should be used with
the Subgraph native node.

@return Array of graph asset paths that can be used with the Subgraph native node
```

<a id="sym-335010"></a>

## UPCGToolset::GetNativeNodeSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 180 · prototype

```
FPCGNativeNodeSchema UPCGToolset::GetNativeNodeSchema(const FString & NodeName)
```

[Разбор связанной реализации](symbols-0335.md#sym-334762)

Комментарий исходника

```
Returns the schema for a PCG node type including input/output pins,
parameters, and their types.

@param NodeName - Node name
@return FPCGNativeNodeSchema with node name, description, properties schema (JSON), input/output pins
```

<a id="sym-335011"></a>

## UPCGToolset::AddNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 196 · prototype

```
UPCGNode * UPCGToolset::AddNode(UPCGGraph * Graph,const FString & NativeNodeType,const FString & NodeName,const FString & JsonParams=FString (),const FString & NodeTitle=FString (),const FString & NodeComment=FString (),const int32 XPositionIdx=0,const int32 YPositionIdx=0)
```

[Разбор связанной реализации](symbols-0335.md#sym-334763)

Комментарий исходника

```
Adds a native node to the graph. 

@param Graph - Graph to modify.
@param NativeNodeType - The native type of the added node.
@param NodeName - The name of the added node. (Must be unique identifier in the graph)
@param JsonParams - The Json string representing a dictionary of the params to set on the node. Optional. Default is empty. Only non-default params need be included.
@param NodeTitle - The Display Title of the node. Optional. Default is empty.
@param NodeComment - The comment attached to the node, if needed. Default is empty.
@param XPositionIdx - The X coordinate of the position of the node in the editor. Optional. Default is 0. Typical node size X is 200
@param YPositionIdx - The Y coordinate of the position of the node in the editor. Optional. Default is 0. Typical node size Y is 100
@return The Added Node object
```

<a id="sym-335012"></a>

## UPCGToolset::AddSubgraphNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 220 · prototype

```
UPCGNode * UPCGToolset::AddSubgraphNode(UPCGGraph * Graph,UPCGGraph * SubGraphForNode,const FString & NodeName,const FString & JsonParams=FString (),const FString & NodeTitle=FString (),const FString & NodeComment=FString (),const int32 XPositionIdx=0,const int32 YPositionIdx=0)
```

[Разбор связанной реализации](symbols-0335.md#sym-334765)

Комментарий исходника

```
Adds a subgraph node to the graph. 

@param Graph - Graph to modify.
@param SubGraphForNode - The subgraph to use in the added node.
@param NodeName - The name of the added node. (Must be unique identifier in the graph)
@param JsonParams - The Json string representing a dictionary of the params to override on the graph. Optional. Default is empty. Only non-default params need be included
@param NodeTitle - The Display Title of the node. Optional. Default is empty.
@param NodeComment - The comment attached to the node, if needed. Default is empty and will clear the comment.
@param XPositionIdx - The X coordinate of the position of the node in the editor. Optional. Default is 0. Typical node size X is 200
@param YPositionIdx - The Y coordinate of the position of the node in the editor. Optional. Default is 0. Typical node size Y is 100
@return The Added Node object
```

<a id="sym-335013"></a>

## UPCGToolset::UpdateNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 239 · prototype

```
bool UPCGToolset::UpdateNode(UPCGNode * Node,const FString & JsonParams=FString (),const FString & NodeTitle=FString ())
```

[Разбор связанной реализации](symbols-0335.md#sym-334767)

Комментарий исходника

```
Updates a node by changing its params and/or title.

@param Node - The node to modify.
@param JsonParams - The Json string representing a dictionary of the params to override. Optional. Default is empty. Only non-default params need be included
@param NodeTitle - The Display Title of the node. Optional. Default is empty. Empty will keep the old title
@return boolean representing success/failed
```

<a id="sym-335014"></a>

## UPCGToolset::SetNodeComment

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 249 · prototype

```
bool UPCGToolset::SetNodeComment(UPCGNode * Node,const FString & NodeComment)
```

[Разбор связанной реализации](symbols-0335.md#sym-334768)

Комментарий исходника

```
Change the comment on the specified node.

@param Node - The node to set the comment on. 
@param NodeComment - The comment attached to the node.
@return boolean representing success/failed
```

<a id="sym-335015"></a>

## UPCGToolset::GetNodeInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 258 · prototype

```
FPCGNodeInfo UPCGToolset::GetNodeInfo(const UPCGNode * Node)
```

[Разбор связанной реализации](symbols-0335.md#sym-334769)

Комментарий исходника

```
Returns node details including name, position, and all parameter values.

@param Node - The node to get info from.
@return FPCGNodeInfo with node details including name, position, type, and parameter overrides
```

<a id="sym-335016"></a>

## UPCGToolset::RepositionNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 269 · prototype

```
bool UPCGToolset::RepositionNode(UPCGNode * Node,const int32 XPositionIdx,const int32 YPositionIdx)
```

[Разбор связанной реализации](symbols-0335.md#sym-334770)

Комментарий исходника

```
Change the position of node. 

@param Node - The node to modify the position. 
@param XPositionIdx - The X coordinate of the position of the node in the editor. 
@param YPositionIdx - The Y coordinate of the position of the node in the editor.
@return boolean representing success/failed
```

<a id="sym-335017"></a>

## UPCGToolset::RemoveNode

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 279 · prototype

```
bool UPCGToolset::RemoveNode(UPCGGraph * Graph,UPCGNode * Node)
```

[Разбор связанной реализации](symbols-0335.md#sym-334771)

Комментарий исходника

```
Removes the node from the graph, will also remove edges connected to the node. 

@param Graph - The graph to remove the node from. 
@param Node - The node to remove. 
@return boolean representing success/failed
```

<a id="sym-335018"></a>

## UPCGToolset::ConnectNodePins

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 291 · prototype

```
TArray<UPCGNode * > UPCGToolset::ConnectNodePins(UPCGNode * FromNode,const FString & FromPinLabel,UPCGNode * ToNode,const FString & ToPinLabel)
```

[Разбор связанной реализации](symbols-0335.md#sym-334772)

Комментарий исходника

```
Add an edge between two nodes connected to the specified pins. 

@param FromNode - The source node of the edge to add. 
@param FromPinLabel - The label of the source pin of the source node. 
@param ToNode - The destination node of the edge to add. 
@param ToPinLabel - The label of the destination pin of the destination node. 
@return The list of nodes (conversions and/or filters) that were added to allow the connection to work.
```

<a id="sym-335019"></a>

## UPCGToolset::DisconnectNodePins

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 304 · prototype

```
bool UPCGToolset::DisconnectNodePins(UPCGNode * FromNode,const FString & FromPinLabel,UPCGNode * ToNode,const FString & ToPinLabel)
```

[Разбор связанной реализации](symbols-0335.md#sym-334774)

Комментарий исходника

```
Removes the edge between two nodes connected to the specified pins. 

@param FromNode - The source node of the edge to add. 
@param FromPinLabel - The label of the source pin of the source node. 
@param ToNode - The destination node of the edge to add. 
@param ToPinLabel - The label of the destination pin of the destination node.
@return boolean representing success/failed
```

<a id="sym-335020"></a>

## UPCGToolset::GetNodeDataView

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 325 · prototype

```
FString UPCGToolset::GetNodeDataView(const APCGVolume * PCGVolume,const UPCGNode * Node,const FString & PinLabel=TEXT ("Out"),const FString & AttributeName=FString (),const int32 StartIndex=0,const int32 EndIndex=-1)
```

[Разбор связанной реализации](symbols-0335.md#sym-334775)

Комментарий исходника

```
Returns a JSON Data View of a specific node's output data from the last graph execution.
On first call, enables inspection so future ExecuteGraphInstance calls store per-node data.
If no inspection data exists, returns an error prompting re-execution.

IMPORTANT: Inspection state is shared at the graph asset level. If multiple actors use the
same graph, you MUST call this tool (and ExecuteGraphInstance) on only one actor at a time.
Wait for each call to fully complete before calling on the next actor. Concurrent calls on
actors sharing the same graph will cause a freeze.

@param PCGVolume - The PCG Volume whose graph was executed.
@param Node - The node whose output to inspect.
@param PinLabel - Output pin label to read. Defaults to "Out".
@param AttributeName - Filter to a single attribute/property (e.g. "$Position", "$Density", "MyCustomAttr"). Empty = all attributes.
@param StartIndex - Element range start, inclusive, 0-based. Default 0.
@param EndIndex - Element range end, exclusive. -1 means all elements (Python slice convention). Default -1.
@return JSON string with the data view contents
```

<a id="sym-335021"></a>

## UPCGToolset::AddCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 346 · prototype

```
FString UPCGToolset::AddCommentBox(UPCGGraph * Graph,const TArray<UPCGNode * > & Nodes,const FString & Comment,FLinearColor Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0335.md#sym-334778)

Комментарий исходника

```
Adds a comment box around the given nodes. 
 Note: If the bounding box of the nodes include other nodes, they will be included in the comment.

@param Graph - Graph to add comment to.
@param Nodes - The list of nodes to include in the comment box.
@param Comment - The comment to put on the comment box.
@param Color - The color of the comment box. Defaults to White
@return The unique id of the comment node. (Can be used to edit/remove the comment)
```

<a id="sym-335022"></a>

## UPCGToolset::UpdateCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 360 · prototype

```
bool UPCGToolset::UpdateCommentBox(UPCGGraph * Graph,const FString & CommentId,const TArray<UPCGNode * > & Nodes,const FString & Comment=FString (),FLinearColor Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0335.md#sym-334781)

Комментарий исходника

```
Updates an existing comment box with new nodes and value. 
 Note: If the bounding box of the nodes include other nodes, they will be included in the comment.

@param Graph - Graph to add comment to.
@param CommentId - The unique id of the comment to update.
@param Nodes - The list of nodes to include in the comment box. If empty, the box will keep its current dimensions.
@param Comment - The new comment to put on the comment box. If empty, will keep the same text as it was. Default is empty.
@param Color - The color of the comment box. Defaults to White
@return boolean representing success/failed
```

<a id="sym-335023"></a>

## UPCGToolset::RemoveCommentBox

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 375 · prototype

```
bool UPCGToolset::RemoveCommentBox(UPCGGraph * Graph,const FString & CommentId)
```

[Разбор связанной реализации](symbols-0335.md#sym-334785)

Комментарий исходника

```
Removes a comment box from the graph. Does not affect the nodes it contains.

@param Graph - Graph to remove the comment from.
@param CommentId - The unique id of the comment to remove.
@return boolean representing success/failed
```

<a id="sym-335024"></a>

## UPCGToolset::DrawSpline

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolset.h, строка 386 · prototype

```
UToolCallAsyncResultVoid * UPCGToolset::DrawSpline(const FString & ActorLabel,const FString & ActorTag,bool bRedraw,bool bClosedSpline)
```

[Разбор связанной реализации](symbols-0335.md#sym-334791)

Комментарий исходника

```
Triggers the user to draw a spline in the viewport to be used later in the world building. Waits for the user to be done. 

@param ActorLabel - The label of the actor created or if bRedraw, the label of the actor to redraw the spline
@param ActorTag - Tag assigned to the actor
@param bRedraw - false: creates a new actor with the spline. true: find an actor with the label, and replaces its spline.
@param bClosedSpline - true: closed spline (region) false: path.
```

<a id="sym-335025"></a>

## UPCGExecuteGraphInstanceAsyncResult::SetValue

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetCustomTypes.h, строка 185 · function

```
bool UPCGExecuteGraphInstanceAsyncResult::SetValue(TArray<FPCGNodeExecutionMessage> && InValue)
```

AST · строки 185–188

```
187 Возвращает MaybeBroadcastSuccessfulCompletion(MoveTemp(InValue), Value)
```

<a id="sym-335026"></a>

## PCGToolsetLibrary::Json::ParseJson

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 16 · prototype

```
TSharedPtr<FJsonObject> PCGToolsetLibrary::Json::ParseJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0335.md#sym-334796)

<a id="sym-335027"></a>

## PCGToolsetLibrary::Json::ToJsonString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 17 · prototype

```
FString PCGToolsetLibrary::Json::ToJsonString(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-0335.md#sym-334797)

<a id="sym-335028"></a>

## PCGToolsetLibrary::Json::ToJsonString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 18 · prototype

```
FString PCGToolsetLibrary::Json::ToJsonString(const TArray<TSharedPtr<FJsonValue>> & JsonArray)
```

[Разбор связанной реализации](symbols-0335.md#sym-334798)

<a id="sym-335029"></a>

## PCGToolsetLibrary::Graph::BuildFilteredBag

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 24 · prototype

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::BuildFilteredBag(const FInstancedPropertyBag & SourceBag)
```

[Разбор связанной реализации](symbols-0335.md#sym-334800)

Комментарий исходника

```
Clones SourceBag, excluding internal PCG params (see Constants::PrimitiveInternalParamNames).
```

<a id="sym-335030"></a>

## PCGToolsetLibrary::Graph::EnablePropertyOverrides

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 27 · prototype

```
void PCGToolsetLibrary::Graph::EnablePropertyOverrides(UPCGGraphInstance * GraphInstance,const TSharedPtr<FJsonObject> & JsonKeys)
```

[Разбор связанной реализации](symbols-0335.md#sym-334801)

Комментарий исходника

```
Marks each top-level key in JsonKeys as an override on the graph instance's parameter bag.
```

<a id="sym-335031"></a>

## PCGToolsetLibrary::Graph::IsPrimitiveInternalParam

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 30 · prototype

```
bool PCGToolsetLibrary::Graph::IsPrimitiveInternalParam(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0335.md#sym-334802)

Комментарий исходника

```
True for PCG-internal params that should never be shown or edited by the LLM.
```

<a id="sym-335032"></a>

## PCGToolsetLibrary::Graph::RaiseScopedErrors

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 33 · prototype

```
void PCGToolsetLibrary::Graph::RaiseScopedErrors(const PCGUtils::FScopedCall & ScopedCall)
```

[Разбор связанной реализации](symbols-0335.md#sym-334803)

Комментарий исходника

```
Re-raises captured errors/warnings from a scoped call as script errors to the tool caller.
```

<a id="sym-335033"></a>

## PCGToolsetLibrary::Graph::VerbosityToString

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 36 · prototype

```
FString PCGToolsetLibrary::Graph::VerbosityToString(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0335.md#sym-334804)

Комментарий исходника

```
Maps a log verbosity to the short severity label used in FPCGNodeExecutionMessage.
```

<a id="sym-335034"></a>

## PCGToolsetLibrary::Graph::GetGraphParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 39 · prototype

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::GetGraphParams(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334805)

Комментарий исходника

```
Returns Graph's user-parameters bag, minus internal params.
```

<a id="sym-335035"></a>

## PCGToolsetLibrary::Graph::GetSubgraphNodeParamOverrides

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 42 · prototype

```
FInstancedPropertyBag PCGToolsetLibrary::Graph::GetSubgraphNodeParamOverrides(const UPCGSubgraphSettings * SubgraphSettings,const UPCGGraph * Subgraph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334806)

Комментарий исходника

```
Returns only the params the subgraph node overrides from its graph defaults.
```

<a id="sym-335036"></a>

## PCGToolsetLibrary::Graph::SetGraphInstanceParams

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 45 · prototype

```
bool PCGToolsetLibrary::Graph::SetGraphInstanceParams(UPCGGraphInstance * GraphInstance,const FString & JsonParams)
```

[Разбор связанной реализации](symbols-0335.md#sym-334807)

Комментарий исходника

```
Applies JSON param values to the graph instance's overrides bag and marks each as overridden.
```

<a id="sym-335037"></a>

## PCGToolsetLibrary::Graph::GetGraphNodesInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 48 · prototype

```
TArray<FPCGNodeInfo> PCGToolsetLibrary::Graph::GetGraphNodesInfo(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334809)

Комментарий исходника

```
Returns FPCGNodeInfo for every node in Graph (including the synthetic input/output nodes).
```

<a id="sym-335038"></a>

## PCGToolsetLibrary::Graph::GetNodePropertiesFromSettings

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 51 · prototype

```
TArray<FProperty * > PCGToolsetLibrary::Graph::GetNodePropertiesFromSettings(TSubclassOf<UPCGSettings> InSettingsClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334810)

Комментарий исходника

```
Returns the editable, LLM-visible FPropertys defined on InSettingsClass (stops at UPCGSettings).
```

<a id="sym-335039"></a>

## PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 54 · prototype

```
const TMap<FName,UPCGSettings * > & PCGToolsetLibrary::Graph::GetNodeNameToSettingsMap()
```

[Разбор связанной реализации](symbols-0335.md#sym-334811)

Комментарий исходника

```
Returns the cached "display title -> default settings" lookup for every exposed PCG settings subclass.
```

<a id="sym-335040"></a>

## PCGToolsetLibrary::Graph::GetNodeInfo

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 57 · prototype

```
FPCGNodeInfo PCGToolsetLibrary::Graph::GetNodeInfo(const UPCGNode * Node)
```

[Разбор связанной реализации](symbols-0335.md#sym-334808)

Комментарий исходника

```
Returns the display-ready info (name, position, type, overrides) for a single node.
```

<a id="sym-335041"></a>

## PCGToolsetLibrary::Graph::GetNodePinsSchema

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 60 · prototype

```
TArray<FPCGPinInfo> PCGToolsetLibrary::Graph::GetNodePinsSchema(const TArray<FPCGPinProperties> & PinProperties)
```

[Разбор связанной реализации](symbols-0335.md#sym-334812)

Комментарий исходника

```
Converts PCG pin properties into FPCGPinInfo records for schema output.
```

<a id="sym-335042"></a>

## PCGToolsetLibrary::Graph::GetGraphEdges

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 63 · prototype

```
TArray<FPCGEdgeInfo> PCGToolsetLibrary::Graph::GetGraphEdges(const UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0335.md#sym-334814)

Комментарий исходника

```
Returns every edge in Graph as FPCGEdgeInfo (src/dest node + pin labels).
```

<a id="sym-335043"></a>

## PCGToolsetLibrary::Graph::GetRealDefaultObject

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 66 · prototype

```
UPCGSettings * PCGToolsetLibrary::Graph::GetRealDefaultObject(UClass * PCGSettingClass)
```

[Разбор связанной реализации](symbols-0335.md#sym-334816)

Комментарий исходника

```
Returns a cached fresh instance of PCGSettingClass (avoids stale CDO defaults).
```

<a id="sym-335044"></a>

## PCGToolsetLibrary::Graph::__anonb124dccb0102

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 69 · function

```
PCGToolsetLibrary::Graph::__anonb124dccb0102(const FString&)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Возвращает true
```

<a id="sym-335045"></a>

## PCGToolsetLibrary::Graph::FindGraphPaths

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 69 · prototype

```
TArray<FString> PCGToolsetLibrary::Graph::FindGraphPaths(const TSet<FName> & PackagePaths,TFunctionRef<bool (const FString &)> PathPredicate=[](const FString &){})
```

[Разбор связанной реализации](symbols-0335.md#sym-334820)

Комментарий исходника

```
Finds PCG graph assets in the given package paths, optionally filtered by a path-substring predicate.
```

<a id="sym-335046"></a>

## PCGToolsetLibrary::Constants::GetSubgraphDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 109 · prototype

```
TSet<FName> PCGToolsetLibrary::Constants::GetSubgraphDirectories()
```

[Разбор связанной реализации](symbols-0335.md#sym-334817)

Комментарий исходника

```
Helpers to get directory settings
```

<a id="sym-335047"></a>

## PCGToolsetLibrary::Constants::GetExamplesDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 110 · prototype

```
TSet<FName> PCGToolsetLibrary::Constants::GetExamplesDirectories()
```

[Разбор связанной реализации](symbols-0335.md#sym-334818)

<a id="sym-335048"></a>

## PCGToolsetLibrary::Constants::GetInstantGraphDirectories

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetLibraryCore.h, строка 111 · prototype

```
TSet<FName> PCGToolsetLibrary::Constants::GetInstantGraphDirectories()
```

[Разбор связанной реализации](symbols-0335.md#sym-334819)

<a id="sym-335049"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-335050"></a>

## FPCGToolsetModule::StartupModule

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetModule.h, строка 18 · prototype

```
void FPCGToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334822)

<a id="sym-335051"></a>

## FPCGToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetModule.h, строка 19 · prototype

```
void FPCGToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0335.md#sym-334823)

<a id="sym-335052"></a>

## UPCGToolsetSettings::UPCGToolsetSettings

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetSettings.h, строка 18 · prototype

```
UPCGToolsetSettings::UPCGToolsetSettings()
```

[Разбор связанной реализации](symbols-0335.md#sym-334824)

<a id="sym-335053"></a>

## UPCGToolsetSettings::GetCategoryName

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetSettings.h, строка 42 · prototype

```
FName UPCGToolsetSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334825)

Комментарий исходника

```
UDeveloperSettings interface
```

<a id="sym-335054"></a>

## UPCGToolsetSettings::GetSectionText

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetSettings.h, строка 44 · prototype

```
FText UPCGToolsetSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334826)

<a id="sym-335055"></a>

## UPCGToolsetSettings::GetSectionDescription

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetSettings.h, строка 45 · prototype

```
FText UPCGToolsetSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0335.md#sym-334827)

<a id="sym-335056"></a>

## UPCGGraphGenerationSkill::GeneratePrompt_Implementation

Plugins/Experimental/Toolsets/PCGToolset/Source/PCGToolset/Public/PCGToolsetSkills.h, строка 16 · function

```
FString UPCGGraphGenerationSkill::GeneratePrompt_Implementation(const FString & InitialInstructions) const
```

AST · строки 16–30

```
18 Объявляет — FString CustomInstructions = InitialInstructions;
19 Вызывает CustomInstructions.ReplaceInline(TEXT("{Subgraphs}"), *FString::Join(UPCGToolset::ListAvailableSubgraphs(), TEXT(", ")))
21 Вызывает CustomInstructions.ReplaceInline(TEXT("{Nodes}"), *FString::Join(UPCGToolset::ListNativeNodes(true), TEXT(", ")))
23 Вызывает CustomInstructions.ReplaceInline(TEXT("{Examples}"), *FString::Join(PCGToolsetLibrary::Graph::FindGraphPaths( PCGToolsetLibrary::Constants::GetExamplesDirectories()), TEXT(", ")))
26 Вызывает CustomInstructions.ReplaceInline(TEXT("{Instant Graphs}"), *FString::Join(PCGToolsetLibrary::Graph::FindGraphPaths( PCGToolsetLibrary::Constants::GetInstantGraphDirectories()), TEXT(", ")))
29 Возвращает CustomInstructions
```

<a id="sym-335057"></a>

## FPhysicsToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.cpp, строка 12 · function

```
void FPhysicsToolsetsModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UToolsetRegistry::RegisterToolsetClass(UPhysicsAssetToolset::StaticClass())
```

<a id="sym-335058"></a>

## FPhysicsToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.cpp, строка 17 · function

```
void FPhysicsToolsetsModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает UToolsetRegistry::UnregisterToolsetClass(UPhysicsAssetToolset::StaticClass())
```

<a id="sym-335059"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FPhysicsToolsetsModule,PhysicsToolsets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-335060"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogPhysicsToolsets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-335061"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysicsToolsets,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-335062"></a>

## FPhysicsToolsetsModule::StartupModule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.h, строка 13 · prototype

```
void FPhysicsToolsetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335057)

<a id="sym-335063"></a>

## FPhysicsToolsetsModule::ShutdownModule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Module.h, строка 14 · prototype

```
void FPhysicsToolsetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335058)

<a id="sym-335064"></a>

## __anona015df540111::ToAngularMotion

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 29 · function

```
EAngularConstraintMotion __anona015df540111::ToAngularMotion(EConstraintMotion Motion)
```

AST · строки 29–37

```
31 Выбор ветви — switch (Motion)
33   Ветка EConstraintMotion::Limited
33     Возвращает ACM_Limited
34   Ветка EConstraintMotion::Locked
34     Возвращает ACM_Locked
35   Ветка default
35     Возвращает ACM_Free
```

<a id="sym-335065"></a>

## __anona015df540111::FromAngularMotion

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 39 · function

```
EConstraintMotion __anona015df540111::FromAngularMotion(EAngularConstraintMotion Motion)
```

AST · строки 39–47

```
41 Выбор ветви — switch (Motion)
43   Ветка ACM_Limited
43     Возвращает EConstraintMotion::Limited
44   Ветка ACM_Locked
44     Возвращает EConstraintMotion::Locked
45   Ветка default
45     Возвращает EConstraintMotion::Free
```

<a id="sym-335066"></a>

## UPhysicsAssetToolset::CreateFromMesh

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 54 · function

```
UPhysicsAsset * UPhysicsAssetToolset::CreateFromMesh(const FString & MeshPath,bool bAssignToMesh)
```

AST · строки 54–103

```
57 Если (MeshPath.IsEmpty())
59   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("MeshPath cannot be empty."))
60   Возвращает nullptr
63 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>( StaticLoadObject(USkeletalMesh::StaticClass(), nullptr, *MeshPath));
65 Если (!Mesh)
67   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No skeletal mesh found at '%s'."), *MeshPath))
69   Возвращает nullptr
72 Объявляет — const FString PackageDir = FPackageName::GetLongPackagePath(MeshPath);
73 Объявляет — const FString AssetName = FPackageName::GetShortName(MeshPath) + TEXT("_PhysicsAsset");
74 Объявляет — const FString NewPackagePath = PackageDir / AssetName;
76 Объявляет — UPackage* NewPackage = CreatePackage(*NewPackagePath);
77 Если (!NewPackage)
79   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to create package at '%s'."), *NewPackagePath))
81   Возвращает nullptr
84 Объявляет — UPhysicsAsset* PhysicsAsset = NewObject<UPhysicsAsset>( NewPackage, FName(*AssetName), RF_Public | RF_Standalone | RF_Transactional);
87 Объявляет — FPhysAssetCreateParams Params;
88 Объявляет — FText ErrorMessage;
89 Объявляет — const bool bSuccess = FPhysicsAssetUtils::CreateFromSkeletalMesh( PhysicsAsset, Mesh, Params, ErrorMessage, bAssignToMesh, /*bShowProgress=*/false);
92 Если (!bSuccess)
94   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Failed to create physics asset for '%s': %s"), *MeshPath, *ErrorMessage.ToString()))
97   Возвращает nullptr
100 Вызывает FAssetRegistryModule::AssetCreated(PhysicsAsset)
101 Вызывает PhysicsAsset->MarkPackageDirty()
102 Возвращает PhysicsAsset
```

<a id="sym-335067"></a>

## UPhysicsAssetToolset::GetBodyNames

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 105 · function

```
TArray<FString> UPhysicsAssetToolset::GetBodyNames(UPhysicsAsset * PhysicsAsset)
```

AST · строки 105–123

```
107 Если (!PhysicsAsset)
109   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
110   Возвращает {}
113 Объявляет — TArray<FString> Names;
114 Вызывает Names.Reserve(PhysicsAsset->SkeletalBodySetups.Num())
115 Перебор — for (const TObjectPtr<USkeletalBodySetup>& Body : PhysicsAsset->SkeletalBodySetups)
117   Если (Body)
119     Вызывает Names.Add(Body->BoneName.ToString())
122 Возвращает Names
```

<a id="sym-335068"></a>

## UPhysicsAssetToolset::GetBodyShapes

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 125 · function

```
TArray<FPhysicsShapeInfo> UPhysicsAssetToolset::GetBodyShapes(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 125–177

```
128 Если (!PhysicsAsset)
130   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
131   Возвращает {}
134 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
135 Если (!Body)
137   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
139   Возвращает {}
142 Объявляет — TArray<FPhysicsShapeInfo> Shapes;
144 Перебор — for (const FKSphereElem& Elem : Body->AggGeom.SphereElems)
146   Объявляет — FPhysicsShapeInfo& Info = Shapes.AddDefaulted_GetRef();
147   Записывает в Info.ShapeName значение Elem.GetName().ToString()
148   Записывает в Info.ShapeType значение EPhysicsShapeType::Sphere
149   Записывает в Info.Center значение Elem.Center
150   Записывает в Info.Radius значение Elem.Radius
153 Перебор — for (const FKSphylElem& Elem : Body->AggGeom.SphylElems)
155   Объявляет — FPhysicsShapeInfo& Info = Shapes.AddDefaulted_GetRef();
156   Записывает в Info.ShapeName значение Elem.GetName().ToString()
157   Записывает в Info.ShapeType значение EPhysicsShapeType::Capsule
158   Записывает в Info.Center значение Elem.Center
159   Записывает в Info.Rotation значение Elem.Rotation
160   Записывает в Info.Radius значение Elem.Radius
161   Записывает в Info.Length значение Elem.Length
164 Перебор — for (const FKBoxElem& Elem : Body->AggGeom.BoxElems)
166   Объявляет — FPhysicsShapeInfo& Info = Shapes.AddDefaulted_GetRef();
167   Записывает в Info.ShapeName значение Elem.GetName().ToString()
168   Записывает в Info.ShapeType значение EPhysicsShapeType::Box
169   Записывает в Info.Center значение Elem.Center
170   Записывает в Info.Rotation значение Elem.Rotation
171   Записывает в Info.ExtentX значение Elem.X
172   Записывает в Info.ExtentY значение Elem.Y
173   Записывает в Info.ExtentZ значение Elem.Z
176 Возвращает Shapes
```

<a id="sym-335069"></a>

## UPhysicsAssetToolset::SetSphere

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 179 · function

```
void UPhysicsAssetToolset::SetSphere(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,float Radius)
```

AST · строки 179–199

```
183 Объявляет — USkeletalBodySetup* Body = FindBodyForShape(PhysicsAsset, BoneName, ShapeName);
184 Если (!Body)
184   Завершает вызов без значения
185 Если (Radius <= 0.f)
187   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Radius must be greater than zero."))
188   Завершает вызов без значения
191 Объявляет — const FName Name = BeginShapeEdit(PhysicsAsset, Body, ShapeName);
193 Объявляет — FKSphereElem& NewElem = Body->AggGeom.SphereElems.AddDefaulted_GetRef();
194 Вызывает NewElem.SetName(Name)
195 Записывает в NewElem.Center значение Center
196 Записывает в NewElem.Radius значение Radius
198 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335070"></a>

## UPhysicsAssetToolset::SetCapsule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 201 · function

```
void UPhysicsAssetToolset::SetCapsule(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,const FRotator & Rotation,float Radius,float Length)
```

AST · строки 201–229

```
206 Объявляет — USkeletalBodySetup* Body = FindBodyForShape(PhysicsAsset, BoneName, ShapeName);
207 Если (!Body)
207   Завершает вызов без значения
208 Если (Radius <= 0.f)
210   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Radius must be greater than zero."))
211   Завершает вызов без значения
213 Если (Length < 0.f)
215   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Length must be non-negative."))
216   Завершает вызов без значения
219 Объявляет — const FName Name = BeginShapeEdit(PhysicsAsset, Body, ShapeName);
221 Объявляет — FKSphylElem& NewElem = Body->AggGeom.SphylElems.AddDefaulted_GetRef();
222 Вызывает NewElem.SetName(Name)
223 Записывает в NewElem.Center значение Center
224 Записывает в NewElem.Rotation значение Rotation
225 Записывает в NewElem.Radius значение Radius
226 Записывает в NewElem.Length значение Length
228 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335071"></a>

## UPhysicsAssetToolset::SetBox

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 231 · function

```
void UPhysicsAssetToolset::SetBox(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,const FRotator & Rotation,float ExtentX,float ExtentY,float ExtentZ)
```

AST · строки 231–256

```
236 Объявляет — USkeletalBodySetup* Body = FindBodyForShape(PhysicsAsset, BoneName, ShapeName);
237 Если (!Body)
237   Завершает вызов без значения
238 Если (ExtentX <= 0.f || ExtentY <= 0.f || ExtentZ <= 0.f)
240   Вызывает UKismetSystemLibrary::RaiseScriptError( TEXT("ExtentX, ExtentY, and ExtentZ must all be greater than zero."))
242   Завершает вызов без значения
245 Объявляет — const FName Name = BeginShapeEdit(PhysicsAsset, Body, ShapeName);
247 Объявляет — FKBoxElem& NewElem = Body->AggGeom.BoxElems.AddDefaulted_GetRef();
248 Вызывает NewElem.SetName(Name)
249 Записывает в NewElem.Center значение Center
250 Записывает в NewElem.Rotation значение Rotation
251 Записывает в NewElem.X значение ExtentX
252 Записывает в NewElem.Y значение ExtentY
253 Записывает в NewElem.Z значение ExtentZ
255 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335072"></a>

## UPhysicsAssetToolset::RemoveShape

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 258 · function

```
void UPhysicsAssetToolset::RemoveShape(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName)
```

AST · строки 258–288

```
261 Объявляет — USkeletalBodySetup* Body = FindBodyForShape(PhysicsAsset, BoneName, ShapeName);
262 Если (!Body)
262   Завершает вызов без значения
264 Объявляет — const int32 Before = Body->AggGeom.SphereElems.Num() + Body->AggGeom.SphylElems.Num() + Body->AggGeom.BoxElems.Num();
269 Объявляет — const FName Name(*ShapeName);
270 Вызывает PhysicsAsset->Modify()
271 Вызывает Body->Modify()
272 Вызывает RemoveShapeByName(Body, Name)
274 Объявляет — const int32 After = Body->AggGeom.SphereElems.Num() + Body->AggGeom.SphylElems.Num() + Body->AggGeom.BoxElems.Num();
279 Если (Before == After)
281   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf( TEXT("No shape named '%s' found on body '%s'."), *ShapeName, *BoneName))
284   Завершает вызов без значения
287 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335073"></a>

## UPhysicsAssetToolset::AddBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 294 · function

```
void UPhysicsAssetToolset::AddBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 294–320

```
296 Если (!PhysicsAsset)
298   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
299   Завершает вызов без значения
301 Если (BoneName.IsEmpty())
303   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("BoneName cannot be empty."))
304   Завершает вызов без значения
306 Если (FindBody(PhysicsAsset, BoneName))
308   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("A body for bone '%s' already exists."), *BoneName))
310   Завершает вызов без значения
313 Вызывает PhysicsAsset->Modify()
315 Объявляет — USkeletalBodySetup* NewBody = NewObject<USkeletalBodySetup>(PhysicsAsset);
316 Записывает в NewBody->BoneName значение FName(*BoneName)
317 Вызывает PhysicsAsset->SkeletalBodySetups.Add(NewBody)
319 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335074"></a>

## UPhysicsAssetToolset::RemoveBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 322 · function

```
void UPhysicsAssetToolset::RemoveBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 322–354

```
324 Если (!PhysicsAsset)
326   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
327   Завершает вызов без значения
330 Объявляет — const int32 BodyIndex = PhysicsAsset->FindBodyIndex(FName(*BoneName));
331 Если (BodyIndex == INDEX_NONE)
333   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
335   Завершает вызов без значения
338 Вызывает PhysicsAsset->Modify()
341 Объявляет — TArray<int32> ConstraintIndices;
342 Вызывает PhysicsAsset->BodyFindConstraints(BodyIndex, ConstraintIndices)
343 Вызывает ConstraintIndices.Sort([](int32 A, int32 B) { return A > B; })
344 Перебор — for (const int32 Idx : ConstraintIndices)
346   Вызывает PhysicsAsset->ConstraintSetup[Idx]->Modify()
347   Вызывает PhysicsAsset->ConstraintSetup.RemoveAt(Idx)
350 Вызывает PhysicsAsset->SkeletalBodySetups[BodyIndex]->Modify()
351 Вызывает PhysicsAsset->SkeletalBodySetups.RemoveAt(BodyIndex)
353 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335075"></a>

## UPhysicsAssetToolset::RemoveBody::__anona015df540202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 343 · function

```
UPhysicsAssetToolset::RemoveBody::__anona015df540202(int32 A, int32 B)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — []
343 Возвращает A > B
```

<a id="sym-335076"></a>

## UPhysicsAssetToolset::GetBodyPhysicsMode

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 360 · function

```
EBodyPhysicsMode UPhysicsAssetToolset::GetBodyPhysicsMode(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 360–383

```
363 Если (!PhysicsAsset)
365   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
366   Возвращает EBodyPhysicsMode::Default
369 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
370 Если (!Body)
372   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
374   Возвращает EBodyPhysicsMode::Default
377 Выбор ветви — switch (Body->PhysicsType)
379   Ветка PhysType_Kinematic
379     Возвращает EBodyPhysicsMode::Kinematic
380   Ветка PhysType_Simulated
380     Возвращает EBodyPhysicsMode::Simulated
381   Ветка default
381     Возвращает EBodyPhysicsMode::Default
```

<a id="sym-335077"></a>

## UPhysicsAssetToolset::SetBodyPhysicsMode

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 385 · function

```
void UPhysicsAssetToolset::SetBodyPhysicsMode(UPhysicsAsset * PhysicsAsset,const FString & BoneName,EBodyPhysicsMode Mode)
```

AST · строки 385–413

```
388 Если (!PhysicsAsset)
390   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
391   Завершает вызов без значения
394 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
395 Если (!Body)
397   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
399   Завершает вызов без значения
402 Вызывает PhysicsAsset->Modify()
403 Вызывает Body->Modify()
405 Выбор ветви — switch (Mode)
407   Ветка EBodyPhysicsMode::Kinematic
407     Записывает в Body->PhysicsType значение PhysType_Kinematic
407     Выходит из ближайшего цикла или switch — break;
408   Ветка EBodyPhysicsMode::Simulated
408     Записывает в Body->PhysicsType значение PhysType_Simulated
408     Выходит из ближайшего цикла или switch — break;
409   Ветка default
409     Записывает в Body->PhysicsType значение PhysType_Default
409     Выходит из ближайшего цикла или switch — break;
412 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335078"></a>

## UPhysicsAssetToolset::GetBodyMassScale

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 415 · function

```
float UPhysicsAssetToolset::GetBodyMassScale(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 415–433

```
418 Если (!PhysicsAsset)
420   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
421   Возвращает -1.f
424 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
425 Если (!Body)
427   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
429   Возвращает -1.f
432 Возвращает Body->DefaultInstance.MassScale
```

<a id="sym-335079"></a>

## UPhysicsAssetToolset::SetBodyMassScale

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 435 · function

```
void UPhysicsAssetToolset::SetBodyMassScale(UPhysicsAsset * PhysicsAsset,const FString & BoneName,float MassScale)
```

AST · строки 435–462

```
438 Если (!PhysicsAsset)
440   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
441   Завершает вызов без значения
443 Если (MassScale <= 0.f)
445   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("MassScale must be greater than zero."))
446   Завершает вызов без значения
449 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
450 Если (!Body)
452   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
454   Завершает вызов без значения
457 Вызывает PhysicsAsset->Modify()
458 Вызывает Body->Modify()
459 Записывает в Body->DefaultInstance.MassScale значение MassScale
461 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335080"></a>

## UPhysicsAssetToolset::GetConstraints

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 468 · function

```
TArray<FPhysicsConstraintInfo> UPhysicsAssetToolset::GetConstraints(UPhysicsAsset * PhysicsAsset)
```

AST · строки 468–500

```
471 Если (!PhysicsAsset)
473   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
474   Возвращает {}
477 Объявляет — TArray<FPhysicsConstraintInfo> Result;
478 Вызывает Result.Reserve(PhysicsAsset->ConstraintSetup.Num())
480 Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& CT : PhysicsAsset->ConstraintSetup)
482   Если (!CT)
484     Переходит к следующей итерации — continue;
486   Объявляет — const FConstraintInstance& CI = CT->DefaultInstance;
488   Объявляет — FPhysicsConstraintInfo& Info = Result.AddDefaulted_GetRef();
489   Записывает в Info.Bone1Name значение CI.ConstraintBone1.ToString()
490   Записывает в Info.Bone2Name значение CI.ConstraintBone2.ToString()
491   Записывает в Info.Swing1Motion значение FromAngularMotion(CI.GetAngularSwing1Motion())
492   Записывает в Info.Swing1LimitDegrees значение CI.GetAngularSwing1Limit()
493   Записывает в Info.Swing2Motion значение FromAngularMotion(CI.GetAngularSwing2Motion())
494   Записывает в Info.Swing2LimitDegrees значение CI.GetAngularSwing2Limit()
495   Записывает в Info.TwistMotion значение FromAngularMotion(CI.GetAngularTwistMotion())
496   Записывает в Info.TwistLimitDegrees значение CI.GetAngularTwistLimit()
499 Возвращает Result
```

<a id="sym-335081"></a>

## UPhysicsAssetToolset::AddConstraint

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 502 · function

```
void UPhysicsAssetToolset::AddConstraint(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

AST · строки 502–544

```
505 Если (!PhysicsAsset)
507   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
508   Завершает вызов без значения
510 Если (Bone1Name.IsEmpty() || Bone2Name.IsEmpty())
512   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Bone names cannot be empty."))
513   Завершает вызов без значения
515 Если (!FindBody(PhysicsAsset, Bone1Name))
517   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *Bone1Name))
519   Завершает вызов без значения
521 Если (!FindBody(PhysicsAsset, Bone2Name))
523   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *Bone2Name))
525   Завершает вызов без значения
527 Если (FindConstraintTemplate(PhysicsAsset, Bone1Name, Bone2Name))
529   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf( TEXT("A constraint between '%s' and '%s' already exists."), *Bone1Name, *Bone2Name))
533   Завершает вызов без значения
536 Вызывает PhysicsAsset->Modify()
538 Объявляет — UPhysicsConstraintTemplate* CT = NewObject<UPhysicsConstraintTemplate>(PhysicsAsset);
539 Записывает в CT->DefaultInstance.ConstraintBone1 значение FName(*Bone1Name)
540 Записывает в CT->DefaultInstance.ConstraintBone2 значение FName(*Bone2Name)
541 Вызывает PhysicsAsset->ConstraintSetup.Add(CT)
543 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335082"></a>

## UPhysicsAssetToolset::SetConstraintLimits

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 546 · function

```
void UPhysicsAssetToolset::SetConstraintLimits(UPhysicsAsset * PhysicsAsset,FPhysicsConstraintInfo Info)
```

AST · строки 546–575

```
549 Если (!PhysicsAsset)
551   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
552   Завершает вызов без значения
555 Объявляет — UPhysicsConstraintTemplate* CT = FindConstraintTemplate(PhysicsAsset, Info.Bone1Name, Info.Bone2Name);
557 Если (!CT)
559   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf( TEXT("No constraint found between '%s' and '%s'."), *Info.Bone1Name, *Info.Bone2Name))
563   Завершает вызов без значения
566 Вызывает PhysicsAsset->Modify()
567 Вызывает CT->Modify()
569 Объявляет — FConstraintInstance& CI = CT->DefaultInstance;
570 Вызывает CI.SetAngularSwing1Limit(ToAngularMotion(Info.Swing1Motion), Info.Swing1LimitDegrees)
571 Вызывает CI.SetAngularSwing2Limit(ToAngularMotion(Info.Swing2Motion), Info.Swing2LimitDegrees)
572 Вызывает CI.SetAngularTwistLimit(ToAngularMotion(Info.TwistMotion), Info.TwistLimitDegrees)
574 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335083"></a>

## UPhysicsAssetToolset::RemoveConstraint

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 577 · function

```
void UPhysicsAssetToolset::RemoveConstraint(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

AST · строки 577–608

```
580 Если (!PhysicsAsset)
582   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
583   Завершает вызов без значения
586 Объявляет — const FName Name1(*Bone1Name);
587 Объявляет — const FName Name2(*Bone2Name);
589 Объявляет — int32 Index = PhysicsAsset->FindConstraintIndex(Name1, Name2);
590 Если (Index == INDEX_NONE)
592   Записывает в Index значение PhysicsAsset->FindConstraintIndex(Name2, Name1)
594 Если (Index == INDEX_NONE)
596   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf( TEXT("No constraint found between '%s' and '%s'."), *Bone1Name, *Bone2Name))
600   Завершает вызов без значения
603 Вызывает PhysicsAsset->Modify()
604 Вызывает PhysicsAsset->ConstraintSetup[Index]->Modify()
605 Вызывает PhysicsAsset->ConstraintSetup.RemoveAt(Index)
607 Вызывает NotifyAssetChanged(PhysicsAsset)
```

<a id="sym-335084"></a>

## UPhysicsAssetToolset::FindBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 614 · function

```
USkeletalBodySetup * UPhysicsAssetToolset::FindBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

AST · строки 614–623

```
617 Объявляет — const int32 Index = PhysicsAsset->FindBodyIndex(FName(*BoneName));
618 Если (Index == INDEX_NONE)
620   Возвращает nullptr
622 Возвращает PhysicsAsset->SkeletalBodySetups[Index]
```

<a id="sym-335085"></a>

## UPhysicsAssetToolset::FindBodyForShape

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 625 · function

```
USkeletalBodySetup * UPhysicsAssetToolset::FindBodyForShape(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName)
```

AST · строки 625–646

```
628 Если (!PhysicsAsset)
630   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("PhysicsAsset is null."))
631   Возвращает nullptr
633 Если (ShapeName.IsEmpty())
635   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("ShapeName cannot be empty."))
636   Возвращает nullptr
638 Объявляет — USkeletalBodySetup* Body = FindBody(PhysicsAsset, BoneName);
639 Если (!Body)
641   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("No body found for bone '%s'."), *BoneName))
643   Возвращает nullptr
645 Возвращает Body
```

<a id="sym-335086"></a>

## UPhysicsAssetToolset::BeginShapeEdit

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 648 · function

```
FName UPhysicsAssetToolset::BeginShapeEdit(UPhysicsAsset * PhysicsAsset,USkeletalBodySetup * Body,const FString & ShapeName)
```

AST · строки 648–656

```
651 Объявляет — const FName Name(*ShapeName);
652 Вызывает PhysicsAsset->Modify()
653 Вызывает Body->Modify()
654 Вызывает RemoveShapeByName(Body, Name)
655 Возвращает Name
```

<a id="sym-335087"></a>

## UPhysicsAssetToolset::RemoveShapeByName

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 658 · function

```
void UPhysicsAssetToolset::RemoveShapeByName(USkeletalBodySetup * Body,const FName & Name)
```

AST · строки 658–666

```
660 Вызывает Body->AggGeom.SphereElems.RemoveAll( [&Name](const FKSphereElem& E) { return E.GetName() == Name; })
662 Вызывает Body->AggGeom.SphylElems.RemoveAll( [&Name](const FKSphylElem& E) { return E.GetName() == Name; })
664 Вызывает Body->AggGeom.BoxElems.RemoveAll( [&Name](const FKBoxElem& E) { return E.GetName() == Name; })
```

<a id="sym-335088"></a>

## UPhysicsAssetToolset::RemoveShapeByName::__anona015df540302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 661 · function

```
UPhysicsAssetToolset::RemoveShapeByName::__anona015df540302(const FKSphereElem& E)
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [&Name]
661 Возвращает E.GetName() == Name
```

<a id="sym-335089"></a>

## UPhysicsAssetToolset::RemoveShapeByName::__anona015df540402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 663 · function

```
UPhysicsAssetToolset::RemoveShapeByName::__anona015df540402(const FKSphylElem& E)
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — [&Name]
663 Возвращает E.GetName() == Name
```

<a id="sym-335090"></a>

## UPhysicsAssetToolset::RemoveShapeByName::__anona015df540502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 665 · function

```
UPhysicsAssetToolset::RemoveShapeByName::__anona015df540502(const FKBoxElem& E)
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [&Name]
665 Возвращает E.GetName() == Name
```

<a id="sym-335091"></a>

## UPhysicsAssetToolset::NotifyAssetChanged

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 668 · function

```
void UPhysicsAssetToolset::NotifyAssetChanged(UPhysicsAsset * PhysicsAsset)
```

AST · строки 668–677

```
670 Вызывает PhysicsAsset->UpdateBoundsBodiesArray()
671 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
672 Вызывает PhysicsAsset->MarkPackageDirty()
673 Ветка препроцессора — #if WITH_EDITOR
674   Вызывает PhysicsAsset->InvalidateAllPhysicsMeshes()
675   Вызывает PhysicsAsset->RefreshPhysicsAssetChange()
```

<a id="sym-335092"></a>

## UPhysicsAssetToolset::FindConstraintTemplate

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.cpp, строка 679 · function

```
UPhysicsConstraintTemplate * UPhysicsAssetToolset::FindConstraintTemplate(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

AST · строки 679–695

```
682 Объявляет — const FName Name1(*Bone1Name);
683 Объявляет — const FName Name2(*Bone2Name);
685 Объявляет — int32 Index = PhysicsAsset->FindConstraintIndex(Name1, Name2);
686 Если (Index == INDEX_NONE)
688   Записывает в Index значение PhysicsAsset->FindConstraintIndex(Name2, Name1)
690 Если (Index == INDEX_NONE)
692   Возвращает nullptr
694 Возвращает PhysicsAsset->ConstraintSetup[Index]
```

<a id="sym-335093"></a>

## UPhysicsAssetToolset::CreateFromMesh

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 158 · prototype

```
UPhysicsAsset * UPhysicsAssetToolset::CreateFromMesh(const FString & MeshPath,bool bAssignToMesh)
```

[Разбор связанной реализации](symbols-0336.md#sym-335066)

Комментарий исходника

```
Creates a physics asset from a skeletal mesh, auto-generating collision bodies for
each bone. The asset is placed in the same folder as the mesh with the suffix
"_PhysicsAsset".
@param MeshPath Content-browser path to the skeletal mesh, e.g. '/Game/Characters/SKM_Hero'.
@param bAssignToMesh If true, assigns the new physics asset to the mesh.
@return The newly created physics asset.
```

<a id="sym-335094"></a>

## UPhysicsAssetToolset::GetBodyNames

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 166 · prototype

```
TArray<FString> UPhysicsAssetToolset::GetBodyNames(UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0336.md#sym-335067)

Комментарий исходника

```
Returns the bone name for each rigid body in a physics asset.
@param PhysicsAsset The physics asset to query.
@return A list of bone names, one per body.
```

<a id="sym-335095"></a>

## UPhysicsAssetToolset::GetBodyShapes

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 175 · prototype

```
TArray<FPhysicsShapeInfo> UPhysicsAssetToolset::GetBodyShapes(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335068)

Комментарий исходника

```
Returns all collision shapes assigned to a body.
@param PhysicsAsset The physics asset to query.
@param BoneName The name of the bone whose body shapes to retrieve.
@return A list of shape descriptors. Raises a script error if no body exists for the bone.
```

<a id="sym-335096"></a>

## UPhysicsAssetToolset::SetSphere

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 188 · prototype

```
void UPhysicsAssetToolset::SetSphere(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,float Radius)
```

[Разбор связанной реализации](symbols-0336.md#sym-335069)

Комментарий исходника

```
Adds or replaces a sphere collision primitive on a body.
If any shape with the given name already exists on the body it is removed first.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param ShapeName A name that uniquely identifies this shape on the body.
@param Center Center of the sphere in bone-local space (cm).
@param Radius Radius of the sphere (cm). Must be greater than zero.
```

<a id="sym-335097"></a>

## UPhysicsAssetToolset::SetCapsule

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 206 · prototype

```
void UPhysicsAssetToolset::SetCapsule(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,const FRotator & Rotation,float Radius,float Length)
```

[Разбор связанной реализации](symbols-0336.md#sym-335070)

Комментарий исходника

```
Adds or replaces a capsule collision primitive on a body.
If any shape with the given name already exists on the body it is removed first.
The capsule's long axis is its local Z after applying Rotation.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param ShapeName A name that uniquely identifies this shape on the body.
@param Center Center of the capsule in bone-local space (cm).
@param Rotation Orientation of the capsule in bone-local space.
@param Radius Radius of the capsule end-caps (cm). Must be greater than zero.
@param Length Length of the cylindrical section (cm). Must be non-negative.
  Total capsule height = Length + 2 * Radius.
```

<a id="sym-335098"></a>

## UPhysicsAssetToolset::SetBox

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 224 · prototype

```
void UPhysicsAssetToolset::SetBox(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName,const FVector & Center,const FRotator & Rotation,float ExtentX,float ExtentY,float ExtentZ)
```

[Разбор связанной реализации](symbols-0336.md#sym-335071)

Комментарий исходника

```
Adds or replaces a box collision primitive on a body.
If any shape with the given name already exists on the body it is removed first.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param ShapeName A name that uniquely identifies this shape on the body.
@param Center Center of the box in bone-local space (cm).
@param Rotation Orientation of the box in bone-local space.
@param ExtentX Full extent along local X (cm). Must be greater than zero.
@param ExtentY Full extent along local Y (cm). Must be greater than zero.
@param ExtentZ Full extent along local Z (cm). Must be greater than zero.
```

<a id="sym-335099"></a>

## UPhysicsAssetToolset::RemoveShape

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 236 · prototype

```
void UPhysicsAssetToolset::RemoveShape(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335072)

Комментарий исходника

```
Removes a collision primitive from a body by name.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param ShapeName The name of the shape to remove.
```

<a id="sym-335100"></a>

## UPhysicsAssetToolset::AddBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 249 · prototype

```
void UPhysicsAssetToolset::AddBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335073)

Комментарий исходника

```
Adds a new empty body for the given bone.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone to add a body for.
```

<a id="sym-335101"></a>

## UPhysicsAssetToolset::RemoveBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 258 · prototype

```
void UPhysicsAssetToolset::RemoveBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335074)

Комментарий исходника

```
Removes the body for the given bone along with any constraints that reference it.
Raises a script error if PhysicsAsset is null or no body exists for BoneName.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to remove.
```

<a id="sym-335102"></a>

## UPhysicsAssetToolset::GetBodyPhysicsMode

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 270 · prototype

```
EBodyPhysicsMode UPhysicsAssetToolset::GetBodyPhysicsMode(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335076)

Комментарий исходника

```
Returns the physics simulation mode for the given body.
@param PhysicsAsset The physics asset to query.
@param BoneName The name of the bone whose body to query.
```

<a id="sym-335103"></a>

## UPhysicsAssetToolset::SetBodyPhysicsMode

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 280 · prototype

```
void UPhysicsAssetToolset::SetBodyPhysicsMode(UPhysicsAsset * PhysicsAsset,const FString & BoneName,EBodyPhysicsMode Mode)
```

[Разбор связанной реализации](symbols-0336.md#sym-335077)

Комментарий исходника

```
Sets the physics simulation mode for the given body.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param Mode The desired simulation mode.
```

<a id="sym-335104"></a>

## UPhysicsAssetToolset::GetBodyMassScale

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 289 · prototype

```
float UPhysicsAssetToolset::GetBodyMassScale(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335078)

Комментарий исходника

```
Returns the mass-scale multiplier for the given body.
@param PhysicsAsset The physics asset to query.
@param BoneName The name of the bone whose body to query.
```

<a id="sym-335105"></a>

## UPhysicsAssetToolset::SetBodyMassScale

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 298 · prototype

```
void UPhysicsAssetToolset::SetBodyMassScale(UPhysicsAsset * PhysicsAsset,const FString & BoneName,float MassScale)
```

[Разбор связанной реализации](symbols-0336.md#sym-335079)

Комментарий исходника

```
Sets the mass-scale multiplier for the given body.
@param PhysicsAsset The physics asset to modify.
@param BoneName The name of the bone whose body to modify.
@param MassScale Multiplier applied to the computed mass. Must be greater than zero.
```

<a id="sym-335106"></a>

## UPhysicsAssetToolset::GetConstraints

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 311 · prototype

```
TArray<FPhysicsConstraintInfo> UPhysicsAssetToolset::GetConstraints(UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0336.md#sym-335080)

Комментарий исходника

```
Returns all constraints in the physics asset with their current angular limits.
@param PhysicsAsset The physics asset to query.
@return A list of constraint descriptors.
```

<a id="sym-335107"></a>

## UPhysicsAssetToolset::AddConstraint

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 320 · prototype

```
void UPhysicsAssetToolset::AddConstraint(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

[Разбор связанной реализации](symbols-0336.md#sym-335081)

Комментарий исходника

```
Adds a new constraint between two bodies. Both bodies must already exist.
@param PhysicsAsset The physics asset to modify.
@param Bone1Name Name of the child bone.
@param Bone2Name Name of the parent bone.
```

<a id="sym-335108"></a>

## UPhysicsAssetToolset::SetConstraintLimits

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 329 · prototype

```
void UPhysicsAssetToolset::SetConstraintLimits(UPhysicsAsset * PhysicsAsset,FPhysicsConstraintInfo Info)
```

[Разбор связанной реализации](symbols-0336.md#sym-335082)

Комментарий исходника

```
Updates the angular limits for an existing constraint.
@param PhysicsAsset The physics asset to modify.
@param Info Constraint descriptor. Bone1Name and Bone2Name identify the constraint.
```

<a id="sym-335109"></a>

## UPhysicsAssetToolset::RemoveConstraint

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 338 · prototype

```
void UPhysicsAssetToolset::RemoveConstraint(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

[Разбор связанной реализации](symbols-0336.md#sym-335083)

Комментарий исходника

```
Removes the constraint between two bodies.
@param PhysicsAsset The physics asset to modify.
@param Bone1Name Name of the child bone.
@param Bone2Name Name of the parent bone.
```

<a id="sym-335110"></a>

## UPhysicsAssetToolset::FindBody

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 343 · prototype

```
USkeletalBodySetup * UPhysicsAssetToolset::FindBody(UPhysicsAsset * PhysicsAsset,const FString & BoneName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335084)

Комментарий исходника

```
Returns the body for BoneName, or nullptr if not found.
```

<a id="sym-335111"></a>

## UPhysicsAssetToolset::RemoveShapeByName

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 346 · prototype

```
void UPhysicsAssetToolset::RemoveShapeByName(USkeletalBodySetup * Body,const FName & Name)
```

[Разбор связанной реализации](symbols-0336.md#sym-335087)

Комментарий исходника

```
Removes all shapes named Name from Body across all primitive types.
```

<a id="sym-335112"></a>

## UPhysicsAssetToolset::FindBodyForShape

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 352 · prototype

```
USkeletalBodySetup * UPhysicsAssetToolset::FindBodyForShape(UPhysicsAsset * PhysicsAsset,const FString & BoneName,const FString & ShapeName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335085)

Комментарий исходника

```
Validates PhysicsAsset is non-null, ShapeName is non-empty, and a body exists for
BoneName. Raises a script error and returns nullptr on the first failed check.
```

<a id="sym-335113"></a>

## UPhysicsAssetToolset::BeginShapeEdit

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 359 · prototype

```
FName UPhysicsAssetToolset::BeginShapeEdit(UPhysicsAsset * PhysicsAsset,USkeletalBodySetup * Body,const FString & ShapeName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335086)

Комментарий исходника

```
Marks PhysicsAsset and Body dirty, removes any existing shape named ShapeName,
and returns the FName to assign to the new element.
```

<a id="sym-335114"></a>

## UPhysicsAssetToolset::NotifyAssetChanged

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 363 · prototype

```
void UPhysicsAssetToolset::NotifyAssetChanged(UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0336.md#sym-335091)

Комментарий исходника

```
Marks the asset dirty and triggers editor refresh.
```

<a id="sym-335115"></a>

## UPhysicsAssetToolset::FindConstraintTemplate

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/PhysicsAssetToolset.h, строка 369 · prototype

```
UPhysicsConstraintTemplate * UPhysicsAssetToolset::FindConstraintTemplate(UPhysicsAsset * PhysicsAsset,const FString & Bone1Name,const FString & Bone2Name)
```

[Разбор связанной реализации](symbols-0336.md#sym-335092)

Комментарий исходника

```
Returns the constraint template between the two bones, or nullptr if not found.
Tries both orderings of the bone names.
```

<a id="sym-335116"></a>

## SetUpInMemoryAsset

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 25 · function

```
void SetUpInMemoryAsset()
```

AST · строки 25–33

```
27 Записывает в PhysicsAsset значение NewObject<UPhysicsAsset>(GetTransientPackage())
28 Объявляет — USkeletalBodySetup* Body = NewObject<USkeletalBodySetup>(PhysicsAsset);
29 Записывает в Body->BoneName значение FName("TestBone")
30 Вызывает PhysicsAsset->SkeletalBodySetups.Add(Body)
31 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
32 Записывает в BoneName значение TEXT("TestBone")
```

<a id="sym-335117"></a>

## SetUpInMemoryAssetWithTwoBodies

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 36 · function

```
void SetUpInMemoryAssetWithTwoBodies()
```

AST · строки 36–44

```
38 Вызывает SetUpInMemoryAsset()
39 Объявляет — USkeletalBodySetup* Body2 = NewObject<USkeletalBodySetup>(PhysicsAsset);
40 Записывает в Body2->BoneName значение FName("TestBone2")
41 Вызывает PhysicsAsset->SkeletalBodySetups.Add(Body2)
42 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
43 Записывает в BoneName2 значение TEXT("TestBone2")
```

<a id="sym-335118"></a>

## TearDownInMemoryAsset

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 46 · function

```
void TearDownInMemoryAsset()
```

AST · строки 46–51

```
48 Записывает в PhysicsAsset значение nullptr
49 Вызывает BoneName.Empty()
50 Вызывает BoneName2.Empty()
```

<a id="sym-335119"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 53 · function

```
END_DEFINE_SPEC(FPhysicsAssetToolsetSpec)
```

Границы Ctags · строки 53–645

```
60 Вызывает Describe(TEXT("CreateFromMesh"), [this]() { It(TEXT("Returns null for an empty mesh path"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh(FString(), false); TestNull("Null for empty path", Result); }); It(TEXT("Returns null for an invalid mesh path"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Game/ZZZ_DoesNotExist/NonExistentMesh"), false); TestNull("Null for invalid path", Result); }); It(TEXT("Creates a physics asset from a valid skeletal mesh"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Engine/EditorMeshes/SkeletalMesh/DefaultSkeletalMesh"), false); if (TestNotNull("Asset created", Result)) { TestTrue("Has at least one body", UPhysicsAssetToolset::GetBodyNames(Result).Num() > 0); } }); })
90 Вызывает Describe(TEXT("GetBodyNames"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Returns the bone name of each body in the asset"), [this]() { const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestTrue("Contains TestBone", Names.Contains(BoneName)); TestEqual("Count matches body setups", Names.Num(), PhysicsAsset->SkeletalBodySetups.Num()); }); })
108 Вызывает Describe(TEXT("GetBodyShapes"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Returns an empty list for a body with no shapes"), [this]() { const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); TestEqual("Empty", Shapes.Num(), 0); }); It(TEXT("Returns an empty list for an unknown bone name"), [this]() { const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, TEXT("ZZZ_Unknown")); TestEqual("Empty on unknown bone", Shapes.Num(), 0); }); })
131 Вызывает Describe(TEXT("SetSphere"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Adds a sphere visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector(1.f, 2.f, 3.f), 10.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Sphere type", Shapes[0].ShapeType, EPhysicsShapeType::Sphere); TestEqual("Name", Shapes[0].ShapeName, FString(TEXT("s1"))); TestEqual("Radius", Shapes[0].Radius, 10.f); TestEqual("Center", Shapes[0].Center, FVector(1.f, 2.f, 3.f)); } }); It(TEXT("Replaces an existing sphere that has the same name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 25.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("Still one shape", Shapes.Num(), 1)) { TestEqual("Updated radius", Shapes[0].Radius, 25.f); } }); It(TEXT("Replaces a shape of a different type that has the same name"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, 5.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("Still one shape", Shapes.Num(), 1)) { TestEqual("Now a sphere", Shapes[0].ShapeType, EPhysicsShapeType::Sphere); } }); It(TEXT("Raises an error and adds nothing for zero radius"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 0.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Raises an error for an empty shape name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, FString(), FVector::ZeroVector, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1"), FVector::ZeroVector, 10.f); }); })
209 Вызывает Describe(TEXT("SetCapsule"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Adds a capsule visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 20.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Capsule type", Shapes[0].ShapeType, EPhysicsShapeType::Capsule); TestEqual("Radius", Shapes[0].Radius, 5.f); TestEqual("Length", Shapes[0].Length, 20.f); } }); It(TEXT("Raises an error for zero radius"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 20.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Raises an error for negative length"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, -1.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Accepts zero length for a degenerate sphere-capped capsule"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 0.f); TestEqual("Shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 1); }); })
261 Вызывает Describe(TEXT("SetBox"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Adds a box visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 20.f, 30.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Box type", Shapes[0].ShapeType, EPhysicsShapeType::Box); TestEqual("ExtentX", Shapes[0].ExtentX, 10.f); TestEqual("ExtentY", Shapes[0].ExtentY, 20.f); TestEqual("ExtentZ", Shapes[0].ExtentZ, 30.f); } }); It(TEXT("Raises an error for zero ExtentX"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 10.f, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Raises an error for zero ExtentY"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 0.f, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Raises an error for zero ExtentZ"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 0.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); })
314 Вызывает Describe(TEXT("RemoveShape"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Removes a sphere by name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("s1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Removes a capsule by name"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("c1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Removes a box by name"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("b1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); }); It(TEXT("Leaves other shapes intact when removing one"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("keep"), FVector::ZeroVector, 5.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("remove"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("remove")); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape remains", Shapes.Num(), 1)) { TestEqual("Correct shape kept", Shapes[0].ShapeName, FString(TEXT("keep"))); } }); It(TEXT("Raises an error for a non-existent shape name"), [this]() { UPhysicsAssetToolset::RemoveShape( PhysicsAsset, BoneName, TEXT("ZZZ_NoSuchShape")); }); It(TEXT("Raises an error for a non-existent bone name"), [this]() { UPhysicsAssetToolset::RemoveShape( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1")); }); })
380 Вызывает Describe(TEXT("AddBody"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Adds a body visible via GetBodyNames"), [this]() { UPhysicsAssetToolset::AddBody(PhysicsAsset, TEXT("NewBone")); const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestTrue("NewBone present", Names.Contains(TEXT("NewBone"))); }); It(TEXT("Raises an error for an empty bone name"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::AddBody(PhysicsAsset, FString()); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); }); It(TEXT("Raises an error when the bone already has a body"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::AddBody(PhysicsAsset, BoneName); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); }); })
409 Вызывает Describe(TEXT("RemoveBody"), [this]() { BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Removes a body by bone name"), [this]() { UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName); const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestFalse("No longer present", Names.Contains(BoneName)); }); It(TEXT("Also removes constraints that reference the body"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName); TestEqual("No constraints remain", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); }); It(TEXT("Raises an error for a non-existent bone name"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::RemoveBody(PhysicsAsset, TEXT("ZZZ_Unknown")); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); }); })
441 Вызывает Describe(TEXT("GetBodyPhysicsMode and SetBodyPhysicsMode"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Default mode is Default"), [this]() { TestEqual("Default", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Default); }); It(TEXT("Can set and read back Kinematic"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Kinematic); TestEqual("Kinematic", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Kinematic); }); It(TEXT("Can set and read back Simulated"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Simulated); TestEqual("Simulated", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Simulated); }); It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, TEXT("ZZZ_Unknown"), EBodyPhysicsMode::Simulated); }); })
481 Вызывает Describe(TEXT("GetBodyMassScale and SetBodyMassScale"), [this]() { BeforeEach([this]() { SetUpInMemoryAsset(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Can set and read back a mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 2.5f); TestEqual("MassScale", UPhysicsAssetToolset::GetBodyMassScale(PhysicsAsset, BoneName), 2.5f); }); It(TEXT("Raises an error for zero mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 0.f); }); It(TEXT("Raises an error for negative mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, -1.f); }); It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetBodyMassScale( PhysicsAsset, TEXT("ZZZ_Unknown"), 1.f); }); })
513 Вызывает Describe(TEXT("GetConstraints"), [this]() { BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Returns an empty list when there are no constraints"), [this]() { TestEqual("Empty", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); }); It(TEXT("Returns one entry per constraint"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("One constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); }); })
532 Вызывает Describe(TEXT("AddConstraint"), [this]() { BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Adds a constraint visible via GetConstraints"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset); if (TestEqual("One constraint", Constraints.Num(), 1)) { TestEqual("Bone1", Constraints[0].Bone1Name, BoneName); TestEqual("Bone2", Constraints[0].Bone2Name, BoneName2); } }); It(TEXT("Raises an error when a constraint already exists"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("Still one constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); }); It(TEXT("Raises an error for empty bone names"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, FString(), BoneName2); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, FString()); TestEqual("No constraints added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); }); It(TEXT("Raises an error when a bone has no body"), [this]() { UPhysicsAssetToolset::AddConstraint( PhysicsAsset, BoneName, TEXT("ZZZ_Unknown")); TestEqual("No constraint added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); }); })
574 Вызывает Describe(TEXT("SetConstraintLimits"), [this]() { BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Sets angular limits and reads them back via GetConstraints"), [this]() { FPhysicsConstraintInfo Info; Info.Bone1Name = BoneName; Info.Bone2Name = BoneName2; Info.Swing1Motion = EConstraintMotion::Limited; Info.Swing1LimitDegrees = 30.f; Info.Swing2Motion = EConstraintMotion::Locked; Info.Swing2LimitDegrees = 0.f; Info.TwistMotion = EConstraintMotion::Limited; Info.TwistLimitDegrees = 45.f; UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info); const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset); if (TestEqual("One constraint", Constraints.Num(), 1)) { TestEqual("Swing1Motion", Constraints[0].Swing1Motion, EConstraintMotion::Limited); TestEqual("Swing1Limit", Constraints[0].Swing1LimitDegrees, 30.f); TestEqual("Swing2Motion", Constraints[0].Swing2Motion, EConstraintMotion::Locked); TestEqual("TwistMotion", Constraints[0].TwistMotion, EConstraintMotion::Limited); TestEqual("TwistLimit", Constraints[0].TwistLimitDegrees, 45.f); } }); It(TEXT("Raises an error when the constraint does not exist"), [this]() { FPhysicsConstraintInfo Info; Info.Bone1Name = TEXT("ZZZ_A"); Info.Bone2Name = TEXT("ZZZ_B"); UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info); }); })
621 Вызывает Describe(TEXT("RemoveConstraint"), [this]() { BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); }); AfterEach([this]() { TearDownInMemoryAsset(); }); It(TEXT("Removes an existing constraint"), [this]() { UPhysicsAssetToolset::RemoveConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("Empty after removal", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); }); It(TEXT("Raises an error for a non-existent constraint"), [this]() { UPhysicsAssetToolset::RemoveConstraint( PhysicsAsset, TEXT("ZZZ_A"), TEXT("ZZZ_B")); TestEqual("Existing constraint unaffected", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); }); })
```

<a id="sym-335120"></a>

## END_DEFINE_SPEC::__anon61cc30960102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anon61cc30960102()
```

Лямбда AST · строки 61–85

```
60 Захват лямбды — [this]
62 Вызывает It(TEXT("Returns null for an empty mesh path"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh(FString(), false); TestNull("Null for empty path", Result); })
68 Вызывает It(TEXT("Returns null for an invalid mesh path"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Game/ZZZ_DoesNotExist/NonExistentMesh"), false); TestNull("Null for invalid path", Result); })
75 Вызывает It(TEXT("Creates a physics asset from a valid skeletal mesh"), [this]() { UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Engine/EditorMeshes/SkeletalMesh/DefaultSkeletalMesh"), false); if (TestNotNull("Asset created", Result)) { TestTrue("Has at least one body", UPhysicsAssetToolset::GetBodyNames(Result).Num() > 0); } })
```

<a id="sym-335121"></a>

## END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960202()
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [this]
64 Объявляет — UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh(FString(), false);
65 Вызывает TestNull("Null for empty path", Result)
```

<a id="sym-335122"></a>

## END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960302()
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [this]
70 Объявляет — UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Game/ZZZ_DoesNotExist/NonExistentMesh"), false);
72 Вызывает TestNull("Null for invalid path", Result)
```

<a id="sym-335123"></a>

## END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anon61cc30960102::__anon61cc30960402()
```

Лямбда AST · строки 76–84

```
75 Захват лямбды — [this]
77 Объявляет — UPhysicsAsset* Result = UPhysicsAssetToolset::CreateFromMesh( TEXT("/Engine/EditorMeshes/SkeletalMesh/DefaultSkeletalMesh"), false);
79 Если (TestNotNull("Asset created", Result))
81   Вызывает TestTrue("Has at least one body", UPhysicsAssetToolset::GetBodyNames(Result).Num() > 0)
```

<a id="sym-335124"></a>

## END_DEFINE_SPEC::__anon61cc30960502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anon61cc30960502()
```

Лямбда AST · строки 91–103

```
90 Захват лямбды — [this]
92 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
93 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
95 Вызывает It(TEXT("Returns the bone name of each body in the asset"), [this]() { const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestTrue("Contains TestBone", Names.Contains(BoneName)); TestEqual("Count matches body setups", Names.Num(), PhysicsAsset->SkeletalBodySetups.Num()); })
```

<a id="sym-335125"></a>

## END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960602()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335126"></a>

## END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960702()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335127"></a>

## END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 96 · function

```
END_DEFINE_SPEC::__anon61cc30960502::__anon61cc30960802()
```

Лямбда AST · строки 96–102

```
95 Захват лямбды — [this]
97 Объявляет — const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset);
99 Вызывает TestTrue("Contains TestBone", Names.Contains(BoneName))
100 Вызывает TestEqual("Count matches body setups", Names.Num(), PhysicsAsset->SkeletalBodySetups.Num())
```

<a id="sym-335128"></a>

## END_DEFINE_SPEC::__anon61cc30960902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anon61cc30960902()
```

Лямбда AST · строки 109–126

```
108 Захват лямбды — [this]
110 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
111 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
113 Вызывает It(TEXT("Returns an empty list for a body with no shapes"), [this]() { const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); TestEqual("Empty", Shapes.Num(), 0); })
120 Вызывает It(TEXT("Returns an empty list for an unknown bone name"), [this]() { const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, TEXT("ZZZ_Unknown")); TestEqual("Empty on unknown bone", Shapes.Num(), 0); })
```

<a id="sym-335129"></a>

## END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960a02()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [this]
110 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335130"></a>

## END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960b02()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335131"></a>

## END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960c02()
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this]
115 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
117 Вызывает TestEqual("Empty", Shapes.Num(), 0)
```

<a id="sym-335132"></a>

## END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anon61cc30960902::__anon61cc30960d02()
```

Лямбда AST · строки 121–125

```
120 Захват лямбды — [this]
122 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, TEXT("ZZZ_Unknown"));
124 Вызывает TestEqual("Empty on unknown bone", Shapes.Num(), 0)
```

<a id="sym-335133"></a>

## END_DEFINE_SPEC::__anon61cc30960e02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 132 · function

```
END_DEFINE_SPEC::__anon61cc30960e02()
```

Лямбда AST · строки 132–204

```
131 Захват лямбды — [this]
133 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
134 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
136 Вызывает It(TEXT("Adds a sphere visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector(1.f, 2.f, 3.f), 10.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Sphere type", Shapes[0].ShapeType, EPhysicsShapeType::Sphere); TestEqual("Name", Shapes[0].ShapeName, FString(TEXT("s1"))); TestEqual("Radius", Shapes[0].Radius, 10.f); TestEqual("Center", Shapes[0].Center, FVector(1.f, 2.f, 3.f)); } })
152 Вызывает It(TEXT("Replaces an existing sphere that has the same name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 25.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("Still one shape", Shapes.Num(), 1)) { TestEqual("Updated radius", Shapes[0].Radius, 25.f); } })
167 Вызывает It(TEXT("Replaces a shape of a different type that has the same name"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, 5.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("Still one shape", Shapes.Num(), 1)) { TestEqual("Now a sphere", Shapes[0].ShapeType, EPhysicsShapeType::Sphere); } })
183 Вызывает It(TEXT("Raises an error and adds nothing for zero radius"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 0.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
191 Вызывает It(TEXT("Raises an error for an empty shape name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, FString(), FVector::ZeroVector, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
199 Вызывает It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1"), FVector::ZeroVector, 10.f); })
```

<a id="sym-335134"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30960f02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 133 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30960f02()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335135"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961002

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961002()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335136"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 137 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961102()
```

Лямбда AST · строки 137–150

```
136 Захват лямбды — [this]
138 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector(1.f, 2.f, 3.f), 10.f)
141 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
143 Если (TestEqual("One shape", Shapes.Num(), 1))
145   Вызывает TestEqual("Sphere type", Shapes[0].ShapeType, EPhysicsShapeType::Sphere)
146   Вызывает TestEqual("Name", Shapes[0].ShapeName, FString(TEXT("s1")))
147   Вызывает TestEqual("Radius", Shapes[0].Radius, 10.f)
148   Вызывает TestEqual("Center", Shapes[0].Center, FVector(1.f, 2.f, 3.f))
```

<a id="sym-335137"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 153 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961202()
```

Лямбда AST · строки 153–165

```
152 Захват лямбды — [this]
154 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f)
156 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 25.f)
159 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
161 Если (TestEqual("Still one shape", Shapes.Num(), 1))
163   Вызывает TestEqual("Updated radius", Shapes[0].Radius, 25.f)
```

<a id="sym-335138"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 168 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961302()
```

Лямбда AST · строки 168–181

```
167 Захват лямбды — [this]
169 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f)
172 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("main"), FVector::ZeroVector, 5.f)
175 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
177 Если (TestEqual("Still one shape", Shapes.Num(), 1))
179   Вызывает TestEqual("Now a sphere", Shapes[0].ShapeType, EPhysicsShapeType::Sphere)
```

<a id="sym-335139"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961402()
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [this]
185 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 0.f)
187 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335140"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 192 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961502()
```

Лямбда AST · строки 192–197

```
191 Захват лямбды — [this]
193 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, FString(), FVector::ZeroVector, 10.f)
195 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335141"></a>

## END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 200 · function

```
END_DEFINE_SPEC::__anon61cc30960e02::__anon61cc30961602()
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [this]
201 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1"), FVector::ZeroVector, 10.f)
```

<a id="sym-335142"></a>

## END_DEFINE_SPEC::__anon61cc30961702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 210 · function

```
END_DEFINE_SPEC::__anon61cc30961702()
```

Лямбда AST · строки 210–256

```
209 Захват лямбды — [this]
211 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
212 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
214 Вызывает It(TEXT("Adds a capsule visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 20.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Capsule type", Shapes[0].ShapeType, EPhysicsShapeType::Capsule); TestEqual("Radius", Shapes[0].Radius, 5.f); TestEqual("Length", Shapes[0].Length, 20.f); } })
230 Вызывает It(TEXT("Raises an error for zero radius"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 20.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
239 Вызывает It(TEXT("Raises an error for negative length"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, -1.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
248 Вызывает It(TEXT("Accepts zero length for a degenerate sphere-capped capsule"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 0.f); TestEqual("Shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 1); })
```

<a id="sym-335143"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 211 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961802()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335144"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 212 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961902()
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [this]
212 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335145"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961a02()
```

Лямбда AST · строки 215–228

```
214 Захват лямбды — [this]
216 Вызывает UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 20.f)
220 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
222 Если (TestEqual("One shape", Shapes.Num(), 1))
224   Вызывает TestEqual("Capsule type", Shapes[0].ShapeType, EPhysicsShapeType::Capsule)
225   Вызывает TestEqual("Radius", Shapes[0].Radius, 5.f)
226   Вызывает TestEqual("Length", Shapes[0].Length, 20.f)
```

<a id="sym-335146"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 231 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961b02()
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — [this]
232 Вызывает UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 20.f)
235 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335147"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 240 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961c02()
```

Лямбда AST · строки 240–246

```
239 Захват лямбды — [this]
241 Вызывает UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, -1.f)
244 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335148"></a>

## END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 249 · function

```
END_DEFINE_SPEC::__anon61cc30961702::__anon61cc30961d02()
```

Лямбда AST · строки 249–255

```
248 Захват лямбды — [this]
250 Вызывает UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 0.f)
253 Вызывает TestEqual("Shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 1)
```

<a id="sym-335149"></a>

## END_DEFINE_SPEC::__anon61cc30961e02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 262 · function

```
END_DEFINE_SPEC::__anon61cc30961e02()
```

Лямбда AST · строки 262–309

```
261 Захват лямбды — [this]
263 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
264 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
266 Вызывает It(TEXT("Adds a box visible via GetBodyShapes"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 20.f, 30.f); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape", Shapes.Num(), 1)) { TestEqual("Box type", Shapes[0].ShapeType, EPhysicsShapeType::Box); TestEqual("ExtentX", Shapes[0].ExtentX, 10.f); TestEqual("ExtentY", Shapes[0].ExtentY, 20.f); TestEqual("ExtentZ", Shapes[0].ExtentZ, 30.f); } })
283 Вызывает It(TEXT("Raises an error for zero ExtentX"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 10.f, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
292 Вызывает It(TEXT("Raises an error for zero ExtentY"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 0.f, 10.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
301 Вызывает It(TEXT("Raises an error for zero ExtentZ"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 0.f); TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
```

<a id="sym-335150"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30961f02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 263 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30961f02()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335151"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962002

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962002()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335152"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 267 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962102()
```

Лямбда AST · строки 267–281

```
266 Захват лямбды — [this]
268 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 20.f, 30.f)
272 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
274 Если (TestEqual("One shape", Shapes.Num(), 1))
276   Вызывает TestEqual("Box type", Shapes[0].ShapeType, EPhysicsShapeType::Box)
277   Вызывает TestEqual("ExtentX", Shapes[0].ExtentX, 10.f)
278   Вызывает TestEqual("ExtentY", Shapes[0].ExtentY, 20.f)
279   Вызывает TestEqual("ExtentZ", Shapes[0].ExtentZ, 30.f)
```

<a id="sym-335153"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 284 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962202()
```

Лямбда AST · строки 284–290

```
283 Захват лямбды — [this]
285 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 0.f, 10.f, 10.f)
288 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335154"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962302()
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [this]
294 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 0.f, 10.f)
297 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335155"></a>

## END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 302 · function

```
END_DEFINE_SPEC::__anon61cc30961e02::__anon61cc30962402()
```

Лямбда AST · строки 302–308

```
301 Захват лямбды — [this]
303 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 0.f)
306 Вызывает TestEqual("No shape added", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335156"></a>

## END_DEFINE_SPEC::__anon61cc30962502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 315 · function

```
END_DEFINE_SPEC::__anon61cc30962502()
```

Лямбда AST · строки 315–375

```
314 Захват лямбды — [this]
316 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
317 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
319 Вызывает It(TEXT("Removes a sphere by name"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("s1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
328 Вызывает It(TEXT("Removes a capsule by name"), [this]() { UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("c1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
338 Вызывает It(TEXT("Removes a box by name"), [this]() { UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("b1")); TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0); })
348 Вызывает It(TEXT("Leaves other shapes intact when removing one"), [this]() { UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("keep"), FVector::ZeroVector, 5.f); UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("remove"), FVector::ZeroVector, 10.f); UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("remove")); const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName); if (TestEqual("One shape remains", Shapes.Num(), 1)) { TestEqual("Correct shape kept", Shapes[0].ShapeName, FString(TEXT("keep"))); } })
364 Вызывает It(TEXT("Raises an error for a non-existent shape name"), [this]() { UPhysicsAssetToolset::RemoveShape( PhysicsAsset, BoneName, TEXT("ZZZ_NoSuchShape")); })
370 Вызывает It(TEXT("Raises an error for a non-existent bone name"), [this]() { UPhysicsAssetToolset::RemoveShape( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1")); })
```

<a id="sym-335157"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 316 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962602()
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335158"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962702()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335159"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 320 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962802()
```

Лямбда AST · строки 320–326

```
319 Захват лямбды — [this]
321 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("s1"), FVector::ZeroVector, 10.f)
323 Вызывает UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("s1"))
324 Вызывает TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335160"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 329 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962902()
```

Лямбда AST · строки 329–336

```
328 Захват лямбды — [this]
330 Вызывает UPhysicsAssetToolset::SetCapsule( PhysicsAsset, BoneName, TEXT("c1"), FVector::ZeroVector, FRotator::ZeroRotator, 5.f, 10.f)
333 Вызывает UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("c1"))
334 Вызывает TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335161"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 339 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962a02()
```

Лямбда AST · строки 339–346

```
338 Захват лямбды — [this]
340 Вызывает UPhysicsAssetToolset::SetBox( PhysicsAsset, BoneName, TEXT("b1"), FVector::ZeroVector, FRotator::ZeroRotator, 10.f, 10.f, 10.f)
343 Вызывает UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("b1"))
344 Вызывает TestEqual("Empty after removal", UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName).Num(), 0)
```

<a id="sym-335162"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 349 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962b02()
```

Лямбда AST · строки 349–362

```
348 Захват лямбды — [this]
350 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("keep"), FVector::ZeroVector, 5.f)
352 Вызывает UPhysicsAssetToolset::SetSphere( PhysicsAsset, BoneName, TEXT("remove"), FVector::ZeroVector, 10.f)
354 Вызывает UPhysicsAssetToolset::RemoveShape(PhysicsAsset, BoneName, TEXT("remove"))
356 Объявляет — const TArray<FPhysicsShapeInfo> Shapes = UPhysicsAssetToolset::GetBodyShapes(PhysicsAsset, BoneName);
358 Если (TestEqual("One shape remains", Shapes.Num(), 1))
360   Вызывает TestEqual("Correct shape kept", Shapes[0].ShapeName, FString(TEXT("keep")))
```

<a id="sym-335163"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 365 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962c02()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [this]
366 Вызывает UPhysicsAssetToolset::RemoveShape( PhysicsAsset, BoneName, TEXT("ZZZ_NoSuchShape"))
```

<a id="sym-335164"></a>

## END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 371 · function

```
END_DEFINE_SPEC::__anon61cc30962502::__anon61cc30962d02()
```

Лямбда AST · строки 371–374

```
370 Захват лямбды — [this]
372 Вызывает UPhysicsAssetToolset::RemoveShape( PhysicsAsset, TEXT("ZZZ_Unknown"), TEXT("s1"))
```

<a id="sym-335165"></a>

## END_DEFINE_SPEC::__anon61cc30962e02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 381 · function

```
END_DEFINE_SPEC::__anon61cc30962e02()
```

Лямбда AST · строки 381–407

```
380 Захват лямбды — [this]
382 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
383 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
385 Вызывает It(TEXT("Adds a body visible via GetBodyNames"), [this]() { UPhysicsAssetToolset::AddBody(PhysicsAsset, TEXT("NewBone")); const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestTrue("NewBone present", Names.Contains(TEXT("NewBone"))); })
392 Вызывает It(TEXT("Raises an error for an empty bone name"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::AddBody(PhysicsAsset, FString()); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); })
400 Вызывает It(TEXT("Raises an error when the bone already has a body"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::AddBody(PhysicsAsset, BoneName); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); })
```

<a id="sym-335166"></a>

## END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30962f02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 382 · function

```
END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30962f02()
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — [this]
382 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335167"></a>

## END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963002

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 383 · function

```
END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963002()
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [this]
383 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335168"></a>

## END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 386 · function

```
END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963102()
```

Лямбда AST · строки 386–390

```
385 Захват лямбды — [this]
387 Вызывает UPhysicsAssetToolset::AddBody(PhysicsAsset, TEXT("NewBone"))
388 Объявляет — const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset);
389 Вызывает TestTrue("NewBone present", Names.Contains(TEXT("NewBone")))
```

<a id="sym-335169"></a>

## END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963202()
```

Лямбда AST · строки 393–398

```
392 Захват лямбды — [this]
394 Объявляет — const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num();
395 Вызывает UPhysicsAssetToolset::AddBody(PhysicsAsset, FString())
396 Вызывает TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore)
```

<a id="sym-335170"></a>

## END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 401 · function

```
END_DEFINE_SPEC::__anon61cc30962e02::__anon61cc30963302()
```

Лямбда AST · строки 401–406

```
400 Захват лямбды — [this]
402 Объявляет — const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num();
403 Вызывает UPhysicsAssetToolset::AddBody(PhysicsAsset, BoneName)
404 Вызывает TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore)
```

<a id="sym-335171"></a>

## END_DEFINE_SPEC::__anon61cc30963402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 410 · function

```
END_DEFINE_SPEC::__anon61cc30963402()
```

Лямбда AST · строки 410–436

```
409 Захват лямбды — [this]
411 Вызывает BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); })
412 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
414 Вызывает It(TEXT("Removes a body by bone name"), [this]() { UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName); const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset); TestFalse("No longer present", Names.Contains(BoneName)); })
421 Вызывает It(TEXT("Also removes constraints that reference the body"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName); TestEqual("No constraints remain", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); })
429 Вызывает It(TEXT("Raises an error for a non-existent bone name"), [this]() { const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(); UPhysicsAssetToolset::RemoveBody(PhysicsAsset, TEXT("ZZZ_Unknown")); TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore); })
```

<a id="sym-335172"></a>

## END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 411 · function

```
END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963502()
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — [this]
411 Вызывает SetUpInMemoryAssetWithTwoBodies()
```

<a id="sym-335173"></a>

## END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 412 · function

```
END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963602()
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [this]
412 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335174"></a>

## END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 415 · function

```
END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963702()
```

Лямбда AST · строки 415–419

```
414 Захват лямбды — [this]
416 Вызывает UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName)
417 Объявляет — const TArray<FString> Names = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset);
418 Вызывает TestFalse("No longer present", Names.Contains(BoneName))
```

<a id="sym-335175"></a>

## END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 422 · function

```
END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963802()
```

Лямбда AST · строки 422–427

```
421 Захват лямбды — [this]
423 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
424 Вызывает UPhysicsAssetToolset::RemoveBody(PhysicsAsset, BoneName)
425 Вызывает TestEqual("No constraints remain", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0)
```

<a id="sym-335176"></a>

## END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 430 · function

```
END_DEFINE_SPEC::__anon61cc30963402::__anon61cc30963902()
```

Лямбда AST · строки 430–435

```
429 Захват лямбды — [this]
431 Объявляет — const int32 CountBefore = UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num();
432 Вызывает UPhysicsAssetToolset::RemoveBody(PhysicsAsset, TEXT("ZZZ_Unknown"))
433 Вызывает TestEqual("Count unchanged", UPhysicsAssetToolset::GetBodyNames(PhysicsAsset).Num(), CountBefore)
```

<a id="sym-335177"></a>

## END_DEFINE_SPEC::__anon61cc30963a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 442 · function

```
END_DEFINE_SPEC::__anon61cc30963a02()
```

Лямбда AST · строки 442–476

```
441 Захват лямбды — [this]
443 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
444 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
446 Вызывает It(TEXT("Default mode is Default"), [this]() { TestEqual("Default", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Default); })
453 Вызывает It(TEXT("Can set and read back Kinematic"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Kinematic); TestEqual("Kinematic", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Kinematic); })
462 Вызывает It(TEXT("Can set and read back Simulated"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Simulated); TestEqual("Simulated", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Simulated); })
471 Вызывает It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, TEXT("ZZZ_Unknown"), EBodyPhysicsMode::Simulated); })
```

<a id="sym-335178"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 443 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963b02()
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this]
443 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335179"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 444 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963c02()
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [this]
444 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335180"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 447 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963d02()
```

Лямбда AST · строки 447–451

```
446 Захват лямбды — [this]
448 Вызывает TestEqual("Default", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Default)
```

<a id="sym-335181"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963e02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963e02()
```

Лямбда AST · строки 454–460

```
453 Захват лямбды — [this]
455 Вызывает UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Kinematic)
457 Вызывает TestEqual("Kinematic", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Kinematic)
```

<a id="sym-335182"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963f02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 463 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30963f02()
```

Лямбда AST · строки 463–469

```
462 Захват лямбды — [this]
464 Вызывает UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, BoneName, EBodyPhysicsMode::Simulated)
466 Вызывает TestEqual("Simulated", UPhysicsAssetToolset::GetBodyPhysicsMode(PhysicsAsset, BoneName), EBodyPhysicsMode::Simulated)
```

<a id="sym-335183"></a>

## END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30964002

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 472 · function

```
END_DEFINE_SPEC::__anon61cc30963a02::__anon61cc30964002()
```

Лямбда AST · строки 472–475

```
471 Захват лямбды — [this]
473 Вызывает UPhysicsAssetToolset::SetBodyPhysicsMode( PhysicsAsset, TEXT("ZZZ_Unknown"), EBodyPhysicsMode::Simulated)
```

<a id="sym-335184"></a>

## END_DEFINE_SPEC::__anon61cc30964102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 482 · function

```
END_DEFINE_SPEC::__anon61cc30964102()
```

Лямбда AST · строки 482–508

```
481 Захват лямбды — [this]
483 Вызывает BeforeEach([this]() { SetUpInMemoryAsset(); })
484 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
486 Вызывает It(TEXT("Can set and read back a mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 2.5f); TestEqual("MassScale", UPhysicsAssetToolset::GetBodyMassScale(PhysicsAsset, BoneName), 2.5f); })
493 Вызывает It(TEXT("Raises an error for zero mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 0.f); })
498 Вызывает It(TEXT("Raises an error for negative mass scale"), [this]() { UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, -1.f); })
503 Вызывает It(TEXT("Raises an error for an unknown bone name"), [this]() { UPhysicsAssetToolset::SetBodyMassScale( PhysicsAsset, TEXT("ZZZ_Unknown"), 1.f); })
```

<a id="sym-335185"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 483 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964202()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [this]
483 Вызывает SetUpInMemoryAsset()
```

<a id="sym-335186"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 484 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964302()
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — [this]
484 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335187"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 487 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964402()
```

Лямбда AST · строки 487–491

```
486 Захват лямбды — [this]
488 Вызывает UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 2.5f)
489 Вызывает TestEqual("MassScale", UPhysicsAssetToolset::GetBodyMassScale(PhysicsAsset, BoneName), 2.5f)
```

<a id="sym-335188"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 494 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964502()
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [this]
495 Вызывает UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, 0.f)
```

<a id="sym-335189"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 499 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964602()
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [this]
500 Вызывает UPhysicsAssetToolset::SetBodyMassScale(PhysicsAsset, BoneName, -1.f)
```

<a id="sym-335190"></a>

## END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 504 · function

```
END_DEFINE_SPEC::__anon61cc30964102::__anon61cc30964702()
```

Лямбда AST · строки 504–507

```
503 Захват лямбды — [this]
505 Вызывает UPhysicsAssetToolset::SetBodyMassScale( PhysicsAsset, TEXT("ZZZ_Unknown"), 1.f)
```

<a id="sym-335191"></a>

## END_DEFINE_SPEC::__anon61cc30964802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 514 · function

```
END_DEFINE_SPEC::__anon61cc30964802()
```

Лямбда AST · строки 514–530

```
513 Захват лямбды — [this]
515 Вызывает BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); })
516 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
518 Вызывает It(TEXT("Returns an empty list when there are no constraints"), [this]() { TestEqual("Empty", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); })
524 Вызывает It(TEXT("Returns one entry per constraint"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("One constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); })
```

<a id="sym-335192"></a>

## END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 515 · function

```
END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964902()
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — [this]
515 Вызывает SetUpInMemoryAssetWithTwoBodies()
```

<a id="sym-335193"></a>

## END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 516 · function

```
END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964a02()
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — [this]
516 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335194"></a>

## END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 519 · function

```
END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964b02()
```

Лямбда AST · строки 519–522

```
518 Захват лямбды — [this]
520 Вызывает TestEqual("Empty", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0)
```

<a id="sym-335195"></a>

## END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 525 · function

```
END_DEFINE_SPEC::__anon61cc30964802::__anon61cc30964c02()
```

Лямбда AST · строки 525–529

```
524 Захват лямбды — [this]
526 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
527 Вызывает TestEqual("One constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1)
```

<a id="sym-335196"></a>

## END_DEFINE_SPEC::__anon61cc30964d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 533 · function

```
END_DEFINE_SPEC::__anon61cc30964d02()
```

Лямбда AST · строки 533–572

```
532 Захват лямбды — [this]
534 Вызывает BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); })
535 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
537 Вызывает It(TEXT("Adds a constraint visible via GetConstraints"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset); if (TestEqual("One constraint", Constraints.Num(), 1)) { TestEqual("Bone1", Constraints[0].Bone1Name, BoneName); TestEqual("Bone2", Constraints[0].Bone2Name, BoneName2); } })
549 Вызывает It(TEXT("Raises an error when a constraint already exists"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("Still one constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); })
557 Вызывает It(TEXT("Raises an error for empty bone names"), [this]() { UPhysicsAssetToolset::AddConstraint(PhysicsAsset, FString(), BoneName2); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, FString()); TestEqual("No constraints added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); })
565 Вызывает It(TEXT("Raises an error when a bone has no body"), [this]() { UPhysicsAssetToolset::AddConstraint( PhysicsAsset, BoneName, TEXT("ZZZ_Unknown")); TestEqual("No constraint added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); })
```

<a id="sym-335197"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30964e02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 534 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30964e02()
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — [this]
534 Вызывает SetUpInMemoryAssetWithTwoBodies()
```

<a id="sym-335198"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30964f02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 535 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30964f02()
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [this]
535 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335199"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965002

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 538 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965002()
```

Лямбда AST · строки 538–547

```
537 Захват лямбды — [this]
539 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
540 Объявляет — const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset);
542 Если (TestEqual("One constraint", Constraints.Num(), 1))
544   Вызывает TestEqual("Bone1", Constraints[0].Bone1Name, BoneName)
545   Вызывает TestEqual("Bone2", Constraints[0].Bone2Name, BoneName2)
```

<a id="sym-335200"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965102

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 550 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965102()
```

Лямбда AST · строки 550–555

```
549 Захват лямбды — [this]
551 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
552 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
553 Вызывает TestEqual("Still one constraint", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1)
```

<a id="sym-335201"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965202

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 558 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965202()
```

Лямбда AST · строки 558–563

```
557 Захват лямбды — [this]
559 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, FString(), BoneName2)
560 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, FString())
561 Вызывает TestEqual("No constraints added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0)
```

<a id="sym-335202"></a>

## END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965302

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 566 · function

```
END_DEFINE_SPEC::__anon61cc30964d02::__anon61cc30965302()
```

Лямбда AST · строки 566–571

```
565 Захват лямбды — [this]
567 Вызывает UPhysicsAssetToolset::AddConstraint( PhysicsAsset, BoneName, TEXT("ZZZ_Unknown"))
569 Вызывает TestEqual("No constraint added", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0)
```

<a id="sym-335203"></a>

## END_DEFINE_SPEC::__anon61cc30965402

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 575 · function

```
END_DEFINE_SPEC::__anon61cc30965402()
```

Лямбда AST · строки 575–619

```
574 Захват лямбды — [this]
576 Вызывает BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); })
581 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
583 Вызывает It(TEXT("Sets angular limits and reads them back via GetConstraints"), [this]() { FPhysicsConstraintInfo Info; Info.Bone1Name = BoneName; Info.Bone2Name = BoneName2; Info.Swing1Motion = EConstraintMotion::Limited; Info.Swing1LimitDegrees = 30.f; Info.Swing2Motion = EConstraintMotion::Locked; Info.Swing2LimitDegrees = 0.f; Info.TwistMotion = EConstraintMotion::Limited; Info.TwistLimitDegrees = 45.f; UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info); const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset); if (TestEqual("One constraint", Constraints.Num(), 1)) { TestEqual("Swing1Motion", Constraints[0].Swing1Motion, EConstraintMotion::Limited); TestEqual("Swing1Limit", Constraints[0].Swing1LimitDegrees, 30.f); TestEqual("Swing2Motion", Constraints[0].Swing2Motion, EConstraintMotion::Locked); TestEqual("TwistMotion", Constraints[0].TwistMotion, EConstraintMotion::Limited); TestEqual("TwistLimit", Constraints[0].TwistLimitDegrees, 45.f); } })
612 Вызывает It(TEXT("Raises an error when the constraint does not exist"), [this]() { FPhysicsConstraintInfo Info; Info.Bone1Name = TEXT("ZZZ_A"); Info.Bone2Name = TEXT("ZZZ_B"); UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info); })
```

<a id="sym-335204"></a>

## END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965502

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 577 · function

```
END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965502()
```

Лямбда AST · строки 577–580

```
576 Захват лямбды — [this]
578 Вызывает SetUpInMemoryAssetWithTwoBodies()
579 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
```

<a id="sym-335205"></a>

## END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965602

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 581 · function

```
END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965602()
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — [this]
581 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335206"></a>

## END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965702

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 584 · function

```
END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965702()
```

Лямбда AST · строки 584–610

```
583 Захват лямбды — [this]
585 Объявляет — FPhysicsConstraintInfo Info;
586 Записывает в Info.Bone1Name значение BoneName
587 Записывает в Info.Bone2Name значение BoneName2
588 Записывает в Info.Swing1Motion значение EConstraintMotion::Limited
589 Записывает в Info.Swing1LimitDegrees значение 30.f
590 Записывает в Info.Swing2Motion значение EConstraintMotion::Locked
591 Записывает в Info.Swing2LimitDegrees значение 0.f
592 Записывает в Info.TwistMotion значение EConstraintMotion::Limited
593 Записывает в Info.TwistLimitDegrees значение 45.f
595 Вызывает UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info)
597 Объявляет — const TArray<FPhysicsConstraintInfo> Constraints = UPhysicsAssetToolset::GetConstraints(PhysicsAsset);
599 Если (TestEqual("One constraint", Constraints.Num(), 1))
601   Вызывает TestEqual("Swing1Motion", Constraints[0].Swing1Motion, EConstraintMotion::Limited)
603   Вызывает TestEqual("Swing1Limit", Constraints[0].Swing1LimitDegrees, 30.f)
604   Вызывает TestEqual("Swing2Motion", Constraints[0].Swing2Motion, EConstraintMotion::Locked)
606   Вызывает TestEqual("TwistMotion", Constraints[0].TwistMotion, EConstraintMotion::Limited)
608   Вызывает TestEqual("TwistLimit", Constraints[0].TwistLimitDegrees, 45.f)
```

<a id="sym-335207"></a>

## END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965802

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 613 · function

```
END_DEFINE_SPEC::__anon61cc30965402::__anon61cc30965802()
```

Лямбда AST · строки 613–618

```
612 Захват лямбды — [this]
614 Объявляет — FPhysicsConstraintInfo Info;
615 Записывает в Info.Bone1Name значение TEXT("ZZZ_A")
616 Записывает в Info.Bone2Name значение TEXT("ZZZ_B")
617 Вызывает UPhysicsAssetToolset::SetConstraintLimits(PhysicsAsset, Info)
```

<a id="sym-335208"></a>

## END_DEFINE_SPEC::__anon61cc30965902

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 622 · function

```
END_DEFINE_SPEC::__anon61cc30965902()
```

Лямбда AST · строки 622–644

```
621 Захват лямбды — [this]
623 Вызывает BeforeEach([this]() { SetUpInMemoryAssetWithTwoBodies(); UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2); })
628 Вызывает AfterEach([this]() { TearDownInMemoryAsset(); })
630 Вызывает It(TEXT("Removes an existing constraint"), [this]() { UPhysicsAssetToolset::RemoveConstraint(PhysicsAsset, BoneName, BoneName2); TestEqual("Empty after removal", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0); })
637 Вызывает It(TEXT("Raises an error for a non-existent constraint"), [this]() { UPhysicsAssetToolset::RemoveConstraint( PhysicsAsset, TEXT("ZZZ_A"), TEXT("ZZZ_B")); TestEqual("Existing constraint unaffected", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1); })
```

<a id="sym-335209"></a>

## END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965a02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 624 · function

```
END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965a02()
```

Лямбда AST · строки 624–627

```
623 Захват лямбды — [this]
625 Вызывает SetUpInMemoryAssetWithTwoBodies()
626 Вызывает UPhysicsAssetToolset::AddConstraint(PhysicsAsset, BoneName, BoneName2)
```

<a id="sym-335210"></a>

## END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965b02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 628 · function

```
END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965b02()
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — [this]
628 Вызывает TearDownInMemoryAsset()
```

<a id="sym-335211"></a>

## END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965c02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 631 · function

```
END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965c02()
```

Лямбда AST · строки 631–635

```
630 Захват лямбды — [this]
632 Вызывает UPhysicsAssetToolset::RemoveConstraint(PhysicsAsset, BoneName, BoneName2)
633 Вызывает TestEqual("Empty after removal", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 0)
```

<a id="sym-335212"></a>

## END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965d02

Plugins/Experimental/Toolsets/PhysicsToolsets/Source/PhysicsToolsets/Private/PhysicsToolsets/Tests/PhysicsAssetToolsetTest.cpp, строка 638 · function

```
END_DEFINE_SPEC::__anon61cc30965902::__anon61cc30965d02()
```

Лямбда AST · строки 638–643

```
637 Захват лямбды — [this]
639 Вызывает UPhysicsAssetToolset::RemoveConstraint( PhysicsAsset, TEXT("ZZZ_A"), TEXT("ZZZ_B"))
641 Вызывает TestEqual("Existing constraint unaffected", UPhysicsAssetToolset::GetConstraints(PhysicsAsset).Num(), 1)
```

<a id="sym-335213"></a>

## UE::PluginToolset::Private::RaiseError

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 28 · function

```
void UE::PluginToolset::Private::RaiseError(const FString & Message)
```

AST · строки 28–31

```
30 Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("PluginToolset: %s"), *Message))
```

<a id="sym-335214"></a>

## UE::PluginToolset::Private::CanEditPluginDescriptor

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 35 · function

```
bool UE::PluginToolset::Private::CanEditPluginDescriptor(const IPlugin & Plugin)
```

AST · строки 35–48

```
37 Если (FApp::IsEngineInstalled() && Plugin.GetLoadedFrom() == EPluginLoadedFrom::Engine)
39   Вызывает RaiseError(FString::Printf(TEXT("Cannot edit descriptor of engine plugin '%s' in an installed engine build."), *Plugin.GetName()))
40   Возвращает false
42 Если (FApp::IsInstalled() && Plugin.GetType() != EPluginType::Mod)
44   Вызывает RaiseError(FString::Printf(TEXT("Cannot edit descriptor of plugin '%s' in an installed build (only Mod plugins may be edited)."), *Plugin.GetName()))
45   Возвращает false
47 Возвращает true
```

<a id="sym-335215"></a>

## UE::PluginToolset::Private::UpdateDescriptorInternal

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 53 · function

```
bool UE::PluginToolset::Private::UpdateDescriptorInternal(IPlugin & Plugin,const FPluginDescriptor & NewDescriptor)
```

AST · строки 53–91

```
55 Если (!CanEditPluginDescriptor(Plugin))
57   Возвращает false
60 Объявляет — FString OldText;
61 Вызывает Plugin.GetDescriptor().Write(OldText)
62 Объявляет — FString NewText;
63 Вызывает NewDescriptor.Write(NewText)
65 Если (OldText.Compare(NewText, ESearchCase::CaseSensitive) == 0)
67   Возвращает true
70 Объявляет — const FString DescriptorFileName = Plugin.GetDescriptorFileName();
72 Объявляет — ISourceControlModule& SCCModule = ISourceControlModule::Get();
73 Если (SCCModule.IsEnabled())
75   Объявляет — ISourceControlProvider& Provider = SCCModule.GetProvider();
76   Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> State = Provider.GetState(DescriptorFileName, EStateCacheUsage::ForceUpdate);
78   Если (State.IsValid() && State->CanCheckout())
80     Вызывает Provider.Execute(ISourceControlOperation::Create<FCheckOut>(), DescriptorFileName)
84 Объявляет — FText FailReason;
85 Если (!Plugin.UpdateDescriptor(NewDescriptor, FailReason))
87   Вызывает RaiseError(FailReason.ToString())
88   Возвращает false
90 Возвращает true
```

<a id="sym-335216"></a>

## UE::PluginToolset::Private::ToToolsetTemplateDescription

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 93 · function

```
FPluginTemplateDescriptionToolsetInfo UE::PluginToolset::Private::ToToolsetTemplateDescription(FPluginTemplateDescription & PluginTemplate)
```

AST · строки 93–102

```
95 Объявляет — FPluginTemplateDescriptionToolsetInfo ToolsetInfo;
96 Записывает в ToolsetInfo.Name значение PluginTemplate.Name
97 Записывает в ToolsetInfo.Description значение PluginTemplate.Description
98 Записывает в ToolsetInfo.OnDiskPath значение PluginTemplate.OnDiskPath
99 Вызывает PluginTemplate.UpdatePluginNameTextWhenTemplateSelected(ToolsetInfo.DefaultTemplateName)
100 Записывает в ToolsetInfo.bCanBePlacedInEngine значение PluginTemplate.bCanBePlacedInEngine && !FApp::IsInstalled()
101 Возвращает ToolsetInfo
```

<a id="sym-335217"></a>

## UE::PluginToolset::Private::ToolsetTemplateDescriptionMatches

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 104 · function

```
bool UE::PluginToolset::Private::ToolsetTemplateDescriptionMatches(const FPluginTemplateDescriptionToolsetInfo & ToolsetInfo,const FPluginTemplateDescription & PluginTemplate)
```

AST · строки 104–109

```
107 Возвращает ToolsetInfo.Name.EqualTo(PluginTemplate.Name) && ToolsetInfo.Description.EqualTo(PluginTemplate.Description) && ToolsetInfo.OnDiskPath == PluginTemplate.OnDiskPath
```

<a id="sym-335218"></a>

## UPluginToolset::ListEnabledPlugins

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 115 · function

```
TArray<FString> UPluginToolset::ListEnabledPlugins()
```

AST · строки 115–124

```
117 Объявляет — TArray<FString> Names;
118 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPlugins())
120   Вызывает Names.Add(Plugin->GetName())
122 Вызывает Names.Sort()
123 Возвращает Names
```

<a id="sym-335219"></a>

## UPluginToolset::ListDiscoveredPlugins

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 126 · function

```
TArray<FString> UPluginToolset::ListDiscoveredPlugins()
```

AST · строки 126–135

```
128 Объявляет — TArray<FString> Names;
129 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
131   Вызывает Names.Add(Plugin->GetName())
133 Вызывает Names.Sort()
134 Возвращает Names
```

<a id="sym-335220"></a>

## UPluginToolset::GetPluginInfo

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 137 · function

```
FPluginToolsetInfo UPluginToolset::GetPluginInfo(const FString & PluginName)
```

AST · строки 137–157

```
139 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
140 Если (!Plugin.IsValid())
142   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
143   Возвращает FPluginToolsetInfo()
146 Объявляет — const FPluginDescriptor& Desc = Plugin->GetDescriptor();
148 Объявляет — FPluginToolsetInfo Info;
149 Записывает в Info.Description значение Desc.Description
150 Записывает в Info.Version значение Desc.Version
151 Записывает в Info.VersionName значение Desc.VersionName
152 Записывает в Info.BaseDir значение Plugin->GetBaseDir()
153 Записывает в Info.ContentDir значение Plugin->GetContentDir()
154 Записывает в Info.DescriptorPath значение Plugin->GetDescriptorFileName()
155 Записывает в Info.MountedAssetPath значение Plugin->GetMountedAssetPath()
156 Возвращает Info
```

<a id="sym-335221"></a>

## UPluginToolset::GetPluginDependencies

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 159 · function

```
TArray<FPluginDependencyToolsetInfo> UPluginToolset::GetPluginDependencies(const FString & PluginName)
```

AST · строки 159–177

```
161 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
162 Если (!Plugin.IsValid())
164   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
165   Возвращает {}
168 Объявляет — TArray<FPluginDependencyToolsetInfo> Result;
169 Перебор — for (const FPluginReferenceDescriptor& Ref : Plugin->GetDescriptor().Plugins)
171   Объявляет — FPluginDependencyToolsetInfo& Entry = Result.AddDefaulted_GetRef();
172   Записывает в Entry.Name значение Ref.Name
173   Записывает в Entry.bOptional значение Ref.bOptional
174   Записывает в Entry.bEnabled значение Ref.bEnabled
176 Возвращает Result
```

<a id="sym-335222"></a>

## UPluginToolset::GetPluginDependents

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 179 · function

```
TArray<FString> UPluginToolset::GetPluginDependents(const FString & PluginName)
```

AST · строки 179–201

```
181 Если (!IPluginManager::Get().FindPlugin(PluginName).IsValid())
183   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
184   Возвращает {}
187 Объявляет — TArray<FString> Result;
188 Перебор — for (const TSharedRef<IPlugin>& Candidate : IPluginManager::Get().GetDiscoveredPlugins())
190   Перебор — for (const FPluginReferenceDescriptor& Ref : Candidate->GetDescriptor().Plugins)
192     Если (Ref.Name == PluginName)
194       Вызывает Result.Add(Candidate->GetName())
195       Выходит из ближайшего цикла или switch — break;
199 Вызывает Result.Sort()
200 Возвращает Result
```

<a id="sym-335223"></a>

## UPluginToolset::IsEnabled

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 203 · function

```
bool UPluginToolset::IsEnabled(const FString & PluginName)
```

AST · строки 203–212

```
205 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
206 Если (!Plugin.IsValid())
208   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
209   Возвращает false
211 Возвращает Plugin->IsEnabled()
```

<a id="sym-335224"></a>

## UPluginToolset::GetPluginForAsset

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 214 · function

```
FString UPluginToolset::GetPluginForAsset(const FString & AssetPath)
```

AST · строки 214–226

```
216 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPluginsWithContent())
218   Объявляет — const FString MountedPath = Plugin->GetMountedAssetPath();
219   Если (!MountedPath.IsEmpty() && AssetPath.StartsWith(MountedPath))
221     Возвращает Plugin->GetName()
224 Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("No plugin contains asset: %s"),*AssetPath))
225 Возвращает FString()
```

<a id="sym-335225"></a>

## UPluginToolset::GetPluginTemplateDescriptions

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 230 · function

```
TArray<FPluginTemplateDescriptionToolsetInfo> UPluginToolset::GetPluginTemplateDescriptions()
```

AST · строки 230–253

```
232 Объявляет — TArray<FPluginTemplateDescriptionToolsetInfo> ToolsetResult;
233 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
235   Объявляет — const IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
237   Объявляет — const TArray<TSharedRef<FPluginTemplateDescription>>& DefaultDescriptions = PluginEditor.GetDefaultPluginTemplates();
238   Объявляет — const TArray<TSharedRef<FPluginTemplateDescription>>& AddedDescriptions = PluginEditor.GetAddedPluginTemplates();
240   Вызывает ToolsetResult.Reserve(DefaultDescriptions.Num() + AddedDescriptions.Num())
242   Перебор — for (const TSharedRef<FPluginTemplateDescription>& Description : DefaultDescriptions)
244     Вызывает ToolsetResult.Emplace(UE::PluginToolset::Private::ToToolsetTemplateDescription(*Description))
246   Перебор — for (const TSharedRef<FPluginTemplateDescription>& Description : AddedDescriptions)
248     Вызывает ToolsetResult.Emplace(UE::PluginToolset::Private::ToToolsetTemplateDescription(*Description))
252 Возвращает ToolsetResult
```

<a id="sym-335226"></a>

## UPluginToolset::FindPluginTemplateDescriptionForToolsetInfo

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 255 · function

```
TSharedPtr<FPluginTemplateDescription> UPluginToolset::FindPluginTemplateDescriptionForToolsetInfo(const FPluginTemplateDescriptionToolsetInfo & PluginTemplateInfo)
```

AST · строки 255–280

```
258 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
260   Объявляет — const IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
262   Объявляет — const TArray<TSharedRef<FPluginTemplateDescription>>& DefaultDescriptions = PluginEditor.GetDefaultPluginTemplates();
263   Перебор — for (const TSharedRef<FPluginTemplateDescription>& Description : DefaultDescriptions)
265     Если (UE::PluginToolset::Private::ToolsetTemplateDescriptionMatches(PluginTemplateInfo, *Description))
267       Возвращает Description
270   Объявляет — const TArray<TSharedRef<FPluginTemplateDescription>>& AddedDescriptions = PluginEditor.GetAddedPluginTemplates();
271   Перебор — for (const TSharedRef<FPluginTemplateDescription>& Description : AddedDescriptions)
273     Если (UE::PluginToolset::Private::ToolsetTemplateDescriptionMatches(PluginTemplateInfo, *Description))
275       Возвращает Description
279 Возвращает TSharedPtr<FPluginTemplateDescription>()
```

<a id="sym-335227"></a>

## UPluginToolset::GeneratePluginFolderPath

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 284 · function

```
FString UPluginToolset::GeneratePluginFolderPath(FPluginTemplateDescription & PluginTemplate,bool bPlaceInEngine)
```

AST · строки 284–293

```
286 Объявляет — FString PluginFolderPath = bPlaceInEngine ? IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::EnginePluginsDir()) : IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectPluginsDir());
289 Вызывает FPaths::MakePlatformFilename(PluginFolderPath)
290 Вызывает PluginTemplate.UpdatePathWhenTemplateSelected(PluginFolderPath)
292 Возвращает PluginFolderPath
```

<a id="sym-335228"></a>

## UPluginToolset::ValidateNewPluginNameAndLocationInternal

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 295 · function

```
bool UPluginToolset::ValidateNewPluginNameAndLocationInternal(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,FPluginTemplateDescription & PluginTemplate,FString & OutAbsolutePluginLocation)
```

AST · строки 295–324

```
302 Если (bPlaceInEngine && !PluginTemplate.bCanBePlacedInEngine)
304   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin template %s cannot be placed in engine as requested."), *PluginTemplate.Name.ToString()))
305   Возвращает false
308 Записывает в OutAbsolutePluginLocation значение GeneratePluginFolderPath(PluginTemplate, bPlaceInEngine) / RelativePluginLocation
310 Объявляет — FText FailReason;
311 Если (!FPluginUtils::ValidateNewPluginNameAndLocation(PluginName, OutAbsolutePluginLocation, &FailReason))
313   Вызывает UE::PluginToolset::Private::RaiseError(FailReason.ToString())
314   Возвращает false
316 Объявляет — const FString PluginFilePath = FPluginUtils::GetPluginFilePath(OutAbsolutePluginLocation, PluginName);
318 Если (!PluginTemplate.ValidatePathForPlugin(PluginFilePath, FailReason))
320   Вызывает UE::PluginToolset::Private::RaiseError(FailReason.ToString())
321   Возвращает false
323 Возвращает true
```

<a id="sym-335229"></a>

## UPluginToolset::IsPluginCreationAllowed

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 326 · function

```
bool UPluginToolset::IsPluginCreationAllowed()
```

AST · строки 326–336

```
328 Объявляет — bool bCreateEnabled = true;
329 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanCreatePluginsFromBrowser"), bCreateEnabled, GEditorIni)
330 Если (!bCreateEnabled)
332   Вызывает UE::PluginToolset::Private::RaiseError(TEXT("Plugin creation is disabled in Editor Settings."))
333   Возвращает false
335 Возвращает true
```

<a id="sym-335230"></a>

## UPluginToolset::ValidateNewPluginNameAndLocation

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 338 · function

```
bool UPluginToolset::ValidateNewPluginNameAndLocation(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,const FPluginTemplateDescriptionToolsetInfo & TemplateInfo)
```

AST · строки 338–354

```
344 Объявляет — TSharedPtr<FPluginTemplateDescription> Template = FindPluginTemplateDescriptionForToolsetInfo(TemplateInfo);
345 Если (!Template.IsValid())
347   Вызывает UE::PluginToolset::Private::RaiseError(TEXT("Could not find a plugin template matching the provided TemplateInfo."))
348   Возвращает false
351 Объявляет — FString AbsolutePluginLocationUnused;
352 Возвращает ValidateNewPluginNameAndLocationInternal(PluginName, RelativePluginLocation, bPlaceInEngine, *Template, AbsolutePluginLocationUnused)
```

<a id="sym-335231"></a>

## UPluginToolset::CreatePlugin

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 356 · function

```
FString UPluginToolset::CreatePlugin(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,const FPluginTemplateDescriptionToolsetInfo & TemplateInfo,const FString & Description)
```

AST · строки 356–410

```
363 Если (!IsPluginCreationAllowed())
365   Возвращает FString()
367 Объявляет — TSharedPtr<FPluginTemplateDescription> Template = FindPluginTemplateDescriptionForToolsetInfo(TemplateInfo);
368 Если (!Template.IsValid())
370   Вызывает UE::PluginToolset::Private::RaiseError(TEXT("Could not find a plugin template matching the provided TemplateInfo."))
371   Возвращает FString()
374 Объявляет — FString AbsolutePluginLocation;
375 Если (!ValidateNewPluginNameAndLocationInternal(PluginName, RelativePluginLocation, bPlaceInEngine, *Template, AbsolutePluginLocation))
378   Возвращает FString()
381 Объявляет — FPluginUtils::FNewPluginParamsWithDescriptor CreationParams;
382 Вызывает CreationParams.TemplateFolders.Add(Template->OnDiskPath)
383 Записывает в CreationParams.Descriptor.bCanContainContent значение Template->bCanContainContent
384 Записывает в CreationParams.Descriptor.FriendlyName значение PluginName
385 Записывает в CreationParams.Descriptor.Version значение 1
386 Записывает в CreationParams.Descriptor.VersionName значение TEXT("1.0")
387 Записывает в CreationParams.Descriptor.Category значение TEXT("Other")
388 Записывает в CreationParams.Descriptor.Description значение Description
389 Записывает в CreationParams.PostCreatePythonScriptPath значение Template->PostCreatePythonScriptPath
390 Записывает в CreationParams.PostCreatePythonScriptArguments значение Template->PostCreatePythonScriptArguments
392 Вызывает Template->CustomizeDescriptorBeforeCreation(CreationParams.Descriptor)
394 Объявляет — FText FailReason;
395 Объявляет — FPluginUtils::FLoadPluginParams LoadParams;
396 Записывает в LoadParams.bEnablePluginInProject значение true
397 Записывает в LoadParams.bUpdateProjectPluginSearchPath значение true
398 Записывает в LoadParams.OutFailReason значение &FailReason
400 Объявляет — TSharedPtr<IPlugin> NewPlugin = FPluginUtils::CreateAndLoadNewPlugin( PluginName, AbsolutePluginLocation, CreationParams, LoadParams);
402 Если (!NewPlugin.IsValid())
404   Вызывает UE::PluginToolset::Private::RaiseError(FailReason.ToString())
405   Возвращает FString()
408 Вызывает Template->OnPluginCreated(NewPlugin)
409 Возвращает NewPlugin->GetDescriptorFileName()
```

<a id="sym-335232"></a>

## UPluginToolset::IsPluginModificationAllowed

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 414 · function

```
bool UPluginToolset::IsPluginModificationAllowed()
```

AST · строки 414–424

```
416 Объявляет — bool bValue = true;
417 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanModifyPluginsFromBrowser"), bValue, GEditorIni)
418 Если (!bValue)
420   Вызывает UE::PluginToolset::Private::RaiseError(TEXT("Plugin modification is disabled in Editor Settings."))
421   Возвращает false
423 Возвращает true
```

<a id="sym-335233"></a>

## UPluginToolset::SetPluginEnabled

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 426 · function

```
void UPluginToolset::SetPluginEnabled(const FString & PluginName,bool bEnabled)
```

AST · строки 426–442

```
428 Если (!IsPluginModificationAllowed())
430   Завершает вызов без значения
432 Если (!IPluginManager::Get().FindPlugin(PluginName).IsValid())
434   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
435   Завершает вызов без значения
437 Объявляет — FText FailReason;
438 Если (!IProjectManager::Get().SetPluginEnabled(PluginName, bEnabled, FailReason))
440   Вызывает UE::PluginToolset::Private::RaiseError(FailReason.ToString())
```

<a id="sym-335234"></a>

## UPluginToolset::GetPluginDescriptor

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 446 · function

```
FPluginDescriptorToolsetInfo UPluginToolset::GetPluginDescriptor(const FString & PluginName)
```

AST · строки 446–473

```
448 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
449 Если (!Plugin.IsValid())
451   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
452   Возвращает FPluginDescriptorToolsetInfo()
455 Объявляет — const FPluginDescriptor& Desc = Plugin->GetDescriptor();
457 Объявляет — FPluginDescriptorToolsetInfo Info;
458 Записывает в Info.FriendlyName значение Desc.FriendlyName
459 Записывает в Info.Description значение Desc.Description
460 Записывает в Info.Category значение Desc.Category
461 Записывает в Info.VersionName значение Desc.VersionName
462 Записывает в Info.Version значение Desc.Version
463 Записывает в Info.CreatedBy значение Desc.CreatedBy
464 Записывает в Info.CreatedByURL значение Desc.CreatedByURL
465 Записывает в Info.DocsURL значение Desc.DocsURL
466 Записывает в Info.MarketplaceURL значение Desc.MarketplaceURL
467 Записывает в Info.SupportURL значение Desc.SupportURL
468 Записывает в Info.bCanContainContent значение Desc.bCanContainContent
469 Записывает в Info.bIsBetaVersion значение Desc.bIsBetaVersion
470 Записывает в Info.bIsExperimentalVersion значение Desc.bIsExperimentalVersion
471 Записывает в Info.bIsSealed значение Desc.bIsSealed
472 Возвращает Info
```

<a id="sym-335235"></a>

## UPluginToolset::UpdatePluginDescriptor

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 475 · function

```
void UPluginToolset::UpdatePluginDescriptor(const FString & PluginName,const FPluginDescriptorToolsetInfo & NewDescriptor)
```

AST · строки 475–501

```
477 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
478 Если (!Plugin.IsValid())
480   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
481   Завершает вызов без значения
484 Объявляет — FPluginDescriptor UpdatedDescriptor = Plugin->GetDescriptor();
485 Записывает в UpdatedDescriptor.FriendlyName значение NewDescriptor.FriendlyName
486 Записывает в UpdatedDescriptor.Description значение NewDescriptor.Description
487 Записывает в UpdatedDescriptor.Category значение NewDescriptor.Category
488 Записывает в UpdatedDescriptor.VersionName значение NewDescriptor.VersionName
489 Записывает в UpdatedDescriptor.Version значение NewDescriptor.Version
490 Записывает в UpdatedDescriptor.CreatedBy значение NewDescriptor.CreatedBy
491 Записывает в UpdatedDescriptor.CreatedByURL значение NewDescriptor.CreatedByURL
492 Записывает в UpdatedDescriptor.DocsURL значение NewDescriptor.DocsURL
493 Записывает в UpdatedDescriptor.MarketplaceURL значение NewDescriptor.MarketplaceURL
494 Записывает в UpdatedDescriptor.SupportURL значение NewDescriptor.SupportURL
495 Записывает в UpdatedDescriptor.bCanContainContent значение NewDescriptor.bCanContainContent
496 Записывает в UpdatedDescriptor.bIsBetaVersion значение NewDescriptor.bIsBetaVersion
497 Записывает в UpdatedDescriptor.bIsExperimentalVersion значение NewDescriptor.bIsExperimentalVersion
498 Записывает в UpdatedDescriptor.bIsSealed значение NewDescriptor.bIsSealed
500 Вызывает UE::PluginToolset::Private::UpdateDescriptorInternal(*Plugin, UpdatedDescriptor)
```

<a id="sym-335236"></a>

## UPluginToolset::AddPluginDependency

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 503 · function

```
void UPluginToolset::AddPluginDependency(const FString & PluginName,const FString & DependencyName,bool bOptional,bool bEnabled)
```

AST · строки 503–535

```
505 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
506 Если (!Plugin.IsValid())
508   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
509   Завершает вызов без значения
512 Объявляет — FPluginDescriptor UpdatedDescriptor = Plugin->GetDescriptor();
514 Перебор — for (const FPluginReferenceDescriptor& Existing : UpdatedDescriptor.Plugins)
516   Если (Existing.Name == DependencyName)
518     Если (Existing.bOptional == bOptional && Existing.bEnabled == bEnabled)
520       Завершает вызов без значения
522     Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf( TEXT("Dependency '%s' already exists with different settings in plugin '%s'."), *DependencyName, *PluginName))
525     Завершает вызов без значения
529 Объявляет — FPluginReferenceDescriptor& NewDep = UpdatedDescriptor.Plugins.AddDefaulted_GetRef();
530 Записывает в NewDep.Name значение DependencyName
531 Записывает в NewDep.bOptional значение bOptional
532 Записывает в NewDep.bEnabled значение bEnabled
534 Вызывает UE::PluginToolset::Private::UpdateDescriptorInternal(*Plugin, UpdatedDescriptor)
```

<a id="sym-335237"></a>

## UPluginToolset::RemovePluginDependency

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 537 · function

```
void UPluginToolset::RemovePluginDependency(const FString & PluginName,const FString & DependencyName)
```

AST · строки 537–559

```
539 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
540 Если (!Plugin.IsValid())
542   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf(TEXT("Plugin could not be found: %s"), *PluginName))
543   Завершает вызов без значения
546 Объявляет — FPluginDescriptor UpdatedDescriptor = Plugin->GetDescriptor();
548 Объявляет — const int32 RemovedCount = UpdatedDescriptor.Plugins.RemoveAll( [&DependencyName](const FPluginReferenceDescriptor& Ref) { return Ref.Name == DependencyName; });
551 Если (RemovedCount == 0)
553   Вызывает UE::PluginToolset::Private::RaiseError(FString::Printf( TEXT("Dependency '%s' not found in plugin '%s'."), *DependencyName, *PluginName))
555   Завершает вызов без значения
558 Вызывает UE::PluginToolset::Private::UpdateDescriptorInternal(*Plugin, UpdatedDescriptor)
```

<a id="sym-335238"></a>

## UPluginToolset::RemovePluginDependency::__anon4fbf5fc30102

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.cpp, строка 549 · function

```
UPluginToolset::RemovePluginDependency::__anon4fbf5fc30102(const FPluginReferenceDescriptor& Ref)
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [&DependencyName]
549 Возвращает Ref.Name == DependencyName
```

<a id="sym-335239"></a>

## UPluginToolset::ListEnabledPlugins

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 170 · prototype

```
TArray<FString> UPluginToolset::ListEnabledPlugins()
```

[Разбор связанной реализации](symbols-0336.md#sym-335218)

Комментарий исходника

```
Lists the names of all enabled plugins, sorted alphabetically.
@return Sorted array of enabled plugin names.
```

<a id="sym-335240"></a>

## UPluginToolset::ListDiscoveredPlugins

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 177 · prototype

```
TArray<FString> UPluginToolset::ListDiscoveredPlugins()
```

[Разбор связанной реализации](symbols-0336.md#sym-335219)

Комментарий исходника

```
Lists the names of all discovered plugins (enabled and disabled), sorted alphabetically.
@return Sorted array of discovered plugin names.
```

<a id="sym-335241"></a>

## UPluginToolset::GetPluginInfo

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 186 · prototype

```
FPluginToolsetInfo UPluginToolset::GetPluginInfo(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335220)

Комментарий исходника

```
Gets metadata for a discovered plugin, including description, version, base directory,
content directory, descriptor path, and mounted asset path.
@param PluginName The name of the plugin.
@return Metadata for the plugin.
```

<a id="sym-335242"></a>

## UPluginToolset::IsEnabled

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 194 · prototype

```
bool UPluginToolset::IsEnabled(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335223)

Комментарий исходника

```
Checks whether a discovered plugin is currently enabled.
@param PluginName The name of the plugin.
@return True if the plugin is enabled, false if it is disabled.
```

<a id="sym-335243"></a>

## UPluginToolset::GetPluginDependencies

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 202 · prototype

```
TArray<FPluginDependencyToolsetInfo> UPluginToolset::GetPluginDependencies(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335221)

Комментарий исходника

```
Returns the dependency entries from a plugin's Plugins array in its .uplugin file.
@param PluginName The name of the plugin.
@return Array of dependency entries declared in the plugin's .uplugin file.
```

<a id="sym-335244"></a>

## UPluginToolset::GetPluginDependents

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 210 · prototype

```
TArray<FString> UPluginToolset::GetPluginDependents(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335222)

Комментарий исходника

```
Returns the names of all discovered plugins that declare a dependency on the given plugin.
@param PluginName The name of the plugin to search for as a dependency target.
@return Sorted array of plugin names that list the given plugin in their Plugins array.
```

<a id="sym-335245"></a>

## UPluginToolset::GetPluginForAsset

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 219 · prototype

```
FString UPluginToolset::GetPluginForAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0336.md#sym-335224)

Комментарий исходника

```
Returns the name of the enabled plugin whose content mount point contains the given asset path.
Accepts full asset paths or mount point prefixes (e.g. /PluginName/ or /Game/Path/To/Asset).
@param AssetPath The asset or mount point path to look up.
@return The name of the plugin that owns the asset.
```

<a id="sym-335246"></a>

## UPluginToolset::GetPluginTemplateDescriptions

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 228 · prototype

```
TArray<FPluginTemplateDescriptionToolsetInfo> UPluginToolset::GetPluginTemplateDescriptions()
```

[Разбор связанной реализации](symbols-0336.md#sym-335225)

Комментарий исходника

```
Returns the list of available plugin templates. Pass one of the results to CreatePlugin
to create a new plugin from that template.
@return Array of available plugin template descriptors.
```

<a id="sym-335247"></a>

## UPluginToolset::IsPluginCreationAllowed

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 237 · prototype

```
bool UPluginToolset::IsPluginCreationAllowed()
```

[Разбор связанной реализации](symbols-0336.md#sym-335229)

Комментарий исходника

```
Checks whether the editor settings permit plugin creation from the plugin browser.
@return True if plugin creation is allowed, false if it is disabled in Editor Settings.
```

<a id="sym-335248"></a>

## UPluginToolset::ValidateNewPluginNameAndLocation

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 251 · prototype

```
bool UPluginToolset::ValidateNewPluginNameAndLocation(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,const FPluginTemplateDescriptionToolsetInfo & TemplateInfo)
```

[Разбор связанной реализации](symbols-0336.md#sym-335230)

Комментарий исходника

```
Validates that PluginName and RelativePluginLocation are acceptable for a new plugin.
@param PluginName The proposed plugin name.
@param RelativePluginLocation Parent directory for the new plugin relative to template's default location.
    This should be empty unless you wish to specify a subdirectory.
@param bPlaceInEngine Use Engine Plugins directory rather than Game Plugins directory location.
    Only some Templates allow placing in Engine. See the TemplateInfo's bCanBePlacedInEngine.
    This should be false unless explicitly requested by the user.
@param TemplateInfo The plugin template to potentially create from.
@return True if the name and location are valid.
```

<a id="sym-335249"></a>

## UPluginToolset::CreatePlugin

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 271 · prototype

```
FString UPluginToolset::CreatePlugin(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,const FPluginTemplateDescriptionToolsetInfo & TemplateInfo,const FString & Description)
```

[Разбор связанной реализации](symbols-0336.md#sym-335231)

Комментарий исходника

```
Creates a new plugin from a template and loads it into the editor.
Use GetPluginTemplateDescriptions to obtain a valid TemplateInfo.
@param PluginName Name for the new plugin.
@param RelativePluginLocation Parent directory for the new plugin relative to template's default location.
    This should be empty unless you wish to specify a subdirectory.
@param bPlaceInEngine Use Engine Plugins directory rather than Game Plugins directory location.
    Only some Templates allow placing in Engine. See the TemplateInfo's bCanBePlacedInEngine.
    This should be false unless explicitly requested by the user.
@param TemplateInfo The plugin template to create from.
@param Description A description for the new plugin.
@return Created plugin's descriptor filename. Empty on failure.
```

<a id="sym-335250"></a>

## UPluginToolset::IsPluginModificationAllowed

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 285 · prototype

```
bool UPluginToolset::IsPluginModificationAllowed()
```

[Разбор связанной реализации](symbols-0336.md#sym-335232)

Комментарий исходника

```
Checks whether the editor settings permit modifying plugins from the plugin browser.
@return True if plugin modification is allowed, false if it is disabled in Editor Settings.
```

<a id="sym-335251"></a>

## UPluginToolset::SetPluginEnabled

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 293 · prototype

```
void UPluginToolset::SetPluginEnabled(const FString & PluginName,bool bEnabled)
```

[Разбор связанной реализации](symbols-0336.md#sym-335233)

Комментарий исходника

```
Enables or disables a plugin in the project config. The change takes effect on the next editor restart.
@param PluginName The name of the plugin.
@param bEnabled True to enable, false to disable.
```

<a id="sym-335252"></a>

## UPluginToolset::GetPluginDescriptor

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 303 · prototype

```
FPluginDescriptorToolsetInfo UPluginToolset::GetPluginDescriptor(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335234)

Комментарий исходника

```
Gets the editable descriptor fields for a discovered plugin.
@param PluginName The name of the plugin.
@return The plugin's current editable descriptor fields.
```

<a id="sym-335253"></a>

## UPluginToolset::UpdatePluginDescriptor

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 313 · prototype

```
void UPluginToolset::UpdatePluginDescriptor(const FString & PluginName,const FPluginDescriptorToolsetInfo & NewDescriptor)
```

[Разбор связанной реализации](symbols-0336.md#sym-335235)

Комментарий исходника

```
Updates a plugin's descriptor fields and writes them to its .uplugin file.
Checks out the file via source control if source control is enabled.
No-ops if the serialized descriptor is unchanged (file is not touched).
@param PluginName The name of the plugin to update.
@param NewDescriptor The new descriptor field values to apply.
```

<a id="sym-335254"></a>

## UPluginToolset::AddPluginDependency

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 325 · prototype

```
void UPluginToolset::AddPluginDependency(const FString & PluginName,const FString & DependencyName,bool bOptional,bool bEnabled)
```

[Разбор связанной реализации](symbols-0336.md#sym-335236)

Комментарий исходника

```
Adds a dependency entry to a plugin's Plugins array in its .uplugin file.
No-ops if a dependency with that name already exists with matching settings.
The dependency plugin does not need to be currently discovered.
@param PluginName The name of the plugin to modify.
@param DependencyName The name of the plugin to add as a dependency.
@param bOptional Whether the dependency is optional.
@param bEnabled Whether the dependency should be enabled.
```

<a id="sym-335255"></a>

## UPluginToolset::RemovePluginDependency

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 333 · prototype

```
void UPluginToolset::RemovePluginDependency(const FString & PluginName,const FString & DependencyName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335237)

Комментарий исходника

```
Removes a dependency entry from a plugin's Plugins array in its .uplugin file.
@param PluginName The name of the plugin to modify.
@param DependencyName The name of the dependency to remove.
```

<a id="sym-335256"></a>

## UPluginToolset::FindPluginTemplateDescriptionForToolsetInfo

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 343 · prototype

```
TSharedPtr<FPluginTemplateDescription> UPluginToolset::FindPluginTemplateDescriptionForToolsetInfo(const FPluginTemplateDescriptionToolsetInfo & PluginTemplateInfo)
```

[Разбор связанной реализации](symbols-0336.md#sym-335226)

Комментарий исходника

```
Resolves a FPluginTemplateDescriptionToolsetInfo to its underlying FPluginTemplateDescription.
@param PluginTemplateInfo The toolset info to look up.
@return The matching template description, or nullptr if no match was found.
```

<a id="sym-335257"></a>

## UPluginToolset::GeneratePluginFolderPath

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 346 · prototype

```
FString UPluginToolset::GeneratePluginFolderPath(FPluginTemplateDescription & PluginTemplate,bool bPlaceInEngine)
```

[Разбор связанной реализации](symbols-0336.md#sym-335227)

<a id="sym-335258"></a>

## UPluginToolset::ValidateNewPluginNameAndLocationInternal

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolset.h, строка 348 · prototype

```
bool UPluginToolset::ValidateNewPluginNameAndLocationInternal(const FString & PluginName,const FString & RelativePluginLocation,const bool bPlaceInEngine,FPluginTemplateDescription & PluginTemplate,FString & OutAbsolutePluginLocation)
```

[Разбор связанной реализации](symbols-0336.md#sym-335228)

<a id="sym-335259"></a>

## FPluginToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolsetModule.cpp, строка 9 · function

```
void FPluginToolsetModule::ShutdownModule()
```

AST · строки 9–14

```
13 Вызывает UToolsetRegistry::UnregisterToolsetClass(UPluginToolset::StaticClass())
```

<a id="sym-335260"></a>

## FPluginToolsetModule::StartupModule

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/PluginToolsetModule.cpp, строка 16 · function

```
void FPluginToolsetModule::StartupModule()
```

AST · строки 16–20

```
19 Вызывает UToolsetRegistry::RegisterToolsetClass(UPluginToolset::StaticClass())
```

<a id="sym-335261"></a>

## __anon169f3d450211::FPluginToolsetTestPluginTemplate::FPluginToolsetTestPluginTemplate

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 32 · function

```
__anon169f3d450211::FPluginToolsetTestPluginTemplate::FPluginToolsetTestPluginTemplate()
```

AST · строки 32–38

```
33 Инициализирует — : FPluginTemplateDescription(FText::FromString(TEXT("PluginToolsetTestPluginTemplate")), FText::FromString(TEXT("Plugin template for testing creating plugins")), IPluginManager::Get().FindPlugin(TEXT("PluginToolset"))->GetBaseDir() / TEXT("TestPluginTemplate"), false, EHostType::Editor)
37 Пустое тело функции.
```

<a id="sym-335262"></a>

## __anon169f3d450211::FPluginToolsetTestPluginTemplate::CustomizeDescriptorBeforeCreation

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 40 · function

```
void __anon169f3d450211::FPluginToolsetTestPluginTemplate::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

Выполняет присваивание Descriptor.bExplicitlyLoaded из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Descriptor.bExplicitlyLoaded значение true
```

<a id="sym-335263"></a>

## ExpectNoException

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 53 · function

```
BEGIN_DEFINE_SPEC (FPluginToolsetSpec,TEXT ("AI.Toolsets.PluginToolset"),TestFlags)void ExpectNoException()
```

AST · строки 53–58

```
55 Вызывает check(ExceptionHandler.IsValid())
56 Вызывает TestEqual(TEXT("Error"), *ExceptionHandler->GetException(), TEXT(""))
57 Вызывает ExceptionHandler.Reset()
```

<a id="sym-335264"></a>

## ExpectExceptionContains

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 62 · function

```
void ExpectExceptionContains(const FString & ErrorMessage)
```

AST · строки 62–68

```
64 Вызывает check(ExceptionHandler.IsValid())
65 Вызывает TestTrue(*FString::Printf(TEXT("Error contains '%s'"), *ErrorMessage), ExceptionHandler->GetException().Contains(ErrorMessage))
67 Вызывает ExceptionHandler.Reset()
```

<a id="sym-335265"></a>

## ExpectException

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 71 · function

```
void ExpectException()
```

AST · строки 71–76

```
73 Вызывает check(ExceptionHandler.IsValid())
74 Вызывает TestNotEqual(TEXT("Has Error"), *ExceptionHandler->GetException(), TEXT(""))
75 Вызывает ExceptionHandler.Reset()
```

<a id="sym-335266"></a>

## AddTestTemplateDescription

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 79 · function

```
void AddTestTemplateDescription()
```

AST · строки 79–91

```
81 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
83   Если (!TestTemplate.IsValid())
85     Записывает в TestTemplate значение MakeShareable(new FPluginToolsetTestPluginTemplate())
87   Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
89   Вызывает PluginEditor.RegisterPluginTemplate(TestTemplate.ToSharedRef())
```

<a id="sym-335267"></a>

## RemoveTestTemplateDescription

Plugins/Experimental/Toolsets/PluginToolset/Source/PluginToolset/Private/Tests/PluginToolsetTest.cpp, строка 93 · function

```
void RemoveTestTemplateDescription()
```

AST · строки 93–104

```
95 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
97   Если (ensure(TestTemplate.IsValid()))
99     Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
101     Вызывает PluginEditor.UnregisterPluginTemplate(TestTemplate.ToSharedRef())
```

<a id="sym-335268"></a>

## USemanticSearchAsyncResult::SetValue

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchAsyncResult.h, строка 18 · function

```
bool USemanticSearchAsyncResult::SetValue(const TArray<FSemanticSearchResult> & InValue)
```

AST · строки 18–21

```
20 Возвращает MaybeBroadcastSuccessfulCompletion(TArray<FSemanticSearchResult>(InValue), Value)
```

<a id="sym-335269"></a>

## USemanticSearchAsyncResult::SetValue

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchAsyncResult.h, строка 23 · function

```
bool USemanticSearchAsyncResult::SetValue(TArray<FSemanticSearchResult> && InValue)
```

AST · строки 23–26

```
25 Возвращает MaybeBroadcastSuccessfulCompletion(MoveTemp(InValue), Value)
```

<a id="sym-335270"></a>

## UE::SemanticSearchToolset::ExpandClassFilter

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.cpp, строка 13 · function

```
int32 UE::SemanticSearchToolset::ExpandClassFilter(const TArray<UClass * > & ClassFilter,const TSet<FName> & SupportedClassNames,TSet<FName> & OutAllowedShortNames)
```

AST · строки 13–55

```
18 Если (ClassFilter.IsEmpty())
20   Возвращает 0
23 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
26 Объявляет — int32 Unresolved = 0;
27 Перебор — for (const UClass* Class : ClassFilter)
29   Если (!Class)
31     Операция — ++Unresolved
32     Переходит к следующей итерации — continue;
34   Объявляет — TSet<FTopLevelAssetPath> Derived;
35   Вызывает AssetRegistry.GetDerivedClassNames( { Class->GetClassPathName() }, TSet<FTopLevelAssetPath>(), Derived)
38   Объявляет — bool bAnyIntersected = false;
39   Перебор — for (const FTopLevelAssetPath& Path : Derived)
41     Объявляет — const FName ShortName = Path.GetAssetName();
42     Если (SupportedClassNames.Contains(ShortName))
44       Вызывает OutAllowedShortNames.Add(ShortName)
45       Записывает в bAnyIntersected значение true
48   Если (!bAnyIntersected)
50     Операция — ++Unresolved
54 Возвращает Unresolved
```

<a id="sym-335271"></a>

## UE::SemanticSearchToolset::MatchesPathRegex

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.cpp, строка 57 · function

```
bool UE::SemanticSearchToolset::MatchesPathRegex(const FString & SoftObjectPath,const TArray<FRegexPattern> & CompiledPatterns)
```

AST · строки 57–73

```
59 Если (CompiledPatterns.IsEmpty())
61   Возвращает true
64 Перебор — for (const FRegexPattern& Pattern : CompiledPatterns)
66   Объявляет — FRegexMatcher Matcher(Pattern, SoftObjectPath);
67   Если (Matcher.FindNext())
69     Возвращает true
72 Возвращает false
```

<a id="sym-335272"></a>

## UE::SemanticSearchToolset::CompileRegexPatterns

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.cpp, строка 75 · function

```
int32 UE::SemanticSearchToolset::CompileRegexPatterns(const TArray<FString> & RegexStrings,TArray<FRegexPattern> & OutPatterns)
```

AST · строки 75–92

```
77 Объявляет — int32 FailedCount = 0;
78 Вызывает OutPatterns.Reserve(OutPatterns.Num() + RegexStrings.Num())
79 Перебор — for (const FString& RegexString : RegexStrings)
81   Если (RegexString.IsEmpty())
83     Операция — ++FailedCount
84     Переходит к следующей итерации — continue;
89   Вызывает OutPatterns.Emplace(RegexString)
91 Возвращает FailedCount
```

<a id="sym-335273"></a>

## UE::SemanticSearchToolset::ExpandClassFilter

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.h, строка 18 · prototype

```
int32 UE::SemanticSearchToolset::ExpandClassFilter(const TArray<UClass * > & ClassFilter,const TSet<FName> & SupportedClassNames,TSet<FName> & OutAllowedShortNames)
```

[Разбор связанной реализации](symbols-0336.md#sym-335270)

Комментарий исходника

```
Resolve user-provided short class names to the set of concrete class short names whose
 assets should be considered, including subclasses.

 @return number of ClassFilter entries that could not be resolved (unknown name, empty string,
   or resolved to a class that isn't in SupportedClassNames). Caller may log this.
```

<a id="sym-335274"></a>

## UE::SemanticSearchToolset::MatchesPathRegex

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.h, строка 26 · prototype

```
bool UE::SemanticSearchToolset::MatchesPathRegex(const FString & SoftObjectPath,const TArray<FRegexPattern> & CompiledPatterns)
```

[Разбор связанной реализации](symbols-0336.md#sym-335271)

Комментарий исходника

```
Returns true if SoftObjectPath matches any of the precompiled regex patterns.
 An empty list accepts any path.
```

<a id="sym-335275"></a>

## UE::SemanticSearchToolset::CompileRegexPatterns

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchFilter.h, строка 33 · prototype

```
int32 UE::SemanticSearchToolset::CompileRegexPatterns(const TArray<FString> & RegexStrings,TArray<FRegexPattern> & OutPatterns)
```

[Разбор связанной реализации](symbols-0336.md#sym-335272)

Комментарий исходника

```
Compile the given regex strings. Invalid patterns are skipped (not added to the output).
 Returns the number of patterns that failed to compile.
```

<a id="sym-335276"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSemanticSearchToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-335277"></a>

## UE::SemanticSearchToolset::Private::BuildCandidateSet

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 34 · function

```
FCandidateSet UE::SemanticSearchToolset::Private::BuildCandidateSet(const TSet<FName> & AllowedClassShortNames,const TArray<FRegexPattern> & CompiledRegexes)
```

AST · строки 34–74

```
38 Объявляет — FCandidateSet Out;
40 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
43 Объявляет — const bool bHasClassFilter = !AllowedClassShortNames.IsEmpty();
45 Вызывает AssetRegistry.EnumerateAllAssets([&](const FAssetData& AssetData) { if (AssetData.IsRedirector()) { return true; } if (!UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(AssetData)) { return true; } if (bHasClassFilter && !AllowedClassShortNames.Contains(AssetData.AssetClassPath.GetAssetName())) { return true; } const FString SoftPath = AssetData.GetSoftObjectPath().ToString(); if (!UE::SemanticSearchToolset::MatchesPathRegex(SoftPath, CompiledRegexes)) { return true; } const int64 ID = UE::SemanticSearch::GetAssetIndexID(AssetData); Out.IDFilter.Add(ID); Out.IDToAsset.Add(ID, AssetData); return true; })
73 Возвращает Out
```

<a id="sym-335278"></a>

## UE::SemanticSearchToolset::Private::BuildCandidateSet::__anone3675c940102

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 46 · function

```
UE::SemanticSearchToolset::Private::BuildCandidateSet::__anone3675c940102(const FAssetData& AssetData)
```

Лямбда AST · строки 46–71

```
45 Захват лямбды — [&]
47 Если (AssetData.IsRedirector())
49   Возвращает true
51 Если (!UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(AssetData))
53   Возвращает true
56 Если (bHasClassFilter && !AllowedClassShortNames.Contains(AssetData.AssetClassPath.GetAssetName()))
58   Возвращает true
61 Объявляет — const FString SoftPath = AssetData.GetSoftObjectPath().ToString();
62 Если (!UE::SemanticSearchToolset::MatchesPathRegex(SoftPath, CompiledRegexes))
64   Возвращает true
67 Объявляет — const int64 ID = UE::SemanticSearch::GetAssetIndexID(AssetData);
68 Вызывает Out.IDFilter.Add(ID)
69 Вызывает Out.IDToAsset.Add(ID, AssetData)
70 Возвращает true
```

<a id="sym-335279"></a>

## UE::SemanticSearchToolset::Private::FCaptionFanIn::FCaptionFanIn

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 91 · function

```
UE::SemanticSearchToolset::Private::FCaptionFanIn::FCaptionFanIn(TSharedRef<FSearchRequest> InRequest)
```

AST · строки 91–94

```
92 Инициализирует — : Request(MoveTemp(InRequest))
93 Пустое тело функции.
```

<a id="sym-335280"></a>

## UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 97 · function

```
void UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions(TSharedRef<FSearchRequest> Request,TArray<UE::SemanticSearch::FHybridSearchResult> && Hits,TMap<int64,FAssetData> && IDToAsset)
```

AST · строки 97–179

```
102 Объявляет — TArray<FSemanticSearchResult> Results;
103 Объявляет — TArray<FAssetData> AssetsToCaption;
104 Вызывает Results.Reserve(Hits.Num())
105 Вызывает AssetsToCaption.Reserve(Hits.Num())
107 Перебор — for (const UE::SemanticSearch::FHybridSearchResult& Hit : Hits)
109   Объявляет — const FAssetData* AssetDataPtr = IDToAsset.Find(Hit.ID);
110   Если (AssetDataPtr == nullptr)
113     Переходит к следующей итерации — continue;
116   Объявляет — FSemanticSearchResult& Out = Results.AddDefaulted_GetRef();
117   Записывает в Out.Path значение AssetDataPtr->GetSoftObjectPath()
118   Записывает в Out.Class значение AssetDataPtr->GetClass(EResolveClass::Yes)
119   Вызывает AssetsToCaption.Add(*AssetDataPtr)
122 Если (Results.IsEmpty())
124   Вызывает Request->AsyncResult->SetValue(MoveTemp(Results))
125   Завершает вызов без значения
128 Объявляет — TSharedRef<FCaptionFanIn> FanIn = MakeShared<FCaptionFanIn>(Request);
129 Объявляет — const int32 NumResults = Results.Num();
130 Записывает в FanIn->Results значение MoveTemp(Results)
134 Записывает в FanIn->Remaining значение NumResults + 1
136 Цикл — for (int32 Index = 0; Index < NumResults; ++Index)
138   Объявляет — const FAssetData& Asset = AssetsToCaption[Index];
139   Объявляет — const int32 CapturedIndex = Index;
140   Объявляет — const bool bDispatched = UE::SemanticSearch::FAssetProcessorManager::Get().GetCaptionData( Asset, [FanIn, CapturedIndex](UE::SemanticSearch::FAssetCaptionResult&& CaptionResult, FString&& Error, UE::SemanticSearch::EAssetIndexFailureReason Reason) mutable { auto Deliver = [FanIn, CapturedIndex, CaptionResult = MoveTemp(CaptionResult), Error = MoveTemp(Error)]() mutable { if (Error.IsEmpty()) { FanIn->Results[CapturedIndex].Caption = MoveTemp(CaptionResult.Caption); } if (--FanIn->Remaining == 0) { FanIn->Request->AsyncResult->SetValue(MoveTemp(FanIn->Results)); } }; if (IsInGameThread()) { Deliver(); } else { AsyncTask(ENamedThreads::GameThread, [Deliver = MoveTemp(Deliver)]() mutable { Deliver(); }); } });
166   Если (!bDispatched)
170     Операция — --FanIn->Remaining
175 Если (--FanIn->Remaining == 0)
177   Вызывает FanIn->Request->AsyncResult->SetValue(MoveTemp(FanIn->Results))
```

<a id="sym-335281"></a>

## UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 143 · function

```
UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202(UE::SemanticSearch::FAssetCaptionResult&& CaptionResult, FString&& Error, UE::SemanticSearch::EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 143–164

```
142 Захват лямбды — [FanIn, CapturedIndex]
144 Объявляет — auto Deliver = [FanIn, CapturedIndex, CaptionResult = MoveTemp(CaptionResult), Error = MoveTemp(Error)]() mutable { if (Error.IsEmpty()) { FanIn->Results[CapturedIndex].Caption = MoveTemp(CaptionResult.Caption); } if (--FanIn->Remaining == 0) { FanIn->Request->AsyncResult->SetValue(MoveTemp(FanIn->Results)); } };
156 Если (IsInGameThread())
158   Вызывает Deliver()
160 Иначе
162   Вызывает AsyncTask(ENamedThreads::GameThread, [Deliver = MoveTemp(Deliver)]() mutable { Deliver(); })
```

<a id="sym-335282"></a>

## UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202::__anone3675c940302

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 145 · function

```
UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202::__anone3675c940302()
```

Лямбда AST · строки 145–154

```
144 Захват лямбды — [FanIn, CapturedIndex, CaptionResult = MoveTemp(CaptionResult), Error = MoveTemp(Error)]
146 Если (Error.IsEmpty())
148   Записывает в FanIn->Results[CapturedIndex].Caption значение MoveTemp(CaptionResult.Caption)
150 Если (--FanIn->Remaining == 0)
152   Вызывает FanIn->Request->AsyncResult->SetValue(MoveTemp(FanIn->Results))
```

<a id="sym-335283"></a>

## UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202::__anone3675c940402

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 162 · function

```
UE::SemanticSearchToolset::Private::BuildResultsAndFetchCaptions::__anone3675c940202::__anone3675c940402()
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [Deliver = MoveTemp(Deliver)]
162 Вызывает Deliver()
```

<a id="sym-335284"></a>

## UE::SemanticSearchToolset::Private::PrepareCandidates

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 184 · function

```
bool UE::SemanticSearchToolset::Private::PrepareCandidates(int32 InK,const TArray<UClass * > & ClassFilter,const TArray<FString> & PathRegexes,USemanticSearchAsyncResult & Result,const TCHAR * ToolName,FCandidateSet & OutCandidates)
```

AST · строки 184–242

```
192 Если (InK <= 0)
194   Вызывает Result.SetError(TEXT("K must be >= 1."))
195   Возвращает false
198 Объявляет — TArray<FRegexPattern> CompiledRegexes;
199 Объявляет — const int32 RegexFailures = CompileRegexPatterns(PathRegexes, CompiledRegexes);
200 Если (RegexFailures > 0)
202   Вызывает UE_LOG(LogSemanticSearchToolset, Warning, TEXT("SemanticSearchToolset::%s: %d path regex(es) were empty and skipped."), ToolName, RegexFailures)
210 Объявляет — TSet<FName> AllowedClassShortNames;
211 Если (!ClassFilter.IsEmpty())
213   Объявляет — const TSet<FName> SupportedClassNames = UE::SemanticSearch::FAssetProcessorManager::Get().GetSupportedClassNames();
216   Объявляет — const int32 Unresolved = ExpandClassFilter(ClassFilter, SupportedClassNames, AllowedClassShortNames);
217   Если (Unresolved > 0)
219     Вызывает UE_LOG(LogSemanticSearchToolset, Warning, TEXT("SemanticSearchToolset::%s: %d ClassFilter entry(ies) were unknown or not indexed."), ToolName, Unresolved)
223   Если (AllowedClassShortNames.IsEmpty())
226     Вызывает Result.SetValue(TArray<FSemanticSearchResult>())
227     Возвращает false
231 Записывает в OutCandidates значение BuildCandidateSet(AllowedClassShortNames, CompiledRegexes)
234 Объявляет — const bool bHasFilter = !AllowedClassShortNames.IsEmpty() || !CompiledRegexes.IsEmpty();
235 Если (bHasFilter && OutCandidates.IDFilter.IsEmpty())
237   Вызывает Result.SetValue(TArray<FSemanticSearchResult>())
238   Возвращает false
241 Возвращает true
```

<a id="sym-335285"></a>

## UE::SemanticSearchToolset::Private::RunSearchWithEmbedding

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 244 · function

```
void UE::SemanticSearchToolset::Private::RunSearchWithEmbedding(TSharedRef<FSearchRequest> Request,TArray<float> && QueryEmbedding,TArray<int64> && IDFilter,TMap<int64,FAssetData> && IDToAsset)
```

AST · строки 244–262

```
250 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().SearchAsync( Request->Query, QueryEmbedding, Request->K, IDFilter, TNumericLimits<float>::Max(), [Request, IDToAsset = MoveTemp(IDToAsset)] (TArray<UE::SemanticSearch::FHybridSearchResult>&& Results) mutable { // SearchAsync guarantees game-thread delivery. BuildResultsAndFetchCaptions(Request, MoveTemp(Results), MoveTemp(IDToAsset)); })
```

<a id="sym-335286"></a>

## UE::SemanticSearchToolset::Private::RunSearchWithEmbedding::__anone3675c940502

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 258 · function

```
UE::SemanticSearchToolset::Private::RunSearchWithEmbedding::__anone3675c940502(TArray<UE::SemanticSearch::FHybridSearchResult>&& Results)
```

Лямбда AST · строки 258–261

```
256 Захват лямбды — [Request, IDToAsset = MoveTemp(IDToAsset)]
260 Вызывает BuildResultsAndFetchCaptions(Request, MoveTemp(Results), MoveTemp(IDToAsset))
```

<a id="sym-335287"></a>

## USemanticSearchToolset::Search

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 265 · function

```
USemanticSearchAsyncResult * USemanticSearchToolset::Search(const FString & Query,const TArray<UClass * > & ClassFilter,const TArray<FString> & PathRegexes,int32 K)
```

AST · строки 265–331

```
271 Объявляет — using namespace UE::SemanticSearchToolset;
272 Объявляет — using namespace UE::SemanticSearchToolset::Private;
274 Объявляет — USemanticSearchAsyncResult* Result = NewObject<USemanticSearchAsyncResult>();
276 Если (Query.IsEmpty())
278   Вызывает Result->SetError(TEXT("Query must be non-empty."))
279   Возвращает Result
282 Объявляет — TSharedPtr<UE::SemanticSearch::IEmbeddingProvider> Provider = UE::SemanticSearch::ISemanticSearchModule::Get().GetEmbeddingProvider();
284 Если (!Provider.IsValid())
286   Вызывает Result->SetError(TEXT("No embedding provider is registered with the SemanticSearch plugin."))
287   Возвращает Result
290 Объявляет — FCandidateSet Candidates;
291 Если (!PrepareCandidates(K, ClassFilter, PathRegexes, *Result, TEXT("Search"), Candidates))
293   Возвращает Result
296 Объявляет — TSharedRef<FSearchRequest> Request = MakeShared<FSearchRequest>();
297 Записывает в Request->AsyncResult значение TStrongObjectPtr<USemanticSearchAsyncResult>(Result)
298 Записывает в Request->Query значение Query
299 Записывает в Request->K значение K
301 Вызывает Provider->GenerateEmbeddingAsync( Query, [Request, IDFilter = MoveTemp(Candidates.IDFilter), IDToAsset = MoveTemp(Candidates.IDToAsset)] (UE::SemanticSearch::FEmbeddingResponse&& Response) mutable { auto Continuation = [Request, Response = MoveTemp(Response), IDFilter = MoveTemp(IDFilter), IDToAsset = MoveTemp(IDToAsset)]() mutable { if (!Response.ErrorMessage.IsEmpty()) { Request->AsyncResult->SetError(FString::Printf( TEXT("Embedding generation failed: %s"), *Response.ErrorMessage)); return; } RunSearchWithEmbedding(Request, MoveTemp(Response.Embedding), MoveTemp(IDFilter), MoveTemp(IDToAsset)); }; if (IsInGameThread()) { Continuation(); } else { AsyncTask(ENamedThreads::GameThread, [Continuation = MoveTemp(Continuation)]() mutable { Continuation(); }); } }, nullptr)
330 Возвращает Result
```

<a id="sym-335288"></a>

## USemanticSearchToolset::Search::__anone3675c940602

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 305 · function

```
USemanticSearchToolset::Search::__anone3675c940602(UE::SemanticSearch::FEmbeddingResponse&& Response)
```

Лямбда AST · строки 305–327

```
303 Захват лямбды — [Request, IDFilter = MoveTemp(Candidates.IDFilter), IDToAsset = MoveTemp(Candidates.IDToAsset)]
306 Объявляет — auto Continuation = [Request, Response = MoveTemp(Response), IDFilter = MoveTemp(IDFilter), IDToAsset = MoveTemp(IDToAsset)]() mutable { if (!Response.ErrorMessage.IsEmpty()) { Request->AsyncResult->SetError(FString::Printf( TEXT("Embedding generation failed: %s"), *Response.ErrorMessage)); return; } RunSearchWithEmbedding(Request, MoveTemp(Response.Embedding), MoveTemp(IDFilter), MoveTemp(IDToAsset)); };
319 Если (IsInGameThread())
321   Вызывает Continuation()
323 Иначе
325   Вызывает AsyncTask(ENamedThreads::GameThread, [Continuation = MoveTemp(Continuation)]() mutable { Continuation(); })
```

<a id="sym-335289"></a>

## USemanticSearchToolset::Search::__anone3675c940602::__anone3675c940702

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 308 · function

```
USemanticSearchToolset::Search::__anone3675c940602::__anone3675c940702()
```

Лямбда AST · строки 308–317

```
306 Захват лямбды — [Request, Response = MoveTemp(Response), IDFilter = MoveTemp(IDFilter), IDToAsset = MoveTemp(IDToAsset)]
309 Если (!Response.ErrorMessage.IsEmpty())
311   Вызывает Request->AsyncResult->SetError(FString::Printf( TEXT("Embedding generation failed: %s"), *Response.ErrorMessage))
313   Завершает вызов без значения
315 Вызывает RunSearchWithEmbedding(Request, MoveTemp(Response.Embedding), MoveTemp(IDFilter), MoveTemp(IDToAsset))
```

<a id="sym-335290"></a>

## USemanticSearchToolset::Search::__anone3675c940602::__anone3675c940802

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 325 · function

```
USemanticSearchToolset::Search::__anone3675c940602::__anone3675c940802()
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [Continuation = MoveTemp(Continuation)]
325 Вызывает Continuation()
```

<a id="sym-335291"></a>

## USemanticSearchToolset::FindSimilar

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 333 · function

```
USemanticSearchAsyncResult * USemanticSearchToolset::FindSimilar(const FSoftObjectPath & AssetPath,const TArray<UClass * > & ClassFilter,const TArray<FString> & PathRegexes,int32 K)
```

AST · строки 333–407

```
339 Объявляет — using namespace UE::SemanticSearchToolset;
340 Объявляет — using namespace UE::SemanticSearchToolset::Private;
342 Объявляет — USemanticSearchAsyncResult* Result = NewObject<USemanticSearchAsyncResult>();
344 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
346 Объявляет — const FAssetData SourceAsset = AssetRegistry.GetAssetByObjectPath(AssetPath);
347 Если (!SourceAsset.IsValid())
349   Вызывает Result->SetError(FString::Printf( TEXT("Asset '%s' could not be found. Expected an object path like '/Game/X/Foo.Foo'."), *AssetPath.ToString()))
352   Возвращает Result
355 Если (UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().VectorCount == 0)
357   Вызывает Result->SetError(TEXT("The SemanticSearch index is empty — nothing to compare against."))
358   Возвращает Result
361 Объявляет — FCandidateSet Candidates;
362 Если (!PrepareCandidates(K, ClassFilter, PathRegexes, *Result, TEXT("FindSimilar"), Candidates))
364   Возвращает Result
367 Объявляет — const int64 SourceID = UE::SemanticSearch::GetAssetIndexID(SourceAsset);
370 Вызывает Candidates.IDFilter.Remove(SourceID)
371 Вызывает Candidates.IDToAsset.Remove(SourceID)
375 Если (Candidates.IDFilter.IsEmpty())
377   Вызывает Result->SetValue(TArray<FSemanticSearchResult>())
378   Возвращает Result
381 Объявляет — TSharedRef<FSearchRequest> Request = MakeShared<FSearchRequest>();
382 Записывает в Request->AsyncResult значение TStrongObjectPtr<USemanticSearchAsyncResult>(Result)
384 Записывает в Request->Query значение FString()
385 Записывает в Request->K значение K
387 Вызывает UE::SemanticSearch::FHybridSearchIndex::Get().ExtractEmbeddingsAsync( { SourceID }, [Request, AssetPath, IDFilter = MoveTemp(Candidates.IDFilter), IDToAsset = MoveTemp(Candidates.IDToAsset)] (TArray<int64>&& IDs, TArray<float>&& Vectors, int32 Dimension) mutable { // ExtractEmbeddingsAsync guarantees game-thread delivery. if (Dimension <= 0 || IDs.IsEmpty()) { Request->AsyncResult->SetError(FString::Printf( TEXT("Asset '%s' is not in the SemanticSearch index."), *AssetPath.ToString())); return; } // One ID requested → the first Dimension floats are our source embedding. TArray<float> Embedding(Vectors.GetData(), Dimension); RunSearchWithEmbedding(Request, MoveTemp(Embedding), MoveTemp(IDFilter), MoveTemp(IDToAsset)); })
406 Возвращает Result
```

<a id="sym-335292"></a>

## USemanticSearchToolset::FindSimilar::__anone3675c940902

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.cpp, строка 391 · function

```
USemanticSearchToolset::FindSimilar::__anone3675c940902(TArray<int64>&& IDs, TArray<float>&& Vectors, int32 Dimension)
```

Лямбда AST · строки 391–404

```
389 Захват лямбды — [Request, AssetPath, IDFilter = MoveTemp(Candidates.IDFilter), IDToAsset = MoveTemp(Candidates.IDToAsset)]
393 Если (Dimension <= 0 || IDs.IsEmpty())
395   Вызывает Request->AsyncResult->SetError(FString::Printf( TEXT("Asset '%s' is not in the SemanticSearch index."), *AssetPath.ToString()))
397   Завершает вызов без значения
401 Объявляет — TArray<float> Embedding(Vectors.GetData(), Dimension);
402 Вызывает RunSearchWithEmbedding(Request, MoveTemp(Embedding), MoveTemp(IDFilter), MoveTemp(IDToAsset))
```

<a id="sym-335293"></a>

## USemanticSearchToolset::Search

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.h, строка 56 · prototype

```
USemanticSearchAsyncResult * USemanticSearchToolset::Search(const FString & Query,const TArray<UClass * > & ClassFilter,const TArray<FString> & PathRegexes,int32 K=10)
```

[Разбор связанной реализации](symbols-0336.md#sym-335287)

Комментарий исходника

```
Run a semantic search over the Content Browser assets indexed by the SemanticSearch plugin.

@param Query        Natural-language query. Must be non-empty.
@param ClassFilter  If non-empty, array of classes to filter by (provide full ref path of the class).
                    Passing a base class covers all its subclasses. The SemanticSearch index currently 
 				   covers these base classes: Blueprint, StaticMesh, SkeletalMesh, Texture, 
					   Material, MaterialInstance. Pass an empty array to consider all indexed classes.
@param PathRegexes  If non-empty, only assets whose soft object path matches at least one of
                    these regular expressions are considered (e.g. "^/Game/Blueprints/.*").
                    Pass an empty array to consider all indexed paths.
@param K            Maximum number of results to return. Must be >= 1. Defaults to 10.
@return             Array of FSemanticSearchResult sorted by relevance (highest Score first)
```

<a id="sym-335294"></a>

## USemanticSearchToolset::FindSimilar

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolset.h, строка 75 · prototype

```
USemanticSearchAsyncResult * USemanticSearchToolset::FindSimilar(const FSoftObjectPath & AssetPath,const TArray<UClass * > & ClassFilter,const TArray<FString> & PathRegexes,int32 K=10)
```

[Разбор связанной реализации](symbols-0336.md#sym-335291)

Комментарий исходника

```
Find assets whose embeddings are semantically similar to the given asset's embedding.
Vector-only (no BM25). The source asset must already be indexed by the SemanticSearch
plugin.

@param AssetPath    SoftObjectPath of the reference asset.
@param ClassFilter  Same semantics as Search::ClassFilter. See Search for the list of
                    currently-indexed base classes. Pass an empty array for no class filter.
@param PathRegexes  Same semantics as Search::PathRegexes. Pass an empty array for no path filter.
@param K            Maximum number of results to return. Must be >= 1. Defaults to 10.
@return             Array of FSemanticSearchResult sorted by relevance (highest Score first)
```

<a id="sym-335295"></a>

## FSemanticSearchToolsetModule::StartupModule

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolsetModule.cpp, строка 12 · function

```
void FSemanticSearchToolsetModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UToolsetRegistry::RegisterToolsetClass(USemanticSearchToolset::StaticClass())
```

<a id="sym-335296"></a>

## FSemanticSearchToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolsetModule.cpp, строка 17 · function

```
void FSemanticSearchToolsetModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает UToolsetRegistry::UnregisterToolsetClass(USemanticSearchToolset::StaticClass())
```

<a id="sym-335297"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/SemanticSearchToolset/Source/SemanticSearchToolset/Private/SemanticSearchToolsetModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FSemanticSearchToolsetModule,SemanticSearchToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-335298"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSlateInspectorToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-335299"></a>

## SlateInspectorToolsetPrivate::EscapeJsonString

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 22 · function

```
FString SlateInspectorToolsetPrivate::EscapeJsonString(const FString & Input)
```

AST · строки 22–51

```
24 Объявляет — FString Result;
25 Вызывает Result.Reserve(Input.Len() + 16)
26 Перебор — for (TCHAR Character : Input)
28   Выбор ветви — switch (Character)
30     Ветка TEXT('"')
30       Обновляет Result операцией += с TEXT("\\\"")
30       Выходит из ближайшего цикла или switch — break;
31     Ветка TEXT('\\')
31       Обновляет Result операцией += с TEXT("\\\\")
31       Выходит из ближайшего цикла или switch — break;
32     Ветка TEXT('\b')
32       Обновляет Result операцией += с TEXT("\\b")
32       Выходит из ближайшего цикла или switch — break;
33     Ветка TEXT('\f')
33       Обновляет Result операцией += с TEXT("\\f")
33       Выходит из ближайшего цикла или switch — break;
34     Ветка TEXT('\n')
34       Обновляет Result операцией += с TEXT("\\n")
34       Выходит из ближайшего цикла или switch — break;
35     Ветка TEXT('\r')
35       Обновляет Result операцией += с TEXT("\\r")
35       Выходит из ближайшего цикла или switch — break;
36     Ветка TEXT('\t')
36       Обновляет Result операцией += с TEXT("\\t")
36       Выходит из ближайшего цикла или switch — break;
37     Ветка default
39       Если (Character < 0x20)
41         Обновляет Result операцией += с FString::Printf(TEXT("\\u%04x"), static_cast<uint32>(Character))
43       Иначе
45         Обновляет Result операцией += с Character
47       Выходит из ближайшего цикла или switch — break;
50 Возвращает Result
```

<a id="sym-335300"></a>

## USlateInspectorToolset::ResolveRefOrWarn

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 57 · function

```
TSharedPtr<SWidget> USlateInspectorToolset::ResolveRefOrWarn(const FString & Ref)
```

AST · строки 57–65

```
59 Объявляет — TSharedPtr<SWidget> Widget = FSlateInspectorToolsetRefCache::Get().ResolveRef(Ref);
60 Если (!Widget.IsValid())
62   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Could not resolve ref '{Ref}'", Ref)
64 Возвращает Widget
```

<a id="sym-335301"></a>

## USlateInspectorToolset::GetWidgetScreenCenter

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 67 · function

```
FVector2D USlateInspectorToolset::GetWidgetScreenCenter(TSharedRef<SWidget> Widget)
```

AST · строки 67–71

```
69 Объявляет — const FGeometry& Geometry = Widget->GetTickSpaceGeometry();
70 Возвращает FVector2D(Geometry.GetAbsolutePositionAtCoordinates(FVector2D(0.5, 0.5)))
```

<a id="sym-335302"></a>

## USlateInspectorToolset::ParseMouseButtonKey

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 73 · function

```
FKey USlateInspectorToolset::ParseMouseButtonKey(const FString & Button)
```

AST · строки 73–84

```
75 Если (Button.Equals(TEXT("right"), ESearchCase::IgnoreCase))
77   Возвращает EKeys::RightMouseButton
79 Если (Button.Equals(TEXT("middle"), ESearchCase::IgnoreCase))
81   Возвращает EKeys::MiddleMouseButton
83 Возвращает EKeys::LeftMouseButton
```

<a id="sym-335303"></a>

## USlateInspectorToolset::SimulateClick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 86 · function

```
bool USlateInspectorToolset::SimulateClick(TSharedRef<SWidget> Widget,FKey MouseButton,bool bDoubleClick,const FModifierKeysState & ModifierKeys)
```

AST · строки 86–163

```
88 Если (!FSlateApplication::IsInitialized())
90   Возвращает false
96 Объявляет — TSharedPtr<SWindow> Window;
97 Объявляет — TSharedPtr<SWidget> Current = Widget;
98 Объявляет — static const FName WindowType(TEXT("SWindow"));
99 Цикл с условием — while (Current.IsValid())
101   Если (Current->GetType() == WindowType)
103     Записывает в Window значение StaticCastSharedPtr<SWindow>(Current)
104     Выходит из ближайшего цикла или switch — break;
106   Записывает в Current значение Current->GetParentWidget()
108 Если (!Window.IsValid())
110   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Could not find window containing widget")
111   Возвращает false
114 Объявляет — FVector2D ScreenCenter = GetWidgetScreenCenter(Widget);
115 Вызывает FSlateApplication::Get().SetCursorPos(ScreenCenter)
119 Объявляет — FPointerEvent MoveEvent( 0, ScreenCenter, ScreenCenter, TSet<FKey>(), EKeys::Invalid, 0.0f, ModifierKeys);
127 Вызывает FSlateApplication::Get().ProcessMouseMoveEvent(MoveEvent)
129 Объявляет — TSet<FKey> PressedButtons;
130 Вызывает PressedButtons.Add(MouseButton)
132 Объявляет — FPointerEvent MouseEvent( 0, ScreenCenter, ScreenCenter, PressedButtons, MouseButton, 0.0f, ModifierKeys);
141 Если (bDoubleClick)
143   Вызывает FSlateApplication::Get().ProcessMouseButtonDoubleClickEvent(Window->GetNativeWindow(), MouseEvent)
145 Иначе
147   Вызывает FSlateApplication::Get().ProcessMouseButtonDownEvent(Window->GetNativeWindow(), MouseEvent)
152 Объявляет — FPointerEvent MouseUpEvent( 0, ScreenCenter, ScreenCenter, TSet<FKey>(), MouseButton, 0.0f, ModifierKeys);
160 Вызывает FSlateApplication::Get().ProcessMouseButtonUpEvent(MouseUpEvent)
162 Возвращает true
```

<a id="sym-335304"></a>

## USlateInspectorToolset::Snapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 167 · function

```
FString USlateInspectorToolset::Snapshot(const FString & Ref,int32 MaxDepth,bool bIncludeSourceLocations)
```

AST · строки 167–194

```
169 Записывает в MaxDepth значение FMath::Max(MaxDepth, 0)
171 Объявляет — TSharedPtr<SWidget> Root;
172 Если (!Ref.IsEmpty())
174   Записывает в Root значение ResolveRefOrWarn(Ref)
175   Если (!Root.IsValid())
177     Возвращает TEXT("Error: Could not resolve ref")
182 Если (!bIncludeSourceLocations)
184   Объявляет — FString CachedSnapshot = FSlateInspectorToolsetObserverManager::Get().FindMatchingObserverSnapshot(Root, MaxDepth);
185   Если (!CachedSnapshot.IsEmpty())
187     Возвращает CachedSnapshot
193 Возвращает FSlateInspectorToolsetSnapshotRenderer::Render(Root, MaxDepth, bIncludeSourceLocations, /* bResetCache */ false)
```

<a id="sym-335305"></a>

## USlateInspectorToolset::Observe

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 196 · function

```
FString USlateInspectorToolset::Observe(const FString & Ref,int32 MaxDepth)
```

AST · строки 196–211

```
198 Записывает в MaxDepth значение FMath::Max(MaxDepth, 0)
200 Объявляет — TSharedPtr<SWidget> RootWidget;
201 Если (!Ref.IsEmpty())
203   Записывает в RootWidget значение ResolveRefOrWarn(Ref)
204   Если (!RootWidget.IsValid())
206     Возвращает TEXT("Error: Could not resolve ref")
210 Возвращает FSlateInspectorToolsetObserverManager::Get().AddObserver(RootWidget, MaxDepth)
```

<a id="sym-335306"></a>

## USlateInspectorToolset::Unobserve

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 213 · function

```
bool USlateInspectorToolset::Unobserve(const FString & Identifier)
```

AST · строки 213–216

```
215 Возвращает FSlateInspectorToolsetObserverManager::Get().RemoveObserver(Identifier)
```

<a id="sym-335307"></a>

## USlateInspectorToolset::ListObservers

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 218 · function

```
FString USlateInspectorToolset::ListObservers()
```

AST · строки 218–252

```
220 Объявляет — TArray<FSlateInspectorToolsetObserver> Observers = FSlateInspectorToolsetObserverManager::Get().GetObservers();
222 Объявляет — FString Result = TEXT("[");
223 Цикл — for (int32 Index = 0; Index < Observers.Num(); ++Index)
225   Объявляет — const FSlateInspectorToolsetObserver& Observer = Observers[Index];
226   Если (Index > 0)
228     Обновляет Result операцией += с TEXT(", ")
231   Объявляет — FString RootRef;
232   Если (!Observer.bRoot)
234     Объявляет — TSharedPtr<SWidget> RootWidget = Observer.RootWidget.Pin();
235     Если (RootWidget.IsValid())
237       Записывает в RootRef значение FSlateInspectorToolsetRefCache::Get().FindRef(RootWidget.ToSharedRef())
241   Обновляет Result операцией += с FString::Printf( TEXT("{\"identifier\": \"%s\", \"root\": %s, \"rootRef\": \"%s\", \"maxDepth\": %d, \"cachedSnapshotSize\": %d}"), *SlateInspectorToolsetPrivate::EscapeJsonString(Observer.Identifier), Observer.bRoot ? TEXT("true") : TEXT("false"), *SlateInspectorToolsetPrivate::EscapeJsonString(RootRef), Observer.MaxDepth, Observer.CachedSnapshotText.Len())
249 Обновляет Result операцией += с TEXT("]")
251 Возвращает Result
```

<a id="sym-335308"></a>

## USlateInspectorToolset::Screenshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 254 · function

```
FToolsetImage USlateInspectorToolset::Screenshot(const FString & Ref)
```

AST · строки 254–288

```
256 Объявляет — FToolsetImage Result;
258 Если (!FSlateApplication::IsInitialized())
260   Возвращает Result
263 Объявляет — TSharedPtr<SWidget> Widget;
264 Если (!Ref.IsEmpty())
266   Записывает в Widget значение ResolveRefOrWarn(Ref)
268 Иначе
271   Объявляет — TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
272   Записывает в Widget значение ActiveWindow
275 Если (!Widget.IsValid())
277   Возвращает Result
280 Объявляет — TArray<FColor> ColorData;
281 Объявляет — FIntVector Size;
282 Если (FSlateApplication::Get().TakeScreenshot(Widget.ToSharedRef(), ColorData, Size))
284   Вызывает Result.SetFromBitmap(ColorData, FIntPoint(Size.X, Size.Y))
287 Возвращает Result
```

<a id="sym-335309"></a>

## USlateInspectorToolset::Click

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 292 · function

```
bool USlateInspectorToolset::Click(const FString & Ref,const FString & Button,bool DoubleClick,const FSlateInspectorToolsetModifierKeys & Modifiers)
```

AST · строки 292–306

```
294 Если (!FSlateApplication::IsInitialized())
296   Возвращает false
299 Объявляет — TSharedPtr<SWidget> Widget = ResolveRefOrWarn(Ref);
300 Если (!Widget.IsValid())
302   Возвращает false
305 Возвращает SimulateClick(Widget.ToSharedRef(), ParseMouseButtonKey(Button), DoubleClick, Modifiers.ToModifierKeysState())
```

<a id="sym-335310"></a>

## USlateInspectorToolset::Hover

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 308 · function

```
bool USlateInspectorToolset::Hover(const FString & Ref)
```

AST · строки 308–328

```
310 Объявляет — TSharedPtr<SWidget> Widget = ResolveRefOrWarn(Ref);
311 Если (!Widget.IsValid() || !FSlateApplication::IsInitialized())
313   Возвращает false
316 Объявляет — FVector2D ScreenCenter = GetWidgetScreenCenter(Widget.ToSharedRef());
317 Вызывает FSlateApplication::Get().SetCursorPos(ScreenCenter)
321 Объявляет — FModifierKeysState ModifierKeys;
322 Объявляет — FPointerEvent MouseMoveEvent( 0, ScreenCenter, ScreenCenter, TSet<FKey>(), FKey(), 0.0f, ModifierKeys);
325 Вызывает FSlateApplication::Get().ProcessMouseMoveEvent(MouseMoveEvent)
327 Возвращает true
```

<a id="sym-335311"></a>

## USlateInspectorToolset::Type

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 330 · function

```
bool USlateInspectorToolset::Type(const FString & Ref,const FString & Text,bool Submit)
```

AST · строки 330–370

```
332 Если (!FSlateApplication::IsInitialized())
334   Возвращает false
337 Объявляет — TSharedPtr<SWidget> Widget = ResolveRefOrWarn(Ref);
338 Если (!Widget.IsValid())
340   Возвращает false
344 Вызывает FSlateApplication::Get().SetKeyboardFocus(Widget, EFocusCause::SetDirectly)
346 Если (!Widget->HasKeyboardFocus())
348   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Could not focus widget for typing")
349   Возвращает false
352 Объявляет — FModifierKeysState ModifierKeys;
355 Перебор — for (TCHAR Character : Text)
357   Объявляет — FCharacterEvent CharEvent(Character, ModifierKeys, 0, false);
358   Вызывает FSlateApplication::Get().ProcessKeyCharEvent(CharEvent)
361 Если (Submit)
363   Объявляет — FKeyEvent KeyDownEvent(EKeys::Enter, ModifierKeys, 0, false, 0, 0);
364   Вызывает FSlateApplication::Get().ProcessKeyDownEvent(KeyDownEvent)
365   Объявляет — FKeyEvent KeyUpEvent(EKeys::Enter, ModifierKeys, 0, false, 0, 0);
366   Вызывает FSlateApplication::Get().ProcessKeyUpEvent(KeyUpEvent)
369 Возвращает true
```

<a id="sym-335312"></a>

## USlateInspectorToolset::PressKey

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 372 · function

```
bool USlateInspectorToolset::PressKey(const FString & Key)
```

AST · строки 372–451

```
374 Если (!FSlateApplication::IsInitialized())
376   Возвращает false
380 Объявляет — bool bShift = false;
381 Объявляет — bool bControl = false;
382 Объявляет — bool bAlt = false;
383 Объявляет — bool bCommand = false;
384 Объявляет — FString Remaining = Key;
386 Цикл с условием — while (true)
388   Если (Remaining.StartsWith(TEXT("Shift+"), ESearchCase::IgnoreCase))
390     Записывает в bShift значение true
391     Вызывает Remaining.RightChopInline(6)
393   Иначе
393     Если (Remaining.StartsWith(TEXT("Ctrl+"), ESearchCase::IgnoreCase) || Remaining.StartsWith(TEXT("Control+"), ESearchCase::IgnoreCase))
395       Записывает в bControl значение true
396       Вызывает Remaining.RightChopInline(Remaining.StartsWith(TEXT("Ctrl+"), ESearchCase::IgnoreCase) ? 5 : 8)
398     Иначе
398       Если (Remaining.StartsWith(TEXT("Alt+"), ESearchCase::IgnoreCase))
400         Записывает в bAlt значение true
401         Вызывает Remaining.RightChopInline(4)
403       Иначе
403         Если (Remaining.StartsWith(TEXT("Meta+"), ESearchCase::IgnoreCase) || Remaining.StartsWith(TEXT("Cmd+"), ESearchCase::IgnoreCase))
405           Записывает в bCommand значение true
406           Вызывает Remaining.RightChopInline(Remaining.StartsWith(TEXT("Meta+"), ESearchCase::IgnoreCase) ? 5 : 4)
408         Иначе
410           Выходит из ближайшего цикла или switch — break;
414 Объявляет — FKey ParsedKey(*Remaining);
416 Если (!ParsedKey.IsValid())
418   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Unknown key '{Key}'", Key)
419   Возвращает false
422 Объявляет — FModifierKeysState ModifierKeys(bShift, bShift, bControl, bControl, bAlt, bAlt, bCommand, bCommand, false);
423 Объявляет — FKeyEvent KeyDownEvent(ParsedKey, ModifierKeys, 0, false, 0, 0);
424 Вызывает FSlateApplication::Get().ProcessKeyDownEvent(KeyDownEvent)
431 Если (!bControl && !bAlt && !bCommand)
433   Объявляет — static const TMap<FKey, TCHAR> KeyToCharacter = { { EKeys::BackSpace, TCHAR('\b') }, { EKeys::Tab, TCHAR('\t') }, { EKeys::Enter, TCHAR('\r') }, { EKeys::Escape, TCHAR('\x1b') }, };
440   Если (const TCHAR* CharCode = KeyToCharacter.Find(ParsedKey))
442     Объявляет — FCharacterEvent CharEvent(*CharCode, ModifierKeys, 0, false);
443     Вызывает FSlateApplication::Get().ProcessKeyCharEvent(CharEvent)
447 Объявляет — FKeyEvent KeyUpEvent(ParsedKey, ModifierKeys, 0, false, 0, 0);
448 Вызывает FSlateApplication::Get().ProcessKeyUpEvent(KeyUpEvent)
450 Возвращает true
```

<a id="sym-335313"></a>

## USlateInspectorToolset::SelectOption

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 453 · function

```
bool USlateInspectorToolset::SelectOption(const FString & Ref,const FString & Value)
```

AST · строки 453–546

```
455 Если (!FSlateApplication::IsInitialized())
457   Возвращает false
460 Объявляет — TSharedPtr<SWidget> Widget = ResolveRefOrWarn(Ref);
461 Если (!Widget.IsValid())
463   Возвращает false
467 Объявляет — TArray<TSharedRef<SWindow>> WindowsBefore;
468 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(WindowsBefore)
471 Если (!SimulateClick(Widget.ToSharedRef(), EKeys::LeftMouseButton, false))
473   Возвращает false
479 Если (!ensure(!FSlateApplication::Get().IsProcessingInput()))
481   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: SelectOption called during input processing, cannot tick")
482   Возвращает false
484 Вызывает FSlateApplication::Get().Tick()
485 Вызывает FSlateApplication::Get().Tick()
487 Объявляет — static const FName TextBlockType(TEXT("STextBlock"));
488 Объявляет — TSharedPtr<SWidget> MatchingTextBlock;
489 Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
490 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
494 Объявляет — TSet<TSharedRef<SWindow>> WindowsBeforeSet(WindowsBefore);
495 Вызывает VisibleWindows.Sort([&WindowsBeforeSet](const TSharedRef<SWindow>& A, const TSharedRef<SWindow>& B) { bool bAIsNew = !WindowsBeforeSet.Contains(A); bool bBIsNew = !WindowsBeforeSet.Contains(B); return bAIsNew > bBIsNew; })
502 Перебор — for (const TSharedRef<SWindow>& Window : VisibleWindows)
504   Объявляет — TArray<TSharedRef<SWidget>> Queue;
505   Объявляет — FChildren* WindowChildren = Window->GetChildren();
506   Цикл — for (int32 ChildIndex = 0; ChildIndex < WindowChildren->Num(); ++ChildIndex)
508     Вызывает Queue.Add(WindowChildren->GetChildAt(ChildIndex))
511   Объявляет — int32 QueueIndex = 0;
512   Цикл с условием — while (QueueIndex < Queue.Num())
514     Объявляет — TSharedRef<SWidget> Current = Queue[QueueIndex++];
516     Если (Current->GetType() == TextBlockType)
518       Объявляет — FText WidgetText = StaticCastSharedRef<STextBlock>(Current)->GetText();
519       Если (WidgetText.ToString() == Value)
521         Записывает в MatchingTextBlock значение Current
522         Выходит из ближайшего цикла или switch — break;
526     Объявляет — FChildren* CurrentChildren = Current->GetChildren();
527     Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentChildren->Num(); ++ChildIndex)
529       Вызывает Queue.Add(CurrentChildren->GetChildAt(ChildIndex))
533   Если (MatchingTextBlock.IsValid())
535     Выходит из ближайшего цикла или switch — break;
539 Если (!MatchingTextBlock.IsValid())
541   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Could not find option '{Value}'", Value)
542   Возвращает false
545 Возвращает SimulateClick(MatchingTextBlock.ToSharedRef(), EKeys::LeftMouseButton, false)
```

<a id="sym-335314"></a>

## USlateInspectorToolset::SelectOption::__anon4d2d7e260102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 496 · function

```
USlateInspectorToolset::SelectOption::__anon4d2d7e260102(const TSharedRef<SWindow>& A, const TSharedRef<SWindow>& B)
```

Лямбда AST · строки 496–500

```
495 Захват лямбды — [&WindowsBeforeSet]
497 Объявляет — bool bAIsNew = !WindowsBeforeSet.Contains(A);
498 Объявляет — bool bBIsNew = !WindowsBeforeSet.Contains(B);
499 Возвращает bAIsNew > bBIsNew
```

<a id="sym-335315"></a>

## USlateInspectorToolset::Drag

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 548 · function

```
bool USlateInspectorToolset::Drag(const FString & StartRef,const FString & EndRef,const FSlateInspectorToolsetModifierKeys & Modifiers)
```

AST · строки 548–614

```
550 Если (!FSlateApplication::IsInitialized())
552   Возвращает false
555 Объявляет — TSharedPtr<SWidget> StartWidget = ResolveRefOrWarn(StartRef);
556 Объявляет — TSharedPtr<SWidget> EndWidget = ResolveRefOrWarn(EndRef);
557 Если (!StartWidget.IsValid() || !EndWidget.IsValid())
559   Возвращает false
563 Объявляет — TSharedPtr<SWindow> StartWindow;
564 Объявляет — TSharedPtr<SWidget> WalkCurrent = StartWidget;
565 Объявляет — static const FName WindowType(TEXT("SWindow"));
566 Цикл с условием — while (WalkCurrent.IsValid())
568   Если (WalkCurrent->GetType() == WindowType)
570     Записывает в StartWindow значение StaticCastSharedPtr<SWindow>(WalkCurrent)
571     Выходит из ближайшего цикла или switch — break;
573   Записывает в WalkCurrent значение WalkCurrent->GetParentWidget()
575 Если (!StartWindow.IsValid())
577   Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Could not find window for drag source")
578   Возвращает false
581 Объявляет — FVector2D StartPosition = GetWidgetScreenCenter(StartWidget.ToSharedRef());
582 Объявляет — FVector2D EndPosition = GetWidgetScreenCenter(EndWidget.ToSharedRef());
584 Объявляет — const FModifierKeysState ModifierKeys = Modifiers.ToModifierKeysState();
585 Объявляет — TSet<FKey> PressedButtons;
586 Вызывает PressedButtons.Add(EKeys::LeftMouseButton)
589 Вызывает FSlateApplication::Get().SetCursorPos(StartPosition)
590 Объявляет — FPointerEvent StartMoveEvent( 0, StartPosition, StartPosition, TSet<FKey>(), EKeys::Invalid, 0.0f, ModifierKeys);
593 Вызывает FSlateApplication::Get().ProcessMouseMoveEvent(StartMoveEvent)
595 Объявляет — FPointerEvent MouseDownEvent( 0, StartPosition, StartPosition, PressedButtons, EKeys::LeftMouseButton, 0.0f, ModifierKeys);
598 Вызывает FSlateApplication::Get().ProcessMouseButtonDownEvent(StartWindow->GetNativeWindow(), MouseDownEvent)
601 Объявляет — FPointerEvent MouseMoveEvent( 0, EndPosition, StartPosition, PressedButtons, EKeys::Invalid, 0.0f, ModifierKeys);
604 Вызывает FSlateApplication::Get().ProcessMouseMoveEvent(MouseMoveEvent)
605 Вызывает FSlateApplication::Get().SetCursorPos(EndPosition)
608 Объявляет — FPointerEvent MouseUpEvent( 0, EndPosition, EndPosition, TSet<FKey>(), EKeys::LeftMouseButton, 0.0f, ModifierKeys);
611 Вызывает FSlateApplication::Get().ProcessMouseButtonUpEvent(MouseUpEvent)
613 Возвращает true
```

<a id="sym-335316"></a>

## USlateInspectorToolset::Windows

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 618 · function

```
FString USlateInspectorToolset::Windows(const FString & Action,int32 Index)
```

AST · строки 618–669

```
620 Если (!FSlateApplication::IsInitialized())
622   Возвращает TEXT("Error: Slate not initialized")
625 Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
626 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
628 Если (Action.Equals(TEXT("list"), ESearchCase::IgnoreCase))
630   Объявляет — FString Result = TEXT("[");
631   Цикл — for (int32 WindowIndex = 0; WindowIndex < VisibleWindows.Num(); ++WindowIndex)
633     Объявляет — const TSharedRef<SWindow>& Window = VisibleWindows[WindowIndex];
634     Если (WindowIndex > 0)
636       Обновляет Result операцией += с TEXT(", ")
638     Объявляет — FString Title = SlateInspectorToolsetPrivate::EscapeJsonString(Window->GetTitle().ToString());
639     Обновляет Result операцией += с FString::Printf(TEXT("{\"index\": %d, \"title\": \"%s\"}"), WindowIndex, *Title)
643   Обновляет Result операцией += с TEXT("]")
644   Возвращает Result
647 Если (Action.Equals(TEXT("select"), ESearchCase::IgnoreCase))
649   Если (Index >= 0 && Index < VisibleWindows.Num())
651     Вызывает VisibleWindows[Index]->BringToFront()
652     Вызывает FSlateApplication::Get().SetAllUserFocus(VisibleWindows[Index], EFocusCause::SetDirectly)
653     Возвращает TEXT("OK")
655   Возвращает FString::Printf(TEXT("Error: Window index %d out of range (0..%d)"), Index, VisibleWindows.Num() - 1)
658 Если (Action.Equals(TEXT("close"), ESearchCase::IgnoreCase))
660   Если (Index >= 0 && Index < VisibleWindows.Num())
662     Вызывает VisibleWindows[Index]->RequestDestroyWindow()
663     Возвращает TEXT("OK")
665   Возвращает FString::Printf(TEXT("Error: Window index %d out of range (0..%d)"), Index, VisibleWindows.Num() - 1)
668 Возвращает TEXT("Error: Unknown action. Use 'list', 'select', or 'close'.")
```

<a id="sym-335317"></a>

## USlateInspectorToolset::WaitFor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 673 · function

```
bool USlateInspectorToolset::WaitFor(const FString & Text,const FString & TextGone)
```

AST · строки 673–745

```
675 Если (!FSlateApplication::IsInitialized())
677   Возвращает false
680 Объявляет — const bool bWaitForAppear = !Text.IsEmpty();
681 Объявляет — const bool bWaitForDisappear = !TextGone.IsEmpty();
683 Если (!bWaitForAppear && !bWaitForDisappear)
685   Возвращает true
690 Объявляет — bool bFoundText = false;
691 Объявляет — bool bFoundTextGone = false;
693 Объявляет — TArray<TSharedRef<SWindow>> Windows;
694 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(Windows)
696 Объявляет — TFunction<void(TSharedRef<SWidget>)> Walk = [&](TSharedRef<SWidget> Widget) { // Early out if both conditions already determined. if ((!bWaitForAppear || bFoundText) && (!bWaitForDisappear || bFoundTextGone)) { return; } FString WidgetText; static const FName TextBlockType(TEXT("STextBlock")); if (Widget->GetType() == TextBlockType) { WidgetText = StaticCastSharedRef<STextBlock>(Widget)->GetText().ToString(); } #if WITH_ACCESSIBILITY if (WidgetText.IsEmpty()) { WidgetText = Widget->GetAccessibleText(EAccessibleType::Main).ToString(); } #endif if (!WidgetText.IsEmpty()) { if (bWaitForAppear && WidgetText.Contains(Text)) { bFoundText = true; } if (bWaitForDisappear && WidgetText.Contains(TextGone)) { bFoundTextGone = true; } } FChildren* Children = Widget->GetChildren(); for (int32 Index = 0; Index < Children->Num(); ++Index) { Walk(Children->GetChildAt(Index)); } };
736 Перебор — for (const TSharedRef<SWindow>& Window : Windows)
738   Вызывает Walk(Window)
741 Объявляет — bool bAppearConditionMet = !bWaitForAppear || bFoundText;
742 Объявляет — bool bDisappearConditionMet = !bWaitForDisappear || !bFoundTextGone;
744 Возвращает bAppearConditionMet && bDisappearConditionMet
```

<a id="sym-335318"></a>

## USlateInspectorToolset::WaitFor::__anon4d2d7e260202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 697 · function

```
USlateInspectorToolset::WaitFor::__anon4d2d7e260202(TSharedRef<SWidget> Widget)
```

Лямбда AST · строки 697–734

```
696 Захват лямбды — [&]
699 Если ((!bWaitForAppear || bFoundText) && (!bWaitForDisappear || bFoundTextGone))
701   Завершает вызов без значения
704 Объявляет — FString WidgetText;
705 Объявляет — static const FName TextBlockType(TEXT("STextBlock"));
706 Если (Widget->GetType() == TextBlockType)
708   Записывает в WidgetText значение StaticCastSharedRef<STextBlock>(Widget)->GetText().ToString()
710 Ветка препроцессора — #if WITH_ACCESSIBILITY
711   Если (WidgetText.IsEmpty())
713     Записывает в WidgetText значение Widget->GetAccessibleText(EAccessibleType::Main).ToString()
717 Если (!WidgetText.IsEmpty())
719   Если (bWaitForAppear && WidgetText.Contains(Text))
721     Записывает в bFoundText значение true
723   Если (bWaitForDisappear && WidgetText.Contains(TextGone))
725     Записывает в bFoundTextGone значение true
729 Объявляет — FChildren* Children = Widget->GetChildren();
730 Цикл — for (int32 Index = 0; Index < Children->Num(); ++Index)
732   Вызывает Walk(Children->GetChildAt(Index))
```

<a id="sym-335319"></a>

## USlateInspectorToolset::FillForm

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolset.cpp, строка 749 · function

```
bool USlateInspectorToolset::FillForm(const TArray<FSlateInspectorToolsetFormField> & Fields)
```

AST · строки 749–801

```
751 Объявляет — bool bAllSuccess = true;
753 Перебор — for (const FSlateInspectorToolsetFormField& Field : Fields)
755   Объявляет — bool bFieldSuccess = false;
757   Если (Field.FieldType.Equals(TEXT("textbox"), ESearchCase::IgnoreCase))
759     Записывает в bFieldSuccess значение Type(Field.Ref, Field.Value, false)
761   Иначе
761     Если (Field.FieldType.Equals(TEXT("checkbox"), ESearchCase::IgnoreCase))
764       Объявляет — TSharedPtr<SWidget> Widget = ResolveRefOrWarn(Field.Ref);
765       Объявляет — static const FName CheckBoxType(TEXT("SCheckBox"));
766       Если (Widget.IsValid() && Widget->GetType() == CheckBoxType)
768         Объявляет — TSharedRef<SCheckBox> CheckBox = StaticCastSharedRef<SCheckBox>(Widget.ToSharedRef());
769         Объявляет — bool bDesiredChecked = Field.Value.Equals(TEXT("true"), ESearchCase::IgnoreCase);
770         Объявляет — bool bCurrentlyChecked = CheckBox->IsChecked();
771         Если (bDesiredChecked != bCurrentlyChecked)
773           Записывает в bFieldSuccess значение Click(Field.Ref)
775         Иначе
777           Записывает в bFieldSuccess значение true
780       Иначе
780         Если (Widget.IsValid())
782           Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Widget '{Ref}' is not an SCheckBox", Field.Ref)
785     Иначе
785       Если (Field.FieldType.Equals(TEXT("combobox"), ESearchCase::IgnoreCase))
787         Записывает в bFieldSuccess значение SelectOption(Field.Ref, Field.Value)
789       Иначе
791         Вызывает UE_LOGFMT(LogSlateInspectorToolset, Warning, "SlateInspectorToolset: Unknown field type '{FieldType}'", Field.FieldType)
794   Если (!bFieldSuccess)
796     Записывает в bAllSuccess значение false
800 Возвращает bAllSuccess
```

<a id="sym-335320"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FSlateInspectorToolsetModule,SlateInspectorToolset)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-335321"></a>

## FSlateInspectorToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetModule.cpp, строка 13 · function

```
void FSlateInspectorToolsetModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-335322"></a>

## FSlateInspectorToolsetObserverManager::Get

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 8 · function

```
FSlateInspectorToolsetObserverManager & FSlateInspectorToolsetObserverManager::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FSlateInspectorToolsetObserverManager Instance;
11 Возвращает Instance
```

<a id="sym-335323"></a>

## FSlateInspectorToolsetObserverManager::AddObserver

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 14 · function

```
FString FSlateInspectorToolsetObserverManager::AddObserver(TSharedPtr<SWidget> RootWidget,int32 MaxDepth)
```

AST · строки 14–43

```
16 Записывает в MaxDepth значение FMath::Max(MaxDepth, 0)
17 Объявляет — bool bRoot = !RootWidget.IsValid();
20 Перебор — for (FSlateInspectorToolsetObserver& Existing : Observers)
22   Если (bRoot && Existing.bRoot)
24     Записывает в Existing.MaxDepth значение FMath::Max(Existing.MaxDepth, MaxDepth)
25     Возвращает Existing.Identifier
27   Если (!bRoot && !Existing.bRoot && Existing.RootWidget.Pin() == RootWidget)
29     Записывает в Existing.MaxDepth значение FMath::Max(Existing.MaxDepth, MaxDepth)
30     Возвращает Existing.Identifier
34 Объявляет — FSlateInspectorToolsetObserver Observer;
35 Записывает в Observer.Identifier значение FString::Printf(TEXT("observer_%d"), NextIdentifier++)
36 Записывает в Observer.bRoot значение bRoot
37 Записывает в Observer.RootWidget значение RootWidget
38 Записывает в Observer.MaxDepth значение MaxDepth
40 Вызывает Observers.Add(MoveTemp(Observer))
42 Возвращает Observers.Last().Identifier
```

<a id="sym-335324"></a>

## FSlateInspectorToolsetObserverManager::RemoveObserver

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 45 · function

```
bool FSlateInspectorToolsetObserverManager::RemoveObserver(const FString & Identifier)
```

AST · строки 45–59

```
47 Объявляет — int32 Index = Observers.IndexOfByPredicate([&Identifier](const FSlateInspectorToolsetObserver& Observer) { return Observer.Identifier == Identifier; });
52 Если (Index == INDEX_NONE)
54   Возвращает false
57 Вызывает Observers.RemoveAt(Index)
58 Возвращает true
```

<a id="sym-335325"></a>

## FSlateInspectorToolsetObserverManager::RemoveObserver::__anona4723e090102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 48 · function

```
FSlateInspectorToolsetObserverManager::RemoveObserver::__anona4723e090102(const FSlateInspectorToolsetObserver& Observer)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&Identifier]
49 Возвращает Observer.Identifier == Identifier
```

<a id="sym-335326"></a>

## FSlateInspectorToolsetObserverManager::GetObservers

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 61 · function

```
TArray<FSlateInspectorToolsetObserver> FSlateInspectorToolsetObserverManager::GetObservers() const
```

AST · строки 61–64

```
63 Возвращает Observers
```

<a id="sym-335327"></a>

## FSlateInspectorToolsetObserverManager::GetCachedSnapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 66 · function

```
FString FSlateInspectorToolsetObserverManager::GetCachedSnapshot(const FString & Identifier) const
```

AST · строки 66–77

```
68 Перебор — for (const FSlateInspectorToolsetObserver& Observer : Observers)
70   Если (Observer.Identifier == Identifier)
72     Возвращает Observer.CachedSnapshotText
76 Возвращает FString()
```

<a id="sym-335328"></a>

## FSlateInspectorToolsetObserverManager::FindMatchingObserverSnapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 79 · function

```
FString FSlateInspectorToolsetObserverManager::FindMatchingObserverSnapshot(TSharedPtr<SWidget> RootWidget,int32 MaxDepth) const
```

AST · строки 79–111

```
81 Объявляет — const FSlateInspectorToolsetObserver* BestMatch = nullptr;
83 Перебор — for (const FSlateInspectorToolsetObserver& Observer : Observers)
85   Если (Observer.MaxDepth < MaxDepth)
87     Переходит к следующей итерации — continue;
90   Если (!RootWidget.IsValid() && Observer.bRoot)
92     Если (!BestMatch || Observer.MaxDepth > BestMatch->MaxDepth)
94       Записывает в BestMatch значение &Observer
97   Иначе
97     Если (RootWidget.IsValid() && !Observer.bRoot)
99       Объявляет — TSharedPtr<SWidget> ObserverRoot = Observer.RootWidget.Pin();
100       Если (ObserverRoot == RootWidget)
102         Если (!BestMatch || Observer.MaxDepth > BestMatch->MaxDepth)
104           Записывает в BestMatch значение &Observer
110 Возвращает BestMatch ? BestMatch->CachedSnapshotText : FString()
```

<a id="sym-335329"></a>

## FSlateInspectorToolsetObserverManager::Tick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 113 · function

```
void FSlateInspectorToolsetObserverManager::Tick(float DeltaTime)
```

AST · строки 113–152

```
115 Обновляет AccumulatedTime операцией += с DeltaTime
117 Если (AccumulatedTime < TickIntervalSeconds)
119   Завершает вызов без значения
121 Записывает в AccumulatedTime значение 0.0f
123 Если (Observers.IsEmpty())
125   Завершает вызов без значения
129 Вызывает Observers.RemoveAll([](const FSlateInspectorToolsetObserver& Observer) { return !Observer.bRoot && !Observer.RootWidget.IsValid(); })
135 Перебор — for (FSlateInspectorToolsetObserver& Observer : Observers)
137   Объявляет — TSharedPtr<SWidget> Root = Observer.bRoot ? nullptr : Observer.RootWidget.Pin();
138   Записывает в Observer.CachedSnapshotText значение FSlateInspectorToolsetSnapshotRenderer::Render( Root, Observer.MaxDepth, /* bIncludeSourceLocations */ false, /* bResetCache */ false)
146 Операция — ++TickCounter
147 Если (TickCounter >= PurgeEveryNTicks)
149   Записывает в TickCounter значение 0
150   Вызывает FSlateInspectorToolsetRefCache::Get().PurgeExpired()
```

<a id="sym-335330"></a>

## FSlateInspectorToolsetObserverManager::Tick::__anona4723e090202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetObserverManager.cpp, строка 130 · function

```
FSlateInspectorToolsetObserverManager::Tick::__anona4723e090202(const FSlateInspectorToolsetObserver& Observer)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает !Observer.bRoot && !Observer.RootWidget.IsValid()
```

<a id="sym-335331"></a>

## FSlateInspectorToolsetRefCache::Get

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 5 · function

```
FSlateInspectorToolsetRefCache & FSlateInspectorToolsetRefCache::Get()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FSlateInspectorToolsetRefCache Instance;
8 Возвращает Instance
```

<a id="sym-335332"></a>

## FSlateInspectorToolsetRefCache::GetOrAssignRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 11 · function

```
FString FSlateInspectorToolsetRefCache::GetOrAssignRef(TSharedRef<SWidget> Widget,const FString & RolePrefix)
```

AST · строки 11–29

```
13 Объявляет — TWeakPtr<SWidget> WeakWidget = Widget;
15 Если (const FString* ExistingRef = WidgetToRef.Find(WeakWidget))
17   Возвращает *ExistingRef
20 Объявляет — int32& Counter = RolePrefixCounters.FindOrAdd(RolePrefix, 0);
21 Операция — ++Counter
23 Объявляет — FString Ref = FString::Printf(TEXT("%s%d"), *RolePrefix, Counter);
25 Вызывает WidgetToRef.Add(WeakWidget, Ref)
26 Вызывает RefToWidget.Add(Ref, WeakWidget)
28 Возвращает Ref
```

<a id="sym-335333"></a>

## FSlateInspectorToolsetRefCache::FindRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 31 · function

```
FString FSlateInspectorToolsetRefCache::FindRef(TSharedRef<SWidget> Widget) const
```

AST · строки 31–39

```
33 Объявляет — TWeakPtr<SWidget> WeakWidget = Widget;
34 Если (const FString* Ref = WidgetToRef.Find(WeakWidget))
36   Возвращает *Ref
38 Возвращает FString()
```

<a id="sym-335334"></a>

## FSlateInspectorToolsetRefCache::ResolveRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 41 · function

```
TSharedPtr<SWidget> FSlateInspectorToolsetRefCache::ResolveRef(const FString & Ref) const
```

AST · строки 41–48

```
43 Если (const TWeakPtr<SWidget>* WeakWidget = RefToWidget.Find(Ref))
45   Возвращает WeakWidget->Pin()
47 Возвращает nullptr
```

<a id="sym-335335"></a>

## FSlateInspectorToolsetRefCache::Reset

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 50 · function

```
void FSlateInspectorToolsetRefCache::Reset()
```

AST · строки 50–55

```
52 Вызывает WidgetToRef.Empty()
53 Вызывает RefToWidget.Empty()
54 Вызывает RolePrefixCounters.Empty()
```

<a id="sym-335336"></a>

## FSlateInspectorToolsetRefCache::PurgeExpired

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetRefCache.cpp, строка 57 · function

```
void FSlateInspectorToolsetRefCache::PurgeExpired()
```

AST · строки 57–76

```
62 Объявляет — TArray<TPair<TWeakPtr<SWidget>, FString>> Expired;
63 Перебор — for (const auto& Pair : WidgetToRef)
65   Если (!Pair.Key.IsValid())
67     Вызывает Expired.Emplace(Pair.Key, Pair.Value)
71 Перебор — for (const auto& Entry : Expired)
73   Вызывает RefToWidget.Remove(Entry.Value)
74   Вызывает WidgetToRef.Remove(Entry.Key)
```

<a id="sym-335337"></a>

## FSlateInspectorToolsetSnapshotRenderer::EnsureMapsInitialized

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 23 · function

```
void FSlateInspectorToolsetSnapshotRenderer::EnsureMapsInitialized()
```

AST · строки 23–97

```
25 Если (bMapsInitialized)
27   Завершает вызов без значения
29 Записывает в bMapsInitialized значение true
32 Вызывает TypeToRole.Add(FName(TEXT("SWindow")), TEXT("window"))
33 Вызывает TypeToRole.Add(FName(TEXT("SButton")), TEXT("button"))
34 Вызывает TypeToRole.Add(FName(TEXT("SEditableText")), TEXT("textbox"))
35 Вызывает TypeToRole.Add(FName(TEXT("SEditableTextBox")), TEXT("textbox"))
36 Вызывает TypeToRole.Add(FName(TEXT("SMultiLineEditableText")), TEXT("textbox"))
37 Вызывает TypeToRole.Add(FName(TEXT("SCheckBox")), TEXT("checkbox"))
38 Вызывает TypeToRole.Add(FName(TEXT("SComboButton")), TEXT("combobox"))
39 Вызывает TypeToRole.Add(FName(TEXT("SSlider")), TEXT("slider"))
40 Вызывает TypeToRole.Add(FName(TEXT("SMenuBar")), TEXT("menubar"))
41 Вызывает TypeToRole.Add(FName(TEXT("SMenuAnchor")), TEXT("menu"))
42 Вызывает TypeToRole.Add(FName(TEXT("SScrollBox")), TEXT("scrollable"))
43 Вызывает TypeToRole.Add(FName(TEXT("SSplitter")), TEXT("splitter"))
44 Вызывает TypeToRole.Add(FName(TEXT("SDockTab")), TEXT("tab"))
45 Вызывает TypeToRole.Add(FName(TEXT("STabWell")), TEXT("tablist"))
46 Вызывает TypeToRole.Add(FName(TEXT("SToolTip")), TEXT("tooltip"))
47 Вызывает TypeToRole.Add(FName(TEXT("STextBlock")), TEXT("text"))
48 Вызывает TypeToRole.Add(FName(TEXT("SRichTextBlock")), TEXT("text"))
49 Вызывает TypeToRole.Add(FName(TEXT("SImage")), TEXT("image"))
50 Вызывает TypeToRole.Add(FName(TEXT("SProgressBar")), TEXT("progressbar"))
53 Вызывает TemplatePrefixToRole.Add(TPair<FString, FString>(TEXT("SComboBox<"), TEXT("combobox")))
54 Вызывает TemplatePrefixToRole.Add(TPair<FString, FString>(TEXT("SSpinBox<"), TEXT("slider")))
55 Вызывает TemplatePrefixToRole.Add(TPair<FString, FString>(TEXT("STreeView<"), TEXT("treeview")))
56 Вызывает TemplatePrefixToRole.Add(TPair<FString, FString>(TEXT("SListView<"), TEXT("listview")))
57 Вызывает TemplatePrefixToRole.Add(TPair<FString, FString>(TEXT("STableRow<"), TEXT("listitem")))
60 Вызывает RoleToRefPrefix.Add(TEXT("window"), TEXT("w"))
61 Вызывает RoleToRefPrefix.Add(TEXT("button"), TEXT("b"))
62 Вызывает RoleToRefPrefix.Add(TEXT("textbox"), TEXT("tb"))
63 Вызывает RoleToRefPrefix.Add(TEXT("checkbox"), TEXT("cb"))
64 Вызывает RoleToRefPrefix.Add(TEXT("combobox"), TEXT("co"))
65 Вызывает RoleToRefPrefix.Add(TEXT("slider"), TEXT("sl"))
66 Вызывает RoleToRefPrefix.Add(TEXT("menubar"), TEXT("mb"))
67 Вызывает RoleToRefPrefix.Add(TEXT("menu"), TEXT("m"))
68 Вызывает RoleToRefPrefix.Add(TEXT("treeview"), TEXT("tv"))
69 Вызывает RoleToRefPrefix.Add(TEXT("listview"), TEXT("lv"))
70 Вызывает RoleToRefPrefix.Add(TEXT("listitem"), TEXT("li"))
71 Вызывает RoleToRefPrefix.Add(TEXT("scrollable"), TEXT("sc"))
72 Вызывает RoleToRefPrefix.Add(TEXT("splitter"), TEXT("sp"))
73 Вызывает RoleToRefPrefix.Add(TEXT("tab"), TEXT("t"))
74 Вызывает RoleToRefPrefix.Add(TEXT("tablist"), TEXT("tl"))
75 Вызывает RoleToRefPrefix.Add(TEXT("tooltip"), TEXT("tt"))
76 Вызывает RoleToRefPrefix.Add(TEXT("text"), TEXT("x"))
77 Вызывает RoleToRefPrefix.Add(TEXT("image"), TEXT("i"))
78 Вызывает RoleToRefPrefix.Add(TEXT("progressbar"), TEXT("pb"))
81 Вызывает StructuralContainers.Add(FName(TEXT("SBox")))
82 Вызывает StructuralContainers.Add(FName(TEXT("SBorder")))
83 Вызывает StructuralContainers.Add(FName(TEXT("SOverlay")))
84 Вызывает StructuralContainers.Add(FName(TEXT("SSpacer")))
85 Вызывает StructuralContainers.Add(FName(TEXT("SConstraintCanvas")))
86 Вызывает StructuralContainers.Add(FName(TEXT("SHorizontalBox")))
87 Вызывает StructuralContainers.Add(FName(TEXT("SVerticalBox")))
88 Вызывает StructuralContainers.Add(FName(TEXT("SGridPanel")))
89 Вызывает StructuralContainers.Add(FName(TEXT("SWrapBox")))
90 Вызывает StructuralContainers.Add(FName(TEXT("SWidgetSwitcher")))
91 Вызывает StructuralContainers.Add(FName(TEXT("SCanvas")))
92 Вызывает StructuralContainers.Add(FName(TEXT("SScaleBox")))
93 Вызывает StructuralContainers.Add(FName(TEXT("SSizeBox")))
94 Вызывает StructuralContainers.Add(FName(TEXT("SNullWidget")))
95 Вызывает StructuralContainers.Add(FName(TEXT("SInvalidationPanel")))
96 Вызывает StructuralContainers.Add(FName(TEXT("SRetainerWidget")))
```

<a id="sym-335338"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterWidgetRole

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 99 · function

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterWidgetRole(const FName & WidgetType,const FString & Role,const FString & RefPrefix)
```

AST · строки 99–104

```
101 Вызывает EnsureMapsInitialized()
102 Вызывает TypeToRole.Add(WidgetType, Role)
103 Вызывает RoleToRefPrefix.Add(Role, RefPrefix)
```

<a id="sym-335339"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterLabelExtractor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 106 · function

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterLabelExtractor(const FName & WidgetType,TFunction<FString (TSharedRef<SWidget>)> Extractor)
```

AST · строки 106–110

```
108 Вызывает EnsureMapsInitialized()
109 Вызывает CustomLabelExtractors.Add(WidgetType, MoveTemp(Extractor))
```

<a id="sym-335340"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterStateFlagsExtractor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 112 · function

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterStateFlagsExtractor(const FName & WidgetType,TFunction<TArray<FString> (TSharedRef<SWidget>)> Extractor)
```

AST · строки 112–116

```
114 Вызывает EnsureMapsInitialized()
115 Вызывает CustomStateFlagsExtractors.Add(WidgetType, MoveTemp(Extractor))
```

<a id="sym-335341"></a>

## FSlateInspectorToolsetSnapshotRenderer::FindRoleForType

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 118 · function

```
const FString * FSlateInspectorToolsetSnapshotRenderer::FindRoleForType(const FName & WidgetType,const FString & TypeString)
```

AST · строки 118–136

```
121 Если (const FString* Role = TypeToRole.Find(WidgetType))
123   Возвращает Role
127 Перебор — for (const TPair<FString, FString>& Pair : TemplatePrefixToRole)
129   Если (TypeString.StartsWith(Pair.Key))
131     Возвращает &Pair.Value
135 Возвращает nullptr
```

<a id="sym-335342"></a>

## FSlateInspectorToolsetSnapshotRenderer::Render

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 138 · function

```
FString FSlateInspectorToolsetSnapshotRenderer::Render(TSharedPtr<SWidget> Root,int32 MaxDepth,bool bIncludeSourceLocations,bool bResetCache)
```

AST · строки 138–170

```
140 Вызывает EnsureMapsInitialized()
142 Записывает в MaxDepth значение FMath::Max(MaxDepth, 0)
144 Если (bResetCache)
146   Вызывает FSlateInspectorToolsetRefCache::Get().Reset()
149 Объявляет — TStringBuilder<4096> Output;
151 Если (Root.IsValid())
153   Вызывает RenderWidget(Output, Root.ToSharedRef(), 0, 0, MaxDepth, bIncludeSourceLocations)
155 Иначе
158   Если (FSlateApplication::IsInitialized())
160     Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
161     Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
162     Перебор — for (const TSharedRef<SWindow>& Window : VisibleWindows)
164       Вызывает RenderWidget(Output, Window, 0, 0, MaxDepth, bIncludeSourceLocations)
169 Возвращает Output.ToString()
```

<a id="sym-335343"></a>

## FSlateInspectorToolsetSnapshotRenderer::RenderWidget

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 172 · function

```
void FSlateInspectorToolsetSnapshotRenderer::RenderWidget(FStringBuilderBase & Output,TSharedRef<SWidget> Widget,int32 IndentLevel,int32 CurrentDepth,int32 MaxDepth,bool bIncludeSourceLocations)
```

AST · строки 172–331

```
180 Если (CurrentDepth > MaxDepth)
182   Завершает вызов без значения
186 Если (Widget->GetVisibility() == EVisibility::Collapsed || Widget->GetVisibility() == EVisibility::Hidden)
188   Завершает вызов без значения
191 Объявляет — const FName WidgetType = Widget->GetType();
192 Объявляет — const FString TypeString = Widget->GetTypeAsString();
195 Если (StructuralContainers.Contains(WidgetType))
197   Объявляет — FChildren* Children = Widget->GetChildren();
198   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children->Num(); ++ChildIndex)
200     Вызывает RenderWidget(Output, Children->GetChildAt(ChildIndex), IndentLevel, CurrentDepth + 1, MaxDepth, bIncludeSourceLocations)
202   Завершает вызов без значения
206 Объявляет — const FString* Role = FindRoleForType(WidgetType, TypeString);
210 Объявляет — bool bAbsorbedTextChild = false;
211 Объявляет — FString AbsorbedText;
212 Объявляет — FChildren* Children = Widget->GetChildren();
213 Если (Children->Num() == 1)
215   Объявляет — TSharedRef<SWidget> OnlyChild = Children->GetChildAt(0);
216   Объявляет — static const FName TextBlockType(TEXT("STextBlock"));
217   Если (OnlyChild->GetType() == TextBlockType)
219     Объявляет — TSharedRef<STextBlock> TextBlock = StaticCastSharedRef<STextBlock>(OnlyChild);
220     Записывает в AbsorbedText значение TextBlock->GetText().ToString()
221     Записывает в bAbsorbedTextChild значение true
226 Если (!Role)
228   Объявляет — FString Label = ExtractLabel(Widget, TypeString);
229   Если (Label.IsEmpty() && !bAbsorbedTextChild)
231     Цикл — for (int32 ChildIndex = 0; ChildIndex < Children->Num(); ++ChildIndex)
233       Вызывает RenderWidget(Output, Children->GetChildAt(ChildIndex), IndentLevel, CurrentDepth + 1, MaxDepth, bIncludeSourceLocations)
235     Завершает вызов без значения
240 Объявляет — FString Label;
241 Если (bAbsorbedTextChild && !AbsorbedText.IsEmpty())
243   Записывает в Label значение AbsorbedText
245 Иначе
247   Записывает в Label значение ExtractLabel(Widget, TypeString)
250 Объявляет — FString StateFlags = ExtractStateFlags(Widget, TypeString);
253 Объявляет — FString RoleString = Role ? *Role : TEXT("generic");
254 Объявляет — const FString* RefPrefix = RoleToRefPrefix.Find(RoleString);
255 Объявляет — FString Prefix = RefPrefix ? *RefPrefix : TEXT("g");
257 Объявляет — FString Ref = FSlateInspectorToolsetRefCache::Get().GetOrAssignRef(Widget, Prefix);
260 Цикл — for (int32 Index = 0; Index < IndentLevel; ++Index)
262   Вызывает Output.Append(TEXT("  "))
265 Вызывает Output.Append(*RoleString)
267 Если (!Label.IsEmpty())
269   Вызывает Output.Append(TEXT(" \""))
271   Перебор — for (TCHAR Character : Label)
273     Выбор ветви — switch (Character)
275       Ветка TEXT('"')
275         Вызывает Output.Append(TEXT("\\\""))
275         Выходит из ближайшего цикла или switch — break;
276       Ветка TEXT('\\')
276         Вызывает Output.Append(TEXT("\\\\"))
276         Выходит из ближайшего цикла или switch — break;
277       Ветка TEXT('\n')
277         Вызывает Output.Append(TEXT("\\n"))
277         Выходит из ближайшего цикла или switch — break;
278       Ветка TEXT('\r')
278         Вызывает Output.Append(TEXT("\\r"))
278         Выходит из ближайшего цикла или switch — break;
279       Ветка TEXT('\t')
279         Вызывает Output.Append(TEXT("\\t"))
279         Выходит из ближайшего цикла или switch — break;
280       Ветка default
280         Вызывает Output.AppendChar(Character)
280         Выходит из ближайшего цикла или switch — break;
283   Вызывает Output.Append(TEXT("\""))
286 Если (!StateFlags.IsEmpty())
288   Вызывает Output.Append(TEXT(" "))
289   Вызывает Output.Append(*StateFlags)
293 Объявляет — const FGeometry& Geometry = Widget->GetCachedGeometry();
294 Объявляет — const FVector2D AbsolutePosition = Geometry.GetAbsolutePosition();
295 Объявляет — const FVector2D LocalSize = Geometry.GetLocalSize();
296 Вызывает Output.Appendf(TEXT(" [pos=%.0f,%.0f size=%.0f,%.0f]"), AbsolutePosition.X, AbsolutePosition.Y, LocalSize.X, LocalSize.Y)
298 Если (bIncludeSourceLocations)
300   Ветка препроцессора — #if !UE_BUILD_SHIPPING
301     Объявляет — FName CreatedInLocation = Widget->GetCreatedInLocation();
302     Если (!CreatedInLocation.IsNone())
304       Объявляет — FString FilePath = CreatedInLocation.GetPlainNameString();
305       Объявляет — int32 LineNumber = CreatedInLocation.GetNumber();
306       Объявляет — FString FileName = FPaths::GetCleanFilename(FilePath);
307       Если (LineNumber > 0)
309         Вызывает Output.Appendf(TEXT(" [src=%s:%d]"), *FileName, LineNumber)
311       Иначе
313         Вызывает Output.Appendf(TEXT(" [src=%s]"), *FileName)
319 Вызывает Output.Append(TEXT(" [ref="))
320 Вызывает Output.Append(*Ref)
321 Вызывает Output.Append(TEXT("]\n"))
324 Если (!bAbsorbedTextChild)
326   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children->Num(); ++ChildIndex)
328     Вызывает RenderWidget(Output, Children->GetChildAt(ChildIndex), IndentLevel + 1, CurrentDepth + 1, MaxDepth, bIncludeSourceLocations)
```

<a id="sym-335344"></a>

## FSlateInspectorToolsetSnapshotRenderer::ExtractLabel

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 333 · function

```
FString FSlateInspectorToolsetSnapshotRenderer::ExtractLabel(TSharedRef<SWidget> Widget,const FString & TypeString)
```

AST · строки 333–369

```
336 Ветка препроцессора — #if WITH_ACCESSIBILITY
337   Объявляет — FText AccessibleText = Widget->GetAccessibleText(EAccessibleType::Main);
338   Если (!AccessibleText.IsEmpty())
340     Возвращает AccessibleText.ToString()
345 Если (TypeString == TEXT("SWindow"))
347   Возвращает StaticCastSharedRef<SWindow>(Widget)->GetTitle().ToString()
349 Если (TypeString == TEXT("STextBlock"))
351   Возвращает StaticCastSharedRef<STextBlock>(Widget)->GetText().ToString()
353 Если (TypeString == TEXT("SEditableTextBox"))
355   Возвращает StaticCastSharedRef<SEditableTextBox>(Widget)->GetText().ToString()
357 Если (TypeString == TEXT("SDockTab"))
359   Возвращает StaticCastSharedRef<SDockTab>(Widget)->GetTabLabel().ToString()
363 Если (const auto* Extractor = CustomLabelExtractors.Find(Widget->GetType()))
365   Возвращает (*Extractor)(Widget)
368 Возвращает FString()
```

<a id="sym-335345"></a>

## FSlateInspectorToolsetSnapshotRenderer::ExtractStateFlags

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSnapshotRenderer.cpp, строка 371 · function

```
FString FSlateInspectorToolsetSnapshotRenderer::ExtractStateFlags(TSharedRef<SWidget> Widget,const FString & TypeString)
```

AST · строки 371–414

```
373 Объявляет — TArray<FString> Flags;
375 Если (!Widget->IsEnabled())
377   Вызывает Flags.Add(TEXT("disabled"))
380 Если (Widget->HasKeyboardFocus())
382   Вызывает Flags.Add(TEXT("focused"))
385 Если (TypeString == TEXT("SCheckBox"))
387   Объявляет — ECheckBoxState CheckedState = StaticCastSharedRef<SCheckBox>(Widget)->GetCheckedState();
388   Выбор ветви — switch (CheckedState)
390     Ветка ECheckBoxState::Checked
391       Вызывает Flags.Add(TEXT("checked"))
392       Выходит из ближайшего цикла или switch — break;
393     Ветка ECheckBoxState::Undetermined
394       Вызывает Flags.Add(TEXT("indeterminate"))
395       Выходит из ближайшего цикла или switch — break;
396     Ветка default
397       Вызывает Flags.Add(TEXT("unchecked"))
398       Выходит из ближайшего цикла или switch — break;
403 Если (const auto* Extractor = CustomStateFlagsExtractors.Find(Widget->GetType()))
405   Вызывает Flags.Append((*Extractor)(Widget))
408 Если (Flags.IsEmpty())
410   Возвращает FString()
413 Возвращает FString::Printf(TEXT("[%s]"), *FString::Join(Flags, TEXT(", ")))
```

<a id="sym-335346"></a>

## OnEnableSlateInspectorToolsetChanged

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSubsystem.cpp, строка 14 · function

```
void OnEnableSlateInspectorToolsetChanged(IConsoleVariable * Variable)
```

AST · строки 14–25

```
16 Если (GEditor == nullptr)
18   Завершает вызов без значения
21 Если (USlateInspectorToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<USlateInspectorToolsetSubsystem>())
23   Вызывает Subsystem->SetToolsetEnabled(Variable->GetBool())
```

<a id="sym-335347"></a>

## USlateInspectorToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSubsystem.cpp, строка 34 · function

```
void USlateInspectorToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 34–47

```
36 Вызывает Super::Initialize(Collection)
37 Вызывает SetToolsetEnabled(bEnableSlateInspectorToolset)
39 Если (FSlateApplication::IsInitialized())
41   Записывает в PostTickDelegateHandle значение FSlateApplication::Get().OnPostTick().AddUObject(this, &USlateInspectorToolsetSubsystem::OnSlatePostTick)
46 Записывает в RootObserverIdentifier значение FSlateInspectorToolsetObserverManager::Get().AddObserver(nullptr, 0)
```

<a id="sym-335348"></a>

## USlateInspectorToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSubsystem.cpp, строка 49 · function

```
void USlateInspectorToolsetSubsystem::Deinitialize()
```

AST · строки 49–64

```
51 Если (!RootObserverIdentifier.IsEmpty())
53   Вызывает FSlateInspectorToolsetObserverManager::Get().RemoveObserver(RootObserverIdentifier)
54   Вызывает RootObserverIdentifier.Empty()
57 Если (FSlateApplication::IsInitialized())
59   Вызывает FSlateApplication::Get().OnPostTick().Remove(PostTickDelegateHandle)
62 Вызывает SetToolsetEnabled(false)
63 Вызывает Super::Deinitialize()
```

<a id="sym-335349"></a>

## USlateInspectorToolsetSubsystem::OnSlatePostTick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSubsystem.cpp, строка 66 · function

```
void USlateInspectorToolsetSubsystem::OnSlatePostTick(float DeltaTime)
```

AST · строки 66–69

```
68 Вызывает FSlateInspectorToolsetObserverManager::Get().Tick(DeltaTime)
```

<a id="sym-335350"></a>

## USlateInspectorToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Private/SlateInspectorToolsetSubsystem.cpp, строка 71 · function

```
void USlateInspectorToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

AST · строки 71–83

```
73 Если (bEnabled && !bToolsetRegistered)
75   Вызывает UToolsetRegistry::RegisterToolsetClass(USlateInspectorToolset::StaticClass())
76   Записывает в bToolsetRegistered значение true
78 Иначе
78   Если (!bEnabled && bToolsetRegistered)
80     Вызывает UToolsetRegistry::UnregisterToolsetClass(USlateInspectorToolset::StaticClass())
81     Записывает в bToolsetRegistered значение false
```

<a id="sym-335351"></a>

## FSlateInspectorToolsetModifierKeys::ToModifierKeysState

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 31 · function

```
FModifierKeysState FSlateInspectorToolsetModifierKeys::ToModifierKeysState() const
```

Возвращает результат FModifierKeysState с аргументами bShift, bShift, bCtrl, bCtrl, bAlt, bAlt, bCmd, bCmd, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FModifierKeysState(bShift, bShift, bCtrl, bCtrl, bAlt, bAlt, bCmd, bCmd, false)
```

<a id="sym-335352"></a>

## USlateInspectorToolset::Snapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 92 · prototype

```
FString USlateInspectorToolset::Snapshot(const FString & Ref,int32 MaxDepth=30,bool bIncludeSourceLocations=false)
```

[Разбор связанной реализации](symbols-0336.md#sym-335304)

Комментарий исходника

```
Capture a Slate UI accessibility snapshot.  Use this to read the current
widget tree and discover refs for action tools (Click, Type, Hover, etc.).
A shallow root observer (depth 0) covers top-level windows automatically.
Before interacting with a specific window or panel, call Observe() on it
to get deep coverage, then Snapshot that subtree to see its contents.
Refs discovered by a previous Snapshot remain usable. You do NOT need to
call Snapshot again before every action.
@param Ref                      Subtree root ref. Empty = all windows.
@param MaxDepth                 Maximum depth (default 30).
@param bIncludeSourceLocations  Include [src=File:Line] tags showing where each widget was created in C++.
```

<a id="sym-335353"></a>

## USlateInspectorToolset::Observe

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 102 · prototype

```
FString USlateInspectorToolset::Observe(const FString & Ref,int32 MaxDepth=30)
```

[Разбор связанной реализации](symbols-0336.md#sym-335305)

Комментарий исходника

```
Register an observer on a widget subtree so its refs are continuously
kept up to date (~100ms tick).  Call this on the window or panel you are
about to work with. It ensures new widgets appearing in that subtree
are assigned refs automatically.  Unobserve when you are done.
A shallow root observer (depth 0) already covers top-level windows.
@param Ref       Root widget ref to observe. Empty = all visible windows.
@param MaxDepth  Maximum depth to walk from the root.
```

<a id="sym-335354"></a>

## USlateInspectorToolset::Unobserve

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 107 · prototype

```
bool USlateInspectorToolset::Unobserve(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0336.md#sym-335306)

Комментарий исходника

```
Remove an observer by its identifier.
@param Identifier  The identifier returned by Observe().
```

<a id="sym-335355"></a>

## USlateInspectorToolset::ListObservers

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 113 · prototype

```
FString USlateInspectorToolset::ListObservers()
```

[Разбор связанной реализации](symbols-0336.md#sym-335307)

Комментарий исходника

```
List all active observers as a JSON array for debugging.
Each entry includes the observer identifier, whether it is the root observer,
the root widget ref (if any), max depth, and cached snapshot size.
```

<a id="sym-335356"></a>

## USlateInspectorToolset::Screenshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 119 · prototype

```
FToolsetImage USlateInspectorToolset::Screenshot(const FString & Ref)
```

[Разбор связанной реализации](symbols-0336.md#sym-335308)

Комментарий исходника

```
Screenshot a Slate widget or the active editor window. Prefer this over
SceneTools.take_screenshot for Editor UI; use SceneTools only for 3D viewport.
@param Ref  Slate widget ref. Empty = active window.
```

<a id="sym-335357"></a>

## USlateInspectorToolset::Click

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 129 · prototype

```
bool USlateInspectorToolset::Click(const FString & Ref,const FString & Button=TEXT ("left"),bool DoubleClick=false,const FSlateInspectorToolsetModifierKeys & Modifiers=FSlateInspectorToolsetModifierKeys ())
```

[Разбор связанной реализации](symbols-0336.md#sym-335309)

Комментарий исходника

```
Click a Slate widget identified by its ref.
@param Ref         Slate widget ref.
@param Button      "left", "right", or "middle".
@param DoubleClick True for double-click.
@param Modifiers   Modifier keys held during the click.
```

<a id="sym-335358"></a>

## USlateInspectorToolset::Hover

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 134 · prototype

```
bool USlateInspectorToolset::Hover(const FString & Ref)
```

[Разбор связанной реализации](symbols-0336.md#sym-335310)

Комментарий исходника

```
Hover over a Slate widget, triggering any hover state or tooltip.
@param Ref  Slate widget ref.
```

<a id="sym-335359"></a>

## USlateInspectorToolset::Type

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 142 · prototype

```
bool USlateInspectorToolset::Type(const FString & Ref,const FString & Text,bool Submit=false)
```

[Разбор связанной реализации](symbols-0336.md#sym-335311)

Комментарий исходника

```
Type text into a Slate text input widget. Focuses the widget first,
then sends one key event per character.
@param Ref    Slate textbox ref.
@param Text   Text to type.
@param Submit Press Enter after typing.
```

<a id="sym-335360"></a>

## USlateInspectorToolset::PressKey

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 148 · prototype

```
bool USlateInspectorToolset::PressKey(const FString & Key)
```

[Разбор связанной реализации](symbols-0336.md#sym-335312)

Комментарий исходника

```
Press and release a keyboard key on the currently focused Slate widget.
Supports modifier prefixes: "Ctrl+C", "Shift+1".
@param Key  Key name with optional modifiers, e.g. "Enter", "Ctrl+A", "Shift+Tab".
```

<a id="sym-335361"></a>

## USlateInspectorToolset::SelectOption

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 155 · prototype

```
bool USlateInspectorToolset::SelectOption(const FString & Ref,const FString & Value)
```

[Разбор связанной реализации](symbols-0336.md#sym-335313)

Комментарий исходника

```
Select an option in a Slate combobox by its text label.
Opens the dropdown, finds the matching text, and clicks it.
@param Ref    Slate combobox ref.
@param Value  Exact option text to select.
```

<a id="sym-335362"></a>

## USlateInspectorToolset::Drag

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 162 · prototype

```
bool USlateInspectorToolset::Drag(const FString & StartRef,const FString & EndRef,const FSlateInspectorToolsetModifierKeys & Modifiers=FSlateInspectorToolsetModifierKeys ())
```

[Разбор связанной реализации](symbols-0336.md#sym-335315)

Комментарий исходника

```
Drag from one Slate widget to another (mouse down, move, release).
@param StartRef   Slate widget ref for the drag source.
@param EndRef     Slate widget ref for the drop target.
@param Modifiers  Modifier keys held during the drag.
```

<a id="sym-335363"></a>

## USlateInspectorToolset::Windows

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 168 · prototype

```
FString USlateInspectorToolset::Windows(const FString & Action=TEXT ("list"),int32 Index=-1)
```

[Разбор связанной реализации](symbols-0336.md#sym-335316)

Комментарий исходника

```
List, select, or close top-level Slate editor windows.
@param Action  "list" returns JSON array, "select" brings to front, "close" destroys.
@param Index   Window index for select/close.
```

<a id="sym-335364"></a>

## USlateInspectorToolset::WaitFor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 175 · prototype

```
bool USlateInspectorToolset::WaitFor(const FString & Text=TEXT (""),const FString & TextGone=TEXT (""))
```

[Разбор связанной реализации](symbols-0336.md#sym-335317)

Комментарий исходника

```
Check if text is present or absent in the Slate widget tree.
Non-blocking: checks once and returns immediately. Poll to wait.
@param Text       Text that must be present (empty = skip).
@param TextGone   Text that must be absent (empty = skip).
```

<a id="sym-335365"></a>

## USlateInspectorToolset::FillForm

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 181 · prototype

```
bool USlateInspectorToolset::FillForm(const TArray<FSlateInspectorToolsetFormField> & Fields)
```

[Разбор связанной реализации](symbols-0336.md#sym-335319)

Комментарий исходника

```
Fill multiple Slate form fields at once.
@param Fields  Array of {Ref, Value, FieldType} where FieldType is
               "textbox", "checkbox", or "combobox".
```

<a id="sym-335366"></a>

## USlateInspectorToolset::ResolveRefOrWarn

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 186 · prototype

```
TSharedPtr<SWidget> USlateInspectorToolset::ResolveRefOrWarn(const FString & Ref)
```

[Разбор связанной реализации](symbols-0336.md#sym-335300)

Комментарий исходника

```
Resolve a ref to a widget, logging a warning if it fails.
```

<a id="sym-335367"></a>

## USlateInspectorToolset::GetWidgetScreenCenter

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 189 · prototype

```
FVector2D USlateInspectorToolset::GetWidgetScreenCenter(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0336.md#sym-335301)

Комментарий исходника

```
Get the absolute screen-space center of a widget.
```

<a id="sym-335368"></a>

## USlateInspectorToolset::ParseMouseButtonKey

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 192 · prototype

```
FKey USlateInspectorToolset::ParseMouseButtonKey(const FString & Button)
```

[Разбор связанной реализации](symbols-0336.md#sym-335302)

Комментарий исходника

```
Map a button name ("left", "right", "middle") to an FKey.
```

<a id="sym-335369"></a>

## USlateInspectorToolset::SimulateClick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolset.h, строка 195 · prototype

```
bool USlateInspectorToolset::SimulateClick(TSharedRef<SWidget> Widget,FKey MouseButton,bool bDoubleClick,const FModifierKeysState & ModifierKeys=FModifierKeysState ())
```

[Разбор связанной реализации](symbols-0336.md#sym-335303)

Комментарий исходника

```
Simulate a mouse click at a widget's screen-space center.
```

<a id="sym-335370"></a>

## FSlateInspectorToolsetModule::StartupModule

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetModule.h, строка 11 · prototype

```
void FSlateInspectorToolsetModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-335371"></a>

## FSlateInspectorToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetModule.h, строка 13 · prototype

```
void FSlateInspectorToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335321)

<a id="sym-335372"></a>

## FSlateInspectorToolsetObserverManager::Get

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 37 · prototype

```
FSlateInspectorToolsetObserverManager & FSlateInspectorToolsetObserverManager::Get()
```

[Разбор связанной реализации](symbols-0336.md#sym-335322)

<a id="sym-335373"></a>

## FSlateInspectorToolsetObserverManager::AddObserver

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 46 · prototype

```
FString FSlateInspectorToolsetObserverManager::AddObserver(TSharedPtr<SWidget> RootWidget,int32 MaxDepth=30)
```

[Разбор связанной реализации](symbols-0336.md#sym-335323)

Комментарий исходника

```
Register an observer on a widget subtree.

@param RootWidget  The root of the subtree to observe.  Null = all visible windows.
@param MaxDepth    Maximum depth to walk.
@return The observer identifier (used with RemoveObserver and GetCachedSnapshot).
```

<a id="sym-335374"></a>

## FSlateInspectorToolsetObserverManager::RemoveObserver

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 53 · prototype

```
bool FSlateInspectorToolsetObserverManager::RemoveObserver(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0336.md#sym-335324)

Комментарий исходника

```
Remove an observer by identifier.

@return True if the observer was found and removed.
```

<a id="sym-335375"></a>

## FSlateInspectorToolsetObserverManager::GetObservers

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 56 · prototype

```
TArray<FSlateInspectorToolsetObserver> FSlateInspectorToolsetObserverManager::GetObservers() const
```

[Разбор связанной реализации](symbols-0336.md#sym-335326)

Комментарий исходника

```
Returns a copy of all active observers.
```

<a id="sym-335376"></a>

## FSlateInspectorToolsetObserverManager::GetCachedSnapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 63 · prototype

```
FString FSlateInspectorToolsetObserverManager::GetCachedSnapshot(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-0336.md#sym-335327)

Комментарий исходника

```
Returns the cached snapshot text for an observer.

@return The most recently rendered snapshot text, or empty if not found.
```

<a id="sym-335377"></a>

## FSlateInspectorToolsetObserverManager::FindMatchingObserverSnapshot

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 75 · prototype

```
FString FSlateInspectorToolsetObserverManager::FindMatchingObserverSnapshot(TSharedPtr<SWidget> RootWidget,int32 MaxDepth) const
```

[Разбор связанной реализации](symbols-0336.md#sym-335328)

Комментарий исходника

```
Find the best matching observer for the given root and return its cached snapshot.

A null RootWidget matches the root observer.  Otherwise, matches
an observer whose root is the given widget (preferring deeper MaxDepth).

@param RootWidget  The root to match. Null = root observer.
@param MaxDepth    Only match observers with at least this depth.
@return The cached snapshot text, or empty if no matching observer found.
```

<a id="sym-335378"></a>

## FSlateInspectorToolsetObserverManager::Tick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetObserverManager.h, строка 80 · prototype

```
void FSlateInspectorToolsetObserverManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0336.md#sym-335329)

Комментарий исходника

```
Called each Slate post-tick.  Throttled internally to ~100ms intervals.
```

<a id="sym-335379"></a>

## FSlateInspectorToolsetRefCache::Get

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 31 · prototype

```
FSlateInspectorToolsetRefCache & FSlateInspectorToolsetRefCache::Get()
```

[Разбор связанной реализации](symbols-0336.md#sym-335331)

<a id="sym-335380"></a>

## FSlateInspectorToolsetRefCache::GetOrAssignRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 44 · prototype

```
FString FSlateInspectorToolsetRefCache::GetOrAssignRef(TSharedRef<SWidget> Widget,const FString & RolePrefix)
```

[Разбор связанной реализации](symbols-0336.md#sym-335332)

Комментарий исходника

```
Returns existing ref or assigns a new one using the role prefix.

The role prefix determines the ref format: "b" for buttons produces
b1, b2, b3, etc.  Within a single snapshot pass, the same widget
always gets the same ref (deduplication via WidgetToRef lookup).

@param Widget      The widget to assign a ref to.
@param RolePrefix  Short prefix derived from the widget's role (e.g., "b", "tb", "cb").
@return The assigned ref string (e.g., "b3").
```

<a id="sym-335381"></a>

## FSlateInspectorToolsetRefCache::ResolveRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 52 · prototype

```
TSharedPtr<SWidget> FSlateInspectorToolsetRefCache::ResolveRef(const FString & Ref) const
```

[Разбор связанной реализации](symbols-0336.md#sym-335334)

Комментарий исходника

```
Resolves a ref string back to a live widget.

Returns nullptr if the ref is unknown or the widget has been destroyed
since the last snapshot.
```

<a id="sym-335382"></a>

## FSlateInspectorToolsetRefCache::FindRef

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 59 · prototype

```
FString FSlateInspectorToolsetRefCache::FindRef(TSharedRef<SWidget> Widget) const
```

[Разбор связанной реализации](symbols-0336.md#sym-335333)

Комментарий исходника

```
Looks up the ref for a widget without assigning one.

@return The ref string, or empty if the widget has no ref.
```

<a id="sym-335383"></a>

## FSlateInspectorToolsetRefCache::Reset

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 66 · prototype

```
void FSlateInspectorToolsetRefCache::Reset()
```

[Разбор связанной реализации](symbols-0336.md#sym-335335)

Комментарий исходника

```
Clears all mappings and resets counters to zero.
Observer-driven passes should NOT call this because they rely on
the append-only behavior to preserve existing refs.
```

<a id="sym-335384"></a>

## FSlateInspectorToolsetRefCache::PurgeExpired

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetRefCache.h, строка 74 · prototype

```
void FSlateInspectorToolsetRefCache::PurgeExpired()
```

[Разбор связанной реализации](symbols-0336.md#sym-335336)

Комментарий исходника

```
Removes entries whose widget has been destroyed (weak pointer expired).

Called periodically by the observer manager to prevent unbounded
map growth.  Safe to call at any time.
```

<a id="sym-335385"></a>

## FSlateInspectorToolsetSnapshotRenderer::Render

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 30 · prototype

```
FString FSlateInspectorToolsetSnapshotRenderer::Render(TSharedPtr<SWidget> Root,int32 MaxDepth=30,bool bIncludeSourceLocations=false,bool bResetCache=true)
```

[Разбор связанной реализации](symbols-0336.md#sym-335342)

Комментарий исходника

```
Render a snapshot starting from the given root widget.

@param Root                     The widget subtree to snapshot.  If null, snapshots all top-level windows.
@param MaxDepth                 Maximum recursion depth (default 30).
@param bIncludeSourceLocations  Include [src=File:Line] tags showing where each widget was created in C++.
@param bResetCache              When true (default), clears the ref cache before rendering.
                                Pass false for observer-driven passes that preserve existing refs.
@return Indented text representation of the widget tree.
```

<a id="sym-335386"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterWidgetRole

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 33 · prototype

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterWidgetRole(const FName & WidgetType,const FString & Role,const FString & RefPrefix)
```

[Разбор связанной реализации](symbols-0336.md#sym-335338)

Комментарий исходника

```
Register a custom widget type so it appears in snapshots.
```

<a id="sym-335387"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterLabelExtractor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 36 · prototype

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterLabelExtractor(const FName & WidgetType,TFunction<FString (TSharedRef<SWidget>)> Extractor)
```

[Разбор связанной реализации](symbols-0336.md#sym-335339)

Комментарий исходника

```
Register a custom label extractor for a widget type.
```

<a id="sym-335388"></a>

## FSlateInspectorToolsetSnapshotRenderer::RegisterStateFlagsExtractor

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 39 · prototype

```
void FSlateInspectorToolsetSnapshotRenderer::RegisterStateFlagsExtractor(const FName & WidgetType,TFunction<TArray<FString> (TSharedRef<SWidget>)> Extractor)
```

[Разбор связанной реализации](symbols-0336.md#sym-335340)

Комментарий исходника

```
Register a custom state flags extractor for a widget type.
```

<a id="sym-335389"></a>

## FSlateInspectorToolsetSnapshotRenderer::EnsureMapsInitialized

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 44 · prototype

```
void FSlateInspectorToolsetSnapshotRenderer::EnsureMapsInitialized()
```

[Разбор связанной реализации](symbols-0336.md#sym-335337)

Комментарий исходника

```
Initializes the type-to-role and structural-skip maps on first use.
```

<a id="sym-335390"></a>

## FSlateInspectorToolsetSnapshotRenderer::RenderWidget

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 47 · prototype

```
void FSlateInspectorToolsetSnapshotRenderer::RenderWidget(FStringBuilderBase & Output,TSharedRef<SWidget> Widget,int32 IndentLevel,int32 CurrentDepth,int32 MaxDepth,bool bIncludeSourceLocations)
```

[Разбор связанной реализации](symbols-0336.md#sym-335343)

Комментарий исходника

```
Recursive depth-first walk.
```

<a id="sym-335391"></a>

## FSlateInspectorToolsetSnapshotRenderer::ExtractLabel

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 56 · prototype

```
FString FSlateInspectorToolsetSnapshotRenderer::ExtractLabel(TSharedRef<SWidget> Widget,const FString & TypeString)
```

[Разбор связанной реализации](symbols-0336.md#sym-335344)

Комментарий исходника

```
Extract a human-readable label from a widget via type-specific methods.
```

<a id="sym-335392"></a>

## FSlateInspectorToolsetSnapshotRenderer::ExtractStateFlags

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 59 · prototype

```
FString FSlateInspectorToolsetSnapshotRenderer::ExtractStateFlags(TSharedRef<SWidget> Widget,const FString & TypeString)
```

[Разбор связанной реализации](symbols-0336.md#sym-335345)

Комментарий исходника

```
Extract state flags (visibility, enabled, checked, focused).
```

<a id="sym-335393"></a>

## FSlateInspectorToolsetSnapshotRenderer::FindRoleForType

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSnapshotRenderer.h, строка 62 · prototype

```
const FString * FSlateInspectorToolsetSnapshotRenderer::FindRoleForType(const FName & WidgetType,const FString & TypeString)
```

[Разбор связанной реализации](symbols-0336.md#sym-335341)

Комментарий исходника

```
Look up role for a widget type, handling template types via prefix matching.
```

<a id="sym-335394"></a>

## USlateInspectorToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSubsystem.h, строка 18 · prototype

```
void USlateInspectorToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0336.md#sym-335347)

<a id="sym-335395"></a>

## USlateInspectorToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSubsystem.h, строка 20 · prototype

```
void USlateInspectorToolsetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0336.md#sym-335348)

<a id="sym-335396"></a>

## USlateInspectorToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSubsystem.h, строка 23 · prototype

```
void USlateInspectorToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0336.md#sym-335350)

Комментарий исходника

```
Register or unregister the toolset at runtime.
```

<a id="sym-335397"></a>

## USlateInspectorToolsetSubsystem::OnSlatePostTick

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolset/Public/SlateInspectorToolsetSubsystem.h, строка 28 · prototype

```
void USlateInspectorToolsetSubsystem::OnSlatePostTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0336.md#sym-335349)

Комментарий исходника

```
Forwarded from FSlateApplication::OnPostTick to drive observer updates.
```

<a id="sym-335398"></a>

## SSlateInspectorToolsetTestPanel::Construct

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 10 · function

```
void SSlateInspectorToolsetTestPanel::Construct(const FArguments & InArgs)
```

AST · строки 10–125

```
12 Вызывает ComboOptions.Add(MakeShared<FString>(TEXT("Alpha")))
13 Вызывает ComboOptions.Add(MakeShared<FString>(TEXT("Beta")))
14 Вызывает ComboOptions.Add(MakeShared<FString>(TEXT("Gamma")))
15 Записывает в SelectedComboOption значение ComboOptions[0]
17 Операция — ChildSlot [ SNew(SVerticalBox) // Primary button + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SButton) .Text(FText::FromString(TEXT("Test Button"))) .OnClicked_Lambda([this]() { ++ButtonClickCount; return FReply::Handled(); }) ] // Second button (for double-click testing) + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SButton) .Text(FText::FromString(TEXT("Second Button"))) .OnClicked_Lambda([this]() { ++SecondButtonClickCount; return FReply::Handled(); }) ] // Single-line text box + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(TextBox, SEditableTextBox) .HintText(FText::FromString(TEXT("Type here"))) ] // Multi-line text box + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SBox) .HeightOverride(60) [ SAssignNew(MultiLineTextBox, SMultiLineEditableTextBox) .HintText(FText::FromString(TEXT("Multi-line"))) ] ] // Search box + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(SearchBox, SSearchBox) ] // Checkbox + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(CheckBox, SCheckBox) ] // Combobox + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ComboOptions) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NewValue, ESelectInfo::Type) { SelectedComboOption = NewValue; }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(FText::FromString(*Item)); }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(*SelectedComboOption); }) ] ] // Slider + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(Slider, SSlider) .Value(0.0f) .OnValueChanged_Lambda([this](float NewValue) { SliderValue = NewValue; }) ] // SpinBox + SVerticalBox::Slot().AutoHeight().Padding(4) [ SAssignNew(SpinBox, SSpinBox<float>) .MinValue(0.0f) .MaxValue(100.0f) .Value(0.0f) .OnValueChanged_Lambda([this](float NewValue) { SpinBoxValue = NewValue; }) ] // Static text label + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Static Label"))) ] ]
```

<a id="sym-335399"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 27 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890102()
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [this]
28 Операция — ++ButtonClickCount
29 Возвращает FReply::Handled()
```

<a id="sym-335400"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 39 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890202()
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [this]
40 Операция — ++SecondButtonClickCount
41 Возвращает FReply::Handled()
```

<a id="sym-335401"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890302

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 81 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890302(TSharedPtr<FString> NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Записывает в SelectedComboOption значение NewValue
```

<a id="sym-335402"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890402

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 85 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890402(TSharedPtr<FString> Item)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает SNew(STextBlock).Text(FText::FromString(*Item))
```

<a id="sym-335403"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890502

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 90 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890502()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Возвращает FText::FromString(*SelectedComboOption)
```

<a id="sym-335404"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890602

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 100 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890602(float NewValue)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Записывает в SliderValue значение NewValue
```

<a id="sym-335405"></a>

## SSlateInspectorToolsetTestPanel::Construct::__anond5e155890702

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.cpp, строка 113 · function

```
SSlateInspectorToolsetTestPanel::Construct::__anond5e155890702(float NewValue)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Записывает в SpinBoxValue значение NewValue
```

<a id="sym-335406"></a>

## SSlateInspectorToolsetTestPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.h, строка 23 · function

```
SSlateInspectorToolsetTestPanel::SLATE_BEGIN_ARGS(SSlateInspectorToolsetTestPanel)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-335407"></a>

## SSlateInspectorToolsetTestPanel::SLATE_END_ARGS

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTestPanel.h, строка 24 · prototype

```
SSlateInspectorToolsetTestPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-335408"></a>

## BEFORE_EACH

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 19 · function

```
BEFORE_EACH()
```

AST · строки 19–42

```
21 Записывает в SlateComponent значение MakeUnique<FCQTestSlateComponent>()
23 Записывает в TestPanel значение SNew(SSlateInspectorToolsetTestPanel)
25 Записывает в TestWindow значение SNew(SWindow) .Title(FText::FromString(TEXT("SlateInspectorToolset Test Window"))) .ScreenPosition(FVector2D(100, 100)) .ClientSize(FVector2D(400, 600)) .SupportsMaximize(false) .SupportsMinimize(false) .FocusWhenFirstShown(true) [ TestPanel.ToSharedRef() ]
36 Вызывает FSlateApplication::Get().AddWindow(TestWindow.ToSharedRef())
37 Вызывает TestWindow->MoveWindowTo(FVector2D(100, 100))
38 Вызывает TestWindow->BringToFront()
41 Вызывает FSlateApplication::Get().Tick()
```

<a id="sym-335409"></a>

## AFTER_EACH

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 44 · function

```
AFTER_EACH()
```

AST · строки 44–62

```
47 Перебор — for (const FSlateInspectorToolsetObserver& Observer : FSlateInspectorToolsetObserverManager::Get().GetObservers())
49   Если (!Observer.bRoot)
51     Вызывает FSlateInspectorToolsetObserverManager::Get().RemoveObserver(Observer.Identifier)
55 Если (TestWindow.IsValid())
57   Вызывает TestWindow->RequestDestroyWindow()
58   Вызывает TestWindow.Reset()
60 Вызывает TestPanel.Reset()
61 Вызывает SlateComponent.Reset()
```

<a id="sym-335410"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 66 · function

```
TEST_METHOD(Snapshot_ReturnsWidgetTree)
```

AST · строки 66–75

```
68 Объявляет — const FString Snapshot = SnapshotTestWindow();
69 Вызывает ASSERT_THAT(IsTrue(!Snapshot.IsEmpty()))
70 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("button"))))
71 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("textbox"))))
72 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("checkbox"))))
73 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("combobox"))))
74 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("slider"))))
```

<a id="sym-335411"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 77 · function

```
TEST_METHOD(Snapshot_SubtreeByRef)
```

AST · строки 77–87

```
79 Объявляет — const FString FullSnapshot = USlateInspectorToolset::Snapshot(TEXT(""), 30);
80 Вызывает ASSERT_THAT(IsTrue(FullSnapshot.Contains(TEXT("SlateInspectorToolset Test Window"))))
82 Объявляет — const FString WindowRef = FindRefByRole(FullSnapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
83 Вызывает ASSERT_THAT(IsTrue(!WindowRef.IsEmpty()))
85 Объявляет — const FString SubtreeSnapshot = USlateInspectorToolset::Snapshot(WindowRef, 30);
86 Вызывает ASSERT_THAT(IsTrue(SubtreeSnapshot.Contains(TEXT("button"))))
```

<a id="sym-335412"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 89 · function

```
TEST_METHOD(Snapshot_ContainsStaticLabel)
```

AST · строки 89–93

```
91 Объявляет — const FString Snapshot = SnapshotTestWindow();
92 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("Static Label"))))
```

<a id="sym-335413"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 95 · function

```
TEST_METHOD(Snapshot_ContainsSpinBox)
```

AST · строки 95–100

```
97 Объявляет — const FString Snapshot = SnapshotTestWindow();
99 Вызывает ASSERT_THAT(IsTrue(Snapshot.Contains(TEXT("slider"))))
```

<a id="sym-335414"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 104 · function

```
TEST_METHOD(Observe_CreatesObserver)
```

AST · строки 104–118

```
106 Объявляет — const FString Snapshot = SnapshotTestWindow();
107 Объявляет — const FString WindowRef = FindRefByRole(Snapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
108 Вызывает ASSERT_THAT(IsTrue(!WindowRef.IsEmpty()))
110 Объявляет — const FString Identifier = USlateInspectorToolset::Observe(WindowRef, 30);
111 Вызывает ASSERT_THAT(IsTrue(!Identifier.IsEmpty()))
112 Вызывает ASSERT_THAT(IsTrue(!Identifier.StartsWith(TEXT("Error"))))
114 Объявляет — const FString ObserverList = USlateInspectorToolset::ListObservers();
115 Вызывает ASSERT_THAT(IsTrue(ObserverList.Contains(Identifier)))
117 Вызывает USlateInspectorToolset::Unobserve(Identifier)
```

<a id="sym-335415"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 120 · function

```
TEST_METHOD(Observe_Deduplicates)
```

AST · строки 120–130

```
122 Объявляет — const FString Snapshot = SnapshotTestWindow();
123 Объявляет — const FString WindowRef = FindRefByRole(Snapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
125 Объявляет — const FString Identifier1 = USlateInspectorToolset::Observe(WindowRef, 30);
126 Объявляет — const FString Identifier2 = USlateInspectorToolset::Observe(WindowRef, 30);
127 Вызывает ASSERT_THAT(IsTrue(Identifier1 == Identifier2))
129 Вызывает USlateInspectorToolset::Unobserve(Identifier1)
```

<a id="sym-335416"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 132 · function

```
TEST_METHOD(Unobserve_RemovesObserver)
```

AST · строки 132–143

```
134 Объявляет — const FString Snapshot = SnapshotTestWindow();
135 Объявляет — const FString WindowRef = FindRefByRole(Snapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
136 Объявляет — const FString Identifier = USlateInspectorToolset::Observe(WindowRef, 30);
138 Объявляет — const bool bRemoved = USlateInspectorToolset::Unobserve(Identifier);
139 Вызывает ASSERT_THAT(IsTrue(bRemoved))
141 Объявляет — const FString ObserverList = USlateInspectorToolset::ListObservers();
142 Вызывает ASSERT_THAT(IsTrue(!ObserverList.Contains(Identifier)))
```

<a id="sym-335417"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 145 · function

```
TEST_METHOD(Unobserve_ReturnsFalseForUnknown)
```

AST · строки 145–149

```
147 Объявляет — const bool bRemoved = USlateInspectorToolset::Unobserve(TEXT("nonexistent_observer"));
148 Вызывает ASSERT_THAT(IsTrue(!bRemoved))
```

<a id="sym-335418"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 151 · function

```
TEST_METHOD(Observer_KeepsRefsAlive)
```

AST · строки 151–169

```
153 Объявляет — const FString Snapshot = SnapshotTestWindow();
154 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
155 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
157 Объявляет — const FString WindowRef = FindRefByRole(Snapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
158 Объявляет — const FString ObserverId = USlateInspectorToolset::Observe(WindowRef, 30);
160 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(15); }) .Then([this, ButtonRef, ObserverId]() { const bool bClicked = USlateInspectorToolset::Click(ButtonRef); ASSERT_THAT(IsTrue(bClicked)); ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount > 0)); USlateInspectorToolset::Unobserve(ObserverId); })
```

<a id="sym-335419"></a>

## TEST_METHOD::__anon18c3510c0102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 161 · function

```
TEST_METHOD::__anon18c3510c0102()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает SlateComponent->HaveTicksElapsed(15)
```

<a id="sym-335420"></a>

## TEST_METHOD::__anon18c3510c0202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 163 · function

```
TEST_METHOD::__anon18c3510c0202()
```

Лямбда AST · строки 163–168

```
162 Захват лямбды — [this, ButtonRef, ObserverId]
164 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef);
165 Вызывает ASSERT_THAT(IsTrue(bClicked))
166 Вызывает ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount > 0))
167 Вызывает USlateInspectorToolset::Unobserve(ObserverId)
```

<a id="sym-335421"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 173 · function

```
TEST_METHOD(Click_PressesButton)
```

AST · строки 173–188

```
175 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 0)); const bool bClicked = USlateInspectorToolset::Click(ButtonRef); ASSERT_THAT(IsTrue(bClicked)); ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 1)); })
```

<a id="sym-335422"></a>

## TEST_METHOD::__anon18c3510c0302

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 176 · function

```
TEST_METHOD::__anon18c3510c0302()
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335423"></a>

## TEST_METHOD::__anon18c3510c0402

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 178 · function

```
TEST_METHOD::__anon18c3510c0402()
```

Лямбда AST · строки 178–187

```
177 Захват лямбды — [this]
179 Объявляет — const FString Snapshot = SnapshotTestWindow();
180 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
181 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
183 Вызывает ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 0))
184 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef);
185 Вызывает ASSERT_THAT(IsTrue(bClicked))
186 Вызывает ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 1))
```

<a id="sym-335424"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 190 · function

```
TEST_METHOD(Click_MultipleButtons)
```

AST · строки 190–210

```
192 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button")); ASSERT_THAT(IsTrue(!FirstRef.IsEmpty())); ASSERT_THAT(IsTrue(!SecondRef.IsEmpty())); ASSERT_THAT(IsTrue(FirstRef != SecondRef)); USlateInspectorToolset::Click(FirstRef); USlateInspectorToolset::Click(SecondRef); USlateInspectorToolset::Click(FirstRef); ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 2)); ASSERT_THAT(IsTrue(TestPanel->SecondButtonClickCount == 1)); })
```

<a id="sym-335425"></a>

## TEST_METHOD::__anon18c3510c0502

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 193 · function

```
TEST_METHOD::__anon18c3510c0502()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this]
193 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335426"></a>

## TEST_METHOD::__anon18c3510c0602

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 195 · function

```
TEST_METHOD::__anon18c3510c0602()
```

Лямбда AST · строки 195–209

```
194 Захват лямбды — [this]
196 Объявляет — const FString Snapshot = SnapshotTestWindow();
197 Объявляет — const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
198 Объявляет — const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button"));
199 Вызывает ASSERT_THAT(IsTrue(!FirstRef.IsEmpty()))
200 Вызывает ASSERT_THAT(IsTrue(!SecondRef.IsEmpty()))
201 Вызывает ASSERT_THAT(IsTrue(FirstRef != SecondRef))
203 Вызывает USlateInspectorToolset::Click(FirstRef)
204 Вызывает USlateInspectorToolset::Click(SecondRef)
205 Вызывает USlateInspectorToolset::Click(FirstRef)
207 Вызывает ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 2))
208 Вызывает ASSERT_THAT(IsTrue(TestPanel->SecondButtonClickCount == 1))
```

<a id="sym-335427"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 212 · function

```
TEST_METHOD(Click_DoubleClick)
```

AST · строки 212–225

```
214 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), true); ASSERT_THAT(IsTrue(bClicked)); })
```

<a id="sym-335428"></a>

## TEST_METHOD::__anon18c3510c0702

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 215 · function

```
TEST_METHOD::__anon18c3510c0702()
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [this]
215 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335429"></a>

## TEST_METHOD::__anon18c3510c0802

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 217 · function

```
TEST_METHOD::__anon18c3510c0802()
```

Лямбда AST · строки 217–224

```
216 Захват лямбды — [this]
218 Объявляет — const FString Snapshot = SnapshotTestWindow();
219 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
220 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
222 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), true);
223 Вызывает ASSERT_THAT(IsTrue(bClicked))
```

<a id="sym-335430"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 227 · function

```
TEST_METHOD(Click_RightClick)
```

AST · строки 227–240

```
229 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("right")); ASSERT_THAT(IsTrue(bClicked)); })
```

<a id="sym-335431"></a>

## TEST_METHOD::__anon18c3510c0902

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 230 · function

```
TEST_METHOD::__anon18c3510c0902()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [this]
230 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335432"></a>

## TEST_METHOD::__anon18c3510c0a02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 232 · function

```
TEST_METHOD::__anon18c3510c0a02()
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [this]
233 Объявляет — const FString Snapshot = SnapshotTestWindow();
234 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
235 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
237 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("right"));
238 Вызывает ASSERT_THAT(IsTrue(bClicked))
```

<a id="sym-335433"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 242 · function

```
TEST_METHOD(Click_InvalidRef)
```

AST · строки 242–246

```
244 Объявляет — const bool bClicked = USlateInspectorToolset::Click(TEXT("nonexistent_ref"));
245 Вызывает ASSERT_THAT(IsTrue(!bClicked))
```

<a id="sym-335434"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 248 · function

```
TEST_METHOD(Click_WithShiftModifier)
```

AST · строки 248–264

```
250 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); FSlateInspectorToolsetModifierKeys Modifiers; Modifiers.bShift = true; const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers); ASSERT_THAT(IsTrue(bClicked)); ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 1)); })
```

<a id="sym-335435"></a>

## TEST_METHOD::__anon18c3510c0b02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 251 · function

```
TEST_METHOD::__anon18c3510c0b02()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [this]
251 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335436"></a>

## TEST_METHOD::__anon18c3510c0c02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 253 · function

```
TEST_METHOD::__anon18c3510c0c02()
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [this]
254 Объявляет — const FString Snapshot = SnapshotTestWindow();
255 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
256 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
258 Объявляет — FSlateInspectorToolsetModifierKeys Modifiers;
259 Записывает в Modifiers.bShift значение true
260 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers);
261 Вызывает ASSERT_THAT(IsTrue(bClicked))
262 Вызывает ASSERT_THAT(IsTrue(TestPanel->ButtonClickCount == 1))
```

<a id="sym-335437"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 266 · function

```
TEST_METHOD(Click_WithCtrlModifier)
```

AST · строки 266–281

```
268 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); FSlateInspectorToolsetModifierKeys Modifiers; Modifiers.bCtrl = true; const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers); ASSERT_THAT(IsTrue(bClicked)); })
```

<a id="sym-335438"></a>

## TEST_METHOD::__anon18c3510c0d02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 269 · function

```
TEST_METHOD::__anon18c3510c0d02()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335439"></a>

## TEST_METHOD::__anon18c3510c0e02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 271 · function

```
TEST_METHOD::__anon18c3510c0e02()
```

Лямбда AST · строки 271–280

```
270 Захват лямбды — [this]
272 Объявляет — const FString Snapshot = SnapshotTestWindow();
273 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
274 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
276 Объявляет — FSlateInspectorToolsetModifierKeys Modifiers;
277 Записывает в Modifiers.bCtrl значение true
278 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers);
279 Вызывает ASSERT_THAT(IsTrue(bClicked))
```

<a id="sym-335440"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 283 · function

```
TEST_METHOD(Click_WithMultipleModifiers)
```

AST · строки 283–300

```
285 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); FSlateInspectorToolsetModifierKeys Modifiers; Modifiers.bShift = true; Modifiers.bCtrl = true; Modifiers.bAlt = true; const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers); ASSERT_THAT(IsTrue(bClicked)); })
```

<a id="sym-335441"></a>

## TEST_METHOD::__anon18c3510c0f02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 286 · function

```
TEST_METHOD::__anon18c3510c0f02()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [this]
286 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335442"></a>

## TEST_METHOD::__anon18c3510c1002

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 288 · function

```
TEST_METHOD::__anon18c3510c1002()
```

Лямбда AST · строки 288–299

```
287 Захват лямбды — [this]
289 Объявляет — const FString Snapshot = SnapshotTestWindow();
290 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
291 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
293 Объявляет — FSlateInspectorToolsetModifierKeys Modifiers;
294 Записывает в Modifiers.bShift значение true
295 Записывает в Modifiers.bCtrl значение true
296 Записывает в Modifiers.bAlt значение true
297 Объявляет — const bool bClicked = USlateInspectorToolset::Click(ButtonRef, TEXT("left"), false, Modifiers);
298 Вызывает ASSERT_THAT(IsTrue(bClicked))
```

<a id="sym-335443"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 304 · function

```
TEST_METHOD(Drag_BetweenButtons)
```

AST · строки 304–319

```
306 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button")); ASSERT_THAT(IsTrue(!FirstRef.IsEmpty())); ASSERT_THAT(IsTrue(!SecondRef.IsEmpty())); const bool bDragged = USlateInspectorToolset::Drag(FirstRef, SecondRef); ASSERT_THAT(IsTrue(bDragged)); })
```

<a id="sym-335444"></a>

## TEST_METHOD::__anon18c3510c1102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 307 · function

```
TEST_METHOD::__anon18c3510c1102()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335445"></a>

## TEST_METHOD::__anon18c3510c1202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 309 · function

```
TEST_METHOD::__anon18c3510c1202()
```

Лямбда AST · строки 309–318

```
308 Захват лямбды — [this]
310 Объявляет — const FString Snapshot = SnapshotTestWindow();
311 Объявляет — const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
312 Объявляет — const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button"));
313 Вызывает ASSERT_THAT(IsTrue(!FirstRef.IsEmpty()))
314 Вызывает ASSERT_THAT(IsTrue(!SecondRef.IsEmpty()))
316 Объявляет — const bool bDragged = USlateInspectorToolset::Drag(FirstRef, SecondRef);
317 Вызывает ASSERT_THAT(IsTrue(bDragged))
```

<a id="sym-335446"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 321 · function

```
TEST_METHOD(Drag_WithModifiers)
```

AST · строки 321–336

```
323 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button")); FSlateInspectorToolsetModifierKeys Modifiers; Modifiers.bShift = true; const bool bDragged = USlateInspectorToolset::Drag(FirstRef, SecondRef, Modifiers); ASSERT_THAT(IsTrue(bDragged)); })
```

<a id="sym-335447"></a>

## TEST_METHOD::__anon18c3510c1302

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 324 · function

```
TEST_METHOD::__anon18c3510c1302()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — [this]
324 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335448"></a>

## TEST_METHOD::__anon18c3510c1402

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 326 · function

```
TEST_METHOD::__anon18c3510c1402()
```

Лямбда AST · строки 326–335

```
325 Захват лямбды — [this]
327 Объявляет — const FString Snapshot = SnapshotTestWindow();
328 Объявляет — const FString FirstRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
329 Объявляет — const FString SecondRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Second Button"));
331 Объявляет — FSlateInspectorToolsetModifierKeys Modifiers;
332 Записывает в Modifiers.bShift значение true
333 Объявляет — const bool bDragged = USlateInspectorToolset::Drag(FirstRef, SecondRef, Modifiers);
334 Вызывает ASSERT_THAT(IsTrue(bDragged))
```

<a id="sym-335449"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 338 · function

```
TEST_METHOD(Drag_InvalidStartRef)
```

AST · строки 338–342

```
340 Объявляет — const bool bDragged = USlateInspectorToolset::Drag(TEXT("nonexistent"), TEXT("nonexistent2"));
341 Вызывает ASSERT_THAT(IsTrue(!bDragged))
```

<a id="sym-335450"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 344 · function

```
TEST_METHOD(Drag_SliderChangesValue)
```

AST · строки 344–369

```
346 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { ASSERT_THAT(IsTrue(TestPanel->SliderValue == 0.0f)); const FString Snapshot = SnapshotTestWindow(); const TArray<FString> SliderRefs = FindAllRefsByRole(Snapshot, TEXT("slider")); // First slider ref is the SSlider, second is the SSpinBox. ASSERT_THAT(IsTrue(SliderRefs.Num() >= 1)); const FString SliderRef = SliderRefs[0]; // Drag from the slider to one of the buttons (to the right and up). // This should move the slider thumb and change the value. const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); const bool bDragged = USlateInspectorToolset::Drag(SliderRef, ButtonRef); ASSERT_THAT(IsTrue(bDragged)); // The slider value should have changed from its initial 0.0. // We can't predict the exact value since it depends on geometry, // but it should no longer be zero. ASSERT_THAT(IsTrue(TestPanel->SliderValue != 0.0f)); })
```

<a id="sym-335451"></a>

## TEST_METHOD::__anon18c3510c1502

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 347 · function

```
TEST_METHOD::__anon18c3510c1502()
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [this]
347 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335452"></a>

## TEST_METHOD::__anon18c3510c1602

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 349 · function

```
TEST_METHOD::__anon18c3510c1602()
```

Лямбда AST · строки 349–368

```
348 Захват лямбды — [this]
350 Вызывает ASSERT_THAT(IsTrue(TestPanel->SliderValue == 0.0f))
352 Объявляет — const FString Snapshot = SnapshotTestWindow();
353 Объявляет — const TArray<FString> SliderRefs = FindAllRefsByRole(Snapshot, TEXT("slider"));
355 Вызывает ASSERT_THAT(IsTrue(SliderRefs.Num() >= 1))
356 Объявляет — const FString SliderRef = SliderRefs[0];
360 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
361 Объявляет — const bool bDragged = USlateInspectorToolset::Drag(SliderRef, ButtonRef);
362 Вызывает ASSERT_THAT(IsTrue(bDragged))
367 Вызывает ASSERT_THAT(IsTrue(TestPanel->SliderValue != 0.0f))
```

<a id="sym-335453"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 373 · function

```
TEST_METHOD(Click_TogglesCheckbox)
```

AST · строки 373–391

```
375 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT("")); ASSERT_THAT(IsTrue(!CheckBoxRef.IsEmpty())); ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked())); USlateInspectorToolset::Click(CheckBoxRef); ASSERT_THAT(IsTrue(TestPanel->CheckBox->IsChecked())); USlateInspectorToolset::Click(CheckBoxRef); ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked())); })
```

<a id="sym-335454"></a>

## TEST_METHOD::__anon18c3510c1702

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 376 · function

```
TEST_METHOD::__anon18c3510c1702()
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [this]
376 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335455"></a>

## TEST_METHOD::__anon18c3510c1802

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 378 · function

```
TEST_METHOD::__anon18c3510c1802()
```

Лямбда AST · строки 378–390

```
377 Захват лямбды — [this]
379 Объявляет — const FString Snapshot = SnapshotTestWindow();
380 Объявляет — const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT(""));
381 Вызывает ASSERT_THAT(IsTrue(!CheckBoxRef.IsEmpty()))
383 Вызывает ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked()))
385 Вызывает USlateInspectorToolset::Click(CheckBoxRef)
386 Вызывает ASSERT_THAT(IsTrue(TestPanel->CheckBox->IsChecked()))
388 Вызывает USlateInspectorToolset::Click(CheckBoxRef)
389 Вызывает ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked()))
```

<a id="sym-335456"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 395 · function

```
TEST_METHOD(Type_EntersText)
```

AST · строки 395–404

```
397 Объявляет — const FString Snapshot = SnapshotTestWindow();
398 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
399 Вызывает ASSERT_THAT(IsTrue(!TextBoxRef.IsEmpty()))
401 Объявляет — const bool bTyped = USlateInspectorToolset::Type(TextBoxRef, TEXT("hello"));
402 Вызывает ASSERT_THAT(IsTrue(bTyped))
403 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("hello")))
```

<a id="sym-335457"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 406 · function

```
TEST_METHOD(Type_AppendsToExistingText)
```

AST · строки 406–414

```
408 Объявляет — const FString Snapshot = SnapshotTestWindow();
409 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
411 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT("foo"))
412 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT("bar"))
413 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("foobar")))
```

<a id="sym-335458"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 416 · function

```
TEST_METHOD(Type_SpecialCharacters)
```

AST · строки 416–423

```
418 Объявляет — const FString Snapshot = SnapshotTestWindow();
419 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
421 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT("a@b#c$d"))
422 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("a@b#c$d")))
```

<a id="sym-335459"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 425 · function

```
TEST_METHOD(Type_WithSubmit)
```

AST · строки 425–433

```
427 Объявляет — const FString Snapshot = SnapshotTestWindow();
428 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
429 Вызывает ASSERT_THAT(IsTrue(!TextBoxRef.IsEmpty()))
431 Объявляет — const bool bTyped = USlateInspectorToolset::Type(TextBoxRef, TEXT("submitted"), true);
432 Вызывает ASSERT_THAT(IsTrue(bTyped))
```

<a id="sym-335460"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 435 · function

```
TEST_METHOD(Type_IntoSearchBox)
```

AST · строки 435–448

```
437 Объявляет — const FString Snapshot = SnapshotTestWindow();
440 Объявляет — const TArray<FString> TextBoxRefs = FindAllRefsByRole(Snapshot, TEXT("textbox"));
442 Вызывает ASSERT_THAT(IsTrue(TextBoxRefs.Num() >= 2))
445 Объявляет — const FString SearchRef = TextBoxRefs.Last();
446 Объявляет — const bool bTyped = USlateInspectorToolset::Type(SearchRef, TEXT("search query"));
447 Вызывает ASSERT_THAT(IsTrue(bTyped))
```

<a id="sym-335461"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 450 · function

```
TEST_METHOD(Type_InvalidRef)
```

AST · строки 450–454

```
452 Объявляет — const bool bTyped = USlateInspectorToolset::Type(TEXT("nonexistent_ref"), TEXT("hello"));
453 Вызывает ASSERT_THAT(IsTrue(!bTyped))
```

<a id="sym-335462"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 458 · function

```
TEST_METHOD(PressKey_BackspaceDeletesCharacter)
```

AST · строки 458–476

```
460 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT("")); USlateInspectorToolset::Type(TextBoxRef, TEXT("abc")); ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("abc"))); // BackSpace should delete the last character. // Re-focus via Type to ensure the editable text has focus. USlateInspectorToolset::Type(TextBoxRef, TEXT("")); USlateInspectorToolset::PressKey(TEXT("BackSpace")); ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("ab"))); })
```

<a id="sym-335463"></a>

## TEST_METHOD::__anon18c3510c1902

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 461 · function

```
TEST_METHOD::__anon18c3510c1902()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this]
461 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335464"></a>

## TEST_METHOD::__anon18c3510c1a02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 463 · function

```
TEST_METHOD::__anon18c3510c1a02()
```

Лямбда AST · строки 463–475

```
462 Захват лямбды — [this]
464 Объявляет — const FString Snapshot = SnapshotTestWindow();
465 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
467 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT("abc"))
468 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("abc")))
472 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT(""))
473 Вызывает USlateInspectorToolset::PressKey(TEXT("BackSpace"))
474 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("ab")))
```

<a id="sym-335465"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 478 · function

```
TEST_METHOD(PressKey_SelectAllAndDelete)
```

AST · строки 478–495

```
480 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT("")); USlateInspectorToolset::Type(TextBoxRef, TEXT("hello world")); ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("hello world"))); // Ctrl+A to select all, then Delete to clear. USlateInspectorToolset::PressKey(TEXT("Ctrl+A")); USlateInspectorToolset::PressKey(TEXT("Delete")); ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString().IsEmpty())); })
```

<a id="sym-335466"></a>

## TEST_METHOD::__anon18c3510c1b02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 481 · function

```
TEST_METHOD::__anon18c3510c1b02()
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — [this]
481 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335467"></a>

## TEST_METHOD::__anon18c3510c1c02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 483 · function

```
TEST_METHOD::__anon18c3510c1c02()
```

Лямбда AST · строки 483–494

```
482 Захват лямбды — [this]
484 Объявляет — const FString Snapshot = SnapshotTestWindow();
485 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
487 Вызывает USlateInspectorToolset::Type(TextBoxRef, TEXT("hello world"))
488 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("hello world")))
491 Вызывает USlateInspectorToolset::PressKey(TEXT("Ctrl+A"))
492 Вызывает USlateInspectorToolset::PressKey(TEXT("Delete"))
493 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString().IsEmpty()))
```

<a id="sym-335468"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 499 · function

```
TEST_METHOD(Hover_ReturnsTrue)
```

AST · строки 499–512

```
501 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button")); ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty())); const bool bHovered = USlateInspectorToolset::Hover(ButtonRef); ASSERT_THAT(IsTrue(bHovered)); })
```

<a id="sym-335469"></a>

## TEST_METHOD::__anon18c3510c1d02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 502 · function

```
TEST_METHOD::__anon18c3510c1d02()
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — [this]
502 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335470"></a>

## TEST_METHOD::__anon18c3510c1e02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 504 · function

```
TEST_METHOD::__anon18c3510c1e02()
```

Лямбда AST · строки 504–511

```
503 Захват лямбды — [this]
505 Объявляет — const FString Snapshot = SnapshotTestWindow();
506 Объявляет — const FString ButtonRef = FindRefByRole(Snapshot, TEXT("button"), TEXT("Test Button"));
507 Вызывает ASSERT_THAT(IsTrue(!ButtonRef.IsEmpty()))
509 Объявляет — const bool bHovered = USlateInspectorToolset::Hover(ButtonRef);
510 Вызывает ASSERT_THAT(IsTrue(bHovered))
```

<a id="sym-335471"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 514 · function

```
TEST_METHOD(Hover_InvalidRef)
```

AST · строки 514–518

```
516 Объявляет — const bool bHovered = USlateInspectorToolset::Hover(TEXT("nonexistent_ref"));
517 Вызывает ASSERT_THAT(IsTrue(!bHovered))
```

<a id="sym-335472"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 522 · function

```
TEST_METHOD(PressKey_Escape)
```

AST · строки 522–526

```
524 Объявляет — const bool bPressed = USlateInspectorToolset::PressKey(TEXT("Escape"));
525 Вызывает ASSERT_THAT(IsTrue(bPressed))
```

<a id="sym-335473"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 528 · function

```
TEST_METHOD(PressKey_Tab)
```

AST · строки 528–532

```
530 Объявляет — const bool bPressed = USlateInspectorToolset::PressKey(TEXT("Tab"));
531 Вызывает ASSERT_THAT(IsTrue(bPressed))
```

<a id="sym-335474"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 536 · function

```
TEST_METHOD(SelectOption_ChangesCombobox)
```

AST · строки 536–552

```
538 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Alpha"))); const FString Snapshot = SnapshotTestWindow(); const FString ComboRef = FindRefByRole(Snapshot, TEXT("combobox"), TEXT("")); ASSERT_THAT(IsTrue(!ComboRef.IsEmpty())); const bool bSelected = USlateInspectorToolset::SelectOption(ComboRef, TEXT("Beta")); ASSERT_THAT(IsTrue(bSelected)); ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Beta"))); })
```

<a id="sym-335475"></a>

## TEST_METHOD::__anon18c3510c1f02

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 539 · function

```
TEST_METHOD::__anon18c3510c1f02()
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — [this]
539 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335476"></a>

## TEST_METHOD::__anon18c3510c2002

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 541 · function

```
TEST_METHOD::__anon18c3510c2002()
```

Лямбда AST · строки 541–551

```
540 Захват лямбды — [this]
542 Вызывает ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Alpha")))
544 Объявляет — const FString Snapshot = SnapshotTestWindow();
545 Объявляет — const FString ComboRef = FindRefByRole(Snapshot, TEXT("combobox"), TEXT(""));
546 Вызывает ASSERT_THAT(IsTrue(!ComboRef.IsEmpty()))
548 Объявляет — const bool bSelected = USlateInspectorToolset::SelectOption(ComboRef, TEXT("Beta"));
549 Вызывает ASSERT_THAT(IsTrue(bSelected))
550 Вызывает ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Beta")))
```

<a id="sym-335477"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 554 · function

```
TEST_METHOD(SelectOption_InvalidOption)
```

AST · строки 554–569

```
556 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString ComboRef = FindRefByRole(Snapshot, TEXT("combobox"), TEXT("")); ASSERT_THAT(IsTrue(!ComboRef.IsEmpty())); const bool bSelected = USlateInspectorToolset::SelectOption(ComboRef, TEXT("Nonexistent")); ASSERT_THAT(IsTrue(!bSelected)); // Original selection unchanged. ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Alpha"))); })
```

<a id="sym-335478"></a>

## TEST_METHOD::__anon18c3510c2102

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 557 · function

```
TEST_METHOD::__anon18c3510c2102()
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — [this]
557 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335479"></a>

## TEST_METHOD::__anon18c3510c2202

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 559 · function

```
TEST_METHOD::__anon18c3510c2202()
```

Лямбда AST · строки 559–568

```
558 Захват лямбды — [this]
560 Объявляет — const FString Snapshot = SnapshotTestWindow();
561 Объявляет — const FString ComboRef = FindRefByRole(Snapshot, TEXT("combobox"), TEXT(""));
562 Вызывает ASSERT_THAT(IsTrue(!ComboRef.IsEmpty()))
564 Объявляет — const bool bSelected = USlateInspectorToolset::SelectOption(ComboRef, TEXT("Nonexistent"));
565 Вызывает ASSERT_THAT(IsTrue(!bSelected))
567 Вызывает ASSERT_THAT(IsTrue(*TestPanel->SelectedComboOption == TEXT("Alpha")))
```

<a id="sym-335480"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 573 · function

```
TEST_METHOD(FillForm_TextBox)
```

AST · строки 573–589

```
575 Объявляет — const FString Snapshot = SnapshotTestWindow();
576 Объявляет — const FString TextBoxRef = FindRefByRole(Snapshot, TEXT("textbox"), TEXT(""));
577 Вызывает ASSERT_THAT(IsTrue(!TextBoxRef.IsEmpty()))
579 Объявляет — TArray<FSlateInspectorToolsetFormField> Fields;
580 Объявляет — FSlateInspectorToolsetFormField Field;
581 Записывает в Field.Ref значение TextBoxRef
582 Записывает в Field.Value значение TEXT("form value")
583 Записывает в Field.FieldType значение TEXT("textbox")
584 Вызывает Fields.Add(Field)
586 Объявляет — const bool bFilled = USlateInspectorToolset::FillForm(Fields);
587 Вызывает ASSERT_THAT(IsTrue(bFilled))
588 Вызывает ASSERT_THAT(IsTrue(TestPanel->TextBox->GetText().ToString() == TEXT("form value")))
```

<a id="sym-335481"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 591 · function

```
TEST_METHOD(FillForm_Checkbox)
```

AST · строки 591–613

```
593 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT("")); ASSERT_THAT(IsTrue(!CheckBoxRef.IsEmpty())); ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked())); TArray<FSlateInspectorToolsetFormField> Fields; FSlateInspectorToolsetFormField Field; Field.Ref = CheckBoxRef; Field.Value = TEXT("true"); Field.FieldType = TEXT("checkbox"); Fields.Add(Field); const bool bFilled = USlateInspectorToolset::FillForm(Fields); ASSERT_THAT(IsTrue(bFilled)); ASSERT_THAT(IsTrue(TestPanel->CheckBox->IsChecked())); })
```

<a id="sym-335482"></a>

## TEST_METHOD::__anon18c3510c2302

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 594 · function

```
TEST_METHOD::__anon18c3510c2302()
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [this]
594 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335483"></a>

## TEST_METHOD::__anon18c3510c2402

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 596 · function

```
TEST_METHOD::__anon18c3510c2402()
```

Лямбда AST · строки 596–612

```
595 Захват лямбды — [this]
597 Объявляет — const FString Snapshot = SnapshotTestWindow();
598 Объявляет — const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT(""));
599 Вызывает ASSERT_THAT(IsTrue(!CheckBoxRef.IsEmpty()))
600 Вызывает ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked()))
602 Объявляет — TArray<FSlateInspectorToolsetFormField> Fields;
603 Объявляет — FSlateInspectorToolsetFormField Field;
604 Записывает в Field.Ref значение CheckBoxRef
605 Записывает в Field.Value значение TEXT("true")
606 Записывает в Field.FieldType значение TEXT("checkbox")
607 Вызывает Fields.Add(Field)
609 Объявляет — const bool bFilled = USlateInspectorToolset::FillForm(Fields);
610 Вызывает ASSERT_THAT(IsTrue(bFilled))
611 Вызывает ASSERT_THAT(IsTrue(TestPanel->CheckBox->IsChecked()))
```

<a id="sym-335484"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 615 · function

```
TEST_METHOD(FillForm_CheckboxAlreadyInDesiredState)
```

AST · строки 615–637

```
617 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { const FString Snapshot = SnapshotTestWindow(); const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT("")); ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked())); TArray<FSlateInspectorToolsetFormField> Fields; FSlateInspectorToolsetFormField Field; Field.Ref = CheckBoxRef; Field.Value = TEXT("false"); Field.FieldType = TEXT("checkbox"); Fields.Add(Field); // Should succeed without clicking (already unchecked). const bool bFilled = USlateInspectorToolset::FillForm(Fields); ASSERT_THAT(IsTrue(bFilled)); ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked())); })
```

<a id="sym-335485"></a>

## TEST_METHOD::__anon18c3510c2502

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 618 · function

```
TEST_METHOD::__anon18c3510c2502()
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — [this]
618 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-335486"></a>

## TEST_METHOD::__anon18c3510c2602

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 620 · function

```
TEST_METHOD::__anon18c3510c2602()
```

Лямбда AST · строки 620–636

```
619 Захват лямбды — [this]
621 Объявляет — const FString Snapshot = SnapshotTestWindow();
622 Объявляет — const FString CheckBoxRef = FindRefByRole(Snapshot, TEXT("checkbox"), TEXT(""));
623 Вызывает ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked()))
625 Объявляет — TArray<FSlateInspectorToolsetFormField> Fields;
626 Объявляет — FSlateInspectorToolsetFormField Field;
627 Записывает в Field.Ref значение CheckBoxRef
628 Записывает в Field.Value значение TEXT("false")
629 Записывает в Field.FieldType значение TEXT("checkbox")
630 Вызывает Fields.Add(Field)
633 Объявляет — const bool bFilled = USlateInspectorToolset::FillForm(Fields);
634 Вызывает ASSERT_THAT(IsTrue(bFilled))
635 Вызывает ASSERT_THAT(IsTrue(!TestPanel->CheckBox->IsChecked()))
```

<a id="sym-335487"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 641 · function

```
TEST_METHOD(WaitFor_FindsExistingText)
```

AST · строки 641–645

```
643 Объявляет — const bool bFound = USlateInspectorToolset::WaitFor(TEXT("Static Label"));
644 Вызывает ASSERT_THAT(IsTrue(bFound))
```

<a id="sym-335488"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 647 · function

```
TEST_METHOD(WaitFor_DoesNotFindMissingText)
```

AST · строки 647–651

```
649 Объявляет — const bool bFound = USlateInspectorToolset::WaitFor(TEXT("This Text Does Not Exist"));
650 Вызывает ASSERT_THAT(IsTrue(!bFound))
```

<a id="sym-335489"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 653 · function

```
TEST_METHOD(WaitFor_TextGone)
```

AST · строки 653–657

```
655 Объявляет — const bool bGone = USlateInspectorToolset::WaitFor(TEXT(""), TEXT("This Text Does Not Exist"));
656 Вызывает ASSERT_THAT(IsTrue(bGone))
```

<a id="sym-335490"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 659 · function

```
TEST_METHOD(WaitFor_TextGoneFails)
```

AST · строки 659–663

```
661 Объявляет — const bool bGone = USlateInspectorToolset::WaitFor(TEXT(""), TEXT("Static Label"));
662 Вызывает ASSERT_THAT(IsTrue(!bGone))
```

<a id="sym-335491"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 667 · function

```
TEST_METHOD(Windows_ListContainsTestWindow)
```

AST · строки 667–671

```
669 Объявляет — const FString WindowList = USlateInspectorToolset::Windows(TEXT("list"));
670 Вызывает ASSERT_THAT(IsTrue(WindowList.Contains(TEXT("SlateInspectorToolset Test Window"))))
```

<a id="sym-335492"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 675 · function

```
TEST_METHOD(PurgeExpired_CleansDeadRefs)
```

AST · строки 675–691

```
677 Объявляет — TSharedRef<STextBlock> EphemeralWidget = SNew(STextBlock).Text(FText::FromString(TEXT("Ephemeral")));
678 Объявляет — const FString Ref = FSlateInspectorToolsetRefCache::Get().GetOrAssignRef(EphemeralWidget, TEXT("x"));
679 Вызывает ASSERT_THAT(IsTrue(!Ref.IsEmpty()))
681 Объявляет — TSharedPtr<SWidget> Resolved = FSlateInspectorToolsetRefCache::Get().ResolveRef(Ref);
682 Вызывает ASSERT_THAT(IsTrue(Resolved.IsValid()))
685 Вызывает Resolved.Reset()
686 Записывает в EphemeralWidget значение SNew(STextBlock)
688 Вызывает FSlateInspectorToolsetRefCache::Get().PurgeExpired()
689 Объявляет — TSharedPtr<SWidget> ResolvedAfterPurge = FSlateInspectorToolsetRefCache::Get().ResolveRef(Ref);
690 Вызывает ASSERT_THAT(IsTrue(!ResolvedAfterPurge.IsValid()))
```

<a id="sym-335493"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 693 · function

```
TEST_METHOD(FindRef_ReturnsEmptyForUnknownWidget)
```

AST · строки 693–698

```
695 Объявляет — TSharedRef<STextBlock> Widget = SNew(STextBlock);
696 Объявляет — const FString Ref = FSlateInspectorToolsetRefCache::Get().FindRef(Widget);
697 Вызывает ASSERT_THAT(IsTrue(Ref.IsEmpty()))
```

<a id="sym-335494"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 700 · function

```
TEST_METHOD(ResolveRef_ReturnsNullForUnknownRef)
```

AST · строки 700–704

```
702 Объявляет — TSharedPtr<SWidget> Resolved = FSlateInspectorToolsetRefCache::Get().ResolveRef(TEXT("zzz999"));
703 Вызывает ASSERT_THAT(IsTrue(!Resolved.IsValid()))
```

<a id="sym-335495"></a>

## SnapshotTestWindow

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 710 · function

```
FString SnapshotTestWindow()
```

AST · строки 710–720

```
713 Объявляет — const FString FullSnapshot = USlateInspectorToolset::Snapshot(TEXT(""), 30);
714 Объявляет — const FString WindowRef = FindRefByRole(FullSnapshot, TEXT("window"), TEXT("SlateInspectorToolset Test Window"));
715 Если (WindowRef.IsEmpty())
717   Возвращает FString()
719 Возвращает USlateInspectorToolset::Snapshot(WindowRef, 30)
```

<a id="sym-335496"></a>

## FindRefByRole

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 722 · function

```
FString FindRefByRole(const FString & Snapshot,const FString & Role,const FString & Label)
```

AST · строки 722–749

```
724 Объявляет — TArray<FString> Lines;
725 Вызывает Snapshot.ParseIntoArrayLines(Lines)
726 Перебор — for (const FString& Line : Lines)
728   Объявляет — FString Trimmed = Line.TrimStartAndEnd();
729   Если (!Trimmed.StartsWith(Role))
731     Переходит к следующей итерации — continue;
733   Если (!Label.IsEmpty() && !Trimmed.Contains(Label))
735     Переходит к следующей итерации — continue;
737   Объявляет — int32 RefStart = Trimmed.Find(TEXT("[ref="));
738   Если (RefStart != INDEX_NONE)
740     Обновляет RefStart операцией += с 5
741     Объявляет — int32 RefEnd = Trimmed.Find(TEXT("]"), ESearchCase::IgnoreCase, ESearchDir::FromStart, RefStart);
742     Если (RefEnd != INDEX_NONE)
744       Возвращает Trimmed.Mid(RefStart, RefEnd - RefStart)
748 Возвращает FString()
```

<a id="sym-335497"></a>

## FindAllRefsByRole

Plugins/Experimental/Toolsets/SlateInspectorToolset/Source/SlateInspectorToolsetTests/Private/SlateInspectorToolsetTests.cpp, строка 751 · function

```
TArray<FString> FindAllRefsByRole(const FString & Snapshot,const FString & Role)
```

AST · строки 751–775

```
753 Объявляет — TArray<FString> Refs;
754 Объявляет — TArray<FString> Lines;
755 Вызывает Snapshot.ParseIntoArrayLines(Lines)
756 Перебор — for (const FString& Line : Lines)
758   Объявляет — FString Trimmed = Line.TrimStartAndEnd();
759   Если (!Trimmed.StartsWith(Role))
761     Переходит к следующей итерации — continue;
763   Объявляет — int32 RefStart = Trimmed.Find(TEXT("[ref="));
764   Если (RefStart != INDEX_NONE)
766     Обновляет RefStart операцией += с 5
767     Объявляет — int32 RefEnd = Trimmed.Find(TEXT("]"), ESearchCase::IgnoreCase, ESearchDir::FromStart, RefStart);
768     Если (RefEnd != INDEX_NONE)
770       Вызывает Refs.Add(Trimmed.Mid(RefStart, RefEnd - RefStart))
774 Возвращает Refs
```

<a id="sym-335498"></a>

## FStateTreeToolsetModule::StartupModule

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Private/StateTreeToolset.cpp, строка 7 · function

```
void FStateTreeToolsetModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-335499"></a>

## FStateTreeToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Private/StateTreeToolset.cpp, строка 11 · function

```
void FStateTreeToolsetModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-335500"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Private/StateTreeToolset.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FStateTreeToolsetModule,StateTreeToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-335501"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Private/StateTreeToolset.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogStateTreeToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-335502"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Public/StateTreeToolset.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStateTreeToolset,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-335503"></a>

## FStateTreeToolsetModule::StartupModule

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Public/StateTreeToolset.h, строка 13 · prototype

```
void FStateTreeToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335498)

<a id="sym-335504"></a>

## FStateTreeToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/StateTreeToolset/Source/StateTreeToolset/Public/StateTreeToolset.h, строка 14 · prototype

```
void FStateTreeToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335499)

<a id="sym-335505"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 35 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_HappyPath)
```

Границы Ctags · строки 35–340

```
39 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_HappyPath_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
48 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
56 Вызывает It("CreateWidgetBlueprint returns valid pointer", [this]() { TestNotNull(TEXT("BP created"), BP); })
61 Вызывает It("CreateWidgetBlueprint sets correct parent class", [this]() { TestNotNull(TEXT("BP exists"), BP); TestTrue(TEXT("Parent is UserWidget"), BP->ParentClass == UUserWidget::StaticClass()); })
67 Вызывает It("CreateWidgetBlueprint creates no root", [this]() { TestNotNull(TEXT("BP created"), BP); if (BP) { TestNull(TEXT("No root widget"), BP->WidgetTree->RootWidget.Get()); } })
78 Вызывает It("AddWidget returns valid info of correct class", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MyText"), nullptr); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("Is TextBlock"), Info.Widget->IsA<UTextBlock>()); TestEqual(TEXT("Name matches"), Info.WidgetName, FName("MyText")); })
86 Вызывает It("AddWidget parent and slot populated", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ParentTest"), RootPanelWidget); UWidget* Root = BP->WidgetTree->RootWidget; TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("Parent is root"), Info.Parent == Root); })
98 Вызывает It("AddWidget creates correct slot type", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotTest"), RootPanelWidget); TestNotNull(TEXT("Has slot"), Info.Slot.Get()); TestTrue(TEXT("Slot is CanvasPanelSlot"), Info.Slot->GetClass()->GetName().Contains(TEXT("CanvasPanel"))); // Add VBox, then child - VBox child should get VerticalBoxSlot FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), RootPanelWidget); FUMGWidgetInfo VChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VChild"), VBoxInfo.Widget); TestNotNull(TEXT("VChild created"), VChildInfo.Widget.Get()); TestTrue(TEXT("Slot is VerticalBoxSlot"), VChildInfo.Slot->GetClass()->GetName().Contains(TEXT("VerticalBox"))); })
114 Вызывает It("AddWidget WidgetClassPath is populated", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ClassPathTest"), nullptr); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("ClassPath non-empty"), !Info.WidgetClassPath.ToString().IsEmpty()); TestTrue(TEXT("ClassPath contains TextBlock"), Info.WidgetClassPath.ToString().Contains(TEXT("TextBlock"))); })
124 Вызывает It("GetWidgets returns Info and full tree", [this]() { FUMGWidgetInfo VBInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VB"), nullptr); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("T1"), VBInfo.Widget); UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("I1"), VBInfo.Widget); FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); TestEqual(TEXT("3 widgets total"), TreeInfo.Widgets.Num(), 3); // VB + T1 + I1 // Verify merged Info fields TestTrue(TEXT("ParentClass is UserWidget"), TreeInfo.Info.ParentClass == UUserWidget::StaticClass()); TestTrue(TEXT("RootWidgetClass is Vertical Box"), TreeInfo.Info.RootWidgetClass == UVerticalBox::StaticClass()); TestEqual(TEXT("WidgetCount matches"), TreeInfo.Info.WidgetCount, 3); })
139 Вызывает It("GetWidgets parent pointers valid", [this]() { UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), nullptr); FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); // Root has no parent TestNull(TEXT("Root parent is null"), TreeInfo.Widgets[0].Parent.Get()); // Child's parent is root if (TreeInfo.Widgets.Num() > 1) { TestTrue(TEXT("Child parent is root"), TreeInfo.Widgets[1].Parent == TreeInfo.Widgets[0].Widget); } })
153 Вызывает It("GetWidgets depth-first order (parent before child)", [this]() { FUMGWidgetInfo PInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("P"), nullptr); FUMGWidgetInfo CInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), PInfo.Widget); FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); int32 ParentIdx = INDEX_NONE, ChildIdx = INDEX_NONE; for (int32 i = 0; i < TreeInfo.Widgets.Num(); i++) { if (TreeInfo.Widgets[i].WidgetName == PInfo.WidgetName) ParentIdx = i; if (TreeInfo.Widgets[i].WidgetName == CInfo.WidgetName) ChildIdx = i; } TestTrue(TEXT("Parent before child"), ParentIdx < ChildIdx); })
171 Вызывает It("GetNamedSlots returns bindings after SetNamedSlotContent", [this]() { UUMGToolSet::SetNamedSlotContent(BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotRoot")); TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); TestTrue(TEXT("Has slot entries"), Slots.Num() > 0); TestEqual(TEXT("Slot name matches"), Slots[0].SlotName, FName("TestSlot")); TestNotNull(TEXT("Content widget set"), Slots[0].ContentWidget.Get()); })
182 Вызывает It("RemoveWidget removes from tree", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("RemoveMe"), nullptr); bool bRemoved = UUMGToolSet::RemoveWidget(BP, Info.Widget); TestTrue(TEXT("Removed"), bRemoved); TestNull(TEXT("Widget gone"), BP->WidgetTree->FindWidget(Info.WidgetName)); })
190 Вызывает It("RenameWidget returns info with new name", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("OldName"), nullptr); FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "NewName"); TestNotNull(TEXT("Renamed"), Renamed.Widget.Get()); TestEqual(TEXT("New name"), Renamed.WidgetName, FName("NewName")); })
198 Вызывает It("CompileWidgetBlueprint succeeds", [this]() { UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("CompileTest"), nullptr); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiled"), bCompiled); })
205 Вызывает It("SetWidgetVariable registers GUID and compiles", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VarTest"), nullptr); UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true); TestTrue(TEXT("Is variable"), Info.Widget->bIsVariable); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles with variable"), bCompiled); })
214 Вызывает It("ListWidgetClasses finds widgets", [this]() { TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT("")); TestTrue(TEXT("Found many classes"), Classes.Num() > 10); })
220 Вызывает It("ListWidgetClasses returns Category matching the widget's palette category", [this]() { TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT("")); const FUMGWidgetClassEntry* TextBlockEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UTextBlock::StaticClass(); }); const FUMGWidgetClassEntry* CanvasEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UCanvasPanel::StaticClass(); }); TestNotNull(TEXT("TextBlock entry present"), TextBlockEntry); TestNotNull(TEXT("CanvasPanel entry present"), CanvasEntry); if (TextBlockEntry) { TestEqual(TEXT("TextBlock category"), TextBlockEntry->Category.ToString(), GetMutableDefault<UTextBlock>()->GetPaletteCategory().ToString()); } if (CanvasEntry) { TestEqual(TEXT("CanvasPanel category"), CanvasEntry->Category.ToString(), GetMutableDefault<UCanvasPanel>()->GetPaletteCategory().ToString()); } })
246 Вызывает It("ListWidgetClasses populates Category for every entry", [this]() { TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT("")); TestTrue(TEXT("Has entries to inspect"), Classes.Num() > 0); for (const FUMGWidgetClassEntry& Entry : Classes) { // Every UWidget supplies a default palette category ("Misc"), so Category must never be empty. TestFalse( FString::Printf(TEXT("Category empty for %s"), *GetNameSafe(Entry.WidgetClass)), Entry.Category.IsEmpty()); } })
260 Вызывает It("ListWidgetClasses returns Description matching the widget class's tooltip text", [this]() { TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT("TextBlock")); const FUMGWidgetClassEntry* TextBlockEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UTextBlock::StaticClass(); }); TestNotNull(TEXT("TextBlock entry present"), TextBlockEntry); if (TextBlockEntry) { // FWidgetTemplateClass::GetToolTip wraps WidgetClass->GetToolTipText, so the entry must reflect it verbatim. TestEqual(TEXT("Description text"), TextBlockEntry->Description.ToString(), UTextBlock::StaticClass()->GetToolTipText().ToString()); } })
277 Вызывает It("ListWidgetClasses Category and Description are stable across calls", [this]() { TArray<FUMGWidgetClassEntry> First = UUMGToolSet::ListWidgetClasses(TEXT("Button")); TArray<FUMGWidgetClassEntry> Second = UUMGToolSet::ListWidgetClasses(TEXT("Button")); TestEqual(TEXT("Same number of entries"), First.Num(), Second.Num()); for (const FUMGWidgetClassEntry& A : First) { const FUMGWidgetClassEntry* B = Second.FindByPredicate( [&](const FUMGWidgetClassEntry& E) { return E.WidgetClass == A.WidgetClass; }); TestNotNull(TEXT("Matching entry on second call"), B); if (B) { TestEqual(TEXT("Category stable"), A.Category.ToString(), B->Category.ToString()); TestEqual(TEXT("Description stable"), A.Description.ToString(), B->Description.ToString()); } } })
298 Вызывает It("GetWidgetClassInfo returns the requested class", [this]() { FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass()); TestTrue(TEXT("Class roundtrips"), Entry.WidgetClass == UTextBlock::StaticClass()); })
304 Вызывает It("GetWidgetClassInfo flags panels", [this]() { FUMGWidgetClassEntry CanvasEntry = UUMGToolSet::GetWidgetClassInfo(UCanvasPanel::StaticClass()); FUMGWidgetClassEntry TextEntry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass()); TestTrue(TEXT("CanvasPanel is panel"), CanvasEntry.bIsPanel); TestFalse(TEXT("TextBlock is not panel"), TextEntry.bIsPanel); })
312 Вызывает It("GetWidgetClassInfo populates Category and Description", [this]() { FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass()); TestEqual(TEXT("Category matches palette"), Entry.Category.ToString(), GetMutableDefault<UTextBlock>()->GetPaletteCategory().ToString()); TestEqual(TEXT("Description matches class tooltip"), Entry.Description.ToString(), UTextBlock::StaticClass()->GetToolTipText().ToString()); })
323 Вызывает It("GetWidgetClassInfo matches the ListWidgetClasses entry for the same class", [this]() { FUMGWidgetClassEntry Single = UUMGToolSet::GetWidgetClassInfo(UButton::StaticClass()); TArray<FUMGWidgetClassEntry> Listed = UUMGToolSet::ListWidgetClasses(TEXT("Button")); const FUMGWidgetClassEntry* FromList = Listed.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UButton::StaticClass(); }); TestNotNull(TEXT("Button entry found in list"), FromList); if (FromList) { TestTrue(TEXT("WidgetClass equal"), Single.WidgetClass == FromList->WidgetClass); TestEqual(TEXT("bIsPanel equal"), Single.bIsPanel, FromList->bIsPanel); TestEqual(TEXT("Category equal"), Single.Category.ToString(), FromList->Category.ToString()); TestEqual(TEXT("Description equal"), Single.Description.ToString(), FromList->Description.ToString()); } })
```

<a id="sym-335506"></a>

## END_DEFINE_SPEC::__anon885ce3930102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anon885ce3930102()
```

Лямбда AST · строки 40–46

```
39 Захват лямбды — [this]
41 Вызывает UMGToolSetTest::RegisterTestMountPoint()
42 Объявляет — FString BPName = FString::Printf(TEXT("WBP_HappyPath_%d"), TestCounter++);
43 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335507"></a>

## END_DEFINE_SPEC::__anon885ce3930202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anon885ce3930202()
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [this]
50 Записывает в BP значение nullptr
51 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335508"></a>

## END_DEFINE_SPEC::__anon885ce3930302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 57 · function

```
END_DEFINE_SPEC::__anon885ce3930302()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Вызывает TestNotNull(TEXT("BP created"), BP)
```

<a id="sym-335509"></a>

## END_DEFINE_SPEC::__anon885ce3930402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anon885ce3930402()
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [this]
63 Вызывает TestNotNull(TEXT("BP exists"), BP)
64 Вызывает TestTrue(TEXT("Parent is UserWidget"), BP->ParentClass == UUserWidget::StaticClass())
```

<a id="sym-335510"></a>

## END_DEFINE_SPEC::__anon885ce3930502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anon885ce3930502()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [this]
69 Вызывает TestNotNull(TEXT("BP created"), BP)
70 Если (BP)
72   Вызывает TestNull(TEXT("No root widget"), BP->WidgetTree->RootWidget.Get())
```

<a id="sym-335511"></a>

## END_DEFINE_SPEC::__anon885ce3930602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon885ce3930602()
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [this]
80 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MyText"), nullptr);
81 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
82 Вызывает TestTrue(TEXT("Is TextBlock"), Info.Widget->IsA<UTextBlock>())
83 Вызывает TestEqual(TEXT("Name matches"), Info.WidgetName, FName("MyText"))
```

<a id="sym-335512"></a>

## END_DEFINE_SPEC::__anon885ce3930702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 87 · function

```
END_DEFINE_SPEC::__anon885ce3930702()
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [this]
88 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
89 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
91 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ParentTest"), RootPanelWidget);
93 Объявляет — UWidget* Root = BP->WidgetTree->RootWidget;
94 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
95 Вызывает TestTrue(TEXT("Parent is root"), Info.Parent == Root)
```

<a id="sym-335513"></a>

## END_DEFINE_SPEC::__anon885ce3930802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon885ce3930802()
```

Лямбда AST · строки 99–112

```
98 Захват лямбды — [this]
100 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
101 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
103 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotTest"), RootPanelWidget);
104 Вызывает TestNotNull(TEXT("Has slot"), Info.Slot.Get())
105 Вызывает TestTrue(TEXT("Slot is CanvasPanelSlot"), Info.Slot->GetClass()->GetName().Contains(TEXT("CanvasPanel")))
108 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), RootPanelWidget);
109 Объявляет — FUMGWidgetInfo VChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VChild"), VBoxInfo.Widget);
110 Вызывает TestNotNull(TEXT("VChild created"), VChildInfo.Widget.Get())
111 Вызывает TestTrue(TEXT("Slot is VerticalBoxSlot"), VChildInfo.Slot->GetClass()->GetName().Contains(TEXT("VerticalBox")))
```

<a id="sym-335514"></a>

## END_DEFINE_SPEC::__anon885ce3930902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 115 · function

```
END_DEFINE_SPEC::__anon885ce3930902()
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [this]
116 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ClassPathTest"), nullptr);
117 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
118 Вызывает TestTrue(TEXT("ClassPath non-empty"), !Info.WidgetClassPath.ToString().IsEmpty())
119 Вызывает TestTrue(TEXT("ClassPath contains TextBlock"), Info.WidgetClassPath.ToString().Contains(TEXT("TextBlock")))
```

<a id="sym-335515"></a>

## END_DEFINE_SPEC::__anon885ce3930a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anon885ce3930a02()
```

Лямбда AST · строки 125–137

```
124 Захват лямбды — [this]
126 Объявляет — FUMGWidgetInfo VBInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VB"), nullptr);
127 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("T1"), VBInfo.Widget)
128 Вызывает UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("I1"), VBInfo.Widget)
130 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
131 Вызывает TestEqual(TEXT("3 widgets total"), TreeInfo.Widgets.Num(), 3)
134 Вызывает TestTrue(TEXT("ParentClass is UserWidget"), TreeInfo.Info.ParentClass == UUserWidget::StaticClass())
135 Вызывает TestTrue(TEXT("RootWidgetClass is Vertical Box"), TreeInfo.Info.RootWidgetClass == UVerticalBox::StaticClass())
136 Вызывает TestEqual(TEXT("WidgetCount matches"), TreeInfo.Info.WidgetCount, 3)
```

<a id="sym-335516"></a>

## END_DEFINE_SPEC::__anon885ce3930b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anon885ce3930b02()
```

Лямбда AST · строки 140–151

```
139 Захват лямбды — [this]
141 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), nullptr)
142 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
145 Вызывает TestNull(TEXT("Root parent is null"), TreeInfo.Widgets[0].Parent.Get())
147 Если (TreeInfo.Widgets.Num() > 1)
149   Вызывает TestTrue(TEXT("Child parent is root"), TreeInfo.Widgets[1].Parent == TreeInfo.Widgets[0].Widget)
```

<a id="sym-335517"></a>

## END_DEFINE_SPEC::__anon885ce3930c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 154 · function

```
END_DEFINE_SPEC::__anon885ce3930c02()
```

Лямбда AST · строки 154–167

```
153 Захват лямбды — [this]
155 Объявляет — FUMGWidgetInfo PInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("P"), nullptr);
156 Объявляет — FUMGWidgetInfo CInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), PInfo.Widget);
158 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
160 Объявляет — int32 ParentIdx = INDEX_NONE, ChildIdx = INDEX_NONE;
161 Цикл — for (int32 i = 0; i < TreeInfo.Widgets.Num(); i++)
163   Если (TreeInfo.Widgets[i].WidgetName == PInfo.WidgetName)
163     Записывает в ParentIdx значение i
164   Если (TreeInfo.Widgets[i].WidgetName == CInfo.WidgetName)
164     Записывает в ChildIdx значение i
166 Вызывает TestTrue(TEXT("Parent before child"), ParentIdx < ChildIdx)
```

<a id="sym-335518"></a>

## END_DEFINE_SPEC::__anon885ce3930d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anon885ce3930d02()
```

Лямбда AST · строки 172–178

```
171 Захват лямбды — [this]
173 Вызывает UUMGToolSet::SetNamedSlotContent(BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotRoot"))
174 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
175 Вызывает TestTrue(TEXT("Has slot entries"), Slots.Num() > 0)
176 Вызывает TestEqual(TEXT("Slot name matches"), Slots[0].SlotName, FName("TestSlot"))
177 Вызывает TestNotNull(TEXT("Content widget set"), Slots[0].ContentWidget.Get())
```

<a id="sym-335519"></a>

## END_DEFINE_SPEC::__anon885ce3930e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anon885ce3930e02()
```

Лямбда AST · строки 183–188

```
182 Захват лямбды — [this]
184 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("RemoveMe"), nullptr);
185 Объявляет — bool bRemoved = UUMGToolSet::RemoveWidget(BP, Info.Widget);
186 Вызывает TestTrue(TEXT("Removed"), bRemoved)
187 Вызывает TestNull(TEXT("Widget gone"), BP->WidgetTree->FindWidget(Info.WidgetName))
```

<a id="sym-335520"></a>

## END_DEFINE_SPEC::__anon885ce3930f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 191 · function

```
END_DEFINE_SPEC::__anon885ce3930f02()
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [this]
192 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("OldName"), nullptr);
193 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "NewName");
194 Вызывает TestNotNull(TEXT("Renamed"), Renamed.Widget.Get())
195 Вызывает TestEqual(TEXT("New name"), Renamed.WidgetName, FName("NewName"))
```

<a id="sym-335521"></a>

## END_DEFINE_SPEC::__anon885ce3931002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 199 · function

```
END_DEFINE_SPEC::__anon885ce3931002()
```

Лямбда AST · строки 199–203

```
198 Захват лямбды — [this]
200 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("CompileTest"), nullptr)
201 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
202 Вызывает TestTrue(TEXT("Compiled"), bCompiled)
```

<a id="sym-335522"></a>

## END_DEFINE_SPEC::__anon885ce3931102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anon885ce3931102()
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [this]
207 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VarTest"), nullptr);
208 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true)
209 Вызывает TestTrue(TEXT("Is variable"), Info.Widget->bIsVariable)
210 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
211 Вызывает TestTrue(TEXT("Compiles with variable"), bCompiled)
```

<a id="sym-335523"></a>

## END_DEFINE_SPEC::__anon885ce3931202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anon885ce3931202()
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [this]
216 Объявляет — TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT(""));
217 Вызывает TestTrue(TEXT("Found many classes"), Classes.Num() > 10)
```

<a id="sym-335524"></a>

## END_DEFINE_SPEC::__anon885ce3931302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 221 · function

```
END_DEFINE_SPEC::__anon885ce3931302()
```

Лямбда AST · строки 221–244

```
220 Захват лямбды — [this]
222 Объявляет — TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT(""));
224 Объявляет — const FUMGWidgetClassEntry* TextBlockEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UTextBlock::StaticClass(); });
226 Объявляет — const FUMGWidgetClassEntry* CanvasEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UCanvasPanel::StaticClass(); });
229 Вызывает TestNotNull(TEXT("TextBlock entry present"), TextBlockEntry)
230 Вызывает TestNotNull(TEXT("CanvasPanel entry present"), CanvasEntry)
232 Если (TextBlockEntry)
234   Вызывает TestEqual(TEXT("TextBlock category"), TextBlockEntry->Category.ToString(), GetMutableDefault<UTextBlock>()->GetPaletteCategory().ToString())
238 Если (CanvasEntry)
240   Вызывает TestEqual(TEXT("CanvasPanel category"), CanvasEntry->Category.ToString(), GetMutableDefault<UCanvasPanel>()->GetPaletteCategory().ToString())
```

<a id="sym-335525"></a>

## END_DEFINE_SPEC::__anon885ce3931302::__anon885ce3931402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anon885ce3931302::__anon885ce3931402(const FUMGWidgetClassEntry& E)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает E.WidgetClass == UTextBlock::StaticClass()
```

<a id="sym-335526"></a>

## END_DEFINE_SPEC::__anon885ce3931302::__anon885ce3931502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 227 · function

```
END_DEFINE_SPEC::__anon885ce3931302::__anon885ce3931502(const FUMGWidgetClassEntry& E)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает E.WidgetClass == UCanvasPanel::StaticClass()
```

<a id="sym-335527"></a>

## END_DEFINE_SPEC::__anon885ce3931602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anon885ce3931602()
```

Лямбда AST · строки 247–258

```
246 Захват лямбды — [this]
248 Объявляет — TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT(""));
249 Вызывает TestTrue(TEXT("Has entries to inspect"), Classes.Num() > 0)
251 Перебор — for (const FUMGWidgetClassEntry& Entry : Classes)
254   Вызывает TestFalse( FString::Printf(TEXT("Category empty for %s"), *GetNameSafe(Entry.WidgetClass)), Entry.Category.IsEmpty())
```

<a id="sym-335528"></a>

## END_DEFINE_SPEC::__anon885ce3931702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 261 · function

```
END_DEFINE_SPEC::__anon885ce3931702()
```

Лямбда AST · строки 261–275

```
260 Захват лямбды — [this]
262 Объявляет — TArray<FUMGWidgetClassEntry> Classes = UUMGToolSet::ListWidgetClasses(TEXT("TextBlock"));
264 Объявляет — const FUMGWidgetClassEntry* TextBlockEntry = Classes.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UTextBlock::StaticClass(); });
266 Вызывает TestNotNull(TEXT("TextBlock entry present"), TextBlockEntry)
268 Если (TextBlockEntry)
271   Вызывает TestEqual(TEXT("Description text"), TextBlockEntry->Description.ToString(), UTextBlock::StaticClass()->GetToolTipText().ToString())
```

<a id="sym-335529"></a>

## END_DEFINE_SPEC::__anon885ce3931702::__anon885ce3931802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anon885ce3931702::__anon885ce3931802(const FUMGWidgetClassEntry& E)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Возвращает E.WidgetClass == UTextBlock::StaticClass()
```

<a id="sym-335530"></a>

## END_DEFINE_SPEC::__anon885ce3931902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 278 · function

```
END_DEFINE_SPEC::__anon885ce3931902()
```

Лямбда AST · строки 278–294

```
277 Захват лямбды — [this]
279 Объявляет — TArray<FUMGWidgetClassEntry> First = UUMGToolSet::ListWidgetClasses(TEXT("Button"));
280 Объявляет — TArray<FUMGWidgetClassEntry> Second = UUMGToolSet::ListWidgetClasses(TEXT("Button"));
281 Вызывает TestEqual(TEXT("Same number of entries"), First.Num(), Second.Num())
283 Перебор — for (const FUMGWidgetClassEntry& A : First)
285   Объявляет — const FUMGWidgetClassEntry* B = Second.FindByPredicate( [&](const FUMGWidgetClassEntry& E) { return E.WidgetClass == A.WidgetClass; });
287   Вызывает TestNotNull(TEXT("Matching entry on second call"), B)
288   Если (B)
290     Вызывает TestEqual(TEXT("Category stable"), A.Category.ToString(), B->Category.ToString())
291     Вызывает TestEqual(TEXT("Description stable"), A.Description.ToString(), B->Description.ToString())
```

<a id="sym-335531"></a>

## END_DEFINE_SPEC::__anon885ce3931902::__anon885ce3931a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 286 · function

```
END_DEFINE_SPEC::__anon885ce3931902::__anon885ce3931a02(const FUMGWidgetClassEntry& E)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&]
286 Возвращает E.WidgetClass == A.WidgetClass
```

<a id="sym-335532"></a>

## END_DEFINE_SPEC::__anon885ce3931b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 299 · function

```
END_DEFINE_SPEC::__anon885ce3931b02()
```

Лямбда AST · строки 299–302

```
298 Захват лямбды — [this]
300 Объявляет — FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass());
301 Вызывает TestTrue(TEXT("Class roundtrips"), Entry.WidgetClass == UTextBlock::StaticClass())
```

<a id="sym-335533"></a>

## END_DEFINE_SPEC::__anon885ce3931c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 305 · function

```
END_DEFINE_SPEC::__anon885ce3931c02()
```

Лямбда AST · строки 305–310

```
304 Захват лямбды — [this]
306 Объявляет — FUMGWidgetClassEntry CanvasEntry = UUMGToolSet::GetWidgetClassInfo(UCanvasPanel::StaticClass());
307 Объявляет — FUMGWidgetClassEntry TextEntry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass());
308 Вызывает TestTrue(TEXT("CanvasPanel is panel"), CanvasEntry.bIsPanel)
309 Вызывает TestFalse(TEXT("TextBlock is not panel"), TextEntry.bIsPanel)
```

<a id="sym-335534"></a>

## END_DEFINE_SPEC::__anon885ce3931d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 313 · function

```
END_DEFINE_SPEC::__anon885ce3931d02()
```

Лямбда AST · строки 313–321

```
312 Захват лямбды — [this]
314 Объявляет — FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(UTextBlock::StaticClass());
315 Вызывает TestEqual(TEXT("Category matches palette"), Entry.Category.ToString(), GetMutableDefault<UTextBlock>()->GetPaletteCategory().ToString())
318 Вызывает TestEqual(TEXT("Description matches class tooltip"), Entry.Description.ToString(), UTextBlock::StaticClass()->GetToolTipText().ToString())
```

<a id="sym-335535"></a>

## END_DEFINE_SPEC::__anon885ce3931e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 324 · function

```
END_DEFINE_SPEC::__anon885ce3931e02()
```

Лямбда AST · строки 324–339

```
323 Захват лямбды — [this]
325 Объявляет — FUMGWidgetClassEntry Single = UUMGToolSet::GetWidgetClassInfo(UButton::StaticClass());
326 Объявляет — TArray<FUMGWidgetClassEntry> Listed = UUMGToolSet::ListWidgetClasses(TEXT("Button"));
328 Объявляет — const FUMGWidgetClassEntry* FromList = Listed.FindByPredicate( [](const FUMGWidgetClassEntry& E) { return E.WidgetClass == UButton::StaticClass(); });
330 Вызывает TestNotNull(TEXT("Button entry found in list"), FromList)
332 Если (FromList)
334   Вызывает TestTrue(TEXT("WidgetClass equal"), Single.WidgetClass == FromList->WidgetClass)
335   Вызывает TestEqual(TEXT("bIsPanel equal"), Single.bIsPanel, FromList->bIsPanel)
336   Вызывает TestEqual(TEXT("Category equal"), Single.Category.ToString(), FromList->Category.ToString())
337   Вызывает TestEqual(TEXT("Description equal"), Single.Description.ToString(), FromList->Description.ToString())
```

<a id="sym-335536"></a>

## END_DEFINE_SPEC::__anon885ce3931e02::__anon885ce3931f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 329 · function

```
END_DEFINE_SPEC::__anon885ce3931e02::__anon885ce3931f02(const FUMGWidgetClassEntry& E)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Возвращает E.WidgetClass == UButton::StaticClass()
```

<a id="sym-335537"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 350 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_Errors)
```

Границы Ctags · строки 350–473

```
354 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_Errors_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
363 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
369 Вызывает It("AddWidget null class raises error", [this]() { // RaiseScriptError fires through Blueprint VM (visible to AI), not in direct C++ calls FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, nullptr, TEXT("X"), nullptr); TestNull(TEXT("Null class"), Info.Widget.Get()); })
376 Вызывает It("AddWidget null blueprint raises error", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(nullptr, UTextBlock::StaticClass(), TEXT("X"), nullptr); TestNull(TEXT("Null BP"), Info.Widget.Get()); })
382 Вызывает It("AddWidget non-panel parent raises error", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotPanel"), nullptr); FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Child"), TextInfo.Widget); TestNull(TEXT("Non-panel parent"), Info.Widget.Get()); })
389 Вызывает It("AddWidget Border with nullptr parent works and rejects excess children", [this]() { FUMGWidgetInfo BorderInfo = UUMGToolSet::AddWidget(BP, UBorder::StaticClass(), TEXT("MyBorder"), nullptr); TestNotNull(TEXT("Border created via nullptr parent"), BorderInfo.Widget.Get()); if (BorderInfo.Widget) { FUMGWidgetInfo FirstInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("BorderChild1"), BorderInfo.Widget); TestNotNull(TEXT("First child of Border OK"), FirstInfo.Widget.Get()); if (FirstInfo.Widget) { FUMGWidgetInfo SecondInfo = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("BorderChild2"), BorderInfo.Widget); TestNull(TEXT("Second child rejected by Border"), SecondInfo.Widget.Get()); } } })
407 Вызывает It("AddWidget abstract class raises error", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UUserWidget::StaticClass(), TEXT("Abstract"), nullptr); TestNull(TEXT("Abstract rejected"), Info.Widget.Get()); })
413 Вызывает It("RemoveWidget null raises error", [this]() { TestFalse(TEXT("Null widget"), UUMGToolSet::RemoveWidget(BP, nullptr)); })
418 Вызывает It("RenameWidget duplicate name raises error", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Taken"), RootPanelWidget); FUMGWidgetInfo WInfo = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Rename"), RootPanelWidget); FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, WInfo.Widget, TEXT("Taken")); TestNull(TEXT("Duplicate target"), Renamed.Widget.Get()); })
428 Вызывает It("RenameWidget null widget raises error", [this]() { FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, nullptr, "New"); TestNull(TEXT("Null widget"), Renamed.Widget.Get()); })
434 Вызывает It("SetNamedSlotContent non-slot host raises error", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NoSlot"), nullptr); FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent(BP, TextInfo.Widget, FName("content"), UOverlay::StaticClass(), FName("Slot")); TestNull(TEXT("Non-slot host"), Info.Widget.Get()); })
441 Вызывает It("SetNamedSlotContent null class raises error", [this]() { FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent(BP, nullptr, FName("s"), nullptr, FName("W")); TestNull(TEXT("Null class"), Info.Widget.Get()); })
447 Вызывает It("CompileWidgetBlueprint null raises error", [this]() { TestFalse(TEXT("Null BP"), UUMGToolSet::CompileWidgetBlueprint(nullptr)); })
452 Вызывает It("GetWidgetClassInfo null class returns empty entry", [this]() { // RaiseScriptError fires through Blueprint VM (visible to AI), not in direct C++ calls FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(nullptr); TestNull(TEXT("Null class"), Entry.WidgetClass.Get()); TestFalse(TEXT("Not panel"), Entry.bIsPanel); TestTrue(TEXT("Category empty"), Entry.Category.IsEmpty()); TestTrue(TEXT("Description empty"), Entry.Description.IsEmpty()); })
462 Вызывает It("CreateWidgetBlueprint duplicate raises error", [this]() { // Create a BP, then try the same name again UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_DupTest"), UUserWidget::StaticClass()); UWidgetBlueprint* Dup = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_DupTest"), UUserWidget::StaticClass()); TestNull(TEXT("Duplicate BP"), Dup); })
```

<a id="sym-335538"></a>

## END_DEFINE_SPEC::__anon885ce3932002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 355 · function

```
END_DEFINE_SPEC::__anon885ce3932002()
```

Лямбда AST · строки 355–361

```
354 Захват лямбды — [this]
356 Вызывает UMGToolSetTest::RegisterTestMountPoint()
357 Объявляет — FString BPName = FString::Printf(TEXT("WBP_Errors_%d"), TestCounter++);
358 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335539"></a>

## END_DEFINE_SPEC::__anon885ce3932102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 364 · function

```
END_DEFINE_SPEC::__anon885ce3932102()
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — [this]
365 Записывает в BP значение nullptr
366 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335540"></a>

## END_DEFINE_SPEC::__anon885ce3932202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 370 · function

```
END_DEFINE_SPEC::__anon885ce3932202()
```

Лямбда AST · строки 370–374

```
369 Захват лямбды — [this]
372 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, nullptr, TEXT("X"), nullptr);
373 Вызывает TestNull(TEXT("Null class"), Info.Widget.Get())
```

<a id="sym-335541"></a>

## END_DEFINE_SPEC::__anon885ce3932302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 377 · function

```
END_DEFINE_SPEC::__anon885ce3932302()
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [this]
378 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(nullptr, UTextBlock::StaticClass(), TEXT("X"), nullptr);
379 Вызывает TestNull(TEXT("Null BP"), Info.Widget.Get())
```

<a id="sym-335542"></a>

## END_DEFINE_SPEC::__anon885ce3932402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 383 · function

```
END_DEFINE_SPEC::__anon885ce3932402()
```

Лямбда AST · строки 383–387

```
382 Захват лямбды — [this]
384 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotPanel"), nullptr);
385 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Child"), TextInfo.Widget);
386 Вызывает TestNull(TEXT("Non-panel parent"), Info.Widget.Get())
```

<a id="sym-335543"></a>

## END_DEFINE_SPEC::__anon885ce3932502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 390 · function

```
END_DEFINE_SPEC::__anon885ce3932502()
```

Лямбда AST · строки 390–405

```
389 Захват лямбды — [this]
391 Объявляет — FUMGWidgetInfo BorderInfo = UUMGToolSet::AddWidget(BP, UBorder::StaticClass(), TEXT("MyBorder"), nullptr);
392 Вызывает TestNotNull(TEXT("Border created via nullptr parent"), BorderInfo.Widget.Get())
394 Если (BorderInfo.Widget)
396   Объявляет — FUMGWidgetInfo FirstInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("BorderChild1"), BorderInfo.Widget);
397   Вызывает TestNotNull(TEXT("First child of Border OK"), FirstInfo.Widget.Get())
399   Если (FirstInfo.Widget)
401     Объявляет — FUMGWidgetInfo SecondInfo = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("BorderChild2"), BorderInfo.Widget);
402     Вызывает TestNull(TEXT("Second child rejected by Border"), SecondInfo.Widget.Get())
```

<a id="sym-335544"></a>

## END_DEFINE_SPEC::__anon885ce3932602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 408 · function

```
END_DEFINE_SPEC::__anon885ce3932602()
```

Лямбда AST · строки 408–411

```
407 Захват лямбды — [this]
409 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UUserWidget::StaticClass(), TEXT("Abstract"), nullptr);
410 Вызывает TestNull(TEXT("Abstract rejected"), Info.Widget.Get())
```

<a id="sym-335545"></a>

## END_DEFINE_SPEC::__anon885ce3932702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 414 · function

```
END_DEFINE_SPEC::__anon885ce3932702()
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [this]
415 Вызывает TestFalse(TEXT("Null widget"), UUMGToolSet::RemoveWidget(BP, nullptr))
```

<a id="sym-335546"></a>

## END_DEFINE_SPEC::__anon885ce3932802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 419 · function

```
END_DEFINE_SPEC::__anon885ce3932802()
```

Лямбда AST · строки 419–426

```
418 Захват лямбды — [this]
420 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
421 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
422 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Taken"), RootPanelWidget)
423 Объявляет — FUMGWidgetInfo WInfo = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Rename"), RootPanelWidget);
424 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, WInfo.Widget, TEXT("Taken"));
425 Вызывает TestNull(TEXT("Duplicate target"), Renamed.Widget.Get())
```

<a id="sym-335547"></a>

## END_DEFINE_SPEC::__anon885ce3932902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 429 · function

```
END_DEFINE_SPEC::__anon885ce3932902()
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [this]
430 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, nullptr, "New");
431 Вызывает TestNull(TEXT("Null widget"), Renamed.Widget.Get())
```

<a id="sym-335548"></a>

## END_DEFINE_SPEC::__anon885ce3932a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 435 · function

```
END_DEFINE_SPEC::__anon885ce3932a02()
```

Лямбда AST · строки 435–439

```
434 Захват лямбды — [this]
436 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NoSlot"), nullptr);
437 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent(BP, TextInfo.Widget, FName("content"), UOverlay::StaticClass(), FName("Slot"));
438 Вызывает TestNull(TEXT("Non-slot host"), Info.Widget.Get())
```

<a id="sym-335549"></a>

## END_DEFINE_SPEC::__anon885ce3932b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 442 · function

```
END_DEFINE_SPEC::__anon885ce3932b02()
```

Лямбда AST · строки 442–445

```
441 Захват лямбды — [this]
443 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent(BP, nullptr, FName("s"), nullptr, FName("W"));
444 Вызывает TestNull(TEXT("Null class"), Info.Widget.Get())
```

<a id="sym-335550"></a>

## END_DEFINE_SPEC::__anon885ce3932c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 448 · function

```
END_DEFINE_SPEC::__anon885ce3932c02()
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [this]
449 Вызывает TestFalse(TEXT("Null BP"), UUMGToolSet::CompileWidgetBlueprint(nullptr))
```

<a id="sym-335551"></a>

## END_DEFINE_SPEC::__anon885ce3932d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 453 · function

```
END_DEFINE_SPEC::__anon885ce3932d02()
```

Лямбда AST · строки 453–460

```
452 Захват лямбды — [this]
455 Объявляет — FUMGWidgetClassEntry Entry = UUMGToolSet::GetWidgetClassInfo(nullptr);
456 Вызывает TestNull(TEXT("Null class"), Entry.WidgetClass.Get())
457 Вызывает TestFalse(TEXT("Not panel"), Entry.bIsPanel)
458 Вызывает TestTrue(TEXT("Category empty"), Entry.Category.IsEmpty())
459 Вызывает TestTrue(TEXT("Description empty"), Entry.Description.IsEmpty())
```

<a id="sym-335552"></a>

## END_DEFINE_SPEC::__anon885ce3932e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 463 · function

```
END_DEFINE_SPEC::__anon885ce3932e02()
```

Лямбда AST · строки 463–472

```
462 Захват лямбды — [this]
465 Вызывает UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_DupTest"), UUserWidget::StaticClass())
468 Объявляет — UWidgetBlueprint* Dup = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_DupTest"), UUserWidget::StaticClass());
471 Вызывает TestNull(TEXT("Duplicate BP"), Dup)
```

<a id="sym-335553"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 483 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_Resilience)
```

Границы Ctags · строки 483–562

```
487 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_Resilience_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
496 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
502 Вызывает It("Stale pointer after RemoveWidget is handled", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Stale"), nullptr); TestTrue(TEXT("First remove succeeds"), UUMGToolSet::RemoveWidget(BP, Info.Widget)); // Widget is now gone from the tree - verify it's not in GetWidgets FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); bool bFound = TreeInfo.Widgets.ContainsByPredicate([&](const FUMGWidgetInfo& W) { return W.WidgetName == FName("Stale"); }); TestFalse(TEXT("Removed widget not in GetWidgets"), bFound); })
512 Вызывает It("Null WidgetTree handled by GetWidgets", [this]() { UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_NullTree"), UUserWidget::StaticClass()); // WidgetTree exists but has no root - should return empty FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(EmptyBP); TestEqual(TEXT("Empty array"), TreeInfo.Widgets.Num(), 0); })
522 Вызывает It("Named slot content not in panel hierarchy", [this]() { FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotOverlay")); TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get()); FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* Found = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& Info) { return Info.Widget == SlotInfo.Widget; }); TestNotNull(TEXT("Found in GetWidgets"), Found); if (Found) { TestNull(TEXT("Parent is null (not panel child)"), Found->Parent.Get()); } })
540 Вызывает It("Named slot children have valid parent pointers", [this]() { FUMGWidgetInfo SlotPanelInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("ChildSlot"), UVerticalBox::StaticClass(), FName("SlotVBox")); FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotChild"), SlotPanelInfo.Widget); TestNotNull(TEXT("Child added"), ChildInfo.Widget.Get()); TestTrue(TEXT("Parent is slot panel"), ChildInfo.Parent == SlotPanelInfo.Widget); })
549 Вызывает It("Full tree with named slots compiles without GUID crash", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Header"), VBoxInfo.Widget); UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Icon"), VBoxInfo.Widget); FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("content"), UOverlay::StaticClass(), FName("SlotOverlay")); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotText"), SlotInfo.Widget); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Complex tree compiles"), bCompiled); })
```

<a id="sym-335554"></a>

## END_DEFINE_SPEC::__anon885ce3932f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 488 · function

```
END_DEFINE_SPEC::__anon885ce3932f02()
```

Лямбда AST · строки 488–494

```
487 Захват лямбды — [this]
489 Вызывает UMGToolSetTest::RegisterTestMountPoint()
490 Объявляет — FString BPName = FString::Printf(TEXT("WBP_Resilience_%d"), TestCounter++);
491 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335555"></a>

## END_DEFINE_SPEC::__anon885ce3933002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 497 · function

```
END_DEFINE_SPEC::__anon885ce3933002()
```

Лямбда AST · строки 497–500

```
496 Захват лямбды — [this]
498 Записывает в BP значение nullptr
499 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335556"></a>

## END_DEFINE_SPEC::__anon885ce3933102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 503 · function

```
END_DEFINE_SPEC::__anon885ce3933102()
```

Лямбда AST · строки 503–510

```
502 Захват лямбды — [this]
504 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Stale"), nullptr);
505 Вызывает TestTrue(TEXT("First remove succeeds"), UUMGToolSet::RemoveWidget(BP, Info.Widget))
507 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
508 Объявляет — bool bFound = TreeInfo.Widgets.ContainsByPredicate([&](const FUMGWidgetInfo& W) { return W.WidgetName == FName("Stale"); });
509 Вызывает TestFalse(TEXT("Removed widget not in GetWidgets"), bFound)
```

<a id="sym-335557"></a>

## END_DEFINE_SPEC::__anon885ce3933102::__anon885ce3933202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 508 · function

```
END_DEFINE_SPEC::__anon885ce3933102::__anon885ce3933202(const FUMGWidgetInfo& W)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — [&]
508 Возвращает W.WidgetName == FName("Stale")
```

<a id="sym-335558"></a>

## END_DEFINE_SPEC::__anon885ce3933302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 513 · function

```
END_DEFINE_SPEC::__anon885ce3933302()
```

Лямбда AST · строки 513–520

```
512 Захват лямбды — [this]
514 Объявляет — UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TEXT("WBP_NullTree"), UUserWidget::StaticClass());
518 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(EmptyBP);
519 Вызывает TestEqual(TEXT("Empty array"), TreeInfo.Widgets.Num(), 0)
```

<a id="sym-335559"></a>

## END_DEFINE_SPEC::__anon885ce3933402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 523 · function

```
END_DEFINE_SPEC::__anon885ce3933402()
```

Лямбда AST · строки 523–538

```
522 Захват лямбды — [this]
524 Объявляет — FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotOverlay"));
526 Вызывает TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get())
528 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
529 Объявляет — const FUMGWidgetInfo* Found = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& Info) { return Info.Widget == SlotInfo.Widget; });
533 Вызывает TestNotNull(TEXT("Found in GetWidgets"), Found)
534 Если (Found)
536   Вызывает TestNull(TEXT("Parent is null (not panel child)"), Found->Parent.Get())
```

<a id="sym-335560"></a>

## END_DEFINE_SPEC::__anon885ce3933402::__anon885ce3933502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 530 · function

```
END_DEFINE_SPEC::__anon885ce3933402::__anon885ce3933502(const FUMGWidgetInfo& Info)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — [&]
531 Возвращает Info.Widget == SlotInfo.Widget
```

<a id="sym-335561"></a>

## END_DEFINE_SPEC::__anon885ce3933602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 541 · function

```
END_DEFINE_SPEC::__anon885ce3933602()
```

Лямбда AST · строки 541–547

```
540 Захват лямбды — [this]
542 Объявляет — FUMGWidgetInfo SlotPanelInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("ChildSlot"), UVerticalBox::StaticClass(), FName("SlotVBox"));
544 Объявляет — FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotChild"), SlotPanelInfo.Widget);
545 Вызывает TestNotNull(TEXT("Child added"), ChildInfo.Widget.Get())
546 Вызывает TestTrue(TEXT("Parent is slot panel"), ChildInfo.Parent == SlotPanelInfo.Widget)
```

<a id="sym-335562"></a>

## END_DEFINE_SPEC::__anon885ce3933702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 550 · function

```
END_DEFINE_SPEC::__anon885ce3933702()
```

Лямбда AST · строки 550–561

```
549 Захват лямбды — [this]
551 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
552 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Header"), VBoxInfo.Widget)
553 Вызывает UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Icon"), VBoxInfo.Widget)
555 Объявляет — FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("content"), UOverlay::StaticClass(), FName("SlotOverlay"));
557 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("SlotText"), SlotInfo.Widget)
559 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
560 Вызывает TestTrue(TEXT("Complex tree compiles"), bCompiled)
```

<a id="sym-335563"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 572 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_BugFixes)
```

Границы Ctags · строки 572–836

```
576 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_BugFixes_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
585 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
591 Вызывает It("Fix1: AddWidget rejects abstract class with error", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UUserWidget::StaticClass(), TEXT("Abstract"), nullptr); TestNull(TEXT("Abstract class rejected"), Info.Widget.Get()); })
597 Вызывает It("Fix2: GUID only registered after successful construct", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ValidWidget"), nullptr); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Info.Widget.Get()->GetFName())); })
604 Вызывает It("Fix3: AddWidget + SetWidgetVariable no double GUID registration", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("DoubleGuid"), nullptr); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("GUID registered by AddWidget"), BP->WidgetVariableNameToGuidMap.Contains(Info.Widget.Get()->GetFName())); FGuid GuidBefore = BP->WidgetVariableNameToGuidMap.FindChecked(Info.WidgetName); UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true); TestTrue(TEXT("Widget is now variable"), Info.Widget->bIsVariable); FGuid GuidAfter = BP->WidgetVariableNameToGuidMap.FindChecked(Info.WidgetName); TestEqual(TEXT("GUID unchanged (no double-register)"), GuidAfter, GuidBefore); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles clean"), bCompiled); })
622 Вызывает It("Fix4: SetNamedSlotContent creates persistent named slot", [this]() { FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotOverlay")); TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get()); TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); bool bFound = false; for (const FUMGNamedSlotEntry& Entry : Slots) { if (Entry.SlotName == FName("TestSlot") && Entry.ContentWidget == SlotInfo.Widget) { bFound = true; break; } } TestTrue(TEXT("Named slot appears in GetNamedSlots"), bFound); FUMGWidgetTreeInfo TreeInfo2 = UUMGToolSet::GetWidgets(BP); bool bInWidgets = TreeInfo2.Widgets.ContainsByPredicate([&](const FUMGWidgetInfo& Info) { return Info.Widget == SlotInfo.Widget; }); TestTrue(TEXT("Slot content appears in GetWidgets"), bInWidgets); })
648 Вызывает It("Fix1b: SetNamedSlotContent rejects abstract class with error", [this]() { FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("Slot"), UUserWidget::StaticClass(), FName("AbstractSlot")); TestNull(TEXT("Abstract class rejected in named slot"), Info.Widget.Get()); TestFalse(TEXT("No orphaned GUID"), BP->WidgetVariableNameToGuidMap.Contains(FName("AbstractSlot"))); })
656 Вызывает It("Fix5: RenameWidget to existing object name does not crash", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo W1 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Widget_A"), RootPanelWidget); FUMGWidgetInfo W2 = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Widget_B"), RootPanelWidget); TestNotNull(TEXT("W1 created"), W1.Widget.Get()); TestNotNull(TEXT("W2 created"), W2.Widget.Get()); FName OriginalW1Name = W1.WidgetName; // Try renaming W1 to W2's name - should fail gracefully FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, W1.Widget, W2.WidgetName.ToString()); TestNull(TEXT("Rename to existing name rejected"), Renamed.Widget.Get()); // Original widget unchanged TestEqual(TEXT("W1 still has original name"), W1.WidgetName, OriginalW1Name); })
675 Вызывает It("MoveWidget reparents to new panel", [this]() { FUMGWidgetInfo VBox1 = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox1"), nullptr); FUMGWidgetInfo VBox2 = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox2"), VBox1.Widget); FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MoveMe"), VBox1.Widget); TestTrue(TEXT("Child parent is VBox1"), Child.Parent == VBox1.Widget); FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Child.Widget, Cast<UPanelWidget>(VBox2.Widget)); TestNotNull(TEXT("MoveWidget returned info"), Moved.Widget.Get()); TestTrue(TEXT("New parent is VBox2"), Moved.Parent == VBox2.Widget); TestNotNull(TEXT("Has new slot"), Moved.Slot.Get()); })
688 Вызывает It("MoveWidget rejects non-panel target", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo Text = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotPanel"), RootPanelWidget); FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MoveChild"), RootPanelWidget); FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Child.Widget, Cast<UPanelWidget>(Text.Widget)); TestNull(TEXT("Non-panel rejected"), Moved.Widget.Get()); })
699 Вызывает It("MoveWidget rejects move to own descendant", [this]() { FUMGWidgetInfo Parent = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("MovParent"), nullptr); FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UOverlay::StaticClass(), TEXT("MovChild"), Parent.Widget); // Try to move parent into its own child - should fail FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Parent.Widget, Cast<UPanelWidget>(Child.Widget)); TestNull(TEXT("Circular move rejected"), Moved.Widget.Get()); })
708 Вызывает It("MoveWidget rejects full content widget", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo Border = UUMGToolSet::AddWidget(BP, UBorder::StaticClass(), TEXT("FullBorder"), RootPanelWidget); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Existing"), Border.Widget); FUMGWidgetInfo Extra = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MoveExtra"), RootPanelWidget); FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Extra.Widget, Cast<UPanelWidget>(Border.Widget)); TestNull(TEXT("Content widget full"), Moved.Widget.Get()); })
720 Вызывает It("AddWidget ChildIndex places widget at correct position", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), RootPanelWidget); FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("B"), RootPanelWidget); FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), RootPanelWidget); // Insert D at index 1 (between A and B) FUMGWidgetInfo D = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("D"), RootPanelWidget, 1); TestNotNull(TEXT("D created"), D.Widget.Get()); // Verify order: Root children should be A(0), D(1), B(2), C(3) TestEqual(TEXT("4 children"), RootPanelWidget->GetChildrenCount(), 4); TestEqual(TEXT("Index 0 is A"), RootPanelWidget->GetChildAt(0)->GetFName(), A.WidgetName); TestEqual(TEXT("Index 1 is D"), RootPanelWidget->GetChildAt(1)->GetFName(), D.WidgetName); TestEqual(TEXT("Index 2 is B"), RootPanelWidget->GetChildAt(2)->GetFName(), B.WidgetName); TestEqual(TEXT("Index 3 is C"), RootPanelWidget->GetChildAt(3)->GetFName(), C.WidgetName); })
741 Вызывает It("AddWidget ChildIndex -1 appends to end (default)", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("First"), RootPanelWidget); FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Second"), RootPanelWidget, -1); TestEqual(TEXT("First at 0"), RootPanelWidget->GetChildAt(0)->GetFName(), A.WidgetName); TestEqual(TEXT("Second at 1"), RootPanelWidget->GetChildAt(1)->GetFName(), B.WidgetName); })
753 Вызывает It("MoveWidget with ChildIndex places at correct position", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MA"), RootPanelWidget); FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MB"), RootPanelWidget); FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MC"), RootPanelWidget); FUMGWidgetInfo VBox = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("MVBox"), RootPanelWidget); FUMGWidgetInfo D = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MD"), VBox.Widget); // Move D from VBox to root at index 0 FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, D.Widget, Cast<UPanelWidget>(BP->WidgetTree->RootWidget), 0); TestNotNull(TEXT("Move succeeded"), Moved.Widget.Get()); // Root should be: D(0), A(1), B(2), C(3), VBox(4) TestEqual(TEXT("Index 0 is MD"), RootPanelWidget->GetChildAt(0)->GetFName(), D.WidgetName); TestEqual(TEXT("Index 1 is MA"), RootPanelWidget->GetChildAt(1)->GetFName(), A.WidgetName); })
774 Вызывает It("Fix7: RemoveWidget cleans up GUID for non-variable widgets", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NonVarWidget"), nullptr); FName NonVariableWidgetName = Info.WidgetName; TestNotNull(TEXT("Widget created"), Info.Widget.Get()); // All widgets get GUIDs, even non-variables TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(NonVariableWidgetName)); TestFalse(TEXT("Not a variable"), Info.Widget->bIsVariable); bool bRemoved = UUMGToolSet::RemoveWidget(BP, Info.Widget); TestTrue(TEXT("Removed"), bRemoved); // GUID should be cleaned up even though bIsVariable was false TestFalse(TEXT("GUID removed after RemoveWidget"), BP->WidgetVariableNameToGuidMap.Contains(NonVariableWidgetName)); // Compile should succeed without orphaned GUID ensures bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles clean after remove"), bCompiled); })
793 Вызывает It("Fix8: SetWidgetVariable false preserves GUID and compiles clean", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VarWidget"), nullptr); FName VariableWidgetName = Info.WidgetName; TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName)); // Set variable true then false - GUID must survive both transitions UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true); TestTrue(TEXT("Set variable true"), Info.Widget->bIsVariable); TestTrue(TEXT("GUID still present after true"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName)); UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, false); TestTrue(TEXT("Set variable false"), !Info.Widget->bIsVariable); TestTrue(TEXT("GUID still present after false"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName)); // Compile should succeed - no orphaned GUID ensure bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles clean after variable toggle"), bCompiled); })
815 Вызывает It("Fix6: Forgiving SetNamedSlotContent moves existing widget to slot", [this]() { FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); FUMGWidgetInfo PanelChild = UUMGToolSet::AddWidget(BP, UOverlay::StaticClass(), TEXT("SlotContent"), RootPanelWidget); TestNotNull(TEXT("Widget created via AddWidget"), PanelChild.Widget.Get()); TestNotNull(TEXT("Has panel parent"), PanelChild.Parent.Get()); FUMGWidgetInfo SlotResult = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), PanelChild.WidgetName); TestNotNull(TEXT("Forgiving SetNamedSlotContent succeeded"), SlotResult.Widget.Get()); TestTrue(TEXT("Same widget instance"), SlotResult.Widget == PanelChild.Widget); TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); bool bFound = Slots.ContainsByPredicate([](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("TestSlot") && Entry.ContentWidget != nullptr; }); TestTrue(TEXT("Widget bound to named slot"), bFound); })
```

<a id="sym-335564"></a>

## END_DEFINE_SPEC::__anon885ce3933802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 577 · function

```
END_DEFINE_SPEC::__anon885ce3933802()
```

Лямбда AST · строки 577–583

```
576 Захват лямбды — [this]
578 Вызывает UMGToolSetTest::RegisterTestMountPoint()
579 Объявляет — FString BPName = FString::Printf(TEXT("WBP_BugFixes_%d"), TestCounter++);
580 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335565"></a>

## END_DEFINE_SPEC::__anon885ce3933902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 586 · function

```
END_DEFINE_SPEC::__anon885ce3933902()
```

Лямбда AST · строки 586–589

```
585 Захват лямбды — [this]
587 Записывает в BP значение nullptr
588 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335566"></a>

## END_DEFINE_SPEC::__anon885ce3933a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 592 · function

```
END_DEFINE_SPEC::__anon885ce3933a02()
```

Лямбда AST · строки 592–595

```
591 Захват лямбды — [this]
593 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UUserWidget::StaticClass(), TEXT("Abstract"), nullptr);
594 Вызывает TestNull(TEXT("Abstract class rejected"), Info.Widget.Get())
```

<a id="sym-335567"></a>

## END_DEFINE_SPEC::__anon885ce3933b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 598 · function

```
END_DEFINE_SPEC::__anon885ce3933b02()
```

Лямбда AST · строки 598–602

```
597 Захват лямбды — [this]
599 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ValidWidget"), nullptr);
600 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
601 Вызывает TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Info.Widget.Get()->GetFName()))
```

<a id="sym-335568"></a>

## END_DEFINE_SPEC::__anon885ce3933c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 605 · function

```
END_DEFINE_SPEC::__anon885ce3933c02()
```

Лямбда AST · строки 605–620

```
604 Захват лямбды — [this]
606 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("DoubleGuid"), nullptr);
607 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
608 Вызывает TestTrue(TEXT("GUID registered by AddWidget"), BP->WidgetVariableNameToGuidMap.Contains(Info.Widget.Get()->GetFName()))
610 Объявляет — FGuid GuidBefore = BP->WidgetVariableNameToGuidMap.FindChecked(Info.WidgetName);
612 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true)
613 Вызывает TestTrue(TEXT("Widget is now variable"), Info.Widget->bIsVariable)
615 Объявляет — FGuid GuidAfter = BP->WidgetVariableNameToGuidMap.FindChecked(Info.WidgetName);
616 Вызывает TestEqual(TEXT("GUID unchanged (no double-register)"), GuidAfter, GuidBefore)
618 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
619 Вызывает TestTrue(TEXT("Compiles clean"), bCompiled)
```

<a id="sym-335569"></a>

## END_DEFINE_SPEC::__anon885ce3933d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 623 · function

```
END_DEFINE_SPEC::__anon885ce3933d02()
```

Лямбда AST · строки 623–646

```
622 Захват лямбды — [this]
624 Объявляет — FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("SlotOverlay"));
626 Вызывает TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get())
628 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
629 Объявляет — bool bFound = false;
630 Перебор — for (const FUMGNamedSlotEntry& Entry : Slots)
632   Если (Entry.SlotName == FName("TestSlot") && Entry.ContentWidget == SlotInfo.Widget)
634     Записывает в bFound значение true
635     Выходит из ближайшего цикла или switch — break;
638 Вызывает TestTrue(TEXT("Named slot appears in GetNamedSlots"), bFound)
640 Объявляет — FUMGWidgetTreeInfo TreeInfo2 = UUMGToolSet::GetWidgets(BP);
641 Объявляет — bool bInWidgets = TreeInfo2.Widgets.ContainsByPredicate([&](const FUMGWidgetInfo& Info) { return Info.Widget == SlotInfo.Widget; });
645 Вызывает TestTrue(TEXT("Slot content appears in GetWidgets"), bInWidgets)
```

<a id="sym-335570"></a>

## END_DEFINE_SPEC::__anon885ce3933d02::__anon885ce3933e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 642 · function

```
END_DEFINE_SPEC::__anon885ce3933d02::__anon885ce3933e02(const FUMGWidgetInfo& Info)
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [&]
643 Возвращает Info.Widget == SlotInfo.Widget
```

<a id="sym-335571"></a>

## END_DEFINE_SPEC::__anon885ce3933f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 649 · function

```
END_DEFINE_SPEC::__anon885ce3933f02()
```

Лямбда AST · строки 649–654

```
648 Захват лямбды — [this]
650 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("Slot"), UUserWidget::StaticClass(), FName("AbstractSlot"));
652 Вызывает TestNull(TEXT("Abstract class rejected in named slot"), Info.Widget.Get())
653 Вызывает TestFalse(TEXT("No orphaned GUID"), BP->WidgetVariableNameToGuidMap.Contains(FName("AbstractSlot")))
```

<a id="sym-335572"></a>

## END_DEFINE_SPEC::__anon885ce3934002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 657 · function

```
END_DEFINE_SPEC::__anon885ce3934002()
```

Лямбда AST · строки 657–673

```
656 Захват лямбды — [this]
658 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
659 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
661 Объявляет — FUMGWidgetInfo W1 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Widget_A"), RootPanelWidget);
662 Объявляет — FUMGWidgetInfo W2 = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Widget_B"), RootPanelWidget);
663 Вызывает TestNotNull(TEXT("W1 created"), W1.Widget.Get())
664 Вызывает TestNotNull(TEXT("W2 created"), W2.Widget.Get())
666 Объявляет — FName OriginalW1Name = W1.WidgetName;
668 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, W1.Widget, W2.WidgetName.ToString());
669 Вызывает TestNull(TEXT("Rename to existing name rejected"), Renamed.Widget.Get())
672 Вызывает TestEqual(TEXT("W1 still has original name"), W1.WidgetName, OriginalW1Name)
```

<a id="sym-335573"></a>

## END_DEFINE_SPEC::__anon885ce3934102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 676 · function

```
END_DEFINE_SPEC::__anon885ce3934102()
```

Лямбда AST · строки 676–686

```
675 Захват лямбды — [this]
677 Объявляет — FUMGWidgetInfo VBox1 = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox1"), nullptr);
678 Объявляет — FUMGWidgetInfo VBox2 = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox2"), VBox1.Widget);
679 Объявляет — FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MoveMe"), VBox1.Widget);
680 Вызывает TestTrue(TEXT("Child parent is VBox1"), Child.Parent == VBox1.Widget)
682 Объявляет — FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Child.Widget, Cast<UPanelWidget>(VBox2.Widget));
683 Вызывает TestNotNull(TEXT("MoveWidget returned info"), Moved.Widget.Get())
684 Вызывает TestTrue(TEXT("New parent is VBox2"), Moved.Parent == VBox2.Widget)
685 Вызывает TestNotNull(TEXT("Has new slot"), Moved.Slot.Get())
```

<a id="sym-335574"></a>

## END_DEFINE_SPEC::__anon885ce3934202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 689 · function

```
END_DEFINE_SPEC::__anon885ce3934202()
```

Лямбда AST · строки 689–697

```
688 Захват лямбды — [this]
690 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
691 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
693 Объявляет — FUMGWidgetInfo Text = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotPanel"), RootPanelWidget);
694 Объявляет — FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MoveChild"), RootPanelWidget);
695 Объявляет — FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Child.Widget, Cast<UPanelWidget>(Text.Widget));
696 Вызывает TestNull(TEXT("Non-panel rejected"), Moved.Widget.Get())
```

<a id="sym-335575"></a>

## END_DEFINE_SPEC::__anon885ce3934302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 700 · function

```
END_DEFINE_SPEC::__anon885ce3934302()
```

Лямбда AST · строки 700–706

```
699 Захват лямбды — [this]
701 Объявляет — FUMGWidgetInfo Parent = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("MovParent"), nullptr);
702 Объявляет — FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UOverlay::StaticClass(), TEXT("MovChild"), Parent.Widget);
704 Объявляет — FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Parent.Widget, Cast<UPanelWidget>(Child.Widget));
705 Вызывает TestNull(TEXT("Circular move rejected"), Moved.Widget.Get())
```

<a id="sym-335576"></a>

## END_DEFINE_SPEC::__anon885ce3934402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 709 · function

```
END_DEFINE_SPEC::__anon885ce3934402()
```

Лямбда AST · строки 709–718

```
708 Захват лямбды — [this]
710 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
711 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
713 Объявляет — FUMGWidgetInfo Border = UUMGToolSet::AddWidget(BP, UBorder::StaticClass(), TEXT("FullBorder"), RootPanelWidget);
714 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Existing"), Border.Widget)
715 Объявляет — FUMGWidgetInfo Extra = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MoveExtra"), RootPanelWidget);
716 Объявляет — FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, Extra.Widget, Cast<UPanelWidget>(Border.Widget));
717 Вызывает TestNull(TEXT("Content widget full"), Moved.Widget.Get())
```

<a id="sym-335577"></a>

## END_DEFINE_SPEC::__anon885ce3934502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 721 · function

```
END_DEFINE_SPEC::__anon885ce3934502()
```

Лямбда AST · строки 721–739

```
720 Захват лямбды — [this]
722 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
723 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
725 Объявляет — FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), RootPanelWidget);
726 Объявляет — FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("B"), RootPanelWidget);
727 Объявляет — FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), RootPanelWidget);
730 Объявляет — FUMGWidgetInfo D = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("D"), RootPanelWidget, 1);
731 Вызывает TestNotNull(TEXT("D created"), D.Widget.Get())
734 Вызывает TestEqual(TEXT("4 children"), RootPanelWidget->GetChildrenCount(), 4)
735 Вызывает TestEqual(TEXT("Index 0 is A"), RootPanelWidget->GetChildAt(0)->GetFName(), A.WidgetName)
736 Вызывает TestEqual(TEXT("Index 1 is D"), RootPanelWidget->GetChildAt(1)->GetFName(), D.WidgetName)
737 Вызывает TestEqual(TEXT("Index 2 is B"), RootPanelWidget->GetChildAt(2)->GetFName(), B.WidgetName)
738 Вызывает TestEqual(TEXT("Index 3 is C"), RootPanelWidget->GetChildAt(3)->GetFName(), C.WidgetName)
```

<a id="sym-335578"></a>

## END_DEFINE_SPEC::__anon885ce3934602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 742 · function

```
END_DEFINE_SPEC::__anon885ce3934602()
```

Лямбда AST · строки 742–751

```
741 Захват лямбды — [this]
743 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
744 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
746 Объявляет — FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("First"), RootPanelWidget);
747 Объявляет — FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("Second"), RootPanelWidget, -1);
749 Вызывает TestEqual(TEXT("First at 0"), RootPanelWidget->GetChildAt(0)->GetFName(), A.WidgetName)
750 Вызывает TestEqual(TEXT("Second at 1"), RootPanelWidget->GetChildAt(1)->GetFName(), B.WidgetName)
```

<a id="sym-335579"></a>

## END_DEFINE_SPEC::__anon885ce3934702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 754 · function

```
END_DEFINE_SPEC::__anon885ce3934702()
```

Лямбда AST · строки 754–772

```
753 Захват лямбды — [this]
755 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
756 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
758 Объявляет — FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MA"), RootPanelWidget);
759 Объявляет — FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MB"), RootPanelWidget);
760 Объявляет — FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MC"), RootPanelWidget);
762 Объявляет — FUMGWidgetInfo VBox = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("MVBox"), RootPanelWidget);
763 Объявляет — FUMGWidgetInfo D = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("MD"), VBox.Widget);
766 Объявляет — FUMGWidgetInfo Moved = UUMGToolSet::MoveWidget(BP, D.Widget, Cast<UPanelWidget>(BP->WidgetTree->RootWidget), 0);
767 Вызывает TestNotNull(TEXT("Move succeeded"), Moved.Widget.Get())
770 Вызывает TestEqual(TEXT("Index 0 is MD"), RootPanelWidget->GetChildAt(0)->GetFName(), D.WidgetName)
771 Вызывает TestEqual(TEXT("Index 1 is MA"), RootPanelWidget->GetChildAt(1)->GetFName(), A.WidgetName)
```

<a id="sym-335580"></a>

## END_DEFINE_SPEC::__anon885ce3934802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 775 · function

```
END_DEFINE_SPEC::__anon885ce3934802()
```

Лямбда AST · строки 775–791

```
774 Захват лямбды — [this]
776 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NonVarWidget"), nullptr);
777 Объявляет — FName NonVariableWidgetName = Info.WidgetName;
778 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
780 Вызывает TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(NonVariableWidgetName))
781 Вызывает TestFalse(TEXT("Not a variable"), Info.Widget->bIsVariable)
783 Объявляет — bool bRemoved = UUMGToolSet::RemoveWidget(BP, Info.Widget);
784 Вызывает TestTrue(TEXT("Removed"), bRemoved)
786 Вызывает TestFalse(TEXT("GUID removed after RemoveWidget"), BP->WidgetVariableNameToGuidMap.Contains(NonVariableWidgetName))
789 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
790 Вызывает TestTrue(TEXT("Compiles clean after remove"), bCompiled)
```

<a id="sym-335581"></a>

## END_DEFINE_SPEC::__anon885ce3934902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 794 · function

```
END_DEFINE_SPEC::__anon885ce3934902()
```

Лямбда AST · строки 794–813

```
793 Захват лямбды — [this]
795 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("VarWidget"), nullptr);
796 Объявляет — FName VariableWidgetName = Info.WidgetName;
798 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
799 Вызывает TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName))
802 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true)
803 Вызывает TestTrue(TEXT("Set variable true"), Info.Widget->bIsVariable)
804 Вызывает TestTrue(TEXT("GUID still present after true"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName))
806 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, false)
807 Вызывает TestTrue(TEXT("Set variable false"), !Info.Widget->bIsVariable)
808 Вызывает TestTrue(TEXT("GUID still present after false"), BP->WidgetVariableNameToGuidMap.Contains(VariableWidgetName))
811 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
812 Вызывает TestTrue(TEXT("Compiles clean after variable toggle"), bCompiled)
```

<a id="sym-335582"></a>

## END_DEFINE_SPEC::__anon885ce3934a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 816 · function

```
END_DEFINE_SPEC::__anon885ce3934a02()
```

Лямбда AST · строки 816–835

```
815 Захват лямбды — [this]
817 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
818 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
820 Объявляет — FUMGWidgetInfo PanelChild = UUMGToolSet::AddWidget(BP, UOverlay::StaticClass(), TEXT("SlotContent"), RootPanelWidget);
821 Вызывает TestNotNull(TEXT("Widget created via AddWidget"), PanelChild.Widget.Get())
822 Вызывает TestNotNull(TEXT("Has panel parent"), PanelChild.Parent.Get())
824 Объявляет — FUMGWidgetInfo SlotResult = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), PanelChild.WidgetName);
826 Вызывает TestNotNull(TEXT("Forgiving SetNamedSlotContent succeeded"), SlotResult.Widget.Get())
827 Вызывает TestTrue(TEXT("Same widget instance"), SlotResult.Widget == PanelChild.Widget)
829 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
830 Объявляет — bool bFound = Slots.ContainsByPredicate([](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("TestSlot") && Entry.ContentWidget != nullptr; });
834 Вызывает TestTrue(TEXT("Widget bound to named slot"), bFound)
```

<a id="sym-335583"></a>

## END_DEFINE_SPEC::__anon885ce3934a02::__anon885ce3934b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 831 · function

```
END_DEFINE_SPEC::__anon885ce3934a02::__anon885ce3934b02(const FUMGNamedSlotEntry& Entry)
```

Лямбда AST · строки 831–833

```
830 Захват лямбды — []
832 Возвращает Entry.SlotName == FName("TestSlot") && Entry.ContentWidget != nullptr
```

<a id="sym-335584"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 847 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_UIComponents)
```

Границы Ctags · строки 847–1181

```
851 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_UIComp_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); if (BP) { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("CompTarget"), nullptr); WidgetName = Info.WidgetName; } })
865 Вызывает AfterEach([this]() { BP = nullptr; WidgetName = NAME_None; UMGToolSetTest::UnregisterTestMountPoint(); })
873 Объявляет — auto FindWidget = [](const FUMGWidgetTreeInfo& Tree, FName Name) -> const FUMGWidgetInfo* { return Tree.Widgets.FindByPredicate([Name](const FUMGWidgetInfo& W) { return W.WidgetName == Name; }); };
880 Вызывает It("AddUIComponent creates component visible in GetWidgets", [this, FindWidget]() { FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("Returned widget is valid"), Result.Widget.Get()); TestEqual(TEXT("Returned widget name matches"), Result.WidgetName, WidgetName); TestEqual(TEXT("Returned UIComponents count is 1"), Result.UIComponents.Num(), 1); if (Result.UIComponents.Num() > 0) { TestNotNull(TEXT("Returned component object set"), Result.UIComponents[0].Component.Get()); TestTrue(TEXT("Returned component is MouseHover"), Result.UIComponents[0].Component->IsA<UMouseHoverComponent>()); } FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("One component"), WidgetInfo->UIComponents.Num(), 1); if (WidgetInfo->UIComponents.Num() > 0) { TestNotNull(TEXT("Component object set"), WidgetInfo->UIComponents[0].Component.Get()); TestTrue(TEXT("MouseHover component"), WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>()); } } })
905 Вызывает It("AddUIComponent two distinct classes both visible in GetWidgets", [this, FindWidget]() { FUMGWidgetInfo Result1 = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("First add returns valid widget"), Result1.Widget.Get()); TestEqual(TEXT("First add UIComponents count is 1"), Result1.UIComponents.Num(), 1); FUMGWidgetInfo Result2 = UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()); TestNotNull(TEXT("Second add returns valid widget"), Result2.Widget.Get()); TestEqual(TEXT("Second add UIComponents count is 2"), Result2.UIComponents.Num(), 2); if (Result2.UIComponents.Num() == 2) { bool bHasMouseHover = Result2.UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<UMouseHoverComponent>(); }); bool bHasSizeBox = Result2.UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<USizeBoxComponent>(); }); TestTrue(TEXT("Returned info has MouseHover"), bHasMouseHover); TestTrue(TEXT("Returned info has SizeBox"), bHasSizeBox); } FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2); bool bHasMouseHover = WidgetInfo->UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<UMouseHoverComponent>(); }); bool bHasSizeBox = WidgetInfo->UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<USizeBoxComponent>(); }); TestTrue(TEXT("MouseHover present"), bHasMouseHover); TestTrue(TEXT("SizeBox present"), bHasSizeBox); } })
934 Вызывает It("RemoveUIComponent removes component visible in GetWidgets", [this, FindWidget]() { FUMGWidgetInfo AddResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("Add succeeded"), AddResult.Widget.Get()); UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("No components"), WidgetInfo->UIComponents.Num(), 0); } })
948 Вызывает It("RemoveUIComponent leaves other components intact", [this, FindWidget]() { TestNotNull(TEXT("First add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get()); TestNotNull(TEXT("Second add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get()); UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("One component remains"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("SizeBox untouched"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>()); } })
963 Вызывает It("MoveUIComponent bMoveAfter=true reorders components", [this, FindWidget]() { // Add in order: [MouseHover, SizeBox]. Move MouseHover after SizeBox [SizeBox, MouseHover]. TestNotNull(TEXT("MouseHover add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get()); TestNotNull(TEXT("SizeBox add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get()); UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), /*bMoveAfter=*/true); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2); if (WidgetInfo->UIComponents.Num() == 2) { TestTrue(TEXT("SizeBox is first"), WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>()); TestTrue(TEXT("MouseHover is second"), WidgetInfo->UIComponents[1].Component && WidgetInfo->UIComponents[1].Component->IsA<UMouseHoverComponent>()); } } })
984 Вызывает It("MoveUIComponent bMoveAfter=false reorders components", [this, FindWidget]() { // Add in order: [MouseHover, SizeBox]. Move SizeBox before MouseHover [SizeBox, MouseHover]. TestNotNull(TEXT("MouseHover add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get()); TestNotNull(TEXT("SizeBox add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get()); UUMGToolSet::MoveUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass(), UMouseHoverComponent::StaticClass(), /*bMoveAfter=*/false); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2); if (WidgetInfo->UIComponents.Num() == 2) { TestTrue(TEXT("SizeBox is first"), WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>()); TestTrue(TEXT("MouseHover is second"), WidgetInfo->UIComponents[1].Component && WidgetInfo->UIComponents[1].Component->IsA<UMouseHoverComponent>()); } } })
1005 Вызывает It("AddUIComponent then compile succeeds", [this]() { FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("Add returned valid widget"), Result.Widget.Get()); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles with component"), bCompiled); })
1013 Вызывает It("Add then remove then compile succeeds", [this]() { FUMGWidgetInfo AddResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("Add returned valid widget"), AddResult.Widget.Get()); UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles after remove"), bCompiled); })
1024 Вызывает It("AddUIComponent null blueprint does not crash", [this]() { FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(nullptr, WidgetName, UMouseHoverComponent::StaticClass()); TestNull(TEXT("Null BP returns empty info"), Result.Widget.Get()); })
1030 Вызывает It("AddUIComponent none widget name does not add component", [this, FindWidget]() { FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, NAME_None, UMouseHoverComponent::StaticClass()); TestNull(TEXT("NAME_None returns empty info"), Result.Widget.Get()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("No components added for NAME_None"), WidgetInfo->UIComponents.Num(), 0); } })
1043 Вызывает It("AddUIComponent null component class does not add component", [this, FindWidget]() { FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, nullptr); TestNull(TEXT("Null class returns empty info"), Result.Widget.Get()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("No components added for null class"), WidgetInfo->UIComponents.Num(), 0); } })
1056 Вызывает It("RemoveUIComponent component not present does not crash", [this]() { // No prior add, remove should be a graceful no-op. UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); })
1062 Вызывает It("MoveUIComponent null relative class does not remove component", [this, FindWidget]() { UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), nullptr, true); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestTrue(TEXT("Component still present after bad move"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>()); } })
1079 Вызывает It("AddUIComponent duplicate class is rejected and count stays at 1", [this, FindWidget]() { FUMGWidgetInfo FirstResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNotNull(TEXT("First add returns valid widget"), FirstResult.Widget.Get()); TestEqual(TEXT("First add UIComponents count is 1"), FirstResult.UIComponents.Num(), 1); // Second add of the same class must be rejected (was previously only a UE_LOG warning). FUMGWidgetInfo DuplicateResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestNull(TEXT("Duplicate add returns empty info"), DuplicateResult.Widget.Get()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Still exactly one component after duplicate add"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("Existing component is the original"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>()); } })
1097 Вызывает It("AddUIComponent hierarchy conflict derived class is rejected and count stays at 1", [this, FindWidget]() { // Add the base class first, then attempt to add a derived class in the same hierarchy. // The second add must be rejected (was previously only a UE_LOG warning). FUMGWidgetInfo BaseResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestBaseUIComponent::StaticClass()); TestNotNull(TEXT("Base class add returns valid widget"), BaseResult.Widget.Get()); TestEqual(TEXT("Base class add UIComponents count is 1"), BaseResult.UIComponents.Num(), 1); FUMGWidgetInfo DerivedResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestDerivedUIComponent::StaticClass()); TestNull(TEXT("Derived class add (hierarchy conflict) returns empty info"), DerivedResult.Widget.Get()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Still exactly one component after hierarchy conflict add"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("Original base component retained"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UTestBaseUIComponent>()); } })
1116 Вызывает It("AddUIComponent hierarchy conflict base class is rejected when derived already present", [this, FindWidget]() { // Add derived first, then try to add the base — same hierarchy, must also be rejected. FUMGWidgetInfo DerivedResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestDerivedUIComponent::StaticClass()); TestNotNull(TEXT("Derived class add returns valid widget"), DerivedResult.Widget.Get()); TestEqual(TEXT("Derived class add UIComponents count is 1"), DerivedResult.UIComponents.Num(), 1); FUMGWidgetInfo BaseResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestBaseUIComponent::StaticClass()); TestNull(TEXT("Base class add (hierarchy conflict) returns empty info"), BaseResult.Widget.Get()); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("Still exactly one component after reverse hierarchy conflict"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("Original derived component retained"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UTestDerivedUIComponent>()); } })
1134 Вызывает It("RemoveUIComponent after already removed does not crash and count stays at 0", [this, FindWidget]() { TestNotNull(TEXT("Add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get()); UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); // Second remove: component is gone, extension still exists — must return false. const bool bResult = UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); TestFalse(TEXT("Second remove returns false"), bResult); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("No components after double remove"), WidgetInfo->UIComponents.Num(), 0); } })
1150 Вызывает It("MoveUIComponent component-to-move absent does not remove other components", [this, FindWidget]() { // Only SizeBox is present; trying to move MouseHover (absent) must return false and leave SizeBox untouched. UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()); const bool bResult = UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), true); TestFalse(TEXT("Move with absent component-to-move returns false"), bResult); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("SizeBox still present after bad move"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("SizeBox is the remaining component"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>()); } })
1166 Вызывает It("MoveUIComponent relative-component absent does not move or remove the target", [this, FindWidget]() { // Only MouseHover is present; moving it relative to SizeBox (absent) must return false and leave MouseHover untouched. UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()); const bool bResult = UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), true); TestFalse(TEXT("Move with absent relative component returns false"), bResult); FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP); const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName); TestNotNull(TEXT("Widget found in tree"), WidgetInfo); if (WidgetInfo) { TestEqual(TEXT("MouseHover still present after bad relative move"), WidgetInfo->UIComponents.Num(), 1); TestTrue(TEXT("MouseHover is the remaining component"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>()); } })
```

<a id="sym-335585"></a>

## END_DEFINE_SPEC::__anon885ce3934c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 852 · function

```
END_DEFINE_SPEC::__anon885ce3934c02()
```

Лямбда AST · строки 852–863

```
851 Захват лямбды — [this]
853 Вызывает UMGToolSetTest::RegisterTestMountPoint()
854 Объявляет — FString BPName = FString::Printf(TEXT("WBP_UIComp_%d"), TestCounter++);
855 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
858 Если (BP)
860   Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("CompTarget"), nullptr);
861   Записывает в WidgetName значение Info.WidgetName
```

<a id="sym-335586"></a>

## END_DEFINE_SPEC::__anon885ce3934d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 866 · function

```
END_DEFINE_SPEC::__anon885ce3934d02()
```

Лямбда AST · строки 866–870

```
865 Захват лямбды — [this]
867 Записывает в BP значение nullptr
868 Записывает в WidgetName значение NAME_None
869 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335587"></a>

## END_DEFINE_SPEC::__anon885ce3934e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 874 · function

```
const FUMGWidgetInfo * END_DEFINE_SPEC::__anon885ce3934e02(const FUMGWidgetTreeInfo& Tree, FName Name)
```

Лямбда AST · строки 874–876

```
873 Захват лямбды — []
875 Возвращает Tree.Widgets.FindByPredicate([Name](const FUMGWidgetInfo& W) { return W.WidgetName == Name; })
```

<a id="sym-335588"></a>

## END_DEFINE_SPEC::__anon885ce3934e02::__anon885ce3934f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 875 · function

```
END_DEFINE_SPEC::__anon885ce3934e02::__anon885ce3934f02(const FUMGWidgetInfo& W)
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — [Name]
875 Возвращает W.WidgetName == Name
```

<a id="sym-335589"></a>

## END_DEFINE_SPEC::__anon885ce3935002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 881 · function

```
END_DEFINE_SPEC::__anon885ce3935002()
```

Лямбда AST · строки 881–903

```
880 Захват лямбды — [this, FindWidget]
882 Объявляет — FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
883 Вызывает TestNotNull(TEXT("Returned widget is valid"), Result.Widget.Get())
884 Вызывает TestEqual(TEXT("Returned widget name matches"), Result.WidgetName, WidgetName)
885 Вызывает TestEqual(TEXT("Returned UIComponents count is 1"), Result.UIComponents.Num(), 1)
886 Если (Result.UIComponents.Num() > 0)
888   Вызывает TestNotNull(TEXT("Returned component object set"), Result.UIComponents[0].Component.Get())
889   Вызывает TestTrue(TEXT("Returned component is MouseHover"), Result.UIComponents[0].Component->IsA<UMouseHoverComponent>())
891 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
892 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
893 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
894 Если (WidgetInfo)
896   Вызывает TestEqual(TEXT("One component"), WidgetInfo->UIComponents.Num(), 1)
897   Если (WidgetInfo->UIComponents.Num() > 0)
899     Вызывает TestNotNull(TEXT("Component object set"), WidgetInfo->UIComponents[0].Component.Get())
900     Вызывает TestTrue(TEXT("MouseHover component"), WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335590"></a>

## END_DEFINE_SPEC::__anon885ce3935102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 906 · function

```
END_DEFINE_SPEC::__anon885ce3935102()
```

Лямбда AST · строки 906–932

```
905 Захват лямбды — [this, FindWidget]
907 Объявляет — FUMGWidgetInfo Result1 = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
908 Вызывает TestNotNull(TEXT("First add returns valid widget"), Result1.Widget.Get())
909 Вызывает TestEqual(TEXT("First add UIComponents count is 1"), Result1.UIComponents.Num(), 1)
911 Объявляет — FUMGWidgetInfo Result2 = UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass());
912 Вызывает TestNotNull(TEXT("Second add returns valid widget"), Result2.Widget.Get())
913 Вызывает TestEqual(TEXT("Second add UIComponents count is 2"), Result2.UIComponents.Num(), 2)
914 Если (Result2.UIComponents.Num() == 2)
916   Объявляет — bool bHasMouseHover = Result2.UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<UMouseHoverComponent>(); });
917   Объявляет — bool bHasSizeBox = Result2.UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<USizeBoxComponent>(); });
918   Вызывает TestTrue(TEXT("Returned info has MouseHover"), bHasMouseHover)
919   Вызывает TestTrue(TEXT("Returned info has SizeBox"), bHasSizeBox)
921 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
922 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
923 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
924 Если (WidgetInfo)
926   Вызывает TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2)
927   Объявляет — bool bHasMouseHover = WidgetInfo->UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<UMouseHoverComponent>(); });
928   Объявляет — bool bHasSizeBox = WidgetInfo->UIComponents.ContainsByPredicate([](const FUMGUIComponentInfo& C) { return C.Component && C.Component->IsA<USizeBoxComponent>(); });
929   Вызывает TestTrue(TEXT("MouseHover present"), bHasMouseHover)
930   Вызывает TestTrue(TEXT("SizeBox present"), bHasSizeBox)
```

<a id="sym-335591"></a>

## END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 916 · function

```
END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935202(const FUMGUIComponentInfo& C)
```

Лямбда AST · строки 916–916

```
916 Захват лямбды — []
916 Возвращает C.Component && C.Component->IsA<UMouseHoverComponent>()
```

<a id="sym-335592"></a>

## END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 917 · function

```
END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935302(const FUMGUIComponentInfo& C)
```

Лямбда AST · строки 917–917

```
917 Захват лямбды — []
917 Возвращает C.Component && C.Component->IsA<USizeBoxComponent>()
```

<a id="sym-335593"></a>

## END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 927 · function

```
END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935402(const FUMGUIComponentInfo& C)
```

Лямбда AST · строки 927–927

```
927 Захват лямбды — []
927 Возвращает C.Component && C.Component->IsA<UMouseHoverComponent>()
```

<a id="sym-335594"></a>

## END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 928 · function

```
END_DEFINE_SPEC::__anon885ce3935102::__anon885ce3935502(const FUMGUIComponentInfo& C)
```

Лямбда AST · строки 928–928

```
928 Захват лямбды — []
928 Возвращает C.Component && C.Component->IsA<USizeBoxComponent>()
```

<a id="sym-335595"></a>

## END_DEFINE_SPEC::__anon885ce3935602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 935 · function

```
END_DEFINE_SPEC::__anon885ce3935602()
```

Лямбда AST · строки 935–946

```
934 Захват лямбды — [this, FindWidget]
936 Объявляет — FUMGWidgetInfo AddResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
937 Вызывает TestNotNull(TEXT("Add succeeded"), AddResult.Widget.Get())
938 Вызывает UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
939 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
940 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
941 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
942 Если (WidgetInfo)
944   Вызывает TestEqual(TEXT("No components"), WidgetInfo->UIComponents.Num(), 0)
```

<a id="sym-335596"></a>

## END_DEFINE_SPEC::__anon885ce3935702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 949 · function

```
END_DEFINE_SPEC::__anon885ce3935702()
```

Лямбда AST · строки 949–961

```
948 Захват лямбды — [this, FindWidget]
950 Вызывает TestNotNull(TEXT("First add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get())
951 Вызывает TestNotNull(TEXT("Second add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get())
952 Вызывает UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
953 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
954 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
955 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
956 Если (WidgetInfo)
958   Вызывает TestEqual(TEXT("One component remains"), WidgetInfo->UIComponents.Num(), 1)
959   Вызывает TestTrue(TEXT("SizeBox untouched"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>())
```

<a id="sym-335597"></a>

## END_DEFINE_SPEC::__anon885ce3935802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 964 · function

```
END_DEFINE_SPEC::__anon885ce3935802()
```

Лямбда AST · строки 964–982

```
963 Захват лямбды — [this, FindWidget]
966 Вызывает TestNotNull(TEXT("MouseHover add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get())
967 Вызывает TestNotNull(TEXT("SizeBox add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get())
968 Вызывает UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), /*bMoveAfter=*/true)
970 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
971 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
972 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
973 Если (WidgetInfo)
975   Вызывает TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2)
976   Если (WidgetInfo->UIComponents.Num() == 2)
978     Вызывает TestTrue(TEXT("SizeBox is first"), WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>())
979     Вызывает TestTrue(TEXT("MouseHover is second"), WidgetInfo->UIComponents[1].Component && WidgetInfo->UIComponents[1].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335598"></a>

## END_DEFINE_SPEC::__anon885ce3935902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 985 · function

```
END_DEFINE_SPEC::__anon885ce3935902()
```

Лямбда AST · строки 985–1003

```
984 Захват лямбды — [this, FindWidget]
987 Вызывает TestNotNull(TEXT("MouseHover add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get())
988 Вызывает TestNotNull(TEXT("SizeBox add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass()).Widget.Get())
989 Вызывает UUMGToolSet::MoveUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass(), UMouseHoverComponent::StaticClass(), /*bMoveAfter=*/false)
991 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
992 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
993 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
994 Если (WidgetInfo)
996   Вызывает TestEqual(TEXT("Two components"), WidgetInfo->UIComponents.Num(), 2)
997   Если (WidgetInfo->UIComponents.Num() == 2)
999     Вызывает TestTrue(TEXT("SizeBox is first"), WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>())
1000     Вызывает TestTrue(TEXT("MouseHover is second"), WidgetInfo->UIComponents[1].Component && WidgetInfo->UIComponents[1].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335599"></a>

## END_DEFINE_SPEC::__anon885ce3935a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1006 · function

```
END_DEFINE_SPEC::__anon885ce3935a02()
```

Лямбда AST · строки 1006–1011

```
1005 Захват лямбды — [this]
1007 Объявляет — FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
1008 Вызывает TestNotNull(TEXT("Add returned valid widget"), Result.Widget.Get())
1009 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
1010 Вызывает TestTrue(TEXT("Compiles with component"), bCompiled)
```

<a id="sym-335600"></a>

## END_DEFINE_SPEC::__anon885ce3935b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1014 · function

```
END_DEFINE_SPEC::__anon885ce3935b02()
```

Лямбда AST · строки 1014–1020

```
1013 Захват лямбды — [this]
1015 Объявляет — FUMGWidgetInfo AddResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
1016 Вызывает TestNotNull(TEXT("Add returned valid widget"), AddResult.Widget.Get())
1017 Вызывает UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
1018 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
1019 Вызывает TestTrue(TEXT("Compiles after remove"), bCompiled)
```

<a id="sym-335601"></a>

## END_DEFINE_SPEC::__anon885ce3935c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1025 · function

```
END_DEFINE_SPEC::__anon885ce3935c02()
```

Лямбда AST · строки 1025–1028

```
1024 Захват лямбды — [this]
1026 Объявляет — FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(nullptr, WidgetName, UMouseHoverComponent::StaticClass());
1027 Вызывает TestNull(TEXT("Null BP returns empty info"), Result.Widget.Get())
```

<a id="sym-335602"></a>

## END_DEFINE_SPEC::__anon885ce3935d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1031 · function

```
END_DEFINE_SPEC::__anon885ce3935d02()
```

Лямбда AST · строки 1031–1041

```
1030 Захват лямбды — [this, FindWidget]
1032 Объявляет — FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, NAME_None, UMouseHoverComponent::StaticClass());
1033 Вызывает TestNull(TEXT("NAME_None returns empty info"), Result.Widget.Get())
1034 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1035 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1036 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1037 Если (WidgetInfo)
1039   Вызывает TestEqual(TEXT("No components added for NAME_None"), WidgetInfo->UIComponents.Num(), 0)
```

<a id="sym-335603"></a>

## END_DEFINE_SPEC::__anon885ce3935e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1044 · function

```
END_DEFINE_SPEC::__anon885ce3935e02()
```

Лямбда AST · строки 1044–1054

```
1043 Захват лямбды — [this, FindWidget]
1045 Объявляет — FUMGWidgetInfo Result = UUMGToolSet::AddUIComponent(BP, WidgetName, nullptr);
1046 Вызывает TestNull(TEXT("Null class returns empty info"), Result.Widget.Get())
1047 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1048 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1049 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1050 Если (WidgetInfo)
1052   Вызывает TestEqual(TEXT("No components added for null class"), WidgetInfo->UIComponents.Num(), 0)
```

<a id="sym-335604"></a>

## END_DEFINE_SPEC::__anon885ce3935f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1057 · function

```
END_DEFINE_SPEC::__anon885ce3935f02()
```

Лямбда AST · строки 1057–1060

```
1056 Захват лямбды — [this]
1059 Вызывает UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
```

<a id="sym-335605"></a>

## END_DEFINE_SPEC::__anon885ce3936002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1063 · function

```
END_DEFINE_SPEC::__anon885ce3936002()
```

Лямбда AST · строки 1063–1073

```
1062 Захват лямбды — [this, FindWidget]
1064 Вызывает UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
1065 Вызывает UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), nullptr, true)
1066 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1067 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1068 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1069 Если (WidgetInfo)
1071   Вызывает TestTrue(TEXT("Component still present after bad move"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335606"></a>

## END_DEFINE_SPEC::__anon885ce3936102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1080 · function

```
END_DEFINE_SPEC::__anon885ce3936102()
```

Лямбда AST · строки 1080–1095

```
1079 Захват лямбды — [this, FindWidget]
1081 Объявляет — FUMGWidgetInfo FirstResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
1082 Вызывает TestNotNull(TEXT("First add returns valid widget"), FirstResult.Widget.Get())
1083 Вызывает TestEqual(TEXT("First add UIComponents count is 1"), FirstResult.UIComponents.Num(), 1)
1085 Объявляет — FUMGWidgetInfo DuplicateResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
1086 Вызывает TestNull(TEXT("Duplicate add returns empty info"), DuplicateResult.Widget.Get())
1087 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1088 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1089 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1090 Если (WidgetInfo)
1092   Вызывает TestEqual(TEXT("Still exactly one component after duplicate add"), WidgetInfo->UIComponents.Num(), 1)
1093   Вызывает TestTrue(TEXT("Existing component is the original"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335607"></a>

## END_DEFINE_SPEC::__anon885ce3936202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1098 · function

```
END_DEFINE_SPEC::__anon885ce3936202()
```

Лямбда AST · строки 1098–1114

```
1097 Захват лямбды — [this, FindWidget]
1101 Объявляет — FUMGWidgetInfo BaseResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestBaseUIComponent::StaticClass());
1102 Вызывает TestNotNull(TEXT("Base class add returns valid widget"), BaseResult.Widget.Get())
1103 Вызывает TestEqual(TEXT("Base class add UIComponents count is 1"), BaseResult.UIComponents.Num(), 1)
1104 Объявляет — FUMGWidgetInfo DerivedResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestDerivedUIComponent::StaticClass());
1105 Вызывает TestNull(TEXT("Derived class add (hierarchy conflict) returns empty info"), DerivedResult.Widget.Get())
1106 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1107 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1108 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1109 Если (WidgetInfo)
1111   Вызывает TestEqual(TEXT("Still exactly one component after hierarchy conflict add"), WidgetInfo->UIComponents.Num(), 1)
1112   Вызывает TestTrue(TEXT("Original base component retained"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UTestBaseUIComponent>())
```

<a id="sym-335608"></a>

## END_DEFINE_SPEC::__anon885ce3936302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1117 · function

```
END_DEFINE_SPEC::__anon885ce3936302()
```

Лямбда AST · строки 1117–1132

```
1116 Захват лямбды — [this, FindWidget]
1119 Объявляет — FUMGWidgetInfo DerivedResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestDerivedUIComponent::StaticClass());
1120 Вызывает TestNotNull(TEXT("Derived class add returns valid widget"), DerivedResult.Widget.Get())
1121 Вызывает TestEqual(TEXT("Derived class add UIComponents count is 1"), DerivedResult.UIComponents.Num(), 1)
1122 Объявляет — FUMGWidgetInfo BaseResult = UUMGToolSet::AddUIComponent(BP, WidgetName, UTestBaseUIComponent::StaticClass());
1123 Вызывает TestNull(TEXT("Base class add (hierarchy conflict) returns empty info"), BaseResult.Widget.Get())
1124 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1125 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1126 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1127 Если (WidgetInfo)
1129   Вызывает TestEqual(TEXT("Still exactly one component after reverse hierarchy conflict"), WidgetInfo->UIComponents.Num(), 1)
1130   Вызывает TestTrue(TEXT("Original derived component retained"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UTestDerivedUIComponent>())
```

<a id="sym-335609"></a>

## END_DEFINE_SPEC::__anon885ce3936402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1135 · function

```
END_DEFINE_SPEC::__anon885ce3936402()
```

Лямбда AST · строки 1135–1148

```
1134 Захват лямбды — [this, FindWidget]
1136 Вызывает TestNotNull(TEXT("Add succeeded"), UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass()).Widget.Get())
1137 Вызывает UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
1139 Объявляет — const bool bResult = UUMGToolSet::RemoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass());
1140 Вызывает TestFalse(TEXT("Second remove returns false"), bResult)
1141 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1142 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1143 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1144 Если (WidgetInfo)
1146   Вызывает TestEqual(TEXT("No components after double remove"), WidgetInfo->UIComponents.Num(), 0)
```

<a id="sym-335610"></a>

## END_DEFINE_SPEC::__anon885ce3936502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1151 · function

```
END_DEFINE_SPEC::__anon885ce3936502()
```

Лямбда AST · строки 1151–1164

```
1150 Захват лямбды — [this, FindWidget]
1153 Вызывает UUMGToolSet::AddUIComponent(BP, WidgetName, USizeBoxComponent::StaticClass())
1154 Объявляет — const bool bResult = UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), true);
1155 Вызывает TestFalse(TEXT("Move with absent component-to-move returns false"), bResult)
1156 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1157 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1158 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1159 Если (WidgetInfo)
1161   Вызывает TestEqual(TEXT("SizeBox still present after bad move"), WidgetInfo->UIComponents.Num(), 1)
1162   Вызывает TestTrue(TEXT("SizeBox is the remaining component"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<USizeBoxComponent>())
```

<a id="sym-335611"></a>

## END_DEFINE_SPEC::__anon885ce3936602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1167 · function

```
END_DEFINE_SPEC::__anon885ce3936602()
```

Лямбда AST · строки 1167–1180

```
1166 Захват лямбды — [this, FindWidget]
1169 Вызывает UUMGToolSet::AddUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass())
1170 Объявляет — const bool bResult = UUMGToolSet::MoveUIComponent(BP, WidgetName, UMouseHoverComponent::StaticClass(), USizeBoxComponent::StaticClass(), true);
1171 Вызывает TestFalse(TEXT("Move with absent relative component returns false"), bResult)
1172 Объявляет — FUMGWidgetTreeInfo Tree = UUMGToolSet::GetWidgets(BP);
1173 Объявляет — const FUMGWidgetInfo* WidgetInfo = FindWidget(Tree, WidgetName);
1174 Вызывает TestNotNull(TEXT("Widget found in tree"), WidgetInfo)
1175 Если (WidgetInfo)
1177   Вызывает TestEqual(TEXT("MouseHover still present after bad relative move"), WidgetInfo->UIComponents.Num(), 1)
1178   Вызывает TestTrue(TEXT("MouseHover is the remaining component"), WidgetInfo->UIComponents.Num() > 0 && WidgetInfo->UIComponents[0].Component && WidgetInfo->UIComponents[0].Component->IsA<UMouseHoverComponent>())
```

<a id="sym-335612"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1191 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_BindWidget)
```

Границы Ctags · строки 1191–1252

```
1195 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_BindWidget_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(UUMGTestWidgetWithBindings::StaticClass())); })
1204 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1210 Вызывает It("AddWidget accepts BindWidget name with compatible class", [this]() { if (!BP) return; // RequiredText expects UTextBlock - add a UTextBlock with that name FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("TempText"), nullptr); FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "RequiredText"); TestNotNull(TEXT("BindWidget name accepted with compatible class"), Renamed.Widget.Get()); })
1221 Вызывает It("AddWidget rejects BindWidget name with incompatible class", [this]() { if (!BP) return; // RequiredText expects UTextBlock - UImage is not compatible FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("TempImage"), nullptr); FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "RequiredText"); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestFalse(TEXT("Rename failed"), Renamed.WidgetName == FName("RequiredText")); TestNull(TEXT("Incompatible class rejected"), Renamed.Widget.Get()); })
1234 Вызывает It("AddWidget with non-conflicting name works normally", [this]() { if (!BP) return; FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MyCustomWidget"), nullptr); TestNotNull(TEXT("Widget created"), Info.Widget.Get()); TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Info.WidgetName)); })
1243 Вызывает It("SetNamedSlotContent rejects widget name matching parent class property", [this]() { if (!BP) return; // InternalRef is a regular UPROPERTY on the parent - name should be rejected FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("InternalRef")); TestNull(TEXT("Named slot content rejected - name matches parent C++ property"), Info.Widget.Get()); })
```

<a id="sym-335613"></a>

## END_DEFINE_SPEC::__anon885ce3936702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1196 · function

```
END_DEFINE_SPEC::__anon885ce3936702()
```

Лямбда AST · строки 1196–1202

```
1195 Захват лямбды — [this]
1197 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1198 Объявляет — FString BPName = FString::Printf(TEXT("WBP_BindWidget_%d"), TestCounter++);
1199 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(UUMGTestWidgetWithBindings::StaticClass()))
```

<a id="sym-335614"></a>

## END_DEFINE_SPEC::__anon885ce3936802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1205 · function

```
END_DEFINE_SPEC::__anon885ce3936802()
```

Лямбда AST · строки 1205–1208

```
1204 Захват лямбды — [this]
1206 Записывает в BP значение nullptr
1207 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335615"></a>

## END_DEFINE_SPEC::__anon885ce3936902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1211 · function

```
END_DEFINE_SPEC::__anon885ce3936902()
```

Лямбда AST · строки 1211–1219

```
1210 Захват лямбды — [this]
1212 Если (!BP)
1212   Завершает вызов без значения
1215 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("TempText"), nullptr);
1216 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "RequiredText");
1218 Вызывает TestNotNull(TEXT("BindWidget name accepted with compatible class"), Renamed.Widget.Get())
```

<a id="sym-335616"></a>

## END_DEFINE_SPEC::__anon885ce3936a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1222 · function

```
END_DEFINE_SPEC::__anon885ce3936a02()
```

Лямбда AST · строки 1222–1232

```
1221 Захват лямбды — [this]
1223 Если (!BP)
1223   Завершает вызов без значения
1226 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("TempImage"), nullptr);
1227 Объявляет — FUMGWidgetInfo Renamed = UUMGToolSet::RenameWidget(BP, Info.Widget, "RequiredText");
1228 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
1229 Вызывает TestFalse(TEXT("Rename failed"), Renamed.WidgetName == FName("RequiredText"))
1231 Вызывает TestNull(TEXT("Incompatible class rejected"), Renamed.Widget.Get())
```

<a id="sym-335617"></a>

## END_DEFINE_SPEC::__anon885ce3936b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1235 · function

```
END_DEFINE_SPEC::__anon885ce3936b02()
```

Лямбда AST · строки 1235–1241

```
1234 Захват лямбды — [this]
1236 Если (!BP)
1236   Завершает вызов без значения
1238 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("MyCustomWidget"), nullptr);
1239 Вызывает TestNotNull(TEXT("Widget created"), Info.Widget.Get())
1240 Вызывает TestTrue(TEXT("GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Info.WidgetName))
```

<a id="sym-335618"></a>

## END_DEFINE_SPEC::__anon885ce3936c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1244 · function

```
END_DEFINE_SPEC::__anon885ce3936c02()
```

Лямбда AST · строки 1244–1251

```
1243 Захват лямбды — [this]
1245 Если (!BP)
1245   Завершает вызов без значения
1248 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UOverlay::StaticClass(), FName("InternalRef"));
1250 Вызывает TestNull(TEXT("Named slot content rejected - name matches parent C++ property"), Info.Widget.Get())
```

<a id="sym-335619"></a>

## AddCompiledButtonVariable

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1267 · function

```
UButton * AddCompiledButtonVariable(FName WidgetName)
```

AST · строки 1267–1274

```
1269 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UButton::StaticClass(), WidgetName.ToString(), nullptr);
1270 Если (!Info.Widget)
1270   Возвращает nullptr
1271 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true)
1272 Вызывает UUMGToolSet::CompileWidgetBlueprint(BP)
1273 Возвращает Cast<UButton>(Info.Widget)
```

<a id="sym-335620"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1275 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_BindToEventProperty)
```

Границы Ctags · строки 1275–1423

```
1279 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_BindEvent_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
1288 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1296 Вызывает It("Binds OnClicked to a Button variable and registers the bound event", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("MyButton")); TestNotNull(TEXT("Button variable created"), Btn); if (!Btn) return; bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("MyButton"), UButton::StaticClass()); TestTrue(TEXT("BindToEventProperty returned true"), bBound); const UK2Node_ComponentBoundEvent* Node = FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnClicked"), FName("MyButton")); TestNotNull(TEXT("Bound event node is registered on the blueprint"), Node); })
1310 Вызывает It("Compiles cleanly after binding an event", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("CompileBtn")); if (!Btn) return; const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("CompileBtn"), UButton::StaticClass()); TestTrue(TEXT("Bind succeeded"), bBound); const bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Blueprint compiles after binding"), bCompiled); })
1322 Вызывает It("Binds multiple distinct events on the same widget", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("MultiBtn")); if (!Btn) return; TestTrue(TEXT("OnClicked bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("MultiBtn"), UButton::StaticClass())); TestTrue(TEXT("OnPressed bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnPressed"), FName("MultiBtn"), UButton::StaticClass())); TestTrue(TEXT("OnHovered bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnHovered"), FName("MultiBtn"), UButton::StaticClass())); TestNotNull(TEXT("OnClicked node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnClicked"), FName("MultiBtn"))); TestNotNull(TEXT("OnPressed node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnPressed"), FName("MultiBtn"))); TestNotNull(TEXT("OnHovered node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnHovered"), FName("MultiBtn"))); })
1342 Вызывает It("Binds OnCheckStateChanged on a CheckBox", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UCheckBox::StaticClass(), TEXT("MyCheck"), nullptr); TestNotNull(TEXT("CheckBox created"), Info.Widget.Get()); if (!Info.Widget) return; UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true); UUMGToolSet::CompileWidgetBlueprint(BP); const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnCheckStateChanged"), FName("MyCheck"), UCheckBox::StaticClass()); TestTrue(TEXT("OnCheckStateChanged bound"), bBound); })
1356 Вызывает It("Returns false when WidgetBlueprint is null", [this]() { const bool bBound = UUMGToolSet::BindToEventProperty(nullptr, FName("OnClicked"), FName("MyButton"), UButton::StaticClass()); TestFalse(TEXT("Null blueprint rejected"), bBound); })
1362 Вызывает It("Returns false when EventName is None", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("NoEvtBtn")); if (!Btn) return; const bool bBound = UUMGToolSet::BindToEventProperty(BP, NAME_None, FName("NoEvtBtn"), UButton::StaticClass()); TestFalse(TEXT("None event name rejected"), bBound); })
1370 Вызывает It("Returns false when PropertyName is None", [this]() { const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), NAME_None, UButton::StaticClass()); TestFalse(TEXT("None property name rejected"), bBound); })
1376 Вызывает It("Returns false when PropertyClass is null", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("NoClassBtn")); if (!Btn) return; const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("NoClassBtn"), nullptr); TestFalse(TEXT("Null property class rejected"), bBound); })
1384 Вызывает It("Returns false when widget variable does not exist", [this]() { // No widget added with this name - skeleton class has no such property. const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoesNotExist"), UButton::StaticClass()); TestFalse(TEXT("Missing variable rejected"), bBound); })
1391 Вызывает It("Returns false when widget exists but is not exposed as a variable", [this]() { // AddWidget on a UUserWidget-based BP gives the new widget bIsVariable=true by default, // so flip it off explicitly to simulate a non-variable widget. FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UButton::StaticClass(), TEXT("HiddenBtn"), nullptr); if (!Info.Widget) return; UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, false); UUMGToolSet::CompileWidgetBlueprint(BP); const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("HiddenBtn"), UButton::StaticClass()); TestFalse(TEXT("Non-variable widget rejected"), bBound); })
1404 Вызывает It("Returns false when event does not exist on PropertyClass", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("BogusEvtBtn")); if (!Btn) return; const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnTotallyMadeUpEvent"), FName("BogusEvtBtn"), UButton::StaticClass()); TestFalse(TEXT("Unknown event rejected"), bBound); })
1412 Вызывает It("Returns false when the same event is bound twice on the same widget", [this]() { UButton* Btn = AddCompiledButtonVariable(FName("DoubleBtn")); if (!Btn) return; const bool bFirst = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoubleBtn"), UButton::StaticClass()); TestTrue(TEXT("First bind succeeds"), bFirst); const bool bSecond = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoubleBtn"), UButton::StaticClass()); TestFalse(TEXT("Duplicate bind rejected"), bSecond); })
```

<a id="sym-335621"></a>

## END_DEFINE_SPEC::__anon885ce3936d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1280 · function

```
END_DEFINE_SPEC::__anon885ce3936d02()
```

Лямбда AST · строки 1280–1286

```
1279 Захват лямбды — [this]
1281 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1282 Объявляет — FString BPName = FString::Printf(TEXT("WBP_BindEvent_%d"), TestCounter++);
1283 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335622"></a>

## END_DEFINE_SPEC::__anon885ce3936e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1289 · function

```
END_DEFINE_SPEC::__anon885ce3936e02()
```

Лямбда AST · строки 1289–1292

```
1288 Захват лямбды — [this]
1290 Записывает в BP значение nullptr
1291 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335623"></a>

## END_DEFINE_SPEC::__anon885ce3936f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1297 · function

```
END_DEFINE_SPEC::__anon885ce3936f02()
```

Лямбда AST · строки 1297–1308

```
1296 Захват лямбды — [this]
1298 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("MyButton"));
1299 Вызывает TestNotNull(TEXT("Button variable created"), Btn)
1300 Если (!Btn)
1300   Завершает вызов без значения
1302 Объявляет — bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("MyButton"), UButton::StaticClass());
1303 Вызывает TestTrue(TEXT("BindToEventProperty returned true"), bBound)
1305 Объявляет — const UK2Node_ComponentBoundEvent* Node = FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnClicked"), FName("MyButton"));
1307 Вызывает TestNotNull(TEXT("Bound event node is registered on the blueprint"), Node)
```

<a id="sym-335624"></a>

## END_DEFINE_SPEC::__anon885ce3937002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1311 · function

```
END_DEFINE_SPEC::__anon885ce3937002()
```

Лямбда AST · строки 1311–1320

```
1310 Захват лямбды — [this]
1312 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("CompileBtn"));
1313 Если (!Btn)
1313   Завершает вызов без значения
1315 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("CompileBtn"), UButton::StaticClass());
1316 Вызывает TestTrue(TEXT("Bind succeeded"), bBound)
1318 Объявляет — const bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
1319 Вызывает TestTrue(TEXT("Blueprint compiles after binding"), bCompiled)
```

<a id="sym-335625"></a>

## END_DEFINE_SPEC::__anon885ce3937102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1323 · function

```
END_DEFINE_SPEC::__anon885ce3937102()
```

Лямбда AST · строки 1323–1340

```
1322 Захват лямбды — [this]
1324 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("MultiBtn"));
1325 Если (!Btn)
1325   Завершает вызов без значения
1327 Вызывает TestTrue(TEXT("OnClicked bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("MultiBtn"), UButton::StaticClass()))
1329 Вызывает TestTrue(TEXT("OnPressed bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnPressed"), FName("MultiBtn"), UButton::StaticClass()))
1331 Вызывает TestTrue(TEXT("OnHovered bound"), UUMGToolSet::BindToEventProperty(BP, FName("OnHovered"), FName("MultiBtn"), UButton::StaticClass()))
1334 Вызывает TestNotNull(TEXT("OnClicked node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnClicked"), FName("MultiBtn")))
1336 Вызывает TestNotNull(TEXT("OnPressed node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnPressed"), FName("MultiBtn")))
1338 Вызывает TestNotNull(TEXT("OnHovered node found"), FKismetEditorUtilities::FindBoundEventForComponent(BP, FName("OnHovered"), FName("MultiBtn")))
```

<a id="sym-335626"></a>

## END_DEFINE_SPEC::__anon885ce3937202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1343 · function

```
END_DEFINE_SPEC::__anon885ce3937202()
```

Лямбда AST · строки 1343–1352

```
1342 Захват лямбды — [this]
1344 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UCheckBox::StaticClass(), TEXT("MyCheck"), nullptr);
1345 Вызывает TestNotNull(TEXT("CheckBox created"), Info.Widget.Get())
1346 Если (!Info.Widget)
1346   Завершает вызов без значения
1347 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, true)
1348 Вызывает UUMGToolSet::CompileWidgetBlueprint(BP)
1350 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnCheckStateChanged"), FName("MyCheck"), UCheckBox::StaticClass());
1351 Вызывает TestTrue(TEXT("OnCheckStateChanged bound"), bBound)
```

<a id="sym-335627"></a>

## END_DEFINE_SPEC::__anon885ce3937302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1357 · function

```
END_DEFINE_SPEC::__anon885ce3937302()
```

Лямбда AST · строки 1357–1360

```
1356 Захват лямбды — [this]
1358 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(nullptr, FName("OnClicked"), FName("MyButton"), UButton::StaticClass());
1359 Вызывает TestFalse(TEXT("Null blueprint rejected"), bBound)
```

<a id="sym-335628"></a>

## END_DEFINE_SPEC::__anon885ce3937402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1363 · function

```
END_DEFINE_SPEC::__anon885ce3937402()
```

Лямбда AST · строки 1363–1368

```
1362 Захват лямбды — [this]
1364 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("NoEvtBtn"));
1365 Если (!Btn)
1365   Завершает вызов без значения
1366 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, NAME_None, FName("NoEvtBtn"), UButton::StaticClass());
1367 Вызывает TestFalse(TEXT("None event name rejected"), bBound)
```

<a id="sym-335629"></a>

## END_DEFINE_SPEC::__anon885ce3937502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1371 · function

```
END_DEFINE_SPEC::__anon885ce3937502()
```

Лямбда AST · строки 1371–1374

```
1370 Захват лямбды — [this]
1372 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), NAME_None, UButton::StaticClass());
1373 Вызывает TestFalse(TEXT("None property name rejected"), bBound)
```

<a id="sym-335630"></a>

## END_DEFINE_SPEC::__anon885ce3937602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1377 · function

```
END_DEFINE_SPEC::__anon885ce3937602()
```

Лямбда AST · строки 1377–1382

```
1376 Захват лямбды — [this]
1378 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("NoClassBtn"));
1379 Если (!Btn)
1379   Завершает вызов без значения
1380 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("NoClassBtn"), nullptr);
1381 Вызывает TestFalse(TEXT("Null property class rejected"), bBound)
```

<a id="sym-335631"></a>

## END_DEFINE_SPEC::__anon885ce3937702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1385 · function

```
END_DEFINE_SPEC::__anon885ce3937702()
```

Лямбда AST · строки 1385–1389

```
1384 Захват лямбды — [this]
1387 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoesNotExist"), UButton::StaticClass());
1388 Вызывает TestFalse(TEXT("Missing variable rejected"), bBound)
```

<a id="sym-335632"></a>

## END_DEFINE_SPEC::__anon885ce3937802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1392 · function

```
END_DEFINE_SPEC::__anon885ce3937802()
```

Лямбда AST · строки 1392–1402

```
1391 Захват лямбды — [this]
1395 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UButton::StaticClass(), TEXT("HiddenBtn"), nullptr);
1396 Если (!Info.Widget)
1396   Завершает вызов без значения
1397 Вызывает UUMGToolSet::ToggleWidgetAsVariable(BP, Info.Widget, false)
1398 Вызывает UUMGToolSet::CompileWidgetBlueprint(BP)
1400 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("HiddenBtn"), UButton::StaticClass());
1401 Вызывает TestFalse(TEXT("Non-variable widget rejected"), bBound)
```

<a id="sym-335633"></a>

## END_DEFINE_SPEC::__anon885ce3937902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1405 · function

```
END_DEFINE_SPEC::__anon885ce3937902()
```

Лямбда AST · строки 1405–1410

```
1404 Захват лямбды — [this]
1406 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("BogusEvtBtn"));
1407 Если (!Btn)
1407   Завершает вызов без значения
1408 Объявляет — const bool bBound = UUMGToolSet::BindToEventProperty(BP, FName("OnTotallyMadeUpEvent"), FName("BogusEvtBtn"), UButton::StaticClass());
1409 Вызывает TestFalse(TEXT("Unknown event rejected"), bBound)
```

<a id="sym-335634"></a>

## END_DEFINE_SPEC::__anon885ce3937a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1413 · function

```
END_DEFINE_SPEC::__anon885ce3937a02()
```

Лямбда AST · строки 1413–1422

```
1412 Захват лямбды — [this]
1414 Объявляет — UButton* Btn = AddCompiledButtonVariable(FName("DoubleBtn"));
1415 Если (!Btn)
1415   Завершает вызов без значения
1417 Объявляет — const bool bFirst = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoubleBtn"), UButton::StaticClass());
1418 Вызывает TestTrue(TEXT("First bind succeeds"), bFirst)
1420 Объявляет — const bool bSecond = UUMGToolSet::BindToEventProperty(BP, FName("OnClicked"), FName("DoubleBtn"), UButton::StaticClass());
1421 Вызывает TestFalse(TEXT("Duplicate bind rejected"), bSecond)
```

<a id="sym-335635"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1434 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_ReplaceWidget)
```

Границы Ctags · строки 1434–1541

```
1438 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_Replace_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); FString TplName = FString::Printf(TEXT("WBP_ReplaceTpl_%d"), TestCounter++); TemplateBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TplName, UUserWidget::StaticClass()); if (TemplateBP) { UUMGToolSet::AddWidget(TemplateBP, UTextBlock::StaticClass(), TEXT("TplRoot"), nullptr); UUMGToolSet::CompileWidgetBlueprint(TemplateBP); } })
1457 Вызывает AfterEach([this]() { BP = nullptr; TemplateBP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1464 Вызывает It("Replaces a UserWidget instance with another template", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; if (!TestNotNull(TEXT("TemplateBP"), TemplateBP)) return; if (!TestNotNull(TEXT("TemplateBP->GeneratedClass"), TemplateBP->GeneratedClass.Get())) return; FUMGWidgetInfo CreatedWidget = UUMGToolSet::AddWidget(BP, TemplateBP->GeneratedClass.Get(), TEXT("OldInstance"), nullptr); if (!TestNotNull(TEXT("Old instance constructed"), CreatedWidget.Widget.Get())) return; // Build a different template to swap in. FString NewTplName = FString::Printf(TEXT("WBP_ReplaceNewTpl_%d"), TestCounter++); UWidgetBlueprint* NewTemplate = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, NewTplName, UUserWidget::StaticClass()); if (!TestNotNull(TEXT("NewTemplate"), NewTemplate)) return; UUMGToolSet::AddWidget(NewTemplate, UImage::StaticClass(), TEXT("NewTplRoot"), nullptr); UUMGToolSet::CompileWidgetBlueprint(NewTemplate); if (!TestNotNull(TEXT("NewTemplate->GeneratedClass"), NewTemplate->GeneratedClass.Get())) return; const FName OriginalName = CreatedWidget.Widget->GetFName(); FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, CreatedWidget.Widget, NewTemplate->GeneratedClass.Get()); TestTrue(TEXT("Replacement succeeded"), Result.bSuccess); // Post-conditions: a widget exists at the original name, it's an instance of the new
			// template class, and it's not the same object as the (now-trashed) old widget. UWidget* AfterReplace = BP->WidgetTree->FindWidget(OriginalName); TestNotNull(TEXT("Widget present at original name after replace"), AfterReplace); if (AfterReplace) { TestEqual(TEXT("New widget is instance of NewTemplate's generated class"), AfterReplace->GetClass(), NewTemplate->GeneratedClass.Get()); TestTrue(TEXT("Old widget pointer no longer occupies the original name"), AfterReplace != CreatedWidget.Widget.Get()); } })
1500 Вызывает It("Null WidgetBlueprint rejected", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr); FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(nullptr, Info.Widget, TemplateBP->GeneratedClass.Get()); TestFalse(TEXT("Null WidgetBlueprint rejected"), Result.bSuccess); })
1507 Вызывает It("Null WidgetToReplace rejected", [this]() { FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, nullptr, TemplateBP->GeneratedClass.Get()); TestFalse(TEXT("Null WidgetToReplace rejected"), Result.bSuccess); })
1513 Вызывает It("Null TemplateClass rejected", [this]() { FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr); FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, nullptr); TestFalse(TEXT("Null TemplateClass rejected"), Result.bSuccess); })
1520 Вызывает It("Self template rejected as circular reference", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("RootText"), nullptr); // Inserting BP into BP would create a cycle — the circular-ref pre-check fires // regardless of member compatibility. FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, BP->GeneratedClass.Get()); TestFalse(TEXT("Self template rejected"), Result.bSuccess); })
1530 Вызывает It("Incompatible properties replace and are reported", [this]() { // UTextBlock has properties (Text, Font, ColorAndOpacity, ...) that don't exist on a // vanilla UUserWidget template. Under the flexible behavior the replacement still // happens; the report surfaces the unmatched properties so the caller can warn. FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Incompat"), nullptr); if (!TestNotNull(TEXT("Widget added"), Info.Widget.Get())) return; FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, TemplateBP->GeneratedClass.Get()); TestTrue(TEXT("Replacement succeeded"), Result.bSuccess); TestTrue(TEXT("Unmatched properties reported"), Result.UnmatchedProperties.Num() > 0); })
```

<a id="sym-335636"></a>

## END_DEFINE_SPEC::__anon885ce3937b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1439 · function

```
END_DEFINE_SPEC::__anon885ce3937b02()
```

Лямбда AST · строки 1439–1455

```
1438 Захват лямбды — [this]
1440 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1441 Объявляет — FString BPName = FString::Printf(TEXT("WBP_Replace_%d"), TestCounter++);
1442 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
1446 Объявляет — FString TplName = FString::Printf(TEXT("WBP_ReplaceTpl_%d"), TestCounter++);
1447 Записывает в TemplateBP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, TplName, UUserWidget::StaticClass())
1450 Если (TemplateBP)
1452   Вызывает UUMGToolSet::AddWidget(TemplateBP, UTextBlock::StaticClass(), TEXT("TplRoot"), nullptr)
1453   Вызывает UUMGToolSet::CompileWidgetBlueprint(TemplateBP)
```

<a id="sym-335637"></a>

## END_DEFINE_SPEC::__anon885ce3937c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1458 · function

```
END_DEFINE_SPEC::__anon885ce3937c02()
```

Лямбда AST · строки 1458–1462

```
1457 Захват лямбды — [this]
1459 Записывает в BP значение nullptr
1460 Записывает в TemplateBP значение nullptr
1461 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335638"></a>

## END_DEFINE_SPEC::__anon885ce3937d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1465 · function

```
END_DEFINE_SPEC::__anon885ce3937d02()
```

Лямбда AST · строки 1465–1498

```
1464 Захват лямбды — [this]
1466 Если (!TestNotNull(TEXT("BP"), BP))
1466   Завершает вызов без значения
1467 Если (!TestNotNull(TEXT("TemplateBP"), TemplateBP))
1467   Завершает вызов без значения
1468 Если (!TestNotNull(TEXT("TemplateBP->GeneratedClass"), TemplateBP->GeneratedClass.Get()))
1468   Завершает вызов без значения
1470 Объявляет — FUMGWidgetInfo CreatedWidget = UUMGToolSet::AddWidget(BP, TemplateBP->GeneratedClass.Get(), TEXT("OldInstance"), nullptr);
1471 Если (!TestNotNull(TEXT("Old instance constructed"), CreatedWidget.Widget.Get()))
1471   Завершает вызов без значения
1474 Объявляет — FString NewTplName = FString::Printf(TEXT("WBP_ReplaceNewTpl_%d"), TestCounter++);
1475 Объявляет — UWidgetBlueprint* NewTemplate = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, NewTplName, UUserWidget::StaticClass());
1477 Если (!TestNotNull(TEXT("NewTemplate"), NewTemplate))
1477   Завершает вызов без значения
1478 Вызывает UUMGToolSet::AddWidget(NewTemplate, UImage::StaticClass(), TEXT("NewTplRoot"), nullptr)
1479 Вызывает UUMGToolSet::CompileWidgetBlueprint(NewTemplate)
1480 Если (!TestNotNull(TEXT("NewTemplate->GeneratedClass"), NewTemplate->GeneratedClass.Get()))
1480   Завершает вызов без значения
1482 Объявляет — const FName OriginalName = CreatedWidget.Widget->GetFName();
1484 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, CreatedWidget.Widget, NewTemplate->GeneratedClass.Get());
1485 Вызывает TestTrue(TEXT("Replacement succeeded"), Result.bSuccess)
1489 Объявляет — UWidget* AfterReplace = BP->WidgetTree->FindWidget(OriginalName);
1490 Вызывает TestNotNull(TEXT("Widget present at original name after replace"), AfterReplace)
1491 Если (AfterReplace)
1493   Вызывает TestEqual(TEXT("New widget is instance of NewTemplate's generated class"), AfterReplace->GetClass(), NewTemplate->GeneratedClass.Get())
1495   Вызывает TestTrue(TEXT("Old widget pointer no longer occupies the original name"), AfterReplace != CreatedWidget.Widget.Get())
```

<a id="sym-335639"></a>

## END_DEFINE_SPEC::__anon885ce3937e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1501 · function

```
END_DEFINE_SPEC::__anon885ce3937e02()
```

Лямбда AST · строки 1501–1505

```
1500 Захват лямбды — [this]
1502 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr);
1503 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(nullptr, Info.Widget, TemplateBP->GeneratedClass.Get());
1504 Вызывает TestFalse(TEXT("Null WidgetBlueprint rejected"), Result.bSuccess)
```

<a id="sym-335640"></a>

## END_DEFINE_SPEC::__anon885ce3937f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1508 · function

```
END_DEFINE_SPEC::__anon885ce3937f02()
```

Лямбда AST · строки 1508–1511

```
1507 Захват лямбды — [this]
1509 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, nullptr, TemplateBP->GeneratedClass.Get());
1510 Вызывает TestFalse(TEXT("Null WidgetToReplace rejected"), Result.bSuccess)
```

<a id="sym-335641"></a>

## END_DEFINE_SPEC::__anon885ce3938002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1514 · function

```
END_DEFINE_SPEC::__anon885ce3938002()
```

Лямбда AST · строки 1514–1518

```
1513 Захват лямбды — [this]
1515 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr);
1516 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, nullptr);
1517 Вызывает TestFalse(TEXT("Null TemplateClass rejected"), Result.bSuccess)
```

<a id="sym-335642"></a>

## END_DEFINE_SPEC::__anon885ce3938102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1521 · function

```
END_DEFINE_SPEC::__anon885ce3938102()
```

Лямбда AST · строки 1521–1528

```
1520 Захват лямбды — [this]
1522 Если (!TestNotNull(TEXT("BP"), BP))
1522   Завершает вызов без значения
1523 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("RootText"), nullptr);
1526 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, BP->GeneratedClass.Get());
1527 Вызывает TestFalse(TEXT("Self template rejected"), Result.bSuccess)
```

<a id="sym-335643"></a>

## END_DEFINE_SPEC::__anon885ce3938202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1531 · function

```
END_DEFINE_SPEC::__anon885ce3938202()
```

Лямбда AST · строки 1531–1540

```
1530 Захват лямбды — [this]
1535 Объявляет — FUMGWidgetInfo Info = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Incompat"), nullptr);
1536 Если (!TestNotNull(TEXT("Widget added"), Info.Widget.Get()))
1536   Завершает вызов без значения
1537 Объявляет — FWidgetReplacementReport Result = UUMGToolSet::ReplaceWidgetWithTemplate(BP, Info.Widget, TemplateBP->GeneratedClass.Get());
1538 Вызывает TestTrue(TEXT("Replacement succeeded"), Result.bSuccess)
1539 Вызывает TestTrue(TEXT("Unmatched properties reported"), Result.UnmatchedProperties.Num() > 0)
```

<a id="sym-335644"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1551 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_ReplaceWidgetWithChild)
```

Границы Ctags · строки 1551–1726

```
1555 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_RepChild_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
1564 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1572 Вызывает It("Panel inside another panel: child takes panel's place under outer panel", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr); FUMGWidgetInfo InnerInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Inner"), OuterInfo.Widget); FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), InnerInfo.Widget); UWidget* OriginalChild = ChildInfo.Widget.Get(); if (!TestNotNull(TEXT("Child created"), OriginalChild)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, InnerInfo.Widget); TestTrue(TEXT("Replace succeeded"), bResult); TestNull(TEXT("Inner panel removed from tree"), BP->WidgetTree->FindWidget(FName("Inner"))); UPanelWidget* Outer = Cast<UPanelWidget>(OuterInfo.Widget); if (TestNotNull(TEXT("Outer still in tree"), Outer)) { TestEqual(TEXT("Outer has one child"), Outer->GetChildrenCount(), 1); if (Outer->GetChildrenCount() > 0) { TestTrue(TEXT("Original child is now Outer's direct child"), Outer->GetChildAt(0) == OriginalChild); } } })
1599 Вызывает It("Panel as root: child becomes the new root", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo RootInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Root"), nullptr); FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), RootInfo.Widget); UWidget* OriginalChild = ChildInfo.Widget.Get(); if (!TestNotNull(TEXT("Child created"), OriginalChild)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, RootInfo.Widget); TestTrue(TEXT("Replace succeeded"), bResult); TestTrue(TEXT("Child is now the root"), BP->WidgetTree->RootWidget == OriginalChild); TestNull(TEXT("Original root panel removed from tree"), BP->WidgetTree->FindWidget(FName("Root"))); })
1616 Вызывает It("Panel as named-slot content: child becomes the named-slot content", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo PanelInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("Slot1"), UCanvasPanel::StaticClass(), FName("PanelInSlot")); if (!TestNotNull(TEXT("Panel placed in slot"), PanelInfo.Widget.Get())) return; FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), PanelInfo.Widget); UWidget* OriginalChild = ChildInfo.Widget.Get(); if (!TestNotNull(TEXT("Child created"), OriginalChild)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget); TestTrue(TEXT("Replace succeeded"), bResult); TestNull(TEXT("Original panel removed from tree"), BP->WidgetTree->FindWidget(FName("PanelInSlot"))); TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); bool bSlotPointsToChild = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("Slot1") && Entry.ContentWidget == OriginalChild; }); TestTrue(TEXT("Named slot now contains the child"), bSlotPointsToChild); })
1641 Вызывает It("Compiles cleanly after replace-with-child", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr); FUMGWidgetInfo InnerInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Inner"), OuterInfo.Widget); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), InnerInfo.Widget); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, InnerInfo.Widget); TestTrue(TEXT("Replace succeeded"), bResult); TestTrue(TEXT("BP compiles after replace"), UUMGToolSet::CompileWidgetBlueprint(BP)); })
1657 Вызывает It("Null WidgetBlueprint rejected", [this]() { FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Root"), nullptr); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), PanelInfo.Widget); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(nullptr, PanelInfo.Widget); TestFalse(TEXT("Null WidgetBlueprint rejected"), bResult); })
1665 Вызывает It("Null WidgetToReplace rejected", [this]() { bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, nullptr); TestFalse(TEXT("Null WidgetToReplace rejected"), bResult); })
1671 Вызывает It("Widget not in tree rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; UCanvasPanel* Detached = NewObject<UCanvasPanel>(BP->WidgetTree, UCanvasPanel::StaticClass(), TEXT("Detached")); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, Detached); TestFalse(TEXT("Detached widget rejected"), bResult); })
1680 Вызывает It("Non-panel widget rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotAPanel"), nullptr); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, TextInfo.Widget); TestFalse(TEXT("Non-panel rejected"), bResult); })
1689 Вызывает It("Panel with zero children rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("EmptyPanel"), nullptr); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget); TestFalse(TEXT("Empty panel rejected"), bResult); TestNotNull(TEXT("Panel still in tree"), BP->WidgetTree->FindWidget(FName("EmptyPanel"))); })
1699 Вызывает It("Panel with two children rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("TwoKids"), nullptr); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidA"), PanelInfo.Widget); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidB"), PanelInfo.Widget); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget); TestFalse(TEXT("Two-child panel rejected"), bResult); })
1711 Вызывает It("Validation failure leaves tree unchanged", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("TwoKids"), nullptr); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidA"), PanelInfo.Widget); UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidB"), PanelInfo.Widget); bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget); TestFalse(TEXT("Rejected"), bResult); TestNotNull(TEXT("Panel still in tree"), BP->WidgetTree->FindWidget(FName("TwoKids"))); TestNotNull(TEXT("KidA still in tree"), BP->WidgetTree->FindWidget(FName("KidA"))); TestNotNull(TEXT("KidB still in tree"), BP->WidgetTree->FindWidget(FName("KidB"))); })
```

<a id="sym-335645"></a>

## END_DEFINE_SPEC::__anon885ce3938302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1556 · function

```
END_DEFINE_SPEC::__anon885ce3938302()
```

Лямбда AST · строки 1556–1562

```
1555 Захват лямбды — [this]
1557 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1558 Объявляет — FString BPName = FString::Printf(TEXT("WBP_RepChild_%d"), TestCounter++);
1559 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335646"></a>

## END_DEFINE_SPEC::__anon885ce3938402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1565 · function

```
END_DEFINE_SPEC::__anon885ce3938402()
```

Лямбда AST · строки 1565–1568

```
1564 Захват лямбды — [this]
1566 Записывает в BP значение nullptr
1567 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335647"></a>

## END_DEFINE_SPEC::__anon885ce3938502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1573 · function

```
END_DEFINE_SPEC::__anon885ce3938502()
```

Лямбда AST · строки 1573–1597

```
1572 Захват лямбды — [this]
1574 Если (!TestNotNull(TEXT("BP"), BP))
1574   Завершает вызов без значения
1576 Объявляет — FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr);
1577 Объявляет — FUMGWidgetInfo InnerInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Inner"), OuterInfo.Widget);
1578 Объявляет — FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), InnerInfo.Widget);
1580 Объявляет — UWidget* OriginalChild = ChildInfo.Widget.Get();
1581 Если (!TestNotNull(TEXT("Child created"), OriginalChild))
1581   Завершает вызов без значения
1583 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, InnerInfo.Widget);
1584 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1586 Вызывает TestNull(TEXT("Inner panel removed from tree"), BP->WidgetTree->FindWidget(FName("Inner")))
1588 Объявляет — UPanelWidget* Outer = Cast<UPanelWidget>(OuterInfo.Widget);
1589 Если (TestNotNull(TEXT("Outer still in tree"), Outer))
1591   Вызывает TestEqual(TEXT("Outer has one child"), Outer->GetChildrenCount(), 1)
1592   Если (Outer->GetChildrenCount() > 0)
1594     Вызывает TestTrue(TEXT("Original child is now Outer's direct child"), Outer->GetChildAt(0) == OriginalChild)
```

<a id="sym-335648"></a>

## END_DEFINE_SPEC::__anon885ce3938602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1600 · function

```
END_DEFINE_SPEC::__anon885ce3938602()
```

Лямбда AST · строки 1600–1614

```
1599 Захват лямбды — [this]
1601 Если (!TestNotNull(TEXT("BP"), BP))
1601   Завершает вызов без значения
1603 Объявляет — FUMGWidgetInfo RootInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Root"), nullptr);
1604 Объявляет — FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), RootInfo.Widget);
1606 Объявляет — UWidget* OriginalChild = ChildInfo.Widget.Get();
1607 Если (!TestNotNull(TEXT("Child created"), OriginalChild))
1607   Завершает вызов без значения
1609 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, RootInfo.Widget);
1610 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1612 Вызывает TestTrue(TEXT("Child is now the root"), BP->WidgetTree->RootWidget == OriginalChild)
1613 Вызывает TestNull(TEXT("Original root panel removed from tree"), BP->WidgetTree->FindWidget(FName("Root")))
```

<a id="sym-335649"></a>

## END_DEFINE_SPEC::__anon885ce3938702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1617 · function

```
END_DEFINE_SPEC::__anon885ce3938702()
```

Лямбда AST · строки 1617–1639

```
1616 Захват лямбды — [this]
1618 Если (!TestNotNull(TEXT("BP"), BP))
1618   Завершает вызов без значения
1620 Объявляет — FUMGWidgetInfo PanelInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("Slot1"), UCanvasPanel::StaticClass(), FName("PanelInSlot"));
1622 Если (!TestNotNull(TEXT("Panel placed in slot"), PanelInfo.Widget.Get()))
1622   Завершает вызов без значения
1624 Объявляет — FUMGWidgetInfo ChildInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), PanelInfo.Widget);
1625 Объявляет — UWidget* OriginalChild = ChildInfo.Widget.Get();
1626 Если (!TestNotNull(TEXT("Child created"), OriginalChild))
1626   Завершает вызов без значения
1628 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget);
1629 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1631 Вызывает TestNull(TEXT("Original panel removed from tree"), BP->WidgetTree->FindWidget(FName("PanelInSlot")))
1633 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
1634 Объявляет — bool bSlotPointsToChild = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("Slot1") && Entry.ContentWidget == OriginalChild; });
1638 Вызывает TestTrue(TEXT("Named slot now contains the child"), bSlotPointsToChild)
```

<a id="sym-335650"></a>

## END_DEFINE_SPEC::__anon885ce3938702::__anon885ce3938802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1635 · function

```
END_DEFINE_SPEC::__anon885ce3938702::__anon885ce3938802(const FUMGNamedSlotEntry& Entry)
```

Лямбда AST · строки 1635–1637

```
1634 Захват лямбды — [&]
1636 Возвращает Entry.SlotName == FName("Slot1") && Entry.ContentWidget == OriginalChild
```

<a id="sym-335651"></a>

## END_DEFINE_SPEC::__anon885ce3938902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1642 · function

```
END_DEFINE_SPEC::__anon885ce3938902()
```

Лямбда AST · строки 1642–1653

```
1641 Захват лямбды — [this]
1643 Если (!TestNotNull(TEXT("BP"), BP))
1643   Завершает вызов без значения
1645 Объявляет — FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr);
1646 Объявляет — FUMGWidgetInfo InnerInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Inner"), OuterInfo.Widget);
1647 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), InnerInfo.Widget)
1649 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, InnerInfo.Widget);
1650 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1652 Вызывает TestTrue(TEXT("BP compiles after replace"), UUMGToolSet::CompileWidgetBlueprint(BP))
```

<a id="sym-335652"></a>

## END_DEFINE_SPEC::__anon885ce3938a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1658 · function

```
END_DEFINE_SPEC::__anon885ce3938a02()
```

Лямбда AST · строки 1658–1663

```
1657 Захват лямбды — [this]
1659 Объявляет — FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("Root"), nullptr);
1660 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), PanelInfo.Widget)
1661 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(nullptr, PanelInfo.Widget);
1662 Вызывает TestFalse(TEXT("Null WidgetBlueprint rejected"), bResult)
```

<a id="sym-335653"></a>

## END_DEFINE_SPEC::__anon885ce3938b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1666 · function

```
END_DEFINE_SPEC::__anon885ce3938b02()
```

Лямбда AST · строки 1666–1669

```
1665 Захват лямбды — [this]
1667 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, nullptr);
1668 Вызывает TestFalse(TEXT("Null WidgetToReplace rejected"), bResult)
```

<a id="sym-335654"></a>

## END_DEFINE_SPEC::__anon885ce3938c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1672 · function

```
END_DEFINE_SPEC::__anon885ce3938c02()
```

Лямбда AST · строки 1672–1678

```
1671 Захват лямбды — [this]
1673 Если (!TestNotNull(TEXT("BP"), BP))
1673   Завершает вызов без значения
1675 Объявляет — UCanvasPanel* Detached = NewObject<UCanvasPanel>(BP->WidgetTree, UCanvasPanel::StaticClass(), TEXT("Detached"));
1676 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, Detached);
1677 Вызывает TestFalse(TEXT("Detached widget rejected"), bResult)
```

<a id="sym-335655"></a>

## END_DEFINE_SPEC::__anon885ce3938d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1681 · function

```
END_DEFINE_SPEC::__anon885ce3938d02()
```

Лямбда AST · строки 1681–1687

```
1680 Захват лямбды — [this]
1682 Если (!TestNotNull(TEXT("BP"), BP))
1682   Завершает вызов без значения
1684 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("NotAPanel"), nullptr);
1685 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, TextInfo.Widget);
1686 Вызывает TestFalse(TEXT("Non-panel rejected"), bResult)
```

<a id="sym-335656"></a>

## END_DEFINE_SPEC::__anon885ce3938e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1690 · function

```
END_DEFINE_SPEC::__anon885ce3938e02()
```

Лямбда AST · строки 1690–1697

```
1689 Захват лямбды — [this]
1691 Если (!TestNotNull(TEXT("BP"), BP))
1691   Завершает вызов без значения
1693 Объявляет — FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("EmptyPanel"), nullptr);
1694 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget);
1695 Вызывает TestFalse(TEXT("Empty panel rejected"), bResult)
1696 Вызывает TestNotNull(TEXT("Panel still in tree"), BP->WidgetTree->FindWidget(FName("EmptyPanel")))
```

<a id="sym-335657"></a>

## END_DEFINE_SPEC::__anon885ce3938f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1700 · function

```
END_DEFINE_SPEC::__anon885ce3938f02()
```

Лямбда AST · строки 1700–1709

```
1699 Захват лямбды — [this]
1701 Если (!TestNotNull(TEXT("BP"), BP))
1701   Завершает вызов без значения
1703 Объявляет — FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("TwoKids"), nullptr);
1704 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidA"), PanelInfo.Widget)
1705 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidB"), PanelInfo.Widget)
1707 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget);
1708 Вызывает TestFalse(TEXT("Two-child panel rejected"), bResult)
```

<a id="sym-335658"></a>

## END_DEFINE_SPEC::__anon885ce3939002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1712 · function

```
END_DEFINE_SPEC::__anon885ce3939002()
```

Лямбда AST · строки 1712–1725

```
1711 Захват лямбды — [this]
1713 Если (!TestNotNull(TEXT("BP"), BP))
1713   Завершает вызов без значения
1715 Объявляет — FUMGWidgetInfo PanelInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("TwoKids"), nullptr);
1716 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidA"), PanelInfo.Widget)
1717 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("KidB"), PanelInfo.Widget)
1719 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithChild(BP, PanelInfo.Widget);
1720 Вызывает TestFalse(TEXT("Rejected"), bResult)
1722 Вызывает TestNotNull(TEXT("Panel still in tree"), BP->WidgetTree->FindWidget(FName("TwoKids")))
1723 Вызывает TestNotNull(TEXT("KidA still in tree"), BP->WidgetTree->FindWidget(FName("KidA")))
1724 Вызывает TestNotNull(TEXT("KidB still in tree"), BP->WidgetTree->FindWidget(FName("KidB")))
```

<a id="sym-335659"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1736 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_ReplaceWidgetWithNamedSlot)
```

Границы Ctags · строки 1736–1905

```
1740 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_RepNamedSlot_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
1749 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1757 Вызывает It("ExpandableArea inside panel: header content takes panel slot position", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr); FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), OuterInfo.Widget); FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); UWidget* HeaderContent = HeaderInfo.Widget.Get(); if (!TestNotNull(TEXT("Header content created"), HeaderContent)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestTrue(TEXT("Replace succeeded"), bResult); TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host"))); UPanelWidget* Outer = Cast<UPanelWidget>(OuterInfo.Widget); if (TestNotNull(TEXT("Outer still in tree"), Outer)) { TestEqual(TEXT("Outer has one child"), Outer->GetChildrenCount(), 1); if (Outer->GetChildrenCount() > 0) { TestTrue(TEXT("Header content is Outer's direct child"), Outer->GetChildAt(0) == HeaderContent); } } })
1784 Вызывает It("ExpandableArea as root: header content becomes the new root", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr); FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); UWidget* HeaderContent = HeaderInfo.Widget.Get(); if (!TestNotNull(TEXT("Header content created"), HeaderContent)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestTrue(TEXT("Replace succeeded"), bResult); TestTrue(TEXT("Header content is now the root"), BP->WidgetTree->RootWidget == HeaderContent); TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host"))); })
1801 Вызывает It("ExpandableArea as outer named-slot content: header content fills the outer slot", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo HostInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("OuterSlot"), UExpandableArea::StaticClass(), FName("Host")); if (!TestNotNull(TEXT("Host placed in outer slot"), HostInfo.Widget.Get())) return; FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); UWidget* HeaderContent = HeaderInfo.Widget.Get(); if (!TestNotNull(TEXT("Header content created"), HeaderContent)) return; bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestTrue(TEXT("Replace succeeded"), bResult); TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host"))); TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); bool bSlotPointsToHeaderContent = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("OuterSlot") && Entry.ContentWidget == HeaderContent; }); TestTrue(TEXT("Outer slot now contains the header content"), bSlotPointsToHeaderContent); })
1826 Вызывает It("Compiles cleanly after replace-with-named-slot", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr); FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), OuterInfo.Widget); UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestTrue(TEXT("Replace succeeded"), bResult); TestTrue(TEXT("BP compiles after replace"), UUMGToolSet::CompileWidgetBlueprint(BP)); })
1842 Вызывает It("Null WidgetBlueprint rejected", [this]() { FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr); UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(nullptr, HostInfo.Widget, FName("Header")); TestFalse(TEXT("Null WidgetBlueprint rejected"), bResult); })
1851 Вызывает It("Null WidgetToReplace rejected", [this]() { bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, nullptr, FName("Header")); TestFalse(TEXT("Null WidgetToReplace rejected"), bResult); })
1857 Вызывает It("None NamedSlot rejected", [this]() { FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr); UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent")); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, NAME_None); TestFalse(TEXT("None NamedSlot rejected"), bResult); })
1866 Вызывает It("Widget not in tree rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; UExpandableArea* Detached = NewObject<UExpandableArea>(BP->WidgetTree, UExpandableArea::StaticClass(), TEXT("Detached")); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, Detached, FName("Header")); TestFalse(TEXT("Detached widget rejected"), bResult); })
1875 Вызывает It("Widget that does not implement INamedSlotInterface rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Plain"), nullptr); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, TextInfo.Widget, FName("Header")); TestFalse(TEXT("Non-named-slot host rejected"), bResult); })
1884 Вызывает It("Empty named slot rejected", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestFalse(TEXT("Empty slot rejected"), bResult); })
1893 Вызывает It("Validation failure leaves tree unchanged", [this]() { if (!TestNotNull(TEXT("BP"), BP)) return; FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr); bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header")); TestFalse(TEXT("Rejected (empty slot)"), bResult); TestNotNull(TEXT("Host still in tree"), BP->WidgetTree->FindWidget(FName("Host"))); TestTrue(TEXT("Host still root"), BP->WidgetTree->RootWidget == HostInfo.Widget); })
```

<a id="sym-335660"></a>

## END_DEFINE_SPEC::__anon885ce3939102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1741 · function

```
END_DEFINE_SPEC::__anon885ce3939102()
```

Лямбда AST · строки 1741–1747

```
1740 Захват лямбды — [this]
1742 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1743 Объявляет — FString BPName = FString::Printf(TEXT("WBP_RepNamedSlot_%d"), TestCounter++);
1744 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335661"></a>

## END_DEFINE_SPEC::__anon885ce3939202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1750 · function

```
END_DEFINE_SPEC::__anon885ce3939202()
```

Лямбда AST · строки 1750–1753

```
1749 Захват лямбды — [this]
1751 Записывает в BP значение nullptr
1752 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335662"></a>

## END_DEFINE_SPEC::__anon885ce3939302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1758 · function

```
END_DEFINE_SPEC::__anon885ce3939302()
```

Лямбда AST · строки 1758–1782

```
1757 Захват лямбды — [this]
1759 Если (!TestNotNull(TEXT("BP"), BP))
1759   Завершает вызов без значения
1761 Объявляет — FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr);
1762 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), OuterInfo.Widget);
1763 Объявляет — FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"));
1765 Объявляет — UWidget* HeaderContent = HeaderInfo.Widget.Get();
1766 Если (!TestNotNull(TEXT("Header content created"), HeaderContent))
1766   Завершает вызов без значения
1768 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1769 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1771 Вызывает TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host")))
1773 Объявляет — UPanelWidget* Outer = Cast<UPanelWidget>(OuterInfo.Widget);
1774 Если (TestNotNull(TEXT("Outer still in tree"), Outer))
1776   Вызывает TestEqual(TEXT("Outer has one child"), Outer->GetChildrenCount(), 1)
1777   Если (Outer->GetChildrenCount() > 0)
1779     Вызывает TestTrue(TEXT("Header content is Outer's direct child"), Outer->GetChildAt(0) == HeaderContent)
```

<a id="sym-335663"></a>

## END_DEFINE_SPEC::__anon885ce3939402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1785 · function

```
END_DEFINE_SPEC::__anon885ce3939402()
```

Лямбда AST · строки 1785–1799

```
1784 Захват лямбды — [this]
1786 Если (!TestNotNull(TEXT("BP"), BP))
1786   Завершает вызов без значения
1788 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr);
1789 Объявляет — FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"));
1791 Объявляет — UWidget* HeaderContent = HeaderInfo.Widget.Get();
1792 Если (!TestNotNull(TEXT("Header content created"), HeaderContent))
1792   Завершает вызов без значения
1794 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1795 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1797 Вызывает TestTrue(TEXT("Header content is now the root"), BP->WidgetTree->RootWidget == HeaderContent)
1798 Вызывает TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host")))
```

<a id="sym-335664"></a>

## END_DEFINE_SPEC::__anon885ce3939502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1802 · function

```
END_DEFINE_SPEC::__anon885ce3939502()
```

Лямбда AST · строки 1802–1824

```
1801 Захват лямбды — [this]
1803 Если (!TestNotNull(TEXT("BP"), BP))
1803   Завершает вызов без значения
1805 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("OuterSlot"), UExpandableArea::StaticClass(), FName("Host"));
1807 Если (!TestNotNull(TEXT("Host placed in outer slot"), HostInfo.Widget.Get()))
1807   Завершает вызов без значения
1809 Объявляет — FUMGWidgetInfo HeaderInfo = UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"));
1810 Объявляет — UWidget* HeaderContent = HeaderInfo.Widget.Get();
1811 Если (!TestNotNull(TEXT("Header content created"), HeaderContent))
1811   Завершает вызов без значения
1813 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1814 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1816 Вызывает TestNull(TEXT("Host removed from tree"), BP->WidgetTree->FindWidget(FName("Host")))
1818 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
1819 Объявляет — bool bSlotPointsToHeaderContent = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("OuterSlot") && Entry.ContentWidget == HeaderContent; });
1823 Вызывает TestTrue(TEXT("Outer slot now contains the header content"), bSlotPointsToHeaderContent)
```

<a id="sym-335665"></a>

## END_DEFINE_SPEC::__anon885ce3939502::__anon885ce3939602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1820 · function

```
END_DEFINE_SPEC::__anon885ce3939502::__anon885ce3939602(const FUMGNamedSlotEntry& Entry)
```

Лямбда AST · строки 1820–1822

```
1819 Захват лямбды — [&]
1821 Возвращает Entry.SlotName == FName("OuterSlot") && Entry.ContentWidget == HeaderContent
```

<a id="sym-335666"></a>

## END_DEFINE_SPEC::__anon885ce3939702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1827 · function

```
END_DEFINE_SPEC::__anon885ce3939702()
```

Лямбда AST · строки 1827–1838

```
1826 Захват лямбды — [this]
1828 Если (!TestNotNull(TEXT("BP"), BP))
1828   Завершает вызов без значения
1830 Объявляет — FUMGWidgetInfo OuterInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Outer"), nullptr);
1831 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), OuterInfo.Widget);
1832 Вызывает UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"))
1834 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1835 Вызывает TestTrue(TEXT("Replace succeeded"), bResult)
1837 Вызывает TestTrue(TEXT("BP compiles after replace"), UUMGToolSet::CompileWidgetBlueprint(BP))
```

<a id="sym-335667"></a>

## END_DEFINE_SPEC::__anon885ce3939802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1843 · function

```
END_DEFINE_SPEC::__anon885ce3939802()
```

Лямбда AST · строки 1843–1849

```
1842 Захват лямбды — [this]
1844 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr);
1845 Вызывает UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"))
1847 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(nullptr, HostInfo.Widget, FName("Header"));
1848 Вызывает TestFalse(TEXT("Null WidgetBlueprint rejected"), bResult)
```

<a id="sym-335668"></a>

## END_DEFINE_SPEC::__anon885ce3939902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1852 · function

```
END_DEFINE_SPEC::__anon885ce3939902()
```

Лямбда AST · строки 1852–1855

```
1851 Захват лямбды — [this]
1853 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, nullptr, FName("Header"));
1854 Вызывает TestFalse(TEXT("Null WidgetToReplace rejected"), bResult)
```

<a id="sym-335669"></a>

## END_DEFINE_SPEC::__anon885ce3939a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1858 · function

```
END_DEFINE_SPEC::__anon885ce3939a02()
```

Лямбда AST · строки 1858–1864

```
1857 Захват лямбды — [this]
1859 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr);
1860 Вызывает UUMGToolSet::SetNamedSlotContent(BP, HostInfo.Widget, FName("Header"), UTextBlock::StaticClass(), FName("HeaderContent"))
1862 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, NAME_None);
1863 Вызывает TestFalse(TEXT("None NamedSlot rejected"), bResult)
```

<a id="sym-335670"></a>

## END_DEFINE_SPEC::__anon885ce3939b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1867 · function

```
END_DEFINE_SPEC::__anon885ce3939b02()
```

Лямбда AST · строки 1867–1873

```
1866 Захват лямбды — [this]
1868 Если (!TestNotNull(TEXT("BP"), BP))
1868   Завершает вызов без значения
1870 Объявляет — UExpandableArea* Detached = NewObject<UExpandableArea>(BP->WidgetTree, UExpandableArea::StaticClass(), TEXT("Detached"));
1871 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, Detached, FName("Header"));
1872 Вызывает TestFalse(TEXT("Detached widget rejected"), bResult)
```

<a id="sym-335671"></a>

## END_DEFINE_SPEC::__anon885ce3939c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1876 · function

```
END_DEFINE_SPEC::__anon885ce3939c02()
```

Лямбда AST · строки 1876–1882

```
1875 Захват лямбды — [this]
1877 Если (!TestNotNull(TEXT("BP"), BP))
1877   Завершает вызов без значения
1879 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Plain"), nullptr);
1880 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, TextInfo.Widget, FName("Header"));
1881 Вызывает TestFalse(TEXT("Non-named-slot host rejected"), bResult)
```

<a id="sym-335672"></a>

## END_DEFINE_SPEC::__anon885ce3939d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1885 · function

```
END_DEFINE_SPEC::__anon885ce3939d02()
```

Лямбда AST · строки 1885–1891

```
1884 Захват лямбды — [this]
1886 Если (!TestNotNull(TEXT("BP"), BP))
1886   Завершает вызов без значения
1888 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr);
1889 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1890 Вызывает TestFalse(TEXT("Empty slot rejected"), bResult)
```

<a id="sym-335673"></a>

## END_DEFINE_SPEC::__anon885ce3939e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1894 · function

```
END_DEFINE_SPEC::__anon885ce3939e02()
```

Лямбда AST · строки 1894–1904

```
1893 Захват лямбды — [this]
1895 Если (!TestNotNull(TEXT("BP"), BP))
1895   Завершает вызов без значения
1897 Объявляет — FUMGWidgetInfo HostInfo = UUMGToolSet::AddWidget(BP, UExpandableArea::StaticClass(), TEXT("Host"), nullptr);
1899 Объявляет — bool bResult = UUMGToolSet::ReplaceWidgetWithNamedSlot(BP, HostInfo.Widget, FName("Header"));
1900 Вызывает TestFalse(TEXT("Rejected (empty slot)"), bResult)
1902 Вызывает TestNotNull(TEXT("Host still in tree"), BP->WidgetTree->FindWidget(FName("Host")))
1903 Вызывает TestTrue(TEXT("Host still root"), BP->WidgetTree->RootWidget == HostInfo.Widget)
```

<a id="sym-335674"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1915 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_WrapWidgets)
```

Границы Ctags · строки 1915–2260

```
1919 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); FString BPName = FString::Printf(TEXT("WBP_Wrap_%d"), TestCounter++); BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); })
1928 Вызывает AfterEach([this]() { BP = nullptr; UMGToolSetTest::UnregisterTestMountPoint(); })
1936 Вызывает It("Single widget under a panel is wrapped and becomes child of the wrapper", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass()); TestEqual(TEXT("One wrapper returned"), Result.Num(), 1); if (Result.Num() != 1) return; UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get()); TestNotNull(TEXT("Wrapper is valid panel"), Wrapper); TestTrue(TEXT("Wrapper is HorizontalBox"), Wrapper && Wrapper->IsA<UHorizontalBox>()); if (Wrapper) { TestEqual(TEXT("Wrapper has one child"), Wrapper->GetChildrenCount(), 1); if (Wrapper->GetChildrenCount() > 0) { TestEqual(TEXT("TextBlock is child of wrapper"), Wrapper->GetChildAt(0), TextInfo.Widget.Get()); } } UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get()); if (VBox) { TestEqual(TEXT("VBox has one child (the wrapper)"), VBox->GetChildrenCount(), 1); TestTrue(TEXT("VBox child is the wrapper"), VBox->GetChildAt(0) == Result[0].Widget.Get()); } })
1968 Вызывает It("Root widget is wrapped and wrapper becomes the new root", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Root"), nullptr); TestEqual(TEXT("TextBlock is initial root"), BP->WidgetTree->RootWidget.Get(), TextInfo.Widget.Get()); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass()); TestEqual(TEXT("One wrapper returned"), Result.Num(), 1); if (Result.Num() != 1) return; UWidget* Wrapper = Result[0].Widget.Get(); TestTrue(TEXT("Wrapper is VerticalBox"), Wrapper && Wrapper->IsA<UVerticalBox>()); TestEqual(TEXT("Wrapper is new root"), BP->WidgetTree->RootWidget.Get(), Wrapper); UPanelWidget* WrapperPanel = Cast<UPanelWidget>(Wrapper); if (WrapperPanel) { TestEqual(TEXT("Wrapper has one child"), WrapperPanel->GetChildrenCount(), 1); if (WrapperPanel->GetChildrenCount() > 0) { TestEqual(TEXT("TextBlock is child of wrapper"), WrapperPanel->GetChildAt(0), TextInfo.Widget.Get()); } } })
1994 Вызывает It("Returned FUMGWidgetInfo has correct class and non-null widget", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("W"), nullptr); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass()); TestEqual(TEXT("One result"), Result.Num(), 1); if (Result.Num() != 1) return; TestNotNull(TEXT("Result widget non-null"), Result[0].Widget.Get()); TestTrue(TEXT("Wrapper is Overlay"), Result[0].Widget && Result[0].Widget->IsA<UOverlay>()); })
2008 Вызывает It("Wrapper GUID is registered in the blueprint", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("GuidText"), nullptr); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass()); TestEqual(TEXT("One wrapper"), Result.Num(), 1); if (Result.Num() == 1 && Result[0].Widget) { TestTrue(TEXT("Wrapper GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Result[0].Widget->GetFName())); } })
2023 Вызывает It("Wrapper takes the wrapped widget's original slot position in the parent", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), VBoxInfo.Widget); FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("B"), VBoxInfo.Widget); FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), VBoxInfo.Widget); // Wrap B which is at index 1 — wrapper should land at index 1 TArray<UWidget*> Widgets = { B.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass()); TestEqual(TEXT("One wrapper"), Result.Num(), 1); UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get()); if (VBox && Result.Num() == 1) { TestEqual(TEXT("VBox still has 3 children"), VBox->GetChildrenCount(), 3); TestEqual(TEXT("Index 0 is A"), VBox->GetChildAt(0)->GetFName(), A.WidgetName); TestTrue(TEXT("Index 1 is the wrapper"), VBox->GetChildAt(1) == Result[0].Widget.Get()); TestEqual(TEXT("Index 2 is C"), VBox->GetChildAt(2)->GetFName(), C.WidgetName); } })
2045 Вызывает It("Multiple siblings under the same parent are placed in one wrapper", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), VBoxInfo.Widget); FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("B"), VBoxInfo.Widget); FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), VBoxInfo.Widget); // Wrap B and C — one wrapper for both TArray<UWidget*> Widgets = { B.Widget.Get(), C.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass()); TestEqual(TEXT("One wrapper for siblings"), Result.Num(), 1); if (Result.Num() != 1) return; UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get()); TestNotNull(TEXT("Wrapper is panel"), Wrapper); if (Wrapper) { TestEqual(TEXT("Wrapper holds both wrapped widgets"), Wrapper->GetChildrenCount(), 2); } // VBox should now contain A and the wrapper (2 children) UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get()); if (VBox) { TestEqual(TEXT("VBox has 2 children after wrap"), VBox->GetChildrenCount(), 2); // A must still be directly in VBox bool bAInVBox = false; for (int32 i = 0; i < VBox->GetChildrenCount(); ++i) { if (VBox->GetChildAt(i)->GetFName() == A.WidgetName) { bAInVBox = true; } } TestTrue(TEXT("A is still directly in VBox"), bAInVBox); } })
2081 Вызывает It("Child of a selected parent is filtered out and not double-wrapped", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo Parent = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Parent"), VBoxInfo.Widget); FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), Parent.Widget); // Selecting both parent and its child — child should be silently filtered TArray<UWidget*> Widgets = { Parent.Widget.Get(), Child.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass()); TestEqual(TEXT("Only one wrapper (child filtered)"), Result.Num(), 1); if (Result.Num() != 1) return; UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get()); if (Wrapper) { // Wrapper holds the HBox (the selected parent); Child is still inside the HBox TestEqual(TEXT("Wrapper holds original parent"), Wrapper->GetChildrenCount(), 1); if (Wrapper->GetChildrenCount() > 0) { TestEqual(TEXT("Wrapper's child is HBox"), Wrapper->GetChildAt(0)->GetFName(), Parent.WidgetName); } } UPanelWidget* HBox = Cast<UPanelWidget>(Parent.Widget.Get()); if (HBox) { TestEqual(TEXT("Child still inside original HBox"), HBox->GetChildrenCount(), 1); if (HBox->GetChildrenCount() > 0) { TestEqual(TEXT("Child name unchanged"), HBox->GetChildAt(0)->GetFName(), Child.WidgetName); } } })
2116 Вызывает It("Widgets from different parents produce one wrapper per parent", [this]() { FUMGWidgetInfo Root = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Root"), nullptr); FUMGWidgetInfo Panel1 = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Panel1"), Root.Widget); FUMGWidgetInfo Panel2 = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Panel2"), Root.Widget); FUMGWidgetInfo Child1 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child1"), Panel1.Widget); FUMGWidgetInfo Child2 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child2"), Panel2.Widget); TArray<UWidget*> Widgets = { Child1.Widget.Get(), Child2.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass()); TestEqual(TEXT("Two wrappers (one per parent)"), Result.Num(), 2); UPanelWidget* P1 = Cast<UPanelWidget>(Panel1.Widget.Get()); UPanelWidget* P2 = Cast<UPanelWidget>(Panel2.Widget.Get()); if (P1 && P2) { TestEqual(TEXT("Panel1 has exactly one child"), P1->GetChildrenCount(), 1); TestEqual(TEXT("Panel2 has exactly one child"), P2->GetChildrenCount(), 1); TestTrue(TEXT("Panel1 child is Overlay"), P1->GetChildAt(0) && P1->GetChildAt(0)->IsA<UOverlay>()); TestTrue(TEXT("Panel2 child is Overlay"), P2->GetChildAt(0) && P2->GetChildAt(0)->IsA<UOverlay>()); } })
2140 Вызывает It("Blueprint compiles cleanly after wrapping", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass()); bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Compiles after wrap"), bCompiled); })
2152 Вызывает It("Named slot content is wrapped in place and slot binding transfers to wrapper", [this]() { FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UTextBlock::StaticClass(), FName("SlotText")); TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get()); TArray<UWidget*> Widgets = { SlotInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass()); TestEqual(TEXT("One wrapper created for named slot"), Result.Num(), 1); if (Result.Num() != 1) return; UWidget* Wrapper = Result[0].Widget.Get(); TestTrue(TEXT("Wrapper is VerticalBox"), Wrapper && Wrapper->IsA<UVerticalBox>()); // The named slot must now point to the wrapper, not the original TextBlock TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP); bool bSlotPointsToWrapper = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("TestSlot") && Entry.ContentWidget == Wrapper; }); TestTrue(TEXT("Named slot now contains the wrapper"), bSlotPointsToWrapper); // Original TextBlock should be a child of the wrapper UPanelWidget* WrapperPanel = Cast<UPanelWidget>(Wrapper); if (WrapperPanel) { TestEqual(TEXT("Wrapper holds the original slot content"), WrapperPanel->GetChildrenCount(), 1); if (WrapperPanel->GetChildrenCount() > 0) { TestEqual(TEXT("SlotText is child of wrapper"), WrapperPanel->GetChildAt(0)->GetFName(), SlotInfo.WidgetName); } } })
2189 Вызывает It("Null WidgetBlueprint returns empty array", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(nullptr, Widgets, UVerticalBox::StaticClass()); TestEqual(TEXT("Empty result on null BP"), Result.Num(), 0); })
2197 Вызывает It("Null WrapperClass returns empty array", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, nullptr); TestEqual(TEXT("Empty result on null class"), Result.Num(), 0); })
2205 Вызывает It("Empty widgets array returns empty array", [this]() { TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, TArray<UWidget*>{}, UVerticalBox::StaticClass()); TestEqual(TEXT("Empty result on empty array"), Result.Num(), 0); })
2213 Вызывает It("Widget removed from tree is skipped without crash", [this]() { FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ToRemove"), nullptr); UWidget* RemovedWidget = TextInfo.Widget.Get(); // Remove the widget from the tree — it has no parent, no named slot host, and is no longer root UUMGToolSet::RemoveWidget(BP, RemovedWidget); TArray<UWidget*> Widgets = { RemovedWidget }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass()); TestEqual(TEXT("Detached widget skipped, no wrapper created"), Result.Num(), 0); })
2226 Вызывает It("Single wrapped widget is visible in GetWidgets under the wrapper", [this]() { FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr); FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget); TArray<UWidget*> Widgets = { TextInfo.Widget.Get() }; TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass()); TestEqual(TEXT("One wrapper"), Result.Num(), 1); FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP); // Tree should have: VBox, HBox (wrapper), TextBlock — 3 widgets total TestEqual(TEXT("Tree has 3 widgets after wrap"), TreeInfo.Widgets.Num(), 3); // Verify parent pointers in tree reflect new hierarchy: VBox → HBox → TextBlock const FUMGWidgetInfo* HBoxEntry = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& W) { return Result.Num() > 0 && W.Widget == Result[0].Widget; }); const FUMGWidgetInfo* TextEntry = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& W) { return W.WidgetName == TextInfo.WidgetName; }); TestNotNull(TEXT("HBox entry found in GetWidgets"), HBoxEntry); TestNotNull(TEXT("TextBlock entry found in GetWidgets"), TextEntry); if (HBoxEntry) { TestTrue(TEXT("HBox parent is VBox"), HBoxEntry->Parent == VBoxInfo.Widget); } if (TextEntry) { TestTrue(TEXT("TextBlock parent is HBox wrapper"), Result.Num() > 0 && TextEntry->Parent == Result[0].Widget); } })
```

<a id="sym-335675"></a>

## END_DEFINE_SPEC::__anon885ce3939f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1920 · function

```
END_DEFINE_SPEC::__anon885ce3939f02()
```

Лямбда AST · строки 1920–1926

```
1919 Захват лямбды — [this]
1921 Вызывает UMGToolSetTest::RegisterTestMountPoint()
1922 Объявляет — FString BPName = FString::Printf(TEXT("WBP_Wrap_%d"), TestCounter++);
1923 Записывает в BP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
```

<a id="sym-335676"></a>

## END_DEFINE_SPEC::__anon885ce393a002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1929 · function

```
END_DEFINE_SPEC::__anon885ce393a002()
```

Лямбда AST · строки 1929–1932

```
1928 Захват лямбды — [this]
1930 Записывает в BP значение nullptr
1931 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335677"></a>

## END_DEFINE_SPEC::__anon885ce393a102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1937 · function

```
END_DEFINE_SPEC::__anon885ce393a102()
```

Лямбда AST · строки 1937–1966

```
1936 Захват лямбды — [this]
1938 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
1939 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget);
1941 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
1942 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass());
1944 Вызывает TestEqual(TEXT("One wrapper returned"), Result.Num(), 1)
1945 Если (Result.Num() != 1)
1945   Завершает вызов без значения
1947 Объявляет — UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get());
1948 Вызывает TestNotNull(TEXT("Wrapper is valid panel"), Wrapper)
1949 Вызывает TestTrue(TEXT("Wrapper is HorizontalBox"), Wrapper && Wrapper->IsA<UHorizontalBox>())
1951 Если (Wrapper)
1953   Вызывает TestEqual(TEXT("Wrapper has one child"), Wrapper->GetChildrenCount(), 1)
1954   Если (Wrapper->GetChildrenCount() > 0)
1956     Вызывает TestEqual(TEXT("TextBlock is child of wrapper"), Wrapper->GetChildAt(0), TextInfo.Widget.Get())
1960 Объявляет — UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get());
1961 Если (VBox)
1963   Вызывает TestEqual(TEXT("VBox has one child (the wrapper)"), VBox->GetChildrenCount(), 1)
1964   Вызывает TestTrue(TEXT("VBox child is the wrapper"), VBox->GetChildAt(0) == Result[0].Widget.Get())
```

<a id="sym-335678"></a>

## END_DEFINE_SPEC::__anon885ce393a202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1969 · function

```
END_DEFINE_SPEC::__anon885ce393a202()
```

Лямбда AST · строки 1969–1992

```
1968 Захват лямбды — [this]
1970 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Root"), nullptr);
1971 Вызывает TestEqual(TEXT("TextBlock is initial root"), BP->WidgetTree->RootWidget.Get(), TextInfo.Widget.Get())
1973 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
1974 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass());
1976 Вызывает TestEqual(TEXT("One wrapper returned"), Result.Num(), 1)
1977 Если (Result.Num() != 1)
1977   Завершает вызов без значения
1979 Объявляет — UWidget* Wrapper = Result[0].Widget.Get();
1980 Вызывает TestTrue(TEXT("Wrapper is VerticalBox"), Wrapper && Wrapper->IsA<UVerticalBox>())
1981 Вызывает TestEqual(TEXT("Wrapper is new root"), BP->WidgetTree->RootWidget.Get(), Wrapper)
1983 Объявляет — UPanelWidget* WrapperPanel = Cast<UPanelWidget>(Wrapper);
1984 Если (WrapperPanel)
1986   Вызывает TestEqual(TEXT("Wrapper has one child"), WrapperPanel->GetChildrenCount(), 1)
1987   Если (WrapperPanel->GetChildrenCount() > 0)
1989     Вызывает TestEqual(TEXT("TextBlock is child of wrapper"), WrapperPanel->GetChildAt(0), TextInfo.Widget.Get())
```

<a id="sym-335679"></a>

## END_DEFINE_SPEC::__anon885ce393a302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 1995 · function

```
END_DEFINE_SPEC::__anon885ce393a302()
```

Лямбда AST · строки 1995–2006

```
1994 Захват лямбды — [this]
1996 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("W"), nullptr);
1998 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
1999 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass());
2001 Вызывает TestEqual(TEXT("One result"), Result.Num(), 1)
2002 Если (Result.Num() != 1)
2002   Завершает вызов без значения
2004 Вызывает TestNotNull(TEXT("Result widget non-null"), Result[0].Widget.Get())
2005 Вызывает TestTrue(TEXT("Wrapper is Overlay"), Result[0].Widget && Result[0].Widget->IsA<UOverlay>())
```

<a id="sym-335680"></a>

## END_DEFINE_SPEC::__anon885ce393a402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2009 · function

```
END_DEFINE_SPEC::__anon885ce393a402()
```

Лямбда AST · строки 2009–2021

```
2008 Захват лямбды — [this]
2010 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("GuidText"), nullptr);
2012 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
2013 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass());
2015 Вызывает TestEqual(TEXT("One wrapper"), Result.Num(), 1)
2016 Если (Result.Num() == 1 && Result[0].Widget)
2018   Вызывает TestTrue(TEXT("Wrapper GUID registered"), BP->WidgetVariableNameToGuidMap.Contains(Result[0].Widget->GetFName()))
```

<a id="sym-335681"></a>

## END_DEFINE_SPEC::__anon885ce393a502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2024 · function

```
END_DEFINE_SPEC::__anon885ce393a502()
```

Лямбда AST · строки 2024–2043

```
2023 Захват лямбды — [this]
2025 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
2026 Объявляет — FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), VBoxInfo.Widget);
2027 Объявляет — FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("B"), VBoxInfo.Widget);
2028 Объявляет — FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), VBoxInfo.Widget);
2031 Объявляет — TArray<UWidget*> Widgets = { B.Widget.Get() };
2032 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass());
2034 Вызывает TestEqual(TEXT("One wrapper"), Result.Num(), 1)
2035 Объявляет — UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get());
2036 Если (VBox && Result.Num() == 1)
2038   Вызывает TestEqual(TEXT("VBox still has 3 children"), VBox->GetChildrenCount(), 3)
2039   Вызывает TestEqual(TEXT("Index 0 is A"), VBox->GetChildAt(0)->GetFName(), A.WidgetName)
2040   Вызывает TestTrue(TEXT("Index 1 is the wrapper"), VBox->GetChildAt(1) == Result[0].Widget.Get())
2041   Вызывает TestEqual(TEXT("Index 2 is C"), VBox->GetChildAt(2)->GetFName(), C.WidgetName)
```

<a id="sym-335682"></a>

## END_DEFINE_SPEC::__anon885ce393a602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2046 · function

```
END_DEFINE_SPEC::__anon885ce393a602()
```

Лямбда AST · строки 2046–2079

```
2045 Захват лямбды — [this]
2047 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
2048 Объявляет — FUMGWidgetInfo A = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("A"), VBoxInfo.Widget);
2049 Объявляет — FUMGWidgetInfo B = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("B"), VBoxInfo.Widget);
2050 Объявляет — FUMGWidgetInfo C = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("C"), VBoxInfo.Widget);
2053 Объявляет — TArray<UWidget*> Widgets = { B.Widget.Get(), C.Widget.Get() };
2054 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass());
2056 Вызывает TestEqual(TEXT("One wrapper for siblings"), Result.Num(), 1)
2057 Если (Result.Num() != 1)
2057   Завершает вызов без значения
2059 Объявляет — UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get());
2060 Вызывает TestNotNull(TEXT("Wrapper is panel"), Wrapper)
2061 Если (Wrapper)
2063   Вызывает TestEqual(TEXT("Wrapper holds both wrapped widgets"), Wrapper->GetChildrenCount(), 2)
2067 Объявляет — UPanelWidget* VBox = Cast<UPanelWidget>(VBoxInfo.Widget.Get());
2068 Если (VBox)
2070   Вызывает TestEqual(TEXT("VBox has 2 children after wrap"), VBox->GetChildrenCount(), 2)
2072   Объявляет — bool bAInVBox = false;
2073   Цикл — for (int32 i = 0; i < VBox->GetChildrenCount(); ++i)
2075     Если (VBox->GetChildAt(i)->GetFName() == A.WidgetName)
2075       Записывает в bAInVBox значение true
2077   Вызывает TestTrue(TEXT("A is still directly in VBox"), bAInVBox)
```

<a id="sym-335683"></a>

## END_DEFINE_SPEC::__anon885ce393a702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2082 · function

```
END_DEFINE_SPEC::__anon885ce393a702()
```

Лямбда AST · строки 2082–2114

```
2081 Захват лямбды — [this]
2083 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
2084 Объявляет — FUMGWidgetInfo Parent = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Parent"), VBoxInfo.Widget);
2085 Объявляет — FUMGWidgetInfo Child = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child"), Parent.Widget);
2088 Объявляет — TArray<UWidget*> Widgets = { Parent.Widget.Get(), Child.Widget.Get() };
2089 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass());
2091 Вызывает TestEqual(TEXT("Only one wrapper (child filtered)"), Result.Num(), 1)
2092 Если (Result.Num() != 1)
2092   Завершает вызов без значения
2094 Объявляет — UPanelWidget* Wrapper = Cast<UPanelWidget>(Result[0].Widget.Get());
2095 Если (Wrapper)
2098   Вызывает TestEqual(TEXT("Wrapper holds original parent"), Wrapper->GetChildrenCount(), 1)
2099   Если (Wrapper->GetChildrenCount() > 0)
2101     Вызывает TestEqual(TEXT("Wrapper's child is HBox"), Wrapper->GetChildAt(0)->GetFName(), Parent.WidgetName)
2105 Объявляет — UPanelWidget* HBox = Cast<UPanelWidget>(Parent.Widget.Get());
2106 Если (HBox)
2108   Вызывает TestEqual(TEXT("Child still inside original HBox"), HBox->GetChildrenCount(), 1)
2109   Если (HBox->GetChildrenCount() > 0)
2111     Вызывает TestEqual(TEXT("Child name unchanged"), HBox->GetChildAt(0)->GetFName(), Child.WidgetName)
```

<a id="sym-335684"></a>

## END_DEFINE_SPEC::__anon885ce393a802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2117 · function

```
END_DEFINE_SPEC::__anon885ce393a802()
```

Лямбда AST · строки 2117–2138

```
2116 Захват лямбды — [this]
2118 Объявляет — FUMGWidgetInfo Root = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("Root"), nullptr);
2119 Объявляет — FUMGWidgetInfo Panel1 = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Panel1"), Root.Widget);
2120 Объявляет — FUMGWidgetInfo Panel2 = UUMGToolSet::AddWidget(BP, UHorizontalBox::StaticClass(), TEXT("Panel2"), Root.Widget);
2121 Объявляет — FUMGWidgetInfo Child1 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child1"), Panel1.Widget);
2122 Объявляет — FUMGWidgetInfo Child2 = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Child2"), Panel2.Widget);
2124 Объявляет — TArray<UWidget*> Widgets = { Child1.Widget.Get(), Child2.Widget.Get() };
2125 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UOverlay::StaticClass());
2127 Вызывает TestEqual(TEXT("Two wrappers (one per parent)"), Result.Num(), 2)
2129 Объявляет — UPanelWidget* P1 = Cast<UPanelWidget>(Panel1.Widget.Get());
2130 Объявляет — UPanelWidget* P2 = Cast<UPanelWidget>(Panel2.Widget.Get());
2131 Если (P1 && P2)
2133   Вызывает TestEqual(TEXT("Panel1 has exactly one child"), P1->GetChildrenCount(), 1)
2134   Вызывает TestEqual(TEXT("Panel2 has exactly one child"), P2->GetChildrenCount(), 1)
2135   Вызывает TestTrue(TEXT("Panel1 child is Overlay"), P1->GetChildAt(0) && P1->GetChildAt(0)->IsA<UOverlay>())
2136   Вызывает TestTrue(TEXT("Panel2 child is Overlay"), P2->GetChildAt(0) && P2->GetChildAt(0)->IsA<UOverlay>())
```

<a id="sym-335685"></a>

## END_DEFINE_SPEC::__anon885ce393a902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2141 · function

```
END_DEFINE_SPEC::__anon885ce393a902()
```

Лямбда AST · строки 2141–2150

```
2140 Захват лямбды — [this]
2142 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
2143 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget);
2145 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
2146 Вызывает UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass())
2148 Объявляет — bool bCompiled = UUMGToolSet::CompileWidgetBlueprint(BP);
2149 Вызывает TestTrue(TEXT("Compiles after wrap"), bCompiled)
```

<a id="sym-335686"></a>

## END_DEFINE_SPEC::__anon885ce393aa02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2153 · function

```
END_DEFINE_SPEC::__anon885ce393aa02()
```

Лямбда AST · строки 2153–2185

```
2152 Захват лямбды — [this]
2154 Объявляет — FUMGWidgetInfo SlotInfo = UUMGToolSet::SetNamedSlotContent( BP, nullptr, FName("TestSlot"), UTextBlock::StaticClass(), FName("SlotText"));
2156 Вызывает TestNotNull(TEXT("Slot content created"), SlotInfo.Widget.Get())
2158 Объявляет — TArray<UWidget*> Widgets = { SlotInfo.Widget.Get() };
2159 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass());
2161 Вызывает TestEqual(TEXT("One wrapper created for named slot"), Result.Num(), 1)
2162 Если (Result.Num() != 1)
2162   Завершает вызов без значения
2164 Объявляет — UWidget* Wrapper = Result[0].Widget.Get();
2165 Вызывает TestTrue(TEXT("Wrapper is VerticalBox"), Wrapper && Wrapper->IsA<UVerticalBox>())
2168 Объявляет — TArray<FUMGNamedSlotEntry> Slots = UUMGToolSet::GetNamedSlots(BP);
2169 Объявляет — bool bSlotPointsToWrapper = Slots.ContainsByPredicate([&](const FUMGNamedSlotEntry& Entry) { return Entry.SlotName == FName("TestSlot") && Entry.ContentWidget == Wrapper; });
2173 Вызывает TestTrue(TEXT("Named slot now contains the wrapper"), bSlotPointsToWrapper)
2176 Объявляет — UPanelWidget* WrapperPanel = Cast<UPanelWidget>(Wrapper);
2177 Если (WrapperPanel)
2179   Вызывает TestEqual(TEXT("Wrapper holds the original slot content"), WrapperPanel->GetChildrenCount(), 1)
2180   Если (WrapperPanel->GetChildrenCount() > 0)
2182     Вызывает TestEqual(TEXT("SlotText is child of wrapper"), WrapperPanel->GetChildAt(0)->GetFName(), SlotInfo.WidgetName)
```

<a id="sym-335687"></a>

## END_DEFINE_SPEC::__anon885ce393aa02::__anon885ce393ab02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2170 · function

```
END_DEFINE_SPEC::__anon885ce393aa02::__anon885ce393ab02(const FUMGNamedSlotEntry& Entry)
```

Лямбда AST · строки 2170–2172

```
2169 Захват лямбды — [&]
2171 Возвращает Entry.SlotName == FName("TestSlot") && Entry.ContentWidget == Wrapper
```

<a id="sym-335688"></a>

## END_DEFINE_SPEC::__anon885ce393ac02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2190 · function

```
END_DEFINE_SPEC::__anon885ce393ac02()
```

Лямбда AST · строки 2190–2195

```
2189 Захват лямбды — [this]
2191 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr);
2192 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
2193 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(nullptr, Widgets, UVerticalBox::StaticClass());
2194 Вызывает TestEqual(TEXT("Empty result on null BP"), Result.Num(), 0)
```

<a id="sym-335689"></a>

## END_DEFINE_SPEC::__anon885ce393ad02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2198 · function

```
END_DEFINE_SPEC::__anon885ce393ad02()
```

Лямбда AST · строки 2198–2203

```
2197 Захват лямбды — [this]
2199 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("X"), nullptr);
2200 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
2201 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, nullptr);
2202 Вызывает TestEqual(TEXT("Empty result on null class"), Result.Num(), 0)
```

<a id="sym-335690"></a>

## END_DEFINE_SPEC::__anon885ce393ae02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2206 · function

```
END_DEFINE_SPEC::__anon885ce393ae02()
```

Лямбда AST · строки 2206–2209

```
2205 Захват лямбды — [this]
2207 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, TArray<UWidget*>{}, UVerticalBox::StaticClass());
2208 Вызывает TestEqual(TEXT("Empty result on empty array"), Result.Num(), 0)
```

<a id="sym-335691"></a>

## END_DEFINE_SPEC::__anon885ce393af02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2214 · function

```
END_DEFINE_SPEC::__anon885ce393af02()
```

Лямбда AST · строки 2214–2224

```
2213 Захват лямбды — [this]
2215 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("ToRemove"), nullptr);
2216 Объявляет — UWidget* RemovedWidget = TextInfo.Widget.Get();
2219 Вызывает UUMGToolSet::RemoveWidget(BP, RemovedWidget)
2221 Объявляет — TArray<UWidget*> Widgets = { RemovedWidget };
2222 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UVerticalBox::StaticClass());
2223 Вызывает TestEqual(TEXT("Detached widget skipped, no wrapper created"), Result.Num(), 0)
```

<a id="sym-335692"></a>

## END_DEFINE_SPEC::__anon885ce393b002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2227 · function

```
END_DEFINE_SPEC::__anon885ce393b002()
```

Лямбда AST · строки 2227–2259

```
2226 Захват лямбды — [this]
2228 Объявляет — FUMGWidgetInfo VBoxInfo = UUMGToolSet::AddWidget(BP, UVerticalBox::StaticClass(), TEXT("VBox"), nullptr);
2229 Объявляет — FUMGWidgetInfo TextInfo = UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("Text"), VBoxInfo.Widget);
2231 Объявляет — TArray<UWidget*> Widgets = { TextInfo.Widget.Get() };
2232 Объявляет — TArray<FUMGWidgetInfo> Result = UUMGToolSet::WrapWidgets(BP, Widgets, UHorizontalBox::StaticClass());
2233 Вызывает TestEqual(TEXT("One wrapper"), Result.Num(), 1)
2235 Объявляет — FUMGWidgetTreeInfo TreeInfo = UUMGToolSet::GetWidgets(BP);
2237 Вызывает TestEqual(TEXT("Tree has 3 widgets after wrap"), TreeInfo.Widgets.Num(), 3)
2240 Объявляет — const FUMGWidgetInfo* HBoxEntry = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& W) { return Result.Num() > 0 && W.Widget == Result[0].Widget; });
2244 Объявляет — const FUMGWidgetInfo* TextEntry = TreeInfo.Widgets.FindByPredicate([&](const FUMGWidgetInfo& W) { return W.WidgetName == TextInfo.WidgetName; });
2249 Вызывает TestNotNull(TEXT("HBox entry found in GetWidgets"), HBoxEntry)
2250 Вызывает TestNotNull(TEXT("TextBlock entry found in GetWidgets"), TextEntry)
2251 Если (HBoxEntry)
2253   Вызывает TestTrue(TEXT("HBox parent is VBox"), HBoxEntry->Parent == VBoxInfo.Widget)
2255 Если (TextEntry)
2257   Вызывает TestTrue(TEXT("TextBlock parent is HBox wrapper"), Result.Num() > 0 && TextEntry->Parent == Result[0].Widget)
```

<a id="sym-335693"></a>

## END_DEFINE_SPEC::__anon885ce393b002::__anon885ce393b102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2241 · function

```
END_DEFINE_SPEC::__anon885ce393b002::__anon885ce393b102(const FUMGWidgetInfo& W)
```

Лямбда AST · строки 2241–2243

```
2240 Захват лямбды — [&]
2242 Возвращает Result.Num() > 0 && W.Widget == Result[0].Widget
```

<a id="sym-335694"></a>

## END_DEFINE_SPEC::__anon885ce393b002::__anon885ce393b202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2245 · function

```
END_DEFINE_SPEC::__anon885ce393b002::__anon885ce393b202(const FUMGWidgetInfo& W)
```

Лямбда AST · строки 2245–2247

```
2244 Захват лямбды — [&]
2246 Возвращает W.WidgetName == TextInfo.WidgetName
```

<a id="sym-335695"></a>

## FUMGToolSetTest_Registration::RunTest

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2271 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUMGToolSetTest_Registration,"AI.Toolsets.UMGToolSet.Registration.ToolsetRegistered",UMGToolSetTest::Flags)bool FUMGToolSetTest_Registration::RunTest(const FString &)
```

AST · строки 2271–2276

```
2273 Объявляет — FString Schemas = UToolsetRegistry::GetAllToolsetJsonSchemas();
2274 Вызывает TestTrue(TEXT("UMGToolSet in registry"), Schemas.Contains(TEXT("UMGToolSet")))
2275 Возвращает true
```

<a id="sym-335696"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2285 · function

```
END_DEFINE_SPEC(FUMGToolSetTest_CompileErrors)
```

Границы Ctags с фрагментами · строки 2285–2398

```
2289 Вызывает It("CompileWidgetBlueprint returns false when BindWidget requirements are missing", [this]() { UMGToolSetTest::RegisterTestMountPoint(); ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }; // Use test parent class with mandatory BindWidget requirements UClass* TestParent = UUMGTestWidgetWithBindings::StaticClass(); // Expect BindWidget warnings (skeleton compile) and errors (full compile) in the log. // The skeleton compile runs with bIsNewlyCreated=true (warnings), then the full compile // runs with bIsNewlyCreated=false (errors). Both produce LogBlueprint output that the // automation framework would otherwise treat as test failures. AddExpectedErrorPlain(TEXT("A required widget binding"), EAutomationExpectedErrorFlags::Contains, 0); // Create BP with parent that has BindWidget, add only a root (not satisfying all requirements) FString BPName = FString::Printf(TEXT("WBP_CompileError_%d"), TestCounter++); UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(TestParent)); TestNotNull(TEXT("BP created"), BP); if (!BP) return; // Compile should fail because mandatory BindWidget properties aren't satisfied bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP); TestFalse(TEXT("Compile fails with missing BindWidgets"), bResult); // Verify BS_Error status is set TestTrue(TEXT("Blueprint status is BS_Error"), BP->Status == BS_Error); })
2319 Вызывает It("CompileWidgetBlueprint error message contains BindWidget property names", [this]() { UMGToolSetTest::RegisterTestMountPoint(); ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }; UClass* TestParent = UUMGTestWidgetWithBindings::StaticClass(); // Expect BindWidget warnings/errors from skeleton and full compile passes AddExpectedErrorPlain(TEXT("A required widget binding"), EAutomationExpectedErrorFlags::Contains, 0); FString BPName = FString::Printf(TEXT("WBP_CompileError_%d"), TestCounter++); UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(TestParent)); if (!BP) return; bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP); TestFalse(TEXT("Compile fails"), bResult); // The compiler results should contain BindWidget names like "RequiredText", // "RequiredImage", etc. We verify indirectly: if there are mandatory BindWidget // properties on the parent, compile must fail when they're not present. int32 MandatoryBindWidgetCount = 0; for (TFieldIterator<FObjectProperty> It(TestParent, EFieldIteratorFlags::IncludeSuper); It; ++It) { if (It->PropertyClass && It->PropertyClass->IsChildOf(UWidget::StaticClass()) && It->HasMetaData(TEXT("BindWidget")) && !It->HasMetaData(TEXT("BindWidgetOptional"))) { MandatoryBindWidgetCount++; } } UE_LOGF(LogTemp, Log, "[CompileErrors] %d mandatory BindWidget properties on %ls", MandatoryBindWidgetCount, *TestParent->GetName()); TestTrue(TEXT("Parent class has mandatory BindWidget properties"), MandatoryBindWidgetCount > 0); })
2356 Вызывает It("CompileWidgetBlueprint returns true for simple valid blueprint", [this]() { UMGToolSetTest::RegisterTestMountPoint(); ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }; FString BPName = FString::Printf(TEXT("WBP_CompileOk_%d"), TestCounter++); UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); TestNotNull(TEXT("BP created"), BP); if (!BP) return; UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("TestText"), nullptr); bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Simple BP compiles successfully"), bResult); })
2374 Вызывает It("CompileWidgetBlueprint returns true after second compile on valid BP", [this]() { UMGToolSetTest::RegisterTestMountPoint(); ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }; // Verify that clearing bIsNewlyCreated doesn't break normal compilation FString BPName = FString::Printf(TEXT("WBP_ReCompile_%d"), TestCounter++); UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass()); if (!BP) return; FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr); UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget); // First compile bool bFirst = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("First compile succeeds"), bFirst); // Add another widget and compile again UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("I1"), RootPanelWidget); bool bSecond = UUMGToolSet::CompileWidgetBlueprint(BP); TestTrue(TEXT("Second compile succeeds"), bSecond); })
```

<a id="sym-335697"></a>

## END_DEFINE_SPEC::__anon885ce393b302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2290 · function

```
END_DEFINE_SPEC::__anon885ce393b302()
```

Лямбда AST с фрагментами · строки 2290–2317

```
2289 Захват лямбды — [this]
2291 Вызывает UMGToolSetTest::RegisterTestMountPoint()
2292 Операция — ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }
2295 Объявляет — UClass* TestParent = UUMGTestWidgetWithBindings::StaticClass();
2301 Вызывает AddExpectedErrorPlain(TEXT("A required widget binding"), EAutomationExpectedErrorFlags::Contains, 0)
2304 Объявляет — FString BPName = FString::Printf(TEXT("WBP_CompileError_%d"), TestCounter++);
2305 Объявляет — UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(TestParent));
2308 Вызывает TestNotNull(TEXT("BP created"), BP)
2309 Если (!BP)
2309   Завершает вызов без значения
2312 Объявляет — bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP);
2313 Вызывает TestFalse(TEXT("Compile fails with missing BindWidgets"), bResult)
2316 Вызывает TestTrue(TEXT("Blueprint status is BS_Error"), BP->Status == BS_Error)
```

<a id="sym-335698"></a>

## END_DEFINE_SPEC::__anon885ce393b402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2320 · function

```
END_DEFINE_SPEC::__anon885ce393b402()
```

Лямбда AST с фрагментами · строки 2320–2354

```
2319 Захват лямбды — [this]
2321 Вызывает UMGToolSetTest::RegisterTestMountPoint()
2322 Операция — ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }
2324 Объявляет — UClass* TestParent = UUMGTestWidgetWithBindings::StaticClass();
2327 Вызывает AddExpectedErrorPlain(TEXT("A required widget binding"), EAutomationExpectedErrorFlags::Contains, 0)
2329 Объявляет — FString BPName = FString::Printf(TEXT("WBP_CompileError_%d"), TestCounter++);
2330 Объявляет — UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, TSubclassOf<UUserWidget>(TestParent));
2333 Если (!BP)
2333   Завершает вызов без значения
2335 Объявляет — bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP);
2336 Вызывает TestFalse(TEXT("Compile fails"), bResult)
2341 Объявляет — int32 MandatoryBindWidgetCount = 0;
2342 Цикл — for (TFieldIterator<FObjectProperty> It(TestParent, EFieldIteratorFlags::IncludeSuper); It; ++It)
2344   Если (It->PropertyClass && It->PropertyClass->IsChildOf(UWidget::StaticClass()) && It->HasMetaData(TEXT("BindWidget")) && !It->HasMetaData(TEXT("BindWidgetOptional")))
2348     Операция — MandatoryBindWidgetCount++
2351 Вызывает UE_LOGF(LogTemp, Log, "[CompileErrors] %d mandatory BindWidget properties on %ls", MandatoryBindWidgetCount, *TestParent->GetName())
2353 Вызывает TestTrue(TEXT("Parent class has mandatory BindWidget properties"), MandatoryBindWidgetCount > 0)
```

<a id="sym-335699"></a>

## END_DEFINE_SPEC::__anon885ce393b502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2357 · function

```
END_DEFINE_SPEC::__anon885ce393b502()
```

Лямбда AST с фрагментами · строки 2357–2372

```
2356 Захват лямбды — [this]
2358 Вызывает UMGToolSetTest::RegisterTestMountPoint()
2359 Операция — ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }
2361 Объявляет — FString BPName = FString::Printf(TEXT("WBP_CompileOk_%d"), TestCounter++);
2362 Объявляет — UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass());
2365 Вызывает TestNotNull(TEXT("BP created"), BP)
2366 Если (!BP)
2366   Завершает вызов без значения
2368 Вызывает UUMGToolSet::AddWidget(BP, UTextBlock::StaticClass(), TEXT("TestText"), nullptr)
2370 Объявляет — bool bResult = UUMGToolSet::CompileWidgetBlueprint(BP);
2371 Вызывает TestTrue(TEXT("Simple BP compiles successfully"), bResult)
```

<a id="sym-335700"></a>

## END_DEFINE_SPEC::__anon885ce393b602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTest.cpp, строка 2375 · function

```
END_DEFINE_SPEC::__anon885ce393b602()
```

Лямбда AST с фрагментами · строки 2375–2397

```
2374 Захват лямбды — [this]
2376 Вызывает UMGToolSetTest::RegisterTestMountPoint()
2377 Операция — ON_SCOPE_EXIT { UMGToolSetTest::UnregisterTestMountPoint(); }
2380 Объявляет — FString BPName = FString::Printf(TEXT("WBP_ReCompile_%d"), TestCounter++);
2381 Объявляет — UWidgetBlueprint* BP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass());
2384 Если (!BP)
2384   Завершает вызов без значения
2386 Объявляет — FUMGWidgetInfo RootPanel = UUMGToolSet::AddWidget(BP, UCanvasPanel::StaticClass(), TEXT("RootPanel"), nullptr);
2387 Объявляет — UPanelWidget* RootPanelWidget = Cast<UPanelWidget>(RootPanel.Widget);
2390 Объявляет — bool bFirst = UUMGToolSet::CompileWidgetBlueprint(BP);
2391 Вызывает TestTrue(TEXT("First compile succeeds"), bFirst)
2394 Вызывает UUMGToolSet::AddWidget(BP, UImage::StaticClass(), TEXT("I1"), RootPanelWidget)
2395 Объявляет — bool bSecond = UUMGToolSet::CompileWidgetBlueprint(BP);
2396 Вызывает TestTrue(TEXT("Second compile succeeds"), bSecond)
```

<a id="sym-335701"></a>

## UMGToolSetTest::RegisterTestMountPoint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTestFlags.h, строка 23 · function

```
void UMGToolSetTest::RegisterTestMountPoint()
```

AST · строки 23–26

```
25 Вызывает FPackageName::RegisterMountPoint(*TestMountPoint, FPaths::AutomationTransientDir())
```

<a id="sym-335702"></a>

## UMGToolSetTest::UnregisterTestMountPoint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/UMGToolSetTestFlags.h, строка 29 · function

```
void UMGToolSetTest::UnregisterTestMountPoint()
```

AST · строки 29–36

```
31 Вызывает FPackageName::UnRegisterMountPoint(*TestMountPoint, FPaths::AutomationTransientDir())
32 Если (GEngine)
34   Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-335703"></a>

## BuildFixture

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 27 · prototype

```
void BuildFixture()
```

Реализация для этой записи пока не установлена.

<a id="sym-335704"></a>

## TeardownFixture

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 28 · prototype

```
void TeardownFixture()
```

Реализация для этой записи пока не установлена.

<a id="sym-335705"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 30 · function

```
END_DEFINE_SPEC(FWidgetDescriptionTest)
```

Границы Ctags · строки 30–49

```
34 Объявляет — FString BPName = FString::Printf(TEXT("WBP_WalkerTest_%d"), TestCounter++);
35 Записывает в TestBP значение UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, BPName, UUserWidget::StaticClass())
39 Объявляет — UBorder* Root = TestBP->WidgetTree->ConstructWidget<UBorder>(UBorder::StaticClass(), TEXT("Root"));
40 Объявляет — UVerticalBox* Stack = TestBP->WidgetTree->ConstructWidget<UVerticalBox>(UVerticalBox::StaticClass(), TEXT("Stack"));
41 Объявляет — UTextBlock* First = TestBP->WidgetTree->ConstructWidget<UTextBlock>(UTextBlock::StaticClass(), TEXT("First"));
42 Объявляет — UTextBlock* Second = TestBP->WidgetTree->ConstructWidget<UTextBlock>(UTextBlock::StaticClass(), TEXT("Second"));
44 Вызывает Root->SetContent(Stack)
45 Вызывает Stack->AddChildToVerticalBox(First)
46 Вызывает Stack->AddChildToVerticalBox(Second)
48 Записывает в TestBP->WidgetTree->RootWidget значение Root
```

<a id="sym-335706"></a>

## FWidgetDescriptionTest::TeardownFixture

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 51 · function

```
void FWidgetDescriptionTest::TeardownFixture()
```

Выполняет присваивание TestBP из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в TestBP значение nullptr
```

<a id="sym-335707"></a>

## FWidgetDescriptionTest::Define

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 56 · function

```
void FWidgetDescriptionTest::Define()
```

AST · строки 56–338

```
58 Вызывает Describe("Walker", [this]() { BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); }); AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); }); It("walks depth-first in child-slot order", [this]() { TArray<TPair<FName, int32>> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 Depth, FName /*SlotName*/) { Visited.Add({W->GetFName(), Depth}); }); TestEqual(TEXT("widget count"), Visited.Num(), 4); TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root"))); TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("Stack"))); TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("First"))); TestEqual(TEXT("order[3]"), Visited[3].Key, FName(TEXT("Second"))); }); It("respects MaxDepth=0 (only StartWidget)", [this]() { TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 0, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 1); TestEqual(TEXT("only root"), Visited[0], FName(TEXT("Root"))); }); It("respects MaxDepth=1 (root + immediate children)", [this]() { TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 2); }); It("respects StartWidget (subtree only)", [this]() { UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack"))); TestNotNull(TEXT("Stack found"), Stack); TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, Stack, -1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 3); // Stack + First + Second TestEqual(TEXT("order[0]"), Visited[0], FName(TEXT("Stack"))); }); It("ComputeWidgetTreeDepth returns 2 for fixture", [this]() { int32 Depth = FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(TestBP); TestEqual(TEXT("depth"), Depth, 2); // Border -> VerticalBox -> TextBlock = 2 levels below root }); It("returns empty walk for WBP with no root widget", [this]() { FString EmptyName = FString::Printf(TEXT("WBP_Empty_%d"), TestCounter++); UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass()); TestNotNull(TEXT("EmptyBP created"), EmptyBP); // RootWidget intentionally null int32 VisitCount = 0; FWidgetBlueprintOperationUtils::WalkWidgetTree( EmptyBP, nullptr, -1, [&](const UWidget* /*W*/, int32 /*Depth*/, FName /*SlotName*/) { ++VisitCount; }); TestEqual(TEXT("no widgets visited"), VisitCount, 0); }); // NOTE: `# inherited` annotation is not emitted in this MVP — UWidget has no public // inherited flag in this engine version. Re-add this test when WidgetBlueprintGeneratedClass- // aware inherited detection lands. It("traverses named slot content with correct SlotName", [this]() { // UExpandableArea implements INamedSlotInterface with two slots: Header and Body. UExpandableArea* ExpandArea = TestBP->WidgetTree->ConstructWidget<UExpandableArea>( UExpandableArea::StaticClass(), TEXT("ExpandArea")); UTextBlock* HeaderText = TestBP->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("HeaderText")); UBorder* Root = Cast<UBorder>(TestBP->WidgetTree->RootWidget); TestNotNull(TEXT("Root is Border"), Root); Root->ClearChildren(); Root->SetContent(ExpandArea); ExpandArea->SetContentForSlot(FName(TEXT("Header")), HeaderText); TArray<TPair<FName, FName>> Visited; // {WidgetName, SlotName} FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 /*Depth*/, FName SlotName) { Visited.Add({W->GetFName(), SlotName}); }); TestEqual(TEXT("widget count"), Visited.Num(), 3); TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root"))); TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("ExpandArea"))); TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("HeaderText"))); TestEqual(TEXT("HeaderText carries SlotName=Header"), Visited[2].Value, FName(TEXT("Header"))); TestEqual(TEXT("ExpandArea has no slot name"), Visited[1].Value, NAME_None); }); })
196 Вызывает Describe("FullMode", [this]() { BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); }); AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); }); It("emits a non-CDO property value (TextBlock.Justification when set to non-default)", [this]() { UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First")))); TestNotNull(TEXT("First found"), First); First->SetJustification(ETextJustify::Center); const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestTrue(TEXT("contains Justification field"), Result.Description.Contains(TEXT("Justification:"))); TestEqual(TEXT("widget count"), Result.Widgets.Num(), 4); }); It("emits slot:(...) block when slot has non-default property", [this]() { UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First")))); TestNotNull(TEXT("First found"), First); UVerticalBoxSlot* Slot = Cast<UVerticalBoxSlot>(First->Slot); TestNotNull(TEXT("VBox slot"), Slot); Slot->SetPadding(FMargin(4, 0, 0, 0)); const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestTrue(TEXT("contains slot block"), Result.Description.Contains(TEXT("slot:("))); TestTrue(TEXT("slot includes Padding"), Result.Description.Contains(TEXT("Padding:"))); }); It("skips properties matching CDO default", [this]() { const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); // Find the line containing "TextBlock First" -- format is now "[N] TextBlock First" const int32 FirstIdx = Result.Description.Find(TEXT("TextBlock First")); TestTrue(TEXT("found First line"), FirstIdx != INDEX_NONE); const int32 NextNewline = Result.Description.Find( TEXT("\n"), ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstIdx); const FString FirstLine = Result.Description.Mid(FirstIdx, NextNewline - FirstIdx); TestFalse(TEXT("First line has no Justification field at default"), FirstLine.Contains(TEXT("Justification:"))); }); })
252 Вызывает Describe("GetWidgetTreeDepth", [this]() { BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); }); AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); }); It("returns 2 for the standard fixture (Border > VBox > TextBlock)", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2); }); It("returns 0 for root-only tree", [this]() { FString OneName = FString::Printf(TEXT("WBP_OneWidget_%d"), TestCounter++); UWidgetBlueprint* OneWidget = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, OneName, UUserWidget::StaticClass()); TestNotNull(TEXT("OneWidget BP created"), OneWidget); UTextBlock* Solo = OneWidget->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("Solo")); OneWidget->WidgetTree->RootWidget = Solo; TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(OneWidget), 0); }); It("returns -1 on null WBP", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1); }); It("returns 0 on empty tree (WBP exists, no root widget)", [this]() { FString EmptyName = FString::Printf(TEXT("WBP_EmptyDepth_%d"), TestCounter++); UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass()); TestNotNull(TEXT("EmptyBP created"), EmptyBP); TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(EmptyBP), 0); }); It("uses StartWidget as level 0 (depth 1 from Stack)", [this]() { UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack"))); TestNotNull(TEXT("Stack found"), Stack); TestEqual(TEXT("depth from Stack"), UUMGToolSet::GetWidgetTreeDepth(TestBP, Stack), 1); }); })
308 Вызывает Describe("UFUNCTIONs", [this]() { BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); }); AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); }); It("GetWidgetDescriptionFull returns non-empty for valid WBP", [this]() { const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestFalse(TEXT("non-empty description"), Result.Description.IsEmpty()); TestTrue(TEXT("widgets populated"), Result.Widgets.Num() > 0); }); It("GetWidgetTreeDepth returns 2 for fixture", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2); }); It("GetWidgetTreeDepth returns -1 on null WBP", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1); }); })
```

<a id="sym-335708"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 59 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102()
```

Лямбда AST · строки 59–194

```
58 Захват лямбды — [this]
60 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); })
65 Вызывает AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); })
71 Вызывает It("walks depth-first in child-slot order", [this]() { TArray<TPair<FName, int32>> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 Depth, FName /*SlotName*/) { Visited.Add({W->GetFName(), Depth}); }); TestEqual(TEXT("widget count"), Visited.Num(), 4); TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root"))); TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("Stack"))); TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("First"))); TestEqual(TEXT("order[3]"), Visited[3].Key, FName(TEXT("Second"))); })
88 Вызывает It("respects MaxDepth=0 (only StartWidget)", [this]() { TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 0, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 1); TestEqual(TEXT("only root"), Visited[0], FName(TEXT("Root"))); })
102 Вызывает It("respects MaxDepth=1 (root + immediate children)", [this]() { TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 2); })
115 Вызывает It("respects StartWidget (subtree only)", [this]() { UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack"))); TestNotNull(TEXT("Stack found"), Stack); TArray<FName> Visited; FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, Stack, -1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); }); TestEqual(TEXT("widget count"), Visited.Num(), 3); // Stack + First + Second TestEqual(TEXT("order[0]"), Visited[0], FName(TEXT("Stack"))); })
132 Вызывает It("ComputeWidgetTreeDepth returns 2 for fixture", [this]() { int32 Depth = FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(TestBP); TestEqual(TEXT("depth"), Depth, 2); // Border -> VerticalBox -> TextBlock = 2 levels below root })
138 Вызывает It("returns empty walk for WBP with no root widget", [this]() { FString EmptyName = FString::Printf(TEXT("WBP_Empty_%d"), TestCounter++); UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass()); TestNotNull(TEXT("EmptyBP created"), EmptyBP); // RootWidget intentionally null int32 VisitCount = 0; FWidgetBlueprintOperationUtils::WalkWidgetTree( EmptyBP, nullptr, -1, [&](const UWidget* /*W*/, int32 /*Depth*/, FName /*SlotName*/) { ++VisitCount; }); TestEqual(TEXT("no widgets visited"), VisitCount, 0); })
162 Вызывает It("traverses named slot content with correct SlotName", [this]() { // UExpandableArea implements INamedSlotInterface with two slots: Header and Body. UExpandableArea* ExpandArea = TestBP->WidgetTree->ConstructWidget<UExpandableArea>( UExpandableArea::StaticClass(), TEXT("ExpandArea")); UTextBlock* HeaderText = TestBP->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("HeaderText")); UBorder* Root = Cast<UBorder>(TestBP->WidgetTree->RootWidget); TestNotNull(TEXT("Root is Border"), Root); Root->ClearChildren(); Root->SetContent(ExpandArea); ExpandArea->SetContentForSlot(FName(TEXT("Header")), HeaderText); TArray<TPair<FName, FName>> Visited; // {WidgetName, SlotName} FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 /*Depth*/, FName SlotName) { Visited.Add({W->GetFName(), SlotName}); }); TestEqual(TEXT("widget count"), Visited.Num(), 3); TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root"))); TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("ExpandArea"))); TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("HeaderText"))); TestEqual(TEXT("HeaderText carries SlotName=Header"), Visited[2].Value, FName(TEXT("Header"))); TestEqual(TEXT("ExpandArea has no slot name"), Visited[1].Value, NAME_None); })
```

<a id="sym-335709"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 61 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80202()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [this]
62 Вызывает UMGToolSetTest::RegisterTestMountPoint()
63 Вызывает BuildFixture()
```

<a id="sym-335710"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 66 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80302()
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Вызывает TeardownFixture()
68 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335711"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 72 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80402()
```

Лямбда AST · строки 72–86

```
71 Захват лямбды — [this]
73 Объявляет — TArray<TPair<FName, int32>> Visited;
74 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 Depth, FName /*SlotName*/) { Visited.Add({W->GetFName(), Depth}); })
81 Вызывает TestEqual(TEXT("widget count"), Visited.Num(), 4)
82 Вызывает TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root")))
83 Вызывает TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("Stack")))
84 Вызывает TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("First")))
85 Вызывает TestEqual(TEXT("order[3]"), Visited[3].Key, FName(TEXT("Second")))
```

<a id="sym-335712"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80402::__anon24529fa80502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 77 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80402::__anon24529fa80502(const UWidget* W, int32 Depth, FName )
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&]
78 Вызывает Visited.Add({W->GetFName(), Depth})
```

<a id="sym-335713"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 89 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80602()
```

Лямбда AST · строки 89–100

```
88 Захват лямбды — [this]
90 Объявляет — TArray<FName> Visited;
91 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 0, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); })
98 Вызывает TestEqual(TEXT("widget count"), Visited.Num(), 1)
99 Вызывает TestEqual(TEXT("only root"), Visited[0], FName(TEXT("Root")))
```

<a id="sym-335714"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80602::__anon24529fa80702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 94 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80602::__anon24529fa80702(const UWidget* W, int32 , FName )
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&]
95 Вызывает Visited.Add(W->GetFName())
```

<a id="sym-335715"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 103 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80802()
```

Лямбда AST · строки 103–113

```
102 Захват лямбды — [this]
104 Объявляет — TArray<FName> Visited;
105 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, 1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); })
112 Вызывает TestEqual(TEXT("widget count"), Visited.Num(), 2)
```

<a id="sym-335716"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80802::__anon24529fa80902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 108 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80802::__anon24529fa80902(const UWidget* W, int32 , FName )
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&]
109 Вызывает Visited.Add(W->GetFName())
```

<a id="sym-335717"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 116 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80a02()
```

Лямбда AST · строки 116–130

```
115 Захват лямбды — [this]
117 Объявляет — UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack")));
118 Вызывает TestNotNull(TEXT("Stack found"), Stack)
120 Объявляет — TArray<FName> Visited;
121 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, Stack, -1, [&](const UWidget* W, int32 /*Depth*/, FName /*SlotName*/) { Visited.Add(W->GetFName()); })
128 Вызывает TestEqual(TEXT("widget count"), Visited.Num(), 3)
129 Вызывает TestEqual(TEXT("order[0]"), Visited[0], FName(TEXT("Stack")))
```

<a id="sym-335718"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80a02::__anon24529fa80b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 124 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80a02::__anon24529fa80b02(const UWidget* W, int32 , FName )
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&]
125 Вызывает Visited.Add(W->GetFName())
```

<a id="sym-335719"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 133 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80c02()
```

Лямбда AST · строки 133–136

```
132 Захват лямбды — [this]
134 Объявляет — int32 Depth = FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(TestBP);
135 Вызывает TestEqual(TEXT("depth"), Depth, 2)
```

<a id="sym-335720"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 139 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80d02()
```

Лямбда AST · строки 139–156

```
138 Захват лямбды — [this]
140 Объявляет — FString EmptyName = FString::Printf(TEXT("WBP_Empty_%d"), TestCounter++);
141 Объявляет — UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass());
144 Вызывает TestNotNull(TEXT("EmptyBP created"), EmptyBP)
147 Объявляет — int32 VisitCount = 0;
148 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( EmptyBP, nullptr, -1, [&](const UWidget* /*W*/, int32 /*Depth*/, FName /*SlotName*/) { ++VisitCount; })
155 Вызывает TestEqual(TEXT("no widgets visited"), VisitCount, 0)
```

<a id="sym-335721"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80d02::__anon24529fa80e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 151 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80d02::__anon24529fa80e02(const UWidget* , int32 , FName )
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [&]
152 Операция — ++VisitCount
```

<a id="sym-335722"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 163 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80f02()
```

Лямбда AST · строки 163–193

```
162 Захват лямбды — [this]
165 Объявляет — UExpandableArea* ExpandArea = TestBP->WidgetTree->ConstructWidget<UExpandableArea>( UExpandableArea::StaticClass(), TEXT("ExpandArea"));
167 Объявляет — UTextBlock* HeaderText = TestBP->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("HeaderText"));
170 Объявляет — UBorder* Root = Cast<UBorder>(TestBP->WidgetTree->RootWidget);
171 Вызывает TestNotNull(TEXT("Root is Border"), Root)
172 Вызывает Root->ClearChildren()
173 Вызывает Root->SetContent(ExpandArea)
174 Вызывает ExpandArea->SetContentForSlot(FName(TEXT("Header")), HeaderText)
176 Объявляет — TArray<TPair<FName, FName>> Visited;
177 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( TestBP, nullptr, -1, [&](const UWidget* W, int32 /*Depth*/, FName SlotName) { Visited.Add({W->GetFName(), SlotName}); })
184 Вызывает TestEqual(TEXT("widget count"), Visited.Num(), 3)
185 Вызывает TestEqual(TEXT("order[0]"), Visited[0].Key, FName(TEXT("Root")))
186 Вызывает TestEqual(TEXT("order[1]"), Visited[1].Key, FName(TEXT("ExpandArea")))
187 Вызывает TestEqual(TEXT("order[2]"), Visited[2].Key, FName(TEXT("HeaderText")))
189 Вызывает TestEqual(TEXT("HeaderText carries SlotName=Header"), Visited[2].Value, FName(TEXT("Header")))
191 Вызывает TestEqual(TEXT("ExpandArea has no slot name"), Visited[1].Value, NAME_None)
```

<a id="sym-335723"></a>

## FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80f02::__anon24529fa81002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 180 · function

```
FWidgetDescriptionTest::Define::__anon24529fa80102::__anon24529fa80f02::__anon24529fa81002(const UWidget* W, int32 , FName SlotName)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [&]
181 Вызывает Visited.Add({W->GetFName(), SlotName})
```

<a id="sym-335724"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 197 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102()
```

Лямбда AST · строки 197–250

```
196 Захват лямбды — [this]
198 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); })
203 Вызывает AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); })
209 Вызывает It("emits a non-CDO property value (TextBlock.Justification when set to non-default)", [this]() { UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First")))); TestNotNull(TEXT("First found"), First); First->SetJustification(ETextJustify::Center); const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestTrue(TEXT("contains Justification field"), Result.Description.Contains(TEXT("Justification:"))); TestEqual(TEXT("widget count"), Result.Widgets.Num(), 4); })
223 Вызывает It("emits slot:(...) block when slot has non-default property", [this]() { UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First")))); TestNotNull(TEXT("First found"), First); UVerticalBoxSlot* Slot = Cast<UVerticalBoxSlot>(First->Slot); TestNotNull(TEXT("VBox slot"), Slot); Slot->SetPadding(FMargin(4, 0, 0, 0)); const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestTrue(TEXT("contains slot block"), Result.Description.Contains(TEXT("slot:("))); TestTrue(TEXT("slot includes Padding"), Result.Description.Contains(TEXT("Padding:"))); })
237 Вызывает It("skips properties matching CDO default", [this]() { const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); // Find the line containing "TextBlock First" -- format is now "[N] TextBlock First" const int32 FirstIdx = Result.Description.Find(TEXT("TextBlock First")); TestTrue(TEXT("found First line"), FirstIdx != INDEX_NONE); const int32 NextNewline = Result.Description.Find( TEXT("\n"), ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstIdx); const FString FirstLine = Result.Description.Mid(FirstIdx, NextNewline - FirstIdx); TestFalse(TEXT("First line has no Justification field at default"), FirstLine.Contains(TEXT("Justification:"))); })
```

<a id="sym-335725"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 199 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81202()
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [this]
200 Вызывает UMGToolSetTest::RegisterTestMountPoint()
201 Вызывает BuildFixture()
```

<a id="sym-335726"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 204 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81302()
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [this]
205 Вызывает TeardownFixture()
206 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335727"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 210 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81402()
```

Лямбда AST · строки 210–221

```
209 Захват лямбды — [this]
211 Объявляет — UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First"))));
212 Вызывает TestNotNull(TEXT("First found"), First)
213 Вызывает First->SetJustification(ETextJustify::Center)
215 Объявляет — const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP);
217 Вызывает TestTrue(TEXT("contains Justification field"), Result.Description.Contains(TEXT("Justification:")))
220 Вызывает TestEqual(TEXT("widget count"), Result.Widgets.Num(), 4)
```

<a id="sym-335728"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 224 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81502()
```

Лямбда AST · строки 224–235

```
223 Захват лямбды — [this]
225 Объявляет — UTextBlock* First = Cast<UTextBlock>(TestBP->WidgetTree->FindWidget(FName(TEXT("First"))));
226 Вызывает TestNotNull(TEXT("First found"), First)
227 Объявляет — UVerticalBoxSlot* Slot = Cast<UVerticalBoxSlot>(First->Slot);
228 Вызывает TestNotNull(TEXT("VBox slot"), Slot)
229 Вызывает Slot->SetPadding(FMargin(4, 0, 0, 0))
231 Объявляет — const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP);
233 Вызывает TestTrue(TEXT("contains slot block"), Result.Description.Contains(TEXT("slot:(")))
234 Вызывает TestTrue(TEXT("slot includes Padding"), Result.Description.Contains(TEXT("Padding:")))
```

<a id="sym-335729"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81602

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 238 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81102::__anon24529fa81602()
```

Лямбда AST · строки 238–249

```
237 Захват лямбды — [this]
239 Объявляет — const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP);
242 Объявляет — const int32 FirstIdx = Result.Description.Find(TEXT("TextBlock First"));
243 Вызывает TestTrue(TEXT("found First line"), FirstIdx != INDEX_NONE)
244 Объявляет — const int32 NextNewline = Result.Description.Find( TEXT("\n"), ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstIdx);
246 Объявляет — const FString FirstLine = Result.Description.Mid(FirstIdx, NextNewline - FirstIdx);
247 Вызывает TestFalse(TEXT("First line has no Justification field at default"), FirstLine.Contains(TEXT("Justification:")))
```

<a id="sym-335730"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 253 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702()
```

Лямбда AST · строки 253–306

```
252 Захват лямбды — [this]
254 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); })
259 Вызывает AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); })
265 Вызывает It("returns 2 for the standard fixture (Border > VBox > TextBlock)", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2); })
270 Вызывает It("returns 0 for root-only tree", [this]() { FString OneName = FString::Printf(TEXT("WBP_OneWidget_%d"), TestCounter++); UWidgetBlueprint* OneWidget = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, OneName, UUserWidget::StaticClass()); TestNotNull(TEXT("OneWidget BP created"), OneWidget); UTextBlock* Solo = OneWidget->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("Solo")); OneWidget->WidgetTree->RootWidget = Solo; TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(OneWidget), 0); })
284 Вызывает It("returns -1 on null WBP", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1); })
289 Вызывает It("returns 0 on empty tree (WBP exists, no root widget)", [this]() { FString EmptyName = FString::Printf(TEXT("WBP_EmptyDepth_%d"), TestCounter++); UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass()); TestNotNull(TEXT("EmptyBP created"), EmptyBP); TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(EmptyBP), 0); })
299 Вызывает It("uses StartWidget as level 0 (depth 1 from Stack)", [this]() { UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack"))); TestNotNull(TEXT("Stack found"), Stack); TestEqual(TEXT("depth from Stack"), UUMGToolSet::GetWidgetTreeDepth(TestBP, Stack), 1); })
```

<a id="sym-335731"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81802

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 255 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81802()
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [this]
256 Вызывает UMGToolSetTest::RegisterTestMountPoint()
257 Вызывает BuildFixture()
```

<a id="sym-335732"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81902

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 260 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81902()
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [this]
261 Вызывает TeardownFixture()
262 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335733"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81a02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 266 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81a02()
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [this]
267 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2)
```

<a id="sym-335734"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81b02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 271 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81b02()
```

Лямбда AST · строки 271–282

```
270 Захват лямбды — [this]
272 Объявляет — FString OneName = FString::Printf(TEXT("WBP_OneWidget_%d"), TestCounter++);
273 Объявляет — UWidgetBlueprint* OneWidget = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, OneName, UUserWidget::StaticClass());
275 Вызывает TestNotNull(TEXT("OneWidget BP created"), OneWidget)
277 Объявляет — UTextBlock* Solo = OneWidget->WidgetTree->ConstructWidget<UTextBlock>( UTextBlock::StaticClass(), TEXT("Solo"));
279 Записывает в OneWidget->WidgetTree->RootWidget значение Solo
281 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(OneWidget), 0)
```

<a id="sym-335735"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81c02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 285 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81c02()
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [this]
286 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1)
```

<a id="sym-335736"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81d02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 290 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81d02()
```

Лямбда AST · строки 290–297

```
289 Захват лямбды — [this]
291 Объявляет — FString EmptyName = FString::Printf(TEXT("WBP_EmptyDepth_%d"), TestCounter++);
292 Объявляет — UWidgetBlueprint* EmptyBP = UUMGToolSet::CreateWidgetBlueprint( UMGToolSetTest::TestMountPoint, EmptyName, UUserWidget::StaticClass());
294 Вызывает TestNotNull(TEXT("EmptyBP created"), EmptyBP)
296 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(EmptyBP), 0)
```

<a id="sym-335737"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81e02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 300 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81702::__anon24529fa81e02()
```

Лямбда AST · строки 300–305

```
299 Захват лямбды — [this]
301 Объявляет — UWidget* Stack = TestBP->WidgetTree->FindWidget(FName(TEXT("Stack")));
302 Вызывает TestNotNull(TEXT("Stack found"), Stack)
303 Вызывает TestEqual(TEXT("depth from Stack"), UUMGToolSet::GetWidgetTreeDepth(TestBP, Stack), 1)
```

<a id="sym-335738"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 309 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02()
```

Лямбда AST · строки 309–337

```
308 Захват лямбды — [this]
310 Вызывает BeforeEach([this]() { UMGToolSetTest::RegisterTestMountPoint(); BuildFixture(); })
315 Вызывает AfterEach([this]() { TeardownFixture(); UMGToolSetTest::UnregisterTestMountPoint(); })
321 Вызывает It("GetWidgetDescriptionFull returns non-empty for valid WBP", [this]() { const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP); TestFalse(TEXT("non-empty description"), Result.Description.IsEmpty()); TestTrue(TEXT("widgets populated"), Result.Widgets.Num() > 0); })
328 Вызывает It("GetWidgetTreeDepth returns 2 for fixture", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2); })
333 Вызывает It("GetWidgetTreeDepth returns -1 on null WBP", [this]() { TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1); })
```

<a id="sym-335739"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82002

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 311 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82002()
```

Лямбда AST · строки 311–314

```
310 Захват лямбды — [this]
312 Вызывает UMGToolSetTest::RegisterTestMountPoint()
313 Вызывает BuildFixture()
```

<a id="sym-335740"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 316 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82102()
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [this]
317 Вызывает TeardownFixture()
318 Вызывает UMGToolSetTest::UnregisterTestMountPoint()
```

<a id="sym-335741"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 322 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82202()
```

Лямбда AST · строки 322–326

```
321 Захват лямбды — [this]
323 Объявляет — const FUMGWidgetDescriptionResult Result = UUMGToolSet::GetWidgetDescription(TestBP);
324 Вызывает TestFalse(TEXT("non-empty description"), Result.Description.IsEmpty())
325 Вызывает TestTrue(TEXT("widgets populated"), Result.Widgets.Num() > 0)
```

<a id="sym-335742"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 329 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82302()
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [this]
330 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(TestBP), 2)
```

<a id="sym-335743"></a>

## FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/Tests/WidgetDescriptionTest.cpp, строка 334 · function

```
FWidgetDescriptionTest::Define::__anon24529fa81f02::__anon24529fa82402()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this]
335 Вызывает TestEqual(TEXT("depth"), UUMGToolSet::GetWidgetTreeDepth(nullptr), -1)
```

<a id="sym-335744"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUMGToolSet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-335745"></a>

## Private::GetResolvableClassPath

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 57 · function

```
FSoftClassPath Private::GetResolvableClassPath(UClass * Class)
```

AST · строки 57–64

```
59 Если (Class && Class->ClassGeneratedBy)
61   Возвращает FSoftClassPath(Class->ClassGeneratedBy->GetPathName())
63 Возвращает FSoftClassPath(Class)
```

<a id="sym-335746"></a>

## Private::IsParentClassPropertyName

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 71 · function

```
bool Private::IsParentClassPropertyName(UWidgetBlueprint * BP,FName WidgetName)
```

AST · строки 71–86

```
73 Если (!BP || WidgetName.IsNone())
75   Возвращает false
78 Объявляет — UClass* ParentClass = BP->ParentClass;
79 Если (!ParentClass)
81   Возвращает false
85 Возвращает FindFProperty<FProperty>(ParentClass, WidgetName) != nullptr
```

<a id="sym-335747"></a>

## Private::CollectWidgets

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 89 · function

```
void Private::CollectWidgets(UWidget * Widget,UPanelWidget * Parent,UWidget * NamedSlotHostWidget,UWidgetBlueprint * BP,TArray<FUMGWidgetInfo> & OutWidgets)
```

AST · строки 89–129

```
91 Если (!Widget)
93   Завершает вызов без значения
96 Объявляет — FUMGWidgetInfo Info;
97 Записывает в Info.Widget значение Widget
98 Записывает в Info.Parent значение Parent
99 Записывает в Info.Slot значение Widget->Slot
101 Записывает в Info.NamedSlotHost значение NamedSlotHostWidget
102 Записывает в Info.WidgetClassPath значение GetResolvableClassPath(Widget->GetClass())
103 Записывает в Info.WidgetName значение Widget->GetFName()
104 Записывает в Info.bInherited значение IsParentClassPropertyName(BP, Widget->GetFName())
105 Записывает в Info.bIsVariable значение Widget->bIsVariable
106 Вызывает OutWidgets.Add(MoveTemp(Info))
108 Если (UPanelWidget* Panel = Cast<UPanelWidget>(Widget))
110   Цикл — for (int32 i = 0; i < Panel->GetChildrenCount(); i++)
112     Вызывает CollectWidgets(Panel->GetChildAt(i), Panel, nullptr, BP, OutWidgets)
117 Если (INamedSlotInterface* SlotHost = Cast<INamedSlotInterface>(Widget))
119   Объявляет — TArray<FName> SlotNames;
120   Вызывает SlotHost->GetSlotNames(SlotNames)
121   Перебор — for (const FName& SlotName : SlotNames)
123     Если (UWidget* Content = SlotHost->GetContentForSlot(SlotName))
125       Вызывает CollectWidgets(Content, nullptr, Widget, BP, OutWidgets)
```

<a id="sym-335748"></a>

## Private::MakeWidgetInfo

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 132 · function

```
FUMGWidgetInfo Private::MakeWidgetInfo(UWidget * Widget,UPanelWidget * Parent,UWidgetBlueprint * BP)
```

AST · строки 132–148

```
134 Объявляет — FUMGWidgetInfo Info;
135 Если (!Widget)
137   Возвращает Info
139 Записывает в Info.Widget значение Widget
140 Записывает в Info.Parent значение Parent
141 Записывает в Info.Slot значение Widget->Slot
143 Записывает в Info.WidgetClassPath значение GetResolvableClassPath(Widget->GetClass())
144 Записывает в Info.WidgetName значение Widget->GetFName()
145 Записывает в Info.bIsVariable значение Widget->bIsVariable
146 Записывает в Info.bInherited значение false
147 Возвращает Info
```

<a id="sym-335749"></a>

## Private::MakeWidgetClassEntry

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 155 · function

```
FUMGWidgetClassEntry Private::MakeWidgetClassEntry(UClass * Class)
```

AST · строки 155–165

```
157 Объявляет — FUMGWidgetClassEntry Entry;
158 Записывает в Entry.WidgetClass значение Class
159 Записывает в Entry.bIsPanel значение Class->IsChildOf(UPanelWidget::StaticClass())
161 Объявляет — FWidgetTemplateClass Template(Class);
162 Записывает в Entry.Category значение Template.GetCategory()
163 Записывает в Entry.Description значение Template.GetToolTipText()
164 Возвращает Entry
```

<a id="sym-335750"></a>

## Private::ShouldEmitProperty

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 168 · function

```
bool Private::ShouldEmitProperty(const FProperty * InProperty)
```

AST · строки 168–179

```
170 Если (!InProperty || !InProperty->HasAnyPropertyFlags(CPF_Edit) || InProperty->HasAnyPropertyFlags(CPF_Transient) || InProperty->HasAnyPropertyFlags(CPF_DisableEditOnTemplate))
175   Возвращает false
178 Возвращает true
```

<a id="sym-335751"></a>

## Private::ExportPropertyValue

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 182 · function

```
FString Private::ExportPropertyValue(const FProperty * InProperty,const UObject * Container,const UObject * CDO)
```

AST · строки 182–200

```
184 Если (!InProperty || !IsValid(Container))
185   Возвращает FString()
187 Объявляет — FString ValueStr;
189 Объявляет — const bool bExported = InProperty->ExportText_InContainer(0, ValueStr, Container, CDO, const_cast<UObject*>(Container), PPF_None);
192 Если (!bExported)
194   Вызывает UE_LOG(LogUMGToolSet, Verbose, TEXT("GetWidgetDescription: ExportText returned false for %s on %s"), *InProperty->GetName(), *Container->GetPathName())
197   Возвращает FString()
199 Возвращает ValueStr
```

<a id="sym-335752"></a>

## Private::RenderFullWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 203 · function

```
void Private::RenderFullWidget(FStringBuilderBase & OutString,const UWidget * Widget,const int32 Depth,const FName SlotName,const int32 Index)
```

AST · строки 203–267

```
205 Если (!Widget)
206   Завершает вызов без значения
208 Вызывает OutString.Append(FString::ChrN(Depth * 2, TEXT(' ')))
210 Вызывает OutString.Appendf(TEXT("[%d] %s %s"), Index, *Widget->GetClass()->GetName(), *Widget->GetFName().ToString())
215 Объявляет — const UClass* WidgetClass = Widget->GetClass();
216 Объявляет — const UObject* CDO = WidgetClass ? WidgetClass->GetDefaultObject(true) : nullptr;
218 Цикл — for (TFieldIterator<FProperty> It(WidgetClass); It; ++It)
220   Объявляет — const FProperty* Prop = *It;
222   Если (!ShouldEmitProperty(Prop))
223     Переходит к следующей итерации — continue;
225   Объявляет — const FString ValueStr = ExportPropertyValue(Prop, Widget, CDO);
227   Если (ValueStr.IsEmpty())
228     Переходит к следующей итерации — continue;
230   Вызывает OutString.Appendf(TEXT("  %s:%s"), *Prop->GetName(), *ValueStr)
233 Если (IsValid(Widget->Slot))
235   Если (const UClass* SlotClass = Widget->Slot->GetClass())
237     Объявляет — const UObject* SlotCDO = SlotClass->GetDefaultObject(true);
239     Объявляет — FString SlotInner;
240     Цикл — for (TFieldIterator<FProperty> It(SlotClass); It; ++It)
242       Объявляет — const FProperty* SlotProp = *It;
244       Если (!ShouldEmitProperty(SlotProp))
245         Переходит к следующей итерации — continue;
247       Объявляет — const FString ValueStr = ExportPropertyValue(SlotProp, Widget->Slot, SlotCDO);
249       Если (ValueStr.IsEmpty())
250         Переходит к следующей итерации — continue;
252       Если (!SlotInner.IsEmpty())
253         Вызывает SlotInner.Append(TEXT(", "))
255       Вызывает SlotInner.Appendf(TEXT("%s:%s"), *SlotProp->GetName(), *ValueStr)
258     Если (!SlotInner.IsEmpty())
259       Вызывает OutString.Appendf(TEXT("  slot:(%s)"), *SlotInner)
263 Если (SlotName != NAME_None)
264   Вызывает OutString.Appendf(TEXT("  # named-slot:%s"), *SlotName.ToString())
266 Вызывает OutString.AppendChar(TEXT('\n'))
```

<a id="sym-335753"></a>

## Private::CollectUnmatchedMembers

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 273 · function

```
void Private::CollectUnmatchedMembers(UClass * OldClass,UClass * NewClass,TArray<FWidgetUnmatchedMember> & OutUnmatchedProperties,TArray<FWidgetUnmatchedMember> & OutUnmatchedFunctions)
```

AST · строки 273–307

```
275 Если (!OldClass || !NewClass)
277   Завершает вызов без значения
280 Цикл — for (TFieldIterator<FProperty> PropertyIt(OldClass); PropertyIt && PropertyIt.GetStruct() != UUserWidget::StaticClass() && PropertyIt.GetStruct() != UWidget::StaticClass(); ++PropertyIt)
282   Объявляет — FProperty* Property = *PropertyIt;
283   Если (!Property || !Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable))
285     Переходит к следующей итерации — continue;
287   Объявляет — FText Reason;
288   Если (!FWidgetBlueprintOperationUtils::DoesPropertyExistInClass(NewClass, Property, Reason))
290     Вызывает OutUnmatchedProperties.Add(FWidgetUnmatchedMember{ Property->GetFName(), MoveTemp(Reason) })
294 Цикл — for (TFieldIterator<UFunction> FuncIt(OldClass); FuncIt && FuncIt.GetStruct() != UUserWidget::StaticClass() && FuncIt.GetStruct() != UWidget::StaticClass(); ++FuncIt)
296   Объявляет — UFunction* Function = *FuncIt;
297   Если (!Function || !Function->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_BlueprintEvent))
299     Переходит к следующей итерации — continue;
301   Объявляет — FText Reason;
302   Если (!FWidgetBlueprintOperationUtils::DoesFunctionExistInClass(NewClass, Function, Reason))
304     Вызывает OutUnmatchedFunctions.Add(FWidgetUnmatchedMember{ Function->GetFName(), MoveTemp(Reason) })
```

<a id="sym-335754"></a>

## Private::CollectReferencedMembers

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 314 · function

```
void Private::CollectReferencedMembers(UWidgetBlueprint * BP,UClass * OldClass,FName VariableName,TSet<FName> & OutReferencedProperties,TSet<FName> & OutReferencedFunctions)
```

AST · строки 314–509

```
316 Если (!BP || !OldClass || VariableName.IsNone())
318   Завершает вызов без значения
321 Объявляет — TArray<UEdGraph*> AllGraphs;
322 Вызывает BP->GetAllGraphs(AllGraphs)
325 Объявляет — TSet<UEdGraph*> SeenGraphs(AllGraphs);
326 Вызывает ForEachObjectWithOuter(BP, [&AllGraphs, &SeenGraphs](UObject* Inner) { if (UEdGraph* Graph = Cast<UEdGraph>(Inner)) { bool bAlreadyIn = false; SeenGraphs.Add(Graph, &bAlreadyIn); if (!bAlreadyIn) { AllGraphs.Add(Graph); Graph->GetAllChildrenGraphs(AllGraphs); } } }, EGetObjectsFlags::IncludeNestedObjects)
342 Объявляет — TArray<UEdGraphPin*> Worklist;
343 Перебор — for (UEdGraph* Graph : AllGraphs)
345   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
347     Если (UK2Node_VariableGet* VarGet = Cast<UK2Node_VariableGet>(Node))
349       Если (VarGet->VariableReference.IsSelfContext() && VarGet->GetVarName() == VariableName)
351         Если (UEdGraphPin* ValuePin = VarGet->GetValuePin())
353           Вызывает Worklist.Append(ValuePin->LinkedTo)
360 Объявляет — TSet<UEdGraphNode*> VisitedNodes;
361 Цикл — for (int32 WorkIdx = 0; WorkIdx < Worklist.Num(); ++WorkIdx)
363   Объявляет — UEdGraphNode* Node = Worklist[WorkIdx]->GetOwningNode();
364   Объявляет — bool bAlreadyVisited = false;
365   Вызывает VisitedNodes.Add(Node, &bAlreadyVisited)
366   Если (bAlreadyVisited)
368     Переходит к следующей итерации — continue;
371   Если (UK2Node_Knot* Knot = Cast<UK2Node_Knot>(Node))
373     Если (UEdGraphPin* Out = Knot->GetOutputPin())
375       Вызывает Worklist.Append(Out->LinkedTo)
378   Иначе
378     Если (UK2Node_DynamicCast* CastNode = Cast<UK2Node_DynamicCast>(Node))
380       Если (UEdGraphPin* CastResult = CastNode->GetCastResultPin())
382         Вызывает Worklist.Append(CastResult->LinkedTo)
385     Иначе
385       Если (UK2Node_GetArrayItem* GetItem = Cast<UK2Node_GetArrayItem>(Node))
387         Если (UEdGraphPin* Result = GetItem->GetResultPin())
389           Вызывает Worklist.Append(Result->LinkedTo)
392       Иначе
392         Если (UK2Node_Select* SelectNode = Cast<UK2Node_Select>(Node))
394           Если (UEdGraphPin* Ret = SelectNode->GetReturnValuePin())
396             Вызывает Worklist.Append(Ret->LinkedTo)
399         Иначе
399           Если (Cast<UK2Node_StructMemberGet>(Node) != nullptr)
401             Перебор — for (UEdGraphPin* Pin : Node->Pins)
403               Если (Pin->Direction == EGPD_Output && Pin->PinType.PinSubCategoryObject.Get() == OldClass)
405                 Вызывает Worklist.Append(Pin->LinkedTo)
409           Иначе
409             Если (UK2Node_CallFunction* CallNode = Cast<UK2Node_CallFunction>(Node))
411               Если (CallNode->FunctionReference.GetMemberParentClass() == OldClass)
413                 Вызывает OutReferencedFunctions.Add(CallNode->FunctionReference.GetMemberName())
416             Иначе
416               Если (UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(Node))
418                 Если (DelegateNode->DelegateReference.GetMemberParentClass() == OldClass)
420                   Вызывает OutReferencedFunctions.Add(DelegateNode->DelegateReference.GetMemberName())
423               Иначе
423                 Если (UK2Node_Variable* VarNode = Cast<UK2Node_Variable>(Node))
425                   Если (!VarNode->VariableReference.IsSelfContext() && !VarNode->VariableReference.IsLocalScope() && VarNode->VariableReference.GetMemberParentClass() == OldClass)
429                     Вызывает OutReferencedProperties.Add(VarNode->VariableReference.GetMemberName())
435 Перебор — for (UEdGraph* Graph : AllGraphs)
437   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
439     Если (UK2Node_ComponentBoundEvent* EventNode = Cast<UK2Node_ComponentBoundEvent>(Node))
441       Если (EventNode->ComponentPropertyName == VariableName && EventNode->DelegateOwnerClass == OldClass)
443         Вызывает OutReferencedFunctions.Add(EventNode->DelegatePropertyName)
446     Иначе
446       Если (UK2Node_CallFunctionOnMember* MemberCallNode = Cast<UK2Node_CallFunctionOnMember>(Node))
448         Если (MemberCallNode->MemberVariableToCallOn.GetMemberName() == VariableName && MemberCallNode->FunctionReference.GetMemberParentClass() == OldClass)
451           Вызывает OutReferencedFunctions.Add(MemberCallNode->FunctionReference.GetMemberName())
458 Объявляет — const FString VariableNameString = VariableName.ToString();
459 Перебор — for (const FDelegateEditorBinding& Binding : BP->Bindings)
461   Если (Binding.ObjectName == VariableNameString && !Binding.PropertyName.IsNone())
463     Вызывает OutReferencedProperties.Add(Binding.PropertyName)
469 Перебор — for (UWidgetAnimation* Animation : BP->Animations)
471   Если (!Animation || !Animation->MovieScene)
473     Переходит к следующей итерации — continue;
475   Перебор — for (const FWidgetAnimationBinding& AnimBinding : Animation->AnimationBindings)
477     Если (AnimBinding.WidgetName != VariableName)
479       Переходит к следующей итерации — continue;
481     Объявляет — const FMovieSceneBinding* SceneBinding = Animation->MovieScene->FindBinding(AnimBinding.AnimationGuid);
482     Если (!SceneBinding)
484       Переходит к следующей итерации — continue;
486     Перебор — for (UMovieSceneTrack* Track : SceneBinding->GetTracks())
488       Если (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track))
490         Объявляет — const FName AnimatedProperty = PropertyTrack->GetPropertyName();
491         Если (!AnimatedProperty.IsNone())
493           Вызывает OutReferencedProperties.Add(AnimatedProperty)
502 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : BP->GetExtensions())
504   Если (const UWidgetBlueprintExtension* WidgetExt = Cast<UWidgetBlueprintExtension>(Extension))
506     Вызывает WidgetExt->GatherWidgetMemberReferences(VariableName, OldClass, OutReferencedProperties, OutReferencedFunctions)
```

<a id="sym-335755"></a>

## Private::CollectReferencedMembers::__anon3fd610d10102

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 327 · function

```
Private::CollectReferencedMembers::__anon3fd610d10102(UObject* Inner)
```

Лямбда AST · строки 327–338

```
326 Захват лямбды — [&AllGraphs, &SeenGraphs]
328 Если (UEdGraph* Graph = Cast<UEdGraph>(Inner))
330   Объявляет — bool bAlreadyIn = false;
331   Вызывает SeenGraphs.Add(Graph, &bAlreadyIn)
332   Если (!bAlreadyIn)
334     Вызывает AllGraphs.Add(Graph)
335     Вызывает Graph->GetAllChildrenGraphs(AllGraphs)
```

<a id="sym-335756"></a>

## UUMGToolSet::CreateWidgetBlueprint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 517 · function

```
UWidgetBlueprint * UUMGToolSet::CreateWidgetBlueprint(const FString & FolderPath,const FString & AssetName,TSubclassOf<UUserWidget> ParentClass)
```

AST · строки 517–571

```
519 Если (FolderPath.IsEmpty() || AssetName.IsEmpty())
521   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("CreateWidgetBlueprint: FolderPath and AssetName are required."))
522   Возвращает nullptr
525 Если (!ParentClass)
527   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("CreateWidgetBlueprint: ParentClass is required."))
528   Возвращает nullptr
531 Объявляет — FString NormalizedPath = FolderPath;
532 Если (!NormalizedPath.StartsWith(TEXT("/")))
534   Записывает в NormalizedPath значение TEXT("/") + NormalizedPath
536 Вызывает NormalizedPath.RemoveFromEnd(TEXT("/"))
538 Объявляет — const FString PackagePath = NormalizedPath / AssetName;
541 Если (FindPackage(nullptr, *PackagePath))
543   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("CreateWidgetBlueprint: Failed to create blueprint '%s' at '%s'. The path already exists."), *AssetName, *FolderPath))
546   Возвращает nullptr
549 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
550 Если (!Package)
552   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("CreateWidgetBlueprint: Failed to create package for blueprint '%s' at '%s'."), *AssetName, *FolderPath))
555   Возвращает nullptr
558 Объявляет — UClass* RootWidgetClass = GetDefault<UUMGEditorProjectSettings>()->DefaultRootWidget;
560 Объявляет — UWidgetBlueprint* BP = FWidgetBlueprintOperationUtils::CreateWidgetBlueprint(Package, FName(*AssetName), BPTYPE_Normal, ParentClass, RootWidgetClass, NAME_None, /*bRegisterAndCompile=*/true);
562 Если (!BP)
564   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("CreateWidgetBlueprint: Failed to create blueprint '%s' at '%s'."), *AssetName, *FolderPath))
567   Возвращает nullptr
570 Возвращает BP
```

<a id="sym-335757"></a>

## UUMGToolSet::BindToEventProperty

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 573 · function

```
bool UUMGToolSet::BindToEventProperty(UWidgetBlueprint * WidgetBlueprint,const FName EventName,FName PropertyName,UClass * PropertyClass)
```

AST · строки 573–584

```
575 Объявляет — FText ErrorMessage;
576 Объявляет — const bool bResult = FWidgetBlueprintOperationUtils::BindToEventProperty(WidgetBlueprint, EventName, PropertyName, PropertyClass, false, ErrorMessage);
578 Если (!bResult)
580   Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage.ToString())
583 Возвращает bResult
```

<a id="sym-335758"></a>

## UUMGToolSet::WrapWidgets

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 586 · function

```
TArray<FUMGWidgetInfo> UUMGToolSet::WrapWidgets(UWidgetBlueprint * WidgetBlueprint,TArray<UWidget * > Widgets,TSubclassOf<UPanelWidget> WrapperClass)
```

AST · строки 586–605

```
588 Объявляет — TArray<FUMGWidgetInfo> Result;
590 Если (!WidgetBlueprint || !WrapperClass.Get() || Widgets.IsEmpty())
592   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("WrapWidgets: WidgetBlueprint, WrapperClass, and at least one Widget are required."))
593   Возвращает Result
596 Объявляет — TArray<UWidget*> NewWrappers = FWidgetBlueprintOperationUtils::WrapWidgets(WidgetBlueprint, Widgets, WrapperClass.Get());
598 Перебор — for (UWidget* Wrapper : NewWrappers)
600   Объявляет — UPanelWidget* ParentOfWrapper = Wrapper->Slot ? Cast<UPanelWidget>(Wrapper->Slot->Parent) : nullptr;
601   Вызывает Result.Add(Private::MakeWidgetInfo(Wrapper, ParentOfWrapper, WidgetBlueprint))
604 Возвращает Result
```

<a id="sym-335759"></a>

## UUMGToolSet::AddWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 607 · function

```
FUMGWidgetInfo UUMGToolSet::AddWidget(UWidgetBlueprint * WidgetBlueprint,TSubclassOf<UWidget> WidgetClass,const FString & WidgetDisplayName,UWidget * ParentWidget,int32 ChildIndex)
```

AST · строки 607–669

```
609 Объявляет — FUMGWidgetInfo EmptyInfo;
611 Если (!WidgetBlueprint || !WidgetClass.Get())
613   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("AddWidget: WidgetBlueprint and WidgetClass is required."))
614   Возвращает EmptyInfo
617 Объявляет — FText OutErrorMessage;
619 Объявляет — FAssetData Asset = FAssetData(WidgetClass.Get());
620 Объявляет — UWidget* NewWidget = FWidgetBlueprintOperationUtils::CreateWidgetFromAsset(WidgetBlueprint, Asset, WidgetBlueprint->WidgetTree, OutErrorMessage);
622 Если (!NewWidget)
624   Если (!OutErrorMessage.IsEmpty())
626     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("AddWidget: '%s'."), *OutErrorMessage.ToString()))
629   Иначе
631     Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("AddWidget: Failed to construct widget."))
634   Возвращает EmptyInfo
637 Записывает в OutErrorMessage значение FText::GetEmpty()
638 Если (!FWidgetBlueprintOperationUtils::VerifyWidgetRename(WidgetBlueprint, NewWidget, FText::FromString(WidgetDisplayName), OutErrorMessage))
640   Вызывает FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(WidgetBlueprint, NewWidget)
642   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("AddWidget: '%s'."), *OutErrorMessage.ToString()))
644   Возвращает EmptyInfo
647 Если (!FWidgetBlueprintOperationUtils::AddWidget(WidgetBlueprint, NewWidget, ParentWidget, ChildIndex, OutErrorMessage))
649   Вызывает FWidgetBlueprintOperationUtils::RemoveTransientWidgetFromTree(WidgetBlueprint, NewWidget)
651   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("AddWidget: '%s'."), *OutErrorMessage.ToString()))
653   Возвращает EmptyInfo
656 Если (!FWidgetBlueprintOperationUtils::RenameWidget(WidgetBlueprint, NewWidget, WidgetDisplayName))
659   Записывает в OutErrorMessage значение FText::GetEmpty()
660   Вызывает FWidgetBlueprintOperationUtils::RemoveWidget(WidgetBlueprint, NewWidget, OutErrorMessage)
662   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("AddWidget: Failed to name widget to '%s'. Deleting the widget."), *WidgetDisplayName))
664   Возвращает EmptyInfo
667 Объявляет — UPanelWidget* ActualParent = NewWidget->Slot ? Cast<UPanelWidget>(NewWidget->Slot->Parent) : nullptr;
668 Возвращает Private::MakeWidgetInfo(NewWidget, ActualParent, WidgetBlueprint)
```

<a id="sym-335760"></a>

## UUMGToolSet::SetNamedSlotContent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 671 · function

```
FUMGWidgetInfo UUMGToolSet::SetNamedSlotContent(UWidgetBlueprint * WidgetBlueprint,UWidget * HostWidget,FName SlotName,TSubclassOf<UWidget> WidgetClass,FName WidgetName)
```

AST · строки 671–763

```
673 Объявляет — FUMGWidgetInfo EmptyInfo;
675 Если (!WidgetBlueprint)
677   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("SetNamedSlotContent: WidgetBlueprint is required."))
678   Возвращает EmptyInfo
681 Если (SlotName.IsNone() || !WidgetClass || WidgetName.IsNone())
683   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("SetNamedSlotContent: SlotName, WidgetClass, and WidgetName are required."))
684   Возвращает EmptyInfo
687 Если (WidgetClass->HasAnyClassFlags(CLASS_Abstract))
689   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetNamedSlotContent: '%s' is abstract and cannot be instantiated."), *WidgetClass->GetName()))
691   Возвращает EmptyInfo
694 Если (Private::IsParentClassPropertyName(WidgetBlueprint, WidgetName))
696   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetNamedSlotContent: '%s' conflicts with a C++ property on the parent class."), *WidgetName.ToString()))
698   Возвращает EmptyInfo
701 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
702 Если (!WidgetTree)
704   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("SetNamedSlotContent: WidgetBlueprint has no WidgetTree."))
705   Возвращает EmptyInfo
708 Объявляет — INamedSlotInterface* SlotHost = nullptr;
709 Если (!HostWidget)
711   Записывает в SlotHost значение WidgetTree
713 Иначе
715   Записывает в SlotHost значение Cast<INamedSlotInterface>(HostWidget)
716   Если (!SlotHost)
718     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetNamedSlotContent: HostWidget '%s' (%s) does not implement INamedSlotInterface."), *HostWidget->GetName(), *HostWidget->GetClass()->GetName()))
721     Возвращает EmptyInfo
726 Объявляет — UWidget* ExistingWidget = WidgetTree->FindWidget(WidgetName);
727 Если (ExistingWidget)
729   Вызывает WidgetBlueprint->Modify()
732   Если (ExistingWidget->Slot && ExistingWidget->Slot->Parent)
734     Вызывает ExistingWidget->Slot->Parent->RemoveChild(ExistingWidget)
737   Вызывает SlotHost->SetContentForSlot(SlotName, ExistingWidget)
738   Вызывает WidgetBlueprint->MarkPackageDirty()
740   Возвращает Private::MakeWidgetInfo(ExistingWidget, nullptr, WidgetBlueprint)
743 Вызывает WidgetBlueprint->Modify()
745 Объявляет — UWidget* NewWidget = WidgetTree->ConstructWidget<UWidget>(WidgetClass, WidgetName);
746 Если (!NewWidget)
748   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetNamedSlotContent: Failed to construct widget '%s'."), *WidgetName.ToString()))
750   Возвращает EmptyInfo
753 Если (!WidgetBlueprint->WidgetVariableNameToGuidMap.Contains(NewWidget->GetFName()))
755   Вызывает WidgetBlueprint->OnVariableAdded(NewWidget->GetFName())
758 Вызывает SlotHost->SetContentForSlot(SlotName, NewWidget)
759 Вызывает WidgetBlueprint->MarkPackageDirty()
761 Возвращает Private::MakeWidgetInfo(NewWidget, nullptr, WidgetBlueprint)
```

<a id="sym-335761"></a>

## UUMGToolSet::GetWidgets

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 769 · function

```
FUMGWidgetTreeInfo UUMGToolSet::GetWidgets(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 769–915

```
771 Объявляет — FUMGWidgetTreeInfo Result;
773 Если (!WidgetBlueprint)
775   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgets: WidgetBlueprint is required."))
776   Возвращает Result
779 Если (!WidgetBlueprint->WidgetTree)
781   Возвращает Result
784 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
787 Записывает в Result.Info.ParentClass значение TSubclassOf<UUserWidget>(WidgetBlueprint->ParentClass)
789 Если (WidgetTree->RootWidget)
791   Записывает в Result.Info.RootWidgetClass значение WidgetTree->RootWidget->GetClass()
795 Если (WidgetTree->RootWidget)
797   Вызывает Private::CollectWidgets(WidgetTree->RootWidget, nullptr, nullptr, WidgetBlueprint, Result.Widgets)
801 Перебор — for (const auto& Binding : WidgetTree->NamedSlotBindings)
803   Если (Binding.Value)
805     Вызывает Private::CollectWidgets(Binding.Value, nullptr, nullptr, WidgetBlueprint, Result.Widgets)
811 Объявляет — TSet<UWidget*> Visited;
812 Перебор — for (const FUMGWidgetInfo& Info : Result.Widgets)
814   Вызывает Visited.Add(Info.Widget.Get())
816 Вызывает WidgetTree->ForEachWidget([&](UWidget* Widget) { if (Widget && !Visited.Contains(Widget)) { FUMGWidgetInfo Info; Info.Widget = Widget; Info.Parent = Widget->Slot ? Cast<UPanelWidget>(Widget->Slot->Parent) : nullptr; Info.Slot = Widget->Slot; Info.WidgetClassPath = Private::GetResolvableClassPath(Widget->GetClass()); Info.WidgetName = Widget->GetFName(); Info.bInherited = Private::IsParentClassPropertyName(WidgetBlueprint, Widget->GetFName()); Info.bIsVariable = Widget->bIsVariable; Result.Widgets.Add(MoveTemp(Info)); } })
836 Объявляет — TSet<FName> WidgetNamesInTree;
837 Перебор — for (const FUMGWidgetInfo& Info : Result.Widgets)
839   Вызывает WidgetNamesInTree.Add(Info.WidgetName)
841 Если (WidgetTree->RootWidget && WidgetBlueprint->ParentClass)
843   Объявляет — UClass* ParentClass = WidgetBlueprint->ParentClass;
844   Цикл — for (TFieldIterator<FObjectProperty> It(ParentClass, EFieldIteratorFlags::IncludeSuper); It; ++It)
847     Если (It->PropertyClass && It->PropertyClass->IsChildOf(UWidget::StaticClass()) && (It->HasMetaData(TEXT("BindWidget")) || It->HasMetaData(TEXT("BindWidgetOptional"))))
850       Объявляет — FName PropName = It->GetFName();
851       Если (!WidgetNamesInTree.Contains(PropName))
853         Объявляет — FUMGWidgetInfo Placeholder;
855         Записывает в Placeholder.WidgetClassPath значение FSoftClassPath(It->PropertyClass)
856         Записывает в Placeholder.WidgetName значение PropName
857         Записывает в Placeholder.bInherited значение true
858         Вызывает Result.Widgets.Add(MoveTemp(Placeholder))
865 Если (UUIComponentWidgetBlueprintExtension* Ext = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
867   Перебор — for (FUMGWidgetInfo& WidgetInfo : Result.Widgets)
869     Если (!WidgetInfo.Widget)
871       Переходит к следующей итерации — continue;
873     Перебор — for (UUIComponent* Comp : Ext->GetComponentsFor(WidgetInfo.Widget.Get()))
875       Если (Comp)
877         Объявляет — FUMGUIComponentInfo CompInfo;
878         Записывает в CompInfo.Component значение Comp
879         Записывает в CompInfo.ComponentClassPath значение Private::GetResolvableClassPath(Comp->GetClass())
880         Вызывает WidgetInfo.UIComponents.Add(MoveTemp(CompInfo))
887 Записывает в Result.Info.WidgetCount значение Result.Widgets.Num()
888 Перебор — for (const FUMGWidgetInfo& WidgetInfo : Result.Widgets)
890   Если (WidgetInfo.bInherited)
892     Операция — Result.Info.InheritedWidgetCount++
897 Записывает в Result.Info.NamedSlotCount значение WidgetTree->NamedSlotBindings.Num()
898 Вызывает WidgetTree->ForEachWidget([&](UWidget* Widget) { if (INamedSlotInterface* SlotHost = Cast<INamedSlotInterface>(Widget)) { TArray<FName> SlotNames; SlotHost->GetSlotNames(SlotNames); for (const FName& SlotName : SlotNames) { if (SlotHost->GetContentForSlot(SlotName)) { Result.Info.NamedSlotCount++; } } } })
914 Возвращает Result
```

<a id="sym-335762"></a>

## UUMGToolSet::GetWidgets::__anon3fd610d10202

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 817 · function

```
UUMGToolSet::GetWidgets::__anon3fd610d10202(UWidget* Widget)
```

Лямбда AST · строки 817–830

```
816 Захват лямбды — [&]
818 Если (Widget && !Visited.Contains(Widget))
820   Объявляет — FUMGWidgetInfo Info;
821   Записывает в Info.Widget значение Widget
822   Записывает в Info.Parent значение Widget->Slot ? Cast<UPanelWidget>(Widget->Slot->Parent) : nullptr
823   Записывает в Info.Slot значение Widget->Slot
824   Записывает в Info.WidgetClassPath значение Private::GetResolvableClassPath(Widget->GetClass())
825   Записывает в Info.WidgetName значение Widget->GetFName()
826   Записывает в Info.bInherited значение Private::IsParentClassPropertyName(WidgetBlueprint, Widget->GetFName())
827   Записывает в Info.bIsVariable значение Widget->bIsVariable
828   Вызывает Result.Widgets.Add(MoveTemp(Info))
```

<a id="sym-335763"></a>

## UUMGToolSet::GetWidgets::__anon3fd610d10302

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 899 · function

```
UUMGToolSet::GetWidgets::__anon3fd610d10302(UWidget* Widget)
```

Лямбда AST · строки 899–912

```
898 Захват лямбды — [&]
900 Если (INamedSlotInterface* SlotHost = Cast<INamedSlotInterface>(Widget))
902   Объявляет — TArray<FName> SlotNames;
903   Вызывает SlotHost->GetSlotNames(SlotNames)
904   Перебор — for (const FName& SlotName : SlotNames)
906     Если (SlotHost->GetContentForSlot(SlotName))
908       Операция — Result.Info.NamedSlotCount++
```

<a id="sym-335764"></a>

## UUMGToolSet::GetNamedSlots

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 917 · function

```
TArray<FUMGNamedSlotEntry> UUMGToolSet::GetNamedSlots(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 917–969

```
919 Объявляет — TArray<FUMGNamedSlotEntry> Result;
921 Если (!WidgetBlueprint)
923   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetNamedSlots: WidgetBlueprint is required."))
924   Возвращает Result
927 Если (!WidgetBlueprint->WidgetTree)
929   Возвращает Result
932 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
935 Перебор — for (const auto& Binding : WidgetTree->NamedSlotBindings)
937   Если (Binding.Value)
939     Объявляет — FUMGNamedSlotEntry Entry;
940     Записывает в Entry.SlotName значение Binding.Key
942     Записывает в Entry.ContentWidget значение Binding.Value
943     Вызывает Result.Add(MoveTemp(Entry))
948 Вызывает WidgetTree->ForEachWidget([&](UWidget* Widget) { if (INamedSlotInterface* SlotHost = Cast<INamedSlotInterface>(Widget)) { TArray<FName> SlotNames; SlotHost->GetSlotNames(SlotNames); for (const FName& SlotName : SlotNames) { if (UWidget* Content = SlotHost->GetContentForSlot(SlotName)) { FUMGNamedSlotEntry Entry; Entry.SlotName = SlotName; Entry.HostWidget = Widget; Entry.ContentWidget = Content; Result.Add(MoveTemp(Entry)); } } } })
968 Возвращает Result
```

<a id="sym-335765"></a>

## UUMGToolSet::GetNamedSlots::__anon3fd610d10402

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 949 · function

```
UUMGToolSet::GetNamedSlots::__anon3fd610d10402(UWidget* Widget)
```

Лямбда AST · строки 949–966

```
948 Захват лямбды — [&]
950 Если (INamedSlotInterface* SlotHost = Cast<INamedSlotInterface>(Widget))
952   Объявляет — TArray<FName> SlotNames;
953   Вызывает SlotHost->GetSlotNames(SlotNames)
954   Перебор — for (const FName& SlotName : SlotNames)
956     Если (UWidget* Content = SlotHost->GetContentForSlot(SlotName))
958       Объявляет — FUMGNamedSlotEntry Entry;
959       Записывает в Entry.SlotName значение SlotName
960       Записывает в Entry.HostWidget значение Widget
961       Записывает в Entry.ContentWidget значение Content
962       Вызывает Result.Add(MoveTemp(Entry))
```

<a id="sym-335766"></a>

## UUMGToolSet::ReplaceWidgetWithTemplate

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 971 · function

```
FWidgetReplacementReport UUMGToolSet::ReplaceWidgetWithTemplate(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,TSubclassOf<UWidget> TemplateClass)
```

AST · строки 971–1050

```
973 Объявляет — FWidgetReplacementReport Report;
975 Если (!WidgetBlueprint || !WidgetToReplace || !TemplateClass)
977   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("ReplaceWidgetWithTemplate: WidgetBlueprint, WidgetToReplace, and TemplateClass must all be valid."))
978   Возвращает Report
982 Объявляет — UClass* OldClass = WidgetToReplace->GetClass();
983 Объявляет — const FName OriginalName = WidgetToReplace->GetFName();
985 Вызывает Private::CollectUnmatchedMembers(OldClass, TemplateClass, Report.UnmatchedProperties, Report.UnmatchedFunctions)
987 Объявляет — TSet<FName> ReferencedProperties;
988 Объявляет — TSet<FName> ReferencedFunctions;
989 Вызывает Private::CollectReferencedMembers(WidgetBlueprint, OldClass, OriginalName, ReferencedProperties, ReferencedFunctions)
991 Перебор — for (const FWidgetUnmatchedMember& UnmatchedProperty : Report.UnmatchedProperties)
993   Если (ReferencedProperties.Contains(UnmatchedProperty.Name))
995     Вызывает Report.UnmatchedReferencedProperties.Add(UnmatchedProperty)
998 Перебор — for (const FWidgetUnmatchedMember& UnmatchedFunction : Report.UnmatchedFunctions)
1000   Если (ReferencedFunctions.Contains(UnmatchedFunction.Name))
1002     Вызывает Report.UnmatchedReferencedFunctions.Add(UnmatchedFunction)
1008 Если (Report.UnmatchedReferencedProperties.Num() > 0 || Report.UnmatchedReferencedFunctions.Num() > 0)
1010   Объявляет — TArray<FString> Lines;
1011   Вызывает Lines.Reserve(Report.UnmatchedReferencedProperties.Num() + Report.UnmatchedReferencedFunctions.Num() + 2)
1013   Если (Report.UnmatchedReferencedProperties.Num() > 0)
1015     Вызывает Lines.Add(FString::Printf(TEXT("Properties (%d):"), Report.UnmatchedReferencedProperties.Num()))
1016     Перебор — for (const FWidgetUnmatchedMember& Member : Report.UnmatchedReferencedProperties)
1018       Вызывает Lines.Add(FString::Printf(TEXT("  - %s: %s"), *Member.Name.ToString(), *Member.Reason.ToString()))
1021   Если (Report.UnmatchedReferencedFunctions.Num() > 0)
1023     Вызывает Lines.Add(FString::Printf(TEXT("Functions (%d):"), Report.UnmatchedReferencedFunctions.Num()))
1024     Перебор — for (const FWidgetUnmatchedMember& Member : Report.UnmatchedReferencedFunctions)
1026       Вызывает Lines.Add(FString::Printf(TEXT("  - %s: %s"), *Member.Name.ToString(), *Member.Reason.ToString()))
1030   Записывает в Report.MissingReferencesWarning значение FText::Format( NSLOCTEXT("UMGToolSet", "ReplaceWidgetWithTemplate_UnmatchedReferencedMembers", "Warning on replacing widget '{0}' with class '{1}': {2} member(s) referenced by the blueprint have no compatible counterpart on the new class. Remove or update those references, otherwise the widget blueprint won't compile.\n\n{3}"), FText::FromName(OriginalName), FText::FromString(TemplateClass->GetName()), FText::AsNumber(Report.UnmatchedReferencedProperties.Num() + Report.UnmatchedReferencedFunctions.Num()), FText::FromString(FString::Join(Lines, TEXT("\n"))))
1038   Вызывает UE_LOG(LogUMGToolSet, Warning, TEXT("%s"), *Report.MissingReferencesWarning.ToString())
1041 Объявляет — FText ReplaceError;
1042 Если (!FWidgetBlueprintOperationUtils::ReplaceWidgetWithTemplate(WidgetBlueprint, WidgetToReplace, TemplateClass, ReplaceError))
1044   Вызывает UKismetSystemLibrary::RaiseScriptError(ReplaceError.ToString())
1045   Возвращает Report
1048 Записывает в Report.bSuccess значение true
1049 Возвращает Report
```

<a id="sym-335767"></a>

## UUMGToolSet::ReplaceWidgetWithNamedSlot

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1052 · function

```
bool UUMGToolSet::ReplaceWidgetWithNamedSlot(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FName NamedSlot)
```

AST · строки 1052–1061

```
1054 Объявляет — FText OutErrorMessage;
1055 Если (!FWidgetBlueprintOperationUtils::ReplaceWidgetWithNamedSlot(WidgetBlueprint, WidgetToReplace, NamedSlot, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::DeleteSilently, OutErrorMessage))
1057   Вызывает UKismetSystemLibrary::RaiseScriptError(OutErrorMessage.ToString())
1058   Возвращает false
1060 Возвращает true
```

<a id="sym-335768"></a>

## UUMGToolSet::ReplaceWidgetWithChild

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1063 · function

```
bool UUMGToolSet::ReplaceWidgetWithChild(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace)
```

AST · строки 1063–1072

```
1065 Объявляет — FText OutErrorMessage;
1066 Если (!FWidgetBlueprintOperationUtils::ReplaceWidgetWithChild(WidgetBlueprint, WidgetToReplace, OutErrorMessage))
1068   Вызывает UKismetSystemLibrary::RaiseScriptError(OutErrorMessage.ToString())
1069   Возвращает false
1071 Возвращает true
```

<a id="sym-335769"></a>

## UUMGToolSet::ListWidgetBlueprints

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1074 · function

```
TArray<FSoftObjectPath> UUMGToolSet::ListWidgetBlueprints(const FString & FolderPath)
```

AST · строки 1074–1105

```
1076 Объявляет — TArray<FSoftObjectPath> Result;
1078 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1080 Объявляет — FARFilter Filter;
1081 Вызывает Filter.ClassPaths.Add(UWidgetBlueprint::StaticClass()->GetClassPathName())
1082 Записывает в Filter.bRecursivePaths значение true
1083 Записывает в Filter.bRecursiveClasses значение true
1085 Объявляет — FString NormalizedPath = FolderPath;
1086 Если (!NormalizedPath.StartsWith(TEXT("/")))
1088   Записывает в NormalizedPath значение TEXT("/") + NormalizedPath
1090 Если (!NormalizedPath.EndsWith(TEXT("/")))
1092   Обновляет NormalizedPath операцией += с TEXT("/")
1094 Вызывает Filter.PackagePaths.Add(FName(*NormalizedPath))
1096 Объявляет — TArray<FAssetData> AssetDataList;
1097 Вызывает AssetRegistry.GetAssets(Filter, AssetDataList)
1099 Перебор — for (const FAssetData& AssetData : AssetDataList)
1101   Вызывает Result.Add(AssetData.GetSoftObjectPath())
1104 Возвращает Result
```

<a id="sym-335770"></a>

## UUMGToolSet::ListWidgetClasses

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1107 · function

```
TArray<FUMGWidgetClassEntry> UUMGToolSet::ListWidgetClasses(const FString & Filter)
```

AST · строки 1107–1132

```
1109 Объявляет — TArray<FUMGWidgetClassEntry> Result;
1111 Цикл — for (TObjectIterator<UClass> It; It; ++It)
1113   Объявляет — UClass* Class = *It;
1114   Если (!Class->IsChildOf(UWidget::StaticClass()))
1116     Переходит к следующей итерации — continue;
1118   Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
1120     Переходит к следующей итерации — continue;
1123   Если (!Filter.IsEmpty() && !Class->GetName().Contains(Filter))
1125     Переходит к следующей итерации — continue;
1128   Вызывает Result.Add(Private::MakeWidgetClassEntry(Class))
1131 Возвращает Result
```

<a id="sym-335771"></a>

## UUMGToolSet::GetWidgetClassInfo

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1134 · function

```
FUMGWidgetClassEntry UUMGToolSet::GetWidgetClassInfo(TSubclassOf<UWidget> WidgetClass)
```

AST · строки 1134–1143

```
1136 Если (!WidgetClass)
1138   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetClassInfo: WidgetClass is required."))
1139   Возвращает FUMGWidgetClassEntry()
1142 Возвращает Private::MakeWidgetClassEntry(WidgetClass.Get())
```

<a id="sym-335772"></a>

## UUMGToolSet::MoveWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1149 · function

```
FUMGWidgetInfo UUMGToolSet::MoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,UPanelWidget * NewParent,int32 ChildIndex)
```

AST · строки 1149–1168

```
1151 Объявляет — FUMGWidgetInfo EmptyInfo;
1152 Если (!WidgetBlueprint || !Widget || !NewParent)
1154   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("MoveWidget: WidgetBlueprint and Widget and NewParent are required."))
1155   Возвращает EmptyInfo
1158 Объявляет — FText OutErrorMessage;
1159 Если (!FWidgetBlueprintOperationUtils::MoveWidget(WidgetBlueprint, Widget, NewParent, ChildIndex, OutErrorMessage))
1161   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("MoveWidget: NewParent '%s' (%s) rejected widget '%s' at index %d. The provided error: '%s'"), *NewParent->GetName(), *NewParent->GetClass()->GetName(), *Widget->GetName(), ChildIndex, *OutErrorMessage.ToString()))
1164   Возвращает EmptyInfo
1167 Возвращает Private::MakeWidgetInfo(Widget, NewParent, WidgetBlueprint)
```

<a id="sym-335773"></a>

## UUMGToolSet::RemoveWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1170 · function

```
bool UUMGToolSet::RemoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget)
```

AST · строки 1170–1180

```
1172 Объявляет — FText OutErrorMessage;
1173 Если (!FWidgetBlueprintOperationUtils::RemoveWidget(WidgetBlueprint, Widget, OutErrorMessage))
1175   Вызывает UKismetSystemLibrary::RaiseScriptError(OutErrorMessage.ToString())
1176   Возвращает false
1179 Возвращает true
```

<a id="sym-335774"></a>

## UUMGToolSet::RenameWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1182 · function

```
FUMGWidgetInfo UUMGToolSet::RenameWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FString & NewDisplayName)
```

AST · строки 1182–1208

```
1184 Объявляет — FUMGWidgetInfo EmptyInfo;
1186 Если (!WidgetBlueprint || !Widget)
1188   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("RenameWidget: WidgetBlueprint and Widget are required."))
1189   Возвращает EmptyInfo
1192 Объявляет — FText OutErrorMessage;
1193 Если (!FWidgetBlueprintOperationUtils::VerifyWidgetRename(WidgetBlueprint, Widget, FText::FromString(NewDisplayName), OutErrorMessage))
1195   Вызывает UKismetSystemLibrary::RaiseScriptError(OutErrorMessage.ToString())
1196   Возвращает EmptyInfo
1199 Если (!FWidgetBlueprintOperationUtils::RenameWidget(WidgetBlueprint, Widget, NewDisplayName))
1201   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("RenameWidget: Failed to rename widget to '%s'."), *NewDisplayName))
1203   Возвращает EmptyInfo
1206 Объявляет — UPanelWidget* Parent = Widget->Slot ? Cast<UPanelWidget>(Widget->Slot->Parent) : nullptr;
1207 Возвращает Private::MakeWidgetInfo(Widget, Parent, WidgetBlueprint)
```

<a id="sym-335775"></a>

## UUMGToolSet::ToggleWidgetAsVariable

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1210 · function

```
void UUMGToolSet::ToggleWidgetAsVariable(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,bool bIsVariable)
```

AST · строки 1210–1219

```
1212 Если (!WidgetBlueprint || !Widget)
1214   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("ToggleWidgetAsVariable: WidgetBlueprint and Widget are required."))
1215   Завершает вызов без значения
1218 Вызывает FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable(WidgetBlueprint, Widget, bIsVariable)
```

<a id="sym-335776"></a>

## UUMGToolSet::AddUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1225 · function

```
FUMGWidgetInfo UUMGToolSet::AddUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClass)
```

AST · строки 1225–1258

```
1227 Объявляет — FUMGWidgetInfo EmptyInfo;
1229 Если (!WidgetBlueprint || WidgetName.IsNone() || !ComponentClass)
1231   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("AddUIComponent: WidgetBlueprint, WidgetName, and ComponentClass are required."))
1232   Возвращает EmptyInfo
1235 Объявляет — FText OutErrorMessage;
1236 Объявляет — UWidget* Widget = FWidgetBlueprintOperationUtils::AddUIComponent(WidgetBlueprint, ComponentClass.Get(), WidgetName, OutErrorMessage);
1237 Если (!Widget)
1239   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("AddUIComponent: %s"), *OutErrorMessage.ToString()))
1240   Возвращает EmptyInfo
1243 Объявляет — FUMGWidgetInfo Info = Private::MakeWidgetInfo(Widget, Widget->GetParent(), WidgetBlueprint);
1244 Если (UUIComponentWidgetBlueprintExtension* Ext = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
1246   Перебор — for (UUIComponent* Component : Ext->GetComponentsFor(Widget))
1248     Если (Component)
1250       Объявляет — FUMGUIComponentInfo CompInfo;
1251       Записывает в CompInfo.Component значение Component
1252       Записывает в CompInfo.ComponentClassPath значение Private::GetResolvableClassPath(Component->GetClass())
1253       Вызывает Info.UIComponents.Add(MoveTemp(CompInfo))
1257 Возвращает Info
```

<a id="sym-335777"></a>

## UUMGToolSet::RemoveUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1260 · function

```
bool UUMGToolSet::RemoveUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClass)
```

AST · строки 1260–1275

```
1262 Если (!WidgetBlueprint || WidgetName.IsNone() || !ComponentClass)
1264   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("RemoveUIComponent: WidgetBlueprint, WidgetName, and ComponentClass are required."))
1265   Возвращает false
1268 Объявляет — FText OutErrorMessage;
1269 Если (!FWidgetBlueprintOperationUtils::RemoveUIComponent(WidgetBlueprint, ComponentClass.Get(), WidgetName, OutErrorMessage))
1271   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("RemoveUIComponent: %s"), *OutErrorMessage.ToString()))
1272   Возвращает false
1274 Возвращает true
```

<a id="sym-335778"></a>

## UUMGToolSet::MoveUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1277 · function

```
bool UUMGToolSet::MoveUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClassToMove,TSubclassOf<UUIComponent> RelativeToComponentClass,bool bMoveAfter)
```

AST · строки 1277–1292

```
1279 Если (!WidgetBlueprint || WidgetName.IsNone() || !ComponentClassToMove || !RelativeToComponentClass)
1281   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("MoveUIComponent: WidgetBlueprint, WidgetName, ComponentClassToMove, and RelativeToComponentClass are required."))
1282   Возвращает false
1285 Объявляет — FText OutErrorMessage;
1286 Если (!FWidgetBlueprintOperationUtils::MoveUIComponent(WidgetBlueprint, ComponentClassToMove.Get(), RelativeToComponentClass.Get(), WidgetName, bMoveAfter, OutErrorMessage))
1288   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("MoveUIComponent: %s"), *OutErrorMessage.ToString()))
1289   Возвращает false
1291 Возвращает true
```

<a id="sym-335779"></a>

## UUMGToolSet::CompileWidgetBlueprint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1298 · function

```
bool UUMGToolSet::CompileWidgetBlueprint(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 1298–1363

```
1300 Если (!WidgetBlueprint)
1302   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("CompileWidgetBlueprint: WidgetBlueprint is required."))
1303   Возвращает false
1309 Записывает в WidgetBlueprint->bIsNewlyCreated значение false
1312 Вызывает FKismetEditorUtilities::CompileBlueprint(WidgetBlueprint, EBlueprintCompileOptions::SkipSave)
1315 Если (WidgetBlueprint->Status != BS_Error)
1317   Возвращает true
1322 Объявляет — FString Errors;
1323 Объявляет — TArray<UEdGraph*> AllGraphs;
1324 Вызывает AllGraphs.Append(WidgetBlueprint->UbergraphPages)
1325 Вызывает AllGraphs.Append(WidgetBlueprint->FunctionGraphs)
1326 Перебор — for (UEdGraph* Graph : AllGraphs)
1328   Если (!Graph)
1328     Переходит к следующей итерации — continue;
1329   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1331     Если (Node && Node->bHasCompilerMessage && Node->ErrorType <= (int32)EMessageSeverity::Error)
1333       Если (!Errors.IsEmpty())
1333         Обновляет Errors операцией += с TEXT("; ")
1334       Обновляет Errors операцией += с Node->ErrorMsg
1341 Если (Errors.IsEmpty())
1343   Объявляет — TSharedRef<IMessageLogListing> LogListing = FCompilerResultsLog::GetBlueprintMessageLog(WidgetBlueprint);
1344   Объявляет — const TArray<TSharedRef<FTokenizedMessage>>& Messages = LogListing->GetFilteredMessages();
1345   Перебор — for (const TSharedRef<FTokenizedMessage>& Msg : Messages)
1347     Если (Msg->GetSeverity() <= EMessageSeverity::Error)
1349       Если (!Errors.IsEmpty())
1349         Обновляет Errors операцией += с TEXT("; ")
1350       Обновляет Errors операцией += с Msg->ToText().ToString()
1355 Если (Errors.IsEmpty())
1357   Записывает в Errors значение TEXT("Blueprint has compile errors.")
1360 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("CompileWidgetBlueprint: Compilation failed. %s"), *Errors))
1362 Возвращает false
```

<a id="sym-335780"></a>

## UUMGToolSet::GetWidgetDescription

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1369 · function

```
FUMGWidgetDescriptionResult UUMGToolSet::GetWidgetDescription(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget,int32 MaxDepth)
```

AST · строки 1369–1414

```
1371 Если (!WidgetBlueprint)
1373   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetDescription: WidgetBlueprint is null."))
1374   Возвращает {}
1377 Если (!WidgetBlueprint->WidgetTree)
1379   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetDescription: WidgetBlueprint has no widget tree."))
1380   Возвращает {}
1383 Если (StartWidget && !StartWidget->IsIn(WidgetBlueprint->WidgetTree))
1385   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetDescription: StartWidget does not belong to the given WidgetBlueprint."))
1386   Возвращает {}
1389 Если (MaxDepth < -1)
1391   Вызывает UE_LOG(LogUMGToolSet, Warning, TEXT("GetWidgetDescription: MaxDepth %d clamped to -1 (no limit)."), MaxDepth)
1392   Записывает в MaxDepth значение -1
1395 Объявляет — FUMGWidgetDescriptionResult Result;
1396 Объявляет — TStringBuilder<4096> Out;
1398 Вызывает FWidgetBlueprintOperationUtils::WalkWidgetTree( WidgetBlueprint, StartWidget, MaxDepth, [&](const UWidget* Widget, const int32 Depth, const FName SlotName) { UPanelWidget* Parent = Widget ? Widget->GetParent() : nullptr; Result.Widgets.Add(Private::MakeWidgetInfo( const_cast<UWidget*>(Widget), Parent, const_cast<UWidgetBlueprint*>(WidgetBlueprint))); const int32 Index = Result.Widgets.Num() - 1; Private::RenderFullWidget(Out, Widget, Depth, SlotName, Index); })
1412 Записывает в Result.Description значение FString(Out)
1413 Возвращает Result
```

<a id="sym-335781"></a>

## UUMGToolSet::GetWidgetDescription::__anon3fd610d10502

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1401 · function

```
UUMGToolSet::GetWidgetDescription::__anon3fd610d10502(const UWidget* Widget, const int32 Depth, const FName SlotName)
```

Лямбда AST · строки 1401–1410

```
1400 Захват лямбды — [&]
1402 Объявляет — UPanelWidget* Parent = Widget ? Widget->GetParent() : nullptr;
1403 Вызывает Result.Widgets.Add(Private::MakeWidgetInfo( const_cast<UWidget*>(Widget), Parent, const_cast<UWidgetBlueprint*>(WidgetBlueprint)))
1408 Объявляет — const int32 Index = Result.Widgets.Num() - 1;
1409 Вызывает Private::RenderFullWidget(Out, Widget, Depth, SlotName, Index)
```

<a id="sym-335782"></a>

## UUMGToolSet::GetWidgetTreeDepth

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.cpp, строка 1416 · function

```
int32 UUMGToolSet::GetWidgetTreeDepth(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget)
```

AST · строки 1416–1437

```
1418 Если (!WidgetBlueprint)
1420   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetTreeDepth: WidgetBlueprint is null."))
1421   Возвращает -1
1424 Если (!WidgetBlueprint->WidgetTree)
1426   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetTreeDepth: WidgetBlueprint has no widget tree."))
1427   Возвращает -1
1430 Если (StartWidget && !StartWidget->IsIn(WidgetBlueprint->WidgetTree))
1432   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("GetWidgetTreeDepth: StartWidget does not belong to the given WidgetBlueprint."))
1433   Возвращает -1
1436 Возвращает FWidgetBlueprintOperationUtils::ComputeWidgetTreeDepth(WidgetBlueprint, StartWidget)
```

<a id="sym-335783"></a>

## UUMGToolSet::CreateWidgetBlueprint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 287 · prototype

```
UWidgetBlueprint * UUMGToolSet::CreateWidgetBlueprint(const FString & FolderPath,const FString & AssetName,TSubclassOf<UUserWidget> ParentClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335756)

Комментарий исходника

```
Creates a new Widget Blueprint asset. Returns the blueprint or nullptr on failure.
@param FolderPath Content folder path, e.g. "/Game/UI/Widgets".
@param AssetName Name for the new blueprint asset.
@param ParentClass The parent UUserWidget class. Get this from GetWidgets Info.ParentClass on the source blueprint.
```

<a id="sym-335784"></a>

## UUMGToolSet::AddWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 300 · prototype

```
FUMGWidgetInfo UUMGToolSet::AddWidget(UWidgetBlueprint * WidgetBlueprint,TSubclassOf<UWidget> WidgetClass,const FString & WidgetDisplayName,UWidget * ParentWidget=nullptr,int32 ChildIndex=-1)
```

[Разбор связанной реализации](symbols-0336.md#sym-335759)

Комментарий исходника

```
Adds a widget to the tree at the specified position. Returns full widget info including Slot pointer.
When ParentWidget is null and no root exists, the new widget becomes the root of the tree.
Use ObjectTools.list_properties on the returned Widget and Slot to get property names before calling set_properties.
@param WidgetBlueprint The widget blueprint to modify.
@param WidgetClass The widget class to instantiate.
@param WidgetDisplayName Display name for the new widget instance.
@param ParentWidget The panel widget to add to. Pass null to add to root, or to make this widget the root if the tree is empty.
@param ChildIndex Position in parent's child list (0 = first child). -1 (default) appends to end.
```

<a id="sym-335785"></a>

## UUMGToolSet::SetNamedSlotContent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 311 · prototype

```
FUMGWidgetInfo UUMGToolSet::SetNamedSlotContent(UWidgetBlueprint * WidgetBlueprint,UWidget * HostWidget,FName SlotName,TSubclassOf<UWidget> WidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335760)

Комментарий исходника

```
Sets content for a named slot. Returns full widget info including Slot pointer.
@param WidgetBlueprint The widget blueprint to modify.
@param HostWidget The widget that owns the named slot, or null to target the root WidgetTree.
@param SlotName Name of the slot to fill (e.g., "content", "header").
@param WidgetClass The widget class to place in the slot.
@param WidgetName Name for the new widget instance.
```

<a id="sym-335786"></a>

## UUMGToolSet::GetWidgets

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 323 · prototype

```
FUMGWidgetTreeInfo UUMGToolSet::GetWidgets(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0336.md#sym-335761)

Комментарий исходника

```
Returns blueprint info and all widgets in depth-first order.
Children within each parent are in their panel slot order - this is the hierarchy order shown in the designer.
Info contains ParentClass (pass to CreateWidgetBlueprint) and RootWidgetClass.
Use ObjectTools.list_properties on each returned Widget and Slot to get property names before calling set_properties.
@param WidgetBlueprint The widget blueprint asset (e.g. "/Game/UI/WBP_MyWidget"), excluding the "_C" suffix.
```

<a id="sym-335787"></a>

## UUMGToolSet::GetNamedSlots

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 330 · prototype

```
TArray<FUMGNamedSlotEntry> UUMGToolSet::GetNamedSlots(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0336.md#sym-335764)

Комментарий исходника

```
Returns named slot bindings (separate from tree hierarchy).
@param WidgetBlueprint The widget blueprint to query.
```

<a id="sym-335788"></a>

## UUMGToolSet::ListWidgetBlueprints

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 337 · prototype

```
TArray<FSoftObjectPath> UUMGToolSet::ListWidgetBlueprints(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0336.md#sym-335769)

Комментарий исходника

```
Lists widget blueprints in a content folder.
@param FolderPath Content folder to search, e.g. "/Game/UI". Searches recursively.
```

<a id="sym-335789"></a>

## UUMGToolSet::ListWidgetClasses

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 344 · prototype

```
TArray<FUMGWidgetClassEntry> UUMGToolSet::ListWidgetClasses(const FString & Filter=TEXT (""))
```

[Разбор связанной реализации](symbols-0336.md#sym-335770)

Комментарий исходника

```
Lists available widget classes, optionally filtered by name substring.
@param Filter Substring to match against class names. Pass empty string to return all classes.
```

<a id="sym-335790"></a>

## UUMGToolSet::GetWidgetClassInfo

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 354 · prototype

```
FUMGWidgetClassEntry UUMGToolSet::GetWidgetClassInfo(TSubclassOf<UWidget> WidgetClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335771)

Комментарий исходника

```
Returns the Category, Description and if it's a Panel for a single widget class.
Same per-entry data as ListWidgetClasses, but lets callers query a class they already have
without scanning every UClass. Returns an empty entry if WidgetClass is null.
Can be used to get more information on the class from the Description and Category.
@param WidgetClass The widget class to inspect.
```

<a id="sym-335791"></a>

## UUMGToolSet::MoveWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 366 · prototype

```
FUMGWidgetInfo UUMGToolSet::MoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,UPanelWidget * NewParent,int32 ChildIndex=-1)
```

[Разбор связанной реализации](symbols-0336.md#sym-335772)

Комментарий исходника

```
Moves a widget to a new parent panel at the specified position. Returns updated widget info with new Slot.
@param WidgetBlueprint The widget blueprint to modify.
@param Widget The widget to move.
@param NewParent The destination panel widget.
@param ChildIndex Position in new parent's child list (0 = first child). -1 (default) appends to end.
```

<a id="sym-335792"></a>

## UUMGToolSet::RemoveWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 374 · prototype

```
bool UUMGToolSet::RemoveWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget)
```

[Разбор связанной реализации](symbols-0336.md#sym-335773)

Комментарий исходника

```
Removes a widget and its children from the tree.
@param WidgetBlueprint The widget blueprint to modify.
@param Widget The widget to remove (along with its children).
```

<a id="sym-335793"></a>

## UUMGToolSet::RenameWidget

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 383 · prototype

```
FUMGWidgetInfo UUMGToolSet::RenameWidget(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FString & NewDisplayName)
```

[Разбор связанной реализации](symbols-0336.md#sym-335774)

Комментарий исходника

```
Renames a widget. Returns updated widget info or empty on failure.
@param WidgetBlueprint The widget blueprint to modify.
@param Widget The widget to rename.
@param NewDisplayName The new display name.
```

<a id="sym-335794"></a>

## UUMGToolSet::ToggleWidgetAsVariable

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 392 · prototype

```
void UUMGToolSet::ToggleWidgetAsVariable(UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,bool bIsVariable)
```

[Разбор связанной реализации](symbols-0336.md#sym-335775)

Комментарий исходника

```
Sets the bIsVariable flag.
@param WidgetBlueprint The widget blueprint to modify.
@param Widget The widget to update.
@param bIsVariable True to expose as a blueprint variable, false to hide it.
```

<a id="sym-335795"></a>

## UUMGToolSet::BindToEventProperty

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 411 · prototype

```
bool UUMGToolSet::BindToEventProperty(UWidgetBlueprint * WidgetBlueprint,const FName EventName,FName PropertyName,UClass * PropertyClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335757)

Комментарий исходника

```
Adds a Blueprint event handler graph node bound to a widget's multicast delegate event,

Typical events: UButton::OnClicked / OnPressed / OnReleased / OnHovered / OnUnhovered,
UCheckBox::OnCheckStateChanged, USlider::OnValueChanged. The matching delegate
UPROPERTY must exist on PropertyClass (or a parent of it).

Preconditions:
  - PropertyName must exist in the blueprint.
  - PropertyClass must be the widget's class (or a parent class) that declares the delegate.

@param WidgetBlueprint The widget blueprint that will own the event handler.
@param EventName       Name of the multicast delegate UPROPERTY on PropertyClass (e.g. "OnClicked").
@param PropertyName    Name of the blueprint variable owning the event.
@param PropertyClass   Class declaring the delegate, typically the widget's class (e.g. UButton::StaticClass()).
```

<a id="sym-335796"></a>

## UUMGToolSet::WrapWidgets

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 426 · prototype

```
TArray<FUMGWidgetInfo> UUMGToolSet::WrapWidgets(UWidgetBlueprint * WidgetBlueprint,TArray<UWidget * > Widgets,TSubclassOf<UPanelWidget> WrapperClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335758)

Комментарий исходника

```
Wraps one or more widgets in a new panel widget of the specified class.
Only the root-most widgets in the selection are wrapped — children of other selected widgets
are skipped because their parent will be wrapped. Returns info for each newly created wrapper.

Use ObjectTools.list_properties on each returned Widget and Slot to discover property names
before calling set_properties (padding, alignment, anchors, etc. vary per panel class).

@param WidgetBlueprint The widget blueprint to modify.
@param Widgets         The widgets to wrap. Must all be in WidgetBlueprint's tree.
@param WrapperClass    The panel widget class to wrap with (must be a UPanelWidget subclass).
```

<a id="sym-335797"></a>

## UUMGToolSet::GetWidgetDescription

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 442 · prototype

```
FUMGWidgetDescriptionResult UUMGToolSet::GetWidgetDescription(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget=nullptr,int32 MaxDepth=-1)
```

[Разбор связанной реализации](symbols-0336.md#sym-335780)

Комментарий исходника

```
Full property dump of every widget in the tree.
Each line: [N] Type Name  Prop:Value ...  slot:(SlotProp:Value ...)
N is the 0-based index into result.Widgets -- use result.Widgets[N] to get the widget ref without text parsing.

Same indentation format as GetTaggedWidgetDescription; richer per-widget detail.

@param WidgetBlueprint  The WBP asset.
@param StartWidget      nullptr = full tree from root.
@param MaxDepth         -1 = no limit; 0 = StartWidget only; N = N levels.
```

<a id="sym-335798"></a>

## UUMGToolSet::GetWidgetTreeDepth

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 450 · prototype

```
int32 UUMGToolSet::GetWidgetTreeDepth(const UWidgetBlueprint * WidgetBlueprint,const UWidget * StartWidget=nullptr)
```

[Разбор связанной реализации](symbols-0336.md#sym-335782)

Комментарий исходника

```
Returns the maximum depth of the widget tree. Depth: root with no children = 0; root + children = 1; etc.

@return Depth as int32; -1 on error.
```

<a id="sym-335799"></a>

## UUMGToolSet::AddUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 465 · prototype

```
FUMGWidgetInfo UUMGToolSet::AddUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335776)

Комментарий исходника

```
Adds a UI component of the given class to the named widget.
@param WidgetBlueprint The widget blueprint to modify.
@param WidgetName Name of the widget instance to add the component to.
@param ComponentClass The UIComponent subclass to add.
@return Info for the widget the component was added to, including the populated UIComponents array. Returns an empty info on failure.
```

<a id="sym-335800"></a>

## UUMGToolSet::RemoveUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 475 · prototype

```
bool UUMGToolSet::RemoveUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335777)

Комментарий исходника

```
Removes a UI component of the given class from the named widget.
@param WidgetBlueprint The widget blueprint to modify.
@param WidgetName Name of the widget instance to remove the component from.
@param ComponentClass The UIComponent subclass to remove.
@return True if the component was removed, false if it was not found.
```

<a id="sym-335801"></a>

## UUMGToolSet::MoveUIComponent

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 487 · prototype

```
bool UUMGToolSet::MoveUIComponent(UWidgetBlueprint * WidgetBlueprint,FName WidgetName,TSubclassOf<UUIComponent> ComponentClassToMove,TSubclassOf<UUIComponent> RelativeToComponentClass,bool bMoveAfter)
```

[Разбор связанной реализации](symbols-0336.md#sym-335778)

Комментарий исходника

```
Moves a UI component before or after another component on the same widget.
@param WidgetBlueprint The widget blueprint to modify.
@param WidgetName Name of the widget instance whose component to move.
@param ComponentClassToMove The UIComponent subclass to reorder.
@param RelativeToComponentClass The UIComponent subclass to move relative to.
@param bMoveAfter True to place after RelativeToComponentClass, false to place before.
@return True if the component was moved, false if either component was not found.
```

<a id="sym-335802"></a>

## UUMGToolSet::ReplaceWidgetWithTemplate

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 506 · prototype

```
FWidgetReplacementReport UUMGToolSet::ReplaceWidgetWithTemplate(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,TSubclassOf<UWidget> TemplateClass)
```

[Разбор связанной реализации](symbols-0336.md#sym-335766)

Комментарий исходника

```
Replaces a widget instance in the blueprint's widget tree with a new instance created from a
different template widget class. Preserves references for members that exist on both classes
with a compatible type/signature: bindings, BP graph variable references, animation
bindings, and delegate bindings. Members without a compatible counterpart on the new class
are listed in the returned report; references to those members in the outer blueprint will
become orphaned graph nodes / dangling bindings.

@param WidgetBlueprint    The widget blueprint containing the widget to replace.
@param WidgetToReplace    The widget instance to replace (must be in WidgetBlueprint's tree).
@param TemplateClass      The widget class to create the replacement from.
@return Report whose bSuccess flag indicates whether the replacement happened, MissingReferencesWarning
        describes warnings that need action, and the Unmatched* arrays list members that have no
        compatible counterpart on the new class (with the *Referenced* subsets being the
        ones the blueprint actually uses today).
```

<a id="sym-335803"></a>

## UUMGToolSet::ReplaceWidgetWithNamedSlot

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 519 · prototype

```
bool UUMGToolSet::ReplaceWidgetWithNamedSlot(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace,FName NamedSlot)
```

[Разбор связанной реализации](symbols-0336.md#sym-335767)

Комментарий исходника

```
Replaces a host widget with the content of one of its named slots. The host must implement
INamedSlotInterface (e.g., a UUserWidget exposing named slots). The slot's content widget is
moved up to take the host's place in the tree.

@param WidgetBlueprint    The widget blueprint containing the host widget.
@param WidgetToReplace    The host widget to replace.
@param NamedSlot          The slot whose content replaces WidgetToReplace.
@return true on success, false if validation failed.
```

<a id="sym-335804"></a>

## UUMGToolSet::ReplaceWidgetWithChild

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 530 · prototype

```
bool UUMGToolSet::ReplaceWidgetWithChild(UWidgetBlueprint * WidgetBlueprint,UWidget * WidgetToReplace)
```

[Разбор связанной реализации](symbols-0336.md#sym-335768)

Комментарий исходника

```
Replaces a panel widget with its first child, removing the panel from the tree.
The widget to replace must be a UPanelWidget with only one child.

@param WidgetBlueprint    The widget blueprint containing the panel widget.
@param WidgetToReplace    The panel widget to replace with its first child.
@return true on success, false if validation failed.
```

<a id="sym-335805"></a>

## UUMGToolSet::CompileWidgetBlueprint

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSet.h, строка 541 · prototype

```
bool UUMGToolSet::CompileWidgetBlueprint(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0336.md#sym-335779)

Комментарий исходника

```
Compiles a widget blueprint. Returns false with error details if compilation fails.
Errors include missing BindWidget bindings, type mismatches, and graph errors.
Call after all widgets and properties are set. Save separately via AssetTools.save_asset.
@param WidgetBlueprint The widget blueprint to compile.
```

<a id="sym-335806"></a>

## FUMGToolSetModule::StartupModule

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSetModule.cpp, строка 10 · function

```
void FUMGToolSetModule::StartupModule()
```

AST · строки 10–16

```
12 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw( this, &FUMGToolSetModule::OnAllModuleLoadingPhasesComplete)
14 Вызывает FCoreDelegates::OnPreExit.AddRaw( this, &FUMGToolSetModule::OnPreExit)
```

<a id="sym-335807"></a>

## FUMGToolSetModule::ShutdownModule

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSetModule.cpp, строка 18 · function

```
void FUMGToolSetModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
21 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-335808"></a>

## FUMGToolSetModule::OnAllModuleLoadingPhasesComplete

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSetModule.cpp, строка 24 · function

```
void FUMGToolSetModule::OnAllModuleLoadingPhasesComplete()
```

AST · строки 24–27

```
26 Вызывает UToolsetRegistry::RegisterToolsetClass(UUMGToolSet::StaticClass())
```

<a id="sym-335809"></a>

## FUMGToolSetModule::OnPreExit

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Private/UMGToolSetModule.cpp, строка 29 · function

```
void FUMGToolSetModule::OnPreExit()
```

AST · строки 29–32

```
31 Вызывает UToolsetRegistry::UnregisterToolsetClass(UUMGToolSet::StaticClass())
```

<a id="sym-335810"></a>

## FUMGToolSetModule::StartupModule

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Public/UMGToolSetModule.h, строка 15 · prototype

```
void FUMGToolSetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335806)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-335811"></a>

## FUMGToolSetModule::ShutdownModule

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Public/UMGToolSetModule.h, строка 16 · prototype

```
void FUMGToolSetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335807)

<a id="sym-335812"></a>

## FUMGToolSetModule::OnAllModuleLoadingPhasesComplete

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Public/UMGToolSetModule.h, строка 20 · prototype

```
void FUMGToolSetModule::OnAllModuleLoadingPhasesComplete()
```

[Разбор связанной реализации](symbols-0336.md#sym-335808)

Комментарий исходника

```
Called when all modules have finished loading
```

<a id="sym-335813"></a>

## FUMGToolSetModule::OnPreExit

Plugins/Experimental/Toolsets/UMGToolSet/Source/UMGToolSet/Public/UMGToolSetModule.h, строка 23 · prototype

```
void FUMGToolSetModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0336.md#sym-335809)

Комментарий исходника

```
Called before application exit
```

<a id="sym-335814"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::GetName

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 11 · function

```
FString UE::WorldConditionsToolset::FWorldConditionQueryConverter::GetName() const
```

Возвращает результат TEXT с аргументами "WorldConditionQueryConverter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает TEXT("WorldConditionQueryConverter")
```

<a id="sym-335815"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::CanConvertProperty

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 16 · function

```
bool UE::WorldConditionsToolset::FWorldConditionQueryConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 16–21

```
18 Объявляет — const FStructProperty* const StructProp = CastField<FStructProperty>(static_cast<const FProperty*>(Property));
19 Возвращает StructProp != nullptr && StructProp->Struct == FWorldConditionQueryDefinition::StaticStruct()
```

<a id="sym-335816"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 23 · function

```
TSharedPtr<FJsonObject> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 23–31

```
25 Объявляет — TSharedPtr<FJsonObject> Schema = ToolsetStructToJsonSchema(FWorldConditionQueryDefinition::StaticStruct());
26 Если (Schema.IsValid())
28   Вызывает Schema->SetStringField(TEXT("title"), TEXT("WorldConditionQueryDefinition"))
30 Возвращает Schema
```

<a id="sym-335817"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToDefault

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 33 · function

```
TSharedPtr<FJsonValue> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 33–37

```
36 Возвращает MakeShared<FJsonValueObject>(MakeShared<FJsonObject>())
```

<a id="sym-335818"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 39 · function

```
TSharedPtr<FJsonValue> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 39–60

```
42 Объявляет — const FWorldConditionQueryDefinition* const QueryDef = static_cast<const FWorldConditionQueryDefinition*>(Value);
44 Если (QueryDef == nullptr)
46   Возвращает MakeShared<FJsonValueNull>()
51 Объявляет — TSharedPtr<FJsonObject> Result = ToolsetStructToJsonData( FWorldConditionQueryDefinition::StaticStruct(), QueryDef);
53 Если (!Result.IsValid())
55   Возвращает MakeShared<FJsonValueNull>()
58 Вызывает Result->SetStringField(TEXT("description"), QueryDef->GetDescription().ToString())
59 Возвращает MakeShared<FJsonValueObject>(Result)
```

<a id="sym-335819"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.cpp, строка 62 · function

```
bool UE::WorldConditionsToolset::FWorldConditionQueryConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 62–89

```
65 Если (!JsonValue.IsValid() || JsonValue->Type != EJson::Object)
67   Возвращает false
70 Объявляет — FWorldConditionQueryDefinition* const QueryDef = static_cast<FWorldConditionQueryDefinition*>(OutValue);
72 Если (QueryDef == nullptr)
74   Возвращает false
79 Объявляет — const TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
80 Если (!ToolsetJsonDataToStruct( JsonObject.ToSharedRef(), FWorldConditionQueryDefinition::StaticStruct(), QueryDef))
83   Возвращает false
87 Вызывает QueryDef->Initialize(nullptr)
88 Возвращает true
```

<a id="sym-335820"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::GetName

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 18 · prototype

```
FString UE::WorldConditionsToolset::FWorldConditionQueryConverter::GetName() const
```

[Разбор связанной реализации](symbols-0336.md#sym-335814)

<a id="sym-335821"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::CanConvertProperty

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 19 · prototype

```
bool UE::WorldConditionsToolset::FWorldConditionQueryConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0336.md#sym-335815)

<a id="sym-335822"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonSchema

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 20 · prototype

```
TSharedPtr<FJsonObject> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0336.md#sym-335816)

<a id="sym-335823"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToDefault

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 21 · prototype

```
TSharedPtr<FJsonValue> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0336.md#sym-335817)

<a id="sym-335824"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonData

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 22 · prototype

```
TSharedPtr<FJsonValue> UE::WorldConditionsToolset::FWorldConditionQueryConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0336.md#sym-335818)

<a id="sym-335825"></a>

## UE::WorldConditionsToolset::FWorldConditionQueryConverter::JsonDataToProperty

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionQueryConverter.h, строка 23 · prototype

```
bool UE::WorldConditionsToolset::FWorldConditionQueryConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0336.md#sym-335819)

<a id="sym-335826"></a>

## UWorldConditionTools::GetQueryDescription

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionTools.cpp, строка 9 · function

```
FText UWorldConditionTools::GetQueryDescription(const FWorldConditionQueryDefinition & QueryDefinition)
```

Возвращает результат QueryDefinition.GetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает QueryDefinition.GetDescription()
```

<a id="sym-335827"></a>

## UWorldConditionTools::GetConditionDescription

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionTools.cpp, строка 14 · function

```
FText UWorldConditionTools::GetConditionDescription(const FInstancedStruct & Condition)
```

AST · строки 14–21

```
16 Если (const FWorldConditionBase* const WorldCondition = Condition.GetPtr<FWorldConditionBase>())
18   Возвращает WorldCondition->GetDescription()
20 Возвращает FText::GetEmpty()
```

<a id="sym-335828"></a>

## UWorldConditionTools::GetQueryDescription

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionTools.h, строка 24 · prototype

```
FText UWorldConditionTools::GetQueryDescription(const FWorldConditionQueryDefinition & QueryDefinition)
```

[Разбор связанной реализации](symbols-0336.md#sym-335826)

Комментарий исходника

```
Returns a human-readable description of a world condition query.
@param QueryDefinition The query definition to describe.
@return Text description of all conditions in the query.
```

<a id="sym-335829"></a>

## UWorldConditionTools::GetConditionDescription

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionTools.h, строка 33 · prototype

```
FText UWorldConditionTools::GetConditionDescription(const FInstancedStruct & Condition)
```

[Разбор связанной реализации](symbols-0336.md#sym-335827)

Комментарий исходника

```
Returns a human-readable description of a single world condition.
The condition must be passed as an FInstancedStruct containing an FWorldConditionBase-derived struct.
@param Condition The instanced struct holding the world condition.
@return Text description of the condition, or empty if invalid.
```

<a id="sym-335830"></a>

## FWorldConditionsToolsetModule::StartupModule

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionsToolset.cpp, строка 12 · function

```
void FWorldConditionsToolsetModule::StartupModule()
```

AST · строки 12–16

```
14 Записывает в WorldConditionQueryConverter значение MakeShared<UE::WorldConditionsToolset::FWorldConditionQueryConverter>()
15 Вызывает Register()
```

<a id="sym-335831"></a>

## FWorldConditionsToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionsToolset.cpp, строка 18 · function

```
void FWorldConditionsToolsetModule::ShutdownModule()
```

AST · строки 18–36

```
20 Если (UObjectInitialized())
22   Вызывает UToolsetRegistry::UnregisterToolsetClass(UWorldConditionTools::StaticClass())
24   Если (GEditor != nullptr && WorldConditionQueryConverter.IsValid())
26     Объявляет — UToolsetRegistrySubsystem* const ToolsetRegistrySubsystem = GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>();
28     Если (ToolsetRegistrySubsystem != nullptr)
30       Вызывает ToolsetRegistrySubsystem->ToolsetRegistry.UnregisterConverter(WorldConditionQueryConverter)
35 Вызывает WorldConditionQueryConverter.Reset()
```

<a id="sym-335832"></a>

## FWorldConditionsToolsetModule::Register

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionsToolset.cpp, строка 38 · function

```
void FWorldConditionsToolsetModule::Register()
```

AST · строки 38–53

```
40 Если (GEditor == nullptr || !WorldConditionQueryConverter.IsValid())
42   Завершает вызов без значения
45 Вызывает UToolsetRegistry::RegisterToolsetClass(UWorldConditionTools::StaticClass())
47 Объявляет — UToolsetRegistrySubsystem* const ToolsetRegistrySubsystem = GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>();
49 Если (ToolsetRegistrySubsystem != nullptr)
51   Вызывает ToolsetRegistrySubsystem->ToolsetRegistry.RegisterConverter(WorldConditionQueryConverter)
```

<a id="sym-335833"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionsToolset.cpp, строка 55 · prototype

```
IMPLEMENT_MODULE(FWorldConditionsToolsetModule,WorldConditionsToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-335834"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Private/WorldConditionsToolset.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldConditionsToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-335835"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Public/WorldConditionsToolset.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldConditionsToolset,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-335836"></a>

## FWorldConditionsToolsetModule::StartupModule

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Public/WorldConditionsToolset.h, строка 16 · prototype

```
void FWorldConditionsToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335830)

<a id="sym-335837"></a>

## FWorldConditionsToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Public/WorldConditionsToolset.h, строка 17 · prototype

```
void FWorldConditionsToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0336.md#sym-335831)

<a id="sym-335838"></a>

## FWorldConditionsToolsetModule::Register

Plugins/Experimental/Toolsets/WorldConditionsToolset/Source/WorldConditionsToolset/Public/WorldConditionsToolset.h, строка 20 · prototype

```
void FWorldConditionsToolsetModule::Register()
```

[Разбор связанной реализации](symbols-0336.md#sym-335832)

<a id="sym-335839"></a>

## UAnimNextConfig::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextConfig.h, строка 17 · prototype

```
UE_API void UAnimNextConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0337.md#sym-336243)

<a id="sym-335840"></a>

## UAnimNextConfig::GetAllowedAssetClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextConfig.h, строка 23 · prototype

```
UE_API TArray<UClass * > UAnimNextConfig::GetAllowedAssetClasses()
```

[Разбор связанной реализации](symbols-0337.md#sym-336244)

Комментарий исходника

```
Gets all allowed asset classes that users can reference that map via GetGraphFromObject
```

<a id="sym-335841"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::FAnimNextDebugSceneProxy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 30 · prototype

```
UE::UAF::Debug::FAnimNextDebugSceneProxy::FAnimNextDebugSceneProxy(const FPrimitiveSceneProxyDesc & InProxyDesc)
```

[Разбор связанной реализации](symbols-0337.md#sym-336245)

<a id="sym-335842"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetDynamicMeshElements

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 32 · prototype

```
void UE::UAF::Debug::FAnimNextDebugSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336247)

<a id="sym-335843"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetViewRelevance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 33 · prototype

```
FPrimitiveViewRelevance UE::UAF::Debug::FAnimNextDebugSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336248)

<a id="sym-335844"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetMemoryFootprint

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 34 · prototype

```
uint32 UE::UAF::Debug::FAnimNextDebugSceneProxy::GetMemoryFootprint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-335845"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 35 · prototype

```
SIZE_T UE::UAF::Debug::FAnimNextDebugSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336246)

<a id="sym-335846"></a>

## UE::UAF::Debug::FDebugDraw::FDebugDraw

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 48 · prototype

```
UE::UAF::Debug::FDebugDraw::FDebugDraw(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0337.md#sym-336251)

<a id="sym-335847"></a>

## UE::UAF::Debug::FDebugDraw::Draw

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 51 · prototype

```
void UE::UAF::Debug::FDebugDraw::Draw()
```

[Разбор связанной реализации](symbols-0337.md#sym-336254)

Комментарий исходника

```
Draw any debug items in DrawInterface
```

<a id="sym-335848"></a>

## UE::UAF::Debug::FDebugDraw::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 55 · prototype

```
void UE::UAF::Debug::FDebugDraw::SetEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0337.md#sym-336256)

Комментарий исходника

```
Enable/disable debug drawing
Enqueues a render command to update the enabled state
```

<a id="sym-335849"></a>

## UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::FCustomSceneProxyDesc

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 60 · prototype

```
UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::FCustomSceneProxyDesc(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0337.md#sym-336250)

<a id="sym-335850"></a>

## UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::GetUsedMaterials

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 63 · function

```
void UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-335851"></a>

## UE::UAF::Debug::FDebugDraw::CalcBounds

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 68 · prototype

```
void UE::UAF::Debug::FDebugDraw::CalcBounds()
```

[Разбор связанной реализации](symbols-0337.md#sym-336258)

<a id="sym-335852"></a>

## UE::UAF::Debug::FDebugDraw::RemovePrimitive

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextDebugDraw.h, строка 71 · prototype

```
void UE::UAF::Debug::FDebugDraw::RemovePrimitive()
```

[Разбор связанной реализации](symbols-0337.md#sym-336252)

Комментарий исходника

```
Unregister the primitive from the RT
```

<a id="sym-335853"></a>

## FAnimNextExecuteContext::FAnimNextExecuteContext

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 26 · prototype

```
FAnimNextExecuteContext::FAnimNextExecuteContext()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-335854"></a>

## FAnimNextExecuteContext::Copy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 28 · function

```
void FAnimNextExecuteContext::Copy(const FRigVMExecuteContext * InOtherContext)
```

AST · строки 28–34

```
30 Вызывает Super::Copy(InOtherContext)
32 Объявляет — const FAnimNextExecuteContext* OtherContext = static_cast<const FAnimNextExecuteContext*>(InOtherContext);
33 Записывает в ContextData значение OtherContext->ContextData
```

<a id="sym-335855"></a>

## FAnimNextExecuteContext::Log

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 36 · function

```
void FAnimNextExecuteContext::Log(const FRigVMLogSettings & InLogSettings,const FString & InMessage) const
```

AST · строки 36–57

```
38 Если (RuntimeSettings.LogFunction.IsValid())
40   Вызывает (*RuntimeSettings.LogFunction)(InLogSettings, this, InMessage)
42 Иначе
44   Если (InLogSettings.Severity == EMessageSeverity::Error)
46     Вызывает UE_LOGFMT(LogAnimation, Error, "{FunctionName}: {Message} [Actor: {ActorPath}]", GetFunctionName(), InMessage, FSoftObjectPath(GetOwningActor()))
48   Иначе
48     Если (InLogSettings.Severity == EMessageSeverity::Warning)
50       Вызывает UE_LOGFMT(LogAnimation, Warning, "{FunctionName}: {Message} [Actor: {ActorPath}]", GetFunctionName(), InMessage, FSoftObjectPath(GetOwningActor()))
52     Иначе
54       Вызывает UE_LOGFMT(LogAnimation, Display, "{FunctionName}: {Message} [Actor: {ActorPath}]", GetFunctionName(), InMessage, FSoftObjectPath(GetOwningActor()))
```

<a id="sym-335856"></a>

## FAnimNextExecuteContext::GetContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 61 · function

```
const ContextType & FAnimNextExecuteContext::GetContextData() const
```

Границы Ctags · строки 61–64

```
63 Возвращает ContextData.Get<ContextType>()
```

<a id="sym-335857"></a>

## FAnimNextExecuteContext::SetContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 68 · function

```
void FAnimNextExecuteContext::SetContextData(TConstStructView<FUAFScriptContextData> InContextData)
```

Выполняет присваивание ContextData из InContextData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в ContextData значение InContextData
```

<a id="sym-335858"></a>

## UE::UAF::FScopedExecuteContextData::FScopedExecuteContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 85 · prototype

```
UE::UAF::FScopedExecuteContextData::FScopedExecuteContextData()
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-335859"></a>

## UE::UAF::FScopedExecuteContextData::FScopedExecuteContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 87 · function

```
UE::UAF::FScopedExecuteContextData::FScopedExecuteContextData(FAnimNextExecuteContext & InContext,TConstStructView<FUAFScriptContextData> InContextData)
```

AST · строки 87–91

```
88 Инициализирует — : Context(InContext)
90 Вызывает Context.SetContextData(InContextData)
```

<a id="sym-335860"></a>

## UE::UAF::FScopedExecuteContextData::~FScopedExecuteContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextExecuteContext.h, строка 93 · function

```
UE::UAF::FScopedExecuteContextData::~FScopedExecuteContextData()
```

AST · строки 93–96

```
95 Вызывает Context.SetContextData(TStructView<FUAFScriptContextData>())
```

<a id="sym-335861"></a>

## UE::UAF::FAnimNextModuleImpl::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextModuleImpl.h, строка 16 · prototype

```
void UE::UAF::FAnimNextModuleImpl::StartupModule()
```

[Разбор связанной реализации](symbols-0337.md#sym-336261)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-335862"></a>

## UE::UAF::FAnimNextModuleImpl::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextModuleImpl.h, строка 17 · prototype

```
void UE::UAF::FAnimNextModuleImpl::ShutdownModule()
```

[Разбор связанной реализации](symbols-0337.md#sym-336263)

<a id="sym-335863"></a>

## UE::UAF::FAnimNextModuleImpl::RegisterAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextModuleImpl.h, строка 20 · prototype

```
void UE::UAF::FAnimNextModuleImpl::RegisterAssets()
```

[Разбор связанной реализации](symbols-0337.md#sym-336264)

<a id="sym-335864"></a>

## UE::UAF::FAnimNextModuleImpl::UnregisterAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextModuleImpl.h, строка 21 · prototype

```
void UE::UAF::FAnimNextModuleImpl::UnregisterAssets()
```

[Разбор связанной реализации](symbols-0337.md#sym-336266)

<a id="sym-335865"></a>

## UE::UAF::TPool::Emplace

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 35 · function

```
TPoolHandle<ElementType> UE::UAF::TPool::Emplace(ArgsType &&...InArgs)
```

AST · строки 35–69

```
37 Операция — SerialNumber++
38 Если (SerialNumber == 0)
41   Вызывает check(Entries.Num() == 0)
43   Операция — SerialNumber++
46 Объявляет — TPoolHandle<ElementType> Handle;
47 Записывает в Handle.SerialNumber значение SerialNumber
48 Если (HeadFreeIndex != MAX_uint32)
51   Записывает в Handle.Index значение HeadFreeIndex
52   Записывает в HeadFreeIndex значение Entries[Handle.Index].ValueOrNextFreeIndex.template Get<uint32>()
53   Объявляет — FEntry& RecycledEntry = Entries[Handle.Index];
54   Записывает в RecycledEntry.SerialNumber значение Handle.SerialNumber
55   Вызывает RecycledEntry.ValueOrNextFreeIndex.template Emplace<ElementType>(Forward<ArgsType>(InArgs)...)
57 Иначе
60   Записывает в Handle.Index значение Entries.Num()
61   Объявляет — FEntry& NewEntry = Entries.Emplace_GetRef();
62   Записывает в NewEntry.SerialNumber значение Handle.SerialNumber
63   Вызывает NewEntry.ValueOrNextFreeIndex.template Emplace<ElementType>(Forward<ArgsType>(InArgs)...)
66 Операция — NumAllocatedEntries++
68 Возвращает Handle
```

<a id="sym-335866"></a>

## UE::UAF::TPool::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 71 · function

```
void UE::UAF::TPool::Release(TPoolHandle<ElementType> InHandle,EAllowShrinking InAllowShrinking=EAllowShrinking::Default)
```

AST · строки 71–92

```
73 Если (IsValidHandle(InHandle))
75   Если (InHandle.Index == Entries.Num() - 1)
78     Вызывает Entries.Pop(InAllowShrinking)
80   Иначе
83     Объявляет — FEntry& Entry = Entries[InHandle.Index];
84     Вызывает Entry.ValueOrNextFreeIndex.template Set<uint32>(HeadFreeIndex)
85     Записывает в Entry.SerialNumber значение 0
86     Записывает в HeadFreeIndex значение InHandle.Index
89   Вызывает check(NumAllocatedEntries != 0)
90   Операция — NumAllocatedEntries--
```

<a id="sym-335867"></a>

## UE::UAF::TPool::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 94 · function

```
ElementType & UE::UAF::TPool::Get(TPoolHandle<ElementType> InHandle)
```

Границы Ctags · строки 94–98

```
96 Вызывает check(IsValidHandle(InHandle))
97 Возвращает Entries[InHandle.Index].ValueOrNextFreeIndex.template Get<ElementType>()
```

<a id="sym-335868"></a>

## UE::UAF::TPool::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 100 · function

```
const ElementType & UE::UAF::TPool::Get(TPoolHandle<ElementType> InHandle) const
```

Границы Ctags · строки 100–104

```
102 Вызывает check(IsValidHandle(InHandle))
103 Возвращает Entries[InHandle.Index].ValueOrNextFreeIndex.template Get<ElementType>()
```

<a id="sym-335869"></a>

## UE::UAF::TPool::TryGet

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 106 · function

```
ElementType * UE::UAF::TPool::TryGet(TPoolHandle<ElementType> InHandle)
```

AST · строки 106–113

```
108 Если (IsValidHandle(InHandle))
110   Возвращает &Entries[InHandle.Index].ValueOrNextFreeIndex.template Get<ElementType>()
112 Возвращает nullptr
```

<a id="sym-335870"></a>

## UE::UAF::TPool::TryGet

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 115 · function

```
const ElementType * UE::UAF::TPool::TryGet(TPoolHandle<ElementType> InHandle) const
```

AST · строки 115–122

```
117 Если (IsValidHandle(InHandle))
119   Возвращает &Entries[InHandle.Index].ValueOrNextFreeIndex.template Get<ElementType>()
121 Возвращает nullptr
```

<a id="sym-335871"></a>

## UE::UAF::TPool::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 124 · function

```
uint32 UE::UAF::TPool::Num() const
```

AST · строки 124–127

```
126 Возвращает NumAllocatedEntries
```

<a id="sym-335872"></a>

## UE::UAF::TPool::IsValidHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 129 · function

```
bool UE::UAF::TPool::IsValidHandle(TPoolHandle<ElementType> InHandle) const
```

AST · строки 129–132

```
131 Возвращает (InHandle.SerialNumber != 0 && Entries.IsValidIndex(InHandle.Index) && InHandle.SerialNumber == Entries[InHandle.Index].SerialNumber)
```

<a id="sym-335873"></a>

## UE::UAF::TPool::TIterator::TIterator

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 138 · function

```
UE::UAF::TPool::TIterator::TIterator(TPool<IteratorElementType> & InPool,uint32 StartIndex=0)
```

AST · строки 138–146

```
139 Инициализирует — : Pool(InPool) , Index(StartIndex)
142 Если (Pool.Entries.IsValidIndex(StartIndex) && Pool.Entries[StartIndex].SerialNumber == 0)
144   Вызывает Increment()
```

<a id="sym-335874"></a>

## UE::UAF::TPool::TIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 149 · function

```
TIterator & UE::UAF::TPool::TIterator::operator ++()
```

Границы Ctags · строки 149–153

```
151 Вызывает Increment()
152 Возвращает *this
```

<a id="sym-335875"></a>

## UE::UAF::TPool::TIterator::operator ++

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 154 · function

```
TIterator UE::UAF::TPool::TIterator::operator ++(int)
```

AST · строки 154–159

```
156 Объявляет — TIterator Temp(*this);
157 Вызывает Increment()
158 Возвращает Temp
```

<a id="sym-335876"></a>

## UE::UAF::TPool::TIterator::operator *

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 161 · function

```
IteratorElementType & UE::UAF::TPool::TIterator::operator *() const
```

Границы Ctags · строки 161–164

```
163 Возвращает Pool.Entries[Index].ValueOrNextFreeIndex.template Get<ElementType>()
```

<a id="sym-335877"></a>

## UE::UAF::TPool::TIterator::operator ->

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 166 · function

```
IteratorElementType * UE::UAF::TPool::TIterator::operator ->() const
```

AST · строки 166–169

```
168 Возвращает &Pool.Entries[Index].ValueOrNextFreeIndex.template Get<ElementType>()
```

<a id="sym-335878"></a>

## UE::UAF::TPool::TIterator::operator bool

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 172 · function

```
UE::UAF::TPool::TIterator::operator bool() const
```

Возвращает результат Pool.Entries.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–175

```
174 Возвращает Pool.Entries.IsValidIndex(Index)
```

<a id="sym-335879"></a>

## UE::UAF::TPool::TIterator::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 177 · function

```
bool UE::UAF::TPool::TIterator::operator ==(const TIterator & Rhs) const
```

AST · строки 177–180

```
179 Возвращает &Pool == &Rhs.Pool && Index == Rhs.Index
```

<a id="sym-335880"></a>

## UE::UAF::TPool::TIterator::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 182 · function

```
bool UE::UAF::TPool::TIterator::operator !=(const TIterator & Rhs) const
```

AST · строки 182–185

```
184 Возвращает &Pool != &Rhs.Pool || Index != Rhs.Index
```

<a id="sym-335881"></a>

## UE::UAF::TPool::TIterator::Increment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 188 · function

```
void UE::UAF::TPool::TIterator::Increment()
```

AST · строки 188–210

```
190 Цикл с условием — while(1)
192   Если (bReverse)
194     Записывает в Index значение Index == 0 ? Pool.Entries.Num() : Index - 1
196   Иначе
198     Операция — ++Index
201   Если (!Pool.Entries.IsValidIndex(Index))
203     Выходит из ближайшего цикла или switch — break;
205   Если (Pool.Entries[Index].SerialNumber != 0)
207     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-335882"></a>

## UE::UAF::TPool::begin

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 226 · function

```
RangedForIteratorType UE::UAF::TPool::begin()
```

Границы Ctags · строки 226–226

```
226 Возвращает RangedForIteratorType (*this, 0)
```

<a id="sym-335883"></a>

## UE::UAF::TPool::begin

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 227 · function

```
RangedForConstIteratorType UE::UAF::TPool::begin() const
```

Границы Ctags · строки 227–227

```
227 Возвращает RangedForConstIteratorType (*this, 0)
```

<a id="sym-335884"></a>

## UE::UAF::TPool::end

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 228 · function

```
RangedForIteratorType UE::UAF::TPool::end()
```

Границы Ctags · строки 228–228

```
228 Возвращает RangedForIteratorType (*this, Entries.Num())
```

<a id="sym-335885"></a>

## UE::UAF::TPool::end

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 229 · function

```
RangedForConstIteratorType UE::UAF::TPool::end() const
```

Границы Ctags · строки 229–229

```
229 Возвращает RangedForConstIteratorType (*this, Entries.Num())
```

<a id="sym-335886"></a>

## UE::UAF::TPool::rbegin

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 230 · function

```
RangedForReverseIteratorType UE::UAF::TPool::rbegin()
```

AST · строки 230–230

```
230 Возвращает RangedForReverseIteratorType (*this, Entries.Num())
```

<a id="sym-335887"></a>

## UE::UAF::TPool::rbegin

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 231 · function

```
RangedForConstReverseIteratorType UE::UAF::TPool::rbegin() const
```

AST · строки 231–231

```
231 Возвращает RangedForConstReverseIteratorType(*this, Entries.Num())
```

<a id="sym-335888"></a>

## UE::UAF::TPool::rend

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 232 · function

```
RangedForReverseIteratorType UE::UAF::TPool::rend()
```

Границы Ctags · строки 232–232

```
232 Возвращает RangedForReverseIteratorType (*this, 0)
```

<a id="sym-335889"></a>

## UE::UAF::TPool::rend

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/AnimNextPool.h, строка 233 · function

```
RangedForConstReverseIteratorType UE::UAF::TPool::rend() const
```

Возвращает результат RangedForConstReverseIteratorType с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–233

```
233 Возвращает RangedForConstReverseIteratorType(*this, 0)
```

<a id="sym-335890"></a>

## UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Component/SkinnedMeshComponentExtensions.h, строка 18 · prototype

```
void UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch(USkinnedMeshComponent * InComponent,const UE::UAF::FLODPoseHeap & InLODPose,TUniqueFunction<void (USkinnedMeshComponent *)> && InGameThreadCallback)
```

[Разбор связанной реализации](symbols-0337.md#sym-336372)

Комментарий исходника

```
Converts local to component space, flips buffers, updates bounds and dispatches to renderer
```

<a id="sym-335891"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::FContext::FContext

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 27 · function

```
UE::UAF::CrashReporter::FCrashReporterHandlerImpl::FContext::FContext(TNotNull<const UObject * > InOwner,TNotNull<const UObject * > InObjectOfInterest,FName InContext,uint32 InThreadID)
```

AST · строки 27–34

```
28 Инициализирует — : Owner(InOwner) , ObjectOfInterest(InObjectOfInterest) , Context(InContext) , ThreadID(InThreadID)
33 Записывает в ID значение GenerateID()
```

<a id="sym-335892"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::FContext::GenerateID

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 37 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 UE::UAF::CrashReporter::FCrashReporterHandlerImpl::FContext::GenerateID()
```

AST · строки 37–42

```
40 Объявляет — static std::atomic<uint32> IDGenerator = 0;
41 Возвращает ++IDGenerator
```

<a id="sym-335893"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PushInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 52 · function

```
uint32 UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PushInfo(TNotNull<const UObject * > InOwner,TNotNull<const UObject * > InObjectOfInterest,FName InContext)
```

AST · строки 52–56

```
54 Объявляет — UE::TScopeLock LockGuard(CriticalSection);
55 Возвращает Contexts.Emplace_GetRef(InOwner, InObjectOfInterest, InContext, FPlatformTLS::GetCurrentThreadId()).ID
```

<a id="sym-335894"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PopInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 58 · function

```
void UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PopInfo(uint32 ID)
```

AST · строки 58–69

```
60 Объявляет — UE::TScopeLock LockGuard(CriticalSection);
61 Объявляет — const int32 FoundIndex = Contexts.IndexOfByPredicate([ID](const FContext& Other) { return Other.ID == ID; });
65 Если (FoundIndex != INDEX_NONE)
67   Вызывает Contexts.RemoveAtSwap(FoundIndex)
```

<a id="sym-335895"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PopInfo::__anon9db1dae60102

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 62 · function

```
UE::UAF::CrashReporter::FCrashReporterHandlerImpl::PopInfo::__anon9db1dae60102(const FContext& Other)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [ID]
63 Возвращает Other.ID == ID
```

<a id="sym-335896"></a>

## UE::UAF::CrashReporter::FCrashReporterHandlerImpl::DumpInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 71 · function

```
void UE::UAF::CrashReporter::FCrashReporterHandlerImpl::DumpInfo(FCrashContextExtendedWriter & Writer)
```

AST · строки 71–111

```
74 Объявляет — UE::TScopeLock LockGuard(CriticalSection);
76 Цикл — for (int32 Index = 0; Index < Contexts.Num(); ++Index)
78   Объявляет — const FContext& Context = Contexts[Index];
79   Вызывает Builder.Reset()
81   Если (const UObject* Owner = Context.Owner.Get())
83     Вызывает Owner->GetFullName(Builder)
85   Иначе
87     Вызывает Builder.Append(TEXT("<Invalid>"))
90   Если (const UObject* ObjectOfInterest = Context.ObjectOfInterest.Get())
92     Вызывает ObjectOfInterest->GetFullName(Builder)
94   Иначе
96     Вызывает Builder.Append(TEXT("<Invalid>"))
99   Операция — Builder << TEXT('\n')
100   Операция — Builder << Context.Context
102   Операция — Builder << TEXT('\n')
103   Операция — Builder << Context.ThreadID
106   Объявляет — constexpr int32 BufferSize = 16;
107   Объявляет — TCHAR Identifier[BufferSize];
108   Вызывает FCString::Snprintf(Identifier, UE_ARRAY_COUNT(Identifier), TEXT("UAF%d"), Index)
109   Вызывает Writer.AddString(Identifier, Builder.ToString())
```

<a id="sym-335897"></a>

## UE::UAF::FCrashReporterHandler::Register

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 125 · function

```
void UE::UAF::FCrashReporterHandler::Register()
```

AST · строки 125–129

```
127 Записывает в CrashReporter::Instance значение MakeShared<CrashReporter::FCrashReporterHandlerImpl>()
128 Записывает в CrashReporter::AdditionalCrashContextDelegateHandle значение FGenericCrashContext::OnAdditionalCrashContextDelegate().AddSP(CrashReporter::Instance.ToSharedRef(), &CrashReporter::FCrashReporterHandlerImpl::DumpInfo)
```

<a id="sym-335898"></a>

## UE::UAF::FCrashReporterHandler::Unregister

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 131 · function

```
void UE::UAF::FCrashReporterHandler::Unregister()
```

AST · строки 131–135

```
133 Вызывает FGenericCrashContext::OnAdditionalCrashContextDelegate().Remove(CrashReporter::AdditionalCrashContextDelegateHandle)
```

<a id="sym-335899"></a>

## UE::UAF::FCrashReporterScope::FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 137 · function

```
UE::UAF::FCrashReporterScope::FCrashReporterScope(TNotNull<const UObject * > InOwner,TNotNull<const UObject * > ObjectOfInterest,FName Context)
```

AST · строки 137–145

```
139 Записывает в bWasEnabled значение bCrashHandlerEnabled
140 Если (bWasEnabled)
142   Вызывает check(CrashReporter::Instance)
143   Записывает в ID значение CrashReporter::Instance->PushInfo(InOwner, ObjectOfInterest, Context)
```

<a id="sym-335900"></a>

## UE::UAF::FCrashReporterScope::~FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.cpp, строка 147 · function

```
UE::UAF::FCrashReporterScope::~FCrashReporterScope()
```

AST · строки 147–153

```
149 Если (bWasEnabled)
151   Вызывает CrashReporter::Instance->PopInfo(ID)
```

<a id="sym-335901"></a>

## UE::UAF::FCrashReporterHandler::Register

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 14 · prototype

```
void UE::UAF::FCrashReporterHandler::Register()
```

[Разбор связанной реализации](symbols-0336.md#sym-335897)

<a id="sym-335902"></a>

## UE::UAF::FCrashReporterHandler::Unregister

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 15 · prototype

```
void UE::UAF::FCrashReporterHandler::Unregister()
```

[Разбор связанной реализации](symbols-0336.md#sym-335898)

<a id="sym-335903"></a>

## UE::UAF::FCrashReporterScope::FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 21 · prototype

```
UE::UAF::FCrashReporterScope::FCrashReporterScope(TNotNull<const UObject * > InOwner,TNotNull<const UObject * > ObjectOfInterest,FName Context)
```

[Разбор связанной реализации](symbols-0336.md#sym-335899)

<a id="sym-335904"></a>

## UE::UAF::FCrashReporterScope::~FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 22 · prototype

```
UE::UAF::FCrashReporterScope::~FCrashReporterScope()
```

[Разбор связанной реализации](symbols-0336.md#sym-335900)

<a id="sym-335905"></a>

## UE::UAF::FCrashReporterScope::FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 24 · prototype

```
UE::UAF::FCrashReporterScope::FCrashReporterScope()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-335906"></a>

## UE::UAF::FCrashReporterScope::FCrashReporterScope

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 25 · prototype

```
UE::UAF::FCrashReporterScope::FCrashReporterScope(const FCrashReporterScope &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-335907"></a>

## UE::UAF::FCrashReporterScope::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/CrashReporter/CrashReporterHandler.h, строка 26 · prototype

```
FCrashReporterScope & UE::UAF::FCrashReporterScope::operator =(const FCrashReporterScope &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-335908"></a>

## FAnimNextNativeDataInterface::FAnimNextNativeDataInterface

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/DataInterface/AnimNextNativeDataInterface.h, строка 16 · prototype

```
FAnimNextNativeDataInterface::FAnimNextNativeDataInterface()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-335909"></a>

## FAnimNextNativeDataInterface::~FAnimNextNativeDataInterface

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/DataInterface/AnimNextNativeDataInterface.h, строка 17 · prototype

```
FAnimNextNativeDataInterface::~FAnimNextNativeDataInterface()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-335910"></a>

## FAnimNextNativeDataInterface::BindToFactoryObject

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/DataInterface/AnimNextNativeDataInterface.h, строка 32 · function

```
void FAnimNextNativeDataInterface::BindToFactoryObject(const FBindToFactoryObjectContext & InContext)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-335911"></a>

## FAnimNextNativeDataInterface::GetUpgradeTraitStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/DataInterface/AnimNextNativeDataInterface.h, строка 35 · function

```
const UScriptStruct * FAnimNextNativeDataInterface::GetUpgradeTraitStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-335912"></a>

## UE::UAF::FSystemBuilderContext::Build

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Factory/SystemBuilderContext.h, строка 29 · prototype

```
UE_API const UUAFSystem * UE::UAF::FSystemBuilderContext::Build()
```

[Разбор связанной реализации](symbols-0337.md#sym-336394)

Комментарий исходника

```
Builds a system using the populated ComponentStructs & VariableStructs
```

<a id="sym-335913"></a>

## FAnimNextGraphReferencePose::FAnimNextGraphReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/AnimNext_LODPose.h, строка 20 · prototype

```
FAnimNextGraphReferencePose::FAnimNextGraphReferencePose()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-335914"></a>

## FAnimNextGraphReferencePose::FAnimNextGraphReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/AnimNext_LODPose.h, строка 22 · function

```
FAnimNextGraphReferencePose::FAnimNextGraphReferencePose(UE::UAF::FDataHandle & InReferencePose)
```

AST · строки 22–25

```
23 Инициализирует — : ReferencePose(InReferencePose)
24 Пустое тело функции.
```

<a id="sym-335915"></a>

## FAnimNextGraphLODPose::CopyPose

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/AnimNext_LODPose.h, строка 49 · prototype

```
UE_API void FAnimNextGraphLODPose::CopyPose(const UE::UAF::FLODPoseHeap & InSourcePose,const FBlendedHeapCurve & InSourceCurves,const UE::Anim::FHeapAttributeContainer & InSourceAttributes,UE::UAF::FLODPoseHeap & OutTargetPose,FBlendedHeapCurve & OutTargetCurves,UE::Anim::FHeapAttributeContainer & OutTargetAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336465)

Комментарий исходника

```
Copy source pose into target pose, automatically remapping bones and attributes if skeletons differ.
Curves are always copied directly (no skeleton dependency).
```

<a id="sym-335916"></a>

## FAnimNextGraphLODPose::CopyFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/AnimNext_LODPose.h, строка 54 · prototype

```
UE_API void FAnimNextGraphLODPose::CopyFrom(const UE::UAF::FLODPoseHeap & InPose,const FBlendedHeapCurve & InCurves,const UE::Anim::FHeapAttributeContainer & InAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336466)

Комментарий исходника

```
Copy from individual source components, automatically remapping bones and attributes via FRemapPoseDataPool if skeletons differ.
```

<a id="sym-335917"></a>

## FAnimNextGraphLODPose::CopyFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/AnimNext_LODPose.h, строка 57 · prototype

```
UE_API void FAnimNextGraphLODPose::CopyFrom(const FAnimNextGraphLODPose & Source)
```

[Разбор связанной реализации](symbols-0337.md#sym-336467)

Комментарий исходника

```
Copy from source, automatically remapping bones and attributes via FRemapPoseDataPool if skeletons differ.
```

<a id="sym-335918"></a>

## FRigUnit_AnimNextBeginExecution::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextBeginExecution.h, строка 19 · prototype

```
FRigUnit_AnimNextBeginExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-335919"></a>

## FRigUnit_AnimNextBeginExecution::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextBeginExecution.h, строка 22 · function

```
FName FRigUnit_AnimNextBeginExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-335920"></a>

## FRigUnit_AnimNextBeginExecution::CanOnlyExistOnce

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextBeginExecution.h, строка 23 · function

```
bool FRigUnit_AnimNextBeginExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-335921"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.h, строка 19 · prototype

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-335922"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.h, строка 22 · prototype

```
void FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose(USkeletalMeshComponent * InOutputComponent,const FAnimNextGraphLODPose & InPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336477)

<a id="sym-335923"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.h, строка 24 · function

```
FString FRigUnit_AnimNextWriteSkeletalMeshComponentPose::GetUnitSubTitle() const
```

Возвращает результат TEXT с аргументами "Skeletal Mesh Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Skeletal Mesh Component")
```

<a id="sym-335924"></a>

## FRigUnit_UAFWriteInstancedSkinnedMeshPose::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_UAFWriteInstancedSkinnedMeshPose.h, строка 20 · prototype

```
FRigUnit_UAFWriteInstancedSkinnedMeshPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-335925"></a>

## FRigUnit_UAFWriteInstancedSkinnedMeshPose::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_UAFWriteInstancedSkinnedMeshPose.h, строка 23 · function

```
FString FRigUnit_UAFWriteInstancedSkinnedMeshPose::GetUnitSubTitle() const
```

Возвращает результат TEXT с аргументами "Skeletal Mesh Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Skeletal Mesh Component")
```

<a id="sym-335926"></a>

## FRigUnit_UAFWriteSystemOutput::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigUnit_UAFWriteSystemOutput.h, строка 20 · prototype

```
FRigUnit_UAFWriteSystemOutput::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-335927"></a>

## FRigVMTrait_AnimNextPublicVariables::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigVMTrait_AnimNextPublicVariables.h, строка 31 · prototype

```
UE_API FString FRigVMTrait_AnimNextPublicVariables::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336508)

<a id="sym-335928"></a>

## FRigVMTrait_AnimNextPublicVariables::GetProgrammaticPins

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigVMTrait_AnimNextPublicVariables.h, строка 32 · prototype

```
UE_API void FRigVMTrait_AnimNextPublicVariables::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336509)

<a id="sym-335929"></a>

## FRigVMTrait_AnimNextPublicVariables::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/RigVMTrait_AnimNextPublicVariables.h, строка 33 · prototype

```
UE_API bool FRigVMTrait_AnimNextPublicVariables::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336510)

<a id="sym-335930"></a>

## FUAFSystemOutputComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 35 · function

```
FUAFSystemOutputComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT() const
```

Границы Ctags · строки 35–41

```
40 Возвращает RefPose
```

<a id="sym-335931"></a>

## FUAFSystemOutputComponent::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 44 · function

```
int32 FUAFSystemOutputComponent::GetLOD() const
```

AST · строки 44–47

```
46 Возвращает LOD
```

<a id="sym-335932"></a>

## FUAFSystemOutputComponent::GetSkeletalMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 50 · function

```
USkeletalMesh * FUAFSystemOutputComponent::GetSkeletalMesh() const
```

AST · строки 50–53

```
52 Возвращает Mesh
```

<a id="sym-335933"></a>

## FUAFSystemOutputComponent::GetSkeletalMeshComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 56 · function

```
USkeletalMeshComponent * FUAFSystemOutputComponent::GetSkeletalMeshComponent() const
```

AST · строки 56–59

```
58 Возвращает MeshComponent
```

<a id="sym-335934"></a>

## FUAFSystemOutputComponent::RemapLODPoseToOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 66 · prototype

```
UE_API void FUAFSystemOutputComponent::RemapLODPoseToOutput(const FAnimNextGraphLODPose & InInputPose,FAnimNextGraphLODPose & InOutputPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336517)

Комментарий исходника

```
Helper function used to remap a LOD pose to the output pose's refpose
Temporary until the value runtime is ready
```

<a id="sym-335935"></a>

## FUAFSystemOutputComponent::OnBeginExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 70 · prototype

```
UE_API void FUAFSystemOutputComponent::OnBeginExecution(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336511)

Комментарий исходника

```
FUAFModuleInstanceComponent interface
```

<a id="sym-335936"></a>

## FUAFSystemOutputComponent::WriteOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 74 · prototype

```
void FUAFSystemOutputComponent::WriteOutput(const FUAFValueBundle & InValue)
```

[Разбор связанной реализации](symbols-0337.md#sym-336512)

Комментарий исходника

```
Write the output
@param    InValue    The value to write
```

<a id="sym-335937"></a>

## FUAFSystemOutputComponent::GenerateRenderData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 84 · prototype

```
UE_API bool FUAFSystemOutputComponent::GenerateRenderData(uint32 InSerialNumber,FReadOutputFunc InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336513)

Комментарий исходника

```
Generate the pose etc. for rendering by a mesh.
If the serial numbers differ, a callback to the InFunction occurs, otherwise the call is skipped.
If the supplied serial number matches the one held in this component, then the pose is assumed to have not been written, so no work needs to occur
If the serial number supplied is zero, then the GenerateRenderData call will always be made
InFunction can also be skipped if other invariants are not satisfied (e.g. null or mismatched mesh)
@param    InSerialNumber    The current serial number that the reader holds
@param    InFunction        Function that will be called if conditions are met
@return true if the read was successful (i.e. the serial numbers were mismatched)
```

<a id="sym-335938"></a>

## FUAFSystemOutputComponent::ReadOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 93 · prototype

```
UE_API bool FUAFSystemOutputComponent::ReadOutput(uint32 InSerialNumber,FReadOutputFunc InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336514)

Комментарий исходника

```
Read the output value etc. for internal UAF use
If the serial numbers differ, a callback to the InFunction occurs, otherwise the call is skipped.
If the supplied serial number matches the one held in this component, then the pose is assumed to have not been written, so no work needs to occur
If the serial number supplied is zero, then the GenerateRenderData call will always be made
@param    InSerialNumber    The current serial number that the reader holds
@param    InFunction        Function that will be called if conditions are met
@return true if the read was successful (i.e. the serial numbers were mismatched)
```

<a id="sym-335939"></a>

## FUAFSystemOutputComponent::BindSystemOutputAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 96 · prototype

```
UE_API void FUAFSystemOutputComponent::BindSystemOutputAdapter(UE::UAF::ISystemOutputAdapter & InSystemOutputAdapter)
```

[Разбор связанной реализации](symbols-0337.md#sym-336515)

Комментарий исходника

```
Called to bind this component to a specific system output adapter (e.g. mesh component)
```

<a id="sym-335940"></a>

## FUAFSystemOutputComponent::UnbindSystemOutputAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Graph/UAFSystemOutputComponent.h, строка 99 · prototype

```
UE_API void FUAFSystemOutputComponent::UnbindSystemOutputAdapter()
```

[Разбор связанной реализации](symbols-0337.md#sym-336516)

Комментарий исходника

```
Unbinds from any system output adapter we are currently bound to
```

<a id="sym-335941"></a>

## FAnimNextActorComponentReferenceComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextActorComponentReferenceComponent.h, строка 19 · prototype

```
FAnimNextActorComponentReferenceComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

[Одноимённые определения макроса](macros.md#macro-381)

<a id="sym-335942"></a>

## FAnimNextModuleContextData::FAnimNextModuleContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleContextData.h, строка 18 · prototype

```
FAnimNextModuleContextData::FAnimNextModuleContextData()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-335943"></a>

## FAnimNextModuleContextData::FAnimNextModuleContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleContextData.h, строка 20 · prototype

```
FAnimNextModuleContextData::FAnimNextModuleContextData(FAnimNextModuleInstance & InInstance,FName InEventName,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336529)

<a id="sym-335944"></a>

## FAnimNextModuleContextData::GetObject

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleContextData.h, строка 23 · prototype

```
UObject * FAnimNextModuleContextData::GetObject() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336530)

Комментарий исходника

```
Get the object that the module instance is bound to, if any
```

<a id="sym-335945"></a>

## FAnimNextModuleContextData::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleContextData.h, строка 26 · prototype

```
FAnimNextModuleInstance & FAnimNextModuleContextData::GetModuleInstance() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336531)

Комментарий исходника

```
Get the currently executing module.
```

<a id="sym-335946"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 68 · prototype

```
FAnimNextModuleInstance::FAnimNextModuleInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336533)

<a id="sym-335947"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 71 · prototype

```
UE_API FAnimNextModuleInstance::FAnimNextModuleInstance(const UUAFSystem * InModule,EAnimNextModuleInitMethod InInitMethod)
```

[Разбор связанной реализации](symbols-0337.md#sym-336534)

Комментарий исходника

```
Standalone constructor
```

<a id="sym-335948"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 76 · prototype

```
UE_API FAnimNextModuleInstance::FAnimNextModuleInstance(const UUAFSystem * InModule,UObject * InObject,EAnimNextModuleInitMethod InInitMethod)
```

[Разбор связанной реализации](symbols-0337.md#sym-336535)

Комментарий исходника

```
Standalone constructor, UObject host
```

<a id="sym-335949"></a>

## FAnimNextModuleInstance::~FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 81 · prototype

```
UE_API FAnimNextModuleInstance::~FAnimNextModuleInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336536)

<a id="sym-335950"></a>

## FAnimNextModuleInstance::IsEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 84 · prototype

```
bool FAnimNextModuleInstance::IsEnabled() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336544)

Комментарий исходника

```
Checks to see if this entry is ticking
```

<a id="sym-335951"></a>

## FAnimNextModuleInstance::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 87 · prototype

```
void FAnimNextModuleInstance::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0337.md#sym-336545)

Комментарий исходника

```
Enables/disables the ticking of this entry
```

<a id="sym-335952"></a>

## FAnimNextModuleInstance::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 91 · prototype

```
UE_API void FAnimNextModuleInstance::QueueInputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0337.md#sym-336542)

Комментарий исходника

```
Queues an input trait event
Input events will be processed in the next graph update after they are queued
```

<a id="sym-335953"></a>

## FAnimNextModuleInstance::QueueOutputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 95 · prototype

```
UE_API void FAnimNextModuleInstance::QueueOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0337.md#sym-336543)

Комментарий исходника

```
Queues an output trait event
Output events will be processed at the end of the schedule tick
```

<a id="sym-335954"></a>

## FAnimNextModuleInstance::GetObject

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 98 · function

```
UObject * FAnimNextModuleInstance::GetObject() const
```

AST · строки 98–98

```
98 Возвращает Object
```

<a id="sym-335955"></a>

## FAnimNextModuleInstance::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 101 · prototype

```
const UUAFSystem * FAnimNextModuleInstance::GetSystem() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336550)

Комментарий исходника

```
Get the system that this instance represents
```

<a id="sym-335956"></a>

## FAnimNextModuleInstance::GetDebugDrawInterface

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 105 · prototype

```
UE_API FRigVMDrawInterface * FAnimNextModuleInstance::GetDebugDrawInterface()
```

[Разбор связанной реализации](symbols-0337.md#sym-336552)

Комментарий исходника

```
Get the debug draw interface
```

<a id="sym-335957"></a>

## FAnimNextModuleInstance::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 108 · prototype

```
UE_API void FAnimNextModuleInstance::ShowDebugDrawing(bool bInShowDebugDrawing)
```

[Разбор связанной реализации](symbols-0337.md#sym-336553)

Комментарий исходника

```
Set whether to show the module's debug drawing instructions in the viewport
```

<a id="sym-335958"></a>

## FAnimNextModuleInstance::RunTaskOnGameThread

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 112 · prototype

```
UE_API void FAnimNextModuleInstance::RunTaskOnGameThread(TUniqueFunction<void (void)> && InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336554)

Комментарий исходника

```
Run a simple task on the GT via FFunctionGraphTask::CreateAndDispatchWhenReady
```

<a id="sym-335959"></a>

## FAnimNextModuleInstance::FindTickFunctionByName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 115 · prototype

```
UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindTickFunctionByName(FName InEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336555)

Комментарий исходника

```
Find the tick function for the specified event
```

<a id="sym-335960"></a>

## FAnimNextModuleInstance::FindTickFunctionByName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 116 · prototype

```
const UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindTickFunctionByName(FName InEventName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336556)

<a id="sym-335961"></a>

## FAnimNextModuleInstance::FindFirstUserTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 119 · prototype

```
UE_API UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindFirstUserTickFunction()
```

[Разбор связанной реализации](symbols-0337.md#sym-336568)

Комментарий исходника

```
Find the first 'user' tick function
```

<a id="sym-335962"></a>

## FAnimNextModuleInstance::FindLastUserTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 122 · prototype

```
UE_API UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindLastUserTickFunction()
```

[Разбор связанной реализации](symbols-0337.md#sym-336570)

Комментарий исходника

```
Find the last 'user' tick function
```

<a id="sym-335963"></a>

## FAnimNextModuleInstance::RunScriptEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 125 · prototype

```
UE_API void FAnimNextModuleInstance::RunScriptEvent(const UE::UAF::FScriptEvent & InEvent,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336564)

Комментарий исходника

```
Run the specified script event using a module context
```

<a id="sym-335964"></a>

## FAnimNextModuleInstance::RunScriptEventByName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 128 · prototype

```
UE_API void FAnimNextModuleInstance::RunScriptEventByName(FName InEventName,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336565)

Комментарий исходника

```
Run the specified script event using a module context, using name lookup alone (slower)
```

<a id="sym-335965"></a>

## FAnimNextModuleInstance::GetWorldType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 131 · function

```
EWorldType::Type FAnimNextModuleInstance::GetWorldType() const
```

AST · строки 131–131

```
131 Возвращает WorldType
```

<a id="sym-335966"></a>

## FAnimNextModuleInstance::GetTickFunctions

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 134 · prototype

```
UE_API TArrayView<UE::UAF::FModuleEventTickFunction> FAnimNextModuleInstance::GetTickFunctions()
```

[Разбор связанной реализации](symbols-0337.md#sym-336566)

Комментарий исходника

```
Get tick functions for this module instance
```

<a id="sym-335967"></a>

## FAnimNextModuleInstance::GetReference

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 137 · prototype

```
UE_API FUAFWeakSystemReference FAnimNextModuleInstance::GetReference() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336567)

Комментарий исходника

```
Get a weak, non-owning reference to this instance
```

<a id="sym-335968"></a>

## FAnimNextModuleInstance::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 141 · function

```
void FAnimNextModuleInstance::QueueTask(UE::UAF::FUniqueSystemTask && InTaskFunction)
```

AST · строки 141–144

```
143 Вызывает QueueTask(FName(), MoveTemp(InTaskFunction), UE::UAF::ETaskRunLocation::Before)
```

<a id="sym-335969"></a>

## FAnimNextModuleInstance::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 150 · prototype

```
UE_API void FAnimNextModuleInstance::QueueTask(FName InEventName,UE::UAF::FUniqueSystemTask && InTaskFunction,UE::UAF::ETaskRunLocation InLocation=UE::UAF::ETaskRunLocation::Before)
```

[Разбор связанной реализации](symbols-0337.md#sym-336572)

Комментарий исходника

```
Queue a task to run at a particular system event
@param	InEventName			The event in the system to run the supplied task relative to. If this is NAME_None or not found then the first 'user' event will be used.
@param	InTaskFunction		The function to run
@param	InLocation			Where to run the task, before or after
```

<a id="sym-335970"></a>

## FAnimNextModuleInstance::Trace

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 154 · prototype

```
UE_API void FAnimNextModuleInstance::Trace()
```

[Разбор связанной реализации](symbols-0337.md#sym-336549)

Комментарий исходника

```
trace this module if it hasn't already been traced this frame
```

<a id="sym-335971"></a>

## FAnimNextModuleInstance::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 160 · prototype

```
UE_API void FAnimNextModuleInstance::Initialize(const FUAFSystemFactoryParams & InFactoryParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336537)

Комментарий исходника

```
Setup the entry
Note that we perform initialization in two phases because we may need to access weak references to 'this' during initialization
```

<a id="sym-335972"></a>

## FAnimNextModuleInstance::ResetBindingsAndInstanceData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 163 · prototype

```
void FAnimNextModuleInstance::ResetBindingsAndInstanceData()
```

[Разбор связанной реализации](symbols-0337.md#sym-336541)

Комментарий исходника

```
Clear data that binds the schedule to a runtime (e.g. tick functions) and any instance data
```

<a id="sym-335973"></a>

## FAnimNextModuleInstance::RemoveAllTickDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 166 · prototype

```
void FAnimNextModuleInstance::RemoveAllTickDependencies()
```

[Разбор связанной реализации](symbols-0337.md#sym-336540)

Комментарий исходника

```
Remove all of our tick function's dependencies
```

<a id="sym-335974"></a>

## FAnimNextModuleInstance::CopyProxyVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 169 · prototype

```
void FAnimNextModuleInstance::CopyProxyVariables()
```

[Разбор связанной реализации](symbols-0337.md#sym-336548)

Комментарий исходника

```
Flip proxy variable buffers then copy any dirty values
```

<a id="sym-335975"></a>

## FAnimNextModuleInstance::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 173 · prototype

```
void FAnimNextModuleInstance::OnCompileJobFinished()
```

[Разбор связанной реализации](symbols-0337.md#sym-336551)

Комментарий исходника

```
Resets internal state if the module we are bound to is recompiled in editor
```

<a id="sym-335976"></a>

## FAnimNextModuleInstance::BeginExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 177 · prototype

```
void FAnimNextModuleInstance::BeginExecution(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336557)

Комментарий исходника

```
Call module components' OnBeginExecution extension point
```

<a id="sym-335977"></a>

## FAnimNextModuleInstance::EndExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 180 · prototype

```
void FAnimNextModuleInstance::EndExecution(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336558)

Комментарий исходника

```
Give the module components a chance to handle events and call their OnEndExecution extension point
```

<a id="sym-335978"></a>

## FAnimNextModuleInstance::RaiseTraitEvents

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 184 · prototype

```
void FAnimNextModuleInstance::RaiseTraitEvents(const UE::UAF::FTraitEventList & EventList)
```

[Разбор связанной реализации](symbols-0337.md#sym-336559)

Комментарий исходника

```
Handles trait events at the module level.
Called in the module end tick function before any events are dispatched.
```

<a id="sym-335979"></a>

## FAnimNextModuleInstance::SetProxyVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 187 · prototype

```
EPropertyBagResult FAnimNextModuleInstance::SetProxyVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336560)

Комментарий исходника

```
Set the value of the specified variable via the proxy double-buffer. Called from any thread.
```

<a id="sym-335980"></a>

## FAnimNextModuleInstance::WriteProxyVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 190 · prototype

```
EPropertyBagResult FAnimNextModuleInstance::WriteProxyVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336561)

Комментарий исходника

```
Accesses value of the specified variable via the proxy double-buffer. Called from any thread.
```

<a id="sym-335981"></a>

## FAnimNextModuleInstance::ReadVariableFromExternal

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 200 · prototype

```
EPropertyBagResult FAnimNextModuleInstance::ReadVariableFromExternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336562)

Комментарий исходника

```
Access a variable's value given its reference via a raw memory view.
This performs non-recursive locks on the system instance to ensure that concurrent access is respected, so care must be taken calling this from
animation worker tasks as deadlocks can occur.
Type must match strictly, no conversions are performed.
@param	InVariable			The variable to get the value of
@param	InType				The type of the variable
@param	InFunction			Function that will be called if no errors occur
@return see EPropertyBagResult
```

<a id="sym-335982"></a>

## FAnimNextModuleInstance::ReadComponentFromExternal

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 206 · prototype

```
bool FAnimNextModuleInstance::ReadComponentFromExternal(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336563)

Комментарий исходника

```
Access the supplied system component for reading. Component will not be lazily created.
@param	InComponentType		The type of the component we want ot access
@param	InFunction			Function that will be called to access the struct
@return true if the struct was available, otherwise false
```

<a id="sym-335983"></a>

## FAnimNextModuleInstance::TransitionToInitState

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 293 · prototype

```
void FAnimNextModuleInstance::TransitionToInitState(EInitState InNewState)
```

[Разбор связанной реализации](symbols-0337.md#sym-336546)

Комментарий исходника

```
Transition to the specified init state, verifying that the current state is valid
```

<a id="sym-335984"></a>

## FAnimNextModuleInstance::TransitionToRunState

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextModuleInstance.h, строка 296 · prototype

```
void FAnimNextModuleInstance::TransitionToRunState(ERunState InNewState)
```

[Разбор связанной реализации](symbols-0337.md#sym-336547)

Комментарий исходника

```
Transition to the specified run state, verifying that the current state is valid
```

<a id="sym-335985"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::FAnimNextSkeletalMeshComponentReferenceComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextSkeletalMeshComponentReferenceComponent.h, строка 17 · prototype

```
UE_API FAnimNextSkeletalMeshComponentReferenceComponent::FAnimNextSkeletalMeshComponentReferenceComponent()
```

[Разбор связанной реализации](symbols-0337.md#sym-336575)

<a id="sym-335986"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::GetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextSkeletalMeshComponentReferenceComponent.h, строка 19 · prototype

```
UE_API USkeletalMeshComponent * FAnimNextSkeletalMeshComponentReferenceComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336577)

<a id="sym-335987"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/AnimNextSkeletalMeshComponentReferenceComponent.h, строка 23 · prototype

```
void FAnimNextSkeletalMeshComponentReferenceComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336576)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-335988"></a>

## UE::UAF::FModuleEventTickFunction::FModuleEventTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 31 · function

```
UE::UAF::FModuleEventTickFunction::FModuleEventTickFunction()
```

AST · строки 31–37

```
33 Записывает в ModuleInstance значение nullptr
34 Записывает в bCanEverTick значение true
35 Записывает в bStartWithTickEnabled значение true
36 Записывает в bRunOnAnyThread значение true
```

<a id="sym-335989"></a>

## UE::UAF::FModuleEventTickFunction::ExecuteTick

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 40 · prototype

```
void UE::UAF::FModuleEventTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0337.md#sym-336588)

Комментарий исходника

```
FTickFunction interface
```

<a id="sym-335990"></a>

## UE::UAF::FModuleEventTickFunction::DiagnosticMessage

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 41 · prototype

```
FString UE::UAF::FModuleEventTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0337.md#sym-336598)

<a id="sym-335991"></a>

## UE::UAF::FModuleEventTickFunction::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 43 · prototype

```
void UE::UAF::FModuleEventTickFunction::Initialize(float DeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336584)

<a id="sym-335992"></a>

## UE::UAF::FModuleEventTickFunction::ExecuteBindings_WT

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 44 · prototype

```
void UE::UAF::FModuleEventTickFunction::ExecuteBindings_WT(float DeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336585)

<a id="sym-335993"></a>

## UE::UAF::FModuleEventTickFunction::Run

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 45 · prototype

```
void UE::UAF::FModuleEventTickFunction::Run(float DeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336590)

<a id="sym-335994"></a>

## UE::UAF::FModuleEventTickFunction::EndTick

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 46 · prototype

```
void UE::UAF::FModuleEventTickFunction::EndTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336586)

<a id="sym-335995"></a>

## UE::UAF::FModuleEventTickFunction::InitializeAndRunModule

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 51 · prototype

```
void UE::UAF::FModuleEventTickFunction::InitializeAndRunModule(FAnimNextModuleInstance & InModuleInstance)
```

[Разбор связанной реализации](symbols-0337.md#sym-336591)

Комментарий исходника

```
Called standalone to run a whole module's init & work in one call. Expensive and editor only.
Intended to be used outside of a ticking context, such as a non-ticking world or forced initialization.
```

<a id="sym-335996"></a>

## UE::UAF::FModuleEventTickFunction::AddSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 54 · prototype

```
void UE::UAF::FModuleEventTickFunction::AddSubsequent(UObject * InObject,FTickFunction & InTickFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336592)

<a id="sym-335997"></a>

## UE::UAF::FModuleEventTickFunction::RemoveSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 55 · prototype

```
void UE::UAF::FModuleEventTickFunction::RemoveSubsequent(UObject * InObject,FTickFunction & InTickFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336594)

<a id="sym-335998"></a>

## UE::UAF::FModuleEventTickFunction::RemoveAllExternalSubsequents

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 56 · prototype

```
void UE::UAF::FModuleEventTickFunction::RemoveAllExternalSubsequents()
```

[Разбор связанной реализации](symbols-0337.md#sym-336596)

<a id="sym-335999"></a>

## UE::UAF::FModuleEventTickFunction::InitializeBatchedWork

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 57 · prototype

```
void UE::UAF::FModuleEventTickFunction::InitializeBatchedWork(class UWorld * World)
```

[Разбор связанной реализации](symbols-0337.md#sym-336597)

<a id="sym-336000"></a>

## UE::UAF::FModuleEventTickFunction::RunTaskOnGameThread

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/ModuleTickFunction.h, строка 59 · prototype

```
void UE::UAF::FModuleEventTickFunction::RunTaskOnGameThread(TUniqueFunction<void (void)> && InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336599)

