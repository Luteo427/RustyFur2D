# Записи 513001–514000

[По модулям](README.md) · [Предыдущий том](symbols-0513.md) · [Следующий том](symbols-0515.md)

<a id="sym-513001"></a>

## UMoviePipelineEdGraph::CreateLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 40 · prototype

```
void UMoviePipelineEdGraph::CreateLinks(UMoviePipelineEdGraphNodeBase * InGraphNode,bool bCreateInboundLinks,bool bCreateOutboundLinks)
```

[Разбор связанной реализации](symbols-0513.md#sym-512991)

Комментарий исходника

```
Creates the links/edges between nodes in the graph
```

<a id="sym-513002"></a>

## UMoviePipelineEdGraph::ReconstructGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 43 · prototype

```
void UMoviePipelineEdGraph::ReconstructGraph()
```

[Разбор связанной реализации](symbols-0513.md#sym-512992)

Комментарий исходника

```
Completely reconstruct the graph. This is a big hammer and should be used sparingly.
```

<a id="sym-513003"></a>

## UMoviePipelineEdGraph::CreateLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 46 · prototype

```
void UMoviePipelineEdGraph::CreateLinks(UMoviePipelineEdGraphNodeBase * InGraphNode,bool bCreateInboundLinks,bool bCreateOutboundLinks,const TMap<UMovieGraphNode *,UMoviePipelineEdGraphNodeBase * > & RuntimeNodeToEdNodeMap)
```

[Разбор связанной реализации](symbols-0513.md#sym-512993)

<a id="sym-513004"></a>

## UMoviePipelineEdGraph::OnGraphConfigChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 53 · prototype

```
void UMoviePipelineEdGraph::OnGraphConfigChanged()
```

[Разбор связанной реализации](symbols-0513.md#sym-512995)

Комментарий исходника

```
Handler which deals with changes made to the runtime graph. This will most likely be replaced with more specific
handlers in the future when the graph is more fully-featured.
```

<a id="sym-513005"></a>

## UMoviePipelineEdGraph::OnGraphNodesDeleted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 56 · prototype

```
void UMoviePipelineEdGraph::OnGraphNodesDeleted(TArray<UMovieGraphNode * > DeletedNodes)
```

[Разбор связанной реализации](symbols-0513.md#sym-512996)

Комментарий исходника

```
Handler which deals with deleted nodes in the runtime graph. The GUIDs provided are those of the deleted runtime nodes.
```

<a id="sym-513006"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 64 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

Комментарий исходника

```
Create a new editor node of type T from the given runtime node.
```

<a id="sym-513007"></a>

## FMovieEdGraphConnectionDrawingPolicy::FMovieEdGraphConnectionDrawingPolicy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphConnectionPolicy.cpp, строка 9 · function

```
FMovieEdGraphConnectionDrawingPolicy::FMovieEdGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 9–14

```
11 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , MovieEdGraph(CastChecked<UMoviePipelineEdGraph>(InGraphObj))
13 Пустое тело функции.
```

<a id="sym-513008"></a>

## FMovieEdGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphConnectionPolicy.cpp, строка 16 · function

```
void FMovieEdGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 16–33

```
18 Если (!MovieEdGraph)
20   Завершает вызов без значения
23 Объявляет — const UMovieGraphSchema* Schema = CastChecked<UMovieGraphSchema>(MovieEdGraph->GetSchema());
25 Записывает в Params.AssociatedPin1 значение OutputPin
26 Записывает в Params.AssociatedPin2 значение InputPin
27 Записывает в Params.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
29 Если (OutputPin->PinType.PinCategory == UMovieGraphSchema::PC_Branch)
31   Записывает в Params.WireThickness значение Settings->DefaultExecutionWireThickness
```

<a id="sym-513009"></a>

## FMovieEdGraphConnectionDrawingPolicy::FMovieEdGraphConnectionDrawingPolicy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphConnectionPolicy.h, строка 14 · prototype

```
FMovieEdGraphConnectionDrawingPolicy::FMovieEdGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-0514.md#sym-513007)

<a id="sym-513010"></a>

## FMovieEdGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphConnectionPolicy.h, строка 17 · prototype

```
void FMovieEdGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0514.md#sym-513008)

Комментарий исходника

```
~ FMovieGraphConnectionDrawingPolicy interface
```

<a id="sym-513011"></a>

## UMoviePipelineEdGraphNodeInput::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.cpp, строка 9 · function

```
FText UMoviePipelineEdGraphNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 9–13

```
11 Объявляет — static const FText NodeTitle = LOCTEXT("InputsNodeTitle", "Inputs");
12 Возвращает NodeTitle
```

<a id="sym-513012"></a>

## UMoviePipelineEdGraphNodeInput::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.cpp, строка 15 · function

```
void UMoviePipelineEdGraphNodeInput::AllocateDefaultPins()
```

AST · строки 15–21

```
17 Если (RuntimeNode)
19   Вызывает CreatePins(/*InInputPins=*/{}, RuntimeNode->GetOutputPins())
```

<a id="sym-513013"></a>

## UMoviePipelineEdGraphNodeInput::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.h, строка 16 · prototype

```
FText UMoviePipelineEdGraphNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513011)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-513014"></a>

## UMoviePipelineEdGraphNodeInput::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.h, строка 17 · prototype

```
void UMoviePipelineEdGraphNodeInput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513012)

<a id="sym-513015"></a>

## UMoviePipelineEdGraphNodeInput::CanUserDeleteNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.h, строка 18 · function

```
bool UMoviePipelineEdGraphNodeInput::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-513016"></a>

## UMoviePipelineEdGraphNodeInput::CanDuplicateNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.h, строка 20 · function

```
bool UMoviePipelineEdGraphNodeInput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-513017"></a>

## UMoviePipelineEdGraphNodeInput::CanPasteHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphInputNode.h, строка 22 · function

```
bool UMoviePipelineEdGraphNodeInput::CanPasteHere(const UEdGraph * TargetGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-513018"></a>

## UMoviePipelineEdGraphNodeBase::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 25 · function

```
void UMoviePipelineEdGraphNodeBase::Construct(UMovieGraphNode * InRuntimeNode)
```

AST · строки 25–40

```
27 Вызывает check(InRuntimeNode)
28 Записывает в RuntimeNode значение InRuntimeNode
29 Записывает в RuntimeNode->GraphNode значение this
31 Записывает в NodePosX значение InRuntimeNode->GetNodePosX()
32 Записывает в NodePosY значение InRuntimeNode->GetNodePosY()
34 Записывает в NodeComment значение InRuntimeNode->GetNodeComment()
35 Записывает в bCommentBubblePinned значение InRuntimeNode->IsCommentBubblePinned()
36 Записывает в bCommentBubbleVisible значение InRuntimeNode->IsCommentBubbleVisible()
38 Вызывает RegisterDelegates()
39 Вызывает SetEnabledState(InRuntimeNode->IsDisabled() ? ENodeEnabledState::Disabled : ENodeEnabledState::Enabled)
```

<a id="sym-513019"></a>

## UMoviePipelineEdGraphNodeBase::PostTransacted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 42 · function

```
void UMoviePipelineEdGraphNodeBase::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 42–61

```
44 Объявляет — const TArray<FName> ChangedProperties = TransactionEvent.GetChangedProperties();
46 Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(UEdGraphNode, NodePosX)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(UEdGraphNode, NodePosY)))
49   Вызывает UpdatePosition()
52 Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(UEdGraphNode, bCommentBubblePinned)))
54   Вызывает UpdateCommentBubblePinned()
57 Если (ChangedProperties.Contains(TEXT("EnabledState")))
59   Вызывает UpdateEnableState()
```

<a id="sym-513020"></a>

## UMoviePipelineEdGraphNodeBase::GetPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 63 · function

```
FEdGraphPinType UMoviePipelineEdGraphNodeBase::GetPinType(EMovieGraphValueType ValueType,bool bIsBranch,bool bIsWildcard,const UObject * InValueTypeObject)
```

AST · строки 63–146

```
65 Объявляет — FEdGraphPinType EdPinType;
66 Вызывает EdPinType.ResetToDefaults()
68 Записывает в EdPinType.PinCategory значение NAME_None
69 Записывает в EdPinType.PinSubCategory значение NAME_None
72 Если (bIsBranch)
74   Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Branch
75   Возвращает EdPinType
79 Если (bIsWildcard)
81   Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Wildcard
82   Возвращает EdPinType
85 Выбор ветви — switch (ValueType)
87   Ветка EMovieGraphValueType::Bool
88     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Boolean
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EMovieGraphValueType::Byte
91     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Byte
92     Выходит из ближайшего цикла или switch — break;
93   Ветка EMovieGraphValueType::Int32
94     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Integer
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EMovieGraphValueType::Int64
97     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Int64
98     Выходит из ближайшего цикла или switch — break;
99   Ветка EMovieGraphValueType::Float
100     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Real
101     Записывает в EdPinType.PinSubCategory значение UMovieGraphSchema::PC_Float
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EMovieGraphValueType::Double
104     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Real
105     Записывает в EdPinType.PinSubCategory значение UMovieGraphSchema::PC_Double
106     Выходит из ближайшего цикла или switch — break;
107   Ветка EMovieGraphValueType::Name
108     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Name
109     Выходит из ближайшего цикла или switch — break;
110   Ветка EMovieGraphValueType::String
111     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_String
112     Выходит из ближайшего цикла или switch — break;
113   Ветка EMovieGraphValueType::Text
114     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Text
115     Выходит из ближайшего цикла или switch — break;
116   Ветка EMovieGraphValueType::Enum
117     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Enum
118     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EMovieGraphValueType::Struct
121     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Struct
122     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
123     Выходит из ближайшего цикла или switch — break;
124   Ветка EMovieGraphValueType::Object
125     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Object
126     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EMovieGraphValueType::SoftObject
129     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_SoftObject
130     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
131     Выходит из ближайшего цикла или switch — break;
132   Ветка EMovieGraphValueType::Class
133     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Class
134     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
135     Выходит из ближайшего цикла или switch — break;
136   Ветка EMovieGraphValueType::SoftClass
137     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_SoftClass
138     Записывает в EdPinType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UObject*>(InValueTypeObject))
139     Выходит из ближайшего цикла или switch — break;
140   Ветка default
141     Записывает в EdPinType.PinCategory значение UMovieGraphSchema::PC_Float
142     Выходит из ближайшего цикла или switch — break;
145 Возвращает EdPinType
```

<a id="sym-513021"></a>

## UMoviePipelineEdGraphNodeBase::GetPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 148 · function

```
FEdGraphPinType UMoviePipelineEdGraphNodeBase::GetPinType(const UMovieGraphPin * InPin)
```

Возвращает результат GetPinType с аргументами InPin->Properties.Type, InPin->Properties.bIsBranch, InPin->Properties.bIsWildcard, InPin->Properties.TypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает GetPinType(InPin->Properties.Type, InPin->Properties.bIsBranch, InPin->Properties.bIsWildcard, InPin->Properties.TypeObject)
```

<a id="sym-513022"></a>

## UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 153 · function

```
EMovieGraphValueType UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(const FEdGraphPinType & InPinType)
```

AST · строки 153–201

```
155 Объявляет — static const TMap<FName, EMovieGraphValueType> PinCategoryToValueType = { {UMovieGraphSchema::PC_Boolean, EMovieGraphValueType::Bool}, {UMovieGraphSchema::PC_Byte, EMovieGraphValueType::Byte}, {UMovieGraphSchema::PC_Integer, EMovieGraphValueType::Int32}, {UMovieGraphSchema::PC_Int64, EMovieGraphValueType::Int64}, {UMovieGraphSchema::PC_Float, EMovieGraphValueType::Float}, {UMovieGraphSchema::PC_Double, EMovieGraphValueType::Double}, {UMovieGraphSchema::PC_Name, EMovieGraphValueType::Name}, {UMovieGraphSchema::PC_String, EMovieGraphValueType::String}, {UMovieGraphSchema::PC_Text, EMovieGraphValueType::Text}, {UMovieGraphSchema::PC_Enum, EMovieGraphValueType::Enum}, {UMovieGraphSchema::PC_Struct, EMovieGraphValueType::Struct}, {UMovieGraphSchema::PC_Object, EMovieGraphValueType::Object}, {UMovieGraphSchema::PC_SoftObject, EMovieGraphValueType::SoftObject}, {UMovieGraphSchema::PC_Class, EMovieGraphValueType::Class}, {UMovieGraphSchema::PC_SoftClass, EMovieGraphValueType::SoftClass} };
175 Если (Cast<UEnum>(InPinType.PinSubCategoryObject))
177   Возвращает EMovieGraphValueType::Enum
181 Если (InPinType.PinCategory == UMovieGraphSchema::PC_Real)
183   Если (InPinType.PinSubCategory == UMovieGraphSchema::PC_Float)
185     Возвращает EMovieGraphValueType::Float
188   Если (InPinType.PinSubCategory == UMovieGraphSchema::PC_Double)
190     Возвращает EMovieGraphValueType::Double
194 Если (const EMovieGraphValueType* FoundValueType = PinCategoryToValueType.Find(InPinType.PinCategory))
196   Возвращает *FoundValueType
199 Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to convert pin type: category [%ls], sub-category [%ls]", *InPinType.PinCategory.ToString(), *InPinType.PinSubCategory.ToString())
200 Возвращает EMovieGraphValueType::None
```

<a id="sym-513023"></a>

## UMoviePipelineEdGraphNodeBase::UpdatePosition

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 203 · function

```
void UMoviePipelineEdGraphNodeBase::UpdatePosition() const
```

AST · строки 203–211

```
205 Если (RuntimeNode)
207   Вызывает RuntimeNode->Modify()
208   Вызывает RuntimeNode->SetNodePosX(NodePosX)
209   Вызывает RuntimeNode->SetNodePosY(NodePosY)
```

<a id="sym-513024"></a>

## UMoviePipelineEdGraphNodeBase::UpdateCommentBubblePinned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 213 · function

```
void UMoviePipelineEdGraphNodeBase::UpdateCommentBubblePinned() const
```

AST · строки 213–220

```
215 Если (RuntimeNode)
217   Вызывает RuntimeNode->Modify()
218   Вызывает RuntimeNode->SetIsCommentBubblePinned(bCommentBubblePinned)
```

<a id="sym-513025"></a>

## UMoviePipelineEdGraphNodeBase::UpdateEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 222 · function

```
void UMoviePipelineEdGraphNodeBase::UpdateEnableState() const
```

AST · строки 222–229

```
224 Если (RuntimeNode)
226   Вызывает RuntimeNode->Modify()
227   Вызывает RuntimeNode->SetDisabled(GetDesiredEnabledState() == ENodeEnabledState::Disabled)
```

<a id="sym-513026"></a>

## UMoviePipelineEdGraphNodeBase::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 231 · function

```
void UMoviePipelineEdGraphNodeBase::RegisterDelegates()
```

AST · строки 231–237

```
233 Если (RuntimeNode)
235   Вызывает RuntimeNode->OnNodeChangedDelegate.AddUObject(this, &UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged)
```

<a id="sym-513027"></a>

## UMoviePipelineEdGraphNode::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 239 · function

```
void UMoviePipelineEdGraphNode::AllocateDefaultPins()
```

AST · строки 239–255

```
241 Если (RuntimeNode)
243   Перебор — for(const UMovieGraphPin* InputPin : RuntimeNode->GetInputPins())
245     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, GetPinType(InputPin), InputPin->Properties.Label);
246     Записывает в NewPin->PinToolTip значение GetPinTooltip(InputPin)
249   Перебор — for(const UMovieGraphPin* OutputPin : RuntimeNode->GetOutputPins())
251     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, GetPinType(OutputPin), OutputPin->Properties.Label);
252     Записывает в NewPin->PinToolTip значение GetPinTooltip(OutputPin)
```

<a id="sym-513028"></a>

## UMoviePipelineEdGraphNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 257 · function

```
FText UMoviePipelineEdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 257–269

```
259 Если (RuntimeNode)
261   Объявляет — const bool bGetDescriptive = true;
262   Возвращает RuntimeNode->GetNodeTitle(bGetDescriptive)
266 Объявляет — const FText PluginName = OriginPluginName.IsEmpty() ? LOCTEXT("UnknownPluginName", "Unknown") : FText::FromString(OriginPluginName);
267 Объявляет — const FText UnknownPluginNodeTitle = FText::Format(LOCTEXT("NodeTitle_UnknownPlugin", "Node from Unknown Plugin [{0}]\nSaving the graph will result in data loss for this node!\nCan be disconnected, but not deleted."), { PluginName });
268 Возвращает UnknownPluginNodeTitle
```

<a id="sym-513029"></a>

## UMoviePipelineEdGraphNode::GetTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 271 · function

```
FText UMoviePipelineEdGraphNode::GetTooltipText() const
```

AST · строки 271–275

```
274 Возвращает FText::FromString(GetName())
```

<a id="sym-513030"></a>

## UMoviePipelineEdGraphNode::GetNodeContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 277 · function

```
void UMoviePipelineEdGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 277–287

```
279 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
281 Если (!Context->Node || !RuntimeNode)
283   Завершает вызов без значения
286 Вызывает GetPropertyPromotionContextMenuActions(Menu, Context)
```

<a id="sym-513031"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 289 · function

```
void UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions(UToolMenu * Menu,const UGraphNodeContextMenuContext * Context) const
```

AST · строки 289–411

```
292 Вызывает RuntimeNode->UpdateDynamicProperties()
294 Объявляет — const TArray<FMovieGraphPropertyInfo>& OverrideablePropertyInfo = RuntimeNode->GetOverrideablePropertyInfo();
296 Объявляет — FToolMenuSection& PinActionsSection = Menu->FindOrAddSection("EdGraphSchemaPinActions");
297 Если (const UEdGraphPin* SelectedPin = Context->Pin)
300   Объявляет — const FMovieGraphPropertyInfo* PropertyInfo = OverrideablePropertyInfo.FindByPredicate([SelectedPin](const FMovieGraphPropertyInfo& PropInfo) { return PropInfo.Name == SelectedPin->GetFName(); });
307   Если (PropertyInfo)
309     Объявляет — const FMovieGraphPropertyInfo& TargetProperty = *PropertyInfo;
311     Вызывает PinActionsSection.AddMenuEntry( SelectedPin->GetFName(), LOCTEXT("PromotePropertyToVariable_Label", "Promote to Variable"), LOCTEXT("PromotePropertyToVariable_Tooltip", "Promote this property to a new variable and connect the variable to this pin."), FSlateIcon(), FUIAction( FExecuteAction::CreateWeakLambda(this, [this, TargetProperty]() { PromotePropertyToVariable(TargetProperty); }), FCanExecuteAction()) )
326 Объявляет — FToolMenuSection& ExposeAsPinSection = Menu->AddSection("MoviePipelineGraphExposeAsPin", LOCTEXT("ExposeAsPin", "Expose Property as Pin"));
327 Перебор — for (const FMovieGraphPropertyInfo& PropertyInfo : OverrideablePropertyInfo)
330   Если (PropertyInfo.bIsPermanentlyExposed)
332     Переходит к следующей итерации — continue;
335   Вызывает ExposeAsPinSection.AddMenuEntry( PropertyInfo.Name, PropertyInfo.ContextMenuName.IsEmpty() ? FText::FromName(PropertyInfo.Name) : PropertyInfo.ContextMenuName, LOCTEXT("PromotePropertyToPin", "Promote this property to a pin on this node."), FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UMoviePipelineEdGraphNode::TogglePromotePropertyToPin, PropertyInfo.Name), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, PropertyInfo]() { const TArray<FMovieGraphPropertyInfo>& ExposedProperties = RuntimeNode->GetExposedProperties(); return ExposedProperties.Contains(PropertyInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), EUserInterfaceActionType::ToggleButton )
352 Если (OverrideablePropertyInfo.IsEmpty())
354   Вызывает ExposeAsPinSection.AddMenuEntry( "NoPropertiesAvailable", FText::FromString("No properties available"), LOCTEXT("PromotePropertyToPin_NoneAvailable", "No properties are available to promote."), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })) )
368 Объявляет — TArray<FMovieGraphPropertyInfo> DeprecatedProperties;
369 Перебор — for (const FMovieGraphPropertyInfo& ExposedProperty : RuntimeNode->GetExposedProperties())
373   Объявляет — bool bIsRealProperty = OverrideablePropertyInfo.ContainsByPredicate([ExposedProperty](const FMovieGraphPropertyInfo& OverrideableProperty) { return ExposedProperty == OverrideableProperty; });
378   Если (!bIsRealProperty)
381     Вызывает DeprecatedProperties.Add(ExposedProperty)
385 Если (DeprecatedProperties.Num() > 0)
387   Объявляет — FToolMenuSection& DeprecatedPropertiesSection = Menu->AddSection("DeprecatedProperties", LOCTEXT("DeprecatedProperties", "Deprecated Properties"));
388   Перебор — for (const FMovieGraphPropertyInfo& PropertyInfo : DeprecatedProperties)
390     Вызывает DeprecatedPropertiesSection.AddMenuEntry( PropertyInfo.Name, PropertyInfo.ContextMenuName.IsEmpty() ? FText::FromName(PropertyInfo.Name) : PropertyInfo.ContextMenuName, LOCTEXT("UnPromoteLegacyProperty", "Remove this deprecated pin (which cannot be re-added once removed due to being deprecated)"), FSlateIcon(), FUIAction( // This can still call Toggle because toggle will see that it is a exposed property and allow untoggling it, even if // it's no longer a overrideable property (because it's deprecated). FExecuteAction::CreateUObject(this, &UMoviePipelineEdGraphNode::TogglePromotePropertyToPin, PropertyInfo.Name), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, PropertyInfo]() { const TArray<FMovieGraphPropertyInfo>& ExposedProperties = RuntimeNode->GetExposedProperties(); return ExposedProperties.Contains(PropertyInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-513032"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 301 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10102(const FMovieGraphPropertyInfo& PropInfo)
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [SelectedPin]
302 Возвращает PropInfo.Name == SelectedPin->GetFName()
```

<a id="sym-513033"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 318 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10202()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this, TargetProperty]
319 Вызывает PromotePropertyToVariable(TargetProperty)
```

<a id="sym-513034"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 344 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10302()
```

Лямбда AST · строки 344–347

```
343 Захват лямбды — [this, PropertyInfo]
345 Объявляет — const TArray<FMovieGraphPropertyInfo>& ExposedProperties = RuntimeNode->GetExposedProperties();
346 Возвращает ExposedProperties.Contains(PropertyInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513035"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 361 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10402()
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — []
361 Возвращает false
```

<a id="sym-513036"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 374 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10502(const FMovieGraphPropertyInfo& OverrideableProperty)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [ExposedProperty]
375 Возвращает ExposedProperty == OverrideableProperty
```

<a id="sym-513037"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 401 · function

```
UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions::__anone15796e10602()
```

Лямбда AST · строки 401–404

```
400 Захват лямбды — [this, PropertyInfo]
402 Объявляет — const TArray<FMovieGraphPropertyInfo>& ExposedProperties = RuntimeNode->GetExposedProperties();
403 Возвращает ExposedProperties.Contains(PropertyInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513038"></a>

## UMoviePipelineEdGraphNode::PromotePropertyToVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 413 · function

```
void UMoviePipelineEdGraphNode::PromotePropertyToVariable(const FMovieGraphPropertyInfo & TargetProperty) const
```

AST · строки 413–458

```
415 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PromotePropertyToVariable_Transaction", "Promote Property to Variable"));
417 Объявляет — const FName PromotedVariableName = TargetProperty.PromotionName.IsNone() ? TargetProperty.Name : TargetProperty.PromotionName;
420 Если (UMovieGraphVariable* NewGraphVariable = RuntimeNode->GetGraph()->AddVariable(PromotedVariableName))
423   Объявляет — UObject* ValueTypeObject = const_cast<UObject*>(TargetProperty.ValueTypeObject.Get());
424   Вызывает NewGraphVariable->SetValueType(TargetProperty.ValueType, ValueTypeObject)
430   Объявляет — FString TargetPropertyValue;
431   Если (!RuntimeNode->GetCustomPromotionDefaultValue(TargetProperty, TargetPropertyValue))
433     Если (TargetProperty.bIsDynamicProperty)
435       Вызывает RuntimeNode->GetDynamicPropertyValue(TargetProperty.Name, TargetPropertyValue)
437     Иначе
437       Если (const FProperty* TargetFProperty = FindFProperty<FProperty>(RuntimeNode->GetClass(), TargetProperty.Name))
439         Вызывает TargetFProperty->ExportTextItem_InContainer(TargetPropertyValue, RuntimeNode, nullptr, RuntimeNode, PPF_None)
443   Вызывает NewGraphVariable->SetValueSerializedString(TargetPropertyValue)
447   Объявляет — const TSharedPtr<FMovieGraphSchemaAction_NewVariableNode> NewAction = MakeShared<FMovieGraphSchemaAction_NewVariableNode>( FText::GetEmpty(), FText::GetEmpty(), NewGraphVariable->GetGuid(), FText::GetEmpty());
449   Записывает в NewAction->NodeClass значение UMovieGraphVariableNode::StaticClass()
452   Объявляет — const FVector2f NewLocation(NodePosX - 200.0f, NodePosY);
455   Объявляет — UEdGraphPin* FromPin = FindPin(TargetProperty.Name, EGPD_Input);
456   Вызывает NewAction->PerformAction(GetGraph(), FromPin, NewLocation)
```

<a id="sym-513039"></a>

## UMoviePipelineEdGraphNode::TogglePromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 460 · function

```
void UMoviePipelineEdGraphNode::TogglePromotePropertyToPin(const FName PropertyName) const
```

AST · строки 460–465

```
462 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PromotePropertyToPin_Transaction", "Promote Property to Pin"));
464 Вызывает RuntimeNode->TogglePromotePropertyToPin(PropertyName)
```

<a id="sym-513040"></a>

## UMoviePipelineEdGraphNodeBase::ShouldCreatePin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 467 · function

```
bool UMoviePipelineEdGraphNodeBase::ShouldCreatePin(const UMovieGraphPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 467–470

```
469 Возвращает true
```

<a id="sym-513041"></a>

## UMoviePipelineEdGraphNodeBase::CreatePins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 472 · function

```
void UMoviePipelineEdGraphNodeBase::CreatePins(const TArray<UMovieGraphPin * > & InInputPins,const TArray<UMovieGraphPin * > & InOutputPins)
```

AST · строки 472–510

```
474 Объявляет — bool bHasAdvancedPin = false;
476 Перебор — for (const UMovieGraphPin* InputPin : InInputPins)
478   Если (!ShouldCreatePin(InputPin))
480     Переходит к следующей итерации — continue;
483   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, GetPinType(InputPin), InputPin->Properties.Label);
484   Записывает в Pin->PinToolTip значение GetPinTooltip(InputPin)
486   Обновляет bHasAdvancedPin операцией |= с Pin->bAdvancedView
489 Перебор — for (const UMovieGraphPin* OutputPin : InOutputPins)
491   Если (!ShouldCreatePin(OutputPin))
493     Переходит к следующей итерации — continue;
496   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, GetPinType(OutputPin), OutputPin->Properties.Label);
497   Записывает в Pin->PinToolTip значение GetPinTooltip(OutputPin)
499   Обновляет bHasAdvancedPin операцией |= с Pin->bAdvancedView
502 Если (bHasAdvancedPin && AdvancedPinDisplay == ENodeAdvancedPins::NoPins)
504   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
506 Иначе
506   Если (!bHasAdvancedPin)
508     Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::NoPins
```

<a id="sym-513042"></a>

## UMoviePipelineEdGraphNodeBase::GetPinTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 512 · function

```
FString UMoviePipelineEdGraphNodeBase::GetPinTooltip(const UMovieGraphPin * InPin) const
```

AST · строки 512–553

```
514 Объявляет — const EMovieGraphValueType PinType = InPin->Properties.Type;
515 Объявляет — const FText TypeObjectText = InPin->Properties.TypeObject ? FText::FromString(InPin->Properties.TypeObject.Get()->GetName()) : FText::GetEmpty();
517 Объявляет — FText TypeText;
518 Если (InPin->Properties.bIsBranch)
520   Записывает в TypeText значение LOCTEXT("PinTypeTooltip_Branch", "Branch")
522 Иначе
522   Если (InPin->Properties.bIsWildcard)
524     Записывает в TypeText значение LOCTEXT("PinTypeTooltip_Wildcard", "Any")
526   Иначе
526     Если (InPin->Properties.Type == EMovieGraphValueType::Float)
530       Записывает в TypeText значение LOCTEXT("PinTypeTooltip_Float", "Float (single-precision)")
532     Иначе
532       Если (InPin->Properties.Type == EMovieGraphValueType::Double)
534         Записывает в TypeText значение LOCTEXT("PinTypeTooltip_Double", "Float (double-precision)")
536       Иначе
538         Записывает в TypeText значение StaticEnum<EMovieGraphValueType>()->GetDisplayNameTextByValue(static_cast<int64>(PinType))
541 Объявляет — const FText PinTooltipFormat = LOCTEXT("PinTypeTooltip_NoValueTypeObject", "Type: {ValueType}");
542 Объявляет — const FText PinTooltipFormatWithTypeObject = LOCTEXT("PinTypeTooltip_WithValueTypeObject", "Type: {ValueType} ({ValueTypeObject})");
544 Объявляет — FFormatNamedArguments NamedArgs;
545 Вызывает NamedArgs.Add(TEXT("ValueType"), TypeText)
546 Вызывает NamedArgs.Add(TEXT("ValueTypeObject"), TypeObjectText)
548 Объявляет — const FText PinTooltip = InPin->Properties.TypeObject ? FText::Format(PinTooltipFormatWithTypeObject, NamedArgs) : FText::Format(PinTooltipFormat, NamedArgs);
552 Возвращает PinTooltip.ToString()
```

<a id="sym-513043"></a>

## UMoviePipelineEdGraphNodeBase::AutowireNewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 555 · function

```
void UMoviePipelineEdGraphNodeBase::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 555–593

```
557 Если (RuntimeNode == nullptr || FromPin == nullptr)
559   Завершает вызов без значения
562 Объявляет — const bool bFromPinIsInput = FromPin->Direction == EEdGraphPinDirection::EGPD_Input;
563 Объявляет — const TArray<UMovieGraphPin*>& OtherPinsList = bFromPinIsInput ? RuntimeNode->GetOutputPins() : RuntimeNode->GetInputPins();
566 Объявляет — bool bDidAutoconnect = false;
567 Перебор — for (const UMovieGraphPin* OtherPin : OtherPinsList)
569   Вызывает check(OtherPin)
571   Объявляет — const FName& OtherPinName = OtherPin->Properties.Label;
572   Объявляет — UEdGraphPin* ToPin = FindPinChecked(OtherPinName, bFromPinIsInput ? EGPD_Output : EGPD_Input);
573   Если (ToPin && GetSchema()->TryCreateConnection(FromPin, ToPin))
576     Записывает в ToPin значение FindPinChecked(OtherPinName, bFromPinIsInput ? EGPD_Output : EGPD_Input)
579     Если (ToPin->GetOwningNode())
581       Вызывает ToPin->GetOwningNode()->NodeConnectionListChanged()
583     Записывает в bDidAutoconnect значение true
584     Выходит из ближайшего цикла или switch — break;
589 Если (bDidAutoconnect)
591   Вызывает NodeConnectionListChanged()
```

<a id="sym-513044"></a>

## UMoviePipelineEdGraphNodeBase::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 595 · function

```
FLinearColor UMoviePipelineEdGraphNodeBase::GetNodeTitleColor() const
```

AST · строки 595–603

```
597 Если (RuntimeNode)
599   Возвращает RuntimeNode->GetNodeTitleColor()
602 Возвращает FLinearColor::Black
```

<a id="sym-513045"></a>

## UMoviePipelineEdGraphNodeBase::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 605 · function

```
FSlateIcon UMoviePipelineEdGraphNodeBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 605–614

```
607 Если (RuntimeNode)
609   Возвращает RuntimeNode->GetIconAndTint(OutColor)
612 Записывает в OutColor значение FLinearColor::Yellow
613 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Alert")
```

<a id="sym-513046"></a>

## UMoviePipelineEdGraphNodeBase::ShowPaletteIconOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 616 · function

```
bool UMoviePipelineEdGraphNodeBase::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 616–620

```
619 Возвращает true
```

<a id="sym-513047"></a>

## UMoviePipelineEdGraphNodeBase::OnUpdateCommentText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 622 · function

```
void UMoviePipelineEdGraphNodeBase::OnUpdateCommentText(const FString & NewComment)
```

AST · строки 622–630

```
624 Вызывает Super::OnUpdateCommentText(NewComment)
626 Если (RuntimeNode && (RuntimeNode->GetNodeComment() != NewComment))
628   Вызывает RuntimeNode->SetNodeComment(NewComment)
```

<a id="sym-513048"></a>

## UMoviePipelineEdGraphNodeBase::OnCommentBubbleToggled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 632 · function

```
void UMoviePipelineEdGraphNodeBase::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 632–640

```
634 Вызывает Super::OnCommentBubbleToggled(bInCommentBubbleVisible)
636 Если (RuntimeNode && (RuntimeNode->IsCommentBubbleVisible() != bInCommentBubbleVisible))
638   Вызывает RuntimeNode->SetIsCommentBubbleVisible(bInCommentBubbleVisible)
```

<a id="sym-513049"></a>

## UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 642 · function

```
void UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged(const UMovieGraphNode * InChangedNode)
```

AST · строки 642–658

```
644 Если (InChangedNode == GetRuntimeNode())
653   Если (!GIsTransacting)
655     Вызывает ReconstructNode()
```

<a id="sym-513050"></a>

## UMoviePipelineEdGraphNodeBase::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 660 · function

```
void UMoviePipelineEdGraphNodeBase::PostLoad()
```

AST · строки 660–697

```
662 Вызывает Super::PostLoad()
665 Если (!IsValid(RuntimeNode))
670   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Found an invalid node during PostLoad(). It's probably from a plugin which is not currently loaded.")
671   Завершает вызов без значения
676 Объявляет — const FString NodePackageName = FPackageName::GetShortName(RuntimeNode->GetClass()->GetPackage());
677 Если (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().GetModuleOwnerPlugin(FName(NodePackageName)))
679   Записывает в OriginPluginName значение Plugin->GetFriendlyName()
683 Перебор — for (UEdGraphPin* Pin : GetAllPins())
685   Объявляет — const UMovieGraphPin* RuntimePin = Pin->Direction == EGPD_Input ? RuntimeNode->GetInputPin(Pin->PinName) : RuntimeNode->GetOutputPin(Pin->PinName);
689   Если (RuntimePin)
691     Объявляет — UObject* NonConstValueTypeObject = const_cast<UObject*>(RuntimePin->Properties.TypeObject.Get());
692     Записывает в Pin->PinType.PinSubCategoryObject значение MakeWeakObjectPtr(NonConstValueTypeObject)
696 Вызывает RegisterDelegates()
```

<a id="sym-513051"></a>

## UMoviePipelineEdGraphNodeBase::ReconstructNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 699 · function

```
void UMoviePipelineEdGraphNodeBase::ReconstructNode()
```

AST · строки 699–726

```
704 Если (bDisableReconstructNode)
706   Завершает вызов без значения
710 Если (!GetRuntimeNode())
712   Завершает вызов без значения
715 Объявляет — UMoviePipelineEdGraph* Graph = CastChecked<UMoviePipelineEdGraph>(GetGraph());
716 Вызывает Graph->Modify()
718 Вызывает ReconstructPins()
721 Объявляет — const bool bCreateInbound = true;
722 Объявляет — const bool bCreateOutbound = true;
723 Вызывает Graph->CreateLinks(this, bCreateInbound, bCreateOutbound)
725 Вызывает Graph->NotifyGraphChanged()
```

<a id="sym-513052"></a>

## UMoviePipelineEdGraphNodeBase::ReconstructPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 728 · function

```
void UMoviePipelineEdGraphNodeBase::ReconstructPins()
```

AST · строки 728–764

```
730 Вызывает Modify()
733 Объявляет — TArray<UEdGraphPin*> OldPins = MoveTemp(Pins);
734 Вызывает Pins.Reset()
737 Вызывает CreatePins(RuntimeNode->GetInputPins(), RuntimeNode->GetOutputPins())
740 Перебор — for (UEdGraphPin* OldPin : OldPins)
742   Перебор — for (UEdGraphPin* NewPin : Pins)
744     Если ((OldPin->PinName == NewPin->PinName) && (OldPin->Direction == NewPin->Direction))
747       Вызывает OldPin->LinkedTo.Remove(nullptr)
749       Вызывает NewPin->MovePersistentDataFromOldPin(*OldPin)
750       Выходит из ближайшего цикла или switch — break;
756 Перебор — for (UEdGraphPin* OldPin : OldPins)
758   Вызывает OldPin->BreakAllPinLinks()
759   Вызывает OldPin->SubPins.Remove(nullptr)
760   Вызывает DestroyPin(OldPin)
763 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-513053"></a>

## UMoviePipelineEdGraphNodeBase::PrepareForCopying

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 766 · function

```
void UMoviePipelineEdGraphNodeBase::PrepareForCopying()
```

AST · строки 766–780

```
768 Если (RuntimeNode)
772   Вызывает RuntimeNode->Rename(nullptr, this, REN_DontCreateRedirectors | REN_DoNotDirty)
775 Объявляет — const UMoviePipelineEdGraph* MovieGraphEditorGraph = CastChecked<UMoviePipelineEdGraph>(GetGraph());
776 Объявляет — const UMovieGraphConfig* RuntimeGraph = MovieGraphEditorGraph->GetPipelineGraph();
779 Записывает в OriginGraph значение RuntimeGraph->GetPathName()
```

<a id="sym-513054"></a>

## UMoviePipelineEdGraphNodeBase::PostCopy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 782 · function

```
void UMoviePipelineEdGraphNodeBase::PostCopy()
```

AST · строки 782–793

```
784 Если (RuntimeNode)
788   Объявляет — UMoviePipelineEdGraph* MovieGraphEditorGraph = CastChecked<UMoviePipelineEdGraph>(GetGraph());
789   Объявляет — UMovieGraphConfig* RuntimeGraph = MovieGraphEditorGraph->GetPipelineGraph();
790   Вызывает check(RuntimeGraph)
791   Вызывает RuntimeNode->Rename(nullptr, RuntimeGraph, REN_DontCreateRedirectors | REN_DoNotDirty)
```

<a id="sym-513055"></a>

## UMoviePipelineEdGraphNodeBase::PostPasteNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 795 · function

```
void UMoviePipelineEdGraphNodeBase::PostPasteNode()
```

Выполняет присваивание bDisableReconstructNode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 795–798

```
797 Записывает в bDisableReconstructNode значение true
```

<a id="sym-513056"></a>

## UMoviePipelineEdGraphNodeBase::PostPaste

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 800 · function

```
void UMoviePipelineEdGraphNodeBase::PostPaste()
```

AST · строки 800–818

```
802 Если (RuntimeNode)
809   Вызывает RebuildRuntimeEdgesFromPins()
812   Вызывает RuntimeNode->OnNodeChangedDelegate.AddUObject(this, &UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged)
813   Вызывает RuntimeNode->SetNodePosX(NodePosX)
814   Вызывает RuntimeNode->SetNodePosY(NodePosY)
817 Записывает в bDisableReconstructNode значение false
```

<a id="sym-513057"></a>

## UMoviePipelineEdGraphNodeBase::RebuildRuntimeEdgesFromPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 820 · function

```
void UMoviePipelineEdGraphNodeBase::RebuildRuntimeEdgesFromPins()
```

AST · строки 820–849

```
822 Вызывает check(RuntimeNode)
824 Перебор — for (UEdGraphPin* Pin : Pins)
831   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
833     Перебор — for (UEdGraphPin* LinkedToPin : Pin->LinkedTo)
835       Объявляет — UEdGraphNode* ConnectedEdGraphNode = LinkedToPin->GetOwningNode();
836       Объявляет — UMoviePipelineEdGraphNodeBase* ConnectedMovieGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(ConnectedEdGraphNode);
838       Если (UMovieGraphNode* ConnectedRuntimeNode = ConnectedMovieGraphNode->GetRuntimeNode())
840         Объявляет — UMovieGraphConfig* Graph = RuntimeNode->GetGraph();
841         Вызывает check(Graph)
843         Вызывает Graph->AddLabeledEdge(RuntimeNode, Pin->PinName, ConnectedRuntimeNode, LinkedToPin->PinName)
```

<a id="sym-513058"></a>

## UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 851 · function

```
void UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 851–907

```
853 Если (!Context->Node)
855   Завершает вызов без значения
859 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaNodeActions", LOCTEXT("NodeActionsHeader", "Node Actions"));
862 Если (const UMoviePipelineEdGraphNodeBase* GraphNode = Cast<const UMoviePipelineEdGraphNodeBase>(Context->Node))
864   Если (GraphNode->GetRuntimeNode())
866     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
867     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
868     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
869     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
870     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
874 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().EnableNodes)
875 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().DisableNodes)
879 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaOrganization", LOCTEXT("OrganizationHeader", "Organization"));
880 Вызывает Section.AddSubMenu("Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* AlignmentMenu) { { FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
902 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaCommentGroup", LOCTEXT("CommentGroupHeader", "Comment Group"));
903 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().CreateComment, LOCTEXT("MultiCommentDesc", "Create Comment from Selection"), LOCTEXT("CommentToolTip", "Create a resizable comment box around selection."))
```

<a id="sym-513059"></a>

## UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions::__anone15796e10702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.cpp, строка 881 · function

```
UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions::__anone15796e10702(UToolMenu* AlignmentMenu)
```

Лямбда AST · строки 881–898

```
880 Захват лямбды — []
883 Объявляет — FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
884 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
885 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
886 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
887 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
888 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
889 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
890 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
894 Объявляет — FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
895 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
896 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-513060"></a>

## UMoviePipelineEdGraphNodeBase::GetRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 17 · function

```
UMovieGraphNode * UMoviePipelineEdGraphNodeBase::GetRuntimeNode() const
```

AST · строки 17–17

```
17 Возвращает RuntimeNode
```

<a id="sym-513061"></a>

## UMoviePipelineEdGraphNodeBase::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 19 · prototype

```
void UMoviePipelineEdGraphNodeBase::Construct(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513018)

<a id="sym-513062"></a>

## UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 21 · prototype

```
void UMoviePipelineEdGraphNodeBase::OnRuntimeNodeChanged(const UMovieGraphNode * InChangedNode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513049)

<a id="sym-513063"></a>

## UMoviePipelineEdGraphNodeBase::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 24 · prototype

```
void UMoviePipelineEdGraphNodeBase::PostLoad()
```

[Разбор связанной реализации](symbols-0514.md#sym-513050)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-513064"></a>

## UMoviePipelineEdGraphNodeBase::ReconstructNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 25 · prototype

```
void UMoviePipelineEdGraphNodeBase::ReconstructNode()
```

[Разбор связанной реализации](symbols-0514.md#sym-513051)

<a id="sym-513065"></a>

## UMoviePipelineEdGraphNodeBase::AutowireNewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 26 · prototype

```
void UMoviePipelineEdGraphNodeBase::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0514.md#sym-513043)

<a id="sym-513066"></a>

## UMoviePipelineEdGraphNodeBase::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 27 · prototype

```
FLinearColor UMoviePipelineEdGraphNodeBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513044)

<a id="sym-513067"></a>

## UMoviePipelineEdGraphNodeBase::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 28 · prototype

```
FSlateIcon UMoviePipelineEdGraphNodeBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513045)

<a id="sym-513068"></a>

## UMoviePipelineEdGraphNodeBase::ShowPaletteIconOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 29 · prototype

```
bool UMoviePipelineEdGraphNodeBase::ShowPaletteIconOnNode() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513046)

<a id="sym-513069"></a>

## UMoviePipelineEdGraphNodeBase::OnUpdateCommentText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 30 · prototype

```
void UMoviePipelineEdGraphNodeBase::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-0514.md#sym-513047)

<a id="sym-513070"></a>

## UMoviePipelineEdGraphNodeBase::OnCommentBubbleToggled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 31 · prototype

```
void UMoviePipelineEdGraphNodeBase::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-0514.md#sym-513048)

<a id="sym-513071"></a>

## UMoviePipelineEdGraphNodeBase::PrepareForCopying

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 32 · prototype

```
void UMoviePipelineEdGraphNodeBase::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0514.md#sym-513053)

<a id="sym-513072"></a>

## UMoviePipelineEdGraphNodeBase::PostPasteNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 33 · prototype

```
void UMoviePipelineEdGraphNodeBase::PostPasteNode()
```

[Разбор связанной реализации](symbols-0514.md#sym-513055)

<a id="sym-513073"></a>

## UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 34 · prototype

```
void UMoviePipelineEdGraphNodeBase::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513058)

<a id="sym-513074"></a>

## UMoviePipelineEdGraphNodeBase::GetPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 37 · prototype

```
FEdGraphPinType UMoviePipelineEdGraphNodeBase::GetPinType(EMovieGraphValueType ValueType,bool bIsBranch,bool bIsWildcard,const UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0514.md#sym-513020)

<a id="sym-513075"></a>

## UMoviePipelineEdGraphNodeBase::GetPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 38 · prototype

```
FEdGraphPinType UMoviePipelineEdGraphNodeBase::GetPinType(const UMovieGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0514.md#sym-513021)

<a id="sym-513076"></a>

## UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 39 · prototype

```
EMovieGraphValueType UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0514.md#sym-513022)

<a id="sym-513077"></a>

## UMoviePipelineEdGraphNodeBase::PostCopy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 42 · prototype

```
void UMoviePipelineEdGraphNodeBase::PostCopy()
```

[Разбор связанной реализации](symbols-0514.md#sym-513054)

Комментарий исходника

```
Called after PrepareForCopying to restore changes made during preparation.
```

<a id="sym-513078"></a>

## UMoviePipelineEdGraphNodeBase::PostPaste

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 43 · prototype

```
void UMoviePipelineEdGraphNodeBase::PostPaste()
```

[Разбор связанной реализации](symbols-0514.md#sym-513056)

<a id="sym-513079"></a>

## UMoviePipelineEdGraphNodeBase::PostTransacted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 46 · prototype

```
void UMoviePipelineEdGraphNodeBase::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0514.md#sym-513019)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-513080"></a>

## UMoviePipelineEdGraphNodeBase::ShouldCreatePin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 50 · prototype

```
bool UMoviePipelineEdGraphNodeBase::ShouldCreatePin(const UMovieGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513040)

<a id="sym-513081"></a>

## UMoviePipelineEdGraphNodeBase::RebuildRuntimeEdgesFromPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 51 · prototype

```
void UMoviePipelineEdGraphNodeBase::RebuildRuntimeEdgesFromPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513057)

<a id="sym-513082"></a>

## UMoviePipelineEdGraphNodeBase::CreatePins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 53 · prototype

```
void UMoviePipelineEdGraphNodeBase::CreatePins(const TArray<UMovieGraphPin * > & InInputPins,const TArray<UMovieGraphPin * > & InOutputPins)
```

[Разбор связанной реализации](symbols-0514.md#sym-513041)

<a id="sym-513083"></a>

## UMoviePipelineEdGraphNodeBase::GetPinTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 56 · prototype

```
FString UMoviePipelineEdGraphNodeBase::GetPinTooltip(const UMovieGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513042)

Комментарий исходника

```
Gets the tooltip for the given pin.
```

<a id="sym-513084"></a>

## UMoviePipelineEdGraphNodeBase::ReconstructPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 59 · prototype

```
void UMoviePipelineEdGraphNodeBase::ReconstructPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513052)

Комментарий исходника

```
Recreate the pins on this node, discarding all existing pins.
```

<a id="sym-513085"></a>

## UMoviePipelineEdGraphNodeBase::UpdatePosition

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 62 · prototype

```
void UMoviePipelineEdGraphNodeBase::UpdatePosition() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513023)

Комментарий исходника

```
Update the position of the underlying runtime node to match the editor node.
```

<a id="sym-513086"></a>

## UMoviePipelineEdGraphNodeBase::UpdateCommentBubblePinned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 68 · prototype

```
void UMoviePipelineEdGraphNodeBase::UpdateCommentBubblePinned() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513024)

Комментарий исходника

```
Update the comment bubble pin state on the underlying runtime node to match the editor node. Note that
comment bubble visibility state and comment text are handled by UEdGraphNode overrides.
```

<a id="sym-513087"></a>

## UMoviePipelineEdGraphNodeBase::UpdateEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 73 · prototype

```
void UMoviePipelineEdGraphNodeBase::UpdateEnableState() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513025)

Комментарий исходника

```
Update the enable state of the underlying runtime node to match the editor node.
```

<a id="sym-513088"></a>

## UMoviePipelineEdGraphNodeBase::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 76 · prototype

```
void UMoviePipelineEdGraphNodeBase::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0514.md#sym-513026)

Комментарий исходника

```
Registers any delegates needed by the node.
```

<a id="sym-513089"></a>

## UMoviePipelineEdGraphNode::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 105 · prototype

```
void UMoviePipelineEdGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513027)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-513090"></a>

## UMoviePipelineEdGraphNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 106 · prototype

```
FText UMoviePipelineEdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513028)

<a id="sym-513091"></a>

## UMoviePipelineEdGraphNode::GetTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 107 · prototype

```
FText UMoviePipelineEdGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513029)

<a id="sym-513092"></a>

## UMoviePipelineEdGraphNode::GetNodeContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 108 · prototype

```
void UMoviePipelineEdGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513030)

<a id="sym-513093"></a>

## UMoviePipelineEdGraphNode::TogglePromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 113 · prototype

```
void UMoviePipelineEdGraphNode::TogglePromotePropertyToPin(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513039)

Комментарий исходника

```
Toggle the promotion of the property with the given name to a pin.
```

<a id="sym-513094"></a>

## UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 116 · prototype

```
void UMoviePipelineEdGraphNode::GetPropertyPromotionContextMenuActions(UToolMenu * Menu,const UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513031)

<a id="sym-513095"></a>

## UMoviePipelineEdGraphNode::PromotePropertyToVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphNode.h, строка 122 · prototype

```
void UMoviePipelineEdGraphNode::PromotePropertyToVariable(const FMovieGraphPropertyInfo & TargetProperty) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513038)

Комментарий исходника

```
Promote the property identified by TargetProperty to a variable. This means 1) creating a new variable w/ the type associated with the
target property, 2) creating a new variable node linked to this new variable, and 3) connecting the variable node to TargetProperty's pin.
```

<a id="sym-513096"></a>

## UMoviePipelineEdGraphNodeOutput::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.cpp, строка 9 · function

```
FText UMoviePipelineEdGraphNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 9–13

```
11 Объявляет — static const FText NodeTitle = LOCTEXT("OutputsNodeTitle", "Outputs");
12 Возвращает NodeTitle
```

<a id="sym-513097"></a>

## UMoviePipelineEdGraphNodeOutput::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.cpp, строка 15 · function

```
void UMoviePipelineEdGraphNodeOutput::AllocateDefaultPins()
```

AST · строки 15–21

```
17 Если (RuntimeNode)
19   Вызывает CreatePins(RuntimeNode->GetInputPins(), /*InOutputPins=*/{})
```

<a id="sym-513098"></a>

## UMoviePipelineEdGraphNodeOutput::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.h, строка 15 · prototype

```
FText UMoviePipelineEdGraphNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513096)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-513099"></a>

## UMoviePipelineEdGraphNodeOutput::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.h, строка 16 · prototype

```
void UMoviePipelineEdGraphNodeOutput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513097)

<a id="sym-513100"></a>

## UMoviePipelineEdGraphNodeOutput::CanUserDeleteNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.h, строка 17 · function

```
bool UMoviePipelineEdGraphNodeOutput::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-513101"></a>

## UMoviePipelineEdGraphNodeOutput::CanDuplicateNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.h, строка 19 · function

```
bool UMoviePipelineEdGraphNodeOutput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-513102"></a>

## UMoviePipelineEdGraphNodeOutput::CanPasteHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphOutputNode.h, строка 21 · function

```
bool UMoviePipelineEdGraphNodeOutput::CanPasteHere(const UEdGraph * TargetGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-513103"></a>

## UMoviePipelineEdGraphRerouteNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.cpp, строка 12 · function

```
FText UMoviePipelineEdGraphRerouteNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 12–16

```
14 Объявляет — static const FText RerouteNodeTitle = LOCTEXT("RerouteNodeTitle", "Reroute");
15 Возвращает RerouteNodeTitle
```

<a id="sym-513104"></a>

## UMoviePipelineEdGraphRerouteNode::GetPassThroughPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.cpp, строка 18 · function

```
UEdGraphPin * UMoviePipelineEdGraphRerouteNode::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

AST · строки 18–26

```
20 Если (FromPin && Pins.Contains(FromPin))
22   Возвращает FromPin == Pins[0] ? Pins[1] : Pins[0]
25 Возвращает nullptr
```

<a id="sym-513105"></a>

## UMoviePipelineEdGraphRerouteNode::ShouldDrawNodeAsControlPointOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.cpp, строка 28 · function

```
bool UMoviePipelineEdGraphRerouteNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 28–34

```
30 Записывает в OutInputPinIndex значение 0
31 Записывает в OutOutputPinIndex значение 1
33 Возвращает true
```

<a id="sym-513106"></a>

## UMoviePipelineEdGraphRerouteNode::CanSplitPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.cpp, строка 36 · function

```
bool UMoviePipelineEdGraphRerouteNode::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-513107"></a>

## UMoviePipelineEdGraphRerouteNode::CreateVisualWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.cpp, строка 41 · function

```
TSharedPtr<SGraphNode> UMoviePipelineEdGraphRerouteNode::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeKnot, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает SNew(SGraphNodeKnot, this)
```

<a id="sym-513108"></a>

## UMoviePipelineEdGraphRerouteNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.h, строка 17 · prototype

```
FText UMoviePipelineEdGraphRerouteNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513103)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-513109"></a>

## UMoviePipelineEdGraphRerouteNode::GetPassThroughPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.h, строка 18 · prototype

```
UEdGraphPin * UMoviePipelineEdGraphRerouteNode::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513104)

<a id="sym-513110"></a>

## UMoviePipelineEdGraphRerouteNode::ShouldDrawNodeAsControlPointOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.h, строка 19 · prototype

```
bool UMoviePipelineEdGraphRerouteNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513105)

<a id="sym-513111"></a>

## UMoviePipelineEdGraphRerouteNode::CanSplitPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.h, строка 20 · prototype

```
bool UMoviePipelineEdGraphRerouteNode::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513106)

<a id="sym-513112"></a>

## UMoviePipelineEdGraphRerouteNode::CreateVisualWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphRerouteNode.h, строка 21 · prototype

```
TSharedPtr<SGraphNode> UMoviePipelineEdGraphRerouteNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0514.md#sym-513107)

<a id="sym-513113"></a>

## UMoviePipelineEdGraphVariableNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 16 · function

```
FText UMoviePipelineEdGraphVariableNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 16–24

```
18 Объявляет — static const FText VariableNodeTitle = LOCTEXT("GetVariableNodeTitle", "Get Variable");
19 Объявляет — static const FText GlobalVariableNodeTitle = LOCTEXT("GetGlobalVariableNodeTitle", "Get Global Variable");
21 Объявляет — const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(RuntimeNode);
23 Возвращает (VariableNode && VariableNode->IsGlobalVariable()) ? GlobalVariableNodeTitle : VariableNodeTitle
```

<a id="sym-513114"></a>

## UMoviePipelineEdGraphVariableNode::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 26 · function

```
void UMoviePipelineEdGraphVariableNode::AllocateDefaultPins()
```

AST · строки 26–37

```
28 Если (const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(RuntimeNode))
30   Объявляет — const TArray<UMovieGraphPin*>& OutputPins = RuntimeNode->GetOutputPins();
31   Если (!OutputPins.IsEmpty())
33     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, GetPinType(OutputPins[0]), FName(VariableNode->GetVariable()->GetMemberName()));
34     Записывает в NewPin->PinToolTip значение GetPinTooltip(OutputPins[0])
```

<a id="sym-513115"></a>

## UMoviePipelineEdGraphVariableNode::CanPasteHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 39 · function

```
bool UMoviePipelineEdGraphVariableNode::CanPasteHere(const UEdGraph * TargetGraph) const
```

AST · строки 39–70

```
41 Объявляет — const UMoviePipelineEdGraph* MovieEdGraph = Cast<UMoviePipelineEdGraph>(TargetGraph);
42 Если (!MovieEdGraph)
44   Возвращает false
47 Объявляет — const UMovieGraphConfig* DestinationMovieGraph = MovieEdGraph->GetPipelineGraph();
48 Если (!DestinationMovieGraph)
50   Возвращает false
54 Если (DestinationMovieGraph->GetPathName() != OriginGraph.ToString())
56   Объявляет — FNotificationInfo Info(LOCTEXT("VariableNodePasteWarning", "Variable nodes cannot be pasted between graphs."));
57   Записывает в Info.ExpireDuration значение 3.0f
58   Записывает в Info.bUseLargeFont значение false
59   Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
60   Объявляет — const TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
61   Если (Notification.IsValid())
63     Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
66   Возвращает false
69 Возвращает true
```

<a id="sym-513116"></a>

## UMoviePipelineEdGraphVariableNode::GetTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 72 · function

```
FText UMoviePipelineEdGraphVariableNode::GetTooltipText() const
```

AST · строки 72–81

```
74 Объявляет — const FString VariableDescription = GetVariableDescription();
75 Если (!VariableDescription.IsEmpty())
77   Возвращает FText::FromString(VariableDescription)
80 Возвращает Super::GetTooltipText()
```

<a id="sym-513117"></a>

## UMoviePipelineEdGraphVariableNode::GetPinTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 83 · function

```
FString UMoviePipelineEdGraphVariableNode::GetPinTooltip(const UMovieGraphPin * InPin) const
```

AST · строки 83–96

```
85 Объявляет — FString Tooltip = Super::GetPinTooltip(InPin);
89 Объявляет — const FString VariableDescription = GetVariableDescription();
90 Если (!VariableDescription.IsEmpty())
92   Обновляет Tooltip операцией += с "\n\n" + VariableDescription
95 Возвращает Tooltip
```

<a id="sym-513118"></a>

## UMoviePipelineEdGraphVariableNode::GetVariableDescription

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.cpp, строка 98 · function

```
FString UMoviePipelineEdGraphVariableNode::GetVariableDescription() const
```

AST · строки 98–112

```
100 Если (const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(RuntimeNode))
102   Если (const UMovieGraphVariable* VariableMember = VariableNode->GetVariable())
104     Если (!VariableMember->Description.IsEmpty())
106       Возвращает VariableMember->Description
111 Возвращает FString()
```

<a id="sym-513119"></a>

## UMoviePipelineEdGraphVariableNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 17 · prototype

```
FText UMoviePipelineEdGraphVariableNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513113)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-513120"></a>

## UMoviePipelineEdGraphVariableNode::AllocateDefaultPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 18 · prototype

```
void UMoviePipelineEdGraphVariableNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0514.md#sym-513114)

<a id="sym-513121"></a>

## UMoviePipelineEdGraphVariableNode::CanPasteHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 19 · prototype

```
bool UMoviePipelineEdGraphVariableNode::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513115)

<a id="sym-513122"></a>

## UMoviePipelineEdGraphVariableNode::GetTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 20 · prototype

```
FText UMoviePipelineEdGraphVariableNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513116)

<a id="sym-513123"></a>

## UMoviePipelineEdGraphVariableNode::GetPinTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 25 · prototype

```
FString UMoviePipelineEdGraphVariableNode::GetPinTooltip(const UMovieGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513117)

Комментарий исходника

```
~Begin UMoviePipelineEdGraphNodeBase interface
```

<a id="sym-513124"></a>

## UMoviePipelineEdGraphVariableNode::GetVariableDescription

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraphVariableNode.h, строка 30 · prototype

```
FString UMoviePipelineEdGraphVariableNode::GetVariableDescription() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513118)

Комментарий исходника

```
Get the description (if any) for the variable this node represents.
```

<a id="sym-513125"></a>

## SMovieGraphSyncCollectionToOutlinerButton::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 60 · function

```
void SMovieGraphSyncCollectionToOutlinerButton::Construct(const FArguments & InArgs)
```

AST · строки 60–92

```
62 Записывает в SelectedNodesAttribute значение InArgs._SelectedNodes
64 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ContentPadding(0.f) .ToolTipText(LOCTEXT("PreviewCollectionButton_Tooltip", "Evaluate the collection and select the matched actors in the Outliner.")) .Visibility_Lambda([this]() { const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = SelectedNodesAttribute.Get(); if ((SelectedObjects.Num() == 1) && SelectedObjects[0].IsValid() && SelectedObjects[0]->IsA<UMovieGraphCollectionNode>()) { return EVisibility::Visible; } return EVisibility::Hidden; }) .OnClicked_Lambda([this]() { EvaluateCollectionAndSelect(); return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("FoliageEditMode.SelectAll")) ] ]
```

<a id="sym-513126"></a>

## SMovieGraphSyncCollectionToOutlinerButton::Construct::__anon311a1f580102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 71 · function

```
SMovieGraphSyncCollectionToOutlinerButton::Construct::__anon311a1f580102()
```

Лямбда AST · строки 71–79

```
70 Захват лямбды — [this]
72 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = SelectedNodesAttribute.Get();
73 Если ((SelectedObjects.Num() == 1) && SelectedObjects[0].IsValid() && SelectedObjects[0]->IsA<UMovieGraphCollectionNode>())
75   Возвращает EVisibility::Visible
78 Возвращает EVisibility::Hidden
```

<a id="sym-513127"></a>

## SMovieGraphSyncCollectionToOutlinerButton::Construct::__anon311a1f580202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 81 · function

```
SMovieGraphSyncCollectionToOutlinerButton::Construct::__anon311a1f580202()
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this]
82 Вызывает EvaluateCollectionAndSelect()
84 Возвращает FReply::Handled()
```

<a id="sym-513128"></a>

## SMovieGraphSyncCollectionToOutlinerButton::EvaluateCollectionAndSelect

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 94 · function

```
void SMovieGraphSyncCollectionToOutlinerButton::EvaluateCollectionAndSelect() const
```

AST · строки 94–126

```
96 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = SelectedNodesAttribute.Get();
97 Если ((SelectedObjects.Num() != 1) || !SelectedObjects[0].IsValid())
99   Завершает вызов без значения
102 Если (const UMovieGraphCollectionNode* CollectionNode = Cast<UMovieGraphCollectionNode>(SelectedObjects[0]))
105   Объявляет — const FMovieGraphEvaluationResult EvaluationResult = CollectionNode->Collection->EvaluateActorsAndComponents(GEditor->GetEditorWorldContext().World());
110   Вызывает GEditor->GetSelectedActors()->Modify()
111   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
112   Вызывает GEditor->GetSelectedActors()->DeselectAll()
114   Перебор — for (AActor* Actor : EvaluationResult.MatchingActors)
116     Объявляет — constexpr bool bShouldSelect = true;
117     Объявляет — constexpr bool bNotifyAfterSelect = false;
118     Объявляет — constexpr bool bSelectEvenIfHidden = true;
119     Вызывает GEditor->SelectActor(Actor, bShouldSelect, bNotifyAfterSelect, bSelectEvenIfHidden)
122   Объявляет — constexpr bool bNotify = false;
123   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(bNotify)
```

<a id="sym-513129"></a>

## FMovieGraphDetailsRootObjectCustomization::FMovieGraphDetailsRootObjectCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 132 · function

```
FMovieGraphDetailsRootObjectCustomization::FMovieGraphDetailsRootObjectCustomization(const TSharedRef<IDetailsView> & InDetailsView)
```

AST · строки 132–136

```
133 Инициализирует — : DetailsView(InDetailsView)
134 Пустое тело функции.
```

<a id="sym-513130"></a>

## FMovieGraphDetailsRootObjectCustomization::CustomizeObjectHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 139 · function

```
TSharedPtr<SWidget> FMovieGraphDetailsRootObjectCustomization::CustomizeObjectHeader(const FDetailsObjectSet & InRootObjectSet,const TSharedPtr<ITableRow> & InTableRow)
```

AST · строки 139–157

```
141 Объявляет — FText DisplayName = InRootObjectSet.CommonBaseClass->GetDisplayNameText();
142 Если (const UMovieGraphNode* GraphNode = Cast<const UMovieGraphNode>(InRootObjectSet.RootObjects[0]))
144   Записывает в DisplayName значение GraphNode->GetNodeTitle()
147 Возвращает SNew(SBox) .Padding(5.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(DisplayName) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ]
```

<a id="sym-513131"></a>

## FMovieGraphDetailsRootObjectCustomization::AreObjectsVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 159 · function

```
bool FMovieGraphDetailsRootObjectCustomization::AreObjectsVisible(const FDetailsObjectSet & InRootObjectSet) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–162

```
161 Возвращает true
```

<a id="sym-513132"></a>

## FMovieGraphDetailsRootObjectCustomization::ShouldDisplayHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 164 · function

```
bool FMovieGraphDetailsRootObjectCustomization::ShouldDisplayHeader(const FDetailsObjectSet & InRootObjectSet) const
```

AST · строки 164–173

```
167 Если (DetailsView.IsValid())
169   Возвращает DetailsView.Pin()->GetSelectedObjects().Num() > 1
172 Возвращает true
```

<a id="sym-513133"></a>

## FMovieGraphAssetToolkit::FMovieGraphAssetToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 180 · function

```
FMovieGraphAssetToolkit::FMovieGraphAssetToolkit()
```

AST · строки 180–183

```
181 Инициализирует — : bIsInternalSelectionChange(false)
182 Пустое тело функции.
```

<a id="sym-513134"></a>

## FMovieGraphAssetToolkit::RegisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 185 · function

```
void FMovieGraphAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 185–211

```
187 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory( LOCTEXT("WorkspaceMenu_MovieGraphAssetToolkit", "Render Graph Editor"))
190 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
192 Вызывает InTabManager->RegisterTabSpawner(GraphTabId, FOnSpawnTab::CreateSP(this, &FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor)) .SetDisplayName(LOCTEXT("RenderGraphTab", "Render Graph")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
197 Вызывает InTabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
202 Вызывает InTabManager->RegisterTabSpawner(MembersTabId, FOnSpawnTab::CreateSP(this, &FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers)) .SetDisplayName(LOCTEXT("MembersTab", "Members")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
207 Вызывает InTabManager->RegisterTabSpawner(ActiveRenderSettingsTabId, FOnSpawnTab::CreateSP(this, &FMovieGraphAssetToolkit::SpawnTab_RenderGraphActiveRenderSettings)) .SetDisplayName(LOCTEXT("ActiveRenderSettingsTab", "Active Render Settings")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Debug"))
```

<a id="sym-513135"></a>

## FMovieGraphAssetToolkit::UnregisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 213 · function

```
void FMovieGraphAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 213–221

```
215 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
217 Вызывает InTabManager->UnregisterTabSpawner(GraphTabId)
218 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabId)
219 Вызывает InTabManager->UnregisterTabSpawner(MembersTabId)
220 Вызывает InTabManager->UnregisterTabSpawner(ActiveRenderSettingsTabId)
```

<a id="sym-513136"></a>

## FMovieGraphAssetToolkit::InitMovieGraphAssetToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 223 · function

```
void FMovieGraphAssetToolkit::InitMovieGraphAssetToolkit(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UMovieGraphConfig * InitGraph)
```

AST · строки 223–282

```
225 Записывает в InitialGraph значение InitGraph
230 Объявляет — const FName LayoutString = FName("MoviePipelineRenderGraphEditor2");
233 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout(FName(LayoutString)) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(1.f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(MembersTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ->AddTab(GraphTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(DetailsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ActiveRenderSettingsTabId, ETabState::OpenedTab) ) ) ) );
276 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
277 Объявляет — const bool bCreateDefaultToolbar = true;
278 Вызывает InitAssetEditor(Mode, InitToolkitHost, AppIdentifier, Layout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InitGraph)
280 Вызывает BindGraphCommands()
281 Вызывает ExtendToolkitMenu()
```

<a id="sym-513137"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 284 · function

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor(const FSpawnTabArgs & Args)
```

AST · строки 284–324

```
286 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("GraphTab_Title", "Graph")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GetDefaultGraphEditWarning() ] + SVerticalBox::Slot() [ SAssignNew(MovieGraphWidget, SMoviePipelineGraphPanel) .Graph(InitialGraph) .OnGraphSelectionChanged_Lambda([this](const TArray<UObject*>& NewSelection) -> void { if (bIsInternalSelectionChange) { return; } // Reset selection in the Members panel if (MembersTabContent.IsValid()) { TGuardValue<bool> GuardSelectionChange(bIsInternalSelectionChange, true); MembersTabContent->ClearSelection(); } if (SelectedGraphObjectsDetailsWidget.IsValid()) { SelectedGraphObjectsDetailsWidget->SetObjects(NewSelection); } }) ] ];
323 Возвращает NewDockTab
```

<a id="sym-513138"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor::__anon311a1f580302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 302 · function

```
void FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor::__anon311a1f580302(const TArray<UObject*>& NewSelection)
```

Лямбда AST · строки 302–319

```
301 Захват лямбды — [this]
303 Если (bIsInternalSelectionChange)
305   Завершает вызов без значения
309 Если (MembersTabContent.IsValid())
311   Объявляет — TGuardValue<bool> GuardSelectionChange(bIsInternalSelectionChange, true);
312   Вызывает MembersTabContent->ClearSelection()
315 Если (SelectedGraphObjectsDetailsWidget.IsValid())
317   Вызывает SelectedGraphObjectsDetailsWidget->SetObjects(NewSelection)
```

<a id="sym-513139"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 326 · function

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers(const FSpawnTabArgs & Args)
```

AST · строки 326–367

```
328 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("MembersTab_Title", "Members")) [ SAssignNew(MembersTabContent, SMovieGraphMembersTabContent) .Editor(SharedThis(this)) .Graph(InitialGraph) .OnActionSelected_Lambda([this](const TArray<TSharedPtr<FEdGraphSchemaAction>>& Selection, ESelectInfo::Type Type) { if (bIsInternalSelectionChange) { return; } // Reset selection in the graph if (MovieGraphWidget.IsValid()) { TGuardValue<bool> GuardSelectionChange(bIsInternalSelectionChange, true); MovieGraphWidget->ClearGraphSelection(); } TArray<UObject*> SelectedObjects; for (const TSharedPtr<FEdGraphSchemaAction>& SelectedAction : Selection) { const FMovieGraphSchemaAction* GraphAction = static_cast<FMovieGraphSchemaAction*>(SelectedAction.Get()); if (GraphAction->ActionTarget) { SelectedObjects.Add(GraphAction->ActionTarget); } } if (SelectedGraphObjectsDetailsWidget.IsValid()) { SelectedGraphObjectsDetailsWidget->SetObjects(SelectedObjects); } }) ];
366 Возвращает NewDockTab
```

<a id="sym-513140"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers::__anon311a1f580402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 336 · function

```
FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers::__anon311a1f580402(const TArray<TSharedPtr<FEdGraphSchemaAction>>& Selection, ESelectInfo::Type Type)
```

Лямбда AST · строки 336–363

```
335 Захват лямбды — [this]
337 Если (bIsInternalSelectionChange)
339   Завершает вызов без значения
343 Если (MovieGraphWidget.IsValid())
345   Объявляет — TGuardValue<bool> GuardSelectionChange(bIsInternalSelectionChange, true);
346   Вызывает MovieGraphWidget->ClearGraphSelection()
349 Объявляет — TArray<UObject*> SelectedObjects;
350 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& SelectedAction : Selection)
352   Объявляет — const FMovieGraphSchemaAction* GraphAction = static_cast<FMovieGraphSchemaAction*>(SelectedAction.Get());
353   Если (GraphAction->ActionTarget)
355     Вызывает SelectedObjects.Add(GraphAction->ActionTarget)
359 Если (SelectedGraphObjectsDetailsWidget.IsValid())
361   Вызывает SelectedGraphObjectsDetailsWidget->SetObjects(SelectedObjects)
```

<a id="sym-513141"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 369 · function

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails(const FSpawnTabArgs & Args)
```

AST · строки 369–482

```
371 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
372 Объявляет — FDetailsViewArgs DetailsViewArgs;
373 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
374 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
375 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
376 Записывает в DetailsViewArgs.bHideSelectionTip значение true
377 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
378 Записывает в DetailsViewArgs.ViewIdentifier значение "MovieGraphSettings"
379 Записывает в DetailsViewArgs.bLockable значение false
380 Записывает в DetailsViewArgs.bShowSectionSelector значение true
382 Вызывает RegisterDetailsViewSections()
384 Записывает в SelectedGraphObjectsDetailsWidget значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
385 Вызывает SelectedGraphObjectsDetailsWidget->SetRootObjectCustomizationInstance( MakeShared<FMovieGraphDetailsRootObjectCustomization>(SelectedGraphObjectsDetailsWidget.ToSharedRef()))
388 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphMember::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphMemberCustomization::MakeInstance))
392 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphNodeCustomization::MakeInstance))
396 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphSelectNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphSelectNodeCustomization::MakeInstance))
400 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphSetCVarValueNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphSetCVarValueNodeCustomization::MakeInstance))
404 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphApplyCVarPresetNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphApplyCVarPresetNodeCustomization::MakeInstance))
408 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphMaterialParameterCollectionModifierNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphMaterialParameterCollectionModifierNodeCustomization::MakeInstance))
412 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyTypeLayout( UMovieGraphShowFlags::StaticClass()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphShowFlagsCustomization::MakeInstance))
416 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyTypeLayout( FMovieGraphMetadataAttribute::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphMetadataAttributeCustomization::MakeInstance))
420 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyTypeLayout( FMovieGraphVersioningSettings::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphVersioningSettingsCustomization::MakeInstance))
424 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphImageSequenceOutputNode_EXR::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphMultiLayerEXRNodeCustomization::MakeInstance))
428 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphCollectionNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphCollectionsCustomization::MakeInstance))
432 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphModifierNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphModifiersCustomization::MakeInstance))
436 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphLightModifierNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphLightModifierCustomization::MakeInstance))
440 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyTypeLayout( FMoviePipelinePostProcessPass::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphPostProcessPassCustomization::MakeInstance))
444 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphPathTracerRenderPassNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphPathTracedRendererNodeCustomization::MakeInstance))
448 Вызывает SelectedGraphObjectsDetailsWidget->RegisterInstancedCustomPropertyLayout( UMovieGraphExecuteScriptNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphExecuteScriptNodeCustomization::MakeInstance))
452 Объявляет — TSharedRef<SWidget> CustomContent = SAssignNew(NameAreaCustomContent, SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SMovieGraphSyncCollectionToOutlinerButton) .SelectedNodes_Lambda([this]() { return SelectedGraphObjectsDetailsWidget->GetSelectedObjects(); }) ];
462 Вызывает SelectedGraphObjectsDetailsWidget->SetNameAreaCustomContent(CustomContent)
464 Возвращает SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("DetailsTab_Title", "Details")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.f, 4.f, 0.f, 0.f) .AutoHeight() [ SelectedGraphObjectsDetailsWidget->GetNameAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() [ SelectedGraphObjectsDetailsWidget.ToSharedRef() ] ]
```

<a id="sym-513142"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails::__anon311a1f580502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 457 · function

```
FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails::__anon311a1f580502()
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [this]
458 Возвращает SelectedGraphObjectsDetailsWidget->GetSelectedObjects()
```

<a id="sym-513143"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphActiveRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 484 · function

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphActiveRenderSettings(const FSpawnTabArgs & Args)
```

AST · строки 484–493

```
486 Возвращает SNew(SDockTab) .TabColorScale(GetTabColorScale()) .Label(LOCTEXT("ActiveRenderSettings_Title", "Active Render Settings")) [ SAssignNew(ActiveRenderSettingsTabContent, SMovieGraphActiveRenderSettingsTabContent) .Graph(InitialGraph) ]
```

<a id="sym-513144"></a>

## FMovieGraphAssetToolkit::RegisterDetailsViewSections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 495 · function

```
void FMovieGraphAssetToolkit::RegisterDetailsViewSections()
```

AST · строки 495–527

```
497 Объявляет — static const FName PropertyEditor("PropertyEditor");
498 Объявляет — static const FName CategoryMetadataKey("Category");
499 Объявляет — static const TArray<FString> CategoriesToExclude = { FString(TEXT("Tags")) };
501 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
504 Перебор — for (const UClass* NodeClass : UMovieGraphSchema::GetNodeClasses())
506   Цикл — for (TFieldIterator<FProperty> PropertyIt(NodeClass); PropertyIt; ++PropertyIt)
508     Объявляет — const FProperty* NodeProperty = *PropertyIt;
509     Объявляет — const FString* CategoryMetadata = NodeProperty->FindMetaData(CategoryMetadataKey);
511     Если (CategoryMetadata && !CategoryMetadata->IsEmpty() && !CategoriesToExclude.Contains(*CategoryMetadata))
514       Если (CategoryMetadata->Contains(TEXT("|")))
516         Переходит к следующей итерации — continue;
519       Объявляет — const FName SectionName = FName(*CategoryMetadata);
520       Объявляет — const FText LocalizedCategory = FObjectEditorUtils::GetCategoryText(NodeProperty);
522       Объявляет — const TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(NodeClass->GetFName(), SectionName, LocalizedCategory);
523       Вызывает Section->AddCategory(SectionName)
```

<a id="sym-513145"></a>

## FMovieGraphAssetToolkit::BindGraphCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 529 · function

```
void FMovieGraphAssetToolkit::BindGraphCommands()
```

AST · строки 529–548

```
531 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::DeleteSelectedMembers), FCanExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::CanDeleteSelectedMembers))
535 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::DuplicateSelectedMembers), FCanExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::CanDuplicateSelectedMembers), FIsActionChecked::CreateLambda([]() { return false; }), FCanExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::IsDuplicateVisible))
541 Вызывает ToolkitCommands->MapAction(FMoviePipelineCommands::Get().ZoomToWindow, FExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::OnZoomToWindow), FCanExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::CanZoomToWindow))
545 Вызывает ToolkitCommands->MapAction(FMoviePipelineCommands::Get().ZoomToSelection, FExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::OnZoomToSelection), FCanExecuteAction::CreateSP(this, &FMovieGraphAssetToolkit::CanZoomToSelection))
```

<a id="sym-513146"></a>

## FMovieGraphAssetToolkit::BindGraphCommands::__anon311a1f580602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 538 · function

```
FMovieGraphAssetToolkit::BindGraphCommands::__anon311a1f580602()
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — []
538 Возвращает false
```

<a id="sym-513147"></a>

## FMovieGraphAssetToolkit::ExtendToolkitMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 550 · function

```
void FMovieGraphAssetToolkit::ExtendToolkitMenu() const
```

AST · строки 550–571

```
552 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
553 Если (UToolMenu* MainMenu = ToolMenus->ExtendMenu(GetToolMenuName()))
555   Объявляет — FToolMenuSection& Section = MainMenu->FindOrAddSection(NAME_None);
556   Если (!Section.FindEntry("View"))
558     Записывает в Section.AddSubMenu( "View", LOCTEXT("ViewMenu", "View"), LOCTEXT("ViewMenu_ToolTip", "Open the View menu"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FToolMenuSection& ZoomSection = InMenu->AddSection("ViewZoom", LOCTEXT("ViewMenuZoomHeading", "Zoom")); ZoomSection.AddMenuEntry(FMoviePipelineCommands::Get().ZoomToWindow); ZoomSection.AddMenuEntry(FMoviePipelineCommands::Get().ZoomToSelection); }) ).InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
```

<a id="sym-513148"></a>

## FMovieGraphAssetToolkit::ExtendToolkitMenu::__anon311a1f580702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 563 · function

```
FMovieGraphAssetToolkit::ExtendToolkitMenu::__anon311a1f580702(UToolMenu* InMenu)
```

Лямбда AST · строки 563–567

```
562 Захват лямбды — []
564 Объявляет — FToolMenuSection& ZoomSection = InMenu->AddSection("ViewZoom", LOCTEXT("ViewMenuZoomHeading", "Zoom"));
565 Вызывает ZoomSection.AddMenuEntry(FMoviePipelineCommands::Get().ZoomToWindow)
566 Вызывает ZoomSection.AddMenuEntry(FMoviePipelineCommands::Get().ZoomToSelection)
```

<a id="sym-513149"></a>

## FMovieGraphAssetToolkit::DeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 573 · function

```
void FMovieGraphAssetToolkit::DeleteSelectedMembers()
```

AST · строки 573–579

```
575 Если (MembersTabContent.IsValid())
577   Вызывает MembersTabContent->DeleteSelectedMembers()
```

<a id="sym-513150"></a>

## FMovieGraphAssetToolkit::CanDeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 581 · function

```
bool FMovieGraphAssetToolkit::CanDeleteSelectedMembers()
```

AST · строки 581–589

```
583 Если (MembersTabContent.IsValid())
585   Возвращает MembersTabContent->CanDeleteSelectedMembers()
588 Возвращает false
```

<a id="sym-513151"></a>

## FMovieGraphAssetToolkit::DuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 591 · function

```
void FMovieGraphAssetToolkit::DuplicateSelectedMembers()
```

AST · строки 591–597

```
593 Если (MembersTabContent.IsValid())
595   Вызывает MembersTabContent->DuplicateSelectedMembers()
```

<a id="sym-513152"></a>

## FMovieGraphAssetToolkit::CanDuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 599 · function

```
bool FMovieGraphAssetToolkit::CanDuplicateSelectedMembers()
```

AST · строки 599–607

```
601 Если (MembersTabContent.IsValid())
603   Возвращает MembersTabContent->CanDuplicateSelectedMembers()
606 Возвращает false
```

<a id="sym-513153"></a>

## FMovieGraphAssetToolkit::IsDuplicateVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 609 · function

```
bool FMovieGraphAssetToolkit::IsDuplicateVisible()
```

Возвращает результат CanDuplicateSelectedMembers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает CanDuplicateSelectedMembers()
```

<a id="sym-513154"></a>

## FMovieGraphAssetToolkit::OnZoomToWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 614 · function

```
void FMovieGraphAssetToolkit::OnZoomToWindow() const
```

AST · строки 614–624

```
616 Если (MovieGraphWidget.IsValid())
618   Если (const TSharedPtr<SGraphEditor> GraphEditor = MovieGraphWidget->GetGraphEditor().Pin())
620     Объявляет — constexpr bool bOnlySelection = false;
621     Вызывает GraphEditor->ZoomToFit(bOnlySelection)
```

<a id="sym-513155"></a>

## FMovieGraphAssetToolkit::CanZoomToWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 626 · function

```
bool FMovieGraphAssetToolkit::CanZoomToWindow() const
```

AST · строки 626–629

```
628 Возвращает MovieGraphWidget.IsValid() && MovieGraphWidget->GetGraphEditor().IsValid()
```

<a id="sym-513156"></a>

## FMovieGraphAssetToolkit::OnZoomToSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 631 · function

```
void FMovieGraphAssetToolkit::OnZoomToSelection() const
```

AST · строки 631–641

```
633 Если (MovieGraphWidget.IsValid())
635   Если (const TSharedPtr<SGraphEditor> GraphEditor = MovieGraphWidget->GetGraphEditor().Pin())
637     Объявляет — constexpr bool bOnlySelection = true;
638     Вызывает GraphEditor->ZoomToFit(bOnlySelection)
```

<a id="sym-513157"></a>

## FMovieGraphAssetToolkit::CanZoomToSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 643 · function

```
bool FMovieGraphAssetToolkit::CanZoomToSelection() const
```

AST · строки 643–646

```
645 Возвращает MovieGraphWidget.IsValid() && MovieGraphWidget->GetGraphEditor().IsValid()
```

<a id="sym-513158"></a>

## FMovieGraphAssetToolkit::PersistEditorOnlyNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 648 · function

```
void FMovieGraphAssetToolkit::PersistEditorOnlyNodes() const
```

AST · строки 648–665

```
650 Если (InitialGraph && InitialGraph->PipelineEdGraph)
652   Объявляет — TArray<TObjectPtr<const UObject>> EditorOnlyNodes;
653   Перебор — for (const TObjectPtr<UEdGraphNode>& GraphEdNode : InitialGraph->PipelineEdGraph->Nodes)
656     Вызывает check(GraphEdNode)
657     Если (!GraphEdNode->IsA<UMoviePipelineEdGraphNodeBase>())
659       Вызывает EditorOnlyNodes.Add(GraphEdNode)
663   Вызывает InitialGraph->SetEditorOnlyNodes(EditorOnlyNodes)
```

<a id="sym-513159"></a>

## FMovieGraphAssetToolkit::GetDefaultGraphEditWarning

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 667 · function

```
TSharedRef<SWidget> FMovieGraphAssetToolkit::GetDefaultGraphEditWarning() const
```

AST · строки 667–705

```
670 Объявляет — bool bIsDefaultGraphBeingEdited = false;
671 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
672 Объявляет — const TSoftObjectPtr<UMovieGraphConfig> ProjectDefaultGraph = ProjectSettings->DefaultGraph;
673 Если (const UMovieGraphConfig* DefaultGraph = ProjectDefaultGraph.LoadSynchronous())
675   Записывает в bIsDefaultGraphBeingEdited значение (DefaultGraph == InitialGraph.Get())
678 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Warning")) .BorderBackgroundColor_Lambda([]() { FLinearColor WarningColor = FAppStyle::GetSlateColor("Colors.Warning").GetSpecifiedColor(); WarningColor.A = 0.3f; return WarningColor; }) .Padding(5.f) .Visibility(bIsDefaultGraphBeingEdited ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 5.f, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("GraphTab_EditingDefaultGraphWarning", "The default graph asset is being edited. 'Save As' to save a new graph asset.")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] ]
```

<a id="sym-513160"></a>

## FMovieGraphAssetToolkit::GetDefaultGraphEditWarning::__anon311a1f580802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 681 · function

```
FMovieGraphAssetToolkit::GetDefaultGraphEditWarning::__anon311a1f580802()
```

Лямбда AST · строки 681–685

```
680 Захват лямбды — []
682 Объявляет — FLinearColor WarningColor = FAppStyle::GetSlateColor("Colors.Warning").GetSpecifiedColor();
683 Записывает в WarningColor.A значение 0.3f
684 Возвращает WarningColor
```

<a id="sym-513161"></a>

## FMovieGraphAssetToolkit::GetToolkitFName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 707 · function

```
FName FMovieGraphAssetToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MovieGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает FName("MovieGraphEditor")
```

<a id="sym-513162"></a>

## FMovieGraphAssetToolkit::GetBaseToolkitName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 712 · function

```
FText FMovieGraphAssetToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "MovieGraphAppLabel", "Movie Graph Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает LOCTEXT("MovieGraphAppLabel", "Movie Graph Editor")
```

<a id="sym-513163"></a>

## FMovieGraphAssetToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 717 · function

```
FString FMovieGraphAssetToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "MovieGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает TEXT("MovieGraphEditor")
```

<a id="sym-513164"></a>

## FMovieGraphAssetToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 722 · function

```
FLinearColor FMovieGraphAssetToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 722–725

```
724 Возвращает FLinearColor::White
```

<a id="sym-513165"></a>

## FMovieGraphAssetToolkit::SaveAsset_Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 727 · function

```
void FMovieGraphAssetToolkit::SaveAsset_Execute()
```

AST · строки 727–737

```
730 Вызывает PersistEditorOnlyNodes()
734 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-513166"></a>

## FMovieGraphAssetToolkit::OnAssetsSavedAs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 739 · function

```
void FMovieGraphAssetToolkit::OnAssetsSavedAs(const TArray<UObject * > & SavedObjects)
```

AST · строки 739–756

```
741 Вызывает FAssetEditorToolkit::OnAssetsSavedAs(SavedObjects)
743 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
749 Перебор — for (UObject* SavedObject : SavedObjects)
751   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(SavedObject)
752   Вызывает AssetEditorSubsystem->NotifyAssetClosed(SavedObject, this)
755 Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(SavedObjects, ToolkitMode, ToolkitHost.Pin())
```

<a id="sym-513167"></a>

## FMovieGraphAssetToolkit::OnClose

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.cpp, строка 758 · function

```
void FMovieGraphAssetToolkit::OnClose()
```

AST · строки 758–764

```
761 Вызывает PersistEditorOnlyNodes()
763 Вызывает FAssetEditorToolkit::OnClose()
```

<a id="sym-513168"></a>

## SMovieGraphSyncCollectionToOutlinerButton::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 12 · function

```
SMovieGraphSyncCollectionToOutlinerButton::SLATE_BEGIN_ARGS(SMovieGraphSyncCollectionToOutlinerButton)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-513169"></a>

## SMovieGraphSyncCollectionToOutlinerButton::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 14 · prototype

```
SMovieGraphSyncCollectionToOutlinerButton::SLATE_ATTRIBUTE(TArray<TWeakObjectPtr<UObject>>,SelectedNodes)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The nodes selected in the graph.
```

<a id="sym-513170"></a>

## SMovieGraphSyncCollectionToOutlinerButton::EvaluateCollectionAndSelect

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 21 · prototype

```
void SMovieGraphSyncCollectionToOutlinerButton::EvaluateCollectionAndSelect() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513128)

Комментарий исходника

```
Evaluates the collection and selects all matches in the Outliner.
```

<a id="sym-513171"></a>

## FMovieGraphAssetToolkit::FMovieGraphAssetToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 31 · prototype

```
FMovieGraphAssetToolkit::FMovieGraphAssetToolkit()
```

[Разбор связанной реализации](symbols-0514.md#sym-513133)

<a id="sym-513172"></a>

## FMovieGraphAssetToolkit::~FMovieGraphAssetToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 32 · prototype

```
FMovieGraphAssetToolkit::~FMovieGraphAssetToolkit()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513173"></a>

## FMovieGraphAssetToolkit::RegisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 35 · prototype

```
void FMovieGraphAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0514.md#sym-513134)

Комментарий исходника

```
~ Begin FAssetEditorToolkit interface
```

<a id="sym-513174"></a>

## FMovieGraphAssetToolkit::UnregisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 36 · prototype

```
void FMovieGraphAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0514.md#sym-513135)

<a id="sym-513175"></a>

## FMovieGraphAssetToolkit::GetToolkitFName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 37 · prototype

```
FName FMovieGraphAssetToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513161)

<a id="sym-513176"></a>

## FMovieGraphAssetToolkit::GetBaseToolkitName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 38 · prototype

```
FText FMovieGraphAssetToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513162)

<a id="sym-513177"></a>

## FMovieGraphAssetToolkit::GetWorldCentricTabPrefix

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 39 · prototype

```
FString FMovieGraphAssetToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513163)

<a id="sym-513178"></a>

## FMovieGraphAssetToolkit::SaveAsset_Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 40 · prototype

```
void FMovieGraphAssetToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0514.md#sym-513165)

<a id="sym-513179"></a>

## FMovieGraphAssetToolkit::OnAssetsSavedAs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 41 · prototype

```
void FMovieGraphAssetToolkit::OnAssetsSavedAs(const TArray<UObject * > & SavedObjects)
```

[Разбор связанной реализации](symbols-0514.md#sym-513166)

<a id="sym-513180"></a>

## FMovieGraphAssetToolkit::OnClose

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 42 · prototype

```
void FMovieGraphAssetToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0514.md#sym-513167)

<a id="sym-513181"></a>

## FMovieGraphAssetToolkit::GetWorldCentricTabColorScale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 46 · prototype

```
FLinearColor FMovieGraphAssetToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513164)

Комментарий исходника

```
~ Begin IToolkit interface
```

<a id="sym-513182"></a>

## FMovieGraphAssetToolkit::InitMovieGraphAssetToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 49 · prototype

```
void FMovieGraphAssetToolkit::InitMovieGraphAssetToolkit(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UMovieGraphConfig * InitGraph)
```

[Разбор связанной реализации](symbols-0514.md#sym-513136)

<a id="sym-513183"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 52 · prototype

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0514.md#sym-513137)

<a id="sym-513184"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 53 · prototype

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphMembers(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0514.md#sym-513139)

<a id="sym-513185"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 54 · prototype

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0514.md#sym-513141)

<a id="sym-513186"></a>

## FMovieGraphAssetToolkit::SpawnTab_RenderGraphActiveRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 55 · prototype

```
TSharedRef<SDockTab> FMovieGraphAssetToolkit::SpawnTab_RenderGraphActiveRenderSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0514.md#sym-513143)

<a id="sym-513187"></a>

## FMovieGraphAssetToolkit::RegisterDetailsViewSections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 58 · prototype

```
void FMovieGraphAssetToolkit::RegisterDetailsViewSections()
```

[Разбор связанной реализации](symbols-0514.md#sym-513144)

Комментарий исходника

```
Register sections used by the graph's details panel.
```

<a id="sym-513188"></a>

## FMovieGraphAssetToolkit::BindGraphCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 61 · prototype

```
void FMovieGraphAssetToolkit::BindGraphCommands()
```

[Разбор связанной реализации](symbols-0514.md#sym-513145)

Комментарий исходника

```
Register commands used by the editor.
```

<a id="sym-513189"></a>

## FMovieGraphAssetToolkit::ExtendToolkitMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 64 · prototype

```
void FMovieGraphAssetToolkit::ExtendToolkitMenu() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513147)

Комментарий исходника

```
Adds additional commands to the toolkit's menu.
```

<a id="sym-513190"></a>

## FMovieGraphAssetToolkit::DeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 67 · prototype

```
void FMovieGraphAssetToolkit::DeleteSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513149)

Комментарий исходника

```
Deletes the member(s) which are currently selected.
```

<a id="sym-513191"></a>

## FMovieGraphAssetToolkit::CanDeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 70 · prototype

```
bool FMovieGraphAssetToolkit::CanDeleteSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513150)

Комментарий исходника

```
Determines if the selected member(s) can be deleted.
```

<a id="sym-513192"></a>

## FMovieGraphAssetToolkit::DuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 73 · prototype

```
void FMovieGraphAssetToolkit::DuplicateSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513151)

Комментарий исходника

```
Duplicates the member(s) which are currently selected.
```

<a id="sym-513193"></a>

## FMovieGraphAssetToolkit::CanDuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 76 · prototype

```
bool FMovieGraphAssetToolkit::CanDuplicateSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513152)

Комментарий исходника

```
Determines if the selected member(s) can be duplicated.
```

<a id="sym-513194"></a>

## FMovieGraphAssetToolkit::IsDuplicateVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 79 · prototype

```
bool FMovieGraphAssetToolkit::IsDuplicateVisible()
```

[Разбор связанной реализации](symbols-0514.md#sym-513153)

Комментарий исходника

```
Determines if the Duplicate action is visible for the selected members.
```

<a id="sym-513195"></a>

## FMovieGraphAssetToolkit::OnZoomToWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 82 · prototype

```
void FMovieGraphAssetToolkit::OnZoomToWindow() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513154)

Комментарий исходника

```
Frames the entire graph so it is visible.
```

<a id="sym-513196"></a>

## FMovieGraphAssetToolkit::CanZoomToWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 85 · prototype

```
bool FMovieGraphAssetToolkit::CanZoomToWindow() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513155)

Комментарий исходника

```
Determines if the entire graph can be framed.
```

<a id="sym-513197"></a>

## FMovieGraphAssetToolkit::OnZoomToSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 88 · prototype

```
void FMovieGraphAssetToolkit::OnZoomToSelection() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513156)

Комментарий исходника

```
Frames the selected node(s) so they are visible.
```

<a id="sym-513198"></a>

## FMovieGraphAssetToolkit::CanZoomToSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 91 · prototype

```
bool FMovieGraphAssetToolkit::CanZoomToSelection() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513157)

Комментарий исходника

```
Determines if the selected node(s) can be framed.
```

<a id="sym-513199"></a>

## FMovieGraphAssetToolkit::PersistEditorOnlyNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 94 · prototype

```
void FMovieGraphAssetToolkit::PersistEditorOnlyNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513158)

Комментарий исходника

```
Copies editor-only nodes to the underlying runtime graph so they can be restored later.
```

<a id="sym-513200"></a>

## FMovieGraphAssetToolkit::GetDefaultGraphEditWarning

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphAssetToolkit.h, строка 97 · prototype

```
TSharedRef<SWidget> FMovieGraphAssetToolkit::GetDefaultGraphEditWarning() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513159)

Комментарий исходника

```
Generate the widget that displays a warning banner if the default graph is being edited.
```

<a id="sym-513201"></a>

## UMovieGraphConfigFactory::UMovieGraphConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphConfigFactory.cpp, строка 13 · function

```
UMovieGraphConfigFactory::UMovieGraphConfigFactory()
```

AST · строки 13–18

```
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение false
17 Записывает в SupportedClass значение UMovieGraphConfig::StaticClass()
```

<a id="sym-513202"></a>

## UMovieGraphConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphConfigFactory.cpp, строка 20 · function

```
UObject * UMovieGraphConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–53

```
23 Если (InitialSubgraphAsset)
25   Объявляет — UMovieGraphConfig* NewGraph = NewObject<UMovieGraphConfig>(InParent, Class, Name, Flags);
26   Вызывает AddSubgraphNodeToGraph(NewGraph)
27   Возвращает NewGraph
30 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
31 Объявляет — const TSoftObjectPtr<UMovieGraphConfig> ProjectDefaultGraph = ProjectSettings->DefaultGraph;
34 Если (const UMovieGraphConfig* DefaultGraph = ProjectDefaultGraph.LoadSynchronous())
36   Возвращает DuplicateObject<UMovieGraphConfig>(DefaultGraph, InParent, Name)
41 Объявляет — const FSoftObjectPath DefaultGraphPath(UMovieRenderPipelineProjectSettings::GetDefaultGraphPath());
42 Если (const UMovieGraphConfig* DefaultGraph = Cast<UMovieGraphConfig>(DefaultGraphPath.TryLoad()))
44   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Could not load the default graph [%ls] specified in Project Settings. Falling back to MRQ-supplied default.", *DefaultGraphPath.GetAssetPathString())
46   Возвращает DuplicateObject<UMovieGraphConfig>(DefaultGraph, InParent, Name)
50 Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Could not load the default graph [%ls] supplied by MRQ. Falling back to an empty graph.", *DefaultGraphPath.GetAssetPathString())
52 Возвращает NewObject<UMovieGraphConfig>(InParent, Class, Name, Flags)
```

<a id="sym-513203"></a>

## UMovieGraphConfigFactory::AddSubgraphNodeToGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphConfigFactory.cpp, строка 55 · function

```
void UMovieGraphConfigFactory::AddSubgraphNodeToGraph(UMovieGraphConfig * InTargetGraph) const
```

AST · строки 55–100

```
57 Объявляет — auto ExposeSubgraphInputOutputOnTargetGraph = [InTargetGraph]( const UMovieGraphInterfaceBase* InSubgraphInputOrOutput, const bool bIsInput, UMovieGraphSubgraphNode* InSubgraphNode) { // Add a new member to the target graph if this is not the Globals pin (which already exists) if (InSubgraphInputOrOutput->GetMemberName() != UMovieGraphNode::GlobalsPinName) { UMovieGraphInterfaceBase* NewMember = bIsInput ? static_cast<UMovieGraphInterfaceBase*>(InTargetGraph->AddInput()) : static_cast<UMovieGraphInterfaceBase*>(InTargetGraph->AddOutput()); NewMember->SetMemberName(InSubgraphInputOrOutput->GetMemberName()); } UMovieGraphNode* FromNode = bIsInput ? InTargetGraph->GetInputNode() : InSubgraphNode; UMovieGraphNode* ToNode = bIsInput ? InSubgraphNode : InTargetGraph->GetOutputNode(); const FName FromPinLabel = *InSubgraphInputOrOutput->GetMemberName(); const FName ToPinLabel = *InSubgraphInputOrOutput->GetMemberName(); // Connect up the new member to the subgraph node InTargetGraph->AddLabeledEdge(FromNode, FromPinLabel, ToNode, ToPinLabel); };
78 Объявляет — UMovieGraphSubgraphNode* NewSubgraphNode = InTargetGraph->ConstructRuntimeNode<UMovieGraphSubgraphNode>();
79 Вызывает NewSubgraphNode->SetSubGraphAsset(InitialSubgraphAsset)
82 Объявляет — const int32 InputNodePosX = InTargetGraph->GetInputNode()->GetNodePosX();
83 Объявляет — const int32 OutputNodePosX = InTargetGraph->GetOutputNode()->GetNodePosX();
84 Вызывает NewSubgraphNode->SetNodePosX(InputNodePosX + ((OutputNodePosX - InputNodePosX) / 2.f))
85 Вызывает NewSubgraphNode->SetNodePosY(InTargetGraph->GetInputNode()->GetNodePosY())
88 Перебор — for (const UMovieGraphInput* SubgraphInput : InitialSubgraphAsset->GetInputs())
90   Объявляет — constexpr bool bIsInput = true;
91   Вызывает ExposeSubgraphInputOutputOnTargetGraph(SubgraphInput, bIsInput, NewSubgraphNode)
95 Перебор — for (const UMovieGraphOutput* SubgraphOutput : InitialSubgraphAsset->GetOutputs())
97   Объявляет — constexpr bool bIsInput = false;
98   Вызывает ExposeSubgraphInputOutputOnTargetGraph(SubgraphOutput, bIsInput, NewSubgraphNode)
```

<a id="sym-513204"></a>

## UMovieGraphConfigFactory::AddSubgraphNodeToGraph::__anonfcf95f200102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphConfigFactory.cpp, строка 59 · function

```
UMovieGraphConfigFactory::AddSubgraphNodeToGraph::__anonfcf95f200102( const UMovieGraphInterfaceBase* InSubgraphInputOrOutput, const bool bIsInput, UMovieGraphSubgraphNode* InSubgraphNode)
```

Лямбда AST · строки 59–76

```
57 Захват лямбды — [InTargetGraph]
61 Если (InSubgraphInputOrOutput->GetMemberName() != UMovieGraphNode::GlobalsPinName)
63   Объявляет — UMovieGraphInterfaceBase* NewMember = bIsInput ? static_cast<UMovieGraphInterfaceBase*>(InTargetGraph->AddInput()) : static_cast<UMovieGraphInterfaceBase*>(InTargetGraph->AddOutput());
66   Вызывает NewMember->SetMemberName(InSubgraphInputOrOutput->GetMemberName())
69 Объявляет — UMovieGraphNode* FromNode = bIsInput ? InTargetGraph->GetInputNode() : InSubgraphNode;
70 Объявляет — UMovieGraphNode* ToNode = bIsInput ? InSubgraphNode : InTargetGraph->GetOutputNode();
71 Объявляет — const FName FromPinLabel = *InSubgraphInputOrOutput->GetMemberName();
72 Объявляет — const FName ToPinLabel = *InSubgraphInputOrOutput->GetMemberName();
75 Вызывает InTargetGraph->AddLabeledEdge(FromNode, FromPinLabel, ToNode, ToPinLabel)
```

<a id="sym-513205"></a>

## FMovieGraphPanelPinFactory::CreatePin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphPinFactory.cpp, строка 8 · function

```
TSharedPtr<SGraphPin> FMovieGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 8–16

```
10 Если (InPin->GetSchema()->IsA<UMovieGraphSchema>() && InPin->PinType.PinCategory == UMovieGraphSchema::PC_Branch)
12   Возвращает SNew(SGraphPinExec, InPin)
15 Возвращает nullptr
```

<a id="sym-513206"></a>

## FMovieGraphPanelPinFactory::CreatePin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphPinFactory.h, строка 13 · prototype

```
TSharedPtr<class SGraphPin> FMovieGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513205)

Комментарий исходника

```
~ FGraphPanelPinFactory interface
```

<a id="sym-513207"></a>

## __anon0deeda4f0111::DEBUG_SaveAndOpenSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 71 · function

```
void __anon0deeda4f0111::DEBUG_SaveAndOpenSequence(const ULevelSequence * InTargetLevelSequence,const FString & InAssetPath)
```

AST · строки 71–105

```
73 Если (!IsValid(InTargetLevelSequence))
75   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "[%s]: Need a valid, non-null level sequence to save/open.", __FUNCTION__)
76   Завершает вызов без значения
79 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(*InAssetPath, FPackageName::GetAssetPackageExtension());
82 Объявляет — UPackage* NewPackage = CreatePackage(*InAssetPath);
83 Если (!NewPackage)
85   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "[%s]: Could not create new package.", __FUNCTION__)
86   Завершает вызов без значения
90 Объявляет — ULevelSequence* NewLevelSequence = CastChecked<ULevelSequence>(StaticDuplicateObject(InTargetLevelSequence, NewPackage));
91 Если (!NewLevelSequence)
93   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "[%s]: Unable to duplicate target sequence.", __FUNCTION__)
94   Завершает вызов без значения
98 Вызывает NewLevelSequence->ClearFlags(RF_Transient)
99 Вызывает NewLevelSequence->SetFlags(RF_Standalone | RF_Public)
100 Вызывает NewLevelSequence->MarkPackageDirty()
103 Вызывает SavePackageHelper(NewPackage, *PackageFilename, RF_Standalone, GWarn, SAVE_None)
104 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewLevelSequence)
```

<a id="sym-513208"></a>

## __anon0deeda4f0111::GetCurrentLevelSequenceOrWarn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 111 · function

```
ULevelSequence * __anon0deeda4f0111::GetCurrentLevelSequenceOrWarn(const TObjectPtr<const UMovieGraphQuickRenderModeSettings> & InModeSettings,EMovieGraphQuickRenderMode ActiveQuickRenderMode,const bool bWarn=true)
```

AST · строки 111–132

```
114 Объявляет — ULevelSequence* LevelSequenceOverride = InModeSettings->LevelSequenceOverride.LoadSynchronous();
115 Если (IsValid(LevelSequenceOverride))
117   Возвращает LevelSequenceOverride
120 Объявляет — ULevelSequence* CurrentLevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
121 Если (!CurrentLevelSequence && bWarn)
123   Объявляет — const FText ModeName = StaticEnum<EMovieGraphQuickRenderMode>()->GetDisplayNameTextByValue(static_cast<int64>(ActiveQuickRenderMode));
124   Объявляет — const FText MessageText = LOCTEXT("NoActiveSequenceWarning", "Quick Render needs a level sequence opened in Sequencer in order to function in the current mode [{0}]. Open a level sequence, then try again.");
126   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(MessageText, ModeName))
128   Возвращает nullptr
131 Возвращает CurrentLevelSequence
```

<a id="sym-513209"></a>

## __anon0deeda4f0111::GetWorldSpaceCameraTransform

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 138 · function

```
FTransform __anon0deeda4f0111::GetWorldSpaceCameraTransform(const AActor * InActor)
```

AST · строки 138–171

```
140 Если (!InActor)
142   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid camera detected in Quick Render. The render may not appear correct.")
143   Возвращает FTransform()
148 Объявляет — const ACameraActor* CameraActor = Cast<ACameraActor>(InActor);
149 Если (!CameraActor)
151   Возвращает InActor->GetTransform()
154 Объявляет — const UCameraComponent* CameraComponent = CameraActor->GetCameraComponent();
155 Если (!CameraComponent)
158   Возвращает InActor->GetTransform()
166 Объявляет — const FTransform ComponentRelTransform = CameraComponent->GetRelativeTransform();
167 Объявляет — const FTransform& ComponentWorldTransform = CameraComponent->GetComponentTransform();
168 Объявляет — const FTransform FinalTransform = ComponentRelTransform.Inverse() * ComponentWorldTransform;
170 Возвращает FinalTransform
```

<a id="sym-513210"></a>

## __anon0deeda4f0111::AddCameraTransformTrack

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 179 · function

```
void __anon0deeda4f0111::AddCameraTransformTrack(UMovieScene * InMovieScene,const FGuid & InCameraBindingGuid,const ACameraActor * InCameraToAdd)
```

AST · строки 179–215

```
181 Объявляет — UMovieScene3DTransformTrack* TransformTrack = InMovieScene->AddTrack<UMovieScene3DTransformTrack>(InCameraBindingGuid);
182 Если (!TransformTrack)
184   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to add Transform track for one or more cameras being used in Quick Render. The render may not appear correct.")
185   Завершает вызов без значения
188 Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection());
189 Если (!TransformSection)
191   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to add transforms for one or more cameras being used in Quick Render. The render may not appear correct.")
192   Завершает вызов без значения
195 Объявляет — const FTransform FinalTransform = GetWorldSpaceCameraTransform(InCameraToAdd);
197 Объявляет — const UE::Math::TVector<double> Location = FinalTransform.GetLocation();
198 Объявляет — const UE::Math::TVector<double> Rotation = FinalTransform.GetRotation().Euler();
199 Объявляет — const UE::Math::TVector<double> Scale = FinalTransform.GetScale3D();
201 Вызывает TransformTrack->AddSection(*TransformSection)
202 Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
203 Вызывает TransformSection->SetMask(FMovieSceneTransformMask(EMovieSceneTransformChannel::All))
205 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
206 Вызывает DoubleChannels[0]->SetDefault(Location.X)
207 Вызывает DoubleChannels[1]->SetDefault(Location.Y)
208 Вызывает DoubleChannels[2]->SetDefault(Location.Z)
209 Вызывает DoubleChannels[3]->SetDefault(Rotation.X)
210 Вызывает DoubleChannels[4]->SetDefault(Rotation.Y)
211 Вызывает DoubleChannels[5]->SetDefault(Rotation.Z)
212 Вызывает DoubleChannels[6]->SetDefault(Scale.X)
213 Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
214 Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
```

<a id="sym-513211"></a>

## FMovieGraphTransactionBlocker::FMovieGraphTransactionBlocker

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 225 · function

```
FMovieGraphTransactionBlocker::FMovieGraphTransactionBlocker()
```

AST · строки 225–230

```
227 Ветка препроцессора — #if WITH_EDITOR
228   Записывает в TransactionId значение GEditor->BeginTransaction(FText::GetEmpty())
```

<a id="sym-513212"></a>

## FMovieGraphTransactionBlocker::~FMovieGraphTransactionBlocker

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 232 · function

```
FMovieGraphTransactionBlocker::~FMovieGraphTransactionBlocker()
```

AST · строки 232–237

```
234 Ветка препроцессора — #if WITH_EDITOR
235   Вызывает GEditor->CancelTransaction(TransactionId)
```

<a id="sym-513213"></a>

## UMovieGraphQuickRenderSubsystem::BeginQuickRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 243 · function

```
void UMovieGraphQuickRenderSubsystem::BeginQuickRender(const EMovieGraphQuickRenderMode InQuickRenderMode,const UMovieGraphQuickRenderModeSettings * InQuickRenderSettings)
```

AST · строки 243–337

```
245 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
246 Вызывает check(Subsystem)
248 Если (Subsystem->IsRendering())
250   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: Rendering already in progress.")
251   Завершает вызов без значения
254 Записывает в QuickRenderMode значение InQuickRenderMode
257 Записывает в QuickRenderModeSettings значение InQuickRenderSettings
260 Объявляет — UWorld* EditorWorld = GetWorldOfType(EWorldType::Editor);
261 Если (!EditorWorld)
263   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: Could not find a currently active editor world.")
264   Завершает вызов без значения
268 Вызывает CachePrePieData(EditorWorld)
271 Если (!SetUpAllLevelSequences())
273   Завершает вызов без значения
277 Если (!AreModePrerequisitesMet())
279   Завершает вызов без значения
283 Объявляет — TObjectPtr<UMoviePipelineExecutorJob> NewJob = nullptr;
284 Если (!GenerateAndPopulateQueue(TemporaryQueue, NewJob, QuickRenderModeSettings))
286   Завершает вызов без значения
295 Объявляет — FString OutError;
296 Объявляет — FMovieGraphTraversalContext Context;
297 Записывает в Context.Job значение NewJob
298 Записывает в Context.RootGraph значение TemporaryGraph.Get()
299 Записывает в TemporaryEvaluatedGraph значение TemporaryGraph->CreateFlattenedGraph(Context, OutError)
300 Если (!TemporaryEvaluatedGraph)
302   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: Could not create an evaluated graph. Reason: %ls", *OutError)
303   Завершает вызов без значения
308 Вызывает ApplyQuickRenderUpdatesToDuplicateGraph(EditorWorld)
313 Записывает в TemporaryExecutor значение NewObject<UMoviePipelinePIEExecutor>(GetTransientPackage())
314 Вызывает TemporaryExecutor->SetAllowUsingUnsavedLevels(true)
315 Вызывает TemporaryExecutor->SetPostRenderAction(QuickRenderModeSettings->PostRenderBehavior)
318 Вызывает TemporaryExecutor->OnIndividualJobStarted().AddLambda([this, EditorWorld](UMoviePipelineExecutorJob* InJob) { PerformPreRenderSetup(EditorWorld); // DEBUG: If the rendering level sequence needs to be inspected in Sequencer for debugging, uncomment this line. // DEBUG_SaveAndOpenSequence(RenderingLevelSequence.Get(), TEXT("/Game/Temp/TempRenderingLevelSequence")); })
327 Вызывает TemporaryExecutor->OnExecutorFinished().AddLambda([this](UMoviePipelineExecutorBase* InExecutor, bool bSuccess) { RestorePreRenderState(); PerformPostRenderCleanup(); })
333 Вызывает FMoviePipelineTelemetry::SendQuickRenderRequestedTelemetry(InQuickRenderMode)
336 Вызывает Subsystem->RenderQueueInstanceWithExecutorInstance(TemporaryQueue.Get(), TemporaryExecutor.Get())
```

<a id="sym-513214"></a>

## UMovieGraphQuickRenderSubsystem::BeginQuickRender::__anon0deeda4f0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 319 · function

```
UMovieGraphQuickRenderSubsystem::BeginQuickRender::__anon0deeda4f0202(UMoviePipelineExecutorJob* InJob)
```

Лямбда AST · строки 319–324

```
318 Захват лямбды — [this, EditorWorld]
320 Вызывает PerformPreRenderSetup(EditorWorld)
```

<a id="sym-513215"></a>

## UMovieGraphQuickRenderSubsystem::BeginQuickRender::__anon0deeda4f0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 328 · function

```
UMovieGraphQuickRenderSubsystem::BeginQuickRender::__anon0deeda4f0302(UMoviePipelineExecutorBase* InExecutor, bool bSuccess)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [this]
329 Вызывает RestorePreRenderState()
330 Вызывает PerformPostRenderCleanup()
```

<a id="sym-513216"></a>

## UMovieGraphQuickRenderSubsystem::PlayLastRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 339 · function

```
void UMovieGraphQuickRenderSubsystem::PlayLastRender()
```

AST · строки 339–342

```
341 Вызывает FMoviePipelinePostRenderFileDisplayProcessor::OpenPreviousFiles(GetDefault<UMovieRenderGraphEditorSettings>()->PostRenderSettings)
```

<a id="sym-513217"></a>

## UMovieGraphQuickRenderSubsystem::CanPlayLastRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 344 · function

```
bool UMovieGraphQuickRenderSubsystem::CanPlayLastRender()
```

Возвращает результат FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles()
```

<a id="sym-513218"></a>

## UMovieGraphQuickRenderSubsystem::OpenOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 349 · function

```
void UMovieGraphQuickRenderSubsystem::OpenOutputDirectory(const UMovieGraphQuickRenderModeSettings * InQuickRenderSettings)
```

AST · строки 349–373

```
351 Если (!InQuickRenderSettings)
353   Завершает вызов без значения
357 Объявляет — TObjectPtr<UMoviePipelineExecutorJob> TempJob = nullptr;
358 Объявляет — TObjectPtr<UMoviePipelineQueue> TempQueue = nullptr;
359 Если (!GenerateAndPopulateQueue(TempQueue, TempJob, InQuickRenderSettings))
361   Завершает вызов без значения
364 Объявляет — const FString ResolvedOutputDirectory = UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob(TempJob);
366 Если (!ResolvedOutputDirectory.IsEmpty())
369   Вызывает IFileManager::Get().MakeDirectory(*ResolvedOutputDirectory, true)
371   Вызывает FPlatformProcess::ExploreFolder(*ResolvedOutputDirectory)
```

<a id="sym-513219"></a>

## UMovieGraphQuickRenderSubsystem::GetQuickRenderGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 375 · function

```
UMovieGraphConfig * UMovieGraphQuickRenderSubsystem::GetQuickRenderGraph(UMovieGraphConfig * InUserSpecifiedGraph,TMap<TObjectPtr<UMovieGraphConfig>,TObjectPtr<UMovieGraphConfig>> & OutOriginalToDupeMap)
```

AST · строки 375–407

```
377 Объявляет — UMovieGraphConfig* QuickRenderGraph = InUserSpecifiedGraph;
378 Если (!QuickRenderGraph)
380   Если (const UMovieRenderPipelineProjectSettings* MoviePipelineProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>())
382     Записывает в QuickRenderGraph значение MoviePipelineProjectSettings->DefaultQuickRenderGraph.LoadSynchronous()
383     Если (!QuickRenderGraph)
385       Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: The default graph specified in project settings could not be loaded.")
386       Возвращает nullptr
389   Иначе
391     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: Could not get the movie pipeline project settings.")
392     Возвращает nullptr
396 Если (!QuickRenderGraph)
398   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to Quick Render: No valid graph could be loaded.")
399   Возвращает nullptr
403 Объявляет — UMovieGraphConfig* DuplicateGraph = MoviePipeline::DuplicateConfigRecursive(QuickRenderGraph, OutOriginalToDupeMap);
404 Записывает в TemporaryGraph значение DuplicateGraph
406 Возвращает TemporaryGraph.Get()
```

<a id="sym-513220"></a>

## UMovieGraphQuickRenderSubsystem::GenerateAndPopulateQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 409 · function

```
bool UMovieGraphQuickRenderSubsystem::GenerateAndPopulateQueue(TObjectPtr<UMoviePipelineQueue> & OutQueue,TObjectPtr<UMoviePipelineExecutorJob> & OutJob,TObjectPtr<const UMovieGraphQuickRenderModeSettings> InQuickRenderSettings)
```

AST · строки 409–468

```
411 Если (!InQuickRenderSettings)
413   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Quick Render: Invalid mode settings provided.")
414   Возвращает false
417 Объявляет — UWorld* EditorWorld = GetWorldOfType(EWorldType::Editor);
418 Если (!EditorWorld)
420   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Quick Render: Could not find an editor world.")
421   Возвращает false
425 Записывает в OutQueue значение NewObject<UMoviePipelineQueue>(GetTransientPackage())
428 Записывает в OutJob значение OutQueue->AllocateNewJob(UMoviePipelineExecutorJob::StaticClass())
429 Вызывает OutJob->SetSequence(FSoftObjectPath(RenderingLevelSequence.Get()))
430 Записывает в OutJob->Map значение FSoftObjectPath(EditorWorld)
431 Записывает в OutJob->JobName значение FString(TEXT("QuickRender"))
434 Объявляет — const UMovieGraphConfig* QuickRenderGraph = GetQuickRenderGraph(InQuickRenderSettings->GraphPreset.LoadSynchronous(), OriginalGraphToDupeMap);
435 Если (!QuickRenderGraph)
438   Возвращает false
440 Вызывает OutJob->SetGraphPreset(QuickRenderGraph)
443 Перебор — for (const TObjectPtr<UMovieJobVariableAssignmentContainer>& IncomingVariableAssignment : InQuickRenderSettings->GraphVariableAssignments)
446   Объявляет — const UMovieGraphConfig* AssignmentGraph = IncomingVariableAssignment->GetGraphConfig().LoadSynchronous();
447   Объявляет — const TObjectPtr<UMovieGraphConfig>* DuplicateGraph = OriginalGraphToDupeMap.Find(AssignmentGraph);
448   Если (!DuplicateGraph)
450     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Quick Render: Unable to properly set variable overrides for graph [%ls].", *AssignmentGraph->GetName())
451     Переходит к следующей итерации — continue;
454   Объявляет — UMovieJobVariableAssignmentContainer* NewVariableAssignments = OutJob->GetOrCreateJobVariableAssignmentsForGraph(*DuplicateGraph);
456   Перебор — for (const UMovieGraphVariable* GraphVariable : (*DuplicateGraph)->GetVariables())
458     Объявляет — bool bIsVariableAssignmentEnabled = false;
459     Вызывает IncomingVariableAssignment->GetVariableAssignmentEnableState(GraphVariable, bIsVariableAssignmentEnabled)
462     Вызывает NewVariableAssignments->SetValueSerializedString(GraphVariable, IncomingVariableAssignment->GetValueSerializedString(GraphVariable))
463     Вызывает NewVariableAssignments->SetVariableAssignmentEnableState(GraphVariable, bIsVariableAssignmentEnabled)
467 Возвращает true
```

<a id="sym-513221"></a>

## UMovieGraphQuickRenderSubsystem::PerformPostRenderCleanup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 470 · function

```
void UMovieGraphQuickRenderSubsystem::PerformPostRenderCleanup()
```

AST · строки 470–481

```
473 Записывает в TemporaryQueue значение nullptr
474 Записывает в TemporaryGraph значение nullptr
475 Записывает в TemporaryExecutor значение nullptr
476 Записывает в TemporaryEvaluatedGraph значение nullptr
477 Вызывает OriginalGraphToDupeMap.Empty()
478 Записывает в RenderingLevelSequence значение nullptr
479 Записывает в UtilityLevelSequence значение nullptr
480 Записывает в QuickRenderModeSettings значение nullptr
```

<a id="sym-513222"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 483 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph(const UWorld * InEditorWorld)
```

AST · строки 483–572

```
485 Вызывает check(IsValid(TemporaryGraph))
489 Объявляет — UMovieGraphGlobalOutputSettingNode* GlobalOutputSettings = Cast<UMovieGraphGlobalOutputSettingNode>(InjectNodeIntoBranch(UMovieGraphGlobalOutputSettingNode::StaticClass(), UMovieGraphNode::GlobalsPinName));
491 Объявляет — auto SetStartFrame = [&GlobalOutputSettings](const int32 StartFrame) -> void { GlobalOutputSettings->bOverride_CustomPlaybackRangeStart = true; GlobalOutputSettings->CustomPlaybackRangeStart.Type = EMovieGraphSequenceRangeType::Custom; GlobalOutputSettings->CustomPlaybackRangeStart.Value = StartFrame; };
498 Объявляет — auto SetEndFrame = [&GlobalOutputSettings](const int32 EndFrame) -> void { GlobalOutputSettings->bOverride_CustomPlaybackRangeEnd = true; GlobalOutputSettings->CustomPlaybackRangeEnd.Type = EMovieGraphSequenceRangeType::Custom; GlobalOutputSettings->CustomPlaybackRangeEnd.Value = EndFrame; };
505 Объявляет — const TRange<FFrameNumber> PlaybackRange = GetPlaybackRange();
506 Если (!PlaybackRange.IsEmpty())
508   Объявляет — const int32 StartFrame = PlaybackRange.GetLowerBoundValue().Value;
509   Объявляет — const int32 EndFrame = PlaybackRange.GetUpperBoundValue().Value;
511   Вызывает SetStartFrame(StartFrame)
512   Вызывает SetEndFrame(EndFrame)
514   Вызывает UE_LOGF(LogMovieRenderPipeline, Display, "Quick Render Start Frame: %d, End Frame: %d", StartFrame, EndFrame)
520 Объявляет — const EMovieGraphQuickRenderViewportLookFlags LookFlags = static_cast<EMovieGraphQuickRenderViewportLookFlags>(QuickRenderModeSettings->ViewportLookFlags);
521 Если (LookFlags != EMovieGraphQuickRenderViewportLookFlags::None)
523   Объявляет — UMovieGraphApplyViewportLookNode* ApplyViewportLookNode = Cast<UMovieGraphApplyViewportLookNode>(InjectNodeIntoBranch(UMovieGraphApplyViewportLookNode::StaticClass(), UMovieGraphNode::GlobalsPinName));
524   Вызывает check(ApplyViewportLookNode)
526   Операция — #define APPLY_VIEWPORT_LOOK_FLAG(EnumName, FlagName) \ if (IsViewportLookFlagActive(EnumName)) \ { \ ApplyViewportLookNode->bOverride_b##FlagName = true; \ ApplyViewportLookNode->b##FlagName = true; \ } \
534   Вызывает APPLY_VIEWPORT_LOOK_FLAG(EMovieGraphQuickRenderViewportLookFlags::Ocio, Ocio)
535   Вызывает APPLY_VIEWPORT_LOOK_FLAG(EMovieGraphQuickRenderViewportLookFlags::ShowFlags, ShowFlags)
536   Вызывает APPLY_VIEWPORT_LOOK_FLAG(EMovieGraphQuickRenderViewportLookFlags::ViewMode, ViewMode)
537   Вызывает APPLY_VIEWPORT_LOOK_FLAG(EMovieGraphQuickRenderViewportLookFlags::Visibility, Visibility)
538   Операция — #undef APPLY_VIEWPORT_LOOK_FLAG
542 Если (IsViewportLookFlagActive(EMovieGraphQuickRenderViewportLookFlags::Visibility))
544   Вызывает ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorVisibility(InEditorWorld)
548 Если (IsViewportLookFlagActive(EMovieGraphQuickRenderViewportLookFlags::EditorOnlyActors))
550   Вызывает ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorOnlyActorVisibility(InEditorWorld)
554 Если (IsViewportLookFlagActive(EMovieGraphQuickRenderViewportLookFlags::Ocio))
556   Ветка препроцессора — #if WITH_OCIO
557     Если (const FEditorViewportClient* ViewportClient = UMovieGraphApplyViewportLookNode::GetViewportClient())
559       Если (const FOpenColorIODisplayConfiguration* OcioConfiguration = IOpenColorIOModule::Get().GetDisplayManager().GetDisplayConfiguration(ViewportClient))
561         Если (OcioConfiguration->bIsEnabled)
563           Вызывает ApplyQuickRenderUpdatesToDuplicateGraph_ApplyOcio(OcioConfiguration)
571 Вызывает ApplyQuickRenderUpdatesToDuplicateGraph_Scalability()
```

<a id="sym-513223"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph::__anon0deeda4f0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 492 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph::__anon0deeda4f0402(const int32 StartFrame)
```

Лямбда AST · строки 492–496

```
491 Захват лямбды — [&GlobalOutputSettings]
493 Записывает в GlobalOutputSettings->bOverride_CustomPlaybackRangeStart значение true
494 Записывает в GlobalOutputSettings->CustomPlaybackRangeStart.Type значение EMovieGraphSequenceRangeType::Custom
495 Записывает в GlobalOutputSettings->CustomPlaybackRangeStart.Value значение StartFrame
```

<a id="sym-513224"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph::__anon0deeda4f0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 499 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph::__anon0deeda4f0502(const int32 EndFrame)
```

Лямбда AST · строки 499–503

```
498 Захват лямбды — [&GlobalOutputSettings]
500 Записывает в GlobalOutputSettings->bOverride_CustomPlaybackRangeEnd значение true
501 Записывает в GlobalOutputSettings->CustomPlaybackRangeEnd.Type значение EMovieGraphSequenceRangeType::Custom
502 Записывает в GlobalOutputSettings->CustomPlaybackRangeEnd.Value значение EndFrame
```

<a id="sym-513225"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 574 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorVisibility(const UWorld * InEditorWorld)
```

AST · строки 574–616

```
576 Объявляет — TArray<FMovieGraphActorQueryEntry> VisibleActors;
577 Объявляет — TArray<FMovieGraphActorQueryEntry> HiddenActors;
580 Цикл — for (FActorIterator It(InEditorWorld); It; ++It)
582   Объявляет — AActor* Actor = *It;
584   Если (!Actor)
586     Переходит к следующей итерации — continue;
592   Если (Actor->GetClass() == ABrush::StaticClass())
594     Переходит к следующей итерации — continue;
597   Если (Actor->IsHiddenEd())
599     Объявляет — FMovieGraphActorQueryEntry& HiddenActorEntry = HiddenActors.AddDefaulted_GetRef();
600     Записывает в HiddenActorEntry.ActorToMatch значение Actor
602   Иначе
604     Объявляет — FMovieGraphActorQueryEntry& VisibleActorEntry = VisibleActors.AddDefaulted_GetRef();
605     Записывает в VisibleActorEntry.ActorToMatch значение Actor
609 Объявляет — UMovieGraphConditionGroupQuery_Actor* VisibleActorQuery = AddNewCollectionWithVisibilityModifier<UMovieGraphConditionGroupQuery_Actor>(TEXT("VISIBLE_ACTORS"), false);
611 Записывает в VisibleActorQuery->ActorsAndComponentsToMatch значение VisibleActors
613 Объявляет — UMovieGraphConditionGroupQuery_Actor* HiddenActorQuery = AddNewCollectionWithVisibilityModifier<UMovieGraphConditionGroupQuery_Actor>(TEXT("HIDDEN_ACTORS"), true);
615 Записывает в HiddenActorQuery->ActorsAndComponentsToMatch значение HiddenActors
```

<a id="sym-513226"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorOnlyActorVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 618 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorOnlyActorVisibility(const UWorld * InEditorWorld)
```

AST · строки 618–684

```
620 Объявляет — TArray<FMovieGraphActorQueryEntry> VisibleActors;
623 Цикл — for (FActorIterator It(InEditorWorld); It; ++It)
625   Объявляет — AActor* Actor = *It;
627   Если (!Actor)
629     Переходит к следующей итерации — continue;
632   Объявляет — bool bHasEditorOnlyComponent = false;
634   Перебор — for (const UActorComponent* ActorComponent : Actor->GetComponents())
636     Если (ActorComponent->IsEditorOnly())
638       Записывает в bHasEditorOnlyComponent значение true
639       Выходит из ближайшего цикла или switch — break;
643   Если (Actor->IsEditorOnly() || Actor->bIsEditorPreviewActor || bHasEditorOnlyComponent)
645     Объявляет — FMovieGraphActorQueryEntry& VisibleActorEntry = VisibleActors.AddDefaulted_GetRef();
646     Записывает в VisibleActorEntry.ActorToMatch значение Actor
650   Объявляет — static const FName ControlRigShapeActorName(TEXT("ControlRigShapeActor"));
655   Если (Actor->HasAnyFlags(RF_Transient) && (Actor->GetClass()->GetName() == ControlRigShapeActorName))
659     Если (!Actor->HasAnyFlags(RF_NonPIEDuplicateTransient))
661       Вызывает CachedPrePieData.TemporarilyNonTransientActors.Add(MakeWeakObjectPtr(Actor))
662       Вызывает Actor->SetFlags(RF_NonPIEDuplicateTransient)
665     Перебор — for (UActorComponent* Component : Actor->GetComponents())
667       Если (Component->HasAnyFlags(RF_Transient))
669         Если (!Component->HasAnyFlags(RF_NonPIEDuplicateTransient))
671           Вызывает CachedPrePieData.TemporarilyNonTransientComponents.Add(MakeWeakObjectPtr(Component))
672           Вызывает Component->SetFlags(RF_NonPIEDuplicateTransient)
679 Объявляет — constexpr bool bModifierShouldHide = false;
680 Объявляет — constexpr bool bProcessEditorOnlyActors = true;
681 Объявляет — UMovieGraphConditionGroupQuery_Actor* VisibleActorQuery = AddNewCollectionWithVisibilityModifier<UMovieGraphConditionGroupQuery_Actor>(TEXT("VISIBLE_EDITORONLY_ACTORS"), bModifierShouldHide, bProcessEditorOnlyActors);
683 Записывает в VisibleActorQuery->ActorsAndComponentsToMatch значение VisibleActors
```

<a id="sym-513227"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyOcio

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 686 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyOcio(const FOpenColorIODisplayConfiguration * InOcioConfiguration)
```

AST · строки 686–763

```
689 Перебор — for (const FName& BranchName : TemporaryEvaluatedGraph->GetBranchNames())
691   Объявляет — constexpr bool bIncludeCDOs = false;
692   Объявляет — constexpr bool bExactMatch = false;
693   Объявляет — const TArray<UMovieGraphFileOutputNode*> FileOutputNodes = TemporaryEvaluatedGraph->GetSettingsForBranch<UMovieGraphFileOutputNode>(BranchName, bIncludeCDOs, bExactMatch);
695   Объявляет — const TArray<UMovieGraphImagePassBaseNode*> ImagePassNodes = TemporaryEvaluatedGraph->GetSettingsForBranch<UMovieGraphImagePassBaseNode>(BranchName, bIncludeCDOs, bExactMatch);
699   Перебор — for (UMovieGraphFileOutputNode* FileOutputNode : FileOutputNodes)
701     Объявляет — static const FName OcioOverrideName(TEXT("bOverride_OCIOConfiguration"));
702     Объявляет — static const FName OcioConfigName(TEXT("OCIOConfiguration"));
706     Если (UMovieGraphNode* NewFileOutputNode = InjectNodeIntoBranch(FileOutputNode->GetClass(), BranchName))
710       Объявляет — const FBoolProperty* OverrideProp = FindFProperty<FBoolProperty>(NewFileOutputNode->GetClass(), OcioOverrideName);
711       Объявляет — const FStructProperty* OcioProp = FindFProperty<FStructProperty>(NewFileOutputNode->GetClass(), OcioConfigName);
713       Если (OverrideProp && OcioProp)
715         Вызывает OverrideProp->SetPropertyValue_InContainer(NewFileOutputNode, true)
716         Вызывает OcioProp->SetValue_InContainer(NewFileOutputNode, InOcioConfiguration)
722   Перебор — for (UMovieGraphImagePassBaseNode* ImagePassNode : ImagePassNodes)
724     Объявляет — static const FName AllowOcioName(TEXT("bAllowOCIO"));
725     Объявляет — static const FName DisableToneCurveOverrideName(TEXT("bOverride_bDisableToneCurve"));
726     Объявляет — static const FName DisableToneCurveName(TEXT("bDisableToneCurve"));
728     Объявляет — const FBoolProperty* AllowOcioProp = FindFProperty<FBoolProperty>(ImagePassNode->GetClass(), AllowOcioName);
729     Если (!AllowOcioProp)
732       Переходит к следующей итерации — continue;
736     Объявляет — bool AllowOcioValue;
737     Вызывает AllowOcioProp->GetValue_InContainer(ImagePassNode, &AllowOcioValue)
738     Если (!AllowOcioValue)
740       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Quick Render was set to apply viewport OCIO, but the renderer node [%ls] has Allow OCIO turned off. OCIO will not be applied in this node's render.", *ImagePassNode->GetName())
741       Переходит к следующей итерации — continue;
745     Если (UMovieGraphNode* NewNode = InjectNodeIntoBranch(ImagePassNode->GetClass(), BranchName))
749       Объявляет — UMovieGraphImagePassBaseNode* NewRendererNode = Cast<UMovieGraphImagePassBaseNode>(NewNode);
751       Объявляет — const FBoolProperty* DisableToneCurveOverrideProp = FindFProperty<FBoolProperty>(NewRendererNode->GetClass(), DisableToneCurveOverrideName);
752       Объявляет — const FBoolProperty* DisableToneCurveProp = FindFProperty<FBoolProperty>(NewRendererNode->GetClass(), DisableToneCurveName);
755       Если (DisableToneCurveOverrideProp && DisableToneCurveProp)
757         Вызывает DisableToneCurveOverrideProp->SetPropertyValue_InContainer(NewRendererNode, true)
758         Вызывает DisableToneCurveProp->SetPropertyValue_InContainer(NewRendererNode, true)
```

<a id="sym-513228"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_Scalability

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 765 · function

```
void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_Scalability()
```

AST · строки 765–811

```
767 Объявляет — constexpr bool bIncludeCDOs = false;
768 Объявляет — constexpr bool bExactMatch = true;
769 Объявляет — const UMovieGraphGlobalGameOverridesNode* GameOverridesNode = TemporaryEvaluatedGraph->GetSettingForBranch<UMovieGraphGlobalGameOverridesNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
774 Если (GameOverridesNode && GameOverridesNode->bOverride_ScalabilityQualityLevel)
776   Завершает вызов без значения
779 Если (UMovieGraphGlobalGameOverridesNode* NewGameOverridesNode = Cast<UMovieGraphGlobalGameOverridesNode>(InjectNodeIntoBranch(UMovieGraphGlobalGameOverridesNode::StaticClass(), UMovieGraphNode::GlobalsPinName)))
782   Объявляет — const Scalability::FQualityLevels QualityLevels = Scalability::GetQualityLevels();
783   Объявляет — const int32 MinQualityLevel = QualityLevels.GetMinQualityLevel();
784   Объявляет — const int32 QualityLevel = QualityLevels.GetSingleQualityLevel();
786   Объявляет — int32 QualityLevelToUse;
790   Если (QualityLevel != -1)
792     Записывает в QualityLevelToUse значение QualityLevel
794   Иначе
794     Если (MinQualityLevel != -1)
796       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Scalability settings are not all set to the same level, which is not supported by Quick Render. Using the minimum from all settings, which is [%ls].", *Scalability::GetScalabilityNameFromQualityLevel(MinQualityLevel).ToString())
799       Записывает в QualityLevelToUse значение MinQualityLevel
801     Иначе
803       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "One or more scalability settings are set to custom, which is not supported by Quick Render. Defaulting to High scalability")
805       Записывает в QualityLevelToUse значение 2
808   Записывает в NewGameOverridesNode->bOverride_ScalabilityQualityLevel значение true
809   Записывает в NewGameOverridesNode->ScalabilityQualityLevel значение static_cast<EMovieGraphScalabilityQualityLevel>(QualityLevelToUse)
```

<a id="sym-513229"></a>

## UMovieGraphQuickRenderSubsystem::AddNewCollectionWithVisibilityModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 814 · function

```
QueryType * UMovieGraphQuickRenderSubsystem::AddNewCollectionWithVisibilityModifier(const FString & InOperationName,const bool bModifierShouldHide,const bool bProcessEditorOnlyActors)
```

AST · строки 814–840

```
816 Объявляет — const UMovieGraphCollectionNode* NewCollectionNode = Cast<UMovieGraphCollectionNode>(InjectNodeIntoBranch(UMovieGraphCollectionNode::StaticClass(), UMovieGraphNode::GlobalsPinName));
818 Объявляет — const FString NewCollectionName(TEXT("__AUTOGEN_COLLECTION_") + InOperationName);
819 Вызывает NewCollectionNode->Collection->SetCollectionName(NewCollectionName)
821 Объявляет — QueryType* NewConditionGroupQuery = Cast<QueryType>(NewCollectionNode->Collection->AddConditionGroup()->AddQuery(QueryType::StaticClass()));
823 Объявляет — UMovieGraphModifierNode* NewModifierNode = Cast<UMovieGraphModifierNode>(InjectNodeIntoBranch(UMovieGraphModifierNode::StaticClass(), UMovieGraphNode::GlobalsPinName));
824 Записывает в NewModifierNode->ModifierName значение TEXT("__AUTOGEN_MODIFIER_") + InOperationName
825 Вызывает NewModifierNode->AddCollection(FName(NewCollectionName))
827 Объявляет — UMovieGraphRenderPropertyModifier* RenderPropertyModifier = Cast<UMovieGraphRenderPropertyModifier>(NewModifierNode->GetModifier(UMovieGraphRenderPropertyModifier::StaticClass()));
829 Записывает в RenderPropertyModifier->bOverride_bIsHidden значение true
830 Записывает в RenderPropertyModifier->bIsHidden значение bModifierShouldHide
832 Если (bProcessEditorOnlyActors)
834   Записывает в RenderPropertyModifier->bOverride_bProcessEditorOnlyActors значение true
835   Записывает в RenderPropertyModifier->bProcessEditorOnlyActors значение true
839 Возвращает NewConditionGroupQuery
```

<a id="sym-513230"></a>

## UMovieGraphQuickRenderSubsystem::InjectNodeIntoBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 842 · function

```
UMovieGraphNode * UMovieGraphQuickRenderSubsystem::InjectNodeIntoBranch(const TSubclassOf<UMovieGraphNode> NodeType,const FName & InBranchName) const
```

AST · строки 842–856

```
844 Вызывает check(IsValid(TemporaryGraph))
846 Объявляет — UMovieGraphNode* OutputNode = TemporaryGraph->GetOutputNode();
847 Если (!OutputNode->GetInputPin(InBranchName))
849   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Quick Render: Could not find branch [%ls] to inject a node override into. The render may look different than expected.", *InBranchName.ToString())
850   Возвращает nullptr
855 Возвращает TemporaryGraph->InsertBefore(OutputNode, NodeType, InBranchName)
```

<a id="sym-513231"></a>

## UMovieGraphQuickRenderSubsystem::AreModePrerequisitesMet

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 858 · function

```
bool UMovieGraphQuickRenderSubsystem::AreModePrerequisitesMet() const
```

AST · строки 858–876

```
860 Если (QuickRenderMode == EMovieGraphQuickRenderMode::SelectedCameras)
862   Объявляет — TArray<ACameraActor*> SelectedCameras;
863   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<ACameraActor>(SelectedCameras)
865   Если (SelectedCameras.IsEmpty())
867     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("NoCamerasSelectedWarning", "The 'Selected Camera(s)' mode needs at least one camera selected. Select some cameras in the Outliner, then try again."))
871     Возвращает false
875 Возвращает true
```

<a id="sym-513232"></a>

## UMovieGraphQuickRenderSubsystem::CachePrePieData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 878 · function

```
void UMovieGraphQuickRenderSubsystem::CachePrePieData(UWorld * InEditorWorld)
```

AST · строки 878–946

```
881 Цикл — for (auto It = TActorIterator<ALevelSequenceActor>(InEditorWorld); It; ++It)
883   Объявляет — const ALevelSequenceActor* LevelSequenceActor = *It;
884   Если (LevelSequenceActor->PlaybackSettings.bAutoPlay)
886     Записывает в (*It)->PlaybackSettings.bAutoPlay значение false
887     Вызывает CachedPrePieData.ModifiedLevelSequenceActors.Add(MakeWeakObjectPtr(*It))
892 Объявляет — TArray<ACameraActor*> CameraActors;
893 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<ACameraActor>(CameraActors)
894 Вызывает CopyToWeakArray(CachedPrePieData.SelectedCameras, CameraActors)
898 Если (const FLevelEditorViewportClient* ViewportClient = UMovieGraphApplyViewportLookNode::GetViewportClient())
900   Объявляет — const FLevelViewportActorLock& ActorLock = ViewportClient->IsLockedToCinematic() ? ViewportClient->GetCinematicActorLock() : ViewportClient->GetActorLock();
901   Если (ActorLock.HasValidLockedActor())
904     Вызывает CachedPrePieData.ViewportActorLock.Reset(DuplicateObject<AActor>(ActorLock.LockedActor.Get(), this))
908     Записывает в CachedPrePieData.bUseViewportActorLockWorldTransform значение true
909     Записывает в CachedPrePieData.ViewportActorLockWorldTransform значение GetWorldSpaceCameraTransform(ActorLock.LockedActor.Get())
914   Если (const UCameraComponent* PilotCamComponent = ViewportClient->GetCameraComponentForView())
916     Вызывает CachedPrePieData.ViewportActorLockCameraComponent.Reset(DuplicateObject<UCameraComponent>(PilotCamComponent, this))
920   Записывает в CachedPrePieData.ViewportCamera.bIsValid значение true
921   Записывает в CachedPrePieData.ViewportCamera.Location значение ViewportClient->GetViewLocation()
922   Записывает в CachedPrePieData.ViewportCamera.Rotation значение ViewportClient->GetViewRotation()
923   Записывает в CachedPrePieData.ViewportCamera.bIsPerspective значение ViewportClient->IsPerspective()
924   Записывает в CachedPrePieData.ViewportCamera.FOV значение ViewportClient->ViewFOV
925   Записывает в CachedPrePieData.ViewportCamera.AspectRatio значение ViewportClient->AspectRatio
926   Записывает в CachedPrePieData.ViewportCamera.OrthoWidth значение ViewportClient->Viewport ? ViewportClient->Viewport->GetSizeXY().X * ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport) : 0.f
932   Если (!CachedPrePieData.ViewportCamera.bIsPerspective)
934     Выбор ветви — switch (ViewportClient->ViewportType)
936       Ветка LVT_OrthoTop
936         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(-90.f, -180.f, 0.f)
936         Выходит из ближайшего цикла или switch — break;
937       Ветка LVT_OrthoBottom
937         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(90.f, 0.f, 0.f)
937         Выходит из ближайшего цикла или switch — break;
938       Ветка LVT_OrthoLeft
938         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(0.f, -90.f, 0.f)
938         Выходит из ближайшего цикла или switch — break;
939       Ветка LVT_OrthoRight
939         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(0.f, 90.f, 0.f)
939         Выходит из ближайшего цикла или switch — break;
940       Ветка LVT_OrthoBack
940         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(0.f, 0.f, 0.f)
940         Выходит из ближайшего цикла или switch — break;
941       Ветка LVT_OrthoFront
941         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(0.f, 180.f, 0.f)
941         Выходит из ближайшего цикла или switch — break;
942       Ветка default
942         Записывает в CachedPrePieData.ViewportCamera.Rotation значение FRotator(0.f, 0.f, 0.f)
942         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-513233"></a>

## UMovieGraphQuickRenderSubsystem::RestorePreRenderState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 948 · function

```
void UMovieGraphQuickRenderSubsystem::RestorePreRenderState()
```

AST · строки 948–1003

```
951 Перебор — for (const TWeakObjectPtr<ALevelSequenceActor>& LevelSequenceActor : CachedPrePieData.ModifiedLevelSequenceActors)
953   Если (LevelSequenceActor.IsValid())
955     Записывает в LevelSequenceActor->PlaybackSettings.bAutoPlay значение true
959 Вызывает CachedPrePieData.SelectedCameras.Empty()
962 Объявляет — UMovieSceneTrack* TrackToRemove = nullptr;
963 Перебор — for (UMovieSceneSection* Section : RenderingLevelSequence->GetMovieScene()->GetAllSections())
965   Если (const UMovieSceneSubSection* SubsequenceSection = Cast<UMovieSceneSubSection>(Section))
967     Если (SubsequenceSection->GetSequence() == UtilityLevelSequence.Get())
969       Записывает в TrackToRemove значение Section->GetTypedOuter<UMovieSceneTrack>()
970       Выходит из ближайшего цикла или switch — break;
975 Если (TrackToRemove)
977   Вызывает RenderingLevelSequence->GetMovieScene()->RemoveTrack(*TrackToRemove)
981 Перебор — for (const TWeakObjectPtr<UActorComponent>& SceneComponent : CachedPrePieData.TemporarilyNonTransientComponents)
983   Если (SceneComponent.IsValid())
985     Вызывает SceneComponent->ClearFlags(RF_NonPIEDuplicateTransient)
989 Перебор — for (const TWeakObjectPtr<AActor>& Actor : CachedPrePieData.TemporarilyNonTransientActors)
991   Если (Actor.IsValid())
993     Вызывает Actor->ClearFlags(RF_NonPIEDuplicateTransient)
997 Вызывает CachedPrePieData.TemporarilyNonTransientComponents.Empty()
998 Вызывает CachedPrePieData.TemporarilyNonTransientActors.Empty()
999 Вызывает CachedPrePieData.ViewportActorLock.Reset()
1000 Вызывает CachedPrePieData.ViewportActorLockCameraComponent.Reset()
1001 Записывает в CachedPrePieData.bUseViewportActorLockWorldTransform значение false
1002 Записывает в CachedPrePieData.ViewportCamera.bIsValid значение false
```

<a id="sym-513234"></a>

## UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1005 · function

```
ULevelSequence * UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence() const
```

AST · строки 1005–1046

```
1007 Объявляет — auto CreateTemporaryLevelSequence = []() -> ULevelSequence* { ULevelSequence* TemporaryLevelSequence = NewObject<ULevelSequence>(GetTransientPackage(), TEXT("QuickRenderSequence"), RF_Transient); TemporaryLevelSequence->Initialize(); return TemporaryLevelSequence; };
1017 Если (QuickRenderMode == EMovieGraphQuickRenderMode::CurrentViewport)
1019   Объявляет — constexpr bool bWarn = false;
1020   Объявляет — ULevelSequence* CurrentLevelSequence = GetCurrentLevelSequenceOrWarn(QuickRenderModeSettings, QuickRenderMode, bWarn);
1021   Если (IsValid(CurrentLevelSequence))
1023     Возвращает CurrentLevelSequence
1026   Возвращает CreateTemporaryLevelSequence()
1033 Если (QuickRenderMode == EMovieGraphQuickRenderMode::SelectedCameras)
1035   Возвращает CreateTemporaryLevelSequence()
1039 Объявляет — ULevelSequence* CurrentLevelSequence = GetCurrentLevelSequenceOrWarn(QuickRenderModeSettings, QuickRenderMode);
1040 Если (!CurrentLevelSequence)
1042   Возвращает nullptr
1045 Возвращает CurrentLevelSequence
```

<a id="sym-513235"></a>

## UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence::__anon0deeda4f0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1008 · function

```
ULevelSequence * UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence::__anon0deeda4f0602()
```

Лямбда AST · строки 1008–1013

```
1007 Захват лямбды — []
1009 Объявляет — ULevelSequence* TemporaryLevelSequence = NewObject<ULevelSequence>(GetTransientPackage(), TEXT("QuickRenderSequence"), RF_Transient);
1010 Вызывает TemporaryLevelSequence->Initialize()
1012 Возвращает TemporaryLevelSequence
```

<a id="sym-513236"></a>

## UMovieGraphQuickRenderSubsystem::SetUpUtilityLevelSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1048 · function

```
ULevelSequence * UMovieGraphQuickRenderSubsystem::SetUpUtilityLevelSequence() const
```

AST · строки 1048–1092

```
1050 Объявляет — ULevelSequence* UtilitySequence = NewObject<ULevelSequence>(GetTransientPackage(), TEXT("QuickRenderUtilitySequence"), RF_Transient);
1051 Вызывает UtilitySequence->Initialize()
1063 Если (QuickRenderMode == EMovieGraphQuickRenderMode::SelectedCameras)
1065   Объявляет — constexpr bool bWarn = false;
1066   Объявляет — ULevelSequence* CurrentLevelSequence = GetCurrentLevelSequenceOrWarn(QuickRenderModeSettings, QuickRenderMode, bWarn);
1068   Если (CurrentLevelSequence)
1070     Объявляет — UMovieScene* MovieScene = UtilitySequence->GetMovieScene();
1071     Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
1072     Объявляет — const FFrameRate DestinationRate = MovieScene->GetTickResolution();
1075     Объявляет — const FMovieSceneSequencePlaybackParams GlobalPosition = ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition();
1078     Цикл — for (int32 CameraIndex = 0; CameraIndex < CachedPrePieData.SelectedCameras.Num(); ++CameraIndex)
1080       Объявляет — UMovieSceneSubTrack* NewSubsequenceTrack = CastChecked<UMovieSceneSubTrack>(MovieScene->AddTrack(UMovieSceneSubTrack::StaticClass()));
1081       Объявляет — UMovieSceneSubSection* SequenceSubsection = NewSubsequenceTrack->AddSequence(CurrentLevelSequence, 0, 0);
1082       Записывает в SequenceSubsection->Parameters.StartFrameOffset значение FFrameRate::TransformTime(GlobalPosition.Frame.FrameNumber, DisplayRate, DestinationRate).GetFrame()
1083       Записывает в SequenceSubsection->Parameters.HierarchicalBias значение -100000
1084       Вызывает SequenceSubsection->SetRange(TRange<FFrameNumber>( FFrameRate::TransformTime(FFrameTime(CameraIndex), DisplayRate, DestinationRate).GetFrame(), FFrameRate::TransformTime(FFrameTime(CameraIndex + 1), DisplayRate, DestinationRate).GetFrame()))
1091 Возвращает UtilitySequence
```

<a id="sym-513237"></a>

## UMovieGraphQuickRenderSubsystem::SetUpAllLevelSequences

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1094 · function

```
bool UMovieGraphQuickRenderSubsystem::SetUpAllLevelSequences()
```

AST · строки 1094–1103

```
1097 Записывает в RenderingLevelSequence значение SetUpRenderingLevelSequence()
1100 Записывает в UtilityLevelSequence значение SetUpUtilityLevelSequence()
1102 Возвращает IsValid(RenderingLevelSequence) && IsValid(UtilityLevelSequence)
```

<a id="sym-513238"></a>

## UMovieGraphQuickRenderSubsystem::GetWorldOfType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1105 · function

```
UWorld * UMovieGraphQuickRenderSubsystem::GetWorldOfType(const EWorldType::Type WorldType) const
```

AST · строки 1105–1118

```
1107 Объявляет — UWorld* World = nullptr;
1108 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1110   Если (Context.WorldType == WorldType)
1112     Записывает в World значение Context.World()
1113     Выходит из ближайшего цикла или switch — break;
1117 Возвращает World
```

<a id="sym-513239"></a>

## UMovieGraphQuickRenderSubsystem::GetPlaybackRange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1120 · function

```
TRange<FFrameNumber> UMovieGraphQuickRenderSubsystem::GetPlaybackRange()
```

AST · строки 1120–1169

```
1122 Объявляет — FFrameNumber StartFrame;
1123 Объявляет — FFrameNumber EndFrame;
1126 Если (QuickRenderMode == EMovieGraphQuickRenderMode::CurrentViewport)
1129   Если (RenderingLevelSequence == ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence())
1131     Объявляет — const FMovieSceneSequencePlaybackParams GlobalPosition = ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition();
1133     Возвращает TRange<FFrameNumber>::Inclusive(GlobalPosition.Frame.FrameNumber, GlobalPosition.Frame.FrameNumber.Value + 1)
1136   Возвращает TRange<FFrameNumber>::Inclusive(0, 1)
1140 Если (QuickRenderMode == EMovieGraphQuickRenderMode::SelectedCameras)
1142   Возвращает TRange<FFrameNumber>::Inclusive(0, CachedPrePieData.SelectedCameras.Num())
1145 Если (QuickRenderModeSettings->FrameRangeType == EMovieGraphQuickRenderFrameRangeType::SelectionRange)
1147   Объявляет — const int32 SelectionStartFrame = ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeStart();
1148   Объявляет — const int32 SelectionEndFrame = ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeEnd();
1150   Если ((SelectionStartFrame != 0) || (SelectionEndFrame != 0))
1152     Записывает в StartFrame значение ConvertSubSequenceFrameToRootFrame(SelectionStartFrame)
1153     Записывает в EndFrame значение ConvertSubSequenceFrameToRootFrame(SelectionEndFrame)
1156 Иначе
1156   Если (QuickRenderModeSettings->FrameRangeType == EMovieGraphQuickRenderFrameRangeType::Custom)
1158     Записывает в StartFrame значение ConvertSubSequenceFrameToRootFrame(QuickRenderModeSettings->CustomStartFrame)
1159     Записывает в EndFrame значение ConvertSubSequenceFrameToRootFrame(QuickRenderModeSettings->CustomEndFrame)
1161   Иначе
1165     Возвращает TRange<FFrameNumber>::Empty()
1168 Возвращает TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame)
```

<a id="sym-513240"></a>

## UMovieGraphQuickRenderSubsystem::ConvertSubSequenceFrameToRootFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1171 · function

```
FFrameNumber UMovieGraphQuickRenderSubsystem::ConvertSubSequenceFrameToRootFrame(const int32 FrameNum) const
```

AST · строки 1171–1221

```
1175 Объявляет — const ULevelSequence* CurrentLevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
1176 Объявляет — const ULevelSequence* FocusedLevelSequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence();
1179 Если (CurrentLevelSequence == FocusedLevelSequence)
1181   Возвращает FrameNum
1185 Объявляет — const TArray<UMovieSceneSubSection*> SubSequenceHierarchy = ULevelSequenceEditorBlueprintLibrary::GetSubSequenceHierarchy();
1186 Если (SubSequenceHierarchy.IsEmpty())
1189   Возвращает FrameNum
1193 Объявляет — const UMovieSceneSubSection* LastSubSection = SubSequenceHierarchy.Last();
1194 Объявляет — const FFrameRate SubSectionDisplayRate = LastSubSection->GetSequence()->GetMovieScene()->GetDisplayRate();
1195 Объявляет — const FFrameRate SubSectionTickResolution = LastSubSection->GetSequence()->GetMovieScene()->GetTickResolution();
1196 Объявляет — FFrameTime RootFrameTime = ConvertFrameTime(FrameNum, SubSectionDisplayRate, SubSectionTickResolution);
1199 Цикл — for (int32 Index = SubSequenceHierarchy.Num() - 1; Index >= 0; --Index)
1201   Объявляет — const UMovieSceneSubSection* SubSection = SubSequenceHierarchy[Index];
1202   Если (!SubSection)
1205     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Quick Render: Found an invalid subsequence; rendered frame ranges may be incorrect.")
1206     Переходит к следующей итерации — continue;
1209   Если (TOptional<FFrameTime> TransformedTime = SubSection->OuterToInnerTransform().Inverse().TryTransformTime(RootFrameTime))
1211     Записывает в RootFrameTime значение TransformedTime.GetValue()
1216 Объявляет — const FFrameRate RootDisplayRate = CurrentLevelSequence->GetMovieScene()->GetDisplayRate();
1217 Объявляет — const FFrameRate RootTickResolution = CurrentLevelSequence->GetMovieScene()->GetTickResolution();
1218 Записывает в RootFrameTime значение ConvertFrameTime(RootFrameTime, RootTickResolution, RootDisplayRate)
1220 Возвращает RootFrameTime.GetFrame()
```

<a id="sym-513241"></a>

## UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1223 · function

```
void UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup(UWorld * InEditorWorld)
```

AST · строки 1223–1470

```
1228 Объявляет — auto AddCameraToLevelSequence = [](ACameraActor* InCameraToAdd, const ULevelSequence* InDestLevelSequence, const TRange<FFrameNumber> OptionalFrameRangeOverride = TRange<FFrameNumber>::Empty()) { FMovieGraphTransactionBlocker TransactionBlocker; UMovieScene* MovieScene = InDestLevelSequence->GetMovieScene(); // Add a Camera Cut track if one hasn't already been added
		UMovieSceneCameraCutTrack* CameraCutTrack = Cast<UMovieSceneCameraCutTrack>(MovieScene->GetCameraCutTrack());
		if (!CameraCutTrack)
		{
			CameraCutTrack = CastChecked<UMovieSceneCameraCutTrack>(MovieScene->AddCameraCutTrack(UMovieSceneCameraCutTrack::StaticClass()));
		}

		const int32 NumCameraCutSections = CameraCutTrack->GetAllSections().Num();

		// Determine the playback range for the new camera cut. Each camera cut section has a playback range of one frame.
		const FFrameNumber StartFrame = MovieScene->GetPlaybackRange().GetUpperBound().GetValue();
		const FFrameNumber EndFrame = FFrameRate::TransformTime(FFrameTime(NumCameraCutSections + 1), MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).GetFrame();

		// The entire playback range for the movie scene always starts a 0 and ends at the last camera cut section's end frame, unless there's an override. const bool bHasFrameRangeOverride = !OptionalFrameRangeOverride.IsEmpty(); const TRange<FFrameNumber> PlaybackRange = bHasFrameRangeOverride ? OptionalFrameRangeOverride : TRange<FFrameNumber>::Inclusive(FFrameNumber(0), EndFrame); MovieScene->SetPlaybackRange(PlaybackRange); UE::Sequencer::FCreateBindingParams CreateBindingParams; CreateBindingParams.bSpawnable = true; CreateBindingParams.bAllowCustomBinding = true; CreateBindingParams.BindingNameOverride = InCameraToAdd->GetActorLabel(); // Create the binding for the camera const FGuid CameraBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieScene->GetTypedOuter<UMovieSceneSequence>(), InCameraToAdd, CreateBindingParams); const TRange<FFrameNumber> SectionRange = bHasFrameRangeOverride ? OptionalFrameRangeOverride : TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame); // Add the new camera to the camera cut track. UMovieSceneCameraCutSection* CameraCutSection = CameraCutTrack->AddNewCameraCut(UE::MovieScene::FRelativeObjectBindingID(CameraBinding), StartFrame); CameraCutSection->SetRange(SectionRange); // The camera may be parented to other actors within a hierarchy, so we bake in the world transform of the camera. AddCameraTransformTrack(MovieScene, CameraBinding, InCameraToAdd); };
1275 Объявляет — auto DuplicateViewportCamera = [this]() -> ACameraActor* { // Get the PIE world, this is where we need to target the changes (not the editor world). Otherwise we'll have to deal with deleting actors
		// after the render finishes, which isn't ideal (and this will also create entries in the undo stack, also not ideal). UWorld* PieWorld = GetWorldOfType(EWorldType::PIE); FActorSpawnParameters CameraSpawnParams; CameraSpawnParams.ObjectFlags |= RF_Transient; CameraSpawnParams.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn; // If the viewport is piloting a camera (and not another type of non-camera actor), we should just duplicate it. We can't just copy over
		// the basic transform + FOV, etc because this may be a cine camera with many properties set on it (like auto-exposure).
		// Note that this supports "cinematic locks" (like cameras piloted via Sequencer) and normal piloted cameras.
		if (CachedPrePieData.ViewportActorLock.IsValid() && CachedPrePieData.ViewportActorLockCameraComponent.IsValid())
		{
			if (ACameraActor* ViewportPilotActor = Cast<ACameraActor>(CachedPrePieData.ViewportActorLock.Get()))
			{
				// Use the current pilot cam as the template
				CameraSpawnParams.Template = ViewportPilotActor;

				ACameraActor* SpawnedCamera = Cast<ACameraActor>(PieWorld->SpawnActor(ViewportPilotActor->GetClass(), nullptr, CameraSpawnParams));
				if (SpawnedCamera)
				{
					// Copy over cine camera components to the spawned camera if the viewport was piloted by a cine cam
					if (ACineCameraActor* SpawnedCineCam = Cast<ACineCameraActor>(SpawnedCamera))
					{
						UCineCameraComponent* CachedCineCamComponent = Cast<UCineCameraComponent>(CachedPrePieData.ViewportActorLockCameraComponent.Get());
						UCineCameraComponent* DestCineCamComponent = SpawnedCineCam->GetCineCameraComponent();

						// Copy over the cine cam properties to the destination component. Unfortunately UEngine::CopyPropertiesForUnrelatedObjects()
						// does not appear to work here for some reason, but luckily the component has its settings grouped together for easy copying.
						if (CachedCineCamComponent && DestCineCamComponent)
						{
							DestCineCamComponent->SetFilmback(CachedCineCamComponent->Filmback);
							DestCineCamComponent->SetLensSettings(CachedCineCamComponent->LensSettings);
							DestCineCamComponent->SetFocusSettings(CachedCineCamComponent->FocusSettings);
							DestCineCamComponent->SetCropSettings(CachedCineCamComponent->CropSettings);
							DestCineCamComponent->SetCurrentFocalLength(CachedCineCamComponent->CurrentFocalLength);
							DestCineCamComponent->SetCurrentAperture(CachedCineCamComponent->CurrentAperture);
							DestCineCamComponent->CurrentFocusDistance = CachedCineCamComponent->CurrentFocusDistance;
							DestCineCamComponent->ExposureMethod = CachedCineCamComponent->ExposureMethod;
						}
					}

					// Ensure the spawned camera has the correct world-space transform
					const FTransform CameraTransform = CachedPrePieData.bUseViewportActorLockWorldTransform
						? CachedPrePieData.ViewportActorLockWorldTransform
						: GetWorldSpaceCameraTransform(ViewportPilotActor);
					SpawnedCamera->SetActorTransform(CameraTransform);
				}

				return SpawnedCamera;
			}
		}
		
		// Add a new camera that mimics the viewport's camera to the level sequence. Use a regular camera actor here rather than a cine camera. Using // a cine camera massively complicates things and creates a situation where it's difficult to match what the viewport looks like (eg, exposure).
		ACameraActor* NewCamera = Cast<ACameraActor>(PieWorld->SpawnActor<ACameraActor>(CameraSpawnParams));

		// Update the camera to look like the viewport's camera. Use the viewport camera properties that were cached in // CachePrePieData() rather than querying the viewport client now — by the time this lambda runs (after PIE // starts), the viewport tab may no longer be active/visible, which would cause GetViewportClient() to return // null and produce a render from the wrong camera. if (CachedPrePieData.ViewportCamera.bIsValid) { // Start from the cached viewport camera position/rotation (ortho rotation is already corrected at cache time) FVector CameraPosition = CachedPrePieData.ViewportCamera.Location; FRotator CameraRotation = CachedPrePieData.ViewportCamera.Rotation; // If the viewport is being piloted, then we should use the properties of that to render from instead of the viewport's
			// non-piloted camera properties. Note that this only covers non-camera pilot actors; camera pilot actors are covered above.
			if (CachedPrePieData.bUseViewportActorLockWorldTransform)
			{
				CameraPosition = CachedPrePieData.ViewportActorLockWorldTransform.GetTranslation();
				CameraRotation = CachedPrePieData.ViewportActorLockWorldTransform.GetRotation().Rotator();
			}

			NewCamera->SetActorLocation(CameraPosition);
			NewCamera->SetActorRotation(CameraRotation);

			// Note: At extreme zoom levels, the ortho clipping planes don't match up exactly with the viewport. This is something to improve in the future. UCameraComponent* CameraComponent = NewCamera->GetCameraComponent(); CameraComponent->SetProjectionMode(CachedPrePieData.ViewportCamera.bIsPerspective ? ECameraProjectionMode::Perspective : ECameraProjectionMode::Orthographic); CameraComponent->SetAspectRatio(CachedPrePieData.ViewportCamera.AspectRatio); CameraComponent->SetFieldOfView(CachedPrePieData.ViewportCamera.FOV); CameraComponent->SetOrthoWidth(CachedPrePieData.ViewportCamera.OrthoWidth); CameraComponent->SetAutoCalculateOrthoPlanes(true); } else { UE_LOGF(LogMovieRenderPipeline, Error, "Quick Render: Could not determine the active viewport to render from, so the camera used will be incorrect."); } return NewCamera; };
1374 Объявляет — auto AddLevelVisibilityTracks = [this, InEditorWorld]() -> void { TArray<FName> VisibleLevelNames; TArray<FName> HiddenLevelNames; // Determine which levels are currently visible/hidden for (const ULevelStreaming* Level : InEditorWorld->GetStreamingLevels()) { if (!Level) { continue; } const FName LevelName = FPackageName::GetShortFName(Level->GetWorldAssetPackageFName()); if (FLevelUtils::IsStreamingLevelVisibleInEditor(Level)) { VisibleLevelNames.Add(LevelName); } else { HiddenLevelNames.Add(LevelName); } } UMovieScene* UtilityMovieScene = UtilityLevelSequence->GetMovieScene(); // Add a track to show visible levels UMovieSceneLevelVisibilityTrack* LevelVisibilityTrack_Visible = CastChecked<UMovieSceneLevelVisibilityTrack>(UtilityMovieScene->AddTrack(UMovieSceneLevelVisibilityTrack::StaticClass())); UMovieSceneLevelVisibilitySection* LevelVisibilitySection_Visible = CastChecked<UMovieSceneLevelVisibilitySection>(LevelVisibilityTrack_Visible->CreateNewSection()); LevelVisibilityTrack_Visible->AddSection(*LevelVisibilitySection_Visible); LevelVisibilitySection_Visible->SetVisibility(ELevelVisibility::Visible); LevelVisibilitySection_Visible->SetRange(UtilityMovieScene->GetPlaybackRange()); LevelVisibilitySection_Visible->SetLevelNames(VisibleLevelNames); // Add a track to hide hidden levels UMovieSceneLevelVisibilityTrack* LevelVisibilityTrack_Hidden = CastChecked<UMovieSceneLevelVisibilityTrack>(UtilityMovieScene->AddTrack(UMovieSceneLevelVisibilityTrack::StaticClass())); UMovieSceneLevelVisibilitySection* LevelVisibilitySection_Hidden = CastChecked<UMovieSceneLevelVisibilitySection>(LevelVisibilityTrack_Hidden->CreateNewSection()); LevelVisibilityTrack_Hidden->AddSection(*LevelVisibilitySection_Hidden); LevelVisibilitySection_Hidden->SetVisibility(ELevelVisibility::Hidden); LevelVisibilitySection_Hidden->SetRange(UtilityMovieScene->GetPlaybackRange()); LevelVisibilitySection_Hidden->SetLevelNames(HiddenLevelNames); };
1417 Объявляет — UMovieScene* RenderingMovieScene = RenderingLevelSequence->GetMovieScene();
1422 Объявляет — UMovieSceneSubTrack* NewSubsequenceTrack = CastChecked<UMovieSceneSubTrack>(RenderingMovieScene->AddTrack(UMovieSceneSubTrack::StaticClass()));
1423 Объявляет — UMovieSceneSubSection* SequenceSubsection = NewSubsequenceTrack->AddSequence(UtilityLevelSequence.Get(), 0, 0);
1424 Записывает в SequenceSubsection->Parameters.HierarchicalBias значение 1000000
1428 Объявляет — TRange<FFrameNumber> RenderingFrameRange = RenderingMovieScene->GetPlaybackRange();
1431 Если (QuickRenderMode == EMovieGraphQuickRenderMode::CurrentViewport)
1434   Объявляет — ACameraActor* NewCamera = DuplicateViewportCamera();
1435   Вызывает AddCameraToLevelSequence(NewCamera, UtilityLevelSequence.Get(), RenderingMovieScene->GetPlaybackRange())
1437   Записывает в RenderingFrameRange значение UtilityLevelSequence->GetMovieScene()->GetPlaybackRange()
1439 Иначе
1439   Если (QuickRenderMode == EMovieGraphQuickRenderMode::UseViewportCameraInSequence)
1442     Объявляет — ACameraActor* NewCamera = DuplicateViewportCamera();
1443     Вызывает AddCameraToLevelSequence(NewCamera, UtilityLevelSequence.Get(), RenderingMovieScene->GetPlaybackRange())
1445   Иначе
1445     Если (QuickRenderMode == EMovieGraphQuickRenderMode::SelectedCameras)
1447       Перебор — for (const TWeakObjectPtr<ACameraActor>& SelectedCamera : CachedPrePieData.SelectedCameras)
1449         Если (SelectedCamera.IsValid())
1452           Вызывает AddCameraToLevelSequence(SelectedCamera.Get(), UtilityLevelSequence.Get())
1454           Записывает в RenderingFrameRange значение UtilityLevelSequence->GetMovieScene()->GetPlaybackRange()
1460 Вызывает RenderingLevelSequence->GetMovieScene()->SetPlaybackRange(RenderingFrameRange)
1461 Вызывает UtilityLevelSequence->GetMovieScene()->SetPlaybackRange(RenderingFrameRange)
1462 Вызывает SequenceSubsection->SetRange(RenderingFrameRange)
1465 Объявляет — const EMovieGraphQuickRenderViewportLookFlags LookFlags = static_cast<EMovieGraphQuickRenderViewportLookFlags>(QuickRenderModeSettings->ViewportLookFlags);
1466 Если (IsViewportLookFlagActive(EMovieGraphQuickRenderViewportLookFlags::Visibility))
1468   Вызывает AddLevelVisibilityTracks()
```

<a id="sym-513242"></a>

## UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1229 · function

```
UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0702(ACameraActor* InCameraToAdd, const ULevelSequence* InDestLevelSequence, const TRange<FFrameNumber> OptionalFrameRangeOverride = TRange<FFrameNumber>::Empty())
```

Лямбда AST · строки 1229–1272

```
1228 Захват лямбды — []
1230 Объявляет — FMovieGraphTransactionBlocker TransactionBlocker;
1232 Объявляет — UMovieScene* MovieScene = InDestLevelSequence->GetMovieScene();
1235 Объявляет — UMovieSceneCameraCutTrack* CameraCutTrack = Cast<UMovieSceneCameraCutTrack>(MovieScene->GetCameraCutTrack());
1236 Если (!CameraCutTrack)
1238   Записывает в CameraCutTrack значение CastChecked<UMovieSceneCameraCutTrack>(MovieScene->AddCameraCutTrack(UMovieSceneCameraCutTrack::StaticClass()))
1241 Объявляет — const int32 NumCameraCutSections = CameraCutTrack->GetAllSections().Num();
1244 Объявляет — const FFrameNumber StartFrame = MovieScene->GetPlaybackRange().GetUpperBound().GetValue();
1245 Объявляет — const FFrameNumber EndFrame = FFrameRate::TransformTime(FFrameTime(NumCameraCutSections + 1), MovieScene->GetDisplayRate(), MovieScene->GetTickResolution()).GetFrame();
1248 Объявляет — const bool bHasFrameRangeOverride = !OptionalFrameRangeOverride.IsEmpty();
1249 Объявляет — const TRange<FFrameNumber> PlaybackRange = bHasFrameRangeOverride ? OptionalFrameRangeOverride : TRange<FFrameNumber>::Inclusive(FFrameNumber(0), EndFrame);
1252 Вызывает MovieScene->SetPlaybackRange(PlaybackRange)
1254 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1255 Записывает в CreateBindingParams.bSpawnable значение true
1256 Записывает в CreateBindingParams.bAllowCustomBinding значение true
1257 Записывает в CreateBindingParams.BindingNameOverride значение InCameraToAdd->GetActorLabel()
1260 Объявляет — const FGuid CameraBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieScene->GetTypedOuter<UMovieSceneSequence>(), InCameraToAdd, CreateBindingParams);
1262 Объявляет — const TRange<FFrameNumber> SectionRange = bHasFrameRangeOverride ? OptionalFrameRangeOverride : TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame);
1267 Объявляет — UMovieSceneCameraCutSection* CameraCutSection = CameraCutTrack->AddNewCameraCut(UE::MovieScene::FRelativeObjectBindingID(CameraBinding), StartFrame);
1268 Вызывает CameraCutSection->SetRange(SectionRange)
1271 Вызывает AddCameraTransformTrack(MovieScene, CameraBinding, InCameraToAdd)
```

<a id="sym-513243"></a>

## UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1276 · function

```
ACameraActor * UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0802()
```

Лямбда AST · строки 1276–1369

```
1275 Захват лямбды — [this]
1279 Объявляет — UWorld* PieWorld = GetWorldOfType(EWorldType::PIE);
1281 Объявляет — FActorSpawnParameters CameraSpawnParams;
1282 Обновляет CameraSpawnParams.ObjectFlags операцией |= с RF_Transient
1283 Записывает в CameraSpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1288 Если (CachedPrePieData.ViewportActorLock.IsValid() && CachedPrePieData.ViewportActorLockCameraComponent.IsValid())
1290   Если (ACameraActor* ViewportPilotActor = Cast<ACameraActor>(CachedPrePieData.ViewportActorLock.Get()))
1293     Записывает в CameraSpawnParams.Template значение ViewportPilotActor
1295     Объявляет — ACameraActor* SpawnedCamera = Cast<ACameraActor>(PieWorld->SpawnActor(ViewportPilotActor->GetClass(), nullptr, CameraSpawnParams));
1296     Если (SpawnedCamera)
1299       Если (ACineCameraActor* SpawnedCineCam = Cast<ACineCameraActor>(SpawnedCamera))
1301         Объявляет — UCineCameraComponent* CachedCineCamComponent = Cast<UCineCameraComponent>(CachedPrePieData.ViewportActorLockCameraComponent.Get());
1302         Объявляет — UCineCameraComponent* DestCineCamComponent = SpawnedCineCam->GetCineCameraComponent();
1306         Если (CachedCineCamComponent && DestCineCamComponent)
1308           Вызывает DestCineCamComponent->SetFilmback(CachedCineCamComponent->Filmback)
1309           Вызывает DestCineCamComponent->SetLensSettings(CachedCineCamComponent->LensSettings)
1310           Вызывает DestCineCamComponent->SetFocusSettings(CachedCineCamComponent->FocusSettings)
1311           Вызывает DestCineCamComponent->SetCropSettings(CachedCineCamComponent->CropSettings)
1312           Вызывает DestCineCamComponent->SetCurrentFocalLength(CachedCineCamComponent->CurrentFocalLength)
1313           Вызывает DestCineCamComponent->SetCurrentAperture(CachedCineCamComponent->CurrentAperture)
1314           Записывает в DestCineCamComponent->CurrentFocusDistance значение CachedCineCamComponent->CurrentFocusDistance
1315           Записывает в DestCineCamComponent->ExposureMethod значение CachedCineCamComponent->ExposureMethod
1320       Объявляет — const FTransform CameraTransform = CachedPrePieData.bUseViewportActorLockWorldTransform ? CachedPrePieData.ViewportActorLockWorldTransform : GetWorldSpaceCameraTransform(ViewportPilotActor);
1323       Вызывает SpawnedCamera->SetActorTransform(CameraTransform)
1326     Возвращает SpawnedCamera
1332 Объявляет — ACameraActor* NewCamera = Cast<ACameraActor>(PieWorld->SpawnActor<ACameraActor>(CameraSpawnParams));
1338 Если (CachedPrePieData.ViewportCamera.bIsValid)
1341   Объявляет — FVector CameraPosition = CachedPrePieData.ViewportCamera.Location;
1342   Объявляет — FRotator CameraRotation = CachedPrePieData.ViewportCamera.Rotation;
1346   Если (CachedPrePieData.bUseViewportActorLockWorldTransform)
1348     Записывает в CameraPosition значение CachedPrePieData.ViewportActorLockWorldTransform.GetTranslation()
1349     Записывает в CameraRotation значение CachedPrePieData.ViewportActorLockWorldTransform.GetRotation().Rotator()
1352   Вызывает NewCamera->SetActorLocation(CameraPosition)
1353   Вызывает NewCamera->SetActorRotation(CameraRotation)
1356   Объявляет — UCameraComponent* CameraComponent = NewCamera->GetCameraComponent();
1357   Вызывает CameraComponent->SetProjectionMode(CachedPrePieData.ViewportCamera.bIsPerspective ? ECameraProjectionMode::Perspective : ECameraProjectionMode::Orthographic)
1358   Вызывает CameraComponent->SetAspectRatio(CachedPrePieData.ViewportCamera.AspectRatio)
1359   Вызывает CameraComponent->SetFieldOfView(CachedPrePieData.ViewportCamera.FOV)
1360   Вызывает CameraComponent->SetOrthoWidth(CachedPrePieData.ViewportCamera.OrthoWidth)
1361   Вызывает CameraComponent->SetAutoCalculateOrthoPlanes(true)
1363 Иначе
1365   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Quick Render: Could not determine the active viewport to render from, so the camera used will be incorrect.")
1368 Возвращает NewCamera
```

<a id="sym-513244"></a>

## UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1375 · function

```
void UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup::__anon0deeda4f0902()
```

Лямбда AST · строки 1375–1415

```
1374 Захват лямбды — [this, InEditorWorld]
1376 Объявляет — TArray<FName> VisibleLevelNames;
1377 Объявляет — TArray<FName> HiddenLevelNames;
1380 Перебор — for (const ULevelStreaming* Level : InEditorWorld->GetStreamingLevels())
1382   Если (!Level)
1384     Переходит к следующей итерации — continue;
1387   Объявляет — const FName LevelName = FPackageName::GetShortFName(Level->GetWorldAssetPackageFName());
1388   Если (FLevelUtils::IsStreamingLevelVisibleInEditor(Level))
1390     Вызывает VisibleLevelNames.Add(LevelName)
1392   Иначе
1394     Вызывает HiddenLevelNames.Add(LevelName)
1398 Объявляет — UMovieScene* UtilityMovieScene = UtilityLevelSequence->GetMovieScene();
1401 Объявляет — UMovieSceneLevelVisibilityTrack* LevelVisibilityTrack_Visible = CastChecked<UMovieSceneLevelVisibilityTrack>(UtilityMovieScene->AddTrack(UMovieSceneLevelVisibilityTrack::StaticClass()));
1402 Объявляет — UMovieSceneLevelVisibilitySection* LevelVisibilitySection_Visible = CastChecked<UMovieSceneLevelVisibilitySection>(LevelVisibilityTrack_Visible->CreateNewSection());
1403 Вызывает LevelVisibilityTrack_Visible->AddSection(*LevelVisibilitySection_Visible)
1404 Вызывает LevelVisibilitySection_Visible->SetVisibility(ELevelVisibility::Visible)
1405 Вызывает LevelVisibilitySection_Visible->SetRange(UtilityMovieScene->GetPlaybackRange())
1406 Вызывает LevelVisibilitySection_Visible->SetLevelNames(VisibleLevelNames)
1409 Объявляет — UMovieSceneLevelVisibilityTrack* LevelVisibilityTrack_Hidden = CastChecked<UMovieSceneLevelVisibilityTrack>(UtilityMovieScene->AddTrack(UMovieSceneLevelVisibilityTrack::StaticClass()));
1410 Объявляет — UMovieSceneLevelVisibilitySection* LevelVisibilitySection_Hidden = CastChecked<UMovieSceneLevelVisibilitySection>(LevelVisibilityTrack_Hidden->CreateNewSection());
1411 Вызывает LevelVisibilityTrack_Hidden->AddSection(*LevelVisibilitySection_Hidden)
1412 Вызывает LevelVisibilitySection_Hidden->SetVisibility(ELevelVisibility::Hidden)
1413 Вызывает LevelVisibilitySection_Hidden->SetRange(UtilityMovieScene->GetPlaybackRange())
1414 Вызывает LevelVisibilitySection_Hidden->SetLevelNames(HiddenLevelNames)
```

<a id="sym-513245"></a>

## UMovieGraphQuickRenderSubsystem::IsViewportLookFlagActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphQuickRender.cpp, строка 1472 · function

```
bool UMovieGraphQuickRenderSubsystem::IsViewportLookFlagActive(const EMovieGraphQuickRenderViewportLookFlags ViewportLookFlag) const
```

AST · строки 1472–1482

```
1474 Если (!IsValid(QuickRenderModeSettings))
1476   Возвращает false
1479 Объявляет — const EMovieGraphQuickRenderViewportLookFlags LookFlags = static_cast<EMovieGraphQuickRenderViewportLookFlags>(QuickRenderModeSettings->ViewportLookFlags);
1481 Возвращает QuickRenderModeSettings->bOverride_ViewportLookFlags && EnumHasAnyFlags(LookFlags, ViewportLookFlag)
```

<a id="sym-513246"></a>

## UMovieGraphSchema::PC_Wildcard

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 35 · prototype

```
const FName UMovieGraphSchema::PC_Wildcard(UEdGraphSchema_K2::PC_Wildcard)
```

Реализация для этой записи пока не установлена.

<a id="sym-513247"></a>

## UMovieGraphSchema::PC_Boolean

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 36 · prototype

```
const FName UMovieGraphSchema::PC_Boolean(UEdGraphSchema_K2::PC_Boolean)
```

Реализация для этой записи пока не установлена.

<a id="sym-513248"></a>

## UMovieGraphSchema::PC_Byte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 37 · prototype

```
const FName UMovieGraphSchema::PC_Byte(UEdGraphSchema_K2::PC_Byte)
```

Реализация для этой записи пока не установлена.

<a id="sym-513249"></a>

## UMovieGraphSchema::PC_Integer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 38 · prototype

```
const FName UMovieGraphSchema::PC_Integer(UEdGraphSchema_K2::PC_Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-513250"></a>

## UMovieGraphSchema::PC_Int64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 39 · prototype

```
const FName UMovieGraphSchema::PC_Int64(UEdGraphSchema_K2::PC_Int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-513251"></a>

## UMovieGraphSchema::PC_Real

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 40 · prototype

```
const FName UMovieGraphSchema::PC_Real(UEdGraphSchema_K2::PC_Real)
```

Реализация для этой записи пока не установлена.

<a id="sym-513252"></a>

## UMovieGraphSchema::PC_Float

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 41 · prototype

```
const FName UMovieGraphSchema::PC_Float(UEdGraphSchema_K2::PC_Float)
```

Реализация для этой записи пока не установлена.

<a id="sym-513253"></a>

## UMovieGraphSchema::PC_Double

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 42 · prototype

```
const FName UMovieGraphSchema::PC_Double(UEdGraphSchema_K2::PC_Double)
```

Реализация для этой записи пока не установлена.

<a id="sym-513254"></a>

## UMovieGraphSchema::PC_Name

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 43 · prototype

```
const FName UMovieGraphSchema::PC_Name(UEdGraphSchema_K2::PC_Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-513255"></a>

## UMovieGraphSchema::PC_String

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 44 · prototype

```
const FName UMovieGraphSchema::PC_String(UEdGraphSchema_K2::PC_String)
```

Реализация для этой записи пока не установлена.

<a id="sym-513256"></a>

## UMovieGraphSchema::PC_Text

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 45 · prototype

```
const FName UMovieGraphSchema::PC_Text(UEdGraphSchema_K2::PC_Text)
```

Реализация для этой записи пока не установлена.

<a id="sym-513257"></a>

## UMovieGraphSchema::PC_Enum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 46 · prototype

```
const FName UMovieGraphSchema::PC_Enum(UEdGraphSchema_K2::PC_Enum)
```

Реализация для этой записи пока не установлена.

<a id="sym-513258"></a>

## UMovieGraphSchema::PC_Struct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 47 · prototype

```
const FName UMovieGraphSchema::PC_Struct(UEdGraphSchema_K2::PC_Struct)
```

Реализация для этой записи пока не установлена.

<a id="sym-513259"></a>

## UMovieGraphSchema::PC_Object

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 48 · prototype

```
const FName UMovieGraphSchema::PC_Object(UEdGraphSchema_K2::PC_Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-513260"></a>

## UMovieGraphSchema::PC_SoftObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 49 · prototype

```
const FName UMovieGraphSchema::PC_SoftObject(UEdGraphSchema_K2::PC_SoftObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-513261"></a>

## UMovieGraphSchema::PC_Class

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 50 · prototype

```
const FName UMovieGraphSchema::PC_Class(UEdGraphSchema_K2::PC_Class)
```

Реализация для этой записи пока не установлена.

<a id="sym-513262"></a>

## UMovieGraphSchema::PC_SoftClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 51 · prototype

```
const FName UMovieGraphSchema::PC_SoftClass(UEdGraphSchema_K2::PC_SoftClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-513263"></a>

## UE::MovieGraph::Private::GetGraphNodeFromEdPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 58 · function

```
UMovieGraphNode * UE::MovieGraph::Private::GetGraphNodeFromEdPin(const UEdGraphPin * InPin)
```

AST · строки 58–75

```
60 Если (!InPin)
62   Возвращает nullptr
65 Объявляет — const UMoviePipelineEdGraphNodeBase* EdGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(InPin->GetOwningNode());
67 Объявляет — UMovieGraphNode* RuntimeNode = EdGraphNode->GetRuntimeNode();
68 Если (!IsValid(RuntimeNode))
70   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Cannot find the runtime node associated with the editor node (the node may be from a plugin that's not currently loaded).")
71   Возвращает nullptr
74 Возвращает RuntimeNode
```

<a id="sym-513264"></a>

## UE::MovieGraph::Private::GetGraphPinFromEdPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 77 · function

```
UMovieGraphPin * UE::MovieGraph::Private::GetGraphPinFromEdPin(const UEdGraphPin * InPin)
```

AST · строки 77–89

```
79 Объявляет — const UMovieGraphNode* GraphNode = GetGraphNodeFromEdPin(InPin);
80 Если (!IsValid(GraphNode))
82   Возвращает nullptr
85 Объявляет — UMovieGraphPin* GraphPin = (InPin->Direction == EGPD_Input) ? GraphNode->GetInputPin(InPin->PinName) : GraphNode->GetOutputPin(InPin->PinName);
86 Вызывает check(GraphPin)
88 Возвращает GraphPin
```

<a id="sym-513265"></a>

## UE::MovieGraph::Private::GetGraphFromEdPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 91 · function

```
UMovieGraphConfig * UE::MovieGraph::Private::GetGraphFromEdPin(const UEdGraphPin * InPin)
```

AST · строки 91–103

```
93 Объявляет — const UMovieGraphNode* RuntimeNode = GetGraphNodeFromEdPin(InPin);
94 Если (!IsValid(RuntimeNode))
96   Возвращает nullptr
99 Объявляет — UMovieGraphConfig* RuntimeGraph = RuntimeNode->GetGraph();
100 Вызывает check(RuntimeGraph)
102 Возвращает RuntimeGraph
```

<a id="sym-513266"></a>

## UMovieGraphSchema::CreateDefaultNodesForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 106 · function

```
void UMovieGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 106–134

```
107 Пустое тело функции.
```

<a id="sym-513267"></a>

## UMovieGraphSchema::SupportsPinTypeContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 136 · function

```
bool UMovieGraphSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

Результат определяет оператор == для левого операнда ContainerType и правого операнда EPinContainerType::None.

AST · строки 136–140

```
139 Возвращает ContainerType == EPinContainerType::None
```

<a id="sym-513268"></a>

## UMovieGraphSchema::ShouldHidePinDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 142 · function

```
bool UMovieGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–146

```
145 Возвращает true
```

<a id="sym-513269"></a>

## UMovieGraphSchema::SupportsDropPinOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 148 · function

```
bool UMovieGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

AST · строки 148–164

```
150 Объявляет — bool bIsSupported = false;
152 Если ((InSourcePinDirection == EGPD_Input) && Cast<UMoviePipelineEdGraphNodeInput>(InTargetNode))
154   Записывает в bIsSupported значение true
155   Записывает в OutErrorMessage значение LOCTEXT("AddPinToInputNode", "Add Pin to Input Node")
157 Иначе
157   Если ((InSourcePinDirection == EGPD_Output) && Cast<UMoviePipelineEdGraphNodeOutput>(InTargetNode))
159     Записывает в bIsSupported значение true
160     Записывает в OutErrorMessage значение LOCTEXT("AddPinToOutputNode", "Add Pin to Output Node")
163 Возвращает bIsSupported
```

<a id="sym-513270"></a>

## UMovieGraphSchema::DropPinOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 166 · function

```
UEdGraphPin * UMovieGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

AST · строки 166–228

```
168 Объявляет — UEdGraphPin* NewEdPin = nullptr;
170 Объявляет — const UMoviePipelineEdGraphNodeBase* EdNode = Cast<UMoviePipelineEdGraphNodeBase>(InTargetNode);
171 Если (!EdNode)
173   Возвращает nullptr
176 Объявляет — const UMovieGraphNode* RuntimeNode = EdNode->GetRuntimeNode();
177 Если (!RuntimeNode)
179   Возвращает nullptr
182 Если (UMovieGraphConfig* GraphConfig = RuntimeNode->GetGraph())
184   Объявляет — FText NewMemberName;
185   Если (InSourcePinName == NAME_None)
189     Если (const UMovieGraphRenderLayerNode* RenderLayerNode = Cast<UMovieGraphRenderLayerNode>(UE::MovieGraph::Private::GetGraphNodeFromEdPin(PinBeingDropped)))
191       Записывает в NewMemberName значение FText::FromString(RenderLayerNode->LayerName)
193     Иначе
195       Записывает в NewMemberName значение (InSourcePinDirection == EGPD_Input) ? LOCTEXT("NewInputName", "NewInput") : LOCTEXT("NewOutputName", "NewOutput")
198   Иначе
200     Записывает в NewMemberName значение FText::FromName(InSourcePinName)
203   Объявляет — UMovieGraphInterfaceBase* NewMember;
204   Если (InSourcePinDirection == EGPD_Input)
206     Записывает в NewMember значение GraphConfig->AddInput(NewMemberName)
208   Иначе
210     Записывает в NewMember значение GraphConfig->AddOutput(NewMemberName)
213   Если (NewMember)
215     Записывает в NewMember->bIsBranch значение InSourcePinType.PinCategory == PC_Branch
217     Если (!NewMember->bIsBranch)
219       Вызывает NewMember->SetValueType(UMoviePipelineEdGraphNode::GetValueTypeFromPinType(InSourcePinType), InSourcePinType.PinSubCategoryObject.Get())
223     Записывает в NewEdPin значение EdNode->GetPinAt(EdNode->GetAllPins().Num() - 1)
227 Возвращает NewEdPin
```

<a id="sym-513271"></a>

## UMovieGraphSchema::SetPinBeingDroppedOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 230 · function

```
void UMovieGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

Выполняет присваивание PinBeingDropped из InSourcePin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в PinBeingDropped значение InSourcePin
```

<a id="sym-513272"></a>

## UMovieGraphSchema::SafeDeleteNodeFromGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 235 · function

```
bool UMovieGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

AST · строки 235–252

```
237 Если (!Graph || !Node)
239   Возвращает false
242 Объявляет — const UMoviePipelineEdGraphNodeBase* EdGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(Node);
243 Объявляет — UMovieGraphNode* RuntimeNode = EdGraphNode->GetRuntimeNode();
244 Вызывает check(RuntimeNode)
246 Объявляет — UMovieGraphConfig* OwningGraph = RuntimeNode->GetGraph();
247 Вызывает check(OwningGraph)
249 Вызывает OwningGraph->RemoveNode(RuntimeNode)
251 Возвращает true
```

<a id="sym-513273"></a>

## UMovieGraphSchema::OnPinConnectionDoubleCicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 254 · function

```
void UMovieGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST · строки 254–292

```
256 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateRerouteNodeOnWire", "Create Reroute Node"));
259 Объявляет — constexpr int32 Grouping = 0;
260 Объявляет — const TSharedPtr<FMovieGraphSchemaAction> RerouteNodeAction = MakeShared<FMovieGraphSchemaAction_NewNode>(FText::GetEmpty(), FText::GetEmpty(), FText::GetEmpty(), Grouping, FText::GetEmpty());
262 Записывает в RerouteNodeAction->NodeClass значение UMovieGraphRerouteNode::StaticClass()
266 Объявляет — const FVector2f NodeSpacerSize(42.0f, 24.0f);
267 Объявляет — const FVector2f NodePosition = GraphPosition - (NodeSpacerSize * 0.5f);
269 Объявляет — UEdGraph* OwningGraph = PinA->GetOwningNode()->GetGraph();
270 Если (ensure(OwningGraph))
273   Вызывает PinA->BreakLinkTo(PinB)
277   Объявляет — UEdGraphPin* FromPin = nullptr;
278   Объявляет — const UEdGraphNode* NewRerouteNode = RerouteNodeAction->PerformAction(OwningGraph, FromPin, NodePosition);
281   Если (UEdGraphPin* OutputPin = NewRerouteNode->FindPin(NAME_None, EGPD_Output))
283     Вызывает TryCreateConnection(OutputPin, PinB)
287   Если (UEdGraphPin* InputPin = NewRerouteNode->FindPin(NAME_None, EGPD_Input))
289     Вызывает TryCreateConnection(PinA, InputPin)
```

<a id="sym-513274"></a>

## UMovieGraphSchema::IsCacheVisualizationOutOfDate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 294 · function

```
bool UMovieGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

Результат определяет оператор != для левого операнда CurrentCacheRefreshID и правого операнда InVisualizationCacheID.

AST · строки 294–297

```
296 Возвращает CurrentCacheRefreshID != InVisualizationCacheID
```

<a id="sym-513275"></a>

## UMovieGraphSchema::GetCurrentVisualizationCacheID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 299 · function

```
int32 UMovieGraphSchema::GetCurrentVisualizationCacheID() const
```

AST · строки 299–302

```
301 Возвращает CurrentCacheRefreshID
```

<a id="sym-513276"></a>

## UMovieGraphSchema::ForceVisualizationCacheClear

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 304 · function

```
void UMovieGraphSchema::ForceVisualizationCacheClear() const
```

AST · строки 304–307

```
306 Операция — ++CurrentCacheRefreshID
```

<a id="sym-513277"></a>

## UMovieGraphSchema::InitMoviePipelineNodeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 309 · function

```
void UMovieGraphSchema::InitMoviePipelineNodeClasses()
```

AST · строки 309–326

```
311 Если (MoviePipelineNodeClasses.Num() > 0)
313   Завершает вызов без значения
316 Цикл — for (TObjectIterator<UClass> It; It; ++It)
318   Если (It->IsChildOf(UMovieGraphNode::StaticClass()) && !It->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden | CLASS_HideDropDown))
321     Вызывает MoviePipelineNodeClasses.Add(*It)
325 Вызывает MoviePipelineNodeClasses.Sort()
```

<a id="sym-513278"></a>

## UMovieGraphSchema::GetNodeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 328 · function

```
const TArray<UClass * > & UMovieGraphSchema::GetNodeClasses()
```

Границы Ctags · строки 328–336

```
330 Если (MoviePipelineNodeClasses.IsEmpty())
332   Вызывает InitMoviePipelineNodeClasses()
335 Возвращает MoviePipelineNodeClasses
```

<a id="sym-513279"></a>

## UMovieGraphSchema::IsConnectionToBranchAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 338 · function

```
bool UMovieGraphSchema::IsConnectionToBranchAllowed(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin,FText & OutError) const
```

AST · строки 338–344

```
340 Объявляет — const UMovieGraphPin* ToPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(InputPin);
341 Объявляет — const UMovieGraphPin* FromPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(OutputPin);
343 Возвращает FromPin->IsConnectionToBranchAllowed(ToPin, OutError)
```

<a id="sym-513280"></a>

## UMovieGraphSchema::AddExtraMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 346 · function

```
void UMovieGraphSchema::AddExtraMenuActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

AST · строки 346–353

```
349 Если (!ActionMenuBuilder.FromPin)
351   Вызывает ActionMenuBuilder.AddAction(CreateCommentMenuAction())
```

<a id="sym-513281"></a>

## UMovieGraphSchema::CreateCommentMenuAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 355 · function

```
TSharedRef<FMovieGraphSchemaAction_NewComment> UMovieGraphSchema::CreateCommentMenuAction() const
```

AST · строки 355–363

```
357 Объявляет — const FText CommentMenuDesc = LOCTEXT("AddComment", "Add Comment");
358 Объявляет — const FText CommentCategory;
359 Объявляет — const FText CommentDescription = LOCTEXT("AddCommentTooltip", "Create a resizable comment box.");
361 Объявляет — const TSharedRef<FMovieGraphSchemaAction_NewComment> NewCommentAction = MakeShared<FMovieGraphSchemaAction_NewComment>(CommentCategory, CommentMenuDesc, CommentDescription, 0);
362 Возвращает NewCommentAction
```

<a id="sym-513282"></a>

## UMovieGraphSchema::GetGraphContextActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 365 · function

```
void UMovieGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 365–486

```
367 Вызывает InitMoviePipelineNodeClasses()
369 Объявляет — const UMoviePipelineEdGraph* Graph = Cast<UMoviePipelineEdGraph>(ContextMenuBuilder.CurrentGraph);
370 Если (!Graph)
372   Завершает вызов без значения
375 Объявляет — const UMovieGraphConfig* RuntimeGraph = Graph->GetPipelineGraph();
376 Если (!RuntimeGraph)
378   Завершает вызов без значения
381 Перебор — for (UClass* PipelineNodeClass : MoviePipelineNodeClasses)
383   Объявляет — const UMovieGraphNode* PipelineNode = PipelineNodeClass->GetDefaultObject<UMovieGraphNode>();
384   Если (PipelineNodeClass == UMovieGraphVariableNode::StaticClass())
387     Переходит к следующей итерации — continue;
390   Если (PipelineNodeClass == UMovieGraphInputNode::StaticClass() || PipelineNodeClass == UMovieGraphOutputNode::StaticClass())
394     Переходит к следующей итерации — continue;
399   Объявляет — bool bCanAppearInMenu = true;
400   Если (ContextMenuBuilder.FromPin)
402     Объявляет — const UMovieGraphConfig* GraphConfig = UE::MovieGraph::Private::GetGraphFromEdPin(ContextMenuBuilder.FromPin);
403     Объявляет — const UMovieGraphPin* FromGraphPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(ContextMenuBuilder.FromPin);
404     Объявляет — UMovieGraphNode* FromGraphNode = UE::MovieGraph::Private::GetGraphNodeFromEdPin(ContextMenuBuilder.FromPin);
406     Если (GraphConfig && FromGraphPin && FromGraphNode)
409       Объявляет — constexpr bool bStopAtSubgraph = true;
410       Объявляет — TArray<FString> FromBranchNames = (ContextMenuBuilder.FromPin->Direction == EGPD_Input) ? GraphConfig->GetDownstreamBranchNames(FromGraphNode, FromGraphPin, bStopAtSubgraph) : GraphConfig->GetUpstreamBranchNames(FromGraphNode, FromGraphPin, bStopAtSubgraph);
415       Объявляет — bool bBranchRestrictionIsOk = true;
416       Если (PipelineNode->GetBranchRestriction() == EMovieGraphBranchRestriction::Globals)
418         Записывает в bBranchRestrictionIsOk значение FromBranchNames.Contains(UMovieGraphNode::GlobalsPinNameString)
420       Иначе
420         Если (PipelineNode->GetBranchRestriction() == EMovieGraphBranchRestriction::RenderLayer)
422           Записывает в bBranchRestrictionIsOk значение !FromBranchNames.Contains(UMovieGraphNode::GlobalsPinNameString)
424         Иначе
431       Если (PipelineNodeClass == UMovieGraphRerouteNode::StaticClass())
433         Записывает в bCanAppearInMenu значение true
435       Иначе
437         Записывает в bCanAppearInMenu значение bBranchRestrictionIsOk && (ContextMenuBuilder.FromPin->PinType.PinCategory == PC_Branch)
442   Если (bCanAppearInMenu)
444     Объявляет — const FText Name = PipelineNode->GetNodeTitle();
445     Объявляет — const FText Category = PipelineNode->GetMenuCategory();
446     Объявляет — const FText Tooltip = LOCTEXT("CreateNode_Tooltip", "Create a node of this type.");
447     Объявляет — constexpr int32 Grouping = 0;
448     Объявляет — const FText Keywords = PipelineNode->GetKeywords();
450     Объявляет — TSharedPtr<FMovieGraphSchemaAction> NewAction = MakeShared<FMovieGraphSchemaAction_NewNode>(Category, Name, Tooltip, Grouping, Keywords);
451     Записывает в NewAction->NodeClass значение PipelineNodeClass
453     Вызывает ContextMenuBuilder.AddAction(NewAction)
458 Объявляет — constexpr bool bIncludeGlobal = true;
459 Перебор — for (const UMovieGraphVariable* Variable : RuntimeGraph->GetVariables(bIncludeGlobal))
461   Объявляет — const FText Name = FText::Format(LOCTEXT("CreateVariable_Name", "Get {0}"), FText::FromString(Variable->GetMemberName()));
462   Объявляет — const FText Category = Variable->IsGlobal() ? LOCTEXT("CreateGlobalVariable_Category", "Global Variables") : LOCTEXT("CreateVariable_Category", "Variables");
463   Объявляет — const FText Tooltip = LOCTEXT("CreateVariable_Tooltip", "Create an accessor node for this variable.");
465   Объявляет — TSharedPtr<FMovieGraphSchemaAction> NewAction = MakeShared<FMovieGraphSchemaAction_NewVariableNode>(Category, Name, Variable->GetGuid(), Tooltip);
466   Записывает в NewAction->NodeClass значение UMovieGraphVariableNode::StaticClass()
469   Объявляет — bool bCanAppearInMenu = true;
470   Если (ContextMenuBuilder.FromPin)
472     Если (const UMovieGraphPin* FromPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(ContextMenuBuilder.FromPin))
475       Записывает в bCanAppearInMenu значение (FromPin->Properties.Type == Variable->GetValueType()) && (FromPin->Properties.TypeObject == Variable->GetValueTypeObject())
479   Если (bCanAppearInMenu)
481     Вызывает ContextMenuBuilder.AddAction(NewAction)
485 Вызывает AddExtraMenuActions(ContextMenuBuilder)
```

<a id="sym-513283"></a>

## UMovieGraphSchema::CanCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 488 · function

```
const FPinConnectionResponse UMovieGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 488–499

```
490 Объявляет — const UMovieGraphPin* FromPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(PinA);
491 Объявляет — const UMovieGraphPin* ToPin = UE::MovieGraph::Private::GetGraphPinFromEdPin(PinB);
493 Если (!IsValid(FromPin) || !IsValid(ToPin))
495   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("InvalidNodeError", "The to/from pin/node is invalid!"))
498 Возвращает FromPin->CanCreateConnection_PinConnectionResponse(ToPin)
```

<a id="sym-513284"></a>

## UMovieGraphSchema::TryCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 501 · function

```
bool UMovieGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

AST · строки 501–537

```
503 Вызывает check(InA && InB)
504 Объявляет — const UEdGraphPin* A = (InA->Direction == EGPD_Output) ? InA : InB;
505 Объявляет — const UEdGraphPin* B = (InA->Direction == EGPD_Input) ? InA : InB;
507 Объявляет — const UMoviePipelineEdGraphNodeBase* EdGraphNodeA = CastChecked<UMoviePipelineEdGraphNodeBase>(A->GetOwningNode());
508 Объявляет — const UMoviePipelineEdGraphNodeBase* EdGraphNodeB = CastChecked<UMoviePipelineEdGraphNodeBase>(B->GetOwningNode());
510 Объявляет — UMovieGraphNode* RuntimeNodeA = EdGraphNodeA->GetRuntimeNode();
511 Объявляет — UMovieGraphNode* RuntimeNodeB = EdGraphNodeB->GetRuntimeNode();
515 Если (!IsValid(RuntimeNodeA) || !IsValid(RuntimeNodeB))
517   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Cannot create a connection to/from a node which is not currently valid (it may be from a plugin that's not currently loaded).")
518   Возвращает false
521 Объявляет — UMovieGraphConfig* RuntimeGraph = RuntimeNodeA->GetGraph();
522 Вызывает check(RuntimeGraph)
526 Объявляет — const bool bModified = Super::TryCreateConnection(InA, InB);
527 Если (bModified)
529   Объявляет — const bool bReconstructNodeB = RuntimeGraph->AddLabeledEdge(RuntimeNodeA, A->PinName, RuntimeNodeB, B->PinName);
536 Возвращает bModified
```

<a id="sym-513285"></a>

## UMovieGraphSchema::BreakPinLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 539 · function

```
void UMovieGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 539–567

```
541 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoviePipelineGraphEditor_BreakPinLinks", "Break Pin Links"));
542 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
544 Объявляет — UEdGraphNode* GraphNode = TargetPin.GetOwningNode();
545 Объявляет — UMoviePipelineEdGraphNodeBase* MoviePipelineEdGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(GraphNode);
549 Объявляет — UMovieGraphNode* RuntimeNode = MoviePipelineEdGraphNode->GetRuntimeNode();
550 Если (!IsValid(RuntimeNode))
552   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Cannot remove connection from node which is not currently valid (it may be from a plugin that's not currently loaded).")
553   Завершает вызов без значения
556 Объявляет — UMovieGraphConfig* RuntimeGraph = RuntimeNode->GetGraph();
557 Вызывает check(RuntimeGraph)
559 Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Input)
561   Вызывает RuntimeGraph->RemoveInboundEdges(RuntimeNode, TargetPin.PinName)
563 Иначе
563   Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Output)
565     Вызывает RuntimeGraph->RemoveOutboundEdges(RuntimeNode, TargetPin.PinName)
```

<a id="sym-513286"></a>

## UMovieGraphSchema::BreakSinglePinLink

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 569 · function

```
void UMovieGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 569–593

```
571 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoviePipelineGraphEditor_BreakSinglePinLinks", "Break Single Pin Link"));
572 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
574 Объявляет — UEdGraphNode* SourceGraphNode = SourcePin->GetOwningNode();
575 Объявляет — UEdGraphNode* TargetGraphNode = TargetPin->GetOwningNode();
577 Объявляет — UMoviePipelineEdGraphNodeBase* SourcePipelineGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(SourceGraphNode);
578 Объявляет — UMoviePipelineEdGraphNodeBase* TargetPipelineGraphNode = CastChecked<UMoviePipelineEdGraphNodeBase>(TargetGraphNode);
580 Объявляет — UMovieGraphNode* SourceRuntimeNode = SourcePipelineGraphNode->GetRuntimeNode();
581 Объявляет — UMovieGraphNode* TargetRuntimeNode = TargetPipelineGraphNode->GetRuntimeNode();
583 Если (!IsValid(SourceRuntimeNode) || !IsValid(TargetRuntimeNode))
585   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Cannot remove connection from node which is not currently valid (it may be from a plugin that's not currently loaded).")
586   Завершает вызов без значения
589 Объявляет — UMovieGraphConfig* RuntimeGraph = SourceRuntimeNode->GetGraph();
590 Вызывает check(RuntimeGraph)
592 Вызывает RuntimeGraph->RemoveLabeledEdge(SourceRuntimeNode, SourcePin->PinName, TargetRuntimeNode, TargetPin->PinName)
```

<a id="sym-513287"></a>

## UMovieGraphSchema::GetTypeColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 595 · function

```
FLinearColor UMovieGraphSchema::GetTypeColor(const FName & InPinCategory,const FName & InPinSubCategory)
```

AST · строки 595–695

```
597 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
599 Если (InPinCategory == PC_Branch)
601   Возвращает Settings->ExecutionPinTypeColor
604 Если (InPinCategory == PC_Boolean)
606   Возвращает Settings->BooleanPinTypeColor
609 Если (InPinCategory == PC_Byte)
611   Возвращает Settings->BytePinTypeColor
614 Если (InPinCategory == PC_Integer)
616   Возвращает Settings->IntPinTypeColor
619 Если (InPinCategory == PC_Int64)
621   Возвращает Settings->Int64PinTypeColor
624 Если (InPinCategory == PC_Float)
626   Возвращает Settings->FloatPinTypeColor
629 Если (InPinCategory == PC_Double)
631   Возвращает Settings->FloatPinTypeColor
636 Если (InPinCategory == PC_Real)
638   Если (InPinSubCategory == PC_Float)
640     Возвращает Settings->FloatPinTypeColor
643   Если (InPinSubCategory == PC_Double)
645     Возвращает Settings->FloatPinTypeColor
649 Если (InPinCategory == PC_Name)
651   Возвращает Settings->NamePinTypeColor
654 Если (InPinCategory == PC_String)
656   Возвращает Settings->StringPinTypeColor
659 Если (InPinCategory == PC_Text)
661   Возвращает Settings->TextPinTypeColor
664 Если (InPinCategory == PC_Enum)
666   Возвращает Settings->BytePinTypeColor
669 Если (InPinCategory == PC_Struct)
671   Возвращает Settings->StructPinTypeColor
674 Если (InPinCategory == PC_Object)
676   Возвращает Settings->ObjectPinTypeColor
679 Если (InPinCategory == PC_SoftObject)
681   Возвращает Settings->SoftObjectPinTypeColor
684 Если (InPinCategory == PC_Class)
686   Возвращает Settings->ClassPinTypeColor
689 Если (InPinCategory == PC_SoftClass)
691   Возвращает Settings->SoftClassPinTypeColor
694 Возвращает Settings->DefaultPinTypeColor
```

<a id="sym-513288"></a>

## UMovieGraphSchema::GetPinTypeColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 697 · function

```
FLinearColor UMovieGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 697–724

```
702 Если (PinType.PinCategory == PC_Struct && PinType.PinSubCategoryObject.IsValid())
704   Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
706   Если (PinType.PinSubCategoryObject == TBaseStructure<FVector>::Get() || PinType.PinSubCategoryObject == TVariantStructure<FVector3f>::Get())
709     Возвращает Settings->VectorPinTypeColor
712   Если (PinType.PinSubCategoryObject == TBaseStructure<FRotator>::Get())
714     Возвращает Settings->RotatorPinTypeColor
717   Если (PinType.PinSubCategoryObject == TBaseStructure<FTransform>::Get())
719     Возвращает Settings->TransformPinTypeColor
723 Возвращает GetTypeColor(PinType.PinCategory, PinType.PinSubCategory)
```

<a id="sym-513289"></a>

## UMovieGraphSchema::CreateConnectionDrawingPolicy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 726 · function

```
FConnectionDrawingPolicy * UMovieGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 726–731

```
730 Возвращает new FMovieEdGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-513290"></a>

## FMovieGraphSchemaAction::MovePersistentItemToCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 733 · function

```
void FMovieGraphSchemaAction::MovePersistentItemToCategory(const FText & NewCategoryName)
```

AST · строки 733–752

```
735 Если (const TObjectPtr<UMovieGraphVariable> TargetVariable = Cast<UMovieGraphVariable>(ActionTarget))
737   Объявляет — FString NewCategory = NewCategoryName.ToString();
740   Если (NewCategory == UserVariablesCategory.ToString())
742     Записывает в NewCategory значение FString()
745   Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphEditor_SetVariableCategory", "Set Variable Category"));
748   Объявляет — const FString UserVariablesRootPrefix = FString::Format(TEXT("{0}|"), {UserVariablesCategory.ToString()});
749   Записывает в NewCategory значение NewCategory.StartsWith(UserVariablesRootPrefix) ? NewCategory.RightChop(UserVariablesRootPrefix.Len()) : NewCategory
750   Вызывает TargetVariable->SetCategory(NewCategory)
```

<a id="sym-513291"></a>

## FMovieGraphSchemaAction::ReorderToBeforeAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 754 · function

```
bool FMovieGraphSchemaAction::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

AST · строки 754–775

```
756 Объявляет — const TSharedRef<FMovieGraphSchemaAction> GraphAction = StaticCastSharedRef<FMovieGraphSchemaAction>(OtherAction);
758 Объявляет — const TObjectPtr<UMovieGraphVariable> BeforeVariable = Cast<UMovieGraphVariable>(GraphAction->ActionTarget);
759 Если (!BeforeVariable)
761   Возвращает false
764 Объявляет — const TObjectPtr<UMovieGraphVariable> TargetVariable = Cast<UMovieGraphVariable>(ActionTarget);
765 Если (!TargetVariable)
767   Возвращает false
770 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphEditor_MoveVariable", "Move Variable"));
772 Вызывает BeforeVariable->GetOwningGraph()->MoveVariableBefore(TargetVariable, BeforeVariable)
774 Возвращает true
```

<a id="sym-513292"></a>

## FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 777 · function

```
FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode(FText InNodeCategory,FText InDisplayName,FText InToolTip,int32 InGrouping,FText InKeywords)
```

AST · строки 777–781

```
778 Инициализирует — : FMovieGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords))
779 Пустое тело функции.
```

<a id="sym-513293"></a>

## FMovieGraphSchemaAction_NewNode::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 783 · function

```
UEdGraphNode * FMovieGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 783–823

```
785 Объявляет — UMovieGraphConfig* RuntimeGraph = CastChecked<UMoviePipelineEdGraph>(ParentGraph)->GetPipelineGraph();
786 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphEditor_NewNode", "Create Pipeline Graph Node."));
787 Вызывает RuntimeGraph->Modify()
788 Вызывает ParentGraph->Modify()
790 Объявляет — UMovieGraphNode* RuntimeNode = RuntimeGraph->ConstructRuntimeNode<UMovieGraphNode>(NodeClass);
793 Объявляет — FGraphNodeCreator<UMoviePipelineEdGraphNode> NodeCreator(*ParentGraph);
799 Объявляет — TSubclassOf<UMoviePipelineEdGraphNode> InvokableEdGraphNodeClass = UMoviePipelineEdGraphNode::StaticClass();
800 Если (RuntimeNode->IsA(UMovieGraphSubgraphNode::StaticClass()))
802   Записывает в InvokableEdGraphNodeClass значение UMoviePipelineEdGraphSubgraphNode::StaticClass()
804 Иначе
804   Если (RuntimeNode->IsA(UMovieGraphRerouteNode::StaticClass()))
806     Записывает в InvokableEdGraphNodeClass значение UMoviePipelineEdGraphRerouteNode::StaticClass()
809 Объявляет — UMoviePipelineEdGraphNode* GraphNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode, InvokableEdGraphNodeClass);
810 Вызывает GraphNode->Construct(RuntimeNode)
811 Записывает в GraphNode->NodePosX значение Location.X
812 Записывает в GraphNode->NodePosY значение Location.Y
816 Вызывает NodeCreator.Finalize()
818 Если (FromPin)
820   Вызывает GraphNode->AutowireNewNode(FromPin)
822 Возвращает GraphNode
```

<a id="sym-513294"></a>

## FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 825 · function

```
FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableGuid,FText InToolTip)
```

AST · строки 825–830

```
826 Инициализирует — : FMovieGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InToolTip), 0) , VariableGuid(InVariableGuid)
828 Пустое тело функции.
```

<a id="sym-513295"></a>

## FMovieGraphSchemaAction_NewVariableNode::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 832 · function

```
UEdGraphNode * FMovieGraphSchemaAction_NewVariableNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 832–861

```
834 Объявляет — UMovieGraphConfig* RuntimeGraph = CastChecked<UMoviePipelineEdGraph>(ParentGraph)->GetPipelineGraph();
835 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphEditor_NewVariableNode", "Add New Variable Accessor Node"));
836 Вызывает RuntimeGraph->Modify()
837 Вызывает ParentGraph->Modify()
839 Объявляет — UMovieGraphNode* RuntimeNode = RuntimeGraph->ConstructRuntimeNode<UMovieGraphNode>(NodeClass);
840 Если (UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(RuntimeNode))
842   Вызывает VariableNode->SetVariable(RuntimeGraph->GetVariableByGuid(VariableGuid))
846 Объявляет — FGraphNodeCreator<UMoviePipelineEdGraphVariableNode> NodeCreator(*ParentGraph);
847 Объявляет — UMoviePipelineEdGraphVariableNode* GraphNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
848 Вызывает GraphNode->Construct(RuntimeNode)
849 Записывает в GraphNode->NodePosX значение Location.X
850 Записывает в GraphNode->NodePosY значение Location.Y
853 Вызывает NodeCreator.Finalize()
855 Если (FromPin)
857   Вызывает GraphNode->AutowireNewNode(FromPin)
860 Возвращает GraphNode
```

<a id="sym-513296"></a>

## FMovieGraphSchemaAction_NewComment::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.cpp, строка 863 · function

```
UEdGraphNode * FMovieGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 863–882

```
865 Объявляет — UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>();
867 Объявляет — const TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(ParentGraph);
869 Объявляет — FVector2f SpawnLocation = Location;
870 Объявляет — FSlateRect Bounds;
871 Если (GraphEditorPtr && GraphEditorPtr->GetBoundsForSelectedNodes(Bounds, 50.0f))
873   Вызывает CommentTemplate->SetBounds(Bounds)
874   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
875   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
878 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphEditor_NewCommentNode", "Add New Comment Node"));
879 Вызывает ParentGraph->Modify()
881 Возвращает FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation, bSelectNewNode)
881 Операция — ;
```

<a id="sym-513297"></a>

## UMovieGraphSchema::CreateDefaultNodesForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 19 · prototype

```
void UMovieGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513266)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-513298"></a>

## UMovieGraphSchema::GetGraphContextActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 20 · prototype

```
void UMovieGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513282)

<a id="sym-513299"></a>

## UMovieGraphSchema::CanCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 21 · prototype

```
const FPinConnectionResponse UMovieGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513283)

<a id="sym-513300"></a>

## UMovieGraphSchema::TryCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 22 · prototype

```
bool UMovieGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513284)

<a id="sym-513301"></a>

## UMovieGraphSchema::GetTypeColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 23 · prototype

```
FLinearColor UMovieGraphSchema::GetTypeColor(const FName & InPinCategory,const FName & InPinSubCategory)
```

[Разбор связанной реализации](symbols-0514.md#sym-513287)

<a id="sym-513302"></a>

## UMovieGraphSchema::GetPinTypeColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 24 · prototype

```
FLinearColor UMovieGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513288)

<a id="sym-513303"></a>

## UMovieGraphSchema::CreateConnectionDrawingPolicy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 25 · prototype

```
FConnectionDrawingPolicy * UMovieGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513289)

<a id="sym-513304"></a>

## UMovieGraphSchema::BreakPinLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 26 · prototype

```
void UMovieGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513285)

<a id="sym-513305"></a>

## UMovieGraphSchema::BreakSinglePinLink

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 27 · prototype

```
void UMovieGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513286)

<a id="sym-513306"></a>

## UMovieGraphSchema::SupportsPinTypeContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 28 · prototype

```
bool UMovieGraphSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513267)

<a id="sym-513307"></a>

## UMovieGraphSchema::ShouldHidePinDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 29 · prototype

```
bool UMovieGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513268)

<a id="sym-513308"></a>

## UMovieGraphSchema::SupportsDropPinOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 30 · prototype

```
bool UMovieGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513269)

<a id="sym-513309"></a>

## UMovieGraphSchema::DropPinOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 31 · prototype

```
UEdGraphPin * UMovieGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513270)

<a id="sym-513310"></a>

## UMovieGraphSchema::SetPinBeingDroppedOnNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 32 · prototype

```
void UMovieGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513271)

<a id="sym-513311"></a>

## UMovieGraphSchema::SafeDeleteNodeFromGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 33 · prototype

```
bool UMovieGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513272)

<a id="sym-513312"></a>

## UMovieGraphSchema::OnPinConnectionDoubleCicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 34 · prototype

```
void UMovieGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513273)

<a id="sym-513313"></a>

## UMovieGraphSchema::IsCacheVisualizationOutOfDate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 35 · prototype

```
bool UMovieGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513274)

<a id="sym-513314"></a>

## UMovieGraphSchema::GetCurrentVisualizationCacheID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 36 · prototype

```
int32 UMovieGraphSchema::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513275)

<a id="sym-513315"></a>

## UMovieGraphSchema::ForceVisualizationCacheClear

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 37 · prototype

```
void UMovieGraphSchema::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513276)

<a id="sym-513316"></a>

## UMovieGraphSchema::InitMoviePipelineNodeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 40 · prototype

```
void UMovieGraphSchema::InitMoviePipelineNodeClasses()
```

[Разбор связанной реализации](symbols-0514.md#sym-513277)

<a id="sym-513317"></a>

## UMovieGraphSchema::GetNodeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 46 · prototype

```
const TArray<UClass * > & UMovieGraphSchema::GetNodeClasses()
```

[Разбор связанной реализации](symbols-0514.md#sym-513278)

Комментарий исходника

```
Gets all node classes that the graph is aware of and are usable within the graph (including those from plugins).
Should only be called after all plugins that contain nodes have been loaded.
```

<a id="sym-513318"></a>

## UMovieGraphSchema::IsConnectionToBranchAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 53 · prototype

```
bool UMovieGraphSchema::IsConnectionToBranchAllowed(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin,FText & OutError) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513279)

Комментарий исходника

```
Determines if the connection between InputPin and OutputPin follows branch restriction rules. OutError is populated
with an error if the connection should be rejected and the function will return false.
```

<a id="sym-513319"></a>

## UMovieGraphSchema::AddExtraMenuActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 58 · prototype

```
void UMovieGraphSchema::AddExtraMenuActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513280)

Комментарий исходника

```
Adds extra menu actions to the context/palette menu.
```

<a id="sym-513320"></a>

## UMovieGraphSchema::CreateCommentMenuAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 64 · prototype

```
TSharedRef<FMovieGraphSchemaAction_NewComment> UMovieGraphSchema::CreateCommentMenuAction() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513281)

Комментарий исходника

```
Returns a menu action for creating a new comment in the graph.
Note that this is not the same as adding a new comment to the graph via hotkey.
```

<a id="sym-513321"></a>

## FMovieGraphSchemaAction::~FMovieGraphSchemaAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 106 · prototype

```
FMovieGraphSchemaAction::~FMovieGraphSchemaAction()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513322"></a>

## FMovieGraphSchemaAction::StaticGetTypeId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 108 · function

```
FName FMovieGraphSchemaAction::StaticGetTypeId()
```

AST · строки 108–112

```
110 Объявляет — static FName Type("FMovieGraphSchemaAction");
111 Возвращает Type
```

<a id="sym-513323"></a>

## FMovieGraphSchemaAction::MovePersistentItemToCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 117 · prototype

```
void FMovieGraphSchemaAction::MovePersistentItemToCategory(const FText & NewCategoryName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513290)

<a id="sym-513324"></a>

## FMovieGraphSchemaAction::ReorderToBeforeAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 118 · prototype

```
bool FMovieGraphSchemaAction::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

[Разбор связанной реализации](symbols-0514.md#sym-513291)

<a id="sym-513325"></a>

## FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 134 · function

```
FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode()
```

AST · строки 134–136

```
135 Инициализирует — : FMovieGraphSchemaAction()
136 Пустое тело функции.
```

<a id="sym-513326"></a>

## FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 138 · prototype

```
FMovieGraphSchemaAction_NewNode::FMovieGraphSchemaAction_NewNode(FText InNodeCategory,FText InDisplayName,FText InToolTip,int32 InGrouping,FText InKeywords)
```

[Разбор связанной реализации](symbols-0514.md#sym-513292)

<a id="sym-513327"></a>

## FMovieGraphSchemaAction_NewNode::~FMovieGraphSchemaAction_NewNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 140 · prototype

```
FMovieGraphSchemaAction_NewNode::~FMovieGraphSchemaAction_NewNode()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513328"></a>

## FMovieGraphSchemaAction_NewNode::StaticGetTypeId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 142 · function

```
FName FMovieGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 142–146

```
144 Объявляет — static FName Type("FMovieGraphSchemaAction_NewNode");
145 Возвращает Type
```

<a id="sym-513329"></a>

## FMovieGraphSchemaAction_NewNode::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 150 · prototype

```
UEdGraphNode * FMovieGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513293)

<a id="sym-513330"></a>

## FMovieGraphSchemaAction_NewVariableNode::StaticGetTypeId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 160 · function

```
FName FMovieGraphSchemaAction_NewVariableNode::StaticGetTypeId()
```

AST · строки 160–164

```
162 Объявляет — static FName Type("FMovieGraphSchemaAction_NewVariableNode");
163 Возвращает Type
```

<a id="sym-513331"></a>

## FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 166 · function

```
FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode()
```

AST · строки 166–168

```
167 Инициализирует — : FMovieGraphSchemaAction()
168 Пустое тело функции.
```

<a id="sym-513332"></a>

## FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 170 · prototype

```
FMovieGraphSchemaAction_NewVariableNode::FMovieGraphSchemaAction_NewVariableNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableGuid,FText InToolTip)
```

[Разбор связанной реализации](symbols-0514.md#sym-513294)

<a id="sym-513333"></a>

## FMovieGraphSchemaAction_NewVariableNode::~FMovieGraphSchemaAction_NewVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 172 · prototype

```
FMovieGraphSchemaAction_NewVariableNode::~FMovieGraphSchemaAction_NewVariableNode()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513334"></a>

## FMovieGraphSchemaAction_NewVariableNode::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 176 · prototype

```
UEdGraphNode * FMovieGraphSchemaAction_NewVariableNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513295)

<a id="sym-513335"></a>

## FMovieGraphSchemaAction_NewComment::StaticGetTypeId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 191 · function

```
FName FMovieGraphSchemaAction_NewComment::StaticGetTypeId()
```

AST · строки 191–195

```
193 Объявляет — static FName Type("FMovieGraphSchemaAction_NewComment");
194 Возвращает Type
```

<a id="sym-513336"></a>

## FMovieGraphSchemaAction_NewComment::FMovieGraphSchemaAction_NewComment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 200 · function

```
FMovieGraphSchemaAction_NewComment::FMovieGraphSchemaAction_NewComment()
```

AST · строки 200–202

```
201 Инициализирует — : FMovieGraphSchemaAction()
202 Пустое тело функции.
```

<a id="sym-513337"></a>

## FMovieGraphSchemaAction_NewComment::GetTypeId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 205 · function

```
FName FMovieGraphSchemaAction_NewComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает StaticGetTypeId()
```

<a id="sym-513338"></a>

## FMovieGraphSchemaAction_NewComment::PerformAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieGraphSchema.h, строка 207 · prototype

```
UEdGraphNode * FMovieGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513296)

<a id="sym-513339"></a>

## UMoviePipelineEdGraphSubgraphNode::GetJumpTargetForDoubleClick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MoviePipelineEdGraphSubgraphNode.cpp, строка 9 · function

```
UObject * UMoviePipelineEdGraphSubgraphNode::GetJumpTargetForDoubleClick() const
```

AST · строки 9–20

```
11 Если (const UMovieGraphSubgraphNode* SubgraphNode = Cast<UMovieGraphSubgraphNode>(RuntimeNode))
13   Если (UMovieGraphConfig* SubgraphAsset = SubgraphNode->GetSubgraphAsset())
15     Возвращает SubgraphAsset
19 Возвращает Super::GetJumpTargetForDoubleClick()
```

<a id="sym-513340"></a>

## UMoviePipelineEdGraphSubgraphNode::GetJumpTargetForDoubleClick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MoviePipelineEdGraphSubgraphNode.h, строка 17 · prototype

```
UObject * UMoviePipelineEdGraphSubgraphNode::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513339)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-513341"></a>

## FActiveRenderSettingsTreeElement::FActiveRenderSettingsTreeElement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 25 · function

```
FActiveRenderSettingsTreeElement::FActiveRenderSettingsTreeElement(const FName & InName,const EElementType InType)
```

AST · строки 25–29

```
26 Инициализирует — : Name(InName) , Type(InType)
28 Пустое тело функции.
```

<a id="sym-513342"></a>

## FActiveRenderSettingsTreeElement::GetValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 31 · function

```
FString FActiveRenderSettingsTreeElement::GetValue() const
```

AST · строки 31–70

```
33 Объявляет — FString ValueString;
35 Если (!SettingsProperty || !SettingsNode)
37   Возвращает ValueString
41 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : SettingsNode->GetDynamicPropertyDescriptions())
43   Если (SettingsProperty->GetFName() == PropertyDesc.Name)
45     Вызывает SettingsNode->GetDynamicPropertyValue(PropertyDesc.Name, ValueString)
46     Возвращает ValueString
52 Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(SettingsProperty);
53 Если (ObjectProperty && ObjectProperty->PropertyClass->ImplementsInterface(UMovieGraphTraversableObject::StaticClass()))
55   Объявляет — const IMovieGraphTraversableObject* MergeableProperty = Cast<IMovieGraphTraversableObject>( ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(SettingsNode)));
58   Объявляет — TArray<FString> MergedValues;
59   Вызывает Algo::Transform(MergeableProperty->GetMergedProperties(), MergedValues, [](const TPair<FString, FString>& Pair) { return FString::Format(TEXT("{0} = {1}"), {Pair.Key, Pair.Value}); })
64   Возвращает FString::Join(MergedValues, TEXT("\n"))
68 Вызывает SettingsProperty->ExportTextItem_InContainer(ValueString, SettingsNode, nullptr, nullptr, PPF_None)
69 Возвращает ValueString
```

<a id="sym-513343"></a>

## FActiveRenderSettingsTreeElement::GetValue::__anon7c1234240102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 60 · function

```
FActiveRenderSettingsTreeElement::GetValue::__anon7c1234240102(const TPair<FString, FString>& Pair)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Возвращает FString::Format(TEXT("{0} = {1}"), {Pair.Key, Pair.Value})
```

<a id="sym-513344"></a>

## FActiveRenderSettingsTreeElement::IsBranchRenderable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 72 · function

```
bool FActiveRenderSettingsTreeElement::IsBranchRenderable() const
```

AST · строки 72–89

```
74 Если (Type != EElementType::NamedBranch)
76   Возвращает false
80 Перебор — for (const TSharedPtr<FActiveRenderSettingsTreeElement>& Child : GetChildren())
82   Если (Child.IsValid() && Child->SettingsNode && Child->SettingsNode->IsA<UMovieGraphRenderPassNode>())
84     Возвращает true
88 Возвращает false
```

<a id="sym-513345"></a>

## FActiveRenderSettingsTreeElement::GetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 91 · function

```
const TArray<TSharedPtr<FActiveRenderSettingsTreeElement>> & FActiveRenderSettingsTreeElement::GetChildren() const
```

Границы Ctags · строки 91–202

```
93 Объявляет — static const FName HideInActiveRenderSettingsMetaDataKey(TEXT("HideInActiveRenderSettings"));
95 Объявляет — auto MakeElementFromNode = [this](const TObjectPtr<UMovieGraphNode>& Node) -> TSharedPtr<FActiveRenderSettingsTreeElement> { // The element name should include the node's instance name (if the instance name isn't empty) FString ElementName = Node->GetNodeTitle().ToString(); if (const UMovieGraphSettingNode* SettingNode = Cast<UMovieGraphSettingNode>(Node)) { const FString InstanceName = SettingNode->GetNodeInstanceName(); if (!InstanceName.IsEmpty()) { ElementName = FString::Format(TEXT("{0} - {1}"), {ElementName, InstanceName}); } } TSharedPtr<FActiveRenderSettingsTreeElement> Element = MakeShared<FActiveRenderSettingsTreeElement>(FName(*ElementName), EElementType::Node); Element->SettingsNode = Node; Element->FlattenedGraph = FlattenedGraph; Element->ParentElement = AsWeak(); return MoveTemp(Element); };
118 Если (!ChildrenCache.IsEmpty())
120   Возвращает ChildrenCache
123 Если (!FlattenedGraph.IsValid())
126   Возвращает ChildrenCache
130 Если ((Name == RootName_Globals) && (Type == EElementType::Root))
132   Если (const FMovieGraphEvaluatedBranchConfig* BranchConfig = FlattenedGraph->BranchConfigMapping.Find(RootName_Globals))
134     Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : BranchConfig->GetNodes())
136       Вызывает ChildrenCache.Add(MakeElementFromNode(Node))
140   Возвращает ChildrenCache
144 Если ((Name == RootName_Branches) && (Type == EElementType::Root))
146   Перебор — for (const auto& Pair : FlattenedGraph->BranchConfigMapping)
148     Если (Pair.Key != RootName_Globals)
150       Объявляет — TSharedPtr<FActiveRenderSettingsTreeElement> Element = MakeShared<FActiveRenderSettingsTreeElement>(FName(Pair.Key), EElementType::NamedBranch);
152       Записывает в Element->FlattenedGraph значение FlattenedGraph
153       Записывает в Element->ParentElement значение AsWeak()
155       Вызывает ChildrenCache.Add(MoveTemp(Element))
159   Возвращает ChildrenCache
163 Если (Type == EElementType::NamedBranch)
165   Объявляет — const FMovieGraphEvaluatedBranchConfig* BranchConfig = FlattenedGraph->BranchConfigMapping.Find(Name);
166   Если (!BranchConfig)
168     Возвращает ChildrenCache
171   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : BranchConfig->GetNodes())
173     Вызывает ChildrenCache.Add(MakeElementFromNode(Node))
176   Возвращает ChildrenCache
180 Если (Type == EElementType::Node)
182   Перебор — for (const FProperty* Property : SettingsNode->GetAllOverrideableProperties())
185     Если (Property->HasMetaData(HideInActiveRenderSettingsMetaDataKey))
187       Переходит к следующей итерации — continue;
190     Объявляет — TSharedPtr<FActiveRenderSettingsTreeElement> Element = MakeShared<FActiveRenderSettingsTreeElement>(FName(Property->GetDisplayNameText().ToString()), EElementType::Property);
192     Записывает в Element->SettingsNode значение SettingsNode
193     Записывает в Element->SettingsProperty значение Property
194     Записывает в Element->FlattenedGraph значение FlattenedGraph
195     Записывает в Element->ParentElement значение AsWeak()
197     Вызывает ChildrenCache.Add(MoveTemp(Element))
201 Возвращает ChildrenCache
```

<a id="sym-513346"></a>

## FActiveRenderSettingsTreeElement::GetChildren::__anon7c1234240202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 96 · function

```
TSharedPtr<FActiveRenderSettingsTreeElement> FActiveRenderSettingsTreeElement::GetChildren::__anon7c1234240202(const TObjectPtr<UMovieGraphNode>& Node)
```

Лямбда AST · строки 96–115

```
95 Захват лямбды — [this]
98 Объявляет — FString ElementName = Node->GetNodeTitle().ToString();
99 Если (const UMovieGraphSettingNode* SettingNode = Cast<UMovieGraphSettingNode>(Node))
101   Объявляет — const FString InstanceName = SettingNode->GetNodeInstanceName();
102   Если (!InstanceName.IsEmpty())
104     Записывает в ElementName значение FString::Format(TEXT("{0} - {1}"), {ElementName, InstanceName})
108 Объявляет — TSharedPtr<FActiveRenderSettingsTreeElement> Element = MakeShared<FActiveRenderSettingsTreeElement>(FName(*ElementName), EElementType::Node);
110 Записывает в Element->SettingsNode значение Node
111 Записывает в Element->FlattenedGraph значение FlattenedGraph
112 Записывает в Element->ParentElement значение AsWeak()
114 Возвращает MoveTemp(Element)
```

<a id="sym-513347"></a>

## FActiveRenderSettingsTreeElement::ClearCachedChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 204 · function

```
void FActiveRenderSettingsTreeElement::ClearCachedChildren() const
```

Передаёт управление ChildrenCache.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает ChildrenCache.Empty()
```

<a id="sym-513348"></a>

## FActiveRenderSettingsTreeElement::GetHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 209 · function

```
uint32 FActiveRenderSettingsTreeElement::GetHash() const
```

AST · строки 209–223

```
211 Если (ElementHash != 0)
213   Возвращает ElementHash
216 Записывает в ElementHash значение GetTypeHash(Name)
217 Если (ParentElement.IsValid())
219   Записывает в ElementHash значение HashCombine(ElementHash, ParentElement.Pin()->GetHash())
222 Возвращает ElementHash
```

<a id="sym-513349"></a>

## SMovieGraphActiveRenderSettingsTreeItem::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 225 · function

```
void SMovieGraphActiveRenderSettingsTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<FActiveRenderSettingsTreeElement> & InTreeElement)
```

AST · строки 225–234

```
228 Записывает в WeakTreeElement значение InTreeElement
230 Вызывает SMultiColumnTableRow<TSharedPtr<FActiveRenderSettingsTreeElement>>::Construct( SMultiColumnTableRow<TSharedPtr<FActiveRenderSettingsTreeElement>>::FArguments() .Padding(0) , InOwnerTable)
```

<a id="sym-513350"></a>

## SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 236 · function

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 236–314

```
238 Объявляет — const TSharedPtr<FActiveRenderSettingsTreeElement> TreeElement = WeakTreeElement.Pin();
239 Если (!TreeElement.IsValid())
241   Возвращает SNullWidget::NullWidget
244 Если (ColumnName == ColumnID_Name)
246   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(16) .ShouldDrawWires(false) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2.f, 0) [ SNew(SImage) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D").GetIcon()) .ToolTipText(LOCTEXT("RenderableBranchTooltip", "This branch outputs rendered images.")) .Visibility_Lambda([TreeElement]() { return TreeElement->IsBranchRenderable() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromName(TreeElement->Name)) .Font_Lambda([TreeElement]() { switch (TreeElement->Type) { case FActiveRenderSettingsTreeElement::EElementType::Root: return FCoreStyle::GetDefaultFontStyle("Bold", 12); case FActiveRenderSettingsTreeElement::EElementType::NamedBranch: return FCoreStyle::GetDefaultFontStyle("Bold", 10); case FActiveRenderSettingsTreeElement::EElementType::Property: return FCoreStyle::GetDefaultFontStyle("Italic", 9); default: return FCoreStyle::GetDefaultFontStyle("Regular", 9); } }) .ColorAndOpacity_Lambda([TreeElement]() { return (TreeElement->Type == FActiveRenderSettingsTreeElement::EElementType::Property) ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground(); }) ]
298 Если (ColumnName == ColumnID_Value)
300   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromString(TreeElement->GetValue())) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
313 Возвращает SNullWidget::NullWidget
```

<a id="sym-513351"></a>

## SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 263 · function

```
SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240302()
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [TreeElement]
264 Возвращает TreeElement->IsBranchRenderable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-513352"></a>

## SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 276 · function

```
SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240402()
```

Лямбда AST · строки 276–288

```
275 Захват лямбды — [TreeElement]
277 Выбор ветви — switch (TreeElement->Type)
279   Ветка FActiveRenderSettingsTreeElement::EElementType::Root
280     Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 12)
281   Ветка FActiveRenderSettingsTreeElement::EElementType::NamedBranch
282     Возвращает FCoreStyle::GetDefaultFontStyle("Bold", 10)
283   Ветка FActiveRenderSettingsTreeElement::EElementType::Property
284     Возвращает FCoreStyle::GetDefaultFontStyle("Italic", 9)
285   Ветка default
286     Возвращает FCoreStyle::GetDefaultFontStyle("Regular", 9)
```

<a id="sym-513353"></a>

## SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 290 · function

```
SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn::__anon7c1234240502()
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [TreeElement]
291 Возвращает (TreeElement->Type == FActiveRenderSettingsTreeElement::EElementType::Property) ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
```

<a id="sym-513354"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 316 · function

```
void SMovieGraphActiveRenderSettingsTabContent::Construct(const FArguments & InArgs)
```

AST · строки 316–452

```
318 Записывает в CurrentGraph значение InArgs._Graph
320 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
321 Вызывает check(Subsystem)
324 Если (UMoviePipelineQueue* Queue = Subsystem->GetQueue())
327   Записывает в TraversalQueue значение Queue
329   Объявляет — const TArray<UMoviePipelineExecutorJob*>& Jobs = TraversalQueue->GetJobs();
330   Если (!Jobs.IsEmpty())
332     Записывает в TraversalJob значение Jobs[0]
338 Вызывает RootElements.Add(MakeShared<FActiveRenderSettingsTreeElement>( FActiveRenderSettingsTreeElement::RootName_Globals, FActiveRenderSettingsTreeElement::EElementType::Root))
340 Вызывает RootElements.Add(MakeShared<FActiveRenderSettingsTreeElement>( FActiveRenderSettingsTreeElement::RootName_Branches, FActiveRenderSettingsTreeElement::EElementType::Root))
343 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPositiveActionButton) .Text(LOCTEXT("Button_EvaluateGraph", "Evaluate Graph")) .Icon(FAppStyle::GetBrush("Icons.Refresh")) .OnClicked(this, &SMovieGraphActiveRenderSettingsTabContent::OnEvaluateGraphClicked) ] // +SHorizontalBox::Slot() // .Padding(5, 0, 0, 0) // .AutoWidth() // [ // SNew(SPositiveActionButton) // .Text(LOCTEXT("Button_EvaluationContext", "Evaluation Context...")) // .Icon(FAppStyle::GetBrush("EditorPreferences.TabIcon")) // .OnGetMenuContent(this, &SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu) // ] ] + SVerticalBox::Slot() .Padding(0, 10, 10, 0) .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return TraversalError.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(10) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ErrorWithColor")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text_Lambda([this]() { return FText::FromString(TraversalError); }) ] ] + SVerticalBox::Slot() [ SAssignNew(TreeView, STreeView<TSharedPtr<FActiveRenderSettingsTreeElement>>) .Visibility_Lambda([this]() { return TraversalError.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) .TreeItemsSource(&RootElements) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow) .OnGetChildren(this, &SMovieGraphActiveRenderSettingsTabContent::GetChildrenForTree) .OnExpansionChanged(this, &SMovieGraphActiveRenderSettingsTabContent::OnExpansionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SMovieGraphActiveRenderSettingsTreeItem::ColumnID_Name) .DefaultLabel(LOCTEXT("NameColumnLabel", "Name")) .SortMode(EColumnSortMode::None) .FillWidth(0.75f) + SHeaderRow::Column(SMovieGraphActiveRenderSettingsTreeItem::ColumnID_Value) .DefaultLabel(LOCTEXT("ValueColumnLabel", "Value")) .SortMode(EColumnSortMode::None) .FillWidth(0.25f) ) .Visibility_Lambda([this]() { return FlattenedGraph.IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SVerticalBox::Slot() .Padding(5.f) [ SNew(STextBlock) .Text(LOCTEXT("NeedsEvaluationWarning", "Render settings have not been evaluated yet.")) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) .Visibility_Lambda([this]() { // If there's a traversal error, only show the error and not this warning if (!TraversalError.IsEmpty()) { return EVisibility::Collapsed; } return FlattenedGraph.IsValid() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ]
```

<a id="sym-513355"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 377 · function

```
SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240602()
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [this]
378 Возвращает TraversalError.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-513356"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 396 · function

```
SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240702()
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this]
397 Возвращает FText::FromString(TraversalError)
```

<a id="sym-513357"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 406 · function

```
SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240802()
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [this]
407 Возвращает TraversalError.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-513358"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 429 · function

```
SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240902()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [this]
430 Возвращает FlattenedGraph.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-513359"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 441 · function

```
SMovieGraphActiveRenderSettingsTabContent::Construct::__anon7c1234240a02()
```

Лямбда AST · строки 441–449

```
440 Захват лямбды — [this]
443 Если (!TraversalError.IsEmpty())
445   Возвращает EVisibility::Collapsed
448 Возвращает FlattenedGraph.IsValid() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-513360"></a>

## SMovieGraphActiveRenderSettingsTabContent::TraverseGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 454 · function

```
void SMovieGraphActiveRenderSettingsTabContent::TraverseGraph()
```

AST · строки 454–491

```
456 Если (!CurrentGraph.IsValid())
458   Завершает вызов без значения
462 Перебор — for (const TSharedPtr<FActiveRenderSettingsTreeElement>& RootElement : RootElements)
464   Вызывает RootElement->ClearCachedChildren()
467 Объявляет — FMovieGraphTraversalContext Context;
468 Записывает в Context.Job значение TraversalJob.Get()
472 Записывает в FlattenedGraph значение TStrongObjectPtr(CurrentGraph->CreateFlattenedGraph(Context, TraversalError))
473 Если (!FlattenedGraph.IsValid())
476   Завершает вызов без значения
479 Перебор — for (const TSharedPtr<FActiveRenderSettingsTreeElement>& RootElement : RootElements)
481   Записывает в RootElement->FlattenedGraph значение MakeWeakObjectPtr(FlattenedGraph.Get())
484 Вызывает TreeView->RequestTreeRefresh()
487 Перебор — for (const TSharedPtr<FActiveRenderSettingsTreeElement>& RootElement : RootElements)
489   Вызывает RestoreExpansionStateRecursive(RootElement)
```

<a id="sym-513361"></a>

## SMovieGraphActiveRenderSettingsTabContent::OnEvaluateGraphClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 493 · function

```
FReply SMovieGraphActiveRenderSettingsTabContent::OnEvaluateGraphClicked()
```

AST · строки 493–497

```
495 Вызывает TraverseGraph()
496 Возвращает FReply::Handled()
```

<a id="sym-513362"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 499 · function

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu()
```

AST · строки 499–574

```
501 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
503 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("JobContext_MenuSection", "Job Context"))
505 Объявляет — const TSharedRef<SWidget> JobPicker = SNew(SBox) .WidthOverride(400) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.3f) [ SNew(STextBlock) .Text(LOCTEXT("JobContext_QueueLabel", "Queue")) ] +SHorizontalBox::Slot() .FillWidth(0.7f) [ SNew(SPositiveActionButton) .Text(this, &SMovieGraphActiveRenderSettingsTabContent::GetQueueButtonText) .OnGetMenuContent(this, &SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.3f) [ SNew(STextBlock) .Text(LOCTEXT("JobContext_JobLabel", "Job")) ] +SHorizontalBox::Slot() .FillWidth(0.7f) [ SNew(SComboBox<TSharedPtr<FString>>) .IsEnabled_Lambda([this]() { return TraversalQueue != nullptr; }) .OptionsSource(&AvailableJobsInQueue) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock) .Text(FText::FromString(*Item)); }) .OnSelectionChanged(this, &SMovieGraphActiveRenderSettingsTabContent::HandleJobSelected) [ SNew(STextBlock) .MinDesiredWidth(50.f) .Text_Lambda([this]() { if (TraversalJob.IsValid()) { return FText::FromString(TraversalJob->JobName); } return LOCTEXT("JobContext_NoJobSelected", "No job selected"); }) ] ] ] ];
569 Вызывает MenuBuilder.AddWidget(JobPicker, FText(), true, false)
571 Вызывает MenuBuilder.EndSection()
573 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513363"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 544 · function

```
SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240b02()
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [this]
544 Возвращает TraversalQueue != nullptr
```

<a id="sym-513364"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 547 · function

```
SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240c02(TSharedPtr<FString> Item)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — []
548 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-513365"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 556 · function

```
SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu::__anon7c1234240d02()
```

Лямбда AST · строки 556–563

```
555 Захват лямбды — [this]
557 Если (TraversalJob.IsValid())
559   Возвращает FText::FromString(TraversalJob->JobName)
562 Возвращает LOCTEXT("JobContext_NoJobSelected", "No job selected")
```

<a id="sym-513366"></a>

## SMovieGraphActiveRenderSettingsTabContent::OnExpansionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 576 · function

```
void SMovieGraphActiveRenderSettingsTabContent::OnExpansionChanged(TSharedPtr<FActiveRenderSettingsTreeElement> InElement,bool bInExpanded)
```

AST · строки 576–586

```
578 Если (bInExpanded)
580   Вызывает ExpandedElements.Add(InElement->GetHash())
582 Иначе
584   Вызывает ExpandedElements.Remove(InElement->GetHash())
```

<a id="sym-513367"></a>

## SMovieGraphActiveRenderSettingsTabContent::RestoreExpansionStateRecursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 588 · function

```
void SMovieGraphActiveRenderSettingsTabContent::RestoreExpansionStateRecursive(const TSharedPtr<FActiveRenderSettingsTreeElement> & InElement)
```

AST · строки 588–596

```
590 Вызывает TreeView->SetItemExpansion(InElement, ExpandedElements.Contains(InElement->GetHash()))
592 Перебор — for (const TSharedPtr<FActiveRenderSettingsTreeElement>& ChildElement : InElement->GetChildren())
594   Вызывает RestoreExpansionStateRecursive(ChildElement)
```

<a id="sym-513368"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 598 · function

```
TSharedRef<ITableRow> SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow(TSharedPtr<FActiveRenderSettingsTreeElement> InTreeElement,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 598–615

```
601 Возвращает SNew(SMovieGraphActiveRenderSettingsTreeItem, OwnerTable, InTreeElement) .Visibility_Lambda([InTreeElement]() { // If the root element has no children, hide it if (InTreeElement->Type == FActiveRenderSettingsTreeElement::EElementType::Root) { if (InTreeElement->GetChildren().IsEmpty()) { return EVisibility::Hidden; } } return EVisibility::Visible; })
```

<a id="sym-513369"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow::__anon7c1234240e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 603 · function

```
SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow::__anon7c1234240e02()
```

Лямбда AST · строки 603–614

```
602 Захват лямбды — [InTreeElement]
605 Если (InTreeElement->Type == FActiveRenderSettingsTreeElement::EElementType::Root)
607   Если (InTreeElement->GetChildren().IsEmpty())
609     Возвращает EVisibility::Hidden
613 Возвращает EVisibility::Visible
```

<a id="sym-513370"></a>

## SMovieGraphActiveRenderSettingsTabContent::GetChildrenForTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 617 · function

```
void SMovieGraphActiveRenderSettingsTabContent::GetChildrenForTree(TSharedPtr<FActiveRenderSettingsTreeElement> InItem,TArray<TSharedPtr<FActiveRenderSettingsTreeElement>> & OutChildren)
```

AST · строки 617–621

```
620 Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-513371"></a>

## SMovieGraphActiveRenderSettingsTabContent::GetQueueButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 623 · function

```
FText SMovieGraphActiveRenderSettingsTabContent::GetQueueButtonText() const
```

AST · строки 623–648

```
625 Если (!TraversalQueue.IsValid())
627   Возвращает LOCTEXT("JobContext_PickAQueue", "Pick a queue...")
633 Если (const UMoviePipelineQueue* QueueOrigin = TraversalQueue->GetQueueOrigin())
635   Возвращает FText::FromString(QueueOrigin->GetName())
640 Объявляет — const UPackage* Package = TraversalQueue->GetPackage();
641 Если (Package && !Package->HasAnyPackageFlags(PKG_TransientFlags))
643   Возвращает FText::FromString(TraversalQueue->GetName())
647 Возвращает LOCTEXT("JobContext_UnnamedQueue", "Unnamed queue")
```

<a id="sym-513372"></a>

## SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 650 · function

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents()
```

AST · строки 650–720

```
652 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
653 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
655 Объявляет — FAssetPickerConfig AssetPickerConfig;
659 Записывает в AssetPickerConfig.InitialAssetSelection значение (TraversalQueue.IsValid() && TraversalQueue->GetQueueOrigin()) ? FAssetData(TraversalQueue->GetQueueOrigin()) : FAssetData(TraversalQueue.Get())
663 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
664 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
665 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
666 Записывает в AssetPickerConfig.bAllowNullSelection значение false
667 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
668 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
669 Записывает в AssetPickerConfig.bAllowDragging значение false
670 Записывает в AssetPickerConfig.bCanShowClasses значение false
671 Записывает в AssetPickerConfig.bShowPathInColumnView значение false
672 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
673 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
674 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("MovieRenderGraphTraversalContextQueue")
675 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("JobContext_NoQueuesWarning", "No Queues Found")
676 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMoviePipelineQueue::StaticClass()->GetClassPathName())
677 Вызывает AssetPickerConfig.OnAssetSelected.BindLambda([this](const FAssetData& InAsset) { TraversalQueue = Cast<UMoviePipelineQueue>(InAsset.GetAsset()); if (TraversalQueue.IsValid()) { const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>(); check(Subsystem); // If the selected queue matches the current queue being edited in the queue UI, // use the transient queue from the queue UI. This will let the user edit the queue // without saving, and have those updates reflected in the traversal. UMoviePipelineQueue* CurrentQueue = Subsystem->GetQueue(); if (CurrentQueue && (CurrentQueue->GetQueueOrigin() == TraversalQueue)) { TraversalQueue = CurrentQueue; } // Reset job selection state AvailableJobsInQueue.Empty(); TraversalJob = nullptr; Algo::Transform(TraversalQueue->GetJobs(), AvailableJobsInQueue, [](const UMoviePipelineExecutorJob* Job) { return MakeShared<FString>(Job->JobName); }); } if (QueuePickerWidget.IsValid()) { FSlateApplication::Get().DismissMenuByWidget(QueuePickerWidget.ToSharedRef()); } })
710 Операция — SAssignNew(QueuePickerWidget, SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ]
717 Вызывает MenuBuilder.AddWidget(QueuePickerWidget.ToSharedRef(), FText(), true, false)
719 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513373"></a>

## SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents::__anon7c1234240f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 678 · function

```
SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents::__anon7c1234240f02(const FAssetData& InAsset)
```

Лямбда AST · строки 678–707

```
677 Захват лямбды — [this]
679 Записывает в TraversalQueue значение Cast<UMoviePipelineQueue>(InAsset.GetAsset())
680 Если (TraversalQueue.IsValid())
682   Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
683   Вызывает check(Subsystem)
688   Объявляет — UMoviePipelineQueue* CurrentQueue = Subsystem->GetQueue();
689   Если (CurrentQueue && (CurrentQueue->GetQueueOrigin() == TraversalQueue))
691     Записывает в TraversalQueue значение CurrentQueue
695   Вызывает AvailableJobsInQueue.Empty()
696   Записывает в TraversalJob значение nullptr
697   Вызывает Algo::Transform(TraversalQueue->GetJobs(), AvailableJobsInQueue, [](const UMoviePipelineExecutorJob* Job) { return MakeShared<FString>(Job->JobName); })
703 Если (QueuePickerWidget.IsValid())
705   Вызывает FSlateApplication::Get().DismissMenuByWidget(QueuePickerWidget.ToSharedRef())
```

<a id="sym-513374"></a>

## SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents::__anon7c1234240f02::__anon7c1234241002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 698 · function

```
SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents::__anon7c1234240f02::__anon7c1234241002(const UMoviePipelineExecutorJob* Job)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — []
699 Возвращает MakeShared<FString>(Job->JobName)
```

<a id="sym-513375"></a>

## SMovieGraphActiveRenderSettingsTabContent::HandleJobSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.cpp, строка 722 · function

```
void SMovieGraphActiveRenderSettingsTabContent::HandleJobSelected(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 722–733

```
725 Перебор — for (UMoviePipelineExecutorJob* Job : TraversalQueue->GetJobs())
727   Если (Job && (Job->JobName == *Item))
729     Записывает в TraversalJob значение Job
730     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-513376"></a>

## FActiveRenderSettingsTreeElement::FActiveRenderSettingsTreeElement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 34 · prototype

```
FActiveRenderSettingsTreeElement::FActiveRenderSettingsTreeElement(const FName & InName,const EElementType InType)
```

[Разбор связанной реализации](symbols-0514.md#sym-513341)

<a id="sym-513377"></a>

## FActiveRenderSettingsTreeElement::GetValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 37 · prototype

```
FString FActiveRenderSettingsTreeElement::GetValue() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513342)

Комментарий исходника

```
If this element represents a property, returns the string representation of the value. Otherwise returns an empty string.
```

<a id="sym-513378"></a>

## FActiveRenderSettingsTreeElement::IsBranchRenderable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 40 · prototype

```
bool FActiveRenderSettingsTreeElement::IsBranchRenderable() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513344)

Комментарий исходника

```
Determines if this element is a branch, and the branch has renderable output.
```

<a id="sym-513379"></a>

## FActiveRenderSettingsTreeElement::GetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 47 · prototype

```
const TArray<TSharedPtr<FActiveRenderSettingsTreeElement>> & FActiveRenderSettingsTreeElement::GetChildren() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513345)

Комментарий исходника

```
Gets the child elements nested under this element. Returns a cached result if available, otherwise calculates the
children and returns the result. Call ClearCachedChildren() if the cache needs to be cleared (eg, when the tree
is being refreshed).
```

<a id="sym-513380"></a>

## FActiveRenderSettingsTreeElement::ClearCachedChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 50 · prototype

```
void FActiveRenderSettingsTreeElement::ClearCachedChildren() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513347)

Комментарий исходника

```
Clears the cached result of GetChildren().
```

<a id="sym-513381"></a>

## FActiveRenderSettingsTreeElement::GetHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 53 · prototype

```
uint32 FActiveRenderSettingsTreeElement::GetHash() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513348)

Комментарий исходника

```
Gets the hash that uniquely identifies this element in the tree.
```

<a id="sym-513382"></a>

## SMovieGraphActiveRenderSettingsTreeItem::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 90 · function

```
SMovieGraphActiveRenderSettingsTreeItem::SLATE_BEGIN_ARGS(SMovieGraphActiveRenderSettingsTreeItem)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-513383"></a>

## SMovieGraphActiveRenderSettingsTreeItem::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 91 · prototype

```
SMovieGraphActiveRenderSettingsTreeItem::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-513384"></a>

## SMovieGraphActiveRenderSettingsTreeItem::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 96 · prototype

```
void SMovieGraphActiveRenderSettingsTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<FActiveRenderSettingsTreeElement> & InTreeElement)
```

[Разбор связанной реализации](symbols-0514.md#sym-513349)

<a id="sym-513385"></a>

## SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 100 · prototype

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTreeItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513350)

Комментарий исходника

```
~ Begin SMultiColumnTableRow overrides
```

<a id="sym-513386"></a>

## SMovieGraphActiveRenderSettingsTabContent::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 114 · function

```
SMovieGraphActiveRenderSettingsTabContent::SLATE_BEGIN_ARGS(SMovieGraphActiveRenderSettingsTabContent)
```

AST · строки 114–117

```
115 Инициализирует — : _Graph(nullptr)
117 Пустое тело функции.
```

<a id="sym-513387"></a>

## SMovieGraphActiveRenderSettingsTabContent::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 120 · prototype

```
SMovieGraphActiveRenderSettingsTabContent::SLATE_ARGUMENT(class UMovieGraphConfig *,Graph)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The graph that is currently displayed.
```

<a id="sym-513388"></a>

## SMovieGraphActiveRenderSettingsTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 124 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0514.md#sym-513354)

<a id="sym-513389"></a>

## SMovieGraphActiveRenderSettingsTabContent::TraverseGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 128 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::TraverseGraph()
```

[Разбор связанной реализации](symbols-0514.md#sym-513360)

Комментарий исходника

```
Traverses the graph. Populates the FlattenedGraph member and refreshes the UI view.
```

<a id="sym-513390"></a>

## SMovieGraphActiveRenderSettingsTabContent::OnEvaluateGraphClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 131 · prototype

```
FReply SMovieGraphActiveRenderSettingsTabContent::OnEvaluateGraphClicked()
```

[Разбор связанной реализации](symbols-0514.md#sym-513361)

Комментарий исходника

```
Handles the button click for evaluating the graph.
```

<a id="sym-513391"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 134 · prototype

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTabContent::GenerateEvaluationContextMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513362)

Комментарий исходника

```
Generates the menu for the Evaluation Context button.
```

<a id="sym-513392"></a>

## SMovieGraphActiveRenderSettingsTabContent::OnExpansionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 137 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::OnExpansionChanged(TSharedPtr<FActiveRenderSettingsTreeElement> InElement,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0514.md#sym-513366)

Комментарий исходника

```
Handles the expansion state change of an element in the tree.
```

<a id="sym-513393"></a>

## SMovieGraphActiveRenderSettingsTabContent::RestoreExpansionStateRecursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 140 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::RestoreExpansionStateRecursive(const TSharedPtr<FActiveRenderSettingsTreeElement> & InElement)
```

[Разбор связанной реализации](symbols-0514.md#sym-513367)

Комментарий исходника

```
Recursively restores the cached expansion state of the tree, starting at the specified element.
```

<a id="sym-513394"></a>

## SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 143 · prototype

```
TSharedRef<ITableRow> SMovieGraphActiveRenderSettingsTabContent::GenerateTreeRow(TSharedPtr<FActiveRenderSettingsTreeElement> InTreeElement,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0514.md#sym-513368)

Комментарий исходника

```
Generates a row in the tree widget based on the provided element.
```

<a id="sym-513395"></a>

## SMovieGraphActiveRenderSettingsTabContent::GetChildrenForTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 146 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::GetChildrenForTree(TSharedPtr<FActiveRenderSettingsTreeElement> InItem,TArray<TSharedPtr<FActiveRenderSettingsTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0514.md#sym-513370)

Комментарий исходника

```
Gets the child elements in the tree for the provided element.
```

<a id="sym-513396"></a>

## SMovieGraphActiveRenderSettingsTabContent::GetQueueButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 149 · prototype

```
FText SMovieGraphActiveRenderSettingsTabContent::GetQueueButtonText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513371)

Комментарий исходника

```
Gets the text that is displayed on the queue picker button (in the evaluation context menu).
```

<a id="sym-513397"></a>

## SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 152 · prototype

```
TSharedRef<SWidget> SMovieGraphActiveRenderSettingsTabContent::MakeQueueButtonMenuContents()
```

[Разбор связанной реализации](symbols-0514.md#sym-513372)

Комментарий исходника

```
Generates the menu contents for the queue picker button. Populates the QueuePickerWidget member.
```

<a id="sym-513398"></a>

## SMovieGraphActiveRenderSettingsTabContent::HandleJobSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphActiveRenderSettingsTabContent.h, строка 155 · prototype

```
void SMovieGraphActiveRenderSettingsTabContent::HandleJobSelected(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0514.md#sym-513375)

Комментарий исходника

```
Handles a new job selection in the evaluation context menu.
```

<a id="sym-513399"></a>

## UE::MovieGraph::Private::GetMemberFromAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 21 · function

```
UMovieGraphMember * UE::MovieGraph::Private::GetMemberFromAction(FEdGraphSchemaAction * SchemaAction)
```

AST · строки 21–37

```
23 Если (!SchemaAction)
25   Возвращает nullptr
28 Объявляет — const FMovieGraphSchemaAction* SelectedGraphAction = static_cast<FMovieGraphSchemaAction*>(SchemaAction);
31 Если (UMovieGraphMember* SelectedMember = Cast<UMovieGraphMember>(SelectedGraphAction->ActionTarget))
33   Возвращает SelectedMember
36 Возвращает nullptr
```

<a id="sym-513400"></a>

## UE::MovieGraph::Private::GetAllSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 41 · function

```
TArray<MemberType * > UE::MovieGraph::Private::GetAllSelectedMembers(const TSharedPtr<SGraphActionMenu> InActionMenu)
```

AST · строки 41–65

```
43 Объявляет — TArray<MemberType*> SelectedMembers;
45 Если (!InActionMenu.IsValid())
47   Возвращает SelectedMembers
50 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
51 Вызывает InActionMenu->GetSelectedActions(SelectedActions)
53 Перебор — for (TSharedPtr<FEdGraphSchemaAction> SelectedAction : SelectedActions)
55   Если (UMovieGraphMember* GraphMember = GetMemberFromAction(SelectedAction.Get()))
57     Если (MemberType* Member = Cast<MemberType>(GraphMember))
59       Вызывает SelectedMembers.Add(Member)
64 Возвращает SelectedMembers
```

<a id="sym-513401"></a>

## UE::MovieGraph::Private::GetIconAndColorFromDataType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 67 · function

```
bool UE::MovieGraph::Private::GetIconAndColorFromDataType(const UMovieGraphMember * InGraphMember,const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,const FSlateBrush * & OutSecondaryBrush,FSlateColor & OutSecondaryColor)
```

AST · строки 67–85

```
69 Если (!InGraphMember)
71   Возвращает false
74 Объявляет — const UMovieGraphInterfaceBase* InterfaceBase = Cast<UMovieGraphInterfaceBase>(InGraphMember);
75 Объявляет — const bool bIsBranch = InterfaceBase ? InterfaceBase->bIsBranch : false;
76 Объявляет — constexpr bool bIsWildcard = false;
77 Объявляет — const FEdGraphPinType PinType = UMoviePipelineEdGraphNodeBase::GetPinType(InGraphMember->GetValueType(), bIsBranch, bIsWildcard, InGraphMember->GetValueTypeObject());
79 Записывает в OutPrimaryBrush значение FAppStyle::GetBrush("Kismet.AllClasses.VariableIcon")
80 Записывает в OutIconColor значение GetDefault<UMovieGraphSchema>()->GetPinTypeColor(PinType)
81 Записывает в OutSecondaryBrush значение nullptr
82 Записывает в OutSecondaryColor значение FSlateColor(FLinearColor::Transparent)
84 Возвращает true
```

<a id="sym-513402"></a>

## SMovieGraphMembersTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 96 · function

```
void SMovieGraphMembersTabContent::Construct(const FArguments & InArgs)
```

AST · строки 96–134

```
98 Записывает в EditorToolkit значение InArgs._Editor
99 Записывает в CurrentGraph значение InArgs._Graph
100 Записывает в OnActionSelected значение InArgs._OnActionSelected
103 Объявляет — UMovieGraphMember* UpdatedMember = nullptr;
104 Вызывает CurrentGraph->OnGraphVariablesChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions, UpdatedMember)
107 Вызывает CurrentGraph->OnGraphInputAddedDelegate.AddSPLambda(this, [this](UMovieGraphInput* InInput) { RefreshMemberActions(InInput); })
112 Вызывает CurrentGraph->OnGraphOutputAddedDelegate.AddSPLambda(this, [this](UMovieGraphOutput* InOutput) { RefreshMemberActions(InOutput); })
117 Операция — ChildSlot [ SAssignNew(ActionMenu, SGraphActionMenu) .OnActionSelected(OnActionSelected) .AutoExpandActionMenu(true) .AlphaSortItems(false) .OnActionDragged(this, &SMovieGraphMembersTabContent::OnActionDragged) .OnCategoryDragged(this, &SMovieGraphMembersTabContent::OnCategoryDragged) .OnCreateWidgetForAction(this, &SMovieGraphMembersTabContent::CreateActionWidget) .OnCollectStaticSections(this, &SMovieGraphMembersTabContent::CollectStaticSections) .OnContextMenuOpening(this, &SMovieGraphMembersTabContent::OnContextMenuOpening) .OnGetSectionTitle(this, &SMovieGraphMembersTabContent::GetSectionTitle) .OnGetSectionWidget(this, &SMovieGraphMembersTabContent::GetSectionWidget) .UseSectionStyling(true) .OnCollectAllActions(this, &SMovieGraphMembersTabContent::CollectAllActions) .OnActionMatchesName(this, &SMovieGraphMembersTabContent::ActionMatchesName) ]
```

<a id="sym-513403"></a>

## SMovieGraphMembersTabContent::Construct::__anon216b6fa20102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 108 · function

```
SMovieGraphMembersTabContent::Construct::__anon216b6fa20102(UMovieGraphInput* InInput)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Вызывает RefreshMemberActions(InInput)
```

<a id="sym-513404"></a>

## SMovieGraphMembersTabContent::Construct::__anon216b6fa20202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 113 · function

```
SMovieGraphMembersTabContent::Construct::__anon216b6fa20202(UMovieGraphOutput* InOutput)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Вызывает RefreshMemberActions(InOutput)
```

<a id="sym-513405"></a>

## SMovieGraphMembersTabContent::OnActionDragged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 136 · function

```
FReply SMovieGraphMembersTabContent::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 136–153

```
138 Объявляет — const TSharedPtr<FEdGraphSchemaAction> Action(!InActions.IsEmpty() ? InActions[0] : nullptr);
139 Если (!Action.IsValid())
141   Возвращает FReply::Unhandled()
144 Объявляет — const FMovieGraphSchemaAction* GraphSchemaAction = static_cast<FMovieGraphSchemaAction*>(Action.Get());
145 Объявляет — const TObjectPtr<UObject> ActionTarget = GraphSchemaAction->ActionTarget;
147 Если (UMovieGraphVariable* VariableMember = Cast<UMovieGraphVariable>(ActionTarget.Get()))
149   Возвращает FReply::Handled().BeginDragDrop(FMovieGraphDragAction_Variable::New(Action, VariableMember))
152 Возвращает FReply::Unhandled()
```

<a id="sym-513406"></a>

## SMovieGraphMembersTabContent::OnCategoryDragged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 155 · function

```
FReply SMovieGraphMembersTabContent::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

AST · строки 155–159

```
157 Объявляет — const TSharedRef<FMovieGraphDragAction_Category> DragOperation = FMovieGraphDragAction_Category::New(InCategory, CurrentGraph);
158 Возвращает FReply::Handled().BeginDragDrop(DragOperation)
```

<a id="sym-513407"></a>

## SMovieGraphMembersTabContent::CreateActionWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 161 · function

```
TSharedRef<SWidget> SMovieGraphMembersTabContent::CreateActionWidget(FCreateWidgetForActionData * InCreateData) const
```

AST · строки 161–206

```
163 Объявляет — const uint32 SectionID = InCreateData->Action->GetSectionID();
166 Если (SectionID == static_cast<uint32>(EActionSection::Variables) || SectionID == static_cast<uint32>(EActionSection::Inputs) || SectionID == static_cast<uint32>(EActionSection::Outputs))
170   Объявляет — const FMovieGraphSchemaAction* GraphAction = static_cast<FMovieGraphSchemaAction*>(InCreateData->Action.Get());
171   Объявляет — const UMovieGraphMember* Member = Cast<UMovieGraphMember>(GraphAction->ActionTarget);
173   Объявляет — const FSlateBrush* PrimaryBrush = FAppStyle::GetBrush("Kismet.AllClasses.VariableIcon");
174   Объявляет — FSlateColor IconColor = FSlateColor(FLinearColor::White);
175   Объявляет — const FSlateBrush* SecondaryBrush = nullptr;
176   Объявляет — FSlateColor SecondaryColor;
177   Вызывает UE::MovieGraph::Private::GetIconAndColorFromDataType(Member, PrimaryBrush, IconColor, SecondaryBrush, SecondaryColor)
179   Объявляет — const TSharedPtr<SHorizontalBox> RowBox = SNew(SHorizontalBox);
180   Операция — RowBox->AddSlot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SImage) .Image(PrimaryBrush) .ColorAndOpacity(IconColor) ]
189   Операция — RowBox->AddSlot() .FillWidth(1.f) [ SNew(SGraphPaletteItem, InCreateData) ]
195   Возвращает RowBox->AsShared()
198 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) ]
```

<a id="sym-513408"></a>

## SMovieGraphMembersTabContent::ClearSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 208 · function

```
void SMovieGraphMembersTabContent::ClearSelection() const
```

AST · строки 208–214

```
210 Если (ActionMenu.IsValid())
212   Вызывает ActionMenu->SelectItemByName(NAME_None)
```

<a id="sym-513409"></a>

## SMovieGraphMembersTabContent::DeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 216 · function

```
void SMovieGraphMembersTabContent::DeleteSelectedMembers()
```

AST · строки 216–232

```
218 Если (!CurrentGraph)
220   Завершает вызов без значения
223 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteGraphMembers", "Delete Graph Member(s)"));
225 Перебор — for (UMovieGraphMember* Member : UE::MovieGraph::Private::GetAllSelectedMembers<UMovieGraphMember>(ActionMenu))
227   Вызывает MemberChangedHandles.Remove(Member)
228   Вызывает CurrentGraph->DeleteMember(Member)
231 Вызывает RefreshMemberActions()
```

<a id="sym-513410"></a>

## SMovieGraphMembersTabContent::CanDeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 234 · function

```
bool SMovieGraphMembersTabContent::CanDeleteSelectedMembers() const
```

AST · строки 234–246

```
237 Перебор — for (const UMovieGraphMember* Member : UE::MovieGraph::Private::GetAllSelectedMembers<UMovieGraphMember>(ActionMenu))
239   Если (!Member->IsDeletable())
241     Возвращает false
245 Возвращает true
```

<a id="sym-513411"></a>

## SMovieGraphMembersTabContent::DuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 248 · function

```
void SMovieGraphMembersTabContent::DuplicateSelectedMembers()
```

AST · строки 248–266

```
250 Если (!CurrentGraph)
252   Завершает вызов без значения
255 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateGraphMembers", "Duplicate Graph Member(s)"));
257 Перебор — for (UMovieGraphVariable* GraphVariable : UE::MovieGraph::Private::GetAllSelectedMembers<UMovieGraphVariable>(ActionMenu))
259   Если (GraphVariable && !GraphVariable->IsGlobal())
261     Вызывает CurrentGraph->DuplicateVariable(GraphVariable)
265 Вызывает RefreshMemberActions()
```

<a id="sym-513412"></a>

## SMovieGraphMembersTabContent::CanDuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 268 · function

```
bool SMovieGraphMembersTabContent::CanDuplicateSelectedMembers() const
```

AST · строки 268–280

```
271 Перебор — for (const UMovieGraphVariable* GraphVariable : UE::MovieGraph::Private::GetAllSelectedMembers<UMovieGraphVariable>(ActionMenu))
273   Если (GraphVariable && !GraphVariable->IsGlobal())
275     Возвращает true
279 Возвращает false
```

<a id="sym-513413"></a>

## SMovieGraphMembersTabContent::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 282 · function

```
void SMovieGraphMembersTabContent::PostUndo(bool bSuccess)
```

Передаёт управление RefreshMemberActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 282–287

```
286 Вызывает RefreshMemberActions()
```

<a id="sym-513414"></a>

## SMovieGraphMembersTabContent::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 289 · function

```
void SMovieGraphMembersTabContent::PostRedo(bool bSuccess)
```

Передаёт управление RefreshMemberActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает RefreshMemberActions()
```

<a id="sym-513415"></a>

## SMovieGraphMembersTabContent::CollectAllActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 294 · function

```
void SMovieGraphMembersTabContent::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 294–388

```
296 Объявляет — static const FText EmptyCategory = FText::GetEmpty();
298 Если (!CurrentGraph)
300   Завершает вызов без значения
303 Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
306 Объявляет — auto AddToActionMenu = [&ActionMenuBuilder, this](UMovieGraphMember* ActionTarget, const EActionSection Section, const FText& Category) -> void { const FText MemberActionDesc = FText::FromString(ActionTarget->GetMemberName()); const FText MemberActionTooltip = FText::FromString(ActionTarget->Description); const FText MemberActionKeywords; const int32 MemberActionSectionID = static_cast<int32>(Section); const TSharedPtr<FMovieGraphSchemaAction> MemberAction(new FMovieGraphSchemaAction(Category, MemberActionDesc, MemberActionTooltip, 0, MemberActionKeywords, MemberActionSectionID)); MemberAction->ActionTarget = ActionTarget; ActionMenuBuilder.AddAction(MemberAction); // Update actions when a member is updated (renamed, etc). Only subscribe to the delegate once. if (!MemberChangedHandles.Contains(ActionTarget)) { FDelegateHandle MemberChangedDelegate; if (UMovieGraphInput* InputMember = Cast<UMovieGraphInput>(ActionTarget)) { MemberChangedDelegate = InputMember->OnMovieGraphInputChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions); } else if (UMovieGraphOutput* OutputMember = Cast<UMovieGraphOutput>(ActionTarget)) { MemberChangedDelegate = OutputMember->OnMovieGraphOutputChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions); } else if (UMovieGraphVariable* VariableMember = Cast<UMovieGraphVariable>(ActionTarget)) { MemberChangedDelegate = VariableMember->OnMovieGraphVariableChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions); } else { checkf(false, TEXT("Found an unsupported member type when adding it to the action menu.")); return; } MemberChangedHandles.Add(ActionTarget, MemberChangedDelegate); } };
342 Перебор — for (UMovieGraphInput* Input : CurrentGraph->GetInputs())
344   Если (Input && Input->IsDeletable())
346     Вызывает AddToActionMenu(Input, EActionSection::Inputs, EmptyCategory)
350 Перебор — for (UMovieGraphOutput* Output : CurrentGraph->GetOutputs())
352   Если (Output && Output->IsDeletable())
354     Вызывает AddToActionMenu(Output, EActionSection::Outputs, EmptyCategory)
358 Объявляет — const bool bIncludeGlobal = true;
359 Объявляет — const TArray<UMovieGraphVariable*> AllVariables = CurrentGraph->GetVariables(bIncludeGlobal);
362 Перебор — for (UMovieGraphVariable* Variable : AllVariables)
364   Если (Variable && !Variable->IsGlobal())
368     Объявляет — FText VariableCategory = FMovieGraphSchemaAction::UserVariablesCategory;
369     Если (!Variable->GetCategory().IsEmpty())
371       Записывает в VariableCategory значение FText::Format(INVTEXT("{0}|{1}"), FMovieGraphSchemaAction::UserVariablesCategory, FText::FromString(Variable->GetCategory()))
374     Вызывает AddToActionMenu(Variable, EActionSection::Variables, VariableCategory)
379 Перебор — for (UMovieGraphVariable* Variable : AllVariables)
381   Если (Variable && Variable->IsGlobal())
383     Вызывает AddToActionMenu(Variable, EActionSection::Variables, FMovieGraphSchemaAction::GlobalVariablesCategory)
387 Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-513416"></a>

## SMovieGraphMembersTabContent::CollectAllActions::__anon216b6fa20302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 307 · function

```
void SMovieGraphMembersTabContent::CollectAllActions::__anon216b6fa20302(UMovieGraphMember* ActionTarget, const EActionSection Section, const FText& Category)
```

Лямбда AST · строки 307–340

```
306 Захват лямбды — [&ActionMenuBuilder, this]
308 Объявляет — const FText MemberActionDesc = FText::FromString(ActionTarget->GetMemberName());
309 Объявляет — const FText MemberActionTooltip = FText::FromString(ActionTarget->Description);
310 Объявляет — const FText MemberActionKeywords;
311 Объявляет — const int32 MemberActionSectionID = static_cast<int32>(Section);
312 Объявляет — const TSharedPtr<FMovieGraphSchemaAction> MemberAction(new FMovieGraphSchemaAction(Category, MemberActionDesc, MemberActionTooltip, 0, MemberActionKeywords, MemberActionSectionID));
313 Записывает в MemberAction->ActionTarget значение ActionTarget
314 Вызывает ActionMenuBuilder.AddAction(MemberAction)
317 Если (!MemberChangedHandles.Contains(ActionTarget))
319   Объявляет — FDelegateHandle MemberChangedDelegate;
320   Если (UMovieGraphInput* InputMember = Cast<UMovieGraphInput>(ActionTarget))
322     Записывает в MemberChangedDelegate значение InputMember->OnMovieGraphInputChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions)
324   Иначе
324     Если (UMovieGraphOutput* OutputMember = Cast<UMovieGraphOutput>(ActionTarget))
326       Записывает в MemberChangedDelegate значение OutputMember->OnMovieGraphOutputChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions)
328     Иначе
328       Если (UMovieGraphVariable* VariableMember = Cast<UMovieGraphVariable>(ActionTarget))
330         Записывает в MemberChangedDelegate значение VariableMember->OnMovieGraphVariableChangedDelegate.AddSP(this, &SMovieGraphMembersTabContent::RefreshMemberActions)
332       Иначе
334         Вызывает checkf(false, TEXT("Found an unsupported member type when adding it to the action menu."))
335         Завершает вызов без значения
338   Вызывает MemberChangedHandles.Add(ActionTarget, MemberChangedDelegate)
```

<a id="sym-513417"></a>

## SMovieGraphMembersTabContent::ActionMatchesName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 390 · function

```
bool SMovieGraphMembersTabContent::ActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

AST · строки 390–398

```
392 Если (const UMovieGraphMember* Member = UE::MovieGraph::Private::GetMemberFromAction(InAction))
394   Возвращает InName == Member->GetMemberName()
397 Возвращает false
```

<a id="sym-513418"></a>

## SMovieGraphMembersTabContent::CollectStaticSections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 400 · function

```
void SMovieGraphMembersTabContent::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

AST · строки 400–407

```
403 Цикл — for (int32 Index = 1; Index < static_cast<int32>(EActionSection::COUNT); ++Index)
405   Вызывает StaticSectionIDs.Add(Index)
```

<a id="sym-513419"></a>

## SMovieGraphMembersTabContent::GetSectionTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 409 · function

```
FText SMovieGraphMembersTabContent::GetSectionTitle(int32 InSectionID)
```

AST · строки 409–417

```
411 Если (ensure(ActionMenuSectionNames.IsValidIndex(InSectionID)))
413   Возвращает ActionMenuSectionNames[InSectionID]
416 Возвращает FText::GetEmpty()
```

<a id="sym-513420"></a>

## SMovieGraphMembersTabContent::GetSectionWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 419 · function

```
TSharedRef<SWidget> SMovieGraphMembersTabContent::GetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

AST · строки 419–452

```
421 Объявляет — FText ButtonTooltip;
423 Выбор ветви — switch (static_cast<EActionSection>(InSectionID))
425   Ветка EActionSection::Inputs
426     Записывает в ButtonTooltip значение LOCTEXT("ButtonTooltip_Inputs", "Add Input")
427     Выходит из ближайшего цикла или switch — break;
429   Ветка EActionSection::Outputs
430     Записывает в ButtonTooltip значение LOCTEXT("ButtonTooltip_Outputs", "Add Output")
431     Выходит из ближайшего цикла или switch — break;
433   Ветка EActionSection::Variables
434     Записывает в ButtonTooltip значение LOCTEXT("ButtonTooltip_Variables", "Add Variable")
435     Выходит из ближайшего цикла или switch — break;
437   Ветка default
438     Возвращает SNullWidget::NullWidget
441 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SMovieGraphMembersTabContent::OnAddButtonClickedOnSection, InSectionID) .ContentPadding(FMargin(1, 0)) .ToolTipText(ButtonTooltip) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-513421"></a>

## SMovieGraphMembersTabContent::OnContextMenuOpening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 454 · function

```
TSharedPtr<SWidget> SMovieGraphMembersTabContent::OnContextMenuOpening()
```

AST · строки 454–479

```
456 Если (!ActionMenu.IsValid())
458   Возвращает nullptr
461 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
462 Вызывает ActionMenu->GetSelectedActions(SelectedActions)
463 Если (SelectedActions.IsEmpty())
465   Возвращает nullptr
468 Объявляет — TSharedPtr< FAssetEditorToolkit> PinnedToolkit = EditorToolkit.Pin();
469 Если (!PinnedToolkit.IsValid())
471   Возвращает nullptr
474 Объявляет — FMenuBuilder MenuBuilder(true, PinnedToolkit->GetToolkitCommands());
475 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
476 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
478 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513422"></a>

## SMovieGraphMembersTabContent::OnAddButtonClickedOnSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 481 · function

```
FReply SMovieGraphMembersTabContent::OnAddButtonClickedOnSection(const int32 InSectionID)
```

AST · строки 481–502

```
483 Объявляет — const EActionSection Section = static_cast<EActionSection>(InSectionID);
485 Если (Section == EActionSection::Inputs)
487   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewInput", "Add New Input"));
488   Вызывает CurrentGraph->AddInput()
490 Иначе
490   Если (Section == EActionSection::Outputs)
492     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewOutput", "Add New Output"));
493     Вызывает CurrentGraph->AddOutput()
495   Иначе
495     Если (Section == EActionSection::Variables)
497       Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewVariable", "Add New Variable"));
498       Вызывает CurrentGraph->AddVariable()
501 Возвращает FReply::Handled()
```

<a id="sym-513423"></a>

## SMovieGraphMembersTabContent::RefreshMemberActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 504 · function

```
void SMovieGraphMembersTabContent::RefreshMemberActions(UMovieGraphMember * UpdatedMember)
```

AST · строки 504–541

```
509 Объявляет — const UMovieGraphMember* SelectedMember = nullptr;
510 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
511 Вызывает ActionMenu->GetSelectedActions(SelectedActions)
512 Если (!SelectedActions.IsEmpty())
514   Если (const UMovieGraphMember* Member = UE::MovieGraph::Private::GetMemberFromAction(SelectedActions[0].Get()))
516     Записывает в SelectedMember значение Member
521 Объявляет — const bool bPreserveExpansion = true;
522 Вызывает ActionMenu->RefreshAllActions(bPreserveExpansion)
526 Если (SelectedMember && (SelectedMember == UpdatedMember))
529   Объявляет — int32 SectionId = static_cast<int32>(EActionSection::Variables);
530   Если (SelectedMember->IsA<UMovieGraphInput>())
532     Записывает в SectionId значение static_cast<int32>(EActionSection::Inputs)
534   Иначе
534     Если (SelectedMember->IsA<UMovieGraphOutput>())
536       Записывает в SectionId значение static_cast<int32>(EActionSection::Outputs)
539   Вызывает ActionMenu->SelectItemByName(FName(SelectedMember->GetMemberName()), ESelectInfo::Direct, SectionId)
```

<a id="sym-513424"></a>

## FMovieGraphDragAction_Variable::New

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 543 · function

```
TSharedRef<FMovieGraphDragAction_Variable> FMovieGraphDragAction_Variable::New(TSharedPtr<FEdGraphSchemaAction> InAction,UMovieGraphVariable * InVariable)
```

AST · строки 543–552

```
546 Объявляет — TSharedRef<FMovieGraphDragAction_Variable> DragAction = MakeShared<FMovieGraphDragAction_Variable>();
547 Записывает в DragAction->SourceAction значение InAction
548 Записывает в DragAction->WeakVariable значение InVariable
549 Вызывает DragAction->Construct()
551 Возвращает DragAction
```

<a id="sym-513425"></a>

## FMovieGraphDragAction_Variable::HoverTargetChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 554 · function

```
void FMovieGraphDragAction_Variable::HoverTargetChanged()
```

AST · строки 554–606

```
556 Объявляет — const FSlateBrush* ErrorBrush = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
557 Объявляет — const FSlateBrush* OkBrush = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
559 Если (SourceAction.IsValid())
562   Если (!HoveredCategoryName.IsEmpty())
564     Объявляет — FFormatNamedArguments Args;
565     Вызывает Args.Add(TEXT("DisplayName"), SourceAction->GetMenuDescription())
566     Вызывает Args.Add(TEXT("HoveredCategoryName"), HoveredCategoryName)
568     Если (HoveredCategoryName.EqualTo(SourceAction->GetCategory()))
570       Объявляет — const FText ErrorMessage = LOCTEXT("MoveVariableToCategory_Error", "Cannot move variable to '{HoveredCategoryName}' because it is already in that category.");
571       Вызывает SetSimpleFeedbackMessage(ErrorBrush, FLinearColor::White, FText::Format(ErrorMessage, Args))
573     Иначе
575       Объявляет — const FText Message = LOCTEXT("MoveVariableToCategory_OK", "Move '{DisplayName}' to category '{HoveredCategoryName}'.");
576       Вызывает SetSimpleFeedbackMessage(OkBrush, FLinearColor::White, FText::Format(Message, Args))
579     Завершает вызов без значения
583   Если (HoveredAction.IsValid())
585     Объявляет — const TSharedPtr<FEdGraphSchemaAction> HoveredActionPtr = HoveredAction.Pin();
586     Объявляет — FFormatNamedArguments Args;
587     Вызывает Args.Add(TEXT("DraggedDisplayName"), SourceAction->GetMenuDescription())
588     Вызывает Args.Add(TEXT("DropTargetDisplayName"), HoveredActionPtr->GetMenuDescription())
590     Если (HoveredAction == SourceAction)
592       Объявляет — const FText ErrorMessage = LOCTEXT("MoveVariable_SameVariableError", "Cannot move variable '{DraggedDisplayName}' before itself.");
593       Вызывает SetSimpleFeedbackMessage(ErrorBrush, FLinearColor::White, FText::Format(ErrorMessage, Args))
595     Иначе
597       Объявляет — const FText Message = LOCTEXT("MoveVariable_OK", "Move '{DraggedDisplayName}' before '{DropTargetDisplayName}'.");
598       Вызывает SetSimpleFeedbackMessage(OkBrush, FLinearColor::White, FText::Format(Message, Args))
601     Завершает вызов без значения
605 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

<a id="sym-513426"></a>

## FMovieGraphDragAction_Variable::DroppedOnAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 608 · function

```
FReply FMovieGraphDragAction_Variable::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

AST · строки 608–622

```
611 Объявляет — const TSharedRef<FMovieGraphSchemaAction> GraphAction = StaticCastSharedRef<FMovieGraphSchemaAction>(Action);
612 Если (!GraphAction->ActionTarget->IsA<UMovieGraphVariable>())
614   Возвращает FReply::Unhandled()
617 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveGraphVariable", "Move Graph Variable"));
619 Вызывает SourceAction->ReorderToBeforeAction(GraphAction)
621 Возвращает FReply::Handled()
```

<a id="sym-513427"></a>

## FMovieGraphDragAction_Variable::DroppedOnCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 624 · function

```
FReply FMovieGraphDragAction_Variable::DroppedOnCategory(FText Category)
```

AST · строки 624–631

```
626 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveGraphVariableToCategory", "Move Graph Variable to Category"));
628 Вызывает SourceAction->MovePersistentItemToCategory(Category)
630 Возвращает FReply::Handled()
```

<a id="sym-513428"></a>

## FMovieGraphDragAction_Variable::DroppedOnPanel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 633 · function

```
FReply FMovieGraphDragAction_Variable::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

AST · строки 633–652

```
636 Объявляет — const UMovieGraphVariable* VariableMember = WeakVariable.Get();
637 Если (!VariableMember)
639   Возвращает FReply::Unhandled()
643 Объявляет — const TSharedPtr<FMovieGraphSchemaAction> NewAction = MakeShared<FMovieGraphSchemaAction_NewVariableNode>( FText::GetEmpty(), FText::GetEmpty(), VariableMember->GetGuid(), FText::GetEmpty());
645 Записывает в NewAction->NodeClass значение UMovieGraphVariableNode::StaticClass()
647 Объявляет — constexpr UEdGraphPin* FromPin = nullptr;
648 Объявляет — constexpr bool bSelectNewNode = true;
649 Вызывает NewAction->PerformAction(&InGraph, FromPin, FDeprecateSlateVector2D(InGraphPosition), bSelectNewNode)
651 Возвращает FReply::Handled()
```

<a id="sym-513429"></a>

## FMovieGraphDragAction_Variable::GetDefaultStatusSymbol

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 654 · function

```
void FMovieGraphDragAction_Variable::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,const FSlateBrush * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

AST · строки 654–663

```
657 Объявляет — const UMovieGraphVariable* VariableMember = WeakVariable.Get();
658 Если (!VariableMember || !UE::MovieGraph::Private::GetIconAndColorFromDataType(VariableMember, OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor))
661   Возвращает FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol(OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor)
```

<a id="sym-513430"></a>

## FMovieGraphDragAction_Category::New

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 665 · function

```
TSharedRef<FMovieGraphDragAction_Category> FMovieGraphDragAction_Category::New(const FText & InCategory,UMovieGraphConfig * InGraph)
```

AST · строки 665–673

```
667 Объявляет — TSharedRef<FMovieGraphDragAction_Category> Operation = MakeShared<FMovieGraphDragAction_Category>();
668 Вызывает Operation->Construct()
669 Записывает в Operation->DraggedCategory значение InCategory
670 Записывает в Operation->GraphConfig значение InGraph
672 Возвращает Operation
```

<a id="sym-513431"></a>

## FMovieGraphDragAction_Category::HoverTargetChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 675 · function

```
void FMovieGraphDragAction_Category::HoverTargetChanged()
```

AST · строки 675–727

```
677 Объявляет — const FSlateBrush* ErrorBrush = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
678 Объявляет — const FSlateBrush* OkBrush = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
681 Объявляет — TArray<FString> CategoryHierarchy;
682 Вызывает DraggedCategory.ToString().ParseIntoArray(CategoryHierarchy, TEXT("|"))
684 Если (CategoryHierarchy.IsEmpty())
686   Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
687   Завершает вызов без значения
690 Объявляет — const FString DraggedCategoryName = CategoryHierarchy.Last();
692 Объявляет — FFormatNamedArguments Args;
693 Вызывает Args.Add(TEXT("CategoryName"), FText::FromString(DraggedCategoryName))
694 Вызывает Args.Add(TEXT("HoveredCategoryName"), HoveredCategoryName)
697 Если (!HoveredCategoryName.IsEmpty())
699   Если (HoveredCategoryName.EqualTo(DraggedCategory))
701     Объявляет — const FText ErrorMessage = LOCTEXT("MoveCategoryToCategory_SelfError", "Cannot move category '{CategoryName}' before itself.");
702     Вызывает SetSimpleFeedbackMessage(ErrorBrush, FLinearColor::White, FText::Format(ErrorMessage, Args))
704   Иначе
706     Объявляет — const FText Message = LOCTEXT("MoveCategoryToCategory_OK", "Move category '{CategoryName}' before category '{HoveredCategoryName}'.");
707     Вызывает SetSimpleFeedbackMessage(OkBrush, FLinearColor::White, FText::Format(Message, Args))
714   Завершает вызов без значения
718 Если (HoveredAction.IsValid())
720   Объявляет — const FText ErrorMessage = LOCTEXT("MoveCategoryToCategory_InvalidActionError", "Can only insert category '{CategoryName}' before another category.");
721   Вызывает SetSimpleFeedbackMessage(ErrorBrush, FLinearColor::White, FText::Format(ErrorMessage, Args))
723   Завершает вызов без значения
726 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

<a id="sym-513432"></a>

## FMovieGraphDragAction_Category::DroppedOnCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.cpp, строка 729 · function

```
FReply FMovieGraphDragAction_Category::DroppedOnCategory(FText Category)
```

AST · строки 729–756

```
731 Объявляет — static const FString UserVariablesPrefix = FString::Format(TEXT("{0}|"), {FMovieGraphSchemaAction::UserVariablesCategory.ToString()});
731 Операция — ;
733 Если (GraphConfig)
735   Объявляет — const FString DraggedCategoryString = DraggedCategory.ToString();
736   Объявляет — const FString CategoryString = Category.ToString();
740   Объявляет — const FString SourceCategory = DraggedCategoryString.StartsWith(UserVariablesPrefix) ? DraggedCategoryString.RightChop(UserVariablesPrefix.Len()) : DraggedCategoryString;
743   Объявляет — const FString DestinationCategory = CategoryString.StartsWith(UserVariablesPrefix) ? CategoryString.RightChop(UserVariablesPrefix.Len()) : CategoryString;
747   Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveGraphVariableCategory", "Move Graph Variable Category"));
750   Вызывает GraphConfig->MoveCategoryBefore(SourceCategory, DestinationCategory)
752   Возвращает FReply::Handled()
755 Возвращает FReply::Unhandled()
```

<a id="sym-513433"></a>

## SMovieGraphMembersTabContent::DECLARE_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 23 · prototype

```
SMovieGraphMembersTabContent::DECLARE_DELEGATE_TwoParams(FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-513434"></a>

## SMovieGraphMembersTabContent::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 25 · function

```
SMovieGraphMembersTabContent::SLATE_BEGIN_ARGS(SMovieGraphMembersTabContent)
```

AST · строки 25–29

```
26 Инициализирует — : _Graph(nullptr) , _Editor(nullptr)
29 Пустое тело функции.
```

<a id="sym-513435"></a>

## SMovieGraphMembersTabContent::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 32 · prototype

```
SMovieGraphMembersTabContent::SLATE_EVENT(FOnActionSelected,OnActionSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
An event which is triggered when an action is selected.
```

<a id="sym-513436"></a>

## SMovieGraphMembersTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 42 · prototype

```
void SMovieGraphMembersTabContent::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0514.md#sym-513402)

<a id="sym-513437"></a>

## SMovieGraphMembersTabContent::OnActionDragged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 45 · prototype

```
FReply SMovieGraphMembersTabContent::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0514.md#sym-513405)

Комментарий исходника

```
Handler for when an action in the action menu is dragged.
```

<a id="sym-513438"></a>

## SMovieGraphMembersTabContent::OnCategoryDragged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 48 · prototype

```
FReply SMovieGraphMembersTabContent::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0514.md#sym-513406)

Комментарий исходника

```
Handler for when a category in the action menu is dragged.
```

<a id="sym-513439"></a>

## SMovieGraphMembersTabContent::CreateActionWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 51 · prototype

```
TSharedRef<SWidget> SMovieGraphMembersTabContent::CreateActionWidget(FCreateWidgetForActionData * CreateWidgetForActionData) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513407)

Комментарий исходника

```
Creates the widget for an action within the action menu.
```

<a id="sym-513440"></a>

## SMovieGraphMembersTabContent::ClearSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 54 · prototype

```
void SMovieGraphMembersTabContent::ClearSelection() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513408)

Комментарий исходника

```
Resets the selected members in the UI.
```

<a id="sym-513441"></a>

## SMovieGraphMembersTabContent::DeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 57 · prototype

```
void SMovieGraphMembersTabContent::DeleteSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513409)

Комментарий исходника

```
Deletes the member(s) which are currently selected from the graph and the UI.
```

<a id="sym-513442"></a>

## SMovieGraphMembersTabContent::CanDeleteSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 60 · prototype

```
bool SMovieGraphMembersTabContent::CanDeleteSelectedMembers() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513410)

Комментарий исходника

```
Determines if all selected member(s) can be deleted.
```

<a id="sym-513443"></a>

## SMovieGraphMembersTabContent::DuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 63 · prototype

```
void SMovieGraphMembersTabContent::DuplicateSelectedMembers()
```

[Разбор связанной реализации](symbols-0514.md#sym-513411)

Комментарий исходника

```
Duplicates the member(s) which are currently selected in the UI.
```

<a id="sym-513444"></a>

## SMovieGraphMembersTabContent::CanDuplicateSelectedMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 66 · prototype

```
bool SMovieGraphMembersTabContent::CanDuplicateSelectedMembers() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513412)

Комментарий исходника

```
Determines if at least one selected member can be duplicated.
```

<a id="sym-513445"></a>

## SMovieGraphMembersTabContent::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 69 · prototype

```
void SMovieGraphMembersTabContent::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0514.md#sym-513413)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient Interface
```

<a id="sym-513446"></a>

## SMovieGraphMembersTabContent::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 70 · prototype

```
void SMovieGraphMembersTabContent::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0514.md#sym-513414)

<a id="sym-513447"></a>

## SMovieGraphMembersTabContent::CollectAllActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 89 · prototype

```
void SMovieGraphMembersTabContent::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0514.md#sym-513415)

<a id="sym-513448"></a>

## SMovieGraphMembersTabContent::CollectStaticSections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 90 · prototype

```
void SMovieGraphMembersTabContent::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

[Разбор связанной реализации](symbols-0514.md#sym-513418)

<a id="sym-513449"></a>

## SMovieGraphMembersTabContent::GetSectionTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 91 · prototype

```
FText SMovieGraphMembersTabContent::GetSectionTitle(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0514.md#sym-513419)

<a id="sym-513450"></a>

## SMovieGraphMembersTabContent::GetSectionWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 92 · prototype

```
TSharedRef<SWidget> SMovieGraphMembersTabContent::GetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

[Разбор связанной реализации](symbols-0514.md#sym-513420)

<a id="sym-513451"></a>

## SMovieGraphMembersTabContent::ActionMatchesName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 95 · prototype

```
bool SMovieGraphMembersTabContent::ActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513417)

Комментарий исходника

```
Returns true if the action matches the specified name, else false.
```

<a id="sym-513452"></a>

## SMovieGraphMembersTabContent::OnContextMenuOpening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 98 · prototype

```
TSharedPtr<SWidget> SMovieGraphMembersTabContent::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0514.md#sym-513421)

Комментарий исходника

```
Handler which deals with populating the context menu.
```

<a id="sym-513453"></a>

## SMovieGraphMembersTabContent::OnAddButtonClickedOnSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 101 · prototype

```
FReply SMovieGraphMembersTabContent::OnAddButtonClickedOnSection(const int32 InSectionID)
```

[Разбор связанной реализации](symbols-0514.md#sym-513422)

Комментарий исходника

```
Handler which deals with clicking the add button for an action section.
```

<a id="sym-513454"></a>

## SMovieGraphMembersTabContent::RefreshMemberActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 104 · prototype

```
void SMovieGraphMembersTabContent::RefreshMemberActions(class UMovieGraphMember * UpdatedMember=nullptr)
```

[Разбор связанной реализации](symbols-0514.md#sym-513423)

Комментарий исходника

```
Refresh/regenerate the action menu when the given member is updated.
```

<a id="sym-513455"></a>

## FMovieGraphDragAction_Variable::DRAG_DROP_OPERATOR_TYPE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 127 · prototype

```
FMovieGraphDragAction_Variable::DRAG_DROP_OPERATOR_TYPE(FMovieGraphDragAction_Variable,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-513456"></a>

## FMovieGraphDragAction_Variable::HoverTargetChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 132 · prototype

```
void FMovieGraphDragAction_Variable::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0514.md#sym-513425)

<a id="sym-513457"></a>

## FMovieGraphDragAction_Variable::DroppedOnAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 133 · prototype

```
FReply FMovieGraphDragAction_Variable::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

[Разбор связанной реализации](symbols-0514.md#sym-513426)

<a id="sym-513458"></a>

## FMovieGraphDragAction_Variable::DroppedOnCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 134 · prototype

```
FReply FMovieGraphDragAction_Variable::DroppedOnCategory(FText Category)
```

[Разбор связанной реализации](symbols-0514.md#sym-513427)

<a id="sym-513459"></a>

## FMovieGraphDragAction_Variable::DroppedOnPanel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 135 · prototype

```
FReply FMovieGraphDragAction_Variable::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

[Разбор связанной реализации](symbols-0514.md#sym-513428)

<a id="sym-513460"></a>

## FMovieGraphDragAction_Variable::GetDefaultStatusSymbol

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 139 · prototype

```
void FMovieGraphDragAction_Variable::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-513461"></a>

## FMovieGraphDragAction_Category::DRAG_DROP_OPERATOR_TYPE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 151 · prototype

```
FMovieGraphDragAction_Category::DRAG_DROP_OPERATOR_TYPE(FMovieGraphDragAction_Category,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-513462"></a>

## FMovieGraphDragAction_Category::HoverTargetChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 155 · prototype

```
void FMovieGraphDragAction_Category::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0514.md#sym-513431)

<a id="sym-513463"></a>

## FMovieGraphDragAction_Category::DroppedOnCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/SMovieGraphMembersTabContent.h, строка 156 · prototype

```
FReply FMovieGraphDragAction_Category::DroppedOnCategory(FText Category)
```

[Разбор связанной реализации](symbols-0514.md#sym-513432)

<a id="sym-513464"></a>

## UMoviePipelineAssetEditor::CreateToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.cpp, строка 8 · function

```
TSharedPtr<FBaseAssetToolkit> UMoviePipelineAssetEditor::CreateToolkit()
```

AST · строки 8–11

```
10 Возвращает MakeShared<FMoviePipelineConfigAssetEditor>(this)
```

<a id="sym-513465"></a>

## UMoviePipelineAssetEditor::GetObjectsToEdit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.cpp, строка 13 · function

```
void UMoviePipelineAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

Передаёт управление InObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает InObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-513466"></a>

## UMoviePipelineAssetEditor::SetObjectToEdit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.cpp, строка 18 · function

```
void UMoviePipelineAssetEditor::SetObjectToEdit(UObject * InObject)
```

Выполняет присваивание ObjectToEdit из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в ObjectToEdit значение InObject
```

<a id="sym-513467"></a>

## UMoviePipelineAssetEditor::CreateToolkit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.h, строка 16 · prototype

```
TSharedPtr<FBaseAssetToolkit> UMoviePipelineAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0514.md#sym-513464)

<a id="sym-513468"></a>

## UMoviePipelineAssetEditor::GetObjectsToEdit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.h, строка 17 · prototype

```
void UMoviePipelineAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0514.md#sym-513465)

<a id="sym-513469"></a>

## UMoviePipelineAssetEditor::SetObjectToEdit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineAssetEditor.h, строка 19 · prototype

```
void UMoviePipelineAssetEditor::SetObjectToEdit(UObject * InObject)
```

[Разбор связанной реализации](symbols-0514.md#sym-513466)

<a id="sym-513470"></a>

## FMoviePipelineCommands::FMoviePipelineCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineCommands.cpp, строка 8 · function

```
FMoviePipelineCommands::FMoviePipelineCommands()
```

AST · строки 8–11

```
9 Инициализирует — : TCommands<FMoviePipelineCommands>("MovieRenderPipeline", LOCTEXT("MoviePipelineCommandsLabel", "Movie Pipeline"), NAME_None, FMovieRenderPipelineStyle::StyleName)
10 Пустое тело функции.
```

<a id="sym-513471"></a>

## FMoviePipelineCommands::RegisterCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineCommands.cpp, строка 13 · function

```
void FMoviePipelineCommands::RegisterCommands()
```

AST · строки 13–20

```
15 Вызывает UI_COMMAND(ResetStatus, "ResetStatus", "Reset Status", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::R))
18 Вызывает UI_COMMAND(ZoomToWindow, "Zoom to Graph Extents", "Fit the current view to the entire graph", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ZoomToSelection, "Zoom to Selection", "Fit the current view to the selection", EUserInterfaceActionType::Button, FInputChord(EKeys::Home))
```

<a id="sym-513472"></a>

## FMoviePipelineCommands::FMoviePipelineCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineCommands.h, строка 11 · prototype

```
FMoviePipelineCommands::FMoviePipelineCommands()
```

[Разбор связанной реализации](symbols-0514.md#sym-513470)

<a id="sym-513473"></a>

## FMoviePipelineCommands::RegisterCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineCommands.h, строка 20 · prototype

```
void FMoviePipelineCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0514.md#sym-513471)

Комментарий исходника

```
Initialize commands
```

<a id="sym-513474"></a>

## FMoviePipelineConfigAssetEditor::FMoviePipelineConfigAssetEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.cpp, строка 20 · function

```
FMoviePipelineConfigAssetEditor::FMoviePipelineConfigAssetEditor(UAssetEditor * InOwningAssetEditor)
```

AST · строки 20–39

```
21 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
23 Записывает в LayoutAppendix значение TEXT("MoviePipelineConfigAssetEditor")
24 Объявляет — FString LayoutString = TEXT("Standalone_Test_Layout_") + LayoutAppendix;
27 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName(LayoutString)) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.f) ->SetHideTabWell(true) ->AddTab(ContentTabId, ETabState::OpenedTab) ) )
```

<a id="sym-513475"></a>

## FMoviePipelineConfigAssetEditor::RegisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.cpp, строка 41 · function

```
void FMoviePipelineConfigAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 41–50

```
43 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_PipelineAssetEditor", "Movie Pipeline Asset Editor"))
45 Вызывает FBaseAssetToolkit::RegisterTabSpawners(InTabManager)
47 Вызывает InTabManager->RegisterTabSpawner(ContentTabId, FOnSpawnTab::CreateSP(this, &FMoviePipelineConfigAssetEditor::SpawnTab_ConfigEditor)) .SetDisplayName(LOCTEXT("ConfigTab", "Config")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-513476"></a>

## FMoviePipelineConfigAssetEditor::UnregisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.cpp, строка 52 · function

```
void FMoviePipelineConfigAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами ContentTabId. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает InTabManager->UnregisterTabSpawner(ContentTabId)
```

<a id="sym-513477"></a>

## FMoviePipelineConfigAssetEditor::SpawnTab_ConfigEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.cpp, строка 57 · function

```
TSharedRef<SDockTab> FMoviePipelineConfigAssetEditor::SpawnTab_ConfigEditor(const FSpawnTabArgs & Args)
```

AST · строки 57–137

```
59 Объявляет — UMoviePipelineConfigBase* Config = Cast<UMoviePipelineConfigBase>(GetEditingObject());
61 Записывает в ConfigEditorPanel значение SNew(SMoviePipelineConfigPanel, Config->GetClass()) .Job(nullptr) .Shot(nullptr) .BasePreset(nullptr) .BaseConfig(nullptr) .AssetToEdit(Config)
70 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
71 Объявляет — FName ParentName;
72 Объявляет — FName ToolMenuToolbarName = GetToolMenuToolbarName(ParentName);
75 Объявляет — UToolMenu* ToolbarBuilder = ToolMenus->RegisterMenu(ToolMenuToolbarName, ParentName, EMultiBoxType::ToolBar);
77 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
79 Объявляет — FToolMenuSection& Section = ToolbarBuilder->AddSection("Settings", TAttribute<FText>(), InsertAfterAssetSection);
80 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(FName("Settings"), ConfigEditorPanel->MakeSettingsWidget(), LOCTEXT("AddSettings_Label", "Settings")))
87 Объявляет — const FSlateBrush* BackgroundBrush = &FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window").ChildBackgroundBrush;
89 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(BackgroundBrush) ] + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ ConfigEditorPanel.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) .ColorAndOpacity(FLinearColor::Yellow) ] +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("PipelineLimitedEditing", "Editing capabilities are limited in the asset editor. Edit this preset through the Movie Render Queue UI for full editing capabilities (validation, format texts, etc.)")) ] ] ] ] ];
136 Возвращает NewDockTab
```

<a id="sym-513478"></a>

## FMoviePipelineConfigAssetEditor::GetToolkitFName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.cpp, строка 139 · function

```
FName FMoviePipelineConfigAssetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MoviePipelineConfigAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FName("MoviePipelineConfigAssetEditor")
```

<a id="sym-513479"></a>

## FMoviePipelineConfigAssetEditor::FMoviePipelineConfigAssetEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 15 · prototype

```
FMoviePipelineConfigAssetEditor::FMoviePipelineConfigAssetEditor(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0514.md#sym-513474)

<a id="sym-513480"></a>

## FMoviePipelineConfigAssetEditor::~FMoviePipelineConfigAssetEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 16 · prototype

```
FMoviePipelineConfigAssetEditor::~FMoviePipelineConfigAssetEditor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513481"></a>

## FMoviePipelineConfigAssetEditor::RegisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 19 · prototype

```
void FMoviePipelineConfigAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0514.md#sym-513475)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-513482"></a>

## FMoviePipelineConfigAssetEditor::UnregisterTabSpawners

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 20 · prototype

```
void FMoviePipelineConfigAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0514.md#sym-513476)

<a id="sym-513483"></a>

## FMoviePipelineConfigAssetEditor::GetToolkitFName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 21 · prototype

```
FName FMoviePipelineConfigAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513478)

<a id="sym-513484"></a>

## FMoviePipelineConfigAssetEditor::SpawnTab_ConfigEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigAssetEditor.h, строка 24 · prototype

```
TSharedRef<SDockTab> FMoviePipelineConfigAssetEditor::SpawnTab_ConfigEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0514.md#sym-513477)

<a id="sym-513485"></a>

## UMoviePipelinePrimaryConfigFactory::UMoviePipelinePrimaryConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 10 · function

```
UMoviePipelinePrimaryConfigFactory::UMoviePipelinePrimaryConfigFactory()
```

AST · строки 10–15

```
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение false
14 Записывает в SupportedClass значение UMoviePipelinePrimaryConfig::StaticClass()
```

<a id="sym-513486"></a>

## UMoviePipelinePrimaryConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 17 · function

```
UObject * UMoviePipelinePrimaryConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–20

```
19 Возвращает NewObject<UMoviePipelinePrimaryConfig>(InParent, Class, Name, Flags)
```

<a id="sym-513487"></a>

## UMoviePipelinePrimaryConfigFactory::GetMenuCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 22 · function

```
uint32 UMoviePipelinePrimaryConfigFactory::GetMenuCategories() const
```

AST · строки 22–25

```
24 Возвращает EAssetTypeCategories::Type::None
```

<a id="sym-513488"></a>

## UMoviePipelineShotConfigFactory::UMoviePipelineShotConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 27 · function

```
UMoviePipelineShotConfigFactory::UMoviePipelineShotConfigFactory()
```

AST · строки 27–32

```
29 Записывает в bCreateNew значение true
30 Записывает в bEditAfterNew значение false
31 Записывает в SupportedClass значение UMoviePipelineShotConfig::StaticClass()
```

<a id="sym-513489"></a>

## UMoviePipelineShotConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 34 · function

```
UObject * UMoviePipelineShotConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 34–37

```
36 Возвращает NewObject<UMoviePipelineShotConfig>(InParent, Class, Name, Flags)
```

<a id="sym-513490"></a>

## UMoviePipelineShotConfigFactory::GetMenuCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineConfigFactory.cpp, строка 39 · function

```
uint32 UMoviePipelineShotConfigFactory::GetMenuCategories() const
```

AST · строки 39–42

```
41 Возвращает EAssetTypeCategories::Type::None
```

<a id="sym-513491"></a>

## UMoviePipelineEditorBlueprintLibrary::ExportConfigToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 41 · function

```
bool UMoviePipelineEditorBlueprintLibrary::ExportConfigToAsset(const UMoviePipelinePrimaryConfig * InConfig,const FString & InPackagePath,const FString & InFileName,const bool bInSaveAsset,UMoviePipelinePrimaryConfig * & OutAsset,FText & OutErrorReason)
```

AST · строки 41–79

```
43 Если (!InConfig)
45   Записывает в OutErrorReason значение LOCTEXT("CantExportNullConfigToPackage", "Can't export a null configuration to a package.")
46   Возвращает false
49 Объявляет — FString FixedAssetName = ObjectTools::SanitizeObjectName(InFileName);
50 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(InPackagePath) + TEXT("/") + FixedAssetName;
52 Если (!FPackageName::IsValidLongPackageName(NewPackageName, false, &OutErrorReason))
54   Возвращает false
57 Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
58 Вызывает NewPackage->MarkAsFullyLoaded()
59 Вызывает NewPackage->AddToRoot()
62 Объявляет — UMoviePipelinePrimaryConfig* NewConfig = Cast<UMoviePipelinePrimaryConfig>(StaticDuplicateObject(InConfig, NewPackage, FName(*InFileName), RF_NoFlags));
63 Вызывает NewConfig->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
64 Вызывает NewConfig->MarkPackageDirty()
67 Вызывает FAssetRegistryModule::AssetCreated(NewConfig)
70 Если (bInSaveAsset)
72   Объявляет — TArray<UPackage*> Packages;
73   Вызывает Packages.Add(NewConfig->GetOutermost())
75   Возвращает UEditorLoadingAndSavingUtils::SavePackages(Packages, true)
78 Возвращает true
```

<a id="sym-513492"></a>

## UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 81 · function

```
bool UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender(const TArray<UMoviePipelineExecutorJob * > & InJobs)
```

AST · строки 81–92

```
83 Перебор — for (const UMoviePipelineExecutorJob* Job : InJobs)
85   Объявляет — FString PackageName = Job->Map.GetLongPackageName();
86   Если (!FPackageName::IsValidLongPackageName(PackageName))
88     Возвращает false
91 Возвращает true
```

<a id="sym-513493"></a>

## UMoviePipelineEditorBlueprintLibrary::WarnUserOfUnsavedMap

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 94 · function

```
void UMoviePipelineEditorBlueprintLibrary::WarnUserOfUnsavedMap()
```

AST · строки 94–98

```
96 Объявляет — FText FailureReason = LOCTEXT("UnsavedMapFailureDialog", "One or more jobs in the queue have an unsaved map as their target map. These unsaved maps cannot be loaded by an external process, and the render has been aborted.");
97 Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureReason)
```

<a id="sym-513494"></a>

## UMoviePipelineEditorBlueprintLibrary::SaveQueueToManifestFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 100 · function

```
UMoviePipelineQueue * UMoviePipelineEditorBlueprintLibrary::SaveQueueToManifestFile(UMoviePipelineQueue * InPipelineQueue,FString & OutManifestFilePath)
```

AST · строки 100–149

```
102 Объявляет — FString InFileName = TEXT("QueueManifest");
103 Объявляет — FString InPackagePath = TEXT("/Engine/MovieRenderPipeline/Editor/Transient");
105 Объявляет — FString FixedAssetName = ObjectTools::SanitizeObjectName(InFileName);
106 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(InPackagePath) + TEXT("/") + FixedAssetName;
110 Если (UPackage* OldPackage = FindObject<UPackage>(nullptr, *NewPackageName))
112   Объявляет — FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), UPackage::StaticClass(), "DEAD_NewProcessExecutor_SerializedPackage");
113   Вызывает OldPackage->Rename(*UniqueName.ToString())
114   Вызывает OldPackage->SetFlags(RF_Transient)
117 Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
120 Объявляет — UMoviePipelineQueue* DuplicatedQueue = CastChecked<UMoviePipelineQueue>(StaticDuplicateObject(InPipelineQueue, NewPackage));
121 Вызывает DuplicatedQueue->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
124 Объявляет — FString ManifestFileName = TEXT("MovieRenderPipeline/QueueManifest") + FPackageName::GetTextAssetPackageExtension();
125 Записывает в OutManifestFilePath значение FPaths::ProjectSavedDir() / ManifestFileName
128 Вызывает LoadPackage(NewPackage, *NewPackageName, LOAD_None)
131 Объявляет — UEditorLoadingSavingSettings* SaveSettings = GetMutableDefault<UEditorLoadingSavingSettings>();
132 Объявляет — uint32 bSCCAutoAddNewFiles = SaveSettings->bSCCAutoAddNewFiles;
133 Записывает в SaveSettings->bSCCAutoAddNewFiles значение 0
134 Объявляет — bool bSuccess = SavePackageHelper(NewPackage, *OutManifestFilePath);
135 Записывает в SaveSettings->bSCCAutoAddNewFiles значение bSCCAutoAddNewFiles
137 Если (!bSuccess)
139   Возвращает nullptr
143 Вызывает NewPackage->SetFlags(RF_Transient)
144 Вызывает NewPackage->ClearFlags(RF_Standalone)
145 Вызывает DuplicatedQueue->SetFlags(RF_Transient)
146 Вызывает DuplicatedQueue->ClearFlags(RF_Public | RF_Transactional | RF_Standalone)
148 Возвращает DuplicatedQueue
```

<a id="sym-513495"></a>

## UMoviePipelineEditorBlueprintLibrary::ConvertManifestFileToString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 151 · function

```
FString UMoviePipelineEditorBlueprintLibrary::ConvertManifestFileToString(const FString & InManifestFilePath)
```

AST · строки 151–158

```
154 Объявляет — FString OutString;
155 Вызывает FFileHelper::LoadFileToString(OutString, *InManifestFilePath)
157 Возвращает OutString
```

<a id="sym-513496"></a>

## UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 160 · function

```
UMoviePipelineExecutorJob * UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence(UMoviePipelineQueue * InPipelineQueue,const ULevelSequence * InSequence)
```

AST · строки 160–203

```
162 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
164 Вызывает InPipelineQueue->Modify()
166 Объявляет — UMoviePipelineExecutorJob* NewJob = InPipelineQueue->AllocateNewJob(ProjectSettings->DefaultExecutorJob.TryLoadClass<UMoviePipelineExecutorJob>());
167 Если (!ensureAlwaysMsgf(NewJob, TEXT("Failed to allocate new job! Check the DefaultExecutorJob is not null in Project Settings!")))
169   Возвращает nullptr
172 Вызывает NewJob->Modify()
174 Объявляет — TArray<FString> AssociatedMaps = FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(InSequence);
175 Объявляет — FSoftObjectPath CurrentWorld;
177 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
180 Если (EditorWorld && (!EditorWorld->GetOutermost()->GetPathName().StartsWith(TEXT("/Temp/Untitled")) || AssociatedMaps.Num() == 0))
182   Записывает в CurrentWorld значение FSoftObjectPath(EditorWorld)
184 Иначе
184   Если (AssociatedMaps.Num() > 0)
189     Объявляет — FString MapPackage = AssociatedMaps[0];
190     Записывает в MapPackage значение FString::Printf(TEXT("%s.%s"), *MapPackage, *FPackageName::GetShortName(MapPackage))
192     Записывает в CurrentWorld значение FSoftObjectPath(MapPackage)
197 Объявляет — FSoftObjectPath Sequence(InSequence);
198 Записывает в NewJob->Map значение CurrentWorld
199 Вызывает NewJob->SetSequence(Sequence)
200 Записывает в NewJob->JobName значение NewJob->Sequence.GetAssetName()
202 Возвращает NewJob
```

<a id="sym-513497"></a>

## UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 205 · function

```
void UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob(UMoviePipelineExecutorJob * InJob)
```

AST · строки 205–235

```
207 Если (!InJob)
209   Завершает вызов без значения
212 Объявляет — const UMovieRenderGraphEditorSettings* EditorSettings = GetDefault<UMovieRenderGraphEditorSettings>();
213 Выбор ветви — switch (EditorSettings->DefaultConfigType)
215   Ветка EMoviePipelineDefaultConfigType::Basic
216     Вызывает InJob->SetupBasicConfiguration()
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EMoviePipelineDefaultConfigType::MovieRenderGraph
219     Вызывает AssignDefaultGraphPresetToJob(InJob, /*bCreateTransaction=*/false)
220     Выходит из ближайшего цикла или switch — break;
221   Ветка EMoviePipelineDefaultConfigType::LegacyPreset
223     Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
224     Если (ProjectSettings->LastPresetOrigin.IsValid())
226       Вызывает InJob->SetPresetOrigin(ProjectSettings->LastPresetOrigin.Get())
228     Вызывает EnsureJobHasDefaultSettings(InJob)
229     Выходит из ближайшего цикла или switch — break;
231   Ветка default
232     Вызывает checkNoEntry()
233     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-513498"></a>

## UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 237 · function

```
void UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob(UMoviePipelineExecutorJob * InJob,const bool bCreateTransaction)
```

AST · строки 237–266

```
239 Если (!InJob)
241   Завершает вызов без значения
244 Объявляет — TOptional<FScopedTransaction> Transaction;
245 Если (bCreateTransaction)
247   Вызывает Transaction.Emplace(LOCTEXT("SetJobGraphConfig_Transaction", "Set Graph Config on Job"))
249 Вызывает InJob->Modify()
251 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
252 Объявляет — const TSoftObjectPtr<UMovieGraphConfig> ProjectDefaultGraph = ProjectSettings->DefaultGraph;
253 Если (const UMovieGraphConfig* DefaultGraph = ProjectDefaultGraph.LoadSynchronous())
255   Вызывает InJob->SetGraphPreset(DefaultGraph)
257 Иначе
259   Объявляет — FNotificationInfo Info(LOCTEXT("UpdateJobGraphConfig_InvalidGraphNotification", "Unable to Set Graph Config on Job"));
260   Записывает в Info.SubText значение LOCTEXT("UpdateJobGraphConfig_InvalidGraphNotificationSubtext", "The Graph Asset specified in Project Settings (Movie Render Pipeline > Default Graph) could not be loaded.")
261   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Warning"))
262   Записывает в Info.ExpireDuration значение 5.0f
264   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-513499"></a>

## UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 268 · function

```
void UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(UMoviePipelineExecutorJob * NewJob,bool bForce)
```

AST · строки 268–307

```
270 Если (!NewJob || !NewJob->GetConfiguration())
272   Завершает вызов без значения
279 Если (!bForce && NewJob->HasInitializedLegacyDefaults())
281   Завершает вызов без значения
284 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
285 Перебор — for (FSoftClassPath SettingClassPath : ProjectSettings->DefaultClasses)
287   Объявляет — TSubclassOf<UMoviePipelineSetting> SettingClass = SettingClassPath.TryLoadClass<UMoviePipelineSetting>();
288   Если (!SettingClass)
290     Переходит к следующей итерации — continue;
293   Если (SettingClass->HasAnyClassFlags(CLASS_Abstract))
295     Переходит к следующей итерации — continue;
298   Объявляет — const bool bIncludeDisabledSettings = true;
299   Объявляет — UMoviePipelineSetting* ExistingSetting = NewJob->GetConfiguration()->FindSettingByClass(SettingClass, bIncludeDisabledSettings);
300   Если (!ExistingSetting)
302     Вызывает NewJob->GetConfiguration()->FindOrAddSettingByClass(SettingClass)
306 Вызывает NewJob->MarkLegacyPresetDefaultsAsInitialized()
```

<a id="sym-513500"></a>

## UMoviePipelineEditorBlueprintLibrary::GetDisplayOutputPathFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 309 · function

```
bool UMoviePipelineEditorBlueprintLibrary::GetDisplayOutputPathFromJob(UMoviePipelineExecutorJob * InJob,FString & OutOutputPath)
```

AST · строки 309–335

```
311 Если (ensureMsgf(InJob, TEXT("%hs: Could not get format string because provided UMoviePipelineExecutorJob was invalid."), __FUNCTION__))
313   Если (InJob->IsUsingGraphConfiguration())
315     Если (InJob->GetGraphPreset())
317       Объявляет — FString OutputDirectory;
318       Вызывает InJob->GetGraphPreset()->GetOutputDirectory(OutputDirectory)
319       Записывает в OutOutputPath значение OutputDirectory
320       Возвращает true
324   Если (InJob->GetConfiguration())
326     Объявляет — const UMoviePipelineOutputSetting* OutputSetting = InJob->GetConfiguration()->FindSetting<UMoviePipelineOutputSetting>();
327     Вызывает check(OutputSetting)
329     Записывает в OutOutputPath значение OutputSetting->OutputDirectory.Path
330     Возвращает true
334 Возвращает false
```

<a id="sym-513501"></a>

## UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 337 · function

```
FString UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob(UMoviePipelineExecutorJob * InJob)
```

AST · строки 337–341

```
339 Объявляет — FText DiscardedError;
340 Возвращает TryResolveOutputDirectoryFromJob(InJob, DiscardedError)
```

<a id="sym-513502"></a>

## UMoviePipelineEditorBlueprintLibrary::TryResolveOutputDirectoryFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 343 · function

```
FString UMoviePipelineEditorBlueprintLibrary::TryResolveOutputDirectoryFromJob(UMoviePipelineExecutorJob * InJob,FText & OutError)
```

AST · строки 343–461

```
345 Записывает в OutError значение FText::GetEmpty()
347 Если (!InJob)
349   Записывает в OutError значение LOCTEXT("ResolveOutputDir_NullJob", "No job was provided.")
350   Возвращает FString()
353 Объявляет — UMovieGraphEvaluatedConfig* EvaluatedGraph = nullptr;
354 Объявляет — FString FormatString;
360 Если (InJob->IsUsingGraphConfiguration())
362   Объявляет — UMovieGraphConfig* GraphPreset = InJob->GetGraphPreset();
363   Если (!GraphPreset)
365     Записывает в OutError значение LOCTEXT("ResolveOutputDir_MissingGraphPreset", "The job is set to use a Movie Render Graph but no graph asset is assigned.")
366     Возвращает FString()
369   Объявляет — FString OutTraversalError;
370   Объявляет — FMovieGraphTraversalContext TraversalContext;
371   Записывает в TraversalContext.Job значение InJob
373   Записывает в EvaluatedGraph значение GraphPreset->CreateFlattenedGraph(TraversalContext, OutTraversalError)
374   Если (!EvaluatedGraph)
377     Записывает в OutError значение FText::Format(LOCTEXT("ResolveOutputDir_TraversalFailed", "Could not evaluate the Movie Render Graph for this job: {0}"), FText::FromString(OutTraversalError))
379     Возвращает FString()
382   Объявляет — constexpr bool bIncludeCDOs = true;
383   Объявляет — constexpr bool bExactMatch = true;
384   Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSettings = EvaluatedGraph->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
385   Если (!OutputSettings)
387     Записывает в OutError значение LOCTEXT("ResolveOutputDir_MissingOutputSettings", "Could not find the Global Output Settings node in the evaluated graph.")
388     Возвращает FString()
390   Записывает в FormatString значение OutputSettings->OutputDirectory.Path
392 Иначе
394   Вызывает GetDisplayOutputPathFromJob(InJob, FormatString)
397 Объявляет — FString OutResolvedPath;
399 Вызывает FPaths::NormalizeFilename(FormatString)
401 Если (InJob->IsUsingGraphConfiguration())
403   Объявляет — const bool bGetNextVersion = false;
404   Объявляет — FMovieGraphFilenameResolveParams Params;
405   Записывает в Params.Job значение InJob
406   Записывает в Params.InitializationTime значение FDateTime::UtcNow()
407   Записывает в Params.InitializationTimeOffset значение FDateTime::Now() - FDateTime::UtcNow()
408   Записывает в Params.Version значение UMovieGraphBlueprintLibrary::ResolveVersionNumber(Params, bGetNextVersion)
409   Записывает в Params.RenderDataIdentifier.RootBranchName значение UMovieGraphNode::GlobalsPinName
410   Записывает в Params.EvaluatedConfig значение EvaluatedGraph
412   Объявляет — FMovieGraphResolveArgs Dummy;
413   Записывает в OutResolvedPath значение UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FormatString, Params, Dummy)
415 Иначе
419   Объявляет — static const FString DummyTag = TEXT("{dontresolvethis}");
420   Объявляет — const bool bGetNextVersion = false;
421   Объявляет — FMoviePipelineFilenameResolveParams Params;
422   Записывает в Params.Job значение InJob
423   Записывает в Params.ShotNameOverride значение DummyTag
424   Записывает в Params.CameraNameOverride значение DummyTag
425   Записывает в Params.InitializationTime значение FDateTime::UtcNow()
426   Записывает в Params.InitializationTimeOffset значение FDateTime::Now() - FDateTime::UtcNow()
427   Записывает в Params.InitializationVersion значение UMoviePipelineBlueprintLibrary::ResolveVersionNumber(Params, bGetNextVersion)
429   Объявляет — FMoviePipelineFormatArgs Dummy;
430   Вызывает UMoviePipelineBlueprintLibrary::ResolveFilenameFormatArguments(FormatString, Params, OutResolvedPath, Dummy)
434 Объявляет — FString Extension = FPaths::GetExtension(OutResolvedPath);
435 Если (Extension.Len() > 0 && OutResolvedPath.EndsWith(Extension))
437   Вызывает OutResolvedPath.RemoveFromEnd(Extension)
440 Если (FPaths::IsRelative(OutResolvedPath))
442   Записывает в OutResolvedPath значение FPaths::ConvertRelativePathToFull(OutResolvedPath)
447 Объявляет — int32 FormatStringToken;
448 Если (OutResolvedPath.FindChar(TEXT('{'), FormatStringToken))
453   Объявляет — int32 LastSlashIndex = OutResolvedPath.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, FormatStringToken);
454   Если (LastSlashIndex != INDEX_NONE)
456     Вызывает OutResolvedPath.LeftInline(LastSlashIndex + 1)
460 Возвращает OutResolvedPath
```

<a id="sym-513503"></a>

## UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineEditorBlueprintLibrary.cpp, строка 463 · function

```
bool UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig(UMoviePipelineExecutorJob * InJob)
```

AST · строки 463–562

```
465 Если (!InJob || !InJob->IsUsingBasicConfiguration())
467   Возвращает false
470 Объявляет — UMoviePipelineBasicConfig* BasicConfig = InJob->GetBasicConfig();
471 Если (!BasicConfig)
473   Возвращает false
476 Объявляет — UMovieGraphConfig* GeneratedGraph = UMoviePipelineBasicConfig::GenerateGraph(BasicConfig, GetTransientPackage());
477 Если (!GeneratedGraph)
479   Возвращает false
483 Объявляет — FSaveAssetDialogConfig SaveDialogConfig;
484 Записывает в SaveDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAsGraph_DialogTitle", "Save As Movie Render Graph Config")
485 Записывает в SaveDialogConfig.DefaultPath значение TEXT("/Game/")
486 Записывает в SaveDialogConfig.DefaultAssetName значение TEXT("NewMovieRenderGraphConfig")
487 Вызывает SaveDialogConfig.AssetClassNames.Add(UMovieGraphConfig::StaticClass()->GetClassPathName())
488 Записывает в SaveDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
490 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
491 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveDialogConfig);
492 Если (SaveObjectPath.IsEmpty())
494   Возвращает false
498 Объявляет — const FString NewPackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
499 Объявляет — const FString NewAssetName = FPaths::GetBaseFilename(NewPackageName);
501 Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
502 Объявляет — const TArray<UPackage*> PackagesToSave = { NewPackage };
507 Если (!UPackageTools::HandleFullyLoadingPackages( PackagesToSave, LOCTEXT("SaveAsGraph_FullyLoadOperation", "Save Movie Render Graph Config")))
510   Возвращает false
516 Если (const UObject* ExistingObject = FindObject<UObject>(NewPackage, *NewAssetName))
518   Если (!ExistingObject->GetClass()->IsChildOf(GeneratedGraph->GetClass()))
520     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("SaveAsGraph_IncompatibleExistingObject", "Cannot save the Movie Render Graph config to '{0}' because an object of type '{1}' already exists there. Choose a different name or location."), FText::FromString(SaveObjectPath), FText::FromName(ExistingObject->GetClass()->GetFName())))
525     Возвращает false
534 Если (GeneratedGraph->PipelineEdGraph)
536   Вызывает GeneratedGraph->PipelineEdGraph->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
537   Записывает в GeneratedGraph->PipelineEdGraph значение nullptr
540 Объявляет — UMovieGraphConfig* SavedGraph = Cast<UMovieGraphConfig>( StaticDuplicateObject(GeneratedGraph, NewPackage, FName(*NewAssetName)));
542 Если (!SavedGraph)
544   Возвращает false
546 Вызывает SavedGraph->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
547 Вызывает SavedGraph->MarkPackageDirty()
549 Если (!UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true))
551   Возвращает false
554 Вызывает FAssetRegistryModule::AssetCreated(SavedGraph)
557 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveBasicAsGraph_Transaction", "Save Basic Config as Graph Config"));
558 Вызывает InJob->Modify()
559 Вызывает InJob->SetGraphPreset(SavedGraph)
561 Возвращает true
```

<a id="sym-513504"></a>

## AMoviePipelineFunctionalTestBase::AMoviePipelineFunctionalTestBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 27 · function

```
AMoviePipelineFunctionalTestBase::AMoviePipelineFunctionalTestBase()
```

AST · строки 27–31

```
29 Записывает в ImageToleranceLevel значение EImageTolerancePreset::IgnoreLess
30 Записывает в bPerformDiff значение true
```

<a id="sym-513505"></a>

## AMoviePipelineFunctionalTestBase::PrepareTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 34 · function

```
void AMoviePipelineFunctionalTestBase::PrepareTest()
```

AST · строки 34–50

```
36 Если (!QueuePreset)
38   Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("No Queue Preset asset specified, nothing to test!"))
41 Если (QueuePreset->GetJobs().Num() == 0)
43   Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("Queue Preset has no jobs, nothing to test!"))
46 Если (QueuePreset->GetJobs().Num() > 1)
48   Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("Only one job per queue currently supported!"))
```

<a id="sym-513506"></a>

## AMoviePipelineFunctionalTestBase::IsReady_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 52 · function

```
bool AMoviePipelineFunctionalTestBase::IsReady_Implementation()
```

Возвращает результат Super::IsReady_Implementation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Super::IsReady_Implementation()
```

<a id="sym-513507"></a>

## AMoviePipelineFunctionalTestBase::StartTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 57 · function

```
void AMoviePipelineFunctionalTestBase::StartTest()
```

AST · строки 57–91

```
59 Записывает в ActiveQueue значение NewObject<UMoviePipelineQueue>(GetWorld())
60 Вызывает ActiveQueue->CopyFrom(QueuePreset)
63 Объявляет — UMoviePipelineExecutorJob* Job = ActiveQueue->GetJobs()[0];
68 Если (Job->IsUsingGraphConfiguration())
70   Записывает в ActiveMoviePipeline значение NewObject<UMovieGraphPipeline>(GetWorld())
72 Иначе
74   Записывает в ActiveMoviePipeline значение NewObject<UMoviePipeline>(GetWorld())
77 Вызывает ActiveMoviePipeline->OnMoviePipelineWorkFinished().AddUObject(this, &AMoviePipelineFunctionalTestBase::OnMoviePipelineFinished)
78 Вызывает ActiveMoviePipeline->OnMoviePipelineShotWorkFinished().AddUObject(this, &AMoviePipelineFunctionalTestBase::OnJobShotFinished)
82 Если (UMoviePipeline* PipelineAsLegacy = Cast<UMoviePipeline>(ActiveMoviePipeline))
84   Вызывает Job->GetConfiguration()->InitializeTransientSettings()
85   Вызывает PipelineAsLegacy->Initialize(Job)
87 Иначе
87   Если (UMovieGraphPipeline* PipelineAsGraph = Cast<UMovieGraphPipeline>(ActiveMoviePipeline))
89     Вызывает PipelineAsGraph->Initialize(Job, FMovieGraphInitConfig())
```

<a id="sym-513508"></a>

## AMoviePipelineFunctionalTestBase::OnJobShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 93 · function

```
void AMoviePipelineFunctionalTestBase::OnJobShotFinished(FMoviePipelineOutputData InOutputData)
```

AST · строки 93–99

```
95 Если (ActiveMoviePipeline)
97   Вызывает ActiveMoviePipeline->OnMoviePipelineShotWorkFinished().RemoveAll(this)
```

<a id="sym-513509"></a>

## AMoviePipelineFunctionalTestBase::OnMoviePipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 101 · function

```
void AMoviePipelineFunctionalTestBase::OnMoviePipelineFinished(FMoviePipelineOutputData InOutputData)
```

AST · строки 101–116

```
103 Если (ActiveMoviePipeline)
105   Вызывает ActiveMoviePipeline->OnMoviePipelineWorkFinished().RemoveAll(this)
108 Если (!InOutputData.bSuccess)
110   Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("MoviePipeline encountered an internal error. See log for details."))
112 Иначе
114   Вызывает CompareRenderOutputToGroundTruth(InOutputData)
```

<a id="sym-513510"></a>

## SaveOutputToGroundTruth

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 118 · function

```
bool SaveOutputToGroundTruth(const FString & GroundTruthDirectory,FMoviePipelineOutputData OutputData)
```

AST · строки 118–194

```
120 Объявляет — FString GroundTruthFilepath = GroundTruthDirectory / "GroundTruth.json";
126 Объявляет — FString OriginalRootOutputDirectory = UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob(OutputData.Job);
129 Объявляет — TArray<FString*> GeneratedFilePaths;
130 Если (OutputData.Job->IsUsingGraphConfiguration())
132   Перебор — for (FMovieGraphRenderOutputData& Shot : OutputData.GraphData)
134     Перебор — for (TPair<FMovieGraphRenderDataIdentifier, FMovieGraphRenderLayerOutputData>& RenderLayerData : Shot.RenderLayerData)
136       Перебор — for (FString& FilePath : RenderLayerData.Value.FilePaths)
138         Вызывает GeneratedFilePaths.Add(&FilePath)
143 Иначе
145   Перебор — for (FMoviePipelineShotOutputData& Shot : OutputData.ShotData)
147     Перебор — for (TPair<FMoviePipelinePassIdentifier, FMoviePipelineRenderPassOutputData>& Pair : Shot.RenderPassData)
149       Перебор — for (FString& FilePath : Pair.Value.FilePaths)
151         Вызывает GeneratedFilePaths.Add(&FilePath)
158 Перебор — for (FString* FilePath : GeneratedFilePaths)
160   Объявляет — FString RelativePath = *FilePath;
161   Если (!FPaths::MakePathRelativeTo(/*Out*/ RelativePath, *OriginalRootOutputDirectory))
163     Вызывает UE_LOGF(LogTemp, Error, "Could not generate ground truth, unable to generate relative paths.")
164     Возвращает false
167   Объявляет — FString NewPath = GroundTruthDirectory / RelativePath;
168   Объявляет — FString AbsoluteNewPath = FPaths::ConvertRelativePathToFull(NewPath);
169   Если (IFileManager::Get().Copy(*AbsoluteNewPath, GetData(*FilePath)) != ECopyResult::COPY_OK)
171     Вызывает UE_LOGF(LogTemp, Error, "Could not generate ground truth, unable to copy existing image to Automation directory.")
172     Возвращает false
176   Объявляет — FString RelativeToAutomationDir = NewPath;
177   Если (!FPaths::MakePathRelativeTo(/*InOut*/ RelativeToAutomationDir, *GroundTruthDirectory))
179     Вызывает UE_LOGF(LogTemp, Error, "Could not generate ground truth, unable to generate relative paths.")
180     Возвращает false
183   Записывает в *FilePath значение RelativeToAutomationDir
187 Объявляет — FString SerializedJson;
188 Вызывает FJsonObjectConverter::UStructToJsonObjectString(OutputData, SerializedJson)
191 Вызывает FFileHelper::SaveStringToFile(SerializedJson, *GroundTruthFilepath)
193 Возвращает true
```

<a id="sym-513511"></a>

## AMoviePipelineFunctionalTestBase::CompareRenderOutputToGroundTruth

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 196 · function

```
void AMoviePipelineFunctionalTestBase::CompareRenderOutputToGroundTruth(FMoviePipelineOutputData InOutputData)
```

AST · строки 196–301

```
198 Объявляет — const bool bIsUsingGraph = InOutputData.Job->IsUsingGraphConfiguration();
201 Объявляет — FString ErrorMsg;
202 Объявляет — FIntPoint OutputResolution = GetExpectedOutputResolution(InOutputData, ErrorMsg);
203 Если (!ErrorMsg.IsEmpty())
205   Вызывает FinishTest(EFunctionalTestResult::Failed, *ErrorMsg)
206   Завершает вызов без значения
210 Объявляет — FAutomationScreenshotData Data = UAutomationBlueprintFunctionLibrary::BuildScreenshotData(GetWorld(), TestLabel, OutputResolution.X, OutputResolution.Y);
213 Объявляет — const FImageTolerance ImageTolerance = GetImageToleranceForPreset(ImageToleranceLevel, CustomImageTolerance);
215 Объявляет — FAutomationScreenshotMetadata MetaData(Data);
216 Записывает в MetaData.bHasComparisonRules значение true
217 Записывает в MetaData.ToleranceRed значение ImageTolerance.Red
218 Записывает в MetaData.ToleranceGreen значение ImageTolerance.Green
219 Записывает в MetaData.ToleranceBlue значение ImageTolerance.Blue
220 Записывает в MetaData.ToleranceAlpha значение ImageTolerance.Alpha
221 Записывает в MetaData.ToleranceMinBrightness значение ImageTolerance.MinBrightness
222 Записывает в MetaData.ToleranceMaxBrightness значение ImageTolerance.MaxBrightness
223 Записывает в MetaData.bIgnoreAntiAliasing значение ImageTolerance.IgnoreAntiAliasing
224 Записывает в MetaData.bIgnoreColors значение ImageTolerance.IgnoreColors
225 Записывает в MetaData.MaximumLocalError значение ImageTolerance.MaximumLocalError
226 Записывает в MetaData.MaximumGlobalError значение ImageTolerance.MaximumGlobalError
228 Объявляет — IScreenShotToolsModule& ScreenShotModule = FModuleManager::LoadModuleChecked<IScreenShotToolsModule>("ScreenShotComparisonTools");
229 Объявляет — IScreenShotManagerPtr ScreenshotManager = ScreenShotModule.GetScreenShotManager();
232 Объявляет — TArray<FString> GroundTruthFilenames = ScreenshotManager->FindApprovedFiles(MetaData, TEXT("GroundTruth.json"));
233 Если (GroundTruthFilenames.Num() == 0)
235   Объявляет — FString IdealReportDirectory = ScreenshotManager->GetIdealApprovedFolderForImage(MetaData);
236   Вызывает UE_LOGF(LogTemp, Error, "Failed to find a GroundTruth file at %ls, generating one now. Rerun the test after verifying them!", *IdealReportDirectory)
237   Вызывает SaveOutputToGroundTruth(IdealReportDirectory, InOutputData)
238   Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("Generated ground truth, run test again after verifying the ground truth is correct."))
239   Завершает вызов без значения
241 Объявляет — FString GroundTruthFilename = GroundTruthFilenames[0];
242 Вызывает UE_LOGF(LogTemp, Log, "GroundTruth file located at %ls", *GroundTruthFilename)
243 Объявляет — FString ReportDirectory = FPaths::GetPath(GroundTruthFilename);
246 Объявляет — FString LoadedGroundTruthJsonStr;
247 Вызывает FFileHelper::LoadFileToString(LoadedGroundTruthJsonStr, *GroundTruthFilename)
249 Объявляет — FMoviePipelineOutputData GroundTruthData;
250 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct<FMoviePipelineOutputData>(LoadedGroundTruthJsonStr, &GroundTruthData)
254 Объявляет — int32 NumShotsNew = bIsUsingGraph ? InOutputData.GraphData.Num() : InOutputData.ShotData.Num();
255 Объявляет — int32 NumShotsGT = bIsUsingGraph ? GroundTruthData.GraphData.Num() : GroundTruthData.ShotData.Num();
256 Если (NumShotsNew != NumShotsGT)
258   Вызывает FinishTest(EFunctionalTestResult::Failed, FString::Printf(TEXT("Mismatched number of shots between GroudTruth and New. Expected %d got %d."), NumShotsGT, NumShotsNew))
259   Завершает вызов без значения
262 Объявляет — TMap<FString, FString> OldToNewImagesToCompare;
264 Цикл — for (int32 ShotIndex = 0; ShotIndex < NumShotsGT; ShotIndex++)
267   Объявляет — int32 NumRenderPassesNew = bIsUsingGraph ? InOutputData.GraphData[ShotIndex].RenderLayerData.Num() : InOutputData.ShotData[ShotIndex].RenderPassData.Num();
268   Объявляет — int32 NumRenderPassesGT = bIsUsingGraph ? GroundTruthData.GraphData[ShotIndex].RenderLayerData.Num() : GroundTruthData.ShotData[ShotIndex].RenderPassData.Num();
269   Если (NumRenderPassesNew != NumRenderPassesGT)
271     Вызывает FinishTest(EFunctionalTestResult::Failed, FString::Printf(TEXT("Mismatched number of shots between GroudTruth and New. Expected %d got %d."), NumRenderPassesGT, NumRenderPassesNew))
272     Завершает вызов без значения
276   Если (bIsUsingGraph)
278     Вызывает UpdateGroundTruthToTestImageMap(GroundTruthData.GraphData[ShotIndex].RenderLayerData, InOutputData.GraphData[ShotIndex].RenderLayerData, ReportDirectory, OldToNewImagesToCompare)
280   Иначе
282     Вызывает UpdateGroundTruthToTestImageMap(GroundTruthData.ShotData[ShotIndex].RenderPassData, InOutputData.ShotData[ShotIndex].RenderPassData, ReportDirectory, OldToNewImagesToCompare)
286 Если (bPerformDiff)
289   Объявляет — TSharedPtr<FImageComparisonResult> ComparisonResult = ScreenshotManager->CompareImageSequence(OldToNewImagesToCompare, MetaData);
290   Если (ComparisonResult.IsValid() && !ComparisonResult->AreSimilar())
292     Вызывает ScreenshotManager->NotifyAutomationTestFrameworkOfImageComparison(*ComparisonResult)
293     Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("Frames failed comparison tolerance!"))
294     Завершает вызов без значения
298 Вызывает UE_LOGF(LogTemp, Display, "All image sequences from %ls are similar to the Ground Truth.", *MetaData.ScreenShotName)
300 Вызывает FinishTest(EFunctionalTestResult::Succeeded, TEXT(""))
```

<a id="sym-513512"></a>

## AMoviePipelineFunctionalTestBase::GetExpectedOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 303 · function

```
FIntPoint AMoviePipelineFunctionalTestBase::GetExpectedOutputResolution(const FMoviePipelineOutputData & InOutputData,FString & OutErrorMsg) const
```

AST · строки 303–339

```
305 Вызывает OutErrorMsg.Empty()
307 Объявляет — const bool bIsUsingGraph = InOutputData.Job->IsUsingGraphConfiguration();
310 Объявляет — FIntPoint OutputResolution(0, 0);
311 Если (bIsUsingGraph)
313   Объявляет — FMovieGraphTraversalContext TraversalContext;
314   Записывает в TraversalContext.Job значение InOutputData.Job
316   Объявляет — FString OutEvaluationError;
317   Объявляет — UMovieGraphEvaluatedConfig* EvaluatedGraph = InOutputData.Job->GetGraphPreset()->CreateFlattenedGraph(TraversalContext, OutEvaluationError);
318   Если (!EvaluatedGraph)
320     Записывает в OutErrorMsg значение FString::Printf(TEXT("Unable to create evaluated graph: %s"), *OutEvaluationError)
321     Возвращает OutputResolution
324   Записывает в OutputResolution значение UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(EvaluatedGraph)
326 Иначе
328   Объявляет — const UMoviePipelineOutputSetting* OutputSetting = Cast<UMoviePipelineOutputSetting>(InOutputData.Job->GetConfiguration()->FindOrAddSettingByClass(UMoviePipelineOutputSetting::StaticClass()));
329   Если (!OutputSetting)
331     Записывает в OutErrorMsg значение FString(TEXT("Unable to find the Output setting in the configuration."))
332     Возвращает OutputResolution
335   Записывает в OutputResolution значение OutputSetting->OutputResolution
338 Возвращает OutputResolution
```

<a id="sym-513513"></a>

## AMoviePipelineFunctionalTestBase::UpdateGroundTruthToTestImageMap

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.cpp, строка 342 · function

```
void AMoviePipelineFunctionalTestBase::UpdateGroundTruthToTestImageMap(const TMap<IdentifierType,OutputDataType> & InGroundTruthData,const TMap<IdentifierType,OutputDataType> & InTestData,const FString & InReportDirectory,TMap<FString,FString> & OutGroundTruthToTestImageMap)
```

AST · строки 342–375

```
348 Перебор — for (const TPair<IdentifierType, OutputDataType>& GroundTruthPair : InGroundTruthData)
350   Объявляет — const OutputDataType* TestOutputData = InTestData.Find(GroundTruthPair.Key);
351   Если (!TestOutputData)
353     Вызывает FinishTest(EFunctionalTestResult::Failed, FString::Printf(TEXT("Did not find render pass [%s] that is in the Ground Truth."), *LexToString(GroundTruthPair.Key)))
354     Завершает вызов без значения
358   Объявляет — const int32 NumOutputFilesTest = TestOutputData->FilePaths.Num();
359   Объявляет — const int32 NumOutputFilesGT = GroundTruthPair.Value.FilePaths.Num();
360   Если (NumOutputFilesTest != NumOutputFilesGT)
362     Вызывает FinishTest(EFunctionalTestResult::Failed, FString::Printf(TEXT("Mismatched number of shots between GroudTruth and New. Expected %d, got %d."), NumOutputFilesGT, NumOutputFilesTest))
363     Завершает вызов без значения
368   Цикл — for (int32 Index = 0; Index < NumOutputFilesGT; Index++)
370     Объявляет — FString AbsoluteGTPath = FPaths::ConvertRelativePathToFull(FPaths::CreateStandardFilename(InReportDirectory / GroundTruthPair.Value.FilePaths[Index]));
371     Объявляет — FString AbsoluteNewPath = FPaths::ConvertRelativePathToFull(FPaths::CreateStandardFilename(TestOutputData->FilePaths[Index]));
372     Вызывает OutGroundTruthToTestImageMap.Add(AbsoluteGTPath, AbsoluteNewPath)
```

<a id="sym-513514"></a>

## AMoviePipelineFunctionalTestBase::AMoviePipelineFunctionalTestBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 29 · prototype

```
UE_API AMoviePipelineFunctionalTestBase::AMoviePipelineFunctionalTestBase()
```

[Разбор связанной реализации](symbols-0514.md#sym-513504)

<a id="sym-513515"></a>

## AMoviePipelineFunctionalTestBase::PrepareTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 33 · prototype

```
UE_API void AMoviePipelineFunctionalTestBase::PrepareTest()
```

[Разбор связанной реализации](symbols-0514.md#sym-513505)

Комментарий исходника

```
AFunctionalTest
```

<a id="sym-513516"></a>

## AMoviePipelineFunctionalTestBase::IsReady_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 34 · prototype

```
UE_API bool AMoviePipelineFunctionalTestBase::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0514.md#sym-513506)

<a id="sym-513517"></a>

## AMoviePipelineFunctionalTestBase::StartTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 35 · prototype

```
UE_API void AMoviePipelineFunctionalTestBase::StartTest()
```

[Разбор связанной реализации](symbols-0514.md#sym-513507)

<a id="sym-513518"></a>

## AMoviePipelineFunctionalTestBase::IsEditorOnlyLoadedInPIE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 37 · function

```
bool AMoviePipelineFunctionalTestBase::IsEditorOnlyLoadedInPIE() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-513519"></a>

## AMoviePipelineFunctionalTestBase::OnJobShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 42 · prototype

```
UE_API void AMoviePipelineFunctionalTestBase::OnJobShotFinished(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513508)

<a id="sym-513520"></a>

## AMoviePipelineFunctionalTestBase::OnMoviePipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 43 · prototype

```
UE_API void AMoviePipelineFunctionalTestBase::OnMoviePipelineFinished(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513509)

<a id="sym-513521"></a>

## AMoviePipelineFunctionalTestBase::CompareRenderOutputToGroundTruth

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 44 · prototype

```
UE_API void AMoviePipelineFunctionalTestBase::CompareRenderOutputToGroundTruth(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513511)

<a id="sym-513522"></a>

## AMoviePipelineFunctionalTestBase::GetExpectedOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 52 · prototype

```
FIntPoint AMoviePipelineFunctionalTestBase::GetExpectedOutputResolution(const FMoviePipelineOutputData & InOutputData,FString & OutErrorMsg) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513512)

Комментарий исходника

```
Gets the resolution that the test-generated images are expected to be.

If there was an error getting this, OutErrorMsg will be populated with the error message, and the returned point will be (0, 0).
```

<a id="sym-513523"></a>

## AMoviePipelineFunctionalTestBase::UpdateGroundTruthToTestImageMap

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineFunctionalTestBase.h, строка 60 · prototype

```
void AMoviePipelineFunctionalTestBase::UpdateGroundTruthToTestImageMap(const TMap<IdentifierType,OutputDataType> & InGroundTruthData,const TMap<IdentifierType,OutputDataType> & InTestData,const FString & InReportDirectory,TMap<FString,FString> & OutGroundTruthToTestImageMap)
```

[Разбор связанной реализации](symbols-0514.md#sym-513513)

Комментарий исходника

```
Updates OutGroundTruthToTestImageMap by linking frames in InGroundTruthData to those in InTestData.

Keys in OutGroundTruthToTestImageMap are the ground-truth frame path (absolute), and values are the test-generated frame path (absolute).
```

<a id="sym-513524"></a>

## UMoviePipelineNewProcessExecutor::Execute_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineNewProcessExecutor.cpp, строка 27 · function

```
void UMoviePipelineNewProcessExecutor::Execute_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

AST · строки 27–256

```
29 Если (InPipelineQueue->GetJobs().Num() == 0)
31   Вызывает OnExecutorFinishedImpl()
32   Завершает вызов без значения
36 Объявляет — bool bPromptUserToSave = true;
37 Объявляет — bool bSaveMapPackages = true;
38 Объявляет — bool bSaveContentPackages = true;
39 Если (!FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages))
41   Вызывает OnExecutorFinishedImpl()
42   Завершает вызов без значения
46 Объявляет — bool bHasValidMap = UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender(InPipelineQueue->GetJobs());
47 Если (!bHasValidMap)
49   Вызывает UMoviePipelineEditorBlueprintLibrary::WarnUserOfUnsavedMap()
50   Вызывает OnExecutorFinishedImpl()
51   Завершает вызов без значения
54 Если (!ensureMsgf(!ProcessHandle.IsValid(), TEXT("Attempted to start another New Process Executor without the last one quitting. Force killing. This executor only supports one at a time.")))
56   Вызывает FPlatformProcess::TerminateProc(ProcessHandle, true)
60 Объявляет — FString CommandLineArgs;
62 Объявляет — FString UnrealURLParams;
65 Объявляет — const UMoviePipelineInProcessExecutorSettings* ExecutorSettings = GetDefault<UMoviePipelineInProcessExecutorSettings>();
67 Обновляет CommandLineArgs операцией += с ExecutorSettings->InheritedCommandLineArguments
68 Обновляет CommandLineArgs операцией += с TEXT(" ") + ExecutorSettings->AdditionalCommandLineArguments
71 Обновляет CommandLineArgs операцией += с FString::Printf(TEXT(" -messaging -SessionName=\"%s\""), TEXT("NewProcess Movie Render"))
72 Обновляет CommandLineArgs операцией += с TEXT(" -nohmd")
73 Обновляет CommandLineArgs операцией += с TEXT(" -windowed")
74 Обновляет CommandLineArgs операцией += с FString::Printf(TEXT(" -ResX=%d -ResY=%d"), 1280, 720)
78 Объявляет — FString ManifestFilePath;
79 Объявляет — UMoviePipelineQueue* DuplicatedQueue = UMoviePipelineEditorBlueprintLibrary::SaveQueueToManifestFile(InPipelineQueue, ManifestFilePath);
80 Если (!DuplicatedQueue)
82   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Could not save manifest package to disk. Path: %ls", *ManifestFilePath)
83   Вызывает OnExecutorFinishedImpl()
84   Завершает вызов без значения
88 Обновляет UnrealURLParams операцией += с FString::Printf(TEXT("?game=%s"), *AMoviePipelineGameMode::StaticClass()->GetPathName())
90 Объявляет — TArray<FString> OutUrlParams;
91 Объявляет — TArray<FString> OutCommandLineArgs;
92 Объявляет — TArray<FString> OutDeviceProfileCVars;
93 Объявляет — TArray<FString> OutExecCmds;
97 Перебор — for (UMoviePipelineExecutorJob* Job : DuplicatedQueue->GetJobs())
101   Если (!Job || !Job->IsEnabled())
103     Переходит к следующей итерации — continue;
107   Объявляет — UMovieGraphConfig* GraphConfig = nullptr;
108   Если (Job->IsUsingGraphConfiguration())
110     Записывает в GraphConfig значение Job->GetGraphPreset()
112   Иначе
112     Если (Job->IsUsingBasicConfiguration())
114       Записывает в GraphConfig значение UMoviePipelineBasicConfig::GenerateGraph(Job->GetBasicConfig(), GetTransientPackage())
117   Если (GraphConfig)
119     Объявляет — FMovieGraphTraversalContext TraversalContext;
120     Записывает в TraversalContext.Job значение Job
122     Объявляет — FString OutTraversalError;
123     Объявляет — UMovieGraphEvaluatedConfig* EvaluatedGraph = GraphConfig->CreateFlattenedGraph(TraversalContext, OutTraversalError);
124     Если (!OutTraversalError.IsEmpty())
126       Завершает вызов без значения
131     Объявляет — TArray<UClass*> AllSettingsNodeClasses = UE::MovieRenderPipeline::FindMoviePipelineSettingClasses(UMovieGraphSettingNode::StaticClass(), false);
132     Перебор — for (UClass* NodeClass : AllSettingsNodeClasses)
134       Объявляет — constexpr bool bIncludeCDOs = true;
135       Объявляет — constexpr bool bExactMatch = true;
136       Объявляет — UMovieGraphSettingNode* GlobalsNode = EvaluatedGraph->GetSettingForBranch(NodeClass, UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
137       Если (!GlobalsNode || (GlobalsNode->GetBranchRestriction() != EMovieGraphBranchRestriction::Globals))
139         Переходит к следующей итерации — continue;
142       Вызывает GlobalsNode->BuildNewProcessCommandLineArgsImpl(OutUrlParams, OutCommandLineArgs, OutDeviceProfileCVars, OutExecCmds)
145   Иначе
147     Вызывает Job->GetConfiguration()->InitializeTransientSettings()
148     Перебор — for (const UMoviePipelineSetting* Setting : Job->GetConfiguration()->GetAllSettings())
150       Вызывает Setting->BuildNewProcessCommandLineArgs(OutUrlParams, OutCommandLineArgs, OutDeviceProfileCVars, OutExecCmds)
155 Перебор — for (const FString& UrlParam : OutUrlParams)
157   Обновляет UnrealURLParams операцией += с UrlParam
160 Обновляет CommandLineArgs операцией += с TEXT(" ")
161 Перебор — for (const FString& Arg : OutCommandLineArgs)
163   Обновляет CommandLineArgs операцией += с FString::Printf(TEXT(" %s"), *Arg)
166 Если (OutDeviceProfileCVars.Num() > 0)
168   Обновляет CommandLineArgs операцией += с TEXT(" -dpcvars=\"")
169   Перебор — for (const FString& Cvar : OutDeviceProfileCVars)
171     Обновляет CommandLineArgs операцией += с FString::Printf(TEXT("%s,"), *Cvar)
173   Обновляет CommandLineArgs операцией += с TEXT("\"")
176 Если (OutExecCmds.Num() > 0)
178   Обновляет CommandLineArgs операцией += с TEXT(" -execcmds=\"")
179   Перебор — for (const FString& Cmd : OutExecCmds)
181     Обновляет CommandLineArgs операцией += с FString::Printf(TEXT("%s,"), *Cmd)
183   Обновляет CommandLineArgs операцией += с TEXT("\"")
186 Объявляет — FString GameNameOrProjectFile;
187 Если (FPaths::IsProjectFilePathSet())
189   Записывает в GameNameOrProjectFile значение FString::Printf(TEXT("\"%s\""), *FPaths::GetProjectFilePath())
191 Иначе
193   Записывает в GameNameOrProjectFile значение FApp::GetProjectName()
196 Объявляет — FString MoviePipelineArgs;
200 Объявляет — FString PipelineConfig = TEXT("MovieRenderPipeline/QueueManifest.utxt");
204 Записывает в MoviePipelineArgs значение FString::Printf(TEXT("-MoviePipelineConfig=\"%s\""), *PipelineConfig)
207 Объявляет — TMap<FString, FStringFormatArg> NamedArguments;
208 Вызывает NamedArguments.Add(TEXT("GameNameOrProjectFile"), GameNameOrProjectFile)
209 Вызывает NamedArguments.Add(TEXT("PlayWorld"), TEXT("MoviePipelineEntryMap"))
210 Вызывает NamedArguments.Add(TEXT("UnrealURL"), UnrealURLParams)
211 Объявляет — TStringBuilder<64> SubprocessCommandLine;
212 Вызывает FCommandLine::BuildSubprocessCommandLine(ECommandLineArgumentFlags::GameContexts, false /*bOnlyInherited*/, SubprocessCommandLine)
213 Вызывает NamedArguments.Add(TEXT("SubprocessCommandLine"), *SubprocessCommandLine)
214 Вызывает NamedArguments.Add(TEXT("CommandLineParams"), CommandLineArgs)
215 Вызывает NamedArguments.Add(TEXT("MoviePipelineArgs"), MoviePipelineArgs)
217 Объявляет — FString FinalCommandLine = FString::Format( TEXT("{GameNameOrProjectFile} {PlayWorld}{UnrealURL} -game {SubprocessCommandLine} {CommandLineParams} {MoviePipelineArgs}"), NamedArguments);
222 Объявляет — const FString ExecutablePath = FUnrealEdMisc::Get().GetExecutableForCommandlets();
224 Объявляет — uint32 ProcessID = 0;
225 Объявляет — const bool bLaunchDetatched = true;
226 Объявляет — const bool bLaunchMinimized = false;
227 Объявляет — const bool bLaunchWindowHidden = false;
228 Объявляет — const uint32 PriorityModifier = 0;
230 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Launching a new process to render with the following command line:")
231 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "%ls %ls", *ExecutablePath, *FinalCommandLine)
233 Записывает в ProcessHandle значение FPlatformProcess::CreateProc( *ExecutablePath, *FinalCommandLine, bLaunchDetatched, bLaunchMinimized, bLaunchWindowHidden, &ProcessID, PriorityModifier, nullptr, nullptr, nullptr)
238 Если (!ProcessHandle.IsValid())
240   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to launch executable for new process render. Executable Path: \"%ls\" Command Line: \"%ls\"", FPlatformProcess::ExecutablePath(), *FinalCommandLine)
244 Иначе
246   Если (ExecutorSettings->bCloseEditor)
248     Вызывает FPlatformMisc::RequestExit(false)
250   Иначе
253     Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMoviePipelineNewProcessExecutor::CheckForProcessFinished)
```

<a id="sym-513525"></a>

## UMoviePipelineNewProcessExecutor::CheckForProcessFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineNewProcessExecutor.cpp, строка 258 · function

```
void UMoviePipelineNewProcessExecutor::CheckForProcessFinished()
```

AST · строки 258–284

```
260 Если (!ensureMsgf(ProcessHandle.IsValid(), TEXT("CheckForProcessFinished called without a valid process handle. This should only be called if the process was originally valid!")))
262   Завершает вызов без значения
265 Объявляет — int32 ReturnCode;
266 Если (FPlatformProcess::GetProcReturnCode(ProcessHandle, &ReturnCode))
268   Вызывает ProcessHandle.Reset()
269   Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
272   Если (ReturnCode != 0)
274     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Process exited with non-success return code. Return Code; %d", ReturnCode)
278   Вызывает OnExecutorFinishedImpl()
280 Иначе
```

<a id="sym-513526"></a>

## UMoviePipelineNewProcessExecutor::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineNewProcessExecutor.cpp, строка 286 · function

```
void UMoviePipelineNewProcessExecutor::CancelAllJobs_Implementation()
```

AST · строки 286–302

```
288 Если (!ensureMsgf(ProcessHandle.IsValid(), TEXT("Attempting to cancel UMoviePipelineNewProcessExecutor job without a valid process handle. This should only be called if the process was originally valid!")))
290   Завершает вызов без значения
293 Если (FPlatformProcess::IsProcRunning(ProcessHandle))
296   Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
298 Иначе
300   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Attempting to cancel UMoviePipelineNewProcessExecutor job but process has already exited.")
```

<a id="sym-513527"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::FValidationMessageGatherer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 39 · function

```
UMoviePipelinePIEExecutor::FValidationMessageGatherer::FValidationMessageGatherer()
```

Границы Ctags · строки 39–52

```
43 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
44 Объявляет — FMessageLogInitializationOptions MessageLogOptions;
45 Записывает в MessageLogOptions.bShowPages значение true
46 Записывает в MessageLogOptions.bAllowClear значение true
47 Записывает в MessageLogOptions.MaxPageCount значение 10
48 Записывает в MessageLogOptions.bShowFilters значение true
49 Вызывает MessageLogModule.RegisterLogListing("MoviePipelinePIEExecutor", LOCTEXT("MoviePipelineExecutorLogLabel", "High Quality Media Export"))
51 Записывает в ExecutorLog значение MakeUnique<FMessageLog>("MoviePipelinePIEExecutor")
```

<a id="sym-513528"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 54 · function

```
void UMoviePipelinePIEExecutor::FValidationMessageGatherer::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Границы Ctags · строки 54–71

```
56 Перебор — for (const FString& AllowedCategory : AllowList)
58   Если (Category.ToString().Equals(AllowedCategory))
60     Если (Verbosity == ELogVerbosity::Warning)
62       Вызывает ExecutorLog->Warning(FText::FromString(FString(V)))
64     Иначе
64       Если (Verbosity == ELogVerbosity::Error)
66         Вызывает ExecutorLog->Error(FText::FromString(FString(V)))
68     Завершает вызов без значения
```

<a id="sym-513529"></a>

## UMoviePipelinePIEExecutor::UMoviePipelinePIEExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 73 · function

```
UMoviePipelinePIEExecutor::UMoviePipelinePIEExecutor()
```

AST · строки 73–88

```
74 Инициализирует — : UMoviePipelineLinearExecutorBase() , bRenderOffscreen(false) , RemainingInitializationFrames(-1) , bPreviousUseFixedTimeStep(false) , PreviousFixedTimeStepDelta(1 / 30.0) , bAllowUnsavedLevels(false)
81 Если (!IsTemplate() && FSlateApplication::IsInitialized())
83   Если (!FApp::CanEverRender() || FSlateApplication::Get().IsRenderingOffScreen())
85     Вызывает SetIsRenderingOffscreen(true)
```

<a id="sym-513530"></a>

## UMoviePipelinePIEExecutor::SetAllowUsingUnsavedLevels

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 90 · function

```
void UMoviePipelinePIEExecutor::SetAllowUsingUnsavedLevels(const bool bShouldAllow)
```

AST · строки 90–95

```
92 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Updating the PIE Executor to allow using unsaved levels.")
94 Записывает в bAllowUnsavedLevels значение bShouldAllow
```

<a id="sym-513531"></a>

## UMoviePipelinePIEExecutor::Start

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 97 · function

```
void UMoviePipelinePIEExecutor::Start(const UMoviePipelineExecutorJob * InJob)
```

AST · строки 97–232

```
99 Вызывает Super::Start(InJob)
102 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(InJob->Sequence.TryLoad());
103 Если (!LevelSequence)
105   Если (!IsRenderingOffscreen())
107     Объявляет — FText FailureReason = LOCTEXT("InvalidSequenceFailureDialog", "One or more jobs in the queue has an invalid/null sequence.");
108     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureReason)
111   Вызывает OnExecutorFinishedImpl()
112   Завершает вызов без значения
119 Объявляет — const bool bAllMapsValid = UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender(Queue->GetJobs());
120 Если (!bAllMapsValid && !bAllowUnsavedLevels)
122   Если (!IsRenderingOffscreen())
124     Объявляет — FText FailureReason = LOCTEXT("UnsavedMapFailureDialog", "One or more jobs in the queue have an unsaved map as their target map. Maps must be saved at least once before rendering, and then the job must be manually updated to point to the newly saved map.");
125     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureReason)
128   Вызывает OnExecutorFinishedImpl()
129   Завершает вызов без значения
133 Вызывает ValidationMessageGatherer.StartGathering()
135 Объявляет — FVector2D WindowSize = FVector2D(1280, 720);
138 Объявляет — const UMoviePipelinePIEExecutorSettings* ExecutorSettings = GetDefault<UMoviePipelinePIEExecutorSettings>();
139 Если (ExecutorSettings->bResizePIEWindowToOutputResolution)
141   Объявляет — UMovieGraphConfig* GraphConfig = InJob->GetGraphPreset();
142   Если (InJob->IsUsingGraphConfiguration() && GraphConfig)
146     Объявляет — FMovieGraphTraversalContext TraversalContext;
147     Записывает в TraversalContext.Job значение const_cast<UMoviePipelineExecutorJob*>(InJob)
149     Объявляет — FString OutTraversalError;
150     Если (UMovieGraphEvaluatedConfig* EvaluatedGraph = GraphConfig->CreateFlattenedGraph(TraversalContext, OutTraversalError))
152       Записывает в WindowSize значение UMovieGraphBlueprintLibrary::GetOverscannedResolution(EvaluatedGraph)
154     Иначе
156       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to evaluate graph to determine output resolution. Traversal error: %ls", *OutTraversalError)
159   Иначе
159     Если (InJob->IsUsingBasicConfiguration())
163       Если (const UMoviePipelineBasicConfig* BasicCfg = InJob->GetBasicConfig())
165         Объявляет — const FMovieGraphNamedResolution& Resolution = BasicCfg->OutputResolution;
166         Записывает в WindowSize значение FVector2D(Resolution.Resolution.X, Resolution.Resolution.Y)
169     Иначе
171       Объявляет — UMoviePipelineOutputSetting* OutputSetting = Cast<UMoviePipelineOutputSetting>(InJob->GetConfiguration()->FindOrAddSettingByClass(UMoviePipelineOutputSetting::StaticClass()));
172       Записывает в WindowSize значение FVector2D(OutputSetting->OutputResolution.X, OutputSetting->OutputResolution.Y)
178 Объявляет — TSharedRef<SWindow> CustomWindow = SNew(SWindow) .ClientSize(WindowSize) .AutoCenter(EAutoCenter::PrimaryWorkArea) .UseOSWindowBorder(true) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::Never) .HasCloseButton(true) .SupportsMaximize(true) .SupportsMinimize(true) .SizingRule(ESizingRule::UserSized);
189 Вызывает CustomWindow->SetAcceptsInput(false)
191 Записывает в WeakCustomWindow значение CustomWindow
192 Вызывает FSlateApplication::Get().AddWindow(CustomWindow, !IsRenderingOffscreen())
195 Объявляет — ULevelEditorPlaySettings* PlayInEditorSettings = NewObject<ULevelEditorPlaySettings>();
196 Вызывает PlayInEditorSettings->SetPlayNetMode(EPlayNetMode::PIE_Standalone)
197 Вызывает PlayInEditorSettings->SetPlayNumberOfClients(1)
198 Записывает в PlayInEditorSettings->bLaunchSeparateServer значение false
199 Вызывает PlayInEditorSettings->SetRunUnderOneProcess(true)
200 Записывает в PlayInEditorSettings->LastExecutedPlayModeType значение EPlayModeType::PlayMode_InEditorFloating
201 Записывает в PlayInEditorSettings->bUseNonRealtimeAudioDevice значение true
203 Объявляет — FRequestPlaySessionParams Params;
204 Записывает в Params.EditorPlaySettings значение PlayInEditorSettings
205 Записывает в Params.CustomPIEWindow значение CustomWindow
206 Записывает в Params.GlobalMapOverride значение InJob->Map.GetAssetPathString()
208 Записывает в Params.bAllowOnlineSubsystem значение false
211 Вызывает InJob->GetConfiguration()->InitializeTransientSettings()
213 Если (TSubclassOf<AGameModeBase> GameModeOverride = UMovieGraphGlobalGameOverridesNode::GetGameModeOverride(InJob))
215   Записывает в Params.GameModeOverride значение GameModeOverride
218 Записывает в bPreviousUseFixedTimeStep значение FApp::UseFixedTimeStep()
219 Записывает в PreviousFixedTimeStepDelta значение FApp::GetFixedDeltaTime()
224 Вызывает FApp::SetUseFixedTimeStep(true)
225 Вызывает FApp::SetFixedDeltaTime(InJob->GetConfiguration()->GetEffectiveFrameRate(LevelSequence).AsInterval())
228 Вызывает GEditor->RequestPlaySession(Params)
231 Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &UMoviePipelinePIEExecutor::OnPIEStartupFinished)
```

<a id="sym-513532"></a>

## UMoviePipelinePIEExecutor::OnPIEStartupFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 234 · function

```
void UMoviePipelinePIEExecutor::OnPIEStartupFinished(bool)
```

AST · строки 234–350

```
237 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
240 Объявляет — UWorld* ExecutingWorld = nullptr;
242 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
244   Если (Context.WorldType == EWorldType::PIE)
246     Записывает в ExecutingWorld значение Context.World()
250 Если (!ExecutingWorld)
253   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to find a PIE UWorld after OnPIEStartupFinished!")
254   Вызывает OnExecutorFinishedImpl()
255   Завершает вызов без значения
260 Записывает в bIsRendering значение true
264 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
265 Объявляет — TSubclassOf<UMoviePipelineBase> PipelineClass = ProjectSettings->DefaultPipeline.TryLoadClass<UMoviePipelineBase>();
266 Если (!PipelineClass)
268   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to load project specified MoviePipeline class type!")
269   Вызывает OnExecutorFinishedImpl()
270   Завершает вызов без значения
273 Если (!Queue || !Queue->GetJobs().IsValidIndex(CurrentPipelineIndex))
275   Объявляет — const FText FailureReason = FText::Format(LOCTEXT("OutOfBoundsStartupFailure", "The job index is out of bounds while starting PIE render, did you modify the Queue while rendering was happening? Index: {0}, Length: {1}."), FText::AsNumber(CurrentPipelineIndex), FText::AsNumber(Queue ? Queue->GetJobs().Num() : 0));
277   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *FailureReason.ToString())
278   Вызывает OnPipelineErrored(nullptr, true, FailureReason)
281   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UMoviePipelinePIEExecutor::OnPIEEnded)
282   Вызывает GEditor->RequestEndPlayMap()
283   Завершает вызов без значения
287 Объявляет — UMoviePipelineExecutorJob* CurrentJob = Queue->GetJobs()[CurrentPipelineIndex];
288 Объявляет — const bool bNeedsGraphPipeline = CurrentJob->IsUsingGraphConfiguration() || CurrentJob->IsUsingBasicConfiguration();
289 Если (bNeedsGraphPipeline && !PipelineClass->IsChildOf(UMovieGraphPipeline::StaticClass()))
291   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Using the default MovieGraphPipeline; the pipeline specified in Project Settings (%ls) is not compatible with graphs.", *PipelineClass->GetName())
292   Записывает в PipelineClass значение UMovieGraphPipeline::StaticClass()
294 Иначе
294   Если (!bNeedsGraphPipeline && !PipelineClass->IsChildOf(UMoviePipeline::StaticClass()))
296     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Using the default MoviePipeline; the pipeline specified in Project Settings (%ls) is not compatible with normal (non-graph) presets.", *PipelineClass->GetName())
297     Записывает в PipelineClass значение UMoviePipeline::StaticClass()
301 Записывает в ActiveMoviePipeline значение NewObject<UMoviePipelineBase>(ExecutingWorld, PipelineClass, NAME_None, RF_Transient)
303 Объявляет — UMoviePipeline* PipelineAsLegacy = Cast<UMoviePipeline>(ActiveMoviePipeline);
308 Объявляет — const UMoviePipelinePIEExecutorSettings* ExecutorSettings = GetDefault<UMoviePipelinePIEExecutorSettings>();
311 Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMoviePipelinePIEExecutor::OnTick)
314 Вызывает ActiveMoviePipeline->OnMoviePipelineWorkFinished().AddUObject(this, &UMoviePipelinePIEExecutor::OnPIEMoviePipelineFinished)
315 Вызывает ActiveMoviePipeline->OnMoviePipelineShotWorkFinished().AddUObject(this, &UMoviePipelinePIEExecutor::OnJobShotFinished)
316 Если (PipelineAsLegacy)
319   Вызывает PipelineAsLegacy->SetViewportInitArgs(ViewportInitArgs)
322 Если (ExecutorSettings->InitialDelayFrameCount == 0)
324   Вызывает OnIndividualJobStartedImpl(CurrentJob)
325   Если (PipelineAsLegacy)
327     Вызывает PipelineAsLegacy->Initialize(CurrentJob)
328     Если (CustomInitializationTime.IsSet())
330       Вызывает PipelineAsLegacy->SetInitializationTime(CustomInitializationTime.GetValue())
333   Иначе
333     Если (UMovieGraphPipeline* PipelineAsGraph = Cast<UMovieGraphPipeline>(ActiveMoviePipeline))
335       Вызывает PipelineAsGraph->Initialize(CurrentJob, FMovieGraphInitConfig())
336       Если (CustomInitializationTime.IsSet())
338         Вызывает PipelineAsGraph->SetInitializationTime(CustomInitializationTime.GetValue())
341   Записывает в RemainingInitializationFrames значение -1
343 Иначе
345   Записывает в RemainingInitializationFrames значение ExecutorSettings->InitialDelayFrameCount
349 Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UMoviePipelinePIEExecutor::OnPIEEnded)
```

<a id="sym-513533"></a>

## UMoviePipelinePIEExecutor::OnTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 352 · function

```
void UMoviePipelinePIEExecutor::OnTick()
```

AST · строки 352–408

```
356 Если (!Queue || !Queue->GetJobs().IsValidIndex(CurrentPipelineIndex))
358   Объявляет — const FText FailureReason = FText::Format(LOCTEXT("OutOfBoundsTickFailure", "The job index is out of bounds while ticking PIE render, did you modify the Queue while rendering was happening? Index: {0}, Length: {1}."), FText::AsNumber(CurrentPipelineIndex), FText::AsNumber(Queue ? Queue->GetJobs().Num() : 0));
360   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *FailureReason.ToString())
361   Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
362   Вызывает OnPipelineErrored(nullptr, true, FailureReason)
363   Вызывает GEditor->RequestEndPlayMap()
364   Завершает вызов без значения
367 Объявляет — UMoviePipelineExecutorJob* CurrentJob = Queue->GetJobs()[CurrentPipelineIndex];
369 Если (RemainingInitializationFrames >= 0)
371   Если (RemainingInitializationFrames == 0)
373     Вызывает OnIndividualJobStartedImpl(CurrentJob)
375     Объявляет — UMoviePipeline* PipelineAsLegacy = Cast<UMoviePipeline>(ActiveMoviePipeline);
376     Если (PipelineAsLegacy)
378       Вызывает PipelineAsLegacy->Initialize(CurrentJob)
379       Если (CustomInitializationTime.IsSet())
381         Вызывает PipelineAsLegacy->SetInitializationTime(CustomInitializationTime.GetValue())
384     Иначе
384       Если (UMovieGraphPipeline* PipelineAsGraph = Cast<UMovieGraphPipeline>(ActiveMoviePipeline))
386         Вызывает PipelineAsGraph->Initialize(CurrentJob, FMovieGraphInitConfig())
387         Если (CustomInitializationTime.IsSet())
389           Вызывает PipelineAsGraph->SetInitializationTime(CustomInitializationTime.GetValue())
394   Операция — RemainingInitializationFrames--
397 Если (RemainingInitializationFrames <= 0)
399   Вызывает CurrentJob->SetStatusProgress(GetCompletionPercentageFromActivePipeline())
402 Объявляет — FText WindowTitle = GetWindowTitle();
403 Объявляет — TSharedPtr<SWindow> CustomWindow = WeakCustomWindow.Pin();
404 Если (CustomWindow)
406   Вызывает CustomWindow->SetTitle(WindowTitle)
```

<a id="sym-513534"></a>

## UMoviePipelinePIEExecutor::OnPIEMoviePipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 410 · function

```
void UMoviePipelinePIEExecutor::OnPIEMoviePipelineFinished(FMoviePipelineOutputData InOutputData)
```

AST · строки 410–438

```
412 Если (!InOutputData.bSuccess)
417   Вызывает OnPipelineErrored(Cast<UMoviePipeline>(InOutputData.Pipeline), true, FText())
421 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
425 Если (Queue && Queue->GetJobs().IsValidIndex(CurrentPipelineIndex))
427   Вызывает Queue->GetJobs()[CurrentPipelineIndex]->SetStatusProgress(0.0f)
430 Если (ActiveMoviePipeline)
433   Вызывает ActiveMoviePipeline->OnMoviePipelineWorkFinished().RemoveAll(this)
437 Вызывает GEditor->RequestEndPlayMap()
```

<a id="sym-513535"></a>

## UMoviePipelinePIEExecutor::OnJobShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 440 · function

```
void UMoviePipelinePIEExecutor::OnJobShotFinished(FMoviePipelineOutputData InOutputData)
```

AST · строки 440–445

```
443 Вызывает OnIndividualShotWorkFinishedDelegateNative.Broadcast(InOutputData)
444 Вызывает OnIndividualShotWorkFinishedDelegate.Broadcast(InOutputData)
```

<a id="sym-513536"></a>

## UMoviePipelinePIEExecutor::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 447 · function

```
void UMoviePipelinePIEExecutor::BeginDestroy()
```

AST · строки 447–453

```
450 Вызывает ValidationMessageGatherer.StopGathering()
452 Вызывает Super::BeginDestroy()
```

<a id="sym-513537"></a>

## UMoviePipelinePIEExecutor::OnExecutorFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 455 · function

```
void UMoviePipelinePIEExecutor::OnExecutorFinishedImpl()
```

AST · строки 455–500

```
457 Вызывает Super::OnExecutorFinishedImpl()
459 Объявляет — const UMovieRenderGraphEditorSettings* EditorSettings = GetDefault<UMovieRenderGraphEditorSettings>();
463 Если (GetPostRenderAction() == EMoviePipelinePostRenderActionType::PlayRenderOutput)
465   Объявляет — FMoviePipelinePostRenderFileDisplayProcessor PostRenderFileDisplayProcessor(EditorSettings->PostRenderSettings);
467   Перебор — for (const FMoviePipelineOutputData& OutputData : AllJobOutputData)
469     Вызывает PostRenderFileDisplayProcessor.AddFiles(OutputData)
472   Вызывает PostRenderFileDisplayProcessor.OpenFiles()
474 Иначе
474   Если (GetPostRenderAction() == EMoviePipelinePostRenderActionType::OpenOutputDirectory)
476     Цикл с условием — while (!ResolvedOutputDirectories.IsEmpty())
478       Объявляет — const FString ResolvedOutputDirectory = ResolvedOutputDirectories[0];
479       Вызывает ResolvedOutputDirectories.RemoveAt(0)
481       Если (!ResolvedOutputDirectory.IsEmpty())
484         Вызывает IFileManager::Get().MakeDirectory(*ResolvedOutputDirectory, true)
486         Вызывает FPlatformProcess::ExploreFolder(*ResolvedOutputDirectory)
490       Если (EditorSettings->PostRenderSettings.DirectoryOpenBehavior == EMovieGraphDirectoryOpenBehavior::OpenDirectoryForFirstJob)
492         Выходит из ближайшего цикла или switch — break;
498 Вызывает ResolvedOutputDirectories.Empty()
499 Вызывает AllJobOutputData.Empty()
```

<a id="sym-513538"></a>

## UMoviePipelinePIEExecutor::GetSupportsPostRenderActions_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 502 · function

```
bool UMoviePipelinePIEExecutor::GetSupportsPostRenderActions_Implementation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 502–505

```
504 Возвращает true
```

<a id="sym-513539"></a>

## UMoviePipelinePIEExecutor::OnPIEEnded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 507 · function

```
void UMoviePipelinePIEExecutor::OnPIEEnded(bool)
```

AST · строки 507–548

```
509 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
511 Записывает в CachedOutputDataParams значение FMoviePipelineOutputData()
514 Если (ActiveMoviePipeline && ActiveMoviePipeline->GetPipelineState() != EMovieRenderPipelineState::Finished)
516   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "PIE Ended while Movie Pipeline was still active. Stalling to do full shutdown.")
519   Вызывает ActiveMoviePipeline->Shutdown(true)
520   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MoviePipelinePIEExecutor: Stalling finished, pipeline has shut down.")
524 Если (UMoviePipeline* PipelineAsLegacy = Cast<UMoviePipeline>(ActiveMoviePipeline))
526   Записывает в CachedOutputDataParams значение PipelineAsLegacy->GetOutputDataParams()
528 Иначе
528   Если (UMovieGraphPipeline* GraphPipeline = Cast<UMovieGraphPipeline>(ActiveMoviePipeline))
531     Записывает в CachedOutputDataParams.GraphData значение GraphPipeline->GetGeneratedOutputData()
536 Записывает в ActiveMoviePipeline значение nullptr
539 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UMoviePipelinePIEExecutor::DelayedFinishNotification))
542 Вызывает FApp::SetUseFixedTimeStep(bPreviousUseFixedTimeStep)
543 Вызывает FApp::SetFixedDeltaTime(PreviousFixedTimeStepDelta)
546 Вызывает ValidationMessageGatherer.StopGathering()
547 Вызывает ValidationMessageGatherer.OpenLog()
```

<a id="sym-513540"></a>

## UMoviePipelinePIEExecutor::DelayedFinishNotification

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 550 · function

```
void UMoviePipelinePIEExecutor::DelayedFinishNotification()
```

AST · строки 550–557

```
553 Вызывает OnIndividualJobFinishedImpl(CachedOutputDataParams)
556 Вызывает OnIndividualPipelineFinished(nullptr)
```

<a id="sym-513541"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobStartedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 559 · function

```
void UMoviePipelinePIEExecutor::OnIndividualJobStartedImpl(UMoviePipelineExecutorJob * InJob)
```

AST · строки 559–568

```
562 Вызывает OnIndividualJobStartedDelegateNative.Broadcast(InJob)
563 Вызывает OnIndividualJobStartedDelegate.Broadcast(InJob)
567 Вызывает ResolvedOutputDirectories.AddUnique(UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob(InJob))
```

<a id="sym-513542"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutor.cpp, строка 570 · function

```
void UMoviePipelinePIEExecutor::OnIndividualJobFinishedImpl(FMoviePipelineOutputData InOutputData)
```

AST с фрагментами · строки 570–585

```
573 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnIndividualJobFinishedDelegateNative.Broadcast(InOutputData.Job, !IsAnyJobErrored());
575 Вызывает OnIndividualJobFinishedDelegate.Broadcast(InOutputData.Job, !IsAnyJobErrored())
576 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnIndividualJobWorkFinishedDelegateNative.Broadcast(InOutputData);
579 Вызывает OnIndividualJobWorkFinishedDelegate.Broadcast(InOutputData)
582 Записывает в InOutputData.Pipeline значение nullptr
583 Записывает в InOutputData.Job значение nullptr
584 Вызывает AllJobOutputData.Add(InOutputData)
```

<a id="sym-513543"></a>

## UMoviePipelinePIEExecutorSettings::GetContainerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutorSettings.h, строка 18 · function

```
FName UMoviePipelinePIEExecutorSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FName("Project")
```

<a id="sym-513544"></a>

## UMoviePipelinePIEExecutorSettings::GetCategoryName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePIEExecutorSettings.h, строка 20 · function

```
FName UMoviePipelinePIEExecutorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FName("Plugins")
```

<a id="sym-513545"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FMoviePipelinePostRenderFileDisplayProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 17 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::FMoviePipelinePostRenderFileDisplayProcessor(const FMovieGraphPostRenderSettings & InPostRenderSettings)
```

AST · строки 17–21

```
18 Инициализирует — : PostRenderSettings(InPostRenderSettings)
19 Пустое тело функции.
```

<a id="sym-513546"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::AddFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 23 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::AddFiles(const FMoviePipelineOutputData & InRenderOutputData)
```

Передаёт управление PipelineOutputData.Add с аргументами InRenderOutputData. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает PipelineOutputData.Add(InRenderOutputData)
```

<a id="sym-513547"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::OpenFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 28 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::OpenFiles() const
```

AST · строки 28–69

```
30 Объявляет — TArray<FString> FinalListOfFilesToOpen;
31 Объявляет — const FMovieGraphPostRenderVideoPlayOptions* FinalPlayOptions = nullptr;
35 Объявляет — FString StartFrame;
36 Объявляет — FString EndFrame;
38 Перебор — for (FMoviePipelineOutputData& OutputData : PipelineOutputData)
40   Объявляет — FFilesToOpen FilesToOpen = FindFilesToOpen(OutputData);
44   Вызывает GetFilteredFilesToOpen(FilesToOpen, FinalListOfFilesToOpen, FinalPlayOptions)
46   Если (StartFrame.IsEmpty() && EndFrame.IsEmpty())
48     Записывает в StartFrame значение FilesToOpen.StartFrameString
49     Записывает в EndFrame значение FilesToOpen.EndFrameString
53   Если (PostRenderSettings.PostRenderImageSequencePlayOptions.JobPlayback != EMovieGraphJobPlaybackRange::AllJobs)
55     Выходит из ближайшего цикла или switch — break;
60 Если (!FinalListOfFilesToOpen.IsEmpty() && FinalPlayOptions)
62   Вызывает LaunchFilesWithSettings(FinalListOfFilesToOpen, FinalPlayOptions, TTuple<FString, FString>(StartFrame, EndFrame))
67   Вызывает PersistOutputData(PipelineOutputData)
```

<a id="sym-513548"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::OpenPreviousFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 71 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::OpenPreviousFiles(const FMovieGraphPostRenderSettings & InPostRenderSettings)
```

AST · строки 71–86

```
73 Если (!CanOpenPreviousFiles())
75   Завершает вызов без значения
78 Объявляет — FMoviePipelinePostRenderFileDisplayProcessor NewProcessor(InPostRenderSettings);
80 Перебор — for (const FMoviePipelineOutputData& OutputData : GetPersistedOutputData()->OutputData)
82   Вызывает NewProcessor.AddFiles(OutputData)
85 Вызывает NewProcessor.OpenFiles()
```

<a id="sym-513549"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 88 · function

```
bool FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles()
```

AST · строки 88–93

```
90 Объявляет — const UMoviePipelineOutputDataContainer* PersistedData = GetPersistedOutputData();
92 Возвращает PersistedData && !PersistedData->OutputData.IsEmpty()
```

<a id="sym-513550"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 95 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::FFilesToOpen FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen(FMoviePipelineOutputData & InPipelineOutputData) const
```

AST · строки 95–228

```
97 Объявляет — FFilesToOpen FilesToOpen;
100 Если (InPipelineOutputData.GraphData.IsEmpty() && InPipelineOutputData.ShotData.IsEmpty())
102   Возвращает FilesToOpen
106 Объявляет — TArray<TMap<FString, TArray<FString>>> ImagesGroupedByShot;
107 Объявляет — TArray<TMap<FString, TArray<FString>>> FrameTemplateImagesGroupedByShot;
108 Объявляет — TArray<TMap<FString, TArray<FString>>> VideosGroupedByShot;
112 Вызывает GroupFilesByShot(InPipelineOutputData, ImagesGroupedByShot, FrameTemplateImagesGroupedByShot, VideosGroupedByShot)
116 Объявляет — FString HighestPriorityImageExtension;
117 Объявляет — FString HighestPriorityVideoExtension;
118 Вызывает GetHighestPriorityExtensions(ImagesGroupedByShot, VideosGroupedByShot, HighestPriorityImageExtension, HighestPriorityVideoExtension)
120 Объявляет — auto AddImages = [this, &FilesToOpen, &FrameTemplateImagesGroupedByShot](const TArray<FString>& InImagePaths, const uint32 ShotIndex) { const EMovieGraphPlaybackMethod PlaybackMethod = PostRenderSettings.PostRenderImageSequencePlayOptions.PlaybackMethod; const EMovieGraphImageSequencePlaybackRange PlaybackRange = PostRenderSettings.PostRenderImageSequencePlayOptions.PlaybackRange; // Only provide the first non-templated frame in some cases if ((PlaybackMethod == EMovieGraphPlaybackMethod::OperatingSystem) || (PlaybackRange == EMovieGraphImageSequencePlaybackRange::FirstFrameOnly)) { FilesToOpen.Images.Add(InImagePaths[0]); return; } // Otherwise, provide the frame-templated image paths const TMap<FString, TArray<FString>>& ImagesByFrameTemplate = FrameTemplateImagesGroupedByShot[ShotIndex]; for (const TPair<FString, TArray<FString>>& FrameTemplateToFilePaths : ImagesByFrameTemplate) { for (const FString& ImagePath : InImagePaths) { const TArray<FString>& ImagesAssociatedWithFrameTemplate = FrameTemplateToFilePaths.Value; const FString& FrameTemplatedPath = FrameTemplateToFilePaths.Key; // Get the frame range of this image sequence. This will merge this image sequence's frame range with other image sequences found. // For example, if shot1 has a frame range of 0-100, and shot2 has a frame range of 101-200, and this method is called on both shots, // FFilesToOpen will have a frame range of 0-200. GetStartAndEndFrames(FrameTemplatedPath, InImagePaths, FilesToOpen); // Add the frame-templated path if the templated path is associated with this non-templated path AND the templated path has not already // been added to the list of files to open if (ImagesAssociatedWithFrameTemplate.Contains(ImagePath) && !FilesToOpen.Images.Contains(FrameTemplatedPath)) { FilesToOpen.Images.Add(FrameTemplatedPath); // Found an image that matched this frame templated path; move on to the next frame template and see if a path matches it break; } } } };
159 Объявляет — auto AddVideos = [this, &FilesToOpen](const TArray<FString>& InVideoPaths) { for (const FString& VideoPath : InVideoPaths) { const FString& UpperExtension = FPaths::GetExtension(VideoPath).ToUpper(); if (UpperExtension == TEXT("MOV")) { FilesToOpen.AppleProResMovies.Add(VideoPath); } else if (UpperExtension == TEXT("MP4")) { FilesToOpen.MP4Movies.Add(VideoPath); } else { FilesToOpen.AvidDNxHRMovies.Add(VideoPath); } } };
181 Цикл — for (int32 ShotIndex = 0; ShotIndex < ImagesGroupedByShot.Num(); ++ShotIndex)
183   Объявляет — const TMap<FString, TArray<FString>>& ShotImages = ImagesGroupedByShot[ShotIndex];
184   Объявляет — const TMap<FString, TArray<FString>>& ShotVideos = VideosGroupedByShot[ShotIndex];
187   Если (PostRenderSettings.OutputTypePlayback == EMovieGraphOutputTypePlayback::UsePriorityOrder)
189     Объявляет — const int32 ImageExtensionPriorityIndex = GetExtensionPriorityIndex(HighestPriorityImageExtension);
190     Объявляет — const int32 VideoExtensionPriorityIndex = GetExtensionPriorityIndex(HighestPriorityVideoExtension);
193     Если (ImageExtensionPriorityIndex < VideoExtensionPriorityIndex)
195       Если (const TArray<FString>* ImagePaths = ShotImages.Find(HighestPriorityImageExtension))
197         Вызывает AddImages(*ImagePaths, ShotIndex)
201     Иначе
203       Если (const TArray<FString>* VideoPaths = ShotVideos.Find(HighestPriorityVideoExtension))
205         Вызывает AddVideos(*VideoPaths)
209   Иначе
212     Перебор — for (const TPair<FString, TArray<FString>>& ImagesByExtension : ShotImages)
214       Вызывает AddImages(ImagesByExtension.Value, ShotIndex)
217     Перебор — for (const TPair<FString, TArray<FString>>& VideosByExtension : ShotVideos)
219       Вызывает AddVideos(VideosByExtension.Value)
224 Записывает в FilesToOpen.HighestPriorityImageExtension значение HighestPriorityImageExtension
225 Записывает в FilesToOpen.HighestPriorityVideoExtension значение HighestPriorityVideoExtension
227 Возвращает FilesToOpen
```

<a id="sym-513551"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen::__anon6635edd10102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 121 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen::__anon6635edd10102(const TArray<FString>& InImagePaths, const uint32 ShotIndex)
```

Лямбда AST · строки 121–157

```
120 Захват лямбды — [this, &FilesToOpen, &FrameTemplateImagesGroupedByShot]
122 Объявляет — const EMovieGraphPlaybackMethod PlaybackMethod = PostRenderSettings.PostRenderImageSequencePlayOptions.PlaybackMethod;
123 Объявляет — const EMovieGraphImageSequencePlaybackRange PlaybackRange = PostRenderSettings.PostRenderImageSequencePlayOptions.PlaybackRange;
126 Если ((PlaybackMethod == EMovieGraphPlaybackMethod::OperatingSystem) || (PlaybackRange == EMovieGraphImageSequencePlaybackRange::FirstFrameOnly))
128   Вызывает FilesToOpen.Images.Add(InImagePaths[0])
129   Завершает вызов без значения
133 Объявляет — const TMap<FString, TArray<FString>>& ImagesByFrameTemplate = FrameTemplateImagesGroupedByShot[ShotIndex];
134 Перебор — for (const TPair<FString, TArray<FString>>& FrameTemplateToFilePaths : ImagesByFrameTemplate)
136   Перебор — for (const FString& ImagePath : InImagePaths)
138     Объявляет — const TArray<FString>& ImagesAssociatedWithFrameTemplate = FrameTemplateToFilePaths.Value;
139     Объявляет — const FString& FrameTemplatedPath = FrameTemplateToFilePaths.Key;
144     Вызывает GetStartAndEndFrames(FrameTemplatedPath, InImagePaths, FilesToOpen)
148     Если (ImagesAssociatedWithFrameTemplate.Contains(ImagePath) && !FilesToOpen.Images.Contains(FrameTemplatedPath))
150       Вызывает FilesToOpen.Images.Add(FrameTemplatedPath)
153       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-513552"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen::__anon6635edd10202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 160 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen::__anon6635edd10202(const TArray<FString>& InVideoPaths)
```

Лямбда AST · строки 160–178

```
159 Захват лямбды — [this, &FilesToOpen]
161 Перебор — for (const FString& VideoPath : InVideoPaths)
163   Объявляет — const FString& UpperExtension = FPaths::GetExtension(VideoPath).ToUpper();
165   Если (UpperExtension == TEXT("MOV"))
167     Вызывает FilesToOpen.AppleProResMovies.Add(VideoPath)
169   Иначе
169     Если (UpperExtension == TEXT("MP4"))
171       Вызывает FilesToOpen.MP4Movies.Add(VideoPath)
173     Иначе
175       Вызывает FilesToOpen.AvidDNxHRMovies.Add(VideoPath)
```

<a id="sym-513553"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 230 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen(const FFilesToOpen & InFilesToOpen,TArray<FString> & OutFilteredFilesToOpen,const FMovieGraphPostRenderVideoPlayOptions * & OutFilteredPlayOptions) const
```

AST · строки 230–326

```
234 Объявляет — auto MaybeAssignPlayOptions = [&OutFilteredPlayOptions, &OutFilteredFilesToOpen](const FMovieGraphPostRenderVideoPlayOptions* InNewPlayOptions) { if (OutFilteredFilesToOpen.IsEmpty()) { OutFilteredPlayOptions = InNewPlayOptions; } };
244 Объявляет — const bool bPlayAllOutputTypes = (PostRenderSettings.OutputTypePlayback == EMovieGraphOutputTypePlayback::PlayAllOutputTypes);
245 Объявляет — const bool bHasVideos = !InFilesToOpen.AppleProResMovies.IsEmpty() || !InFilesToOpen.AvidDNxHRMovies.IsEmpty() || !InFilesToOpen.MP4Movies.IsEmpty();
246 Объявляет — const bool bHasImagesAndVideos = !InFilesToOpen.Images.IsEmpty() && bHasVideos;
247 Если (bPlayAllOutputTypes && bHasImagesAndVideos)
249   Объявляет — const int32 ImagePriority = GetExtensionPriorityIndex(InFilesToOpen.HighestPriorityImageExtension);
250   Объявляет — const int32 ProResPriority = GetExtensionPriorityIndex(TEXT("MOV"));
251   Объявляет — const int32 AvidPriority = GetExtensionPriorityIndex(TEXT("MXF"));
252   Объявляет — const int32 MP4Priority = GetExtensionPriorityIndex(TEXT("MP4"));
255   Объявляет — TArray<int32> Priorities = {ImagePriority, ProResPriority, AvidPriority, MP4Priority};
256   Вызывает Priorities.Sort()
257   Объявляет — const int32 HighestPriority = Priorities[0];
259   Объявляет — FString PlayerWithPriority;
262   Если (HighestPriority == ImagePriority)
264     Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderImageSequencePlayOptions)
265     Записывает в PlayerWithPriority значение PostRenderSettings.PostRenderImageSequencePlayOptions.PlayerExecutable.FilePath
267   Иначе
267     Если (HighestPriority == ProResPriority)
269       Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderAppleProResPlayOptions)
270       Записывает в PlayerWithPriority значение PostRenderSettings.PostRenderAppleProResPlayOptions.PlayerExecutable.FilePath
272     Иначе
272       Если (HighestPriority == AvidPriority)
274         Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderAvidDNxHRPlayOptions)
275         Записывает в PlayerWithPriority значение PostRenderSettings.PostRenderAvidDNxHRPlayOptions.PlayerExecutable.FilePath
277       Иначе
279         Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderMP4PlayOptions)
280         Записывает в PlayerWithPriority значение PostRenderSettings.PostRenderMP4PlayOptions.PlayerExecutable.FilePath
284   Если (PostRenderSettings.PostRenderImageSequencePlayOptions.PlayerExecutable.FilePath == PlayerWithPriority)
286     Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.Images)
288   Если (PostRenderSettings.PostRenderAppleProResPlayOptions.PlayerExecutable.FilePath == PlayerWithPriority)
290     Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.AppleProResMovies)
292   Если (PostRenderSettings.PostRenderAvidDNxHRPlayOptions.PlayerExecutable.FilePath == PlayerWithPriority)
294     Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.AvidDNxHRMovies)
296   Если (PostRenderSettings.PostRenderMP4PlayOptions.PlayerExecutable.FilePath == PlayerWithPriority)
298     Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.MP4Movies)
301 Иначе
305   Если (!InFilesToOpen.Images.IsEmpty())
307     Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderImageSequencePlayOptions)
308     Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.Images)
310   Иначе
310     Если (!InFilesToOpen.AppleProResMovies.IsEmpty())
312       Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderAppleProResPlayOptions)
313       Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.AppleProResMovies)
315     Иначе
315       Если (!InFilesToOpen.AvidDNxHRMovies.IsEmpty())
317         Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderAvidDNxHRPlayOptions)
318         Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.AvidDNxHRMovies)
320       Иначе
322         Вызывает MaybeAssignPlayOptions(&PostRenderSettings.PostRenderMP4PlayOptions)
323         Вызывает OutFilteredFilesToOpen.Append(InFilesToOpen.MP4Movies)
```

<a id="sym-513554"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen::__anon6635edd10302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 235 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen::__anon6635edd10302(const FMovieGraphPostRenderVideoPlayOptions* InNewPlayOptions)
```

Лямбда AST · строки 235–240

```
234 Захват лямбды — [&OutFilteredPlayOptions, &OutFilteredFilesToOpen]
236 Если (OutFilteredFilesToOpen.IsEmpty())
238   Записывает в OutFilteredPlayOptions значение InNewPlayOptions
```

<a id="sym-513555"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 328 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

AST · строки 328–342

```
334 Если (!InPipelineOutputData.GraphData.IsEmpty())
336   Вызывает GroupFilesByShot_Graph(InPipelineOutputData, InImagesGroupedByShot, InFrameTemplateImagesGroupedByShot, InVideosGroupedByShot)
338 Иначе
340   Вызывает GroupFilesByShot_Preset(InPipelineOutputData, InImagesGroupedByShot, InFrameTemplateImagesGroupedByShot, InVideosGroupedByShot)
```

<a id="sym-513556"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 344 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

AST · строки 344–461

```
351 Перебор — for (FMovieGraphRenderOutputData& OutputData : InPipelineOutputData.GraphData)
353   Объявляет — TMap<FString, TArray<FString>>& ImagesByExtension = InImagesGroupedByShot.AddDefaulted_GetRef();
354   Объявляет — TMap<FString, TArray<FString>>& ImagesByFrameTemplate = InFrameTemplateImagesGroupedByShot.AddDefaulted_GetRef();
355   Объявляет — TMap<FString, TArray<FString>>& VideosByExtension = InVideosGroupedByShot.AddDefaulted_GetRef();
357   Объявляет — const bool bFirstRenderLayerOnly_Images = (PostRenderSettings.PostRenderImageSequencePlayOptions.RenderLayerPlayback == EMovieGraphRenderLayerPlaybackRange::FirstRenderLayerOnly);
358   Объявляет — const bool bFirstRenderLayerOnly_ProRes = (PostRenderSettings.PostRenderAppleProResPlayOptions.RenderLayerPlayback == EMovieGraphRenderLayerPlaybackRange::FirstRenderLayerOnly);
359   Объявляет — const bool bFirstRenderLayerOnly_Avid = (PostRenderSettings.PostRenderAvidDNxHRPlayOptions.RenderLayerPlayback == EMovieGraphRenderLayerPlaybackRange::FirstRenderLayerOnly);
360   Объявляет — const bool bFirstRenderLayerOnly_MP4 = (PostRenderSettings.PostRenderMP4PlayOptions.RenderLayerPlayback == EMovieGraphRenderLayerPlaybackRange::FirstRenderLayerOnly);
364   Вызывает OutputData.RenderLayerData.ValueSort([](const FMovieGraphRenderLayerOutputData& A, const FMovieGraphRenderLayerOutputData& B) { return A.RenderLayerIndex < B.RenderLayerIndex; })
370   Объявляет — FString ImagesFirstFoundOnLayer;
371   Объявляет — FString ProResFirstFoundOnLayer;
372   Объявляет — FString AvidFirstFoundOnLayer;
373   Объявляет — FString MP4FirstFoundOnLayer;
376   Перебор — for (const TPair<FMovieGraphRenderDataIdentifier, FMovieGraphRenderLayerOutputData>& PassData : OutputData.RenderLayerData)
379     Перебор — for (const TPair<FSoftClassPath, FMovieGraphStringArray>& NodeToFiles : PassData.Value.NodeTypeToFilePaths)
381       Объявляет — const UClass* NodeClass = NodeToFiles.Key.ResolveClass();
382       Если (!NodeClass)
384         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Found an invalid node type while determining the media to display post-render. This node's media will be skipped.")
385         Переходит к следующей итерации — continue;
390       Объявляет — const bool bIsImageNode = NodeClass->IsChildOf(UMovieGraphImageSequenceOutputNode::StaticClass());
391       Объявляет — const bool bIsProResNode = NodeClass->GetName().Contains(TEXT("ProRes"), ESearchCase::CaseSensitive);
392       Объявляет — const bool bIsAvidNode = NodeClass->GetName().Contains(TEXT("Avid"), ESearchCase::CaseSensitive);
393       Объявляет — const bool bIsMP4Node = NodeClass->GetName().Contains(TEXT("MP4"), ESearchCase::CaseSensitive);
398       Если (bIsImageNode && bFirstRenderLayerOnly_Images && (!ImagesFirstFoundOnLayer.IsEmpty() && ImagesFirstFoundOnLayer != PassData.Key.LayerName))
400         Переходит к следующей итерации — continue;
402       Если (bIsProResNode && bFirstRenderLayerOnly_ProRes && (!ProResFirstFoundOnLayer.IsEmpty() && ProResFirstFoundOnLayer != PassData.Key.LayerName))
404         Переходит к следующей итерации — continue;
406       Если (bIsAvidNode && bFirstRenderLayerOnly_Avid && (!AvidFirstFoundOnLayer.IsEmpty() && AvidFirstFoundOnLayer != PassData.Key.LayerName))
408         Переходит к следующей итерации — continue;
410       Если (bIsMP4Node && bFirstRenderLayerOnly_MP4 && (!MP4FirstFoundOnLayer.IsEmpty() && MP4FirstFoundOnLayer != PassData.Key.LayerName))
412         Переходит к следующей итерации — continue;
416       Перебор — for (const FString& NodeFile : NodeToFiles.Value.Array)
418         Объявляет — const FString Extension = FPaths::GetExtension(NodeFile).ToUpper();
419         Если (Extension.IsEmpty())
421           Переходит к следующей итерации — continue;
424         Если (bIsImageNode)
426           Записывает в ImagesFirstFoundOnLayer значение PassData.Key.LayerName
427           Вызывает ImagesByExtension.FindOrAdd(Extension).Add(NodeFile)
431           Перебор — for (const FString& FrameTemplatedFilePath : PassData.Value.FrameTemplatedFilePaths)
433             Если (FPaths::GetExtension(FrameTemplatedFilePath).ToUpper() == Extension)
435               Вызывает ImagesByFrameTemplate.FindOrAdd(FrameTemplatedFilePath).Add(NodeFile)
436               Выходит из ближайшего цикла или switch — break;
440         Иначе
442           Если (bIsProResNode)
444             Записывает в ProResFirstFoundOnLayer значение PassData.Key.LayerName
446           Иначе
446             Если (bIsAvidNode)
448               Записывает в AvidFirstFoundOnLayer значение PassData.Key.LayerName
450             Иначе
450               Если (bIsMP4Node)
452                 Записывает в MP4FirstFoundOnLayer значение PassData.Key.LayerName
455           Вызывает VideosByExtension.FindOrAdd(Extension).Add(NodeFile)
```

<a id="sym-513557"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph::__anon6635edd10402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 365 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph::__anon6635edd10402(const FMovieGraphRenderLayerOutputData& A, const FMovieGraphRenderLayerOutputData& B)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — []
366 Возвращает A.RenderLayerIndex < B.RenderLayerIndex
```

<a id="sym-513558"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Preset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 463 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Preset(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

AST · строки 463–523

```
470 Перебор — for (FMoviePipelineShotOutputData& OutputData : InPipelineOutputData.ShotData)
472   Объявляет — TMap<FString, TArray<FString>>& ImagesByExtension = InImagesGroupedByShot.AddDefaulted_GetRef();
473   Объявляет — TMap<FString, TArray<FString>>& ImagesByFrameTemplate = InFrameTemplateImagesGroupedByShot.AddDefaulted_GetRef();
474   Объявляет — TMap<FString, TArray<FString>>& VideosByExtension = InVideosGroupedByShot.AddDefaulted_GetRef();
477   Перебор — for (const TPair<FMoviePipelinePassIdentifier, FMoviePipelineRenderPassOutputData>& PassData : OutputData.RenderPassData)
480     Перебор — for (const TPair<FSoftClassPath, FMoviePipelineStringArray>& FilesFromSetting : PassData.Value.SettingTypeToFilePaths)
482       Объявляет — const UClass* SettingClass = FilesFromSetting.Key.ResolveClass();
483       Если (!SettingClass)
485         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Found an invalid setting type while determining the media to display post-render. This setting's media will be skipped.")
486         Переходит к следующей итерации — continue;
489       Объявляет — const bool bIsImageNode = SettingClass->IsChildOf(UMoviePipelineImageSequenceOutputBase::StaticClass());
492       Перебор — for (const FString& SettingFile : FilesFromSetting.Value.Array)
494         Объявляет — const FString Extension = FPaths::GetExtension(SettingFile).ToUpper();
495         Если (Extension.IsEmpty())
497           Переходит к следующей итерации — continue;
500         Если (bIsImageNode)
502           Вызывает ImagesByExtension.FindOrAdd(Extension).Add(SettingFile)
506           Перебор — for (const FString& FrameTemplatedFilePath : PassData.Value.FrameTemplatedFilePaths)
508             Если (FPaths::GetExtension(FrameTemplatedFilePath).ToUpper() == Extension)
510               Вызывает ImagesByFrameTemplate.FindOrAdd(FrameTemplatedFilePath).Add(SettingFile)
511               Выходит из ближайшего цикла или switch — break;
515         Иначе
517           Вызывает VideosByExtension.FindOrAdd(Extension).Add(SettingFile)
```

<a id="sym-513559"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 525 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions(const TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,const TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot,FString & OutHighestPriorityImageExtension,FString & OutHighestPriorityVideoExtension) const
```

AST · строки 525–570

```
533 Объявляет — auto MaybeAssignExtensionAsHighestPriority = [](const TArray<TMap<FString, TArray<FString>>>& InMediaGroupedByShot, const FString& InExtensionToTest_Uppercase, FString& OutHighestPriorityExtension) { // The first shot always takes precedence over all other shots as far as which extensions are considered highest priority const TMap<FString, TArray<FString>>& FirstShotMedia = InMediaGroupedByShot[0]; // Media within the shot is grouped by extension (hence why the keys are used) TArray<FString> ExtensionsUsedWithinShot; TArray<FString> ExtensionsUsedWithinShot_Uppercase; FirstShotMedia.GetKeys(ExtensionsUsedWithinShot); Algo::Transform(ExtensionsUsedWithinShot, ExtensionsUsedWithinShot_Uppercase, [](const FString& InExtension) { return InExtension.ToUpper(); }); if (ExtensionsUsedWithinShot_Uppercase.Contains(InExtensionToTest_Uppercase)) { OutHighestPriorityExtension = InExtensionToTest_Uppercase; } };
553 Перебор — for (const FString& Extension : PostRenderSettings.OutputTypePriorityOrder)
556   Объявляет — const FString Extension_Uppercase = Extension.ToUpper();
559   Если (!InImagesGroupedByShot.IsEmpty() && OutHighestPriorityImageExtension.IsEmpty())
561     Вызывает MaybeAssignExtensionAsHighestPriority(InImagesGroupedByShot, Extension_Uppercase, OutHighestPriorityImageExtension)
565   Если (!InVideosGroupedByShot.IsEmpty() && OutHighestPriorityVideoExtension.IsEmpty())
567     Вызывает MaybeAssignExtensionAsHighestPriority(InVideosGroupedByShot, Extension_Uppercase, OutHighestPriorityVideoExtension)
```

<a id="sym-513560"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions::__anon6635edd10502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 534 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions::__anon6635edd10502(const TArray<TMap<FString, TArray<FString>>>& InMediaGroupedByShot, const FString& InExtensionToTest_Uppercase, FString& OutHighestPriorityExtension)
```

Лямбда AST · строки 534–548

```
533 Захват лямбды — []
536 Объявляет — const TMap<FString, TArray<FString>>& FirstShotMedia = InMediaGroupedByShot[0];
539 Объявляет — TArray<FString> ExtensionsUsedWithinShot;
540 Объявляет — TArray<FString> ExtensionsUsedWithinShot_Uppercase;
541 Вызывает FirstShotMedia.GetKeys(ExtensionsUsedWithinShot)
542 Вызывает Algo::Transform(ExtensionsUsedWithinShot, ExtensionsUsedWithinShot_Uppercase, [](const FString& InExtension) { return InExtension.ToUpper(); })
544 Если (ExtensionsUsedWithinShot_Uppercase.Contains(InExtensionToTest_Uppercase))
546   Записывает в OutHighestPriorityExtension значение InExtensionToTest_Uppercase
```

<a id="sym-513561"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions::__anon6635edd10502::__anon6635edd10602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 542 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions::__anon6635edd10502::__anon6635edd10602(const FString& InExtension)
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — []
542 Возвращает InExtension.ToUpper()
```

<a id="sym-513562"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 572 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings(const TArray<FString> & InFilesToOpen,const FMovieGraphPostRenderVideoPlayOptions * InPlayOptions,const TTuple<FString,FString> & InFrameRangeToOpen) const
```

AST · строки 572–677

```
574 Объявляет — const FString StartFrame = InFrameRangeToOpen.Key;
575 Объявляет — const FString EndFrame = InFrameRangeToOpen.Value;
577 Объявляет — auto ReplaceFramePlaceholderInFilePaths = [this, &StartFrame](TArray<FString>& InFilePaths) { FString FramePlaceholder; const EMovieGraphFrameRangeNotation FrameRangeNotationType = PostRenderSettings.PostRenderImageSequencePlayOptions.FrameRangeNotation; switch (FrameRangeNotationType) { case EMovieGraphFrameRangeNotation::Hash: case EMovieGraphFrameRangeNotation::HashWithStartEndFrame: FramePlaceholder = TEXT("#"); break; case EMovieGraphFrameRangeNotation::DollarF: FramePlaceholder = TEXT("$F"); break; case EMovieGraphFrameRangeNotation::StartFrame: { FramePlaceholder = StartFrame; break; } } // Make sure the paths are in the right format for the platform, and have any frame templating applied for (FString& FileToOpen : InFilePaths) { FPaths::MakePlatformFilename(FileToOpen); if (!FramePlaceholder.IsEmpty()) { FileToOpen.ReplaceInline(TEXT("{frame_placeholder}"), *FramePlaceholder); } } };
610 Объявляет — auto InjectFrameRange = [this, &StartFrame, &EndFrame](FString& InConcatenatedFilePaths) { if (!StartFrame.IsEmpty() && !EndFrame.IsEmpty()) { const EMovieGraphFrameRangeNotation FrameRangeNotation = PostRenderSettings.PostRenderImageSequencePlayOptions.FrameRangeNotation; if (FrameRangeNotation == EMovieGraphFrameRangeNotation::HashWithStartEndFrame) { const FString FrameRangeString = FString::Format(TEXT("{0}-{1}"), { StartFrame, EndFrame }); // If using # with frame ranges, specify the frame range after the file path(s). This is how RV expects it. InConcatenatedFilePaths = FString::Format(TEXT("{0} {1}"), { InConcatenatedFilePaths, FrameRangeString }); } else if (FrameRangeNotation == EMovieGraphFrameRangeNotation::DollarF) { const FString FrameRangeString = FString::Format(TEXT("{0} {1}"), { StartFrame, EndFrame }); // $F is used exclusively by MPlay, so provide the frame range via -f with a 1-frame step (eg, "-f 0 150 1") InConcatenatedFilePaths = FString::Format(TEXT("-f {0} 1 {1}"), { FrameRangeString, InConcatenatedFilePaths }); } } };
633 Объявляет — TArray<FString> TransformedFilePaths;
634 Вызывает TransformedFilePaths.Reserve(InFilesToOpen.Num())
635 Перебор — for (const FString& Path : InFilesToOpen)
637   Вызывает TransformedFilePaths.Add(FString::Format(TEXT("\"{0}\""), {Path}))
640 Если (InPlayOptions->PlaybackMethod == EMovieGraphPlaybackMethod::OperatingSystem)
643   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*InFilesToOpen[0])
645 Иначе
648   Объявляет — const FString ExecutablePath = InPlayOptions->PlayerExecutable.FilePath;
649   Объявляет — FString ExecutablePathNoQuotes = ExecutablePath.Replace(TEXT("\""), TEXT(""));
650   Вызывает FPaths::NormalizeFilename(ExecutablePathNoQuotes)
653   Вызывает ReplaceFramePlaceholderInFilePaths(TransformedFilePaths)
656   Объявляет — FString ConcatenatedFilePaths = FString::Join(TransformedFilePaths, TEXT(" "));
657   Вызывает InjectFrameRange(ConcatenatedFilePaths)
659   Объявляет — const FString CommandLineArguments = FString::Format(TEXT("{0} {1}"), { InPlayOptions->AdditionalCommandLineArguments, ConcatenatedFilePaths });
664   Объявляет — const FString FinalCommandString = FString::Format(TEXT("{0} {1}"), {ExecutablePathNoQuotes, CommandLineArguments});
665   Вызывает UE_LOGF(LogMovieRenderPipeline, Display, "Quick Render: Opening external viewer with command: %ls", *FinalCommandString)
668   Объявляет — constexpr bool bLaunchDetached = true;
669   Объявляет — constexpr bool bLaunchHidden = false;
670   Объявляет — constexpr bool bLaunchReallyHidden = false;
671   Объявляет — const FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ExecutablePathNoQuotes, *CommandLineArguments, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, nullptr, nullptr, nullptr);
672   Если (!ProcHandle.IsValid())
674     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to open the post-render media viewer. Ensure the executable and its command line arguments have been specified correctly in Editor Preferences. The command that was run: [%ls]", *FinalCommandString)
```

<a id="sym-513563"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings::__anon6635edd10702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 578 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings::__anon6635edd10702(TArray<FString>& InFilePaths)
```

Лямбда AST · строки 578–608

```
577 Захват лямбды — [this, &StartFrame]
579 Объявляет — FString FramePlaceholder;
581 Объявляет — const EMovieGraphFrameRangeNotation FrameRangeNotationType = PostRenderSettings.PostRenderImageSequencePlayOptions.FrameRangeNotation;
582 Выбор ветви — switch (FrameRangeNotationType)
584   Ветка EMovieGraphFrameRangeNotation::Hash
585   Ветка EMovieGraphFrameRangeNotation::HashWithStartEndFrame
586     Записывает в FramePlaceholder значение TEXT("#")
587     Выходит из ближайшего цикла или switch — break;
588   Ветка EMovieGraphFrameRangeNotation::DollarF
589     Записывает в FramePlaceholder значение TEXT("$F")
590     Выходит из ближайшего цикла или switch — break;
591   Ветка EMovieGraphFrameRangeNotation::StartFrame
593     Записывает в FramePlaceholder значение StartFrame
594     Выходит из ближайшего цикла или switch — break;
599 Перебор — for (FString& FileToOpen : InFilePaths)
601   Вызывает FPaths::MakePlatformFilename(FileToOpen)
603   Если (!FramePlaceholder.IsEmpty())
605     Вызывает FileToOpen.ReplaceInline(TEXT("{frame_placeholder}"), *FramePlaceholder)
```

<a id="sym-513564"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings::__anon6635edd10802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 611 · function

```
FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings::__anon6635edd10802(FString& InConcatenatedFilePaths)
```

Лямбда AST · строки 611–630

```
610 Захват лямбды — [this, &StartFrame, &EndFrame]
612 Если (!StartFrame.IsEmpty() && !EndFrame.IsEmpty())
614   Объявляет — const EMovieGraphFrameRangeNotation FrameRangeNotation = PostRenderSettings.PostRenderImageSequencePlayOptions.FrameRangeNotation;
615   Если (FrameRangeNotation == EMovieGraphFrameRangeNotation::HashWithStartEndFrame)
617     Объявляет — const FString FrameRangeString = FString::Format(TEXT("{0}-{1}"), { StartFrame, EndFrame });
620     Записывает в InConcatenatedFilePaths значение FString::Format(TEXT("{0} {1}"), { InConcatenatedFilePaths, FrameRangeString })
622   Иначе
622     Если (FrameRangeNotation == EMovieGraphFrameRangeNotation::DollarF)
624       Объявляет — const FString FrameRangeString = FString::Format(TEXT("{0} {1}"), { StartFrame, EndFrame });
627       Записывает в InConcatenatedFilePaths значение FString::Format(TEXT("-f {0} 1 {1}"), { FrameRangeString, InConcatenatedFilePaths })
```

<a id="sym-513565"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetExtensionPriorityIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 679 · function

```
int32 FMoviePipelinePostRenderFileDisplayProcessor::GetExtensionPriorityIndex(const FString & InExtension) const
```

AST · строки 679–686

```
681 Объявляет — const int32 ExtensionPriority = PostRenderSettings.OutputTypePriorityOrder.Find(InExtension);
685 Возвращает (ExtensionPriority == INDEX_NONE) ? 10000 : ExtensionPriority
```

<a id="sym-513566"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetStartAndEndFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 688 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetStartAndEndFrames(const FString & InTemplatedPath,const TArray<FString> & InImagePaths,FFilesToOpen & InOutFilesToOpen) const
```

AST · строки 688–731

```
690 Если (InImagePaths.IsEmpty())
692   Завершает вызов без значения
699 Объявляет — const FString ReplacementToken = TEXT(R"(\E(\d+)\Q)");
700 Объявляет — FString RegexString = FString::Format(TEXT(R"(\Q{0}\E)"), {InTemplatedPath});
701 Вызывает RegexString.ReplaceInline(TEXT("{frame_placeholder}"), *ReplacementToken)
702 Объявляет — const FRegexPattern RegexPattern(RegexString);
706 Если ((InOutFilesToOpen.StartFrame == TNumericLimits<int32>::Min()) && (InOutFilesToOpen.EndFrame == TNumericLimits<int32>::Min()))
708   Записывает в InOutFilesToOpen.StartFrame значение 100000
709   Записывает в InOutFilesToOpen.EndFrame значение -100000
712 Перебор — for (const FString& ImagePathTest : InImagePaths)
714   Объявляет — FRegexMatcher FrameMatcher(RegexPattern, ImagePathTest);
715   Если (FrameMatcher.FindNext())
717     Объявляет — const FString FrameNumberString = FrameMatcher.GetCaptureGroup(1);
718     Объявляет — const int32 FrameNumber = FCString::Atoi(*FrameNumberString);
719     Если (FrameNumber < InOutFilesToOpen.StartFrame)
721       Записывает в InOutFilesToOpen.StartFrame значение FrameNumber
722       Записывает в InOutFilesToOpen.StartFrameString значение FrameNumberString
724     Если (FrameNumber > InOutFilesToOpen.EndFrame)
726       Записывает в InOutFilesToOpen.EndFrame значение FrameNumber
727       Записывает в InOutFilesToOpen.EndFrameString значение FrameNumberString
```

<a id="sym-513567"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::PersistOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 733 · function

```
void FMoviePipelinePostRenderFileDisplayProcessor::PersistOutputData(const TArray<FMoviePipelineOutputData> & InOutputData)
```

AST · строки 733–771

```
739 Объявляет — static const FString PackageFileName = FPackageName::LongPackageNameToFilename(*PersistedOutputDataPackagePath, FPackageName::GetAssetPackageExtension());
742 Объявляет — UMoviePipelineOutputDataContainer* PersistedData = GetPersistedOutputData();
743 Если (!PersistedData)
745   Завершает вызов без значения
749 Записывает в PersistedData->OutputData значение InOutputData
750 Вызывает PersistedData->SetFlags(RF_Public | RF_Standalone)
752 Объявляет — bool bSuccess = false;
756 Объявляет — UEditorLoadingSavingSettings* SaveSettings = GetMutableDefault<UEditorLoadingSavingSettings>();
757 Объявляет — const uint32 bSCCAutoAddNewFiles = SaveSettings->bSCCAutoAddNewFiles;
758 Записывает в SaveSettings->bSCCAutoAddNewFiles значение 0
760 Записывает в bSuccess значение SavePackageHelper(PersistedData->GetPackage(), *PackageFileName)
762 Записывает в SaveSettings->bSCCAutoAddNewFiles значение bSCCAutoAddNewFiles
765 Если (!bSuccess)
769   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to save post-render play data. Could not save to destination file [%ls].", *PackageFileName)
```

<a id="sym-513568"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetPersistedOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.cpp, строка 773 · function

```
UMoviePipelineOutputDataContainer * FMoviePipelinePostRenderFileDisplayProcessor::GetPersistedOutputData()
```

AST · строки 773–798

```
775 Объявляет — UMoviePipelineOutputDataContainer* OutputData = nullptr;
778 Объявляет — const UPackage* OutputDataPackage = FindPackage(nullptr, *PersistedOutputDataPackagePath);
779 Если (!OutputDataPackage)
781   Записывает в OutputDataPackage значение LoadPackage(nullptr, *PersistedOutputDataPackagePath, LOAD_None)
784 Если (OutputDataPackage)
786   Записывает в OutputData значение Cast<UMoviePipelineOutputDataContainer>(FindObjectWithOuter(OutputDataPackage, UMoviePipelineOutputDataContainer::StaticClass()))
791 Если (!OutputData)
793   Объявляет — UPackage* NewOutputDataPackage = CreatePackage(*PersistedOutputDataPackagePath);
794   Записывает в OutputData значение NewObject<UMoviePipelineOutputDataContainer>(NewOutputDataPackage)
797 Возвращает OutputData
```

<a id="sym-513569"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FMoviePipelinePostRenderFileDisplayProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 28 · prototype

```
FMoviePipelinePostRenderFileDisplayProcessor::FMoviePipelinePostRenderFileDisplayProcessor(const FMovieGraphPostRenderSettings & InPostRenderSettings)
```

[Разбор связанной реализации](symbols-0514.md#sym-513545)

<a id="sym-513570"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::AddFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 34 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::AddFiles(const FMoviePipelineOutputData & InRenderOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513546)

Комментарий исходника

```
Adds a set of files to the processor. This should only be called once per job, otherwise duplicate data may be added.
Both graph and preset output data is supported.
```

<a id="sym-513571"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::OpenFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 37 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::OpenFiles() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513547)

Комментарий исходника

```
Opens/displays rendered images/videos according to the post-render settings the class was initialized with.
```

<a id="sym-513572"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::OpenPreviousFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 43 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::OpenPreviousFiles(const FMovieGraphPostRenderSettings & InPostRenderSettings)
```

[Разбор связанной реализации](symbols-0514.md#sym-513548)

Комментарий исходника

```
Open the files that OpenFiles() last opened, using the provided post-render settings (the previous files can be played back with
different settings than they were originally opened with).
```

<a id="sym-513573"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 46 · prototype

```
bool FMoviePipelinePostRenderFileDisplayProcessor::CanOpenPreviousFiles()
```

[Разбор связанной реализации](symbols-0514.md#sym-513549)

Комментарий исходника

```
Determines if OpenPreviousFiles() has any files that it can open.
```

<a id="sym-513574"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 72 · prototype

```
FFilesToOpen FMoviePipelinePostRenderFileDisplayProcessor::FindFilesToOpen(FMoviePipelineOutputData & InPipelineOutputData) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513550)

Комментарий исходника

```
Sorts through all of the given rendered data and determines which images/videos should be opened.
```

<a id="sym-513575"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 75 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetFilteredFilesToOpen(const FFilesToOpen & InFilesToOpen,TArray<FString> & OutFilteredFilesToOpen,const FMovieGraphPostRenderVideoPlayOptions * & OutFilteredPlayOptions) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513553)

Комментарий исходника

```
Reduces the files returned to FindFilesToOpen() to a set of files that can be opened in the same application.
```

<a id="sym-513576"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 78 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513555)

Комментарий исходника

```
Group all pipeline output data by shot (and additionally extension within each shot) for three categories: images, frame-templated images, and movies.
```

<a id="sym-513577"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 85 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Graph(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513556)

Комментарий исходника

```
Helper that implements graph-based logic for GroupFilesByShot().
```

<a id="sym-513578"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Preset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 92 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GroupFilesByShot_Preset(FMoviePipelineOutputData & InPipelineOutputData,TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InFrameTemplateImagesGroupedByShot,TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513558)

Комментарий исходника

```
Helper that implements preset-based logic for GroupFilesByShot().
```

<a id="sym-513579"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 98 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetHighestPriorityExtensions(const TArray<TMap<FString,TArray<FString>>> & InImagesGroupedByShot,const TArray<TMap<FString,TArray<FString>>> & InVideosGroupedByShot,FString & OutHighestPriorityImageExtension,FString & OutHighestPriorityVideoExtension) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513559)

<a id="sym-513580"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 105 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::LaunchFilesWithSettings(const TArray<FString> & InFilesToOpen,const FMovieGraphPostRenderVideoPlayOptions * InPlayOptions,const TTuple<FString,FString> & InFrameRangeToOpen) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513562)

Комментарий исходника

```
Opens the given files according to the playback settings provided. The frame range of files to open must be specified, but can be empty strings (to open all frames).
```

<a id="sym-513581"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetExtensionPriorityIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 111 · prototype

```
int32 FMoviePipelinePostRenderFileDisplayProcessor::GetExtensionPriorityIndex(const FString & InExtension) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513565)

Комментарий исходника

```
Gets the extension's priority according to the Output Type Priority Order list, or 10000 if the extension was not found. A lower index indicates
higher priority.
```

<a id="sym-513582"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetStartAndEndFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 114 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::GetStartAndEndFrames(const FString & InTemplatedPath,const TArray<FString> & InImagePaths,FFilesToOpen & InOutFilesToOpen) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513566)

Комментарий исходника

```
Gets the start and end frame of the images provided, based on the frame-templated path. The string and int-based frame numbers in InOutFilesToOpen are updated.
```

<a id="sym-513583"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::PersistOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 117 · prototype

```
void FMoviePipelinePostRenderFileDisplayProcessor::PersistOutputData(const TArray<FMoviePipelineOutputData> & InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513567)

Комментарий исходника

```
Persists the provided pipeline output data (one array entry per job) to disk at /Temp/MovieRenderPipeline/MostRecentOutputData.
```

<a id="sym-513584"></a>

## FMoviePipelinePostRenderFileDisplayProcessor::GetPersistedOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelinePostRenderFileDisplayProcessor.h, строка 123 · prototype

```
UMoviePipelineOutputDataContainer * FMoviePipelinePostRenderFileDisplayProcessor::GetPersistedOutputData()
```

[Разбор связанной реализации](symbols-0514.md#sym-513568)

Комментарий исходника

```
Gets the most recently persisted pipeline output data (see PersistOutputData()). Note that if data has not been persisted yet, this method
will still return a valid pointer to an output data container (however, it will not contain any file paths within it).
```

<a id="sym-513585"></a>

## UMoviePipelineQueueSubsystem::LoadQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 17 · function

```
bool UMoviePipelineQueueSubsystem::LoadQueue(UMoviePipelineQueue * QueueToLoad,const bool bPromptOnReplacingDirtyQueue)
```

AST · строки 17–68

```
19 Если (!QueueToLoad)
21   Возвращает false
24 Объявляет — UMoviePipelineQueue* Queue = GetQueue();
25 Если (!Queue)
27   Возвращает false
30 Если (bPromptOnReplacingDirtyQueue && IsQueueDirty())
32   Объявляет — const FText TitleText = LOCTEXT("UnsavedQueueWarningTitle", "Unsaved Changes to Queue");
33   Объявляет — const FText MessageText = LOCTEXT("UnsavedQueueWarningMessage", "The changes made to the current queue will be lost by importing another queue. Do you want to continue with this import?");
36   Объявляет — constexpr EAppReturnType::Type DefaultReturn = EAppReturnType::Yes;
38   Если (FMessageDialog::Open(EAppMsgType::YesNo, DefaultReturn, MessageText, TitleText) == EAppReturnType::No)
40     Возвращает false
44 Вызывает Queue->CopyFrom(QueueToLoad)
45 Вызывает Queue->SetQueueOrigin(QueueToLoad)
46 Вызывает Queue->SetIsDirty(false)
49 Перебор — for (UMoviePipelineExecutorJob* Job : Queue->GetJobs())
51   Если (ULevelSequence* LoadedSequence = Cast<ULevelSequence>(Job->Sequence.TryLoad()))
53     Объявляет — bool bShotsChanged = false;
54     Вызывает UMoviePipelineBlueprintLibrary::UpdateJobShotListFromSequence(LoadedSequence, Job, bShotsChanged)
56     Если (bShotsChanged)
58       Объявляет — FNotificationInfo Info(LOCTEXT("QueueShotsUpdated", "Shots have changed since the queue was saved, please resave the queue"));
59       Записывает в Info.ExpireDuration значение 5.0f
60       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
65 Вызывает OnQueueLoaded.Broadcast()
67 Возвращает true
```

<a id="sym-513586"></a>

## UMoviePipelineQueueSubsystem::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 70 · function

```
bool UMoviePipelineQueueSubsystem::IsQueueDirty() const
```

AST · строки 70–90

```
72 Объявляет — const UMoviePipelineQueue* Queue = GetQueue();
73 Если (!Queue)
75   Возвращает false
82 Объявляет — const bool bShouldCheckQueueOrigin = Queue->GetJobs().Num() > 0;
83 Объявляет — bool bHasNoQueueOrigin = false;
84 Если (bShouldCheckQueueOrigin)
86   Записывает в bHasNoQueueOrigin значение !Queue->GetQueueOrigin()
89 Возвращает bHasNoQueueOrigin || Queue->IsDirty()
```

<a id="sym-513587"></a>

## UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 92 · function

```
UMoviePipelineExecutorBase * UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutor(UMoviePipelineQueue * InQueue,TSubclassOf<UMoviePipelineExecutorBase> InExecutorType)
```

AST · строки 92–111

```
94 Если (!ensureMsgf(!IsRendering(), TEXT("RenderQueueWithExecutor cannot be called while already rendering!")))
96   Возвращает nullptr
99 Записывает в ActiveExecutor значение NewObject<UMoviePipelineExecutorBase>(this, InExecutorType)
101 Если (InQueue)
103   Вызывает RenderQueueInstanceWithExecutorInstance(InQueue, ActiveExecutor)
105 Иначе
107   Вызывает RenderQueueWithExecutorInstance(ActiveExecutor)
110 Возвращает ActiveExecutor
```

<a id="sym-513588"></a>

## UMoviePipelineQueueSubsystem::RenderQueueWithExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 113 · function

```
UMoviePipelineExecutorBase * UMoviePipelineQueueSubsystem::RenderQueueWithExecutor(TSubclassOf<UMoviePipelineExecutorBase> InExecutorType)
```

Возвращает результат RenderQueueInstanceWithExecutor с аргументами nullptr, InExecutorType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает RenderQueueInstanceWithExecutor(nullptr, InExecutorType)
```

<a id="sym-513589"></a>

## UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 118 · function

```
void UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutorInstance(UMoviePipelineQueue * InQueue,UMoviePipelineExecutorBase * InExecutor)
```

AST · строки 118–141

```
120 Если (!ensureMsgf(!IsRendering(), TEXT("RenderQueueWithExecutor cannot be called while already rendering!")))
122   Вызывает FFrame::KismetExecutionMessage(TEXT("Render already in progress."), ELogVerbosity::Error)
123   Завершает вызов без значения
126 Если (!InExecutor)
128   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid executor supplied."), ELogVerbosity::Error)
129   Завершает вызов без значения
132 Объявляет — ILevelSequenceEditorModule* LevelSequenceEditorModule = FModuleManager::GetModulePtr<ILevelSequenceEditorModule>("LevelSequenceEditor");
133 Если (LevelSequenceEditorModule)
135   Вызывает LevelSequenceEditorModule->OnComputePlaybackContext().AddUObject(this, &UMoviePipelineQueueSubsystem::OnSequencerContextBinding)
138 Записывает в ActiveExecutor значение InExecutor
139 Вызывает ActiveExecutor->OnExecutorFinished().AddUObject(this, &UMoviePipelineQueueSubsystem::OnExecutorFinished)
140 Вызывает ActiveExecutor->Execute(InQueue)
```

<a id="sym-513590"></a>

## UMoviePipelineQueueSubsystem::RenderQueueWithExecutorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 143 · function

```
void UMoviePipelineQueueSubsystem::RenderQueueWithExecutorInstance(UMoviePipelineExecutorBase * InExecutor)
```

AST · строки 143–146

```
145 Вызывает RenderQueueInstanceWithExecutorInstance(GetQueue(), InExecutor)
```

<a id="sym-513591"></a>

## UMoviePipelineQueueSubsystem::OnSequencerContextBinding

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 148 · function

```
void UMoviePipelineQueueSubsystem::OnSequencerContextBinding(bool & bAllowBinding)
```

AST · строки 148–154

```
150 Если (ActiveExecutor && ActiveExecutor->IsRendering())
152   Записывает в bAllowBinding значение false
```

<a id="sym-513592"></a>

## UMoviePipelineQueueSubsystem::OnExecutorFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQueueSubsystem.cpp, строка 156 · function

```
void UMoviePipelineQueueSubsystem::OnExecutorFinished(UMoviePipelineExecutorBase * InPipelineExecutor,bool bSuccess)
```

AST · строки 156–165

```
158 Объявляет — ILevelSequenceEditorModule* LevelSequenceEditorModule = FModuleManager::GetModulePtr<ILevelSequenceEditorModule>("LevelSequenceEditorModule");
159 Если (LevelSequenceEditorModule)
161   Вызывает LevelSequenceEditorModule->OnComputePlaybackContext().RemoveAll(this)
164 Записывает в ActiveExecutor значение nullptr
```

<a id="sym-513593"></a>

## FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 32 · function

```
void FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu(UToolMenu * InMenu)
```

AST · строки 32–89

```
34 Если (!InMenu)
36   Завершает вызов без значения
40 Объявляет — const TAttribute<FSlateIcon> ToolbarIconAttribute = TAttribute<FSlateIcon>::CreateLambda([]() { const EMovieGraphQuickRenderButtonMode ButtonMode = FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode(); const EMovieGraphQuickRenderMode QuickRenderMode = FMoviePipelineQuickRenderUIState::GetQuickRenderMode(); if (ButtonMode == EMovieGraphQuickRenderButtonMode::QuickRender) { return GetIconForQuickRenderMode(QuickRenderMode); } return FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode"); });
54 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Content");
56 Объявляет — const FToolMenuEntry QuickRenderLaunchButton = FToolMenuEntry::InitToolBarButton( "QuickRender", FUIAction( FExecuteAction::CreateStatic(&FMoviePipelineQuickRenderMenu::QuickRenderButtonPressed)), LOCTEXT("QuickRenderButtonName", "Quick Render"), TAttribute<FText>::Create( TAttribute<FText>::FGetter::CreateLambda([]() { return LOCTEXT("BeginQuickRender", "Begin Render\n\nThere are two modes to choose from:" "\n- Movie Render Queue. This uses the job(s) that are active in the Movie Render Queue editor as the source of the render." "\n\n- Quick Render. This performs a render without having to manually configure a queue and a graph. A typical quick render uses " "the current map and level sequence, the level sequence's playback range, and the viewport's look, to generate frames. Several different types of quick " "renders are available -- see the options drop-down."); }) ), ToolbarIconAttribute );
76 Вызывает Section.AddEntry(QuickRenderLaunchButton)
78 Объявляет — const FToolMenuEntry QuickRenderOptionsButton = FToolMenuEntry::InitComboButton( "QuickRenderOptions", FUIAction(), FOnGetContent::CreateStatic(&FMoviePipelineQuickRenderMenu::GenerateQuickRenderOptionsMenu), LOCTEXT("QuickRenderOptionsLabel", "Quick Render Options"), LOCTEXT("QuickRenderOptionsToolTip", "Quick Render Options"), TAttribute<FSlateIcon>(), true );
88 Вызывает Section.AddEntry(QuickRenderOptionsButton)
```

<a id="sym-513594"></a>

## FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu::__anon2d861f870102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 41 · function

```
FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu::__anon2d861f870102()
```

Лямбда AST · строки 41–51

```
40 Захват лямбды — []
42 Объявляет — const EMovieGraphQuickRenderButtonMode ButtonMode = FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode();
43 Объявляет — const EMovieGraphQuickRenderMode QuickRenderMode = FMoviePipelineQuickRenderUIState::GetQuickRenderMode();
45 Если (ButtonMode == EMovieGraphQuickRenderButtonMode::QuickRender)
47   Возвращает GetIconForQuickRenderMode(QuickRenderMode)
50 Возвращает FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode")
```

<a id="sym-513595"></a>

## FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu::__anon2d861f870202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 64 · function

```
FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu::__anon2d861f870202()
```

Лямбда AST · строки 64–71

```
63 Захват лямбды — []
65 Возвращает LOCTEXT("BeginQuickRender", "Begin Render\n\nThere are two modes to choose from:" "\n- Movie Render Queue. This uses the job(s) that are active in the Movie Render Queue editor as the source of the render." "\n\n- Quick Render. This performs a render without having to manually configure a queue and a graph. A typical quick render uses " "the current map and level sequence, the level sequence's playback range, and the viewport's look, to generate frames. Several different types of quick " "renders are available -- see the options drop-down.")
```

<a id="sym-513596"></a>

## FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 91 · function

```
void FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu()
```

AST · строки 91–97

```
93 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
95   Вызывает ToolMenus->RemoveEntry("LevelEditor.LevelEditorToolBar.AssetsToolBar", "Content", "QuickRender")
```

<a id="sym-513597"></a>

## FMoviePipelineQuickRenderMenu::LoadQuickRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 99 · function

```
void FMoviePipelineQuickRenderMenu::LoadQuickRenderSettings()
```

AST · строки 99–102

```
101 Вызывает InitQuickRenderModeSettingsFromMode(FMoviePipelineQuickRenderUIState::GetQuickRenderMode())
```

<a id="sym-513598"></a>

## FMoviePipelineQuickRenderMenu::QuickRenderButtonPressed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 104 · function

```
void FMoviePipelineQuickRenderMenu::QuickRenderButtonPressed()
```

AST · строки 104–138

```
106 Вызывает LoadQuickRenderSettings()
108 Если (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == EMovieGraphQuickRenderButtonMode::QuickRender)
111   Если (FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender())
113     Вызывает OpenQuickRenderSettingsWindow(FToolMenuContext())
115   Иначе
117     Объявляет — UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>();
118     Вызывает QuickRenderSubsystem->BeginQuickRender(FMoviePipelineQuickRenderUIState::GetQuickRenderMode(), QuickRenderModeSettings.Get())
121 Иначе
124   Если (FGlobalTabmanager::Get()->FindExistingLiveTab(IMovieRenderPipelineEditorModule::MoviePipelineQueueTabName))
126     Если (!UE::MovieRenderPipelineEditor::Private::PerformLocalRender())
128       Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("UnableToStartLocalRender", "Unable to start local render. Make sure a job is present in the queue, a render is not currently running, and an executor is specified in Project Settings."))
133   Иначе
135     Вызывает FGlobalTabmanager::Get()->TryInvokeTab(IMovieRenderPipelineEditorModule::MoviePipelineQueueTabName)
```

<a id="sym-513599"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderOptionsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 140 · function

```
TSharedRef<SWidget> FMoviePipelineQuickRenderMenu::GenerateQuickRenderOptionsMenu()
```

AST · строки 140–158

```
142 Объявляет — static const FName MenuName("MoviePipeline.QuickRenderOptionsMenu");
144 Вызывает LoadQuickRenderSettings()
146 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
148   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
150   Вызывает GenerateModesMenuSection(Menu)
151   Вызывает GenerateQuickRenderMenuSection(Menu)
152   Вызывает GenerateQuickRenderConfigurationMenuSection(Menu)
153   Вызывает GenerateOutputMenuSection(Menu)
154   Вызывает GenerateSettingsMenuSection(Menu)
157 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext())
```

<a id="sym-513600"></a>

## FMoviePipelineQuickRenderMenu::OpenQuickRenderSettingsWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 160 · function

```
void FMoviePipelineQuickRenderMenu::OpenQuickRenderSettingsWindow(const FToolMenuContext & InToolMenuContext)
```

AST · строки 160–232

```
162 Вызывает LoadQuickRenderSettings()
164 Если (const TSharedPtr<SWindow> SettingsWindow = WeakQuickRenderSettingsWindow.Pin())
166   Вызывает SettingsWindow->DrawAttention(FWindowDrawAttentionParameters())
167   Завершает вызов без значения
171 Вызывает FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode(FMoviePipelineQuickRenderUIState::GetQuickRenderMode())
174 Вызывает QuickRenderModes.Empty()
175 Объявляет — const UEnum* ModesEnum = StaticEnum<EMovieGraphQuickRenderMode>();
176 Цикл — for (int32 EnumIndex = 0; EnumIndex < ModesEnum->NumEnums() - 1; ++EnumIndex) // -1 to avoid MAX
178   Вызывает QuickRenderModes.Add(MakeShared<FName>(ModesEnum->GetNameByIndex(EnumIndex)))
182 Вызывает UpdateVariableAssignmentsForCurrentGraph()
184 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
185 Объявляет — FDetailsViewArgs DetailsViewArgs;
186 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
187 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение false
188 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
189 Записывает в DetailsViewArgs.bAllowSearch значение false
190 Записывает в DetailsViewArgs.ViewIdentifier значение "MoviePipelineQuickRenderSettings"
191 Записывает в DetailsViewArgs.bLockable значение false
194 Объявляет — const TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
195 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UMovieGraphQuickRenderModeSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphQuickRenderSettingsCustomization::MakeInstance))
198 Вызывает DetailsView->SetObject(QuickRenderModeSettings.Get())
200 Объявляет — const TSharedRef<SWindow> QuickRenderSettingsWindow = SNew(SWindow) .Title(LOCTEXT("QuickRenderSettingsWindow_Title", "Quick Render")) .SupportsMaximize(false) .ClientSize(FVector2D(600.f, 510.f)) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ GenerateQuickRenderSettingsWindowToolbar() ] + SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ];
221 Если (const TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow())
223   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(QuickRenderSettingsWindow, RootWindow.ToSharedRef())
225 Иначе
227   Вызывает FSlateApplication::Get().AddWindow(QuickRenderSettingsWindow)
230 Записывает в WeakDetailsPanel значение DetailsView
231 Записывает в WeakQuickRenderSettingsWindow значение QuickRenderSettingsWindow
```

<a id="sym-513601"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 234 · function

```
TSharedRef<SWidget> FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar()
```

AST · строки 234–324

```
236 Объявляет — auto GetWidgetForQuickRenderMode = [](TFunction<EMovieGraphQuickRenderMode()>&& GetQuickRenderMode) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin{0.0f, 0.0f, 5.0f, 0.0f}) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([GetQuickRenderMode]() { return GetIconForQuickRenderMode(GetQuickRenderMode()).GetIcon(); }) .DesiredSizeOverride(FVector2d(16, 16)) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text_Lambda([GetQuickRenderMode]() { return StaticEnum<EMovieGraphQuickRenderMode>()->GetDisplayNameTextByValue(static_cast<int64>(GetQuickRenderMode())); }) .ToolTipText_Lambda([GetQuickRenderMode]() { const UEnum* ModeEnum = StaticEnum<EMovieGraphQuickRenderMode>(); return ModeEnum->GetToolTipTextByIndex(ModeEnum->GetIndexByValue(static_cast<int64>(GetQuickRenderMode()))); }) ]; };
269 Объявляет — FToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
270 Вызывает ToolbarBuilder.BeginSection("Quick Render")
271 Вызывает ToolbarBuilder.AddWidget( SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&FMoviePipelineQuickRenderMenu::QuickRenderModes) .OnGenerateWidget_Lambda([GetWidgetForQuickRenderMode](TSharedPtr<FName> InItem) { return GetWidgetForQuickRenderMode([InItem]() { const int64 ModeValue = StaticEnum<EMovieGraphQuickRenderMode>()->GetValueByName(*InItem); return static_cast<EMovieGraphQuickRenderMode>(ModeValue); }); }) .OnSelectionChanged_Lambda([](TSharedPtr<FName> InSelectedItem, ESelectInfo::Type) { const EMovieGraphQuickRenderMode NewRenderMode = static_cast<EMovieGraphQuickRenderMode>( StaticEnum<EMovieGraphQuickRenderMode>()->GetValueByName(*InSelectedItem)); FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode(NewRenderMode); // Also inform the details panel of this change. It needs to display new settings for the chosen mode. if (const TSharedPtr<IDetailsView> DetailsPanel = WeakDetailsPanel.Pin()) { InitQuickRenderModeSettingsFromMode(NewRenderMode); UpdateVariableAssignmentsForCurrentGraph(); DetailsPanel->SetObject(QuickRenderModeSettings.Get()); } }) [ GetWidgetForQuickRenderMode([]() { return FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode(); }) ], NAME_None, false, HAlign_Left)
304 Вызывает ToolbarBuilder.AddWidget( SNew(SActionButton) .Text(LOCTEXT("QuickRenderSettingsWindow_QuickRenderButtonText", "Quick Render")) .Icon(FAppStyle::Get().GetBrush("LevelEditor.OpenCinematic")) .ActionButtonType(EActionButtonType::Primary) .OnClicked_Lambda([]() { // Sync the Setting window's mode to the toolbar mode. This is only done when a render is performed, not when the window is closed. FMoviePipelineQuickRenderUIState::SetQuickRenderMode(FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode()); UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>(); QuickRenderSubsystem->BeginQuickRender(FMoviePipelineQuickRenderUIState::GetQuickRenderMode(), QuickRenderModeSettings.Get()); return FReply::Handled(); }), NAME_None, false, HAlign_Right)
321 Вызывает ToolbarBuilder.EndSection()
323 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-513602"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 237 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302(TFunction<EMovieGraphQuickRenderMode()>&& GetQuickRenderMode)
```

Лямбда AST · строки 237–267

```
236 Захват лямбды — []
238 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin{0.0f, 0.0f, 5.0f, 0.0f}) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([GetQuickRenderMode]() { return GetIconForQuickRenderMode(GetQuickRenderMode()).GetIcon(); }) .DesiredSizeOverride(FVector2d(16, 16)) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text_Lambda([GetQuickRenderMode]() { return StaticEnum<EMovieGraphQuickRenderMode>()->GetDisplayNameTextByValue(static_cast<int64>(GetQuickRenderMode())); }) .ToolTipText_Lambda([GetQuickRenderMode]() { const UEnum* ModeEnum = StaticEnum<EMovieGraphQuickRenderMode>(); return ModeEnum->GetToolTipTextByIndex(ModeEnum->GetIndexByValue(static_cast<int64>(GetQuickRenderMode()))); }) ]
```

<a id="sym-513603"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 247 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870402()
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [GetQuickRenderMode]
248 Возвращает GetIconForQuickRenderMode(GetQuickRenderMode()).GetIcon()
```

<a id="sym-513604"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 257 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870502()
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [GetQuickRenderMode]
258 Возвращает StaticEnum<EMovieGraphQuickRenderMode>()->GetDisplayNameTextByValue(static_cast<int64>(GetQuickRenderMode()))
```

<a id="sym-513605"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 261 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870302::__anon2d861f870602()
```

Лямбда AST · строки 261–265

```
260 Захват лямбды — [GetQuickRenderMode]
262 Объявляет — const UEnum* ModeEnum = StaticEnum<EMovieGraphQuickRenderMode>();
264 Возвращает ModeEnum->GetToolTipTextByIndex(ModeEnum->GetIndexByValue(static_cast<int64>(GetQuickRenderMode())))
```

<a id="sym-513606"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 275 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870702(TSharedPtr<FName> InItem)
```

Лямбда AST · строки 275–281

```
274 Захват лямбды — [GetWidgetForQuickRenderMode]
276 Возвращает GetWidgetForQuickRenderMode([InItem]() { const int64 ModeValue = StaticEnum<EMovieGraphQuickRenderMode>()->GetValueByName(*InItem); return static_cast<EMovieGraphQuickRenderMode>(ModeValue); })
```

<a id="sym-513607"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870702::__anon2d861f870802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 277 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870702::__anon2d861f870802()
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [InItem]
278 Объявляет — const int64 ModeValue = StaticEnum<EMovieGraphQuickRenderMode>()->GetValueByName(*InItem);
279 Возвращает static_cast<EMovieGraphQuickRenderMode>(ModeValue)
```

<a id="sym-513608"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 283 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870902(TSharedPtr<FName> InSelectedItem, ESelectInfo::Type)
```

Лямбда AST · строки 283–296

```
282 Захват лямбды — []
284 Объявляет — const EMovieGraphQuickRenderMode NewRenderMode = static_cast<EMovieGraphQuickRenderMode>( StaticEnum<EMovieGraphQuickRenderMode>()->GetValueByName(*InSelectedItem));
286 Вызывает FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode(NewRenderMode)
289 Если (const TSharedPtr<IDetailsView> DetailsPanel = WeakDetailsPanel.Pin())
291   Вызывает InitQuickRenderModeSettingsFromMode(NewRenderMode)
292   Вызывает UpdateVariableAssignmentsForCurrentGraph()
294   Вызывает DetailsPanel->SetObject(QuickRenderModeSettings.Get())
```

<a id="sym-513609"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 299 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870a02()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode()
```

<a id="sym-513610"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 310 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar::__anon2d861f870b02()
```

Лямбда AST · строки 310–318

```
309 Захват лямбды — []
312 Вызывает FMoviePipelineQuickRenderUIState::SetQuickRenderMode(FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode())
314 Объявляет — UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>();
315 Вызывает QuickRenderSubsystem->BeginQuickRender(FMoviePipelineQuickRenderUIState::GetQuickRenderMode(), QuickRenderModeSettings.Get())
317 Возвращает FReply::Handled()
```

<a id="sym-513611"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 326 · function

```
void FMoviePipelineQuickRenderMenu::GenerateModesMenuSection(UToolMenu * InMenu)
```

AST · строки 326–361

```
328 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MoviePipelineQuickRenderModes", LOCTEXT("QuickRenderModesSection", "Modes"));
330 Объявляет — auto AddModeAction = [&Section](const FName& InName, const FText& InLabel, const FText& InToolTip, const FSlateIcon& InIcon, EMovieGraphQuickRenderButtonMode CheckedValue) { FToolUIAction NewAction; NewAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([CheckedValue](const FToolMenuContext&) { FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode(CheckedValue); QuickRenderModeSettings->PostEditChange(); }); NewAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; }); NewAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([CheckedValue](const FToolMenuContext&) { return (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); Section.AddMenuEntry(InName, InLabel, InToolTip, InIcon, NewAction, EUserInterfaceActionType::RadioButton); };
348 Вызывает AddModeAction( FName("QuickRender_MovieRenderQueueMode"), LOCTEXT("QuickRenderMode_MovieRenderQueueLabel", "Movie Render Queue"), LOCTEXT("QuickRenderMode_MovieRenderQueueToolTip", "Performs a render with the job(s) currently active in the Movie Render Queue editor."), FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode"), EMovieGraphQuickRenderButtonMode::NormalMovieRenderQueue)
355 Вызывает AddModeAction( FName("QuickRender_QuickRenderMode"), LOCTEXT("QuickRenderMode_QuickRenderLabel", "Quick Render"), LOCTEXT("QuickRenderMode_QuickRenderToolTip", "Performs a render using the Quick Render settings."), FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.QuickRenderMode"), EMovieGraphQuickRenderButtonMode::QuickRender)
```

<a id="sym-513612"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 331 · function

```
FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02(const FName& InName, const FText& InLabel, const FText& InToolTip, const FSlateIcon& InIcon, EMovieGraphQuickRenderButtonMode CheckedValue)
```

Лямбда AST · строки 331–346

```
330 Захват лямбды — [&Section]
332 Объявляет — FToolUIAction NewAction;
333 Записывает в NewAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([CheckedValue](const FToolMenuContext&) { FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode(CheckedValue); QuickRenderModeSettings->PostEditChange(); })
338 Записывает в NewAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; })
339 Записывает в NewAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([CheckedValue](const FToolMenuContext&) { return (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
345 Вызывает Section.AddMenuEntry(InName, InLabel, InToolTip, InIcon, NewAction, EUserInterfaceActionType::RadioButton)
```

<a id="sym-513613"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 334 · function

```
FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870d02(const FToolMenuContext&)
```

Лямбда AST · строки 334–337

```
333 Захват лямбды — [CheckedValue]
335 Вызывает FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode(CheckedValue)
336 Вызывает QuickRenderModeSettings->PostEditChange()
```

<a id="sym-513614"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 338 · function

```
FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870e02(const FToolMenuContext&)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает true
```

<a id="sym-513615"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 340 · function

```
FMoviePipelineQuickRenderMenu::GenerateModesMenuSection::__anon2d861f870c02::__anon2d861f870f02(const FToolMenuContext&)
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [CheckedValue]
341 Возвращает (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513616"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 363 · function

```
void FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection(UToolMenu * InMenu)
```

AST · строки 363–411

```
365 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MoviePipelineQuickRenderType", LOCTEXT("QuickRenderType", "Quick Render"));
367 Объявляет — auto AddQuickRenderModeAction = [&Section](const FName& InName, EMovieGraphQuickRenderMode CheckedValue) { const UEnum* ModeEnum = StaticEnum<EMovieGraphQuickRenderMode>(); const int32 ValueIndex = ModeEnum->GetIndexByValue(static_cast<int64>(CheckedValue)); const FText ActionTooltip = ModeEnum->GetToolTipTextByIndex(ValueIndex); const FText ActionLabel = ModeEnum->GetDisplayNameTextByIndex(ValueIndex); FToolUIAction NewAction; NewAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([CheckedValue](const FToolMenuContext&) { FMoviePipelineQuickRenderUIState::SetQuickRenderMode(CheckedValue); QuickRenderModeSettings->PostEditChange(); }); NewAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; }); NewAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([CheckedValue](const FToolMenuContext&) { return (FMoviePipelineQuickRenderUIState::GetQuickRenderMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); Section.AddMenuEntry(InName, ActionLabel, ActionTooltip, GetIconForQuickRenderMode(CheckedValue), NewAction, EUserInterfaceActionType::RadioButton); };
391 Вызывает AddQuickRenderModeAction( FName("QuickRender_CurrentSequence"), EMovieGraphQuickRenderMode::CurrentSequence)
395 Вызывает AddQuickRenderModeAction( FName("QuickRender_UseViewportCamera"), EMovieGraphQuickRenderMode::UseViewportCameraInSequence)
404 Вызывает AddQuickRenderModeAction( FName("QuickRender_CurrentViewport"), EMovieGraphQuickRenderMode::CurrentViewport)
408 Вызывает AddQuickRenderModeAction( FName("QuickRender_SelectedCameras"), EMovieGraphQuickRenderMode::SelectedCameras)
```

<a id="sym-513617"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 368 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002(const FName& InName, EMovieGraphQuickRenderMode CheckedValue)
```

Лямбда AST · строки 368–389

```
367 Захват лямбды — [&Section]
369 Объявляет — const UEnum* ModeEnum = StaticEnum<EMovieGraphQuickRenderMode>();
370 Объявляет — const int32 ValueIndex = ModeEnum->GetIndexByValue(static_cast<int64>(CheckedValue));
372 Объявляет — const FText ActionTooltip = ModeEnum->GetToolTipTextByIndex(ValueIndex);
373 Объявляет — const FText ActionLabel = ModeEnum->GetDisplayNameTextByIndex(ValueIndex);
375 Объявляет — FToolUIAction NewAction;
376 Записывает в NewAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([CheckedValue](const FToolMenuContext&) { FMoviePipelineQuickRenderUIState::SetQuickRenderMode(CheckedValue); QuickRenderModeSettings->PostEditChange(); })
381 Записывает в NewAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; })
382 Записывает в NewAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([CheckedValue](const FToolMenuContext&) { return (FMoviePipelineQuickRenderUIState::GetQuickRenderMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
388 Вызывает Section.AddMenuEntry(InName, ActionLabel, ActionTooltip, GetIconForQuickRenderMode(CheckedValue), NewAction, EUserInterfaceActionType::RadioButton)
```

<a id="sym-513618"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 377 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871102(const FToolMenuContext&)
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [CheckedValue]
378 Вызывает FMoviePipelineQuickRenderUIState::SetQuickRenderMode(CheckedValue)
379 Вызывает QuickRenderModeSettings->PostEditChange()
```

<a id="sym-513619"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 381 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871202(const FToolMenuContext&)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает true
```

<a id="sym-513620"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 383 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection::__anon2d861f871002::__anon2d861f871302(const FToolMenuContext&)
```

Лямбда AST · строки 383–387

```
382 Захват лямбды — [CheckedValue]
384 Возвращает (FMoviePipelineQuickRenderUIState::GetQuickRenderMode() == CheckedValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513621"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 413 · function

```
void FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection(UToolMenu * InMenu)
```

AST · строки 413–475

```
415 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MoviePipelineQuickRenderConfiguration", LOCTEXT("QuickRenderConfiguration", "Quick Render Configuration"));
417 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "QuickRenderConfiguration", SNew(SBox) .Padding(FMargin(16.f, 3.f)) [ SNew(SRichTextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Subdued") .Text_Lambda([]() { // Generate "Configuration" text const FText GraphName = !QuickRenderModeSettings->GraphPreset.IsNull() ? FText::FromString(QuickRenderModeSettings->GraphPreset.GetAssetName()) : LOCTEXT("QuickRenderConfigMenu_InvalidGraph", "Invalid"); // Generate "After Render" text const FText AfterRender = (QuickRenderModeSettings->PostRenderBehavior == EMoviePipelinePostRenderActionType::PlayRenderOutput) ? LOCTEXT("QuickRenderConfigMenu_PlayRenderOutput", "Play Render Output") : LOCTEXT("QuickRenderConfigMenu_DoNothing", "Do Nothing"); // Generate "Viewport Look" text const EMovieGraphQuickRenderViewportLookFlags ViewportLookFlags = static_cast<EMovieGraphQuickRenderViewportLookFlags>(QuickRenderModeSettings->ViewportLookFlags); TArray<FText> ViewportFlags; if (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::Ocio)) { ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_OCIO", "OCIO")); } if (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::ShowFlags)) { ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_ShowFlags", "Show Flags")); } if (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::ViewMode)) { ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_ViewMode", "View Mode")); } if (ViewportLookFlags == EMovieGraphQuickRenderViewportLookFlags::None) { ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_DontApply", "Don't Apply")); } // Generate "Sequencer Frame Range" text const FText SequencerFrameRange = StaticEnum<EMovieGraphQuickRenderFrameRangeType>()->GetDisplayNameTextByValue(static_cast<int64>(QuickRenderModeSettings->FrameRangeType)); // TODO: Add in graph variables summary as well (although this might make a summary that's too long in some cases) FText ConfigurationSummaryText = FText::Format( LOCTEXT("QuickRenderConfigurationSummary", "Configuration: <RichTextBlock.BoldHighlight>{0}</>\nAfter Render: {1}\nApply Viewport Look: {2}\nSequencer Frame Range: {3}"), { GraphName, AfterRender, FText::Join(LOCTEXT("CommaDelim", ", "), ViewportFlags), SequencerFrameRange, }); return ConfigurationSummaryText; }) .LineHeightPercentage(1.3f) ], FText::GetEmpty() ))
```

<a id="sym-513622"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection::__anon2d861f871402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 425 · function

```
FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection::__anon2d861f871402()
```

Лямбда AST · строки 425–470

```
424 Захват лямбды — []
427 Объявляет — const FText GraphName = !QuickRenderModeSettings->GraphPreset.IsNull() ? FText::FromString(QuickRenderModeSettings->GraphPreset.GetAssetName()) : LOCTEXT("QuickRenderConfigMenu_InvalidGraph", "Invalid");
432 Объявляет — const FText AfterRender = (QuickRenderModeSettings->PostRenderBehavior == EMoviePipelinePostRenderActionType::PlayRenderOutput) ? LOCTEXT("QuickRenderConfigMenu_PlayRenderOutput", "Play Render Output") : LOCTEXT("QuickRenderConfigMenu_DoNothing", "Do Nothing");
437 Объявляет — const EMovieGraphQuickRenderViewportLookFlags ViewportLookFlags = static_cast<EMovieGraphQuickRenderViewportLookFlags>(QuickRenderModeSettings->ViewportLookFlags);
438 Объявляет — TArray<FText> ViewportFlags;
439 Если (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::Ocio))
441   Вызывает ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_OCIO", "OCIO"))
443 Если (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::ShowFlags))
445   Вызывает ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_ShowFlags", "Show Flags"))
447 Если (EnumHasAnyFlags(ViewportLookFlags, EMovieGraphQuickRenderViewportLookFlags::ViewMode))
449   Вызывает ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_ViewMode", "View Mode"))
451 Если (ViewportLookFlags == EMovieGraphQuickRenderViewportLookFlags::None)
453   Вызывает ViewportFlags.Add(LOCTEXT("QuickRenderConfigMenu_DontApply", "Don't Apply"))
457 Объявляет — const FText SequencerFrameRange = StaticEnum<EMovieGraphQuickRenderFrameRangeType>()->GetDisplayNameTextByValue(static_cast<int64>(QuickRenderModeSettings->FrameRangeType));
460 Объявляет — FText ConfigurationSummaryText = FText::Format( LOCTEXT("QuickRenderConfigurationSummary", "Configuration: <RichTextBlock.BoldHighlight>{0}</>\nAfter Render: {1}\nApply Viewport Look: {2}\nSequencer Frame Range: {3}"), { GraphName, AfterRender, FText::Join(LOCTEXT("CommaDelim", ", "), ViewportFlags), SequencerFrameRange, });
469 Возвращает ConfigurationSummaryText
```

<a id="sym-513623"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 477 · function

```
void FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection(UToolMenu * InMenu)
```

AST · строки 477–523

```
480 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MoviePipelineQuickRenderOutput", LOCTEXT("QuickRenderOutput", "Output"));
481 Записывает в Section.Visibility значение TAttribute<EVisibility>::CreateLambda([]() -> EVisibility { return (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == EMovieGraphQuickRenderButtonMode::QuickRender) ? EVisibility::Visible : EVisibility::Collapsed; })
490 Объявляет — FToolUIAction PlayLastRenderAction;
491 Записывает в PlayLastRenderAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext&) { UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>(); QuickRenderSubsystem->PlayLastRender(); })
496 Записывает в PlayLastRenderAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>(); return QuickRenderSubsystem->CanPlayLastRender(); })
501 Вызывает Section.AddMenuEntry( "QuickRender_PlayLastRender", LOCTEXT("QuickRender_PlayLastRenderLabel", "Play Last Render"), LOCTEXT("QuickRender_PlayLastRenderToolTip", "Play the media from the last time that Quick Render ran."), FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.PlayLastRender"), PlayLastRenderAction)
510 Объявляет — FToolUIAction OpenOutputDirectoryAction;
511 Записывает в OpenOutputDirectoryAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext&) { UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>(); QuickRenderSubsystem->OpenOutputDirectory(QuickRenderModeSettings.Get()); })
516 Записывает в OpenOutputDirectoryAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; })
517 Вызывает Section.AddMenuEntry( "QuickRender_OpenOutputDirectory", LOCTEXT("QuickRender_OpenOutputDirectoryLabel", "Open Output Directory"), LOCTEXT("QuickRender_OpenOutputDirectoryToolTip", "Open the output directory that Quick Render is currently configured to save media into."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen"), OpenOutputDirectoryAction)
```

<a id="sym-513624"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 482 · function

```
EVisibility FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871502()
```

Лямбда AST · строки 482–486

```
481 Захват лямбды — []
483 Возвращает (FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode() == EMovieGraphQuickRenderButtonMode::QuickRender) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-513625"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 492 · function

```
FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871602(const FToolMenuContext&)
```

Лямбда AST · строки 492–495

```
491 Захват лямбды — []
493 Объявляет — UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>();
494 Вызывает QuickRenderSubsystem->PlayLastRender()
```

<a id="sym-513626"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 497 · function

```
FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871702(const FToolMenuContext&)
```

Лямбда AST · строки 497–500

```
496 Захват лямбды — []
498 Объявляет — UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>();
499 Возвращает QuickRenderSubsystem->CanPlayLastRender()
```

<a id="sym-513627"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 512 · function

```
FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871802(const FToolMenuContext&)
```

Лямбда AST · строки 512–515

```
511 Захват лямбды — []
513 Объявляет — UMovieGraphQuickRenderSubsystem* QuickRenderSubsystem = GEditor->GetEditorSubsystem<UMovieGraphQuickRenderSubsystem>();
514 Вызывает QuickRenderSubsystem->OpenOutputDirectory(QuickRenderModeSettings.Get())
```

<a id="sym-513628"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 516 · function

```
FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection::__anon2d861f871902(const FToolMenuContext&)
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — []
516 Возвращает true
```

<a id="sym-513629"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 525 · function

```
void FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection(UToolMenu * InMenu)
```

AST · строки 525–561

```
527 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MoviePipelineQuickRenderSettings");
529 Вызывает Section.AddSeparator("SettingsSeparator")
531 Объявляет — FToolUIAction ShowSettingsAction;
532 Записывает в ShowSettingsAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext&) { FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender(!FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender()); QuickRenderModeSettings->PostEditChange(); })
537 Записывает в ShowSettingsAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; })
538 Записывает в ShowSettingsAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext&) { return FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
544 Вызывает Section.AddMenuEntry( "QuickRender_ShowSettingsBefore", LOCTEXT("QuickRender_ShowSettingsBeforeLabel", "Show Settings Before Quick Render"), LOCTEXT("QuickRender_ShowSettingsBeforeToolTip", "Show the quick render settings before starting a quick render."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.OpenInExternalEditor"), ShowSettingsAction, EUserInterfaceActionType::ToggleButton)
552 Объявляет — FToolUIAction OpenSettingsAction;
553 Записывает в OpenSettingsAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&FMoviePipelineQuickRenderMenu::OpenQuickRenderSettingsWindow)
554 Записывает в OpenSettingsAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return true; })
555 Вызывает Section.AddMenuEntry( "QuickRender_OpenSettings", LOCTEXT("QuickRender_OpenSettingsLabel", "Quick Render Settings"), LOCTEXT("QuickRender_OpenSettingsToolTip", "Open the quick render settings."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings"), OpenSettingsAction)
```

<a id="sym-513630"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 533 · function

```
FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871a02(const FToolMenuContext&)
```

Лямбда AST · строки 533–536

```
532 Захват лямбды — []
534 Вызывает FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender(!FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender())
535 Вызывает QuickRenderModeSettings->PostEditChange()
```

<a id="sym-513631"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 537 · function

```
FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871b02(const FToolMenuContext&)
```

Лямбда AST · строки 537–537

```
537 Захват лямбды — []
537 Возвращает true
```

<a id="sym-513632"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 539 · function

```
FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871c02(const FToolMenuContext&)
```

Лямбда AST · строки 539–543

```
538 Захват лямбды — []
540 Возвращает FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513633"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 554 · function

```
FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection::__anon2d861f871d02(const FToolMenuContext&)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Возвращает true
```

<a id="sym-513634"></a>

## FMoviePipelineQuickRenderMenu::GetIconForQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 563 · function

```
FSlateIcon FMoviePipelineQuickRenderMenu::GetIconForQuickRenderMode(const EMovieGraphQuickRenderMode QuickRenderMode)
```

AST · строки 563–578

```
565 Выбор ветви — switch(QuickRenderMode)
567   Ветка EMovieGraphQuickRenderMode::CurrentSequence
568     Возвращает FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.CurrentSequenceMode")
569   Ветка EMovieGraphQuickRenderMode::CurrentViewport
570     Возвращает FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.CurrentViewportMode")
571   Ветка EMovieGraphQuickRenderMode::SelectedCameras
572     Возвращает FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.SelectedCamerasMode")
573   Ветка EMovieGraphQuickRenderMode::UseViewportCameraInSequence
574     Возвращает FSlateIcon(FMovieRenderPipelineStyle::Get().GetStyleSetName(), "MovieRenderPipeline.QuickRender.Icon.ViewportCameraInSequenceMode")
575   Ветка default
576     Возвращает FSlateIcon()
```

<a id="sym-513635"></a>

## FMoviePipelineQuickRenderMenu::InitQuickRenderModeSettingsFromMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 580 · function

```
void FMoviePipelineQuickRenderMenu::InitQuickRenderModeSettingsFromMode(const EMovieGraphQuickRenderMode QuickRenderMode)
```

AST · строки 580–583

```
582 Записывает в QuickRenderModeSettings значение TStrongObjectPtr(UMovieGraphQuickRenderSettings::GetSavedQuickRenderModeSettings(QuickRenderMode))
```

<a id="sym-513636"></a>

## FMoviePipelineQuickRenderMenu::UpdateVariableAssignmentsForCurrentGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.cpp, строка 585 · function

```
void FMoviePipelineQuickRenderMenu::UpdateVariableAssignmentsForCurrentGraph()
```

AST · строки 585–588

```
587 Вызывает MoviePipeline::RefreshVariableAssignments(QuickRenderModeSettings->GraphPreset.LoadSynchronous(), QuickRenderModeSettings->GraphVariableAssignments, QuickRenderModeSettings.Get())
```

<a id="sym-513637"></a>

## FMoviePipelineQuickRenderMenu::FMoviePipelineQuickRenderMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 18 · prototype

```
FMoviePipelineQuickRenderMenu::FMoviePipelineQuickRenderMenu()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513638"></a>

## FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 21 · prototype

```
void FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513593)

Комментарий исходника

```
Adds the Quick Render button to the specified tool menu.
```

<a id="sym-513639"></a>

## FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 24 · prototype

```
void FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513596)

Комментарий исходника

```
Removes the Quick Render button from level editor toolbar.
```

<a id="sym-513640"></a>

## FMoviePipelineQuickRenderMenu::LoadQuickRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 27 · prototype

```
void FMoviePipelineQuickRenderMenu::LoadQuickRenderSettings()
```

[Разбор связанной реализации](symbols-0514.md#sym-513597)

<a id="sym-513641"></a>

## FMoviePipelineQuickRenderMenu::QuickRenderButtonPressed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 29 · prototype

```
void FMoviePipelineQuickRenderMenu::QuickRenderButtonPressed()
```

[Разбор связанной реализации](symbols-0514.md#sym-513598)

<a id="sym-513642"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderOptionsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 31 · prototype

```
TSharedRef<SWidget> FMoviePipelineQuickRenderMenu::GenerateQuickRenderOptionsMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513599)

<a id="sym-513643"></a>

## FMoviePipelineQuickRenderMenu::OpenQuickRenderSettingsWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 32 · prototype

```
void FMoviePipelineQuickRenderMenu::OpenQuickRenderSettingsWindow(const FToolMenuContext & InToolMenuContext)
```

[Разбор связанной реализации](symbols-0514.md#sym-513600)

<a id="sym-513644"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 33 · prototype

```
TSharedRef<SWidget> FMoviePipelineQuickRenderMenu::GenerateQuickRenderSettingsWindowToolbar()
```

[Разбор связанной реализации](symbols-0514.md#sym-513601)

<a id="sym-513645"></a>

## FMoviePipelineQuickRenderMenu::GenerateModesMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 35 · prototype

```
void FMoviePipelineQuickRenderMenu::GenerateModesMenuSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513611)

<a id="sym-513646"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 36 · prototype

```
void FMoviePipelineQuickRenderMenu::GenerateQuickRenderMenuSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513616)

<a id="sym-513647"></a>

## FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 37 · prototype

```
void FMoviePipelineQuickRenderMenu::GenerateQuickRenderConfigurationMenuSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513621)

<a id="sym-513648"></a>

## FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 38 · prototype

```
void FMoviePipelineQuickRenderMenu::GenerateOutputMenuSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513623)

<a id="sym-513649"></a>

## FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 39 · prototype

```
void FMoviePipelineQuickRenderMenu::GenerateSettingsMenuSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0514.md#sym-513629)

<a id="sym-513650"></a>

## FMoviePipelineQuickRenderMenu::GetIconForQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 41 · prototype

```
FSlateIcon FMoviePipelineQuickRenderMenu::GetIconForQuickRenderMode(EMovieGraphQuickRenderMode QuickRenderMode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513634)

<a id="sym-513651"></a>

## FMoviePipelineQuickRenderMenu::InitQuickRenderModeSettingsFromMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 44 · prototype

```
void FMoviePipelineQuickRenderMenu::InitQuickRenderModeSettingsFromMode(const EMovieGraphQuickRenderMode QuickRenderMode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513635)

Комментарий исходника

```
Populates the QuickRenderModeSettings member with the settings for the provided mode.
```

<a id="sym-513652"></a>

## FMoviePipelineQuickRenderMenu::UpdateVariableAssignmentsForCurrentGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderMenu.h, строка 47 · prototype

```
void FMoviePipelineQuickRenderMenu::UpdateVariableAssignmentsForCurrentGraph()
```

[Разбор связанной реализации](symbols-0514.md#sym-513636)

Комментарий исходника

```
Updates the variable assignments for the graph preset in the currently active mode.
```

<a id="sym-513653"></a>

## FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 7 · function

```
EMovieGraphQuickRenderButtonMode FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode()
```

AST · строки 7–13

```
9 Объявляет — constexpr EMovieGraphQuickRenderButtonMode DefaultButtonMode = EMovieGraphQuickRenderButtonMode::QuickRender;
11 Возвращает static_cast<EMovieGraphQuickRenderButtonMode>( GConfig->GetIntOrDefault(QuickRenderIniSection, QuickRenderIniSettingName_ButtonMode, static_cast<int32>(DefaultButtonMode), GEditorPerProjectIni))
```

<a id="sym-513654"></a>

## FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 15 · function

```
void FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode(const EMovieGraphQuickRenderButtonMode NewButtonMode)
```

AST · строки 15–18

```
17 Вызывает GConfig->SetInt(QuickRenderIniSection, QuickRenderIniSettingName_ButtonMode, static_cast<int32>(NewButtonMode), GEditorPerProjectIni)
```

<a id="sym-513655"></a>

## FMoviePipelineQuickRenderUIState::GetQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 20 · function

```
EMovieGraphQuickRenderMode FMoviePipelineQuickRenderUIState::GetQuickRenderMode()
```

AST · строки 20–26

```
22 Объявляет — constexpr EMovieGraphQuickRenderMode DefaultMode = EMovieGraphQuickRenderMode::CurrentSequence;
24 Возвращает static_cast<EMovieGraphQuickRenderMode>( GConfig->GetIntOrDefault(QuickRenderIniSection, QuickRenderIniSettingName_Mode, static_cast<int32>(DefaultMode), GEditorPerProjectIni))
```

<a id="sym-513656"></a>

## FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 28 · function

```
EMovieGraphQuickRenderMode FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode()
```

AST · строки 28–31

```
30 Возвращает WindowRenderMode
```

<a id="sym-513657"></a>

## FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 33 · function

```
void FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode(const EMovieGraphQuickRenderMode NewMode)
```

Выполняет присваивание WindowRenderMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в WindowRenderMode значение NewMode
```

<a id="sym-513658"></a>

## FMoviePipelineQuickRenderUIState::SetQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 38 · function

```
void FMoviePipelineQuickRenderUIState::SetQuickRenderMode(const EMovieGraphQuickRenderMode NewMode)
```

AST · строки 38–41

```
40 Вызывает GConfig->SetInt(QuickRenderIniSection, QuickRenderIniSettingName_Mode, static_cast<int32>(NewMode), GEditorPerProjectIni)
```

<a id="sym-513659"></a>

## FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 43 · function

```
bool FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender()
```

AST · строки 43–48

```
45 Объявляет — constexpr bool bDefaultShowSettingsBeforeRender = false;
47 Возвращает GConfig->GetBoolOrDefault(QuickRenderIniSection, QuickRenderIniSettingName_ShowSettingsBeforeQuickRender, bDefaultShowSettingsBeforeRender, GEditorPerProjectIni)
```

<a id="sym-513660"></a>

## FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.cpp, строка 50 · function

```
void FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender(const bool bNewValue)
```

Передаёт управление GConfig->SetInt с аргументами QuickRenderIniSection, QuickRenderIniSettingName_ShowSettingsBeforeQuickRender, bNewValue, GEditorPerProjectIni. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает GConfig->SetInt(QuickRenderIniSection, QuickRenderIniSettingName_ShowSettingsBeforeQuickRender, bNewValue, GEditorPerProjectIni)
```

<a id="sym-513661"></a>

## FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 17 · prototype

```
EMovieGraphQuickRenderButtonMode FMoviePipelineQuickRenderUIState::GetQuickRenderButtonMode()
```

[Разбор связанной реализации](symbols-0514.md#sym-513653)

Комментарий исходника

```
Gets the mode that the Quick Render button is currently in.
```

<a id="sym-513662"></a>

## FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 20 · prototype

```
void FMoviePipelineQuickRenderUIState::SetQuickRenderButtonMode(const EMovieGraphQuickRenderButtonMode NewButtonMode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513654)

Комментарий исходника

```
Sets the mode that the Quick Render button is currently using.
```

<a id="sym-513663"></a>

## FMoviePipelineQuickRenderUIState::GetQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 26 · prototype

```
EMovieGraphQuickRenderMode FMoviePipelineQuickRenderUIState::GetQuickRenderMode()
```

[Разбор связанной реализации](symbols-0514.md#sym-513655)

Комментарий исходника

```
Gets the mode that Quick Render will use when starting a new render. Sometimes called the "system" render mode, as opposed to the "window"
render mode (see GetWindowQuickRenderMode()).
```

<a id="sym-513664"></a>

## FMoviePipelineQuickRenderUIState::SetQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 29 · prototype

```
void FMoviePipelineQuickRenderUIState::SetQuickRenderMode(const EMovieGraphQuickRenderMode NewMode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513658)

Комментарий исходника

```
Sets the mode that Quick Render will use when starting a new render.
```

<a id="sym-513665"></a>

## FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 36 · prototype

```
EMovieGraphQuickRenderMode FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode()
```

[Разбор связанной реализации](symbols-0514.md#sym-513656)

Комментарий исходника

```
Gets the render mode that the Quick Render settings window currently displays. This is different than GetQuickRenderMode(), or the "system"
render mode. When the settings window opens, this mode is independent of the system render mode. When a render starts, the window mode is
copied to the system render mode. This setting is transient and not persisted across editor sessions.
```

<a id="sym-513666"></a>

## FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 39 · prototype

```
void FMoviePipelineQuickRenderUIState::SetWindowQuickRenderMode(const EMovieGraphQuickRenderMode NewMode)
```

[Разбор связанной реализации](symbols-0514.md#sym-513657)

Комментарий исходника

```
Sets the "window" render mode. See notes on GetWindowQuickRenderMode().
```

<a id="sym-513667"></a>

## FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 42 · prototype

```
bool FMoviePipelineQuickRenderUIState::GetShouldShowSettingsBeforeRender()
```

[Разбор связанной реализации](symbols-0514.md#sym-513659)

Комментарий исходника

```
Gets whether Quick Render should show the Settings dialog before a render starts.
```

<a id="sym-513668"></a>

## FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MoviePipelineQuickRenderUIState.h, строка 45 · prototype

```
void FMoviePipelineQuickRenderUIState::SetShouldShowSettingsBeforeRender(const bool bNewValue)
```

[Разбор связанной реализации](symbols-0514.md#sym-513660)

Комментарий исходника

```
Sets whether Quick Render should show the Settings dialog before a render starts.
```

<a id="sym-513669"></a>

## __anon771efca20111::SpawnMovieRenderPipelineTab

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 58 · function

```
TSharedRef<SDockTab> __anon771efca20111::SpawnMovieRenderPipelineTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 58–67

```
60 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMoviePipelineConfigTabContent) ];
66 Возвращает NewTab
```

<a id="sym-513670"></a>

## __anon771efca20111::SpawnMoviePipelineQueueTab

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 69 · function

```
TSharedRef<SDockTab> __anon771efca20111::SpawnMoviePipelineQueueTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 69–78

```
71 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMoviePipelineQueueTabContent) ];
77 Возвращает NewTab
```

<a id="sym-513671"></a>

## __anon771efca20111::RegisterTabImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 80 · function

```
void __anon771efca20111::RegisterTabImpl()
```

AST · строки 80–97

```
90 Объявляет — FTabSpawnerEntry& MRPQueueTabSpawner = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(IMovieRenderPipelineEditorModule::MoviePipelineQueueTabName, FOnSpawnTab::CreateStatic(SpawnMoviePipelineQueueTab));
92 Вызывает MRPQueueTabSpawner .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .SetDisplayName(IMovieRenderPipelineEditorModule::MoviePipelineQueueTabLabel) .SetTooltipText(LOCTEXT("MovieRenderPipelineQueueTab_Tooltip", "Open the Movie Render Queue to render Sequences to disk at a higher quality than realtime allows.")) .SetIcon(FSlateIcon(FMovieRenderPipelineStyle::StyleName, "MovieRenderPipeline.TabIcon"))
```

<a id="sym-513672"></a>

## FMovieRenderPipelineEditorModule::RegisterSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 101 · function

```
void FMovieRenderPipelineEditorModule::RegisterSettings()
```

AST · строки 101–110

```
103 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
105 Вызывает SettingsModule.RegisterSettings("Project", "Plugins", "Movie Render Pipeline", LOCTEXT("ProjectSettings_Label", "Movie Render Pipeline"), LOCTEXT("ProjectSettings_Description", "Configure project-wide defaults for the movie render pipeline."), GetMutableDefault<UMovieRenderPipelineProjectSettings>() )
```

<a id="sym-513673"></a>

## FMovieRenderPipelineEditorModule::UnregisterSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 112 · function

```
void FMovieRenderPipelineEditorModule::UnregisterSettings()
```

AST · строки 112–121

```
114 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
115 Если (SettingsModule)
117   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Movie Render Pipeline")
120 Вызывает IConsoleManager::Get().UnregisterConsoleObject(TEXT("MovieRenderPipeline.TestRenderSequence"))
```

<a id="sym-513674"></a>

## FMovieRenderPipelineRenderer::RenderMovie

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 125 · function

```
void FMovieRenderPipelineRenderer::RenderMovie(UMovieSceneSequence * InSequence,const TArray<UMovieSceneCinematicShotSection * > & InSections)
```

AST · строки 125–194

```
127 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
128 Вызывает check(ActiveQueue)
130 Объявляет — UMoviePipelineExecutorJob* ActiveJob = nullptr;
131 Перебор — for (UMoviePipelineExecutorJob* Job : ActiveQueue->GetJobs())
133   Если (Job->Sequence == FSoftObjectPath(InSequence))
135     Записывает в ActiveJob значение Job
136     Выходит из ближайшего цикла или switch — break;
140 Если (!ActiveJob)
142   Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("CreateJob_Transaction", "Add {0}|plural(one=Job, other=Jobs)"), 1))
144   Записывает в ActiveJob значение UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence(ActiveQueue, Cast<ULevelSequence>(InSequence))
145   Вызывает UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob(ActiveJob)
148 Объявляет — TArray<FString> SequenceNames;
149 Перебор — for (UMovieSceneCinematicShotSection* ShotSection : InSections)
151   Если (ShotSection && ShotSection->GetSequence())
153     Вызывает SequenceNames.Add(ShotSection->GetSequence()->GetName())
157 Если (!GEditor->IsTransactionActive())
159   Вызывает GEditor->BeginTransaction(LOCTEXT("ModifyJob_Transaction", "Modifying shots in existing job"))
162 Вызывает ActiveJob->Modify()
164 Перебор — for (UMoviePipelineExecutorShot* Shot : ActiveJob->ShotInfo)
167   Если (Shot)
169     Если (SequenceNames.Num() == 0)
171       Записывает в Shot->bEnabled значение true
173     Иначе
175       Записывает в Shot->bEnabled значение false
176       Перебор — for (const FString& SequenceName : SequenceNames)
178         Если (Shot->OuterName.Contains(SequenceName))
180           Записывает в Shot->bEnabled значение true
181           Выходит из ближайшего цикла или switch — break;
188 Если (GEditor->IsTransactionActive())
190   Вызывает GEditor->EndTransaction()
193 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(IMovieRenderPipelineEditorModule::MoviePipelineQueueTabName)
```

<a id="sym-513675"></a>

## FMovieRenderPipelineRenderer::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 196 · function

```
FString FMovieRenderPipelineRenderer::GetDisplayName() const
```

Возвращает результат IMovieRenderPipelineEditorModule::MoviePipelineQueueTabLabel.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает IMovieRenderPipelineEditorModule::MoviePipelineQueueTabLabel.ToString()
```

<a id="sym-513676"></a>

## FMovieRenderPipelineEditorModule::RegisterMovieRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 199 · function

```
void FMovieRenderPipelineEditorModule::RegisterMovieRenderer()
```

AST · строки 199–204

```
201 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
203 Записывает в MovieRendererDelegate значение SequencerModule.RegisterMovieRenderer(TUniquePtr<IMovieRendererInterface>(new FMovieRenderPipelineRenderer))
```

<a id="sym-513677"></a>

## FMovieRenderPipelineEditorModule::UnregisterMovieRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 206 · function

```
void FMovieRenderPipelineEditorModule::UnregisterMovieRenderer()
```

AST · строки 206–213

```
208 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
209 Если (SequencerModule)
211   Вызывает SequencerModule->UnregisterMovieRenderer(MovieRendererDelegate)
```

<a id="sym-513678"></a>

## FMovieRenderPipelineEditorModule::RegisterTypeCustomizations

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 215 · function

```
void FMovieRenderPipelineEditorModule::RegisterTypeCustomizations()
```

AST · строки 215–224

```
217 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
219 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FMoviePipelineConsoleVariableEntry::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FConsoleVariablesDetailsCustomization::MakeInstance))
222 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FMovieGraphNamedResolution::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphNamedResolutionCustomization::MakeInstance))
```

<a id="sym-513679"></a>

## FMovieRenderPipelineEditorModule::UnregisterTypeCustomizations

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 226 · function

```
void FMovieRenderPipelineEditorModule::UnregisterTypeCustomizations()
```

AST · строки 226–237

```
228 Если (UObjectInitialized())
230   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
231   Если (PropertyModule)
233     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FMoviePipelineConsoleVariableEntry::StaticStruct()->GetFName())
234     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FMovieGraphNamedResolution::StaticStruct()->GetFName())
```

<a id="sym-513680"></a>

## FMovieRenderPipelineEditorModule::RegisterToolbarItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 239 · function

```
void FMovieRenderPipelineEditorModule::RegisterToolbarItem()
```

AST · строки 239–246

```
241 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AssetsToolBar");
243 Вызывает UnregisterToolbarItem()
245 Вызывает FMoviePipelineQuickRenderMenu::AddQuickRenderButtonToToolMenu(Menu)
```

<a id="sym-513681"></a>

## FMovieRenderPipelineEditorModule::UnregisterToolbarItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 248 · function

```
void FMovieRenderPipelineEditorModule::UnregisterToolbarItem()
```

Передаёт управление FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает FMoviePipelineQuickRenderMenu::RemoveQuickRenderButtonToolMenu()
```

<a id="sym-513682"></a>

## FMovieRenderPipelineEditorModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 253 · function

```
void FMovieRenderPipelineEditorModule::StartupModule()
```

AST · строки 253–274

```
256 Вызывает FMovieRenderPipelineStyle::Get()
257 Вызывает FMoviePipelineCommands::Register()
259 Вызывает RegisterTabImpl()
260 Вызывает RegisterSettings()
261 Вызывает RegisterTypeCustomizations()
262 Вызывает RegisterMovieRenderer()
263 Вызывает RegisterToolbarItem()
265 Записывает в GraphPanelPinFactory значение MakeShared<FMovieGraphPanelPinFactory>()
266 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
269 Объявляет — const FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
270 Записывает в JobNameEditSink значение MakeShared<FMoviePipelineJobNameEditSink>()
271 Записывает в ShotNameEditSink значение MakeShared<FMoviePipelineShotNameEditSink>()
272 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->RegisterObjectNameEditSink(JobNameEditSink.ToSharedRef())
273 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->RegisterObjectNameEditSink(ShotNameEditSink.ToSharedRef())
```

<a id="sym-513683"></a>

## FMovieRenderPipelineEditorModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.cpp, строка 276 · function

```
void FMovieRenderPipelineEditorModule::ShutdownModule()
```

AST · строки 276–302

```
278 Вызывает UnregisterToolbarItem()
279 Вызывает UnregisterMovieRenderer()
280 Вызывает UnregisterTypeCustomizations()
281 Вызывает UnregisterSettings()
282 Вызывает FMoviePipelineCommands::Unregister()
284 Если (GraphPanelPinFactory.IsValid())
286   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
287   Вызывает GraphPanelPinFactory.Reset()
290 Если (FModuleManager::Get().IsModuleLoaded("EditorWidgets"))
292   Объявляет — const FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::GetModuleChecked<FEditorWidgetsModule>("EditorWidgets");
293   Если (JobNameEditSink.IsValid())
295     Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->UnregisterObjectNameEditSink(JobNameEditSink.ToSharedRef())
297   Если (ShotNameEditSink.IsValid())
299     Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->UnregisterObjectNameEditSink(ShotNameEditSink.ToSharedRef())
```

<a id="sym-513684"></a>

## FMovieRenderPipelineEditorModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 18 · prototype

```
void FMovieRenderPipelineEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0514.md#sym-513682)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-513685"></a>

## FMovieRenderPipelineEditorModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 19 · prototype

```
void FMovieRenderPipelineEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0514.md#sym-513683)

<a id="sym-513686"></a>

## FMovieRenderPipelineEditorModule::RegisterSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 22 · prototype

```
void FMovieRenderPipelineEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0514.md#sym-513672)

<a id="sym-513687"></a>

## FMovieRenderPipelineEditorModule::UnregisterSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 23 · prototype

```
void FMovieRenderPipelineEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0514.md#sym-513673)

<a id="sym-513688"></a>

## FMovieRenderPipelineEditorModule::RegisterMovieRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 25 · prototype

```
void FMovieRenderPipelineEditorModule::RegisterMovieRenderer()
```

[Разбор связанной реализации](symbols-0514.md#sym-513676)

<a id="sym-513689"></a>

## FMovieRenderPipelineEditorModule::UnregisterMovieRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 26 · prototype

```
void FMovieRenderPipelineEditorModule::UnregisterMovieRenderer()
```

[Разбор связанной реализации](symbols-0514.md#sym-513677)

<a id="sym-513690"></a>

## FMovieRenderPipelineEditorModule::RegisterTypeCustomizations

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 28 · prototype

```
void FMovieRenderPipelineEditorModule::RegisterTypeCustomizations()
```

[Разбор связанной реализации](symbols-0514.md#sym-513678)

<a id="sym-513691"></a>

## FMovieRenderPipelineEditorModule::UnregisterTypeCustomizations

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 29 · prototype

```
void FMovieRenderPipelineEditorModule::UnregisterTypeCustomizations()
```

[Разбор связанной реализации](symbols-0514.md#sym-513679)

<a id="sym-513692"></a>

## FMovieRenderPipelineEditorModule::RegisterToolbarItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 31 · prototype

```
void FMovieRenderPipelineEditorModule::RegisterToolbarItem()
```

[Разбор связанной реализации](symbols-0514.md#sym-513680)

<a id="sym-513693"></a>

## FMovieRenderPipelineEditorModule::UnregisterToolbarItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorModule.h, строка 32 · prototype

```
void FMovieRenderPipelineEditorModule::UnregisterToolbarItem()
```

[Разбор связанной реализации](symbols-0514.md#sym-513681)

<a id="sym-513694"></a>

## UE::MovieRenderPipelineEditor::Private::PerformLocalRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorUtils.cpp, строка 12 · function

```
bool UE::MovieRenderPipelineEditor::Private::PerformLocalRender()
```

AST · строки 12–43

```
14 Если (!CanPerformLocalRender())
16   Возвращает false
19 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
20 Вызывает check(Subsystem)
22 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
24 Объявляет — const TSubclassOf<UMoviePipelineExecutorBase> ExecutorClass = ProjectSettings->DefaultLocalExecutor.TryLoadClass<UMoviePipelineExecutorBase>();
25 Вызывает check(ExecutorClass != nullptr)
27 Объявляет — UMoviePipelineExecutorBase* Executor = Subsystem->RenderQueueWithExecutor(ExecutorClass);
30 Если (!IsValid(Executor))
32   Возвращает false
36 Объявляет — const UMoviePipelineQueueProjectSettings* QueueProjectSettings = GetDefault<UMoviePipelineQueueProjectSettings>();
37 Вызывает Executor->SetPostRenderAction(QueueProjectSettings->PostRenderActionType)
39 Объявляет — constexpr bool bIsLocal = true;
40 Вызывает FMoviePipelineTelemetry::SendRendersRequestedTelemetry(bIsLocal, Subsystem->GetQueue()->GetJobs())
42 Возвращает true
```

<a id="sym-513695"></a>

## UE::MovieRenderPipelineEditor::Private::CanPerformLocalRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorUtils.cpp, строка 45 · function

```
bool UE::MovieRenderPipelineEditor::Private::CanPerformLocalRender()
```

AST · строки 45–67

```
47 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
48 Вызывает check(Subsystem)
50 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
51 Объявляет — const bool bHasExecutor = ProjectSettings->DefaultLocalExecutor.TryLoadClass<UMoviePipelineExecutorBase>() != nullptr;
52 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
54 Объявляет — bool bAtLeastOneJobAvailable = false;
55 Перебор — for (const UMoviePipelineExecutorJob* Job : Subsystem->GetQueue()->GetJobs())
57   Если (!Job->IsConsumed() && Job->IsEnabled())
59     Записывает в bAtLeastOneJobAvailable значение true
60     Выходит из ближайшего цикла или switch — break;
64 Объявляет — const bool bWorldIsActive = GEditor->IsPlaySessionInProgress();
66 Возвращает bHasExecutor && bNotRendering && bAtLeastOneJobAvailable && !bWorldIsActive
```

<a id="sym-513696"></a>

## UE::MovieRenderPipelineEditor::Private::PerformLocalRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorUtils.h, строка 8 · prototype

```
bool UE::MovieRenderPipelineEditor::Private::PerformLocalRender()
```

[Разбор связанной реализации](symbols-0514.md#sym-513694)

Комментарий исходника

```
Performs a local render using the queue currently loaded up in the Movie Render Queue editor. Returns true if a render was started, else false.
```

<a id="sym-513697"></a>

## UE::MovieRenderPipelineEditor::Private::CanPerformLocalRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineEditorUtils.h, строка 11 · prototype

```
bool UE::MovieRenderPipelineEditor::Private::CanPerformLocalRender()
```

[Разбор связанной реализации](symbols-0514.md#sym-513695)

Комментарий исходника

```
Determines if a local render is currently able to be performed.
```

<a id="sym-513698"></a>

## UMovieRenderPipelineProjectSettings::UMovieRenderPipelineProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineSettings.cpp, строка 14 · function

```
UMovieRenderPipelineProjectSettings::UMovieRenderPipelineProjectSettings()
```

AST · строки 14–26

```
16 Записывает в DefaultPipeline значение UMoviePipeline::StaticClass()
17 Записывает в PresetSaveDir.Path значение TEXT("/Game/Cinematics/MoviePipeline/Presets/")
18 Записывает в DefaultLocalExecutor значение UMoviePipelinePIEExecutor::StaticClass()
19 Записывает в DefaultRemoteExecutor значение UMoviePipelineNewProcessExecutor::StaticClass()
20 Записывает в DefaultExecutorJob значение UMoviePipelineExecutorJob::StaticClass()
21 Записывает в DefaultGraph значение GetDefaultGraphPath()
22 Записывает в DefaultQuickRenderGraph значение GetDefaultQuickRenderGraphPath()
24 Вызывает DefaultClasses.Add(UMoviePipelineImageSequenceOutput_JPG::StaticClass())
25 Вызывает DefaultClasses.Add(UMoviePipelineDeferredPassBase::StaticClass())
```

<a id="sym-513699"></a>

## UMovieRenderPipelineProjectSettings::GetDefaultGraphPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineSettings.cpp, строка 28 · function

```
FSoftObjectPath UMovieRenderPipelineProjectSettings::GetDefaultGraphPath()
```

AST · строки 28–33

```
30 Объявляет — static const FSoftObjectPath DefaultGraphPath(TEXT("/MovieRenderPipeline/DefaultRenderGraph.DefaultRenderGraph"));
32 Возвращает DefaultGraphPath
```

<a id="sym-513700"></a>

## UMovieRenderPipelineProjectSettings::GetDefaultQuickRenderGraphPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineSettings.cpp, строка 35 · function

```
FSoftObjectPath UMovieRenderPipelineProjectSettings::GetDefaultQuickRenderGraphPath()
```

AST · строки 35–40

```
37 Объявляет — static const FSoftObjectPath DefaultQuickRenderGraphPath(TEXT("/MovieRenderPipeline/DefaultQuickRenderGraph.DefaultQuickRenderGraph"));
39 Возвращает DefaultQuickRenderGraphPath
```

<a id="sym-513701"></a>

## FMovieRenderPipelineStyle::FMovieRenderPipelineStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.cpp, строка 15 · function

```
FMovieRenderPipelineStyle::FMovieRenderPipelineStyle()
```

AST · строки 15–175

```
16 Инициализирует — : FSlateStyleSet(StyleName)
18 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
19 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
20 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
21 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
22 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
23 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
25 Объявляет — const FLinearColor White(FLinearColor::White);
26 Объявляет — const FLinearColor AlmostWhite( FColor(200, 200, 200) );
27 Объявляет — const FLinearColor VeryLightGrey( FColor(128, 128, 128) );
28 Объявляет — const FLinearColor LightGrey( FColor(96, 96, 96) );
29 Объявляет — const FLinearColor MediumGrey( FColor(62, 62, 62) );
30 Объявляет — const FLinearColor DarkGrey( FColor(30, 30, 30) );
31 Объявляет — const FLinearColor Black(FLinearColor::Black);
33 Объявляет — const FLinearColor SelectionColor( 0.728f, 0.364f, 0.003f );
34 Объявляет — const FLinearColor SelectionColor_Subdued( 0.807f, 0.596f, 0.388f );
35 Объявляет — const FLinearColor SelectionColor_Inactive( 0.25f, 0.25f, 0.25f );
36 Объявляет — const FLinearColor SelectionColor_Pressed( 0.701f, 0.225f, 0.003f );
38 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("MovieScene/MovieRenderPipeline/Content"))
39 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
41 Объявляет — FButtonStyle Button = FButtonStyle() .SetNormal(FSlateBoxBrush(RootToContentDir("ButtonHoverHint.png"), FMargin(4/16.0f), FLinearColor(1,1,1,0.15f))) .SetHovered(FSlateBoxBrush(RootToContentDir("ButtonHoverHint.png"), FMargin(4/16.0f), FLinearColor(1,1,1,0.25f))) .SetPressed(FSlateBoxBrush(RootToContentDir("ButtonHoverHint.png"), FMargin(4/16.0f), FLinearColor(1,1,1,0.30f))) .SetNormalPadding( FMargin(0,0,0,1) ) .SetPressedPadding( FMargin(0,1,0,0) );
48 Объявляет — FButtonStyle FlatButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Success");
49 Вызывает FlatButton.SetNormalPadding(FMargin(0,0,0,1))
50 Вызывает FlatButton.SetNormalPadding(FMargin(0,1,0,0))
52 Объявляет — FComboButtonStyle ComboButton = FComboButtonStyle() .SetButtonStyle(Button.SetNormal(FSlateNoResource())) .SetDownArrowImage(FSlateImageBrush(RootToCoreContentDir(TEXT("Common/ComboArrow.png")), Icon8x8)) .SetMenuBorderBrush(FSlateBoxBrush(RootToCoreContentDir(TEXT("Old/Menu_Background.png")), FMargin(8.0f/64.0f))) .SetMenuBorderPadding(FMargin(0.0f));
58 Объявляет — FButtonStyle PressHintOnly = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetNormalPadding( FMargin(0,0,0,1) ) .SetPressedPadding( FMargin(0,1,0,0) );
65 Объявляет — FTextBlockStyle TextStyle = FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .SetColorAndOpacity(AlmostWhite);
69 Объявляет — FEditableTextBoxStyle EditableTextStyle = FEditableTextBoxStyle() .SetTextStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .SetBackgroundImageNormal(FSlateNoResource()) .SetBackgroundImageHovered(FSlateNoResource()) .SetBackgroundImageFocused(FSlateNoResource()) .SetBackgroundImageReadOnly(FSlateNoResource()) .SetBackgroundColor(FLinearColor::Transparent) .SetForegroundColor(FSlateColor::UseForeground());
79 Объявляет — FCheckBoxStyle SwitchStyle = FCheckBoxStyle() .SetForegroundColor(FLinearColor::White) .SetUncheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetCheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetPadding(FMargin(0, 0, 0, 1));
89 Вызывает Set("WhiteBrush", new FSlateColorBrush(FLinearColor::White))
90 Вызывает Set("Button", Button)
91 Вызывает Set("ComboButton", ComboButton)
92 Вызывает Set("FlatButton.Success", FlatButton)
94 Вызывает Set("PressHintOnly", PressHintOnly)
96 Вызывает Set("MovieRenderPipeline.TextBox", TextStyle)
97 Вызывает Set("MovieRenderPipeline.EditableTextBox", EditableTextStyle)
99 Вызывает Set("MovieRenderPipeline.Setting.Switch", SwitchStyle)
101 Вызывает Set("MovieRenderPipeline.Config.TypeLabel", FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 32)) .SetColorAndOpacity(FSlateColor::UseSubduedForeground()) )
106 Объявляет — const FEditableTextBoxStyle NormalEditableTextBoxStyle = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
107 Объявляет — const FTextBlockStyle NormalTextBlockStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
109 Объявляет — FEditableTextBoxStyle AutocompleteEditableText = FEditableTextBoxStyle(NormalEditableTextBoxStyle) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")));
111 Вызывает Set("MovieRenderPipeline.AutocompleteTextStyle", AutocompleteEditableText)
113 Объявляет — FTextBlockStyle AutocompleteArgumentEditableText = FTextBlockStyle(NormalTextBlockStyle) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont")));
115 Вызывает Set("MovieRenderPipeline.AutocompleteArgumentTextStyle", AutocompleteArgumentEditableText)
117 Вызывает Set("MovieRenderPipeline.TabIcon", new FSlateImageBrush(RootToContentDir(TEXT("TabIcon_24x.png")), Icon16x16))
120 Вызывает Set("ClassIcon.MoviePipelineExecutorJob", new FSlateBrush(*FAppStyle::Get().GetBrush("ClassIcon.CameraComponent")))
121 Вызывает Set("ClassIcon.MoviePipelineExecutorShot", new FSlateBrush(*FAppStyle::Get().GetBrush("Sequencer.Tracks.CinematicShot")))
123 Вызывает Set("MovieRenderGraph.CollectionsTree.SmallComboButton", FComboButtonStyle(FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .SetDownArrowPadding(FMargin(0)))
128 Объявляет — FToolBarStyle MRQToolBar = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("AssetEditorToolbar");
129 Вызывает MRQToolBar.SetBackgroundPadding(FMargin(4.0f, 0.0f))
130 Вызывает MRQToolBar.SetSeparatorPadding(FMargin(2.0f, 3.0f))
131 Вызывает MRQToolBar.SetComboButtonPadding(FMargin(4.0f, 0.0f))
133 Объявляет — FTextBlockStyle MRQLabelStyle = MRQToolBar.LabelStyle;
134 Вызывает MRQLabelStyle.SetColorAndOpacity(FStyleColors::ForegroundHover)
135 Вызывает MRQToolBar.SetLabelStyle(MRQLabelStyle)
137 Объявляет — FButtonStyle MRQSettingsButtonStyle = MRQToolBar.SettingsButtonStyle;
138 Вызывает MRQSettingsButtonStyle .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Primary, FVector4(4.0f, 0.0f, 0.0f, 4.0f))) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, FVector4(4.0f, 0.0f, 0.0f, 4.0f))) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, FVector4(4.0f, 0.0f, 0.0f, 4.0f))) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover)
145 Вызывает MRQToolBar.SetSettingsButtonStyle(MRQSettingsButtonStyle)
147 Объявляет — FComboButtonStyle MRQSettingsComboButtonStyle = MRQToolBar.SettingsComboButton;
148 Объявляет — FButtonStyle MRQSettingsComboButtonButtonStyle = MRQSettingsComboButtonStyle.ButtonStyle;
149 Вызывает MRQSettingsComboButtonButtonStyle.SetNormal(FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(0.0f, 4.0f, 4.0f, 0.0f), FStyleColors::Header, 1.0f))
150 Вызывает MRQSettingsComboButtonStyle.SetButtonStyle(MRQSettingsComboButtonButtonStyle)
151 Вызывает MRQToolBar.SetSettingsComboButtonStyle(MRQSettingsComboButtonStyle)
153 Вызывает Set("MovieRenderPipeline.ToolBar", MRQToolBar)
157 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode", new IMAGE_BRUSH_SVG("Icons/MovieRenderQueueMode_16", Icon16x16))
158 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.QuickRenderMode", new IMAGE_BRUSH_SVG("Icons/QuickRenderMode_16", Icon16x16))
159 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.CurrentSequenceMode", new IMAGE_BRUSH_SVG("Icons/CurrentSequenceMode_16", Icon16x16))
160 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.ViewportCameraInSequenceMode", new IMAGE_BRUSH_SVG("Icons/ViewportCameraInSequenceMode_16", Icon16x16))
161 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.CurrentViewportMode", new IMAGE_BRUSH_SVG("Icons/CurrentViewportMode_16", Icon16x16))
162 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.SelectedCamerasMode", new IMAGE_BRUSH_SVG("Icons/SelectedCamerasMode_16", Icon16x16))
163 Вызывает Set("MovieRenderPipeline.QuickRender.Icon.PlayLastRender", new IMAGE_BRUSH_SVG("Icons/PlayLastRender_16", Icon16x16))
166 Вызывает Set("MovieRenderPipeline.Graph.Icon.RenderLayer", new IMAGE_BRUSH_SVG("Icons/RenderLayer_16", Icon16x16))
167 Вызывает Set("MovieRenderPipeline.Graph.Icon.RenderMovieFile", new IMAGE_BRUSH_SVG("Icons/RenderMovieFile_16", Icon16x16))
168 Вызывает Set("MovieRenderPipeline.Graph.Icon.RenderSequenceOutput", new IMAGE_BRUSH_SVG("Icons/RenderSequenceOutput_16", Icon16x16))
169 Вызывает Set("MovieRenderPipeline.Graph.Icon.WarmUpSettings", new IMAGE_BRUSH_SVG("Icons/WarmUpSettings_16", Icon16x16))
172 Вызывает Set("MovieRenderPipeline.Icon.RenderRemote", new IMAGE_BRUSH_SVG("Icons/RenderRemote_16", Icon16x16))
174 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-513702"></a>

## FMovieRenderPipelineStyle::~FMovieRenderPipelineStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.cpp, строка 177 · function

```
FMovieRenderPipelineStyle::~FMovieRenderPipelineStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-513703"></a>

## FMovieRenderPipelineStyle::Get

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.cpp, строка 182 · function

```
FMovieRenderPipelineStyle & FMovieRenderPipelineStyle::Get()
```

Границы Ctags · строки 182–186

```
184 Объявляет — static FMovieRenderPipelineStyle Inst;
185 Возвращает Inst
```

<a id="sym-513704"></a>

## FMovieRenderPipelineStyle::Get

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.h, строка 18 · prototype

```
FMovieRenderPipelineStyle & FMovieRenderPipelineStyle::Get()
```

[Разбор связанной реализации](symbols-0514.md#sym-513703)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-513705"></a>

## FMovieRenderPipelineStyle::FMovieRenderPipelineStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.h, строка 22 · prototype

```
FMovieRenderPipelineStyle::FMovieRenderPipelineStyle()
```

[Разбор связанной реализации](symbols-0514.md#sym-513701)

<a id="sym-513706"></a>

## FMovieRenderPipelineStyle::~FMovieRenderPipelineStyle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/MovieRenderPipelineStyle.h, строка 23 · prototype

```
FMovieRenderPipelineStyle::~FMovieRenderPipelineStyle()
```

[Разбор связанной реализации](symbols-0514.md#sym-513702)

<a id="sym-513707"></a>

## UE::MovieGraph::Private::Tests::CreateNewMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 20 · function

```
UMovieGraphConfig * UE::MovieGraph::Private::Tests::CreateNewMovieGraphConfig(const FName InName)
```

AST · строки 20–24

```
22 Возвращает NewObject<UMovieGraphConfig>( GetTransientPackage(), UMovieGraphConfig::StaticClass(), InName, RF_Transient)
```

<a id="sym-513708"></a>

## UE::MovieGraph::Private::Tests::CreateDefaultMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 26 · function

```
UMovieGraphConfig * UE::MovieGraph::Private::Tests::CreateDefaultMovieGraphConfig()
```

AST · строки 26–42

```
28 Объявляет — static const FName NAME_AssetTools = "AssetTools";
29 Объявляет — IAssetTools* AssetTools = &FModuleManager::GetModuleChecked<FAssetToolsModule>(NAME_AssetTools).Get();
31 Объявляет — UMovieGraphConfigFactory* ConfigFactory = NewObject<UMovieGraphConfigFactory>(UMovieGraphConfigFactory::StaticClass());
34 Объявляет — UMovieGraphConfig* GraphConfig = Cast<UMovieGraphConfig>( AssetTools->CreateAsset( "GraphTestConfig", "/Game/", UMovieGraphConfig::StaticClass(), ConfigFactory ) );
41 Возвращает GraphConfig
```

<a id="sym-513709"></a>

## UE::MovieGraph::Private::Tests::OpenGraphConfigInEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 44 · function

```
void UE::MovieGraph::Private::Tests::OpenGraphConfigInEditor(UMovieGraphConfig * InGraphConfig)
```

AST · строки 44–50

```
46 Объявляет — static const FName NAME_AssetTools = "AssetTools";
47 Объявляет — IAssetTools* AssetTools = &FModuleManager::GetModuleChecked<FAssetToolsModule>(NAME_AssetTools).Get();
49 Вызывает AssetTools->OpenEditorForAssets({InGraphConfig})
```

<a id="sym-513710"></a>

## UE::MovieGraph::Private::Tests::GetAllDerivedClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 52 · function

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetAllDerivedClasses(UClass * BaseClass,bool bRecursive)
```

AST · строки 52–57

```
54 Объявляет — TArray<UClass*> DerivedClasses = GetNativeClasses(BaseClass, bRecursive);
55 Вызывает DerivedClasses.Append(GetBlueprintClasses(BaseClass, bRecursive))
56 Возвращает DerivedClasses
```

<a id="sym-513711"></a>

## UE::MovieGraph::Private::Tests::RemoveAbstractClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 59 · function

```
void UE::MovieGraph::Private::Tests::RemoveAbstractClasses(TArray<UClass * > & InClassArray)
```

AST · строки 59–66

```
61 Вызывает InClassArray.SetNum(Algo::StableRemoveIf(InClassArray, [](const UClass* Class) { return !Class ||Class->HasAnyClassFlags(CLASS_Abstract); }))
```

<a id="sym-513712"></a>

## UE::MovieGraph::Private::Tests::RemoveAbstractClasses::__anon964c50d60102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 63 · function

```
UE::MovieGraph::Private::Tests::RemoveAbstractClasses::__anon964c50d60102(const UClass* Class)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает !Class ||Class->HasAnyClassFlags(CLASS_Abstract)
```

<a id="sym-513713"></a>

## UE::MovieGraph::Private::Tests::GetNativeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 68 · function

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetNativeClasses(UClass * BaseClass,bool bRecursive)
```

AST · строки 68–78

```
70 Объявляет — TArray<UClass*> DerivedClasses;
71 Вызывает GetDerivedClasses(BaseClass, DerivedClasses, bRecursive)
73 Вызывает DerivedClasses.Remove(BaseClass)
75 Вызывает RemoveAbstractClasses(DerivedClasses)
77 Возвращает DerivedClasses
```

<a id="sym-513714"></a>

## UE::MovieGraph::Private::Tests::IsBlueprintChildOfBaseClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 80 · function

```
bool UE::MovieGraph::Private::Tests::IsBlueprintChildOfBaseClass(const FAssetData & BlueprintClassData,UClass * BaseClass)
```

AST · строки 80–88

```
82 Объявляет — const FString NativeParentClassPath = BlueprintClassData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
84 Объявляет — const FSoftClassPath ClassPath(NativeParentClassPath);
85 Объявляет — const UClass* NativeParentClass = ClassPath.ResolveClass();
87 Возвращает NativeParentClass && (NativeParentClass == BaseClass || NativeParentClass->IsChildOf(BaseClass))
```

<a id="sym-513715"></a>

## UE::MovieGraph::Private::Tests::GetBlueprintClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 90 · function

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetBlueprintClasses(UClass * BaseClass,bool bRecursive)
```

AST · строки 90–117

```
92 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked< FAssetRegistryModule >(FName("AssetRegistry"));
94 Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
96 Объявляет — TArray<UClass*> DerivedClasses;
97 Объявляет — TArray< FAssetData > Assets;
98 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), Assets)
99 Перебор — for (const FAssetData& Asset : Assets)
101   Если (IsBlueprintChildOfBaseClass(Asset, BaseClass))
103     Если (const UBlueprint* BlueprintAsset = Cast<UBlueprint>(Asset.GetAsset()))
105       Объявляет — UClass* LoadedClass = BlueprintAsset->GeneratedClass;
106       Если (ensure(LoadedClass && BlueprintAsset->ParentClass))
108         Вызывает DerivedClasses.AddUnique(LoadedClass)
114 Вызывает RemoveAbstractClasses(DerivedClasses)
116 Возвращает DerivedClasses
```

<a id="sym-513716"></a>

## UE::MovieGraph::Private::Tests::SuppressLogWarnings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 119 · function

```
void UE::MovieGraph::Private::Tests::SuppressLogWarnings(FAutomationTestBase * InTestBase)
```

AST · строки 119–123

```
121 Вызывает check(InTestBase)
122 Записывает в InTestBase->bSuppressLogWarnings значение true
```

<a id="sym-513717"></a>

## UE::MovieGraph::Private::Tests::SuppressLogErrors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 125 · function

```
void UE::MovieGraph::Private::Tests::SuppressLogErrors(FAutomationTestBase * InTestBase)
```

AST · строки 125–129

```
127 Вызывает check(InTestBase)
128 Записывает в InTestBase->bSuppressLogErrors значение true
```

<a id="sym-513718"></a>

## UE::MovieGraph::Private::Tests::SetupTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.cpp, строка 131 · function

```
void UE::MovieGraph::Private::Tests::SetupTest(FAutomationTestBase * InTestBase,const bool bSuppressLogWarnings,const bool bSuppressLogErrors)
```

AST · строки 131–145

```
134 Вызывает check(InTestBase)
136 Если (bSuppressLogWarnings)
138   Вызывает SuppressLogWarnings(InTestBase)
141 Если (bSuppressLogErrors)
143   Вызывает SuppressLogErrors(InTestBase)
```

<a id="sym-513719"></a>

## UDEPRECATED_DummyRenderLayerOnlyNode::UDEPRECATED_DummyRenderLayerOnlyNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 25 · prototype

```
UDEPRECATED_DummyRenderLayerOnlyNode::UDEPRECATED_DummyRenderLayerOnlyNode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-513720"></a>

## UDEPRECATED_DummyRenderLayerOnlyNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 29 · function

```
FText UDEPRECATED_DummyRenderLayerOnlyNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

AST · строки 29–33

```
31 Объявляет — static const FText DummyTitle = FText::FromString(TEXT("Dummy Render Layer Only Node"));
32 Возвращает DummyTitle
```

<a id="sym-513721"></a>

## UDEPRECATED_DummyRenderLayerOnlyNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 35 · function

```
FText UDEPRECATED_DummyRenderLayerOnlyNode::GetMenuCategory() const
```

AST · строки 35–39

```
37 Объявляет — static const FText DummyCategory = FText::FromString(TEXT("Dummy Nodes"));
38 Возвращает DummyCategory
```

<a id="sym-513722"></a>

## UDEPRECATED_DummyRenderLayerOnlyNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 42 · function

```
EMovieGraphBranchRestriction UDEPRECATED_DummyRenderLayerOnlyNode::GetBranchRestriction() const
```

AST · строки 42–45

```
44 Возвращает EMovieGraphBranchRestriction::RenderLayer
```

<a id="sym-513723"></a>

## UE::MovieGraph::Private::Tests::CreateNewMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 51 · prototype

```
UMovieGraphConfig * UE::MovieGraph::Private::Tests::CreateNewMovieGraphConfig(const FName InName="GraphTestConfig")
```

[Разбор связанной реализации](symbols-0514.md#sym-513707)

<a id="sym-513724"></a>

## UE::MovieGraph::Private::Tests::CreateDefaultMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 52 · prototype

```
UMovieGraphConfig * UE::MovieGraph::Private::Tests::CreateDefaultMovieGraphConfig()
```

[Разбор связанной реализации](symbols-0514.md#sym-513708)

<a id="sym-513725"></a>

## UE::MovieGraph::Private::Tests::OpenGraphConfigInEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 53 · prototype

```
void UE::MovieGraph::Private::Tests::OpenGraphConfigInEditor(UMovieGraphConfig * InGraphConfig)
```

[Разбор связанной реализации](symbols-0514.md#sym-513709)

<a id="sym-513726"></a>

## UE::MovieGraph::Private::Tests::GetAllDerivedClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 54 · prototype

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetAllDerivedClasses(UClass * BaseClass,bool bRecursive)
```

[Разбор связанной реализации](symbols-0514.md#sym-513710)

<a id="sym-513727"></a>

## UE::MovieGraph::Private::Tests::GetNativeClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 55 · prototype

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetNativeClasses(UClass * BaseClass,bool bRecursive)
```

[Разбор связанной реализации](symbols-0514.md#sym-513713)

<a id="sym-513728"></a>

## UE::MovieGraph::Private::Tests::GetBlueprintClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 56 · prototype

```
TArray<UClass * > UE::MovieGraph::Private::Tests::GetBlueprintClasses(UClass * BaseClass,bool bRecursive)
```

[Разбор связанной реализации](symbols-0514.md#sym-513715)

<a id="sym-513729"></a>

## UE::MovieGraph::Private::Tests::SuppressLogWarnings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 57 · prototype

```
void UE::MovieGraph::Private::Tests::SuppressLogWarnings(FAutomationTestBase * InTestBase)
```

[Разбор связанной реализации](symbols-0514.md#sym-513716)

<a id="sym-513730"></a>

## UE::MovieGraph::Private::Tests::SuppressLogErrors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 58 · prototype

```
void UE::MovieGraph::Private::Tests::SuppressLogErrors(FAutomationTestBase * InTestBase)
```

[Разбор связанной реализации](symbols-0514.md#sym-513717)

<a id="sym-513731"></a>

## UE::MovieGraph::Private::Tests::SetupTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphEditorTestUtilities.h, строка 59 · prototype

```
void UE::MovieGraph::Private::Tests::SetupTest(FAutomationTestBase * InTestBase,const bool bSuppressLogWarnings=true,const bool bSuppressLogErrors=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513718)

<a id="sym-513732"></a>

## UE::MovieGraph::Private::Tests::FilterOutUndesirableClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 21 · function

```
void UE::MovieGraph::Private::Tests::FilterOutUndesirableClasses(TArray<UClass * > & InClassArray)
```

AST · строки 21–35

```
23 Объявляет — static const TSet<UClass*> UndesirableClasses = { UMovieGraphVariableNode::StaticClass(), // Will be tested separately in this test UMovieGraphInputNode::StaticClass(), // Should not be able to be added via API UMovieGraphOutputNode::StaticClass(), // Should not be able to be added via API UMovieGraphSubgraphNode::StaticClass() // Will be tested separately in another test };
30 Вызывает InClassArray.SetNum(Algo::StableRemoveIf(InClassArray, [&](const UClass* Class) { return UndesirableClasses.Contains(Class); }))
```

<a id="sym-513733"></a>

## UE::MovieGraph::Private::Tests::FilterOutUndesirableClasses::__anon265c35460102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 32 · function

```
UE::MovieGraph::Private::Tests::FilterOutUndesirableClasses::__anon265c35460102(const UClass* Class)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&]
33 Возвращает UndesirableClasses.Contains(Class)
```

<a id="sym-513734"></a>

## UE::MovieGraph::Private::Tests::OpenGraphConfigInEditorIfDesired

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 37 · function

```
void UE::MovieGraph::Private::Tests::OpenGraphConfigInEditorIfDesired(UMovieGraphConfig * InGraphConfig)
```

AST · строки 37–50

```
44 Объявляет — static bool bIsDesired = false;
46 Если (bIsDesired)
48   Вызывает OpenGraphConfigInEditor(InGraphConfig)
```

<a id="sym-513735"></a>

## UE::MovieGraph::Private::Tests::RemoveAllEdgesFromAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 52 · function

```
void UE::MovieGraph::Private::Tests::RemoveAllEdgesFromAllNodes(UMovieGraphConfig * GraphConfig)
```

AST · строки 52–63

```
54 Объявляет — TArray<UMovieGraphNode*> Nodes = GraphConfig->GetNodes();
55 Вызывает Nodes.Add(GraphConfig->GetInputNode())
56 Вызывает Nodes.Add(GraphConfig->GetOutputNode())
58 Перебор — for (UMovieGraphNode* Node : Nodes)
60   Вызывает GraphConfig->RemoveAllInboundEdges(Node)
61   Вызывает GraphConfig->RemoveAllOutboundEdges(Node)
```

<a id="sym-513736"></a>

## UE::MovieGraph::Private::Tests::AddVerifyAndRemoveVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 65 · function

```
void UE::MovieGraph::Private::Tests::AddVerifyAndRemoveVariableNode(FAutomationTestBase * InTestBase,UMovieGraphConfig * GraphConfig)
```

AST · строки 65–95

```
70 Объявляет — UMovieGraphVariable* Variable = GraphConfig->AddVariable(TEXT("A_Cool_Variable"));
71 Вызывает InTestBase->TestTrue(TEXT("Variable member added"), Variable != nullptr && GraphConfig->GetVariables().Contains(Variable))
72 Если (!Variable)
74   Завершает вызов без значения
77 Объявляет — UMovieGraphVariableNode* VariableNode = GraphConfig->ConstructRuntimeNode<UMovieGraphVariableNode>(UMovieGraphVariableNode::StaticClass());
78 Вызывает InTestBase->TestTrue(TEXT("Variable node type added"), VariableNode != nullptr && GraphConfig->GetNodes().Contains(VariableNode))
79 Если (!VariableNode)
81   Завершает вызов без значения
84 Вызывает VariableNode->SetVariable(Variable)
85 Вызывает InTestBase->TestTrue(TEXT("Variable node variable member set"), VariableNode->GetVariable() == Variable)
87 Вызывает VariableNode->SetVariable(nullptr)
88 Вызывает InTestBase->TestTrue(TEXT("Calling SetVariable with nullptr should do nothing"), VariableNode->GetVariable() == Variable)
90 Вызывает GraphConfig->RemoveNode(VariableNode)
91 Вызывает InTestBase->TestTrue(TEXT("Variable node removed"), GraphConfig->GetNodes().Num() == 1)
93 Вызывает GraphConfig->DeleteMember(Variable)
94 Вызывает InTestBase->TestTrue(TEXT("Variable member removed"), !GraphConfig->GetVariables().Contains(Variable))
```

<a id="sym-513737"></a>

## UE::MovieGraph::Private::Tests::SeparateNodesIntoInputAndOutputTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 97 · function

```
void UE::MovieGraph::Private::Tests::SeparateNodesIntoInputAndOutputTypes(FAutomationTestBase * InTestBase,const UMovieGraphConfig * GraphConfig,TArray<TObjectPtr<UMovieGraphNode>> & OutNodesWithOutputs,TArray<TObjectPtr<UMovieGraphNode>> & OutNodesWithInputs)
```

AST · строки 97–119

```
103 Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : GraphConfig->GetNodes())
105   Если (!Node->GetInputPins().IsEmpty())
107     Вызывает OutNodesWithInputs.Add(Node)
110   Если (!Node->GetOutputPins().IsEmpty())
112     Вызывает OutNodesWithOutputs.Add(Node)
115   Объявляет — const bool bHasNoInputsOrOutputs = Node->GetInputPins().Num() == 0 && Node->GetOutputPins().Num() == 0;
117   Вызывает InTestBase->TestTrue(*FString::Printf(TEXT("Node %s has inputs or outputs"), *Node.GetName()), !bHasNoInputsOrOutputs)
```

<a id="sym-513738"></a>

## UE::MovieGraph::Private::Tests::ConnectAndTestEdges_ExpectedSuccess

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 121 · function

```
void UE::MovieGraph::Private::Tests::ConnectAndTestEdges_ExpectedSuccess(FAutomationTestBase * InTestBase,UMovieGraphConfig * GraphConfig,UMovieGraphNode * NodeFrom,UMovieGraphNode * NodeTo,UMovieGraphPin * OutputPin,UMovieGraphPin * InputPin)
```

AST · строки 121–134

```
127 Вызывает GraphConfig->AddLabeledEdge( NodeFrom, OutputPin->Properties.Label, NodeTo, InputPin->Properties.Label)
131 Вызывает InTestBase->TestTrue( *FString::Printf(TEXT("Edge added between %s and %s"), *NodeFrom->GetName(), *NodeTo->GetName()), OutputPin->GetAllConnectedPins().Contains(InputPin))
```

<a id="sym-513739"></a>

## UE::MovieGraph::Private::Tests::ConnectAndTestEdges_ExpectedFailure

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 136 · function

```
void UE::MovieGraph::Private::Tests::ConnectAndTestEdges_ExpectedFailure(FAutomationTestBase * InTestBase,UMovieGraphConfig * GraphConfig,UMovieGraphNode * NodeFrom,UMovieGraphNode * NodeTo,UMovieGraphPin * OutputPin,UMovieGraphPin * InputPin)
```

AST · строки 136–152

```
142 Вызывает GraphConfig->AddLabeledEdge( NodeFrom, OutputPin->Properties.Label, NodeTo, InputPin->Properties.Label)
146 Если (OutputPin->GetAllConnectedPins().Contains(InputPin))
148   Вызывает InTestBase->AddError( *FString::Printf(TEXT("Edge added between %s and %s, but edge connection was expected to fail."), *NodeFrom->GetName(), *NodeTo->GetName()))
```

<a id="sym-513740"></a>

## UE::MovieGraph::Private::Tests::RemoveEdgeAndVerify

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 154 · function

```
void UE::MovieGraph::Private::Tests::RemoveEdgeAndVerify(FAutomationTestBase * InTestBase,UMovieGraphConfig * GraphConfig,UMovieGraphNode * NodeFrom,UMovieGraphNode * NodeTo,UMovieGraphPin * OutputPin,UMovieGraphPin * InputPin)
```

AST · строки 154–167

```
160 Вызывает GraphConfig->RemoveLabeledEdge(NodeFrom, OutputPin->Properties.Label, NodeTo, InputPin->Properties.Label)
163 Вызывает InTestBase->TestTrue( *FString::Printf( TEXT("Edge removed between %s and %s"), *NodeFrom->GetName(), *NodeTo->GetName()), !OutputPin->GetAllConnectedPins().Contains(InputPin))
```

<a id="sym-513741"></a>

## UE::MovieGraph::Private::Tests::ConnectAllEdgesToAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 169 · function

```
void UE::MovieGraph::Private::Tests::ConnectAllEdgesToAllNodes(FAutomationTestBase * InTestBase,UMovieGraphConfig * GraphConfig,const TArray<TObjectPtr<UMovieGraphNode>> & NodesWithOutputs,const TArray<TObjectPtr<UMovieGraphNode>> & NodesWithInputs)
```

AST · строки 169–197

```
175 Перебор — for (const TObjectPtr<UMovieGraphNode>& NodeFrom : NodesWithOutputs)
177   Перебор — for (UMovieGraphPin* OutputPin : NodeFrom->GetOutputPins())
179     Перебор — for (const TObjectPtr<UMovieGraphNode>& NodeTo : NodesWithInputs)
181       Если (NodeFrom == NodeTo)
183         Переходит к следующей итерации — continue;
186       Перебор — for (UMovieGraphPin* InputPin : NodeTo->GetInputPins())
188         Если (OutputPin->CanCreateConnection(InputPin))
190           Вызывает ConnectAndTestEdges_ExpectedSuccess( InTestBase, GraphConfig, NodeFrom, NodeTo, OutputPin, InputPin)
```

<a id="sym-513742"></a>

## UE::MovieGraph::Private::Tests::FAddGraphNodeTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 206 · function

```
bool UE::MovieGraph::Private::Tests::FAddGraphNodeTest::RunTest(const FString & Parameters)
```

AST · строки 206–273

```
208 Вызывает SetupTest(this)
211 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("AddGraphNodeTest");
212 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
213 Если (!GraphConfig)
215   Возвращает false
218 Вызывает GraphConfig->ConstructRuntimeNode<UMovieGraphNode>(nullptr)
219 Вызывает TestTrue(TEXT("Null Node not added"), GraphConfig->GetNodes().IsEmpty())
222 Объявляет — const UMovieGraphInputNode* TestInputRuntimeNode = GraphConfig->ConstructRuntimeNode<UMovieGraphInputNode>( UMovieGraphInputNode::StaticClass());
224 Если (TestInputRuntimeNode && GraphConfig->GetNodes().Contains(TestInputRuntimeNode))
226   Вызывает AddError( *FString::Printf( TEXT("Graph allowed user construction of %s"), *TestInputRuntimeNode->GetClass()->GetName()))
230 Объявляет — const UMovieGraphOutputNode* TestOutputRuntimeNode = GraphConfig->ConstructRuntimeNode<UMovieGraphOutputNode>( UMovieGraphOutputNode::StaticClass());
232 Если (TestOutputRuntimeNode && GraphConfig->GetNodes().Contains(TestOutputRuntimeNode))
234   Вызывает AddError( *FString::Printf( TEXT("Graph allowed user construction of %s"), *TestOutputRuntimeNode->GetClass()->GetName()))
240 Объявляет — TArray<UClass*> AllNodeClasses = GetAllDerivedClasses(UMovieGraphNode::StaticClass(), true);
241 Вызывает FilterOutUndesirableClasses(AllNodeClasses)
242 Перебор — for (UClass* Class : AllNodeClasses)
244   Вызывает GraphConfig->ConstructRuntimeNode<UMovieGraphNode>(Class)
246 Вызывает TestTrue( TEXT("All supported nodes types added"), GraphConfig->GetNodes().Num() == AllNodeClasses.Num())
250 Объявляет — UMovieGraphVariable* Variable = GraphConfig->AddVariable(TEXT("A_Cool_Variable"));
251 Вызывает TestTrue( TEXT("Variable member added"), Variable != nullptr && GraphConfig->GetVariables().Contains(Variable))
254 Если (!Variable)
256   Возвращает false
258 Объявляет — UMovieGraphVariableNode* VariableNode = GraphConfig->ConstructRuntimeNode<UMovieGraphVariableNode>( UMovieGraphVariableNode::StaticClass());
260 Вызывает TestTrue( TEXT("Variable node type added"), VariableNode != nullptr && GraphConfig->GetNodes().Contains(VariableNode))
263 Если (!VariableNode)
265   Возвращает false
267 Вызывает VariableNode->SetVariable(Variable)
268 Вызывает TestTrue(TEXT("Variable node variable member set"), VariableNode->GetVariable() == Variable)
270 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
272 Возвращает true
```

<a id="sym-513743"></a>

## UE::MovieGraph::Private::Tests::FRemoveGraphNodeTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 283 · function

```
bool UE::MovieGraph::Private::Tests::FRemoveGraphNodeTest::RunTest(const FString & Parameters)
```

AST · строки 283–331

```
285 Вызывает SetupTest(this)
288 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("RemoveGraphNodeTest");
289 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
290 Если (!GraphConfig)
292   Возвращает false
296 Объявляет — TArray<UClass*> AllNodeClasses = GetAllDerivedClasses(UMovieGraphNode::StaticClass(), true);
297 Вызывает FilterOutUndesirableClasses(AllNodeClasses)
298 Объявляет — UMovieGraphNode* NodeOne = GraphConfig->ConstructRuntimeNode<UMovieGraphNode>(AllNodeClasses[0]);
299 Объявляет — UMovieGraphNode* NodeTwo = GraphConfig->ConstructRuntimeNode<UMovieGraphNode>(AllNodeClasses[1]);
300 Если (!NodeOne || !NodeTwo)
302   Вызывает AddError(TEXT("Unable to create two nodes."))
303   Возвращает false
305 Вызывает TestTrue( FString::Printf( TEXT("Node types added: %s and %s"), *AllNodeClasses[0]->GetName(), *AllNodeClasses[1]->GetName()), GraphConfig->GetNodes().Num() == 2)
311 Вызывает GraphConfig->RemoveNode(NodeOne)
312 Вызывает TestTrue(TEXT("Node removed"), GraphConfig->GetNodes().Num() == 1)
315 Вызывает GraphConfig->RemoveNode(nullptr)
316 Вызывает TestTrue( TEXT("Calling RemoveNode with nullptr should do nothing"), GraphConfig->GetNodes().Num() == 1)
320 Вызывает GraphConfig->RemoveNode(NodeOne)
321 Вызывает TestTrue( TEXT("Attempting to remove node which does not exist in the graph should do nothing"), GraphConfig->GetNodes().Num() == 1)
326 Вызывает AddVerifyAndRemoveVariableNode(this, GraphConfig)
328 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
330 Возвращает true
```

<a id="sym-513744"></a>

## UE::MovieGraph::Private::Tests::FGraphNodeAddEdgeTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 339 · function

```
bool UE::MovieGraph::Private::Tests::FGraphNodeAddEdgeTest::RunTest(const FString & Parameters)
```

AST · строки 339–373

```
341 Вызывает SetupTest(this)
344 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("GraphNodeAddEdgeTest");
345 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
346 Если (!GraphConfig)
348   Возвращает false
352 Объявляет — TArray<UClass*> AllNodeClasses = GetAllDerivedClasses(UMovieGraphNode::StaticClass(), true);
353 Вызывает FilterOutUndesirableClasses(AllNodeClasses)
354 Перебор — for (UClass* Class : AllNodeClasses)
356   Вызывает GraphConfig->ConstructRuntimeNode<UMovieGraphNode>(Class)
358 Вызывает TestTrue( TEXT("All supported nodes types added"), GraphConfig->GetNodes().Num() == AllNodeClasses.Num())
364 Объявляет — TArray<TObjectPtr<UMovieGraphNode>> NodesWithOutputs = {GraphConfig->GetInputNode()};
365 Объявляет — TArray<TObjectPtr<UMovieGraphNode>> NodesWithInputs = {GraphConfig->GetOutputNode()};
367 Вызывает SeparateNodesIntoInputAndOutputTypes(this, GraphConfig, NodesWithOutputs, NodesWithInputs)
368 Вызывает ConnectAllEdgesToAllNodes(this, GraphConfig, NodesWithOutputs, NodesWithInputs)
370 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
372 Возвращает true
```

<a id="sym-513745"></a>

## UE::MovieGraph::Private::Tests::FGraphNodeRemoveEdgeTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 381 · function

```
bool UE::MovieGraph::Private::Tests::FGraphNodeRemoveEdgeTest::RunTest(const FString & Parameters)
```

AST · строки 381–442

```
383 Вызывает SetupTest(this)
386 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("GraphNodeRemoveEdgeTest");
387 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
388 Если (!GraphConfig)
390   Возвращает false
394 Объявляет — UMovieGraphNode* MiddleNode = GraphConfig->ConstructRuntimeNode<UMovieGraphBranchNode>(UMovieGraphBranchNode::StaticClass());
396 Вызывает TestTrue(TEXT("MiddleNode successfully added"), GraphConfig->GetNodes().Contains(MiddleNode))
397 Если (!MiddleNode)
399   Возвращает false
402 Объявляет — UMovieGraphNode* InputNode = GraphConfig->GetInputNode();
403 Объявляет — UMovieGraphNode* OutputNode = GraphConfig->GetOutputNode();
404 Если (!InputNode || !OutputNode)
406   Вызывает AddError(TEXT("Unable to find Input and Output nodes."))
407   Возвращает false
410 Объявляет — const TObjectPtr<UMovieGraphPin> InputNodeOutputPin = InputNode->GetOutputPins()[0];
411 Объявляет — const TObjectPtr<UMovieGraphPin> MiddleNodeInputPin = MiddleNode->GetInputPins()[0];
412 Объявляет — const TObjectPtr<UMovieGraphPin> MiddleNodeOutputPin = MiddleNode->GetOutputPins()[0];
413 Объявляет — const TObjectPtr<UMovieGraphPin> OutputNodeInputPin = OutputNode->GetInputPins()[0];
415 Если (!InputNodeOutputPin || !MiddleNodeInputPin || !MiddleNodeOutputPin || !OutputNodeInputPin)
417   Вызывает AddError(TEXT("Unable to find all Pins for Input, Middle and Output Nodes."))
418   Возвращает false
422 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, InputNode, MiddleNode, InputNodeOutputPin, MiddleNodeInputPin)
426 Вызывает RemoveEdgeAndVerify( this, GraphConfig, InputNode, MiddleNode, InputNodeOutputPin, MiddleNodeInputPin)
431 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, MiddleNode, OutputNode, MiddleNodeOutputPin, OutputNodeInputPin)
435 Вызывает RemoveEdgeAndVerify( this, GraphConfig, MiddleNode, OutputNode, MiddleNodeOutputPin, OutputNodeInputPin)
439 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
441 Возвращает true
```

<a id="sym-513746"></a>

## UE::MovieGraph::Private::Tests::FGraphNodeBranchRestrictionIndividualNodeTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 451 · function

```
bool UE::MovieGraph::Private::Tests::FGraphNodeBranchRestrictionIndividualNodeTest::RunTest(const FString & Parameters)
```

AST · строки 451–621

```
453 Вызывает SetupTest(this)
461 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("GraphNodeRemoveEdgeTest");
462 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
463 Если (!GraphConfig)
465   Возвращает false
469 Объявляет — UMovieGraphNode* AnyNodeA = GraphConfig->ConstructRuntimeNode<UMovieGraphBranchNode>( UMovieGraphBranchNode::StaticClass());
472 Вызывает TestTrue( TEXT("AnyNodeA successfully added"), GraphConfig->GetNodes().Contains(AnyNodeA))
474 Если (!AnyNodeA)
476   Возвращает false
478 Объявляет — UMovieGraphNode* AnyNodeB = GraphConfig->ConstructRuntimeNode<UMovieGraphDeferredRenderPassNode>( UMovieGraphDeferredRenderPassNode::StaticClass());
481 Вызывает TestTrue( TEXT("AnyNodeB successfully added"), GraphConfig->GetNodes().Contains(AnyNodeB))
483 Если (!AnyNodeB)
485   Возвращает false
489 Объявляет — UMovieGraphNode* GlobalsNodeA = GraphConfig->ConstructRuntimeNode<UMovieGraphSetCVarValueNode>( UMovieGraphSetCVarValueNode::StaticClass());
492 Вызывает TestTrue( TEXT("GlobalsNodeA successfully added"), GraphConfig->GetNodes().Contains(GlobalsNodeA))
494 Если (!GlobalsNodeA)
496   Возвращает false
498 Объявляет — UMovieGraphNode* GlobalsNodeB = GraphConfig->ConstructRuntimeNode<UMovieGraphApplyCVarPresetNode>( UMovieGraphApplyCVarPresetNode::StaticClass());
501 Вызывает TestTrue( TEXT("GlobalsNodeB successfully added"), GraphConfig->GetNodes().Contains(GlobalsNodeB))
503 Если (!GlobalsNodeB)
505   Возвращает false
510 Объявляет — UMovieGraphNode* RenderLayerNodeA = GraphConfig->ConstructRuntimeNode<UDEPRECATED_DummyRenderLayerOnlyNode>( UDEPRECATED_DummyRenderLayerOnlyNode::StaticClass());
513 Вызывает TestTrue( TEXT("RenderLayerNodeA successfully added"), GraphConfig->GetNodes().Contains(RenderLayerNodeA))
515 Если (!RenderLayerNodeA)
517   Возвращает false
519 Объявляет — UMovieGraphNode* RenderLayerNodeB = GraphConfig->ConstructRuntimeNode<UDEPRECATED_DummyRenderLayerOnlyNode>( UDEPRECATED_DummyRenderLayerOnlyNode::StaticClass());
522 Вызывает TestTrue( TEXT("RenderLayerNodeB successfully added"), GraphConfig->GetNodes().Contains(RenderLayerNodeB))
524 Если (!RenderLayerNodeB)
526   Возвращает false
531 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeInputPinA = AnyNodeA->GetInputPins()[0];
532 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeOutputPinA = AnyNodeA->GetOutputPins()[0];
534 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeInputPinB = AnyNodeB->GetInputPins()[0];
535 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeOutputPinB = AnyNodeB->GetOutputPins()[0];
537 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeInputPinA = GlobalsNodeA->GetInputPins()[0];
538 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeOutputPinA = GlobalsNodeA->GetOutputPins()[0];
540 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeInputPinB = GlobalsNodeB->GetInputPins()[0];
541 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeOutputPinB = GlobalsNodeB->GetOutputPins()[0];
543 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeInputPinA = RenderLayerNodeA->GetInputPins()[0];
544 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeOutputPinA = RenderLayerNodeA->GetOutputPins()[0];
546 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeInputPinB = RenderLayerNodeB->GetInputPins()[0];
547 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeOutputPinB = RenderLayerNodeB->GetOutputPins()[0];
549 Если (!AnyNodeInputPinA || !AnyNodeOutputPinA || !AnyNodeInputPinB || !AnyNodeOutputPinB || !GlobalsNodeInputPinA || !GlobalsNodeOutputPinA || !GlobalsNodeInputPinB || !GlobalsNodeOutputPinB || !RenderLayerNodeInputPinA || !RenderLayerNodeOutputPinA || !RenderLayerNodeInputPinB || !RenderLayerNodeOutputPinB)
556   Вызывает AddError(TEXT("Unable to find all Pins for each Node."))
557   Возвращает false
564 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, AnyNodeA, AnyNodeB, AnyNodeOutputPinA, AnyNodeInputPinB)
569 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, AnyNodeA, GlobalsNodeA, AnyNodeOutputPinA, GlobalsNodeInputPinA)
574 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, AnyNodeA, RenderLayerNodeA, AnyNodeOutputPinA, RenderLayerNodeInputPinA)
584 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, GlobalsNodeA, GlobalsNodeB, GlobalsNodeOutputPinA, GlobalsNodeInputPinB)
589 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, GlobalsNodeA, AnyNodeB, GlobalsNodeOutputPinA, AnyNodeInputPinB)
594 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, GlobalsNodeA, RenderLayerNodeA, GlobalsNodeOutputPinA, RenderLayerNodeInputPinA)
604 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, RenderLayerNodeA, RenderLayerNodeB, RenderLayerNodeOutputPinA, RenderLayerNodeInputPinB)
609 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, RenderLayerNodeA, AnyNodeB, RenderLayerNodeOutputPinA, AnyNodeInputPinB)
614 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, RenderLayerNodeA, GlobalsNodeB, RenderLayerNodeOutputPinA, GlobalsNodeInputPinB)
618 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
620 Возвращает true
```

<a id="sym-513747"></a>

## UE::MovieGraph::Private::Tests::FGraphNodeBranchRestrictionUpstreamAndDownstreamTest::RunTest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Tests/MovieGraphTests.cpp, строка 639 · function

```
bool UE::MovieGraph::Private::Tests::FGraphNodeBranchRestrictionUpstreamAndDownstreamTest::RunTest(const FString & Parameters)
```

AST · строки 639–822

```
641 Вызывает SetupTest(this)
649 Объявляет — UMovieGraphConfig* GraphConfig = CreateNewMovieGraphConfig("GraphNodeRemoveEdgeTest");
650 Вызывает TestTrue(TEXT("MovieGraphConfig successfully created"), GraphConfig != nullptr)
651 Если (!GraphConfig)
653   Возвращает false
657 Объявляет — const UMovieGraphInput* NewInput = GraphConfig->AddInput();
658 Объявляет — const UMovieGraphOutput* NewOutput = GraphConfig->AddOutput();
659 Если (!NewInput || !NewOutput)
661   Вызывает AddError(TEXT("Unable to create new Input and Output."))
662   Возвращает false
665 Объявляет — UMovieGraphNode* InputNode = GraphConfig->GetInputNode();
666 Объявляет — UMovieGraphNode* OutputNode = GraphConfig->GetOutputNode();
667 Если (!InputNode || !OutputNode)
669   Вызывает AddError(TEXT("Unable to find Input and Output nodes."))
670   Возвращает false
674 Объявляет — UMovieGraphNode* AnyNode = GraphConfig->ConstructRuntimeNode<UMovieGraphBranchNode>(UMovieGraphBranchNode::StaticClass());
676 Вызывает TestTrue(TEXT("AnyNode successfully added"), GraphConfig->GetNodes().Contains(AnyNode))
677 Если (!AnyNode)
679   Возвращает false
682 Объявляет — UMovieGraphNode* GlobalsNode = GraphConfig->ConstructRuntimeNode<UMovieGraphSetCVarValueNode>(UMovieGraphSetCVarValueNode::StaticClass());
684 Вызывает TestTrue(TEXT("GlobalsNode successfully added"), GraphConfig->GetNodes().Contains(GlobalsNode))
685 Если (!GlobalsNode)
687   Возвращает false
690 Объявляет — UMovieGraphNode* RenderLayerNode = GraphConfig->ConstructRuntimeNode<UDEPRECATED_DummyRenderLayerOnlyNode>( UDEPRECATED_DummyRenderLayerOnlyNode::StaticClass());
693 Вызывает TestTrue( TEXT("RenderLayerNode successfully added"), GraphConfig->GetNodes().Contains(RenderLayerNode))
695 Если (!RenderLayerNode)
697   Возвращает false
701 Объявляет — const TObjectPtr<UMovieGraphPin> InputNodeGlobalsOutputPin = InputNode->GetOutputPins()[0];
702 Объявляет — const TObjectPtr<UMovieGraphPin> InputNodeRenderLayerOutputPin = InputNode->GetOutputPins()[1];
704 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeInputPin = AnyNode->GetInputPins()[0];
705 Объявляет — const TObjectPtr<UMovieGraphPin> AnyNodeOutputPin = AnyNode->GetOutputPins()[0];
707 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeInputPin = GlobalsNode->GetInputPins()[0];
708 Объявляет — const TObjectPtr<UMovieGraphPin> GlobalsNodeOutputPin = GlobalsNode->GetOutputPins()[0];
710 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeInputPin = RenderLayerNode->GetInputPins()[0];
711 Объявляет — const TObjectPtr<UMovieGraphPin> RenderLayerNodeOutputPin = RenderLayerNode->GetOutputPins()[0];
713 Объявляет — const TObjectPtr<UMovieGraphPin> OutputNodeGlobalsInputPin = OutputNode->GetInputPins()[0];
714 Объявляет — const TObjectPtr<UMovieGraphPin> OutputNodeRenderLayerInputPin = OutputNode->GetInputPins()[1];
716 Если (!InputNodeGlobalsOutputPin || !InputNodeRenderLayerOutputPin ||!AnyNodeInputPin || !AnyNodeOutputPin || !GlobalsNodeInputPin || !GlobalsNodeOutputPin || !RenderLayerNodeInputPin || !RenderLayerNodeOutputPin || !OutputNodeGlobalsInputPin || !OutputNodeRenderLayerInputPin)
721   Вызывает AddError(TEXT("Unable to find all Pins for Input, Output and other Nodes."))
722   Возвращает false
733 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, InputNode, GlobalsNode, InputNodeGlobalsOutputPin, GlobalsNodeInputPin)
736 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, GlobalsNode, AnyNode, GlobalsNodeOutputPin, AnyNodeInputPin)
739 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, AnyNode, OutputNode, AnyNodeOutputPin, OutputNodeGlobalsInputPin)
743 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, AnyNode, OutputNode, AnyNodeOutputPin, OutputNodeRenderLayerInputPin)
746 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, AnyNode, RenderLayerNode, AnyNodeOutputPin, RenderLayerNodeInputPin)
750 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
752 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, InputNode, RenderLayerNode, InputNodeGlobalsOutputPin, RenderLayerNodeInputPin)
756 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
762 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, GlobalsNode, OutputNode, GlobalsNodeOutputPin, OutputNodeGlobalsInputPin)
766 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
768 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, GlobalsNode, OutputNode, GlobalsNodeOutputPin, OutputNodeRenderLayerInputPin)
780 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, InputNode, RenderLayerNode, InputNodeRenderLayerOutputPin, RenderLayerNodeInputPin)
783 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, RenderLayerNode, AnyNode, RenderLayerNodeOutputPin, AnyNodeInputPin)
786 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, AnyNode, OutputNode, AnyNodeOutputPin, OutputNodeRenderLayerInputPin)
790 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, AnyNode, OutputNode, AnyNodeOutputPin, OutputNodeGlobalsInputPin)
793 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, AnyNode, GlobalsNode, AnyNodeOutputPin, GlobalsNodeInputPin)
797 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
799 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, InputNode, GlobalsNode, InputNodeRenderLayerOutputPin, GlobalsNodeInputPin)
803 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
809 Вызывает ConnectAndTestEdges_ExpectedFailure( this, GraphConfig, RenderLayerNode, OutputNode, RenderLayerNodeOutputPin, OutputNodeGlobalsInputPin)
813 Вызывает RemoveAllEdgesFromAllNodes(GraphConfig)
815 Вызывает ConnectAndTestEdges_ExpectedSuccess( this, GraphConfig, RenderLayerNode, OutputNode, RenderLayerNodeOutputPin, OutputNodeRenderLayerInputPin)
819 Вызывает OpenGraphConfigInEditorIfDesired(GraphConfig)
821 Возвращает true
```

<a id="sym-513748"></a>

## SMovieGraphCollectionsHeaderWidget::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SModifierCollectionsHeader.cpp, строка 14 · function

```
void SMovieGraphCollectionsHeaderWidget::Construct(const FArguments & InArgs)
```

AST · строки 14–91

```
16 Записывает в WeakModifierInterface значение InArgs._WeakModifierInterface.Get()
17 Записывает в OnCollectionPicked значение InArgs._OnCollectionPicked
20 Объявляет — const TSharedRef<SLayeredImage> AddIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Background"));
24 Вызывает AddIcon->AddLayer(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Overlay"))
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("CollectionsHeaderText", "Collections")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0, 0, 0) [ SNew(SComboButton) .ToolTipText(LOCTEXT("AddCollectionToModifierTooltip", "Add a collection that will be affected by the configured modifiers.")) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ContentPadding(0) .HasDownArrow(false) .OnGetMenuContent_Lambda([this]() { const UObject* ModifierNode = WeakModifierInterface.GetObject(); return SNew(SMovieGraphCollectionPicker) .Graph(IsValid(ModifierNode) ? ModifierNode->GetTypedOuter<UMovieGraphConfig>() : nullptr) .OnFilter_Lambda([this](const FName CollectionName) { if (WeakModifierInterface.IsValid()) { return !WeakModifierInterface.Get()->GetAllCollections().Contains(CollectionName); } return false; }) .OnCollectionPicked_Lambda([this](const FName PickedCollectionName) { if (WeakModifierInterface.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddCollectionToModifier", "Add Collection to Modifier")); WeakModifierInterface.Get()->AddCollection(PickedCollectionName); if (OnCollectionPicked.IsBound()) { OnCollectionPicked.Execute(PickedCollectionName); } } }); }) .ButtonContent() [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ AddIcon ] ] ] ]
```

<a id="sym-513749"></a>

## SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SModifierCollectionsHeader.cpp, строка 50 · function

```
SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102()
```

Лямбда AST · строки 50–79

```
49 Захват лямбды — [this]
51 Объявляет — const UObject* ModifierNode = WeakModifierInterface.GetObject();
53 Возвращает SNew(SMovieGraphCollectionPicker) .Graph(IsValid(ModifierNode) ? ModifierNode->GetTypedOuter<UMovieGraphConfig>() : nullptr) .OnFilter_Lambda([this](const FName CollectionName) { if (WeakModifierInterface.IsValid()) { return !WeakModifierInterface.Get()->GetAllCollections().Contains(CollectionName); } return false; }) .OnCollectionPicked_Lambda([this](const FName PickedCollectionName) { if (WeakModifierInterface.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddCollectionToModifier", "Add Collection to Modifier")); WeakModifierInterface.Get()->AddCollection(PickedCollectionName); if (OnCollectionPicked.IsBound()) { OnCollectionPicked.Execute(PickedCollectionName); } } })
```

<a id="sym-513750"></a>

## SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102::__anon6a99b2500202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SModifierCollectionsHeader.cpp, строка 57 · function

```
SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102::__anon6a99b2500202(const FName CollectionName)
```

Лямбда AST · строки 57–64

```
56 Захват лямбды — [this]
58 Если (WeakModifierInterface.IsValid())
60   Возвращает !WeakModifierInterface.Get()->GetAllCollections().Contains(CollectionName)
63 Возвращает false
```

<a id="sym-513751"></a>

## SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102::__anon6a99b2500302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SModifierCollectionsHeader.cpp, строка 66 · function

```
SMovieGraphCollectionsHeaderWidget::Construct::__anon6a99b2500102::__anon6a99b2500302(const FName PickedCollectionName)
```

Лямбда AST · строки 66–78

```
65 Захват лямбды — [this]
67 Если (WeakModifierInterface.IsValid())
69   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCollectionToModifier", "Add Collection to Modifier"));
71   Вызывает WeakModifierInterface.Get()->AddCollection(PickedCollectionName)
73   Если (OnCollectionPicked.IsBound())
75     Вызывает OnCollectionPicked.Execute(PickedCollectionName)
```

<a id="sym-513752"></a>

## SMovieGraphCollectionPicker::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphCollectionPicker.cpp, строка 10 · function

```
void SMovieGraphCollectionPicker::Construct(const FArguments & InArgs)
```

AST · строки 10–25

```
12 Записывает в CurrentGraph значение InArgs._Graph.Get()
13 Записывает в OnCollectionPicked значение InArgs._OnCollectionPicked
14 Записывает в OnFilter значение InArgs._OnFilter
16 Вызывает SMovieGraphSimplePicker::Construct(SMovieGraphSimplePicker::FArguments() .OnGetRowText_Lambda([](FName InCollectionName) { return FText::FromName(InCollectionName); }) .Title(LOCTEXT("PickCollectionHelpText", "Pick a Collection")) .DataSourceEmptyMessage(LOCTEXT("NoCollectionsFoundWarning", "No collections found.")) .OnItemPicked(OnCollectionPicked))
24 Вызывает UpdateDataSource()
```

<a id="sym-513753"></a>

## SMovieGraphCollectionPicker::Construct::__anon45c19c950102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphCollectionPicker.cpp, строка 17 · function

```
SMovieGraphCollectionPicker::Construct::__anon45c19c950102(FName InCollectionName)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает FText::FromName(InCollectionName)
```

<a id="sym-513754"></a>

## SMovieGraphCollectionPicker::UpdateDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphCollectionPicker.cpp, строка 27 · function

```
void SMovieGraphCollectionPicker::UpdateDataSource()
```

AST · строки 27–64

```
29 Если (!CurrentGraph)
31   Завершает вызов без значения
34 Объявляет — TSet<UMovieGraphConfig*> Subgraphs;
35 Вызывает CurrentGraph->GetAllContainedSubgraphs(Subgraphs)
37 Объявляет — TArray<UMovieGraphConfig*> AllGraphs = { CurrentGraph };
38 Перебор — for (UMovieGraphConfig* Subgraph : Subgraphs)
40   Вызывает AllGraphs.Add(Subgraph)
43 Перебор — for (const UMovieGraphConfig* Graph : AllGraphs)
45   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : Graph->GetNodes())
47     Если (const TObjectPtr<UMovieGraphCollectionNode> CollectionNode = Cast<UMovieGraphCollectionNode>(Node))
49       Объявляет — const FName CollectionName = FName(CollectionNode->Collection->GetCollectionName());
50       Объявляет — bool bIncludeCollection = true;
52       Если (OnFilter.IsBound())
54         Записывает в bIncludeCollection значение OnFilter.Execute(CollectionName)
57       Если (bIncludeCollection)
59         Вызывает DataSource.AddUnique(CollectionName)
```

<a id="sym-513755"></a>

## SMoviePipelineGraphPanel::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 71 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void SMoviePipelineGraphPanel::Construct(const FArguments & InArgs)
```

AST · строки 71–141

```
73 Записывает в OnGraphSelectionChangedEvent значение InArgs._OnGraphSelectionChanged
76 Записывает в PipelineQueueEditorWidget значение SNew(SMoviePipelineQueueEditor) .OnEditConfigRequested(this, &SMoviePipelineGraphPanel::OnEditJobConfigRequested) .OnPresetChosen(this, &SMoviePipelineGraphPanel::OnJobPresetChosen) .OnJobSelectionChanged(this, &SMoviePipelineGraphPanel::OnSelectionChanged)
84 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
85 Вызывает check(Subsystem)
87 Объявляет — TArray<UMoviePipelineExecutorJob*> Jobs;
88 Если (Subsystem->GetQueue()->GetJobs().Num() > 0)
90   Вызывает Jobs.Add(Subsystem->GetQueue()->GetJobs()[0])
95 Вызывает PipelineQueueEditorWidget->SetSelectedJobs(Jobs)
98 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
99 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SMoviePipelineGraphPanel::OnSelectedNodesChanged)
100 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SMoviePipelineGraphPanel::OnNodeDoubleClicked)
101 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &SMoviePipelineGraphPanel::OnNodeTitleCommitted)
103 Записывает в CurrentGraph значение InArgs._Graph
105 Объявляет — UMoviePipelineEdGraph* EdGraph = Cast<UMoviePipelineEdGraph>(CurrentGraph->PipelineEdGraph);
113 Если (!EdGraph)
115   Записывает в EdGraph значение Cast<UMoviePipelineEdGraph>(FBlueprintEditorUtils::CreateNewGraph(CurrentGraph, TEXT("MoviePipelineEdGraph"), UMoviePipelineEdGraph::StaticClass(), UMovieGraphSchema::StaticClass()))
119   Записывает в CurrentGraph->PipelineEdGraph значение EdGraph
120   Вызывает EdGraph->InitFromRuntimeGraph(CurrentGraph)
122   Объявляет — const UEdGraphSchema* Schema = EdGraph->GetSchema();
123   Вызывает Schema->CreateDefaultNodesForGraph(*EdGraph)
125 Иначе
127   Вызывает EdGraph->InitFromRuntimeGraph(CurrentGraph)
130 Вызывает MakeEditorCommands()
132 Операция — ChildSlot [ SAssignNew(GraphEditorWidget, SGraphEditor) .IsEditable(true) .GraphToEdit(EdGraph) .AdditionalCommands(GraphEditorCommands) .GraphEvents(InEvents) .Appearance(this, &SMoviePipelineGraphPanel::GetGraphAppearanceInfo) ]
```

<a id="sym-513756"></a>

## SMoviePipelineGraphPanel::MakeEditorCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 145 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void SMoviePipelineGraphPanel::MakeEditorCommands()
```

AST · строки 145–234

```
147 Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
149 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnCreateComment) )
154 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::SelectAllNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanSelectAllNodes) )
159 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanDeleteSelectedNodes) )
164 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanCopySelectedNodes) )
169 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanCutSelectedNodes) )
174 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::PasteNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanPasteNodes) )
179 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::DuplicateNodes), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanDuplicateNodes) )
184 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().EnableNodes, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes, ENodeEnabledState::Enabled), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanDisableSelectedNodes), FGetActionCheckState::CreateSP(this, &SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes, ENodeEnabledState::Enabled) )
190 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DisableNodes, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes, ENodeEnabledState::Disabled), FCanExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::CanDisableSelectedNodes), FGetActionCheckState::CreateSP(this, &SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes, ENodeEnabledState::Disabled) )
197 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignTop) )
201 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignMiddle) )
205 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignBottom) )
209 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignLeft) )
213 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignCenter) )
217 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnAlignRight) )
221 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnStraightenConnections) )
226 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnDistributeNodesH) )
230 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnDistributeNodesV) )
```

<a id="sym-513757"></a>

## SMoviePipelineGraphPanel::OnCreateComment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 236 · function

```
void SMoviePipelineGraphPanel::OnCreateComment() const
```

AST · строки 236–251

```
238 Если (CurrentGraph)
240   Объявляет — FMovieGraphSchemaAction_NewComment CommentAction;
242   Объявляет — const TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(CurrentGraph->PipelineEdGraph);
243   Объявляет — FVector2f Location = FVector2f::ZeroVector;
244   Если (GraphEditorPtr)
246     Записывает в Location значение GraphEditorPtr->GetPasteLocation2f()
249   Вызывает CommentAction.PerformAction(CurrentGraph->PipelineEdGraph, nullptr, Location)
```

<a id="sym-513758"></a>

## SMoviePipelineGraphPanel::SelectAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 253 · function

```
void SMoviePipelineGraphPanel::SelectAllNodes()
```

Передаёт управление GraphEditorWidget->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает GraphEditorWidget->SelectAllNodes()
```

<a id="sym-513759"></a>

## SMoviePipelineGraphPanel::CanSelectAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 259 · function

```
bool SMoviePipelineGraphPanel::CanSelectAllNodes() const
```

Возвращает результат GraphEditorWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает GraphEditorWidget.IsValid()
```

<a id="sym-513760"></a>

## SMoviePipelineGraphPanel::CanDeleteSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 264 · function

```
bool SMoviePipelineGraphPanel::CanDeleteSelectedNodes() const
```

AST · строки 264–298

```
266 Если (GraphEditorWidget->GetSelectedNodes().IsEmpty())
268   Возвращает false
271 Перебор — for (UObject* Object : GraphEditorWidget->GetSelectedNodes())
273   Объявляет — const UMoviePipelineEdGraphNodeBase* GraphNode = Cast<UMoviePipelineEdGraphNodeBase>(Object);
278   Если (!GraphNode)
280     Переходит к следующей итерации — continue;
284   Если (!GraphNode->CanUserDeleteNode())
286     Возвращает false
291   Если (!GraphNode->GetRuntimeNode())
293     Возвращает false
297 Возвращает true
```

<a id="sym-513761"></a>

## SMoviePipelineGraphPanel::DeleteSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 300 · function

```
void SMoviePipelineGraphPanel::DeleteSelectedNodes()
```

AST · строки 300–349

```
302 Объявляет — TArray<UMovieGraphNode*> NodesToDelete;
303 Объявляет — TArray<UEdGraphNode*> EdNodesToDelete;
305 Перебор — for (UObject* Object : GraphEditorWidget->GetSelectedNodes())
307   Объявляет — const UMoviePipelineEdGraphNodeBase* GraphNode = Cast<UMoviePipelineEdGraphNodeBase>(Object);
308   Если (GraphNode && GraphNode->CanUserDeleteNode())
310     Вызывает NodesToDelete.Add(GraphNode->GetRuntimeNode())
311     Переходит к следующей итерации — continue;
314   Объявляет — UEdGraphNode* EdGraphNode = Cast<UEdGraphNode>(Object);
315   Если (EdGraphNode && EdGraphNode->CanUserDeleteNode())
317     Вызывает EdNodesToDelete.Add(EdGraphNode)
321 Объявляет — UMoviePipelineEdGraph* Graph = Cast<UMoviePipelineEdGraph>(GraphEditorWidget->GetCurrentGraph());
323 Объявляет — const bool bShouldActuallyTransact = Graph && (NodesToDelete.Num() > 0 || EdNodesToDelete.Num() > 0);
324 Объявляет — const FScopedTransaction Transaction( FGenericCommands::Get().Delete->GetDescription(), bShouldActuallyTransact);
327 Если (bShouldActuallyTransact)
330   Если (!NodesToDelete.IsEmpty())
332     Перебор — for (UMovieGraphNode* Node : NodesToDelete)
334       Вызывает Graph->GetPipelineGraph()->RemoveNode(Node)
339   Если (!EdNodesToDelete.IsEmpty())
341     Перебор — for (UEdGraphNode* EdGraphNode : EdNodesToDelete)
343       Вызывает Graph->RemoveNode(EdGraphNode)
348 Вызывает ClearGraphSelection()
```

<a id="sym-513762"></a>

## SMoviePipelineGraphPanel::CopySelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 351 · function

```
void SMoviePipelineGraphPanel::CopySelectedNodes()
```

AST · строки 351–381

```
353 Если (GraphEditorWidget.IsValid())
355   Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditorWidget->GetSelectedNodes();
357   Перебор — for (UObject* SelectedNode : SelectedNodes)
359     Объявляет — UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(SelectedNode);
362     Вызывает GraphNode->PrepareForCopying()
367   Объявляет — FString ExportedText;
368   Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
369   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
373   Перебор — for (UObject* SelectedNode : SelectedNodes)
375     Если (UMoviePipelineEdGraphNodeBase* MovieGraphNode = Cast<UMoviePipelineEdGraphNodeBase>(SelectedNode))
377       Вызывает MovieGraphNode->PostCopy()
```

<a id="sym-513763"></a>

## SMoviePipelineGraphPanel::CanCopySelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 383 · function

```
bool SMoviePipelineGraphPanel::CanCopySelectedNodes() const
```

AST · строки 383–419

```
387 Объявляет — bool bAtLeastOneCopyableNode = false;
388 Если (GraphEditorWidget.IsValid())
390   Перебор — for (UObject* Object : GraphEditorWidget->GetSelectedNodes())
392     Если (const UMoviePipelineEdGraphNodeBase* GraphNode = Cast<UMoviePipelineEdGraphNodeBase>(Object))
395       Если (!GraphNode->GetRuntimeNode())
397         Возвращает false
400       Если (GraphNode->CanDuplicateNode())
402         Записывает в bAtLeastOneCopyableNode значение true
403         Выходит из ближайшего цикла или switch — break;
406     Иначе
406       Если (const UEdGraphNode* EdGraphNode = Cast<UEdGraphNode>(Object))
409         Если (EdGraphNode->CanDuplicateNode())
411           Записывает в bAtLeastOneCopyableNode значение true
412           Выходит из ближайшего цикла или switch — break;
418 Возвращает bAtLeastOneCopyableNode
```

<a id="sym-513764"></a>

## SMoviePipelineGraphPanel::CutSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 421 · function

```
void SMoviePipelineGraphPanel::CutSelectedNodes()
```

AST · строки 421–425

```
423 Вызывает CopySelectedNodes()
424 Вызывает DeleteSelectedNodes()
```

<a id="sym-513765"></a>

## SMoviePipelineGraphPanel::CanCutSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 427 · function

```
bool SMoviePipelineGraphPanel::CanCutSelectedNodes() const
```

AST · строки 427–430

```
429 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-513766"></a>

## SMoviePipelineGraphPanel::PasteNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 432 · function

```
void SMoviePipelineGraphPanel::PasteNodes()
```

AST · строки 432–438

```
434 Если (GraphEditorWidget.IsValid())
436   Вызывает PasteNodesHere(GraphEditorWidget->GetPasteLocation2f())
```

<a id="sym-513767"></a>

## SMoviePipelineGraphPanel::PasteNodesHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 440 · function

```
void SMoviePipelineGraphPanel::PasteNodesHere(const FVector2D & Location)
```

AST · строки 440–510

```
442 Если (!GraphEditorWidget.IsValid() || !CurrentGraph->PipelineEdGraph)
444   Завершает вызов без значения
447 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteNodes_Transaction", "Movie Graph Paste Node(s)"));
448 Объявляет — UMoviePipelineEdGraph* EdGraph = Cast<UMoviePipelineEdGraph>(CurrentGraph->PipelineEdGraph);
449 Вызывает EdGraph->Modify()
452 Вызывает GraphEditorWidget->ClearSelectionSet()
455 Объявляет — FString TextToImport;
456 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
459 Объявляет — TSet<UEdGraphNode*> PastedNodes;
460 Вызывает FEdGraphUtilities::ImportNodesFromText(EdGraph, TextToImport, PastedNodes)
463 Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
465 Объявляет — int32 AvgCount = 0;
467 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
469   Если (PastedNode)
471     Обновляет AvgNodePosition.X операцией += с PastedNode->NodePosX
472     Обновляет AvgNodePosition.Y операцией += с PastedNode->NodePosY
473     Операция — ++AvgCount
477 Если (AvgCount > 0)
479   Объявляет — float InvNumNodes = 1.0f / float(AvgCount);
480   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
481   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
484 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
486   Вызывает GraphEditorWidget->SetNodeSelection(PastedNode, true)
489   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - AvgNodePosition.X) + Location.X
490   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - AvgNodePosition.Y) + Location.Y
492   Вызывает PastedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
494   Вызывает PastedNode->CreateNewGuid()
496   Если (UMoviePipelineEdGraphNodeBase* PastedEdGraphNode = Cast<UMoviePipelineEdGraphNodeBase>(PastedNode))
498     Если (UMovieGraphNode* PastedRuntimeNode = PastedEdGraphNode->GetRuntimeNode())
501       Вызывает CurrentGraph->AddNode(PastedRuntimeNode)
504       Вызывает PastedEdGraphNode->PostPaste()
509 Вызывает GraphEditorWidget->NotifyGraphChanged()
```

<a id="sym-513768"></a>

## SMoviePipelineGraphPanel::CanPasteNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 512 · function

```
bool SMoviePipelineGraphPanel::CanPasteNodes() const
```

AST · строки 512–518

```
514 Объявляет — FString ClipboardContent;
515 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
517 Возвращает FEdGraphUtilities::CanImportNodesFromText(CurrentGraph->PipelineEdGraph, ClipboardContent)
```

<a id="sym-513769"></a>

## SMoviePipelineGraphPanel::DuplicateNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 520 · function

```
void SMoviePipelineGraphPanel::DuplicateNodes()
```

AST · строки 520–524

```
522 Вызывает CopySelectedNodes()
523 Вызывает PasteNodes()
```

<a id="sym-513770"></a>

## SMoviePipelineGraphPanel::CanDuplicateNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 526 · function

```
bool SMoviePipelineGraphPanel::CanDuplicateNodes() const
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает CanCopySelectedNodes()
```

<a id="sym-513771"></a>

## SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 531 · function

```
void SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes(const ENodeEnabledState NewState) const
```

AST · строки 531–550

```
533 Если (!GraphEditorWidget.IsValid())
535   Завершает вызов без значения
538 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNodeEnabledState", "Set Node Enabled State"));
540 Перебор — for (UObject* SelectedNode : GraphEditorWidget->GetSelectedNodes())
542   Если (UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode))
544     Вызывает SelectedGraphNode->Modify()
545     Вызывает SelectedGraphNode->SetEnabledState(NewState)
549 Вызывает GraphEditorWidget->NotifyGraphChanged()
```

<a id="sym-513772"></a>

## SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 552 · function

```
ECheckBoxState SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes(const ENodeEnabledState EnabledStateToCheck) const
```

AST · строки 552–587

```
554 Если (!GraphEditorWidget.IsValid())
556   Возвращает ECheckBoxState::Unchecked
559 Объявляет — ECheckBoxState CheckBoxState = ECheckBoxState::Undetermined;
561 Перебор — for (UObject* SelectedNode : GraphEditorWidget->GetSelectedNodes())
563   Если (const UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode))
565     Объявляет — const ENodeEnabledState NodeEnabledState = SelectedGraphNode->GetDesiredEnabledState();
566     Объявляет — const ECheckBoxState NewCheckBoxState = (NodeEnabledState == EnabledStateToCheck) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
569     Если (CheckBoxState == ECheckBoxState::Undetermined)
571       Записывает в CheckBoxState значение NewCheckBoxState
572       Переходит к следующей итерации — continue;
576     Если (NewCheckBoxState != CheckBoxState)
578       Записывает в CheckBoxState значение ECheckBoxState::Undetermined
579       Выходит из ближайшего цикла или switch — break;
582     Записывает в CheckBoxState значение NewCheckBoxState
586 Возвращает CheckBoxState
```

<a id="sym-513773"></a>

## SMoviePipelineGraphPanel::CanDisableSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 589 · function

```
bool SMoviePipelineGraphPanel::CanDisableSelectedNodes() const
```

AST · строки 589–600

```
591 Перебор — for (const UMovieGraphNode* SelectedModelNode : GetSelectedModelNodes())
593   Если (!SelectedModelNode->CanBeDisabled())
595     Возвращает false
599 Возвращает true
```

<a id="sym-513774"></a>

## SMoviePipelineGraphPanel::OnAlignTop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 602 · function

```
void SMoviePipelineGraphPanel::OnAlignTop()
```

AST · строки 602–608

```
604 Если (GraphEditorWidget.IsValid())
606   Вызывает GraphEditorWidget->OnAlignTop()
```

<a id="sym-513775"></a>

## SMoviePipelineGraphPanel::OnAlignMiddle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 610 · function

```
void SMoviePipelineGraphPanel::OnAlignMiddle()
```

AST · строки 610–616

```
612 Если (GraphEditorWidget.IsValid())
614   Вызывает GraphEditorWidget->OnAlignMiddle()
```

<a id="sym-513776"></a>

## SMoviePipelineGraphPanel::OnAlignBottom

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 618 · function

```
void SMoviePipelineGraphPanel::OnAlignBottom()
```

AST · строки 618–624

```
620 Если (GraphEditorWidget.IsValid())
622   Вызывает GraphEditorWidget->OnAlignBottom()
```

<a id="sym-513777"></a>

## SMoviePipelineGraphPanel::OnAlignLeft

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 626 · function

```
void SMoviePipelineGraphPanel::OnAlignLeft()
```

AST · строки 626–632

```
628 Если (GraphEditorWidget.IsValid())
630   Вызывает GraphEditorWidget->OnAlignLeft()
```

<a id="sym-513778"></a>

## SMoviePipelineGraphPanel::OnAlignCenter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 634 · function

```
void SMoviePipelineGraphPanel::OnAlignCenter()
```

AST · строки 634–640

```
636 Если (GraphEditorWidget.IsValid())
638   Вызывает GraphEditorWidget->OnAlignCenter()
```

<a id="sym-513779"></a>

## SMoviePipelineGraphPanel::OnAlignRight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 642 · function

```
void SMoviePipelineGraphPanel::OnAlignRight()
```

AST · строки 642–648

```
644 Если (GraphEditorWidget.IsValid())
646   Вызывает GraphEditorWidget->OnAlignRight()
```

<a id="sym-513780"></a>

## SMoviePipelineGraphPanel::OnStraightenConnections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 650 · function

```
void SMoviePipelineGraphPanel::OnStraightenConnections()
```

AST · строки 650–656

```
652 Если (GraphEditorWidget.IsValid())
654   Вызывает GraphEditorWidget->OnStraightenConnections()
```

<a id="sym-513781"></a>

## SMoviePipelineGraphPanel::OnDistributeNodesH

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 658 · function

```
void SMoviePipelineGraphPanel::OnDistributeNodesH()
```

AST · строки 658–664

```
660 Если (GraphEditorWidget.IsValid())
662   Вызывает GraphEditorWidget->OnDistributeNodesH()
```

<a id="sym-513782"></a>

## SMoviePipelineGraphPanel::OnDistributeNodesV

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 666 · function

```
void SMoviePipelineGraphPanel::OnDistributeNodesV()
```

AST · строки 666–672

```
668 Если (GraphEditorWidget.IsValid())
670   Вызывает GraphEditorWidget->OnDistributeNodesV()
```

<a id="sym-513783"></a>

## SMoviePipelineGraphPanel::ClearGraphSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 674 · function

```
void SMoviePipelineGraphPanel::ClearGraphSelection() const
```

Передаёт управление GraphEditorWidget->ClearSelectionSet без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает GraphEditorWidget->ClearSelectionSet()
```

<a id="sym-513784"></a>

## SMoviePipelineGraphPanel::GetGraphEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 679 · function

```
TWeakPtr<SGraphEditor> SMoviePipelineGraphPanel::GetGraphEditor() const
```

Возвращает результат GraphEditorWidget.ToWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает GraphEditorWidget.ToWeakPtr()
```

<a id="sym-513785"></a>

## SMoviePipelineGraphPanel::MatchesContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 684 · function

```
bool SMoviePipelineGraphPanel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 684–689

```
688 Возвращает true
```

<a id="sym-513786"></a>

## SMoviePipelineGraphPanel::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 691 · function

```
void SMoviePipelineGraphPanel::PostUndo(bool bSuccess)
```

AST · строки 691–718

```
693 Если (bSuccess)
695   Если (CurrentGraph)
697     Вызывает CurrentGraph->OnGraphChangedDelegate.Broadcast()
700   Если (GraphEditorWidget.IsValid())
704     Если (!GraphEditorWidget->GetCurrentGraph() || !GraphEditorWidget->GetCurrentGraph()->GetSchema())
706       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(CurrentGraph)
707       Завершает вызов без значения
713     Вызывает GraphEditorWidget->NotifyGraphChanged()
715     Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-513787"></a>

## SMoviePipelineGraphPanel::OnSelectedNodesChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 720 · function

```
void SMoviePipelineGraphPanel::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 720–750

```
722 Объявляет — TArray<UObject*> SelectedObjects;
723 Перебор — for (UObject* Obj : NewSelection)
726   Если (const UMoviePipelineEdGraphNodeBase* NodeBase = Cast<UMoviePipelineEdGraphNodeBase>(Obj))
728     Если (UMovieGraphNode* GraphNode = NodeBase->GetRuntimeNode())
731       Если (const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(GraphNode))
733         Вызывает SelectedObjects.Add(VariableNode->GetVariable())
735       Иначе
737         Вызывает SelectedObjects.Add(GraphNode)
741   Иначе
741     Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(Obj))
745       Вызывает SelectedObjects.Add(CommentNode)
749 Вызывает OnGraphSelectionChangedEvent.ExecuteIfBound(SelectedObjects)
```

<a id="sym-513788"></a>

## SMoviePipelineGraphPanel::OnNodeDoubleClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 752 · function

```
void SMoviePipelineGraphPanel::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

AST · строки 752–761

```
754 Если (Node != nullptr)
756   Если (UObject* Object = Node->GetJumpTargetForDoubleClick())
758     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
```

<a id="sym-513789"></a>

## SMoviePipelineGraphPanel::OnNodeTitleCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 763 · function

```
void SMoviePipelineGraphPanel::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 763–771

```
765 Если (NodeBeingChanged)
767   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("K2_RenameNode", "RenameNode", "Rename Node"));
768   Вызывает NodeBeingChanged->Modify()
769   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-513790"></a>

## SMoviePipelineGraphPanel::GetGraphAppearanceInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 773 · function

```
FGraphAppearanceInfo SMoviePipelineGraphPanel::GetGraphAppearanceInfo() const
```

AST · строки 773–780

```
775 Объявляет — FGraphAppearanceInfo AppearanceInfo;
776 Записывает в AppearanceInfo.CornerText значение LOCTEXT("EditorCornerText", "Movie Graph Config")
777 Записывает в AppearanceInfo.PIENotifyText значение LOCTEXT("PIENotifyText", "RENDERING")
779 Возвращает AppearanceInfo
```

<a id="sym-513791"></a>

## SMoviePipelineGraphPanel::OnRenderLocalRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 782 · function

```
FReply SMoviePipelineGraphPanel::OnRenderLocalRequested()
```

AST · строки 782–794

```
784 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
785 Вызывает check(Subsystem)
787 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
788 Объявляет — TSubclassOf<UMoviePipelineExecutorBase> ExecutorClass = ProjectSettings->DefaultLocalExecutor.TryLoadClass<UMoviePipelineExecutorBase>();
791 Вызывает check(ExecutorClass != nullptr)
792 Вызывает Subsystem->RenderQueueWithExecutor(ExecutorClass)
793 Возвращает FReply::Handled()
```

<a id="sym-513792"></a>

## SMoviePipelineGraphPanel::IsRenderLocalEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 796 · function

```
bool SMoviePipelineGraphPanel::IsRenderLocalEnabled() const
```

AST · строки 796–818

```
798 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
799 Вызывает check(Subsystem)
801 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
802 Объявляет — const bool bHasExecutor = ProjectSettings->DefaultLocalExecutor.TryLoadClass<UMoviePipelineExecutorBase>() != nullptr;
803 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
804 Объявляет — const bool bConfigWindowIsOpen = WeakEditorWindow.IsValid();
806 Объявляет — bool bAtLeastOneJobAvailable = false;
807 Перебор — for (UMoviePipelineExecutorJob* Job : Subsystem->GetQueue()->GetJobs())
809   Если (!Job->IsConsumed() && Job->IsEnabled())
811     Записывает в bAtLeastOneJobAvailable значение true
812     Выходит из ближайшего цикла или switch — break;
816 Объявляет — const bool bWorldIsActive = GEditor->IsPlaySessionInProgress();
817 Возвращает bHasExecutor && bNotRendering && bAtLeastOneJobAvailable && !bWorldIsActive && !bConfigWindowIsOpen
```

<a id="sym-513793"></a>

## SMoviePipelineGraphPanel::OnRenderRemoteRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 820 · function

```
FReply SMoviePipelineGraphPanel::OnRenderRemoteRequested()
```

AST · строки 820–833

```
822 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
823 Вызывает check(Subsystem)
825 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
826 Объявляет — TSubclassOf<UMoviePipelineExecutorBase> ExecutorClass = ProjectSettings->DefaultRemoteExecutor.TryLoadClass<UMoviePipelineExecutorBase>();
829 Вызывает check(ExecutorClass != nullptr)
831 Вызывает Subsystem->RenderQueueWithExecutor(ExecutorClass)
832 Возвращает FReply::Handled()
```

<a id="sym-513794"></a>

## SMoviePipelineGraphPanel::IsRenderRemoteEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 835 · function

```
bool SMoviePipelineGraphPanel::IsRenderRemoteEnabled() const
```

AST · строки 835–856

```
837 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
838 Вызывает check(Subsystem)
840 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
841 Объявляет — const bool bHasExecutor = ProjectSettings->DefaultRemoteExecutor.TryLoadClass<UMoviePipelineExecutorBase>() != nullptr;
842 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
843 Объявляет — const bool bConfigWindowIsOpen = WeakEditorWindow.IsValid();
845 Объявляет — bool bAtLeastOneJobAvailable = false;
846 Перебор — for (UMoviePipelineExecutorJob* Job : Subsystem->GetQueue()->GetJobs())
848   Если (!Job->IsConsumed() && Job->IsEnabled())
850     Записывает в bAtLeastOneJobAvailable значение true
851     Выходит из ближайшего цикла или switch — break;
855 Возвращает bHasExecutor && bNotRendering && bAtLeastOneJobAvailable && !bConfigWindowIsOpen
```

<a id="sym-513795"></a>

## SMoviePipelineGraphPanel::OnJobPresetChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 858 · function

```
void SMoviePipelineGraphPanel::OnJobPresetChosen(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

AST · строки 858–867

```
860 Объявляет — UMovieRenderPipelineProjectSettings* ProjectSettings = GetMutableDefault<UMovieRenderPipelineProjectSettings>();
861 Если (!InShot.IsValid() && InJob.IsValid())
864   Записывает в ProjectSettings->LastPresetOrigin значение InJob->GetPresetOrigin()
866 Вызывает ProjectSettings->SaveConfig()
```

<a id="sym-513796"></a>

## SMoviePipelineGraphPanel::OnEditJobConfigRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 869 · function

```
void SMoviePipelineGraphPanel::OnEditJobConfigRequested(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

AST · строки 869–928

```
871 Если (!InJob.IsValid())
873   Завершает вызов без значения
877 Если (WeakEditorWindow.IsValid())
879   Объявляет — FWidgetPath ExistingWindowPath;
880   Если (FSlateApplication::Get().FindPathToWidget(WeakEditorWindow.Pin().ToSharedRef(), ExistingWindowPath, EVisibility::All))
882     Вызывает WeakEditorWindow.Pin()->BringToFront()
883     Вызывает FSlateApplication::Get().SetAllUserFocus(ExistingWindowPath, EFocusCause::SetDirectly)
886   Завершает вызов без значения
889 Объявляет — TSubclassOf<UMoviePipelineConfigBase> ConfigType;
890 Объявляет — UMoviePipelineConfigBase* BasePreset = nullptr;
891 Объявляет — UMoviePipelineConfigBase* BaseConfig = nullptr;
892 Если (InShot.IsValid())
894   Записывает в ConfigType значение UMoviePipelineShotConfig::StaticClass()
895   Записывает в BasePreset значение InShot->GetShotOverridePresetOrigin()
896   Записывает в BaseConfig значение InShot->GetShotOverrideConfiguration()
898 Иначе
900   Записывает в ConfigType значение UMoviePipelinePrimaryConfig::StaticClass()
901   Записывает в BasePreset значение InJob->GetPresetOrigin()
902   Записывает в BaseConfig значение InJob->GetConfiguration()
905 Объявляет — TSharedRef<SWindow> EditorWindow = SNew(SWindow) .ClientSize(FVector2D(700, 600));
909 Объявляет — TSharedRef<SMoviePipelineConfigPanel> ConfigEditorPanel = SNew(SMoviePipelineConfigPanel, ConfigType) .Job(InJob) .Shot(InShot) .OnConfigurationModified(this, &SMoviePipelineGraphPanel::OnConfigUpdatedForJob) .OnConfigurationSetToPreset(this, &SMoviePipelineGraphPanel::OnConfigUpdatedForJobToPreset) .BasePreset(BasePreset) .BaseConfig(BaseConfig);
918 Вызывает EditorWindow->SetContent(ConfigEditorPanel)
921 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
922 Если (ParentWindow.IsValid())
924   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(EditorWindow, ParentWindow.ToSharedRef())
927 Записывает в WeakEditorWindow значение EditorWindow
```

<a id="sym-513797"></a>

## SMoviePipelineGraphPanel::OnConfigWindowClosed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 930 · function

```
void SMoviePipelineGraphPanel::OnConfigWindowClosed()
```

AST · строки 930–936

```
932 Если (WeakEditorWindow.IsValid())
934   Вызывает WeakEditorWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-513798"></a>

## SMoviePipelineGraphPanel::OnConfigUpdatedForJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 938 · function

```
void SMoviePipelineGraphPanel::OnConfigUpdatedForJob(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

AST · строки 938–959

```
940 Если (InJob.IsValid())
942   Если (InShot.IsValid())
944     Если (UMoviePipelineShotConfig* ShotConfig = Cast<UMoviePipelineShotConfig>(InConfig))
946       Вызывает InShot->SetShotOverrideConfiguration(ShotConfig)
949   Иначе
951     Если (UMoviePipelinePrimaryConfig* PrimaryConfig = Cast<UMoviePipelinePrimaryConfig>(InConfig))
953       Вызывает InJob->SetConfiguration(PrimaryConfig)
958 Вызывает OnConfigWindowClosed()
```

<a id="sym-513799"></a>

## SMoviePipelineGraphPanel::OnConfigUpdatedForJobToPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 961 · function

```
void SMoviePipelineGraphPanel::OnConfigUpdatedForJobToPreset(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

AST · строки 961–985

```
963 Если (InJob.IsValid())
965   Если (InShot.IsValid())
967     Если (UMoviePipelineShotConfig* ShotConfig = Cast<UMoviePipelineShotConfig>(InConfig))
969       Вызывает InShot->SetShotOverridePresetOrigin(ShotConfig)
972   Иначе
974     Если (UMoviePipelinePrimaryConfig* PrimaryConfig = Cast<UMoviePipelinePrimaryConfig>(InConfig))
976       Вызывает InJob->SetPresetOrigin(PrimaryConfig)
982 Вызывает OnJobPresetChosen(InJob, InShot)
984 Вызывает OnConfigWindowClosed()
```

<a id="sym-513800"></a>

## SMoviePipelineGraphPanel::OnSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 987 · function

```
void SMoviePipelineGraphPanel::OnSelectionChanged(const TArray<UMoviePipelineExecutorJob * > & InSelectedJobs,const TArray<UMoviePipelineExecutorShot * > & InSelectedShots)
```

AST · строки 987–996

```
989 Объявляет — TArray<UObject*> Jobs;
990 Перебор — for (UMoviePipelineExecutorJob* Job : InSelectedJobs)
992   Вызывает Jobs.Add(Job)
995 Записывает в NumSelectedJobs значение InSelectedJobs.Num()
```

<a id="sym-513801"></a>

## SMoviePipelineGraphPanel::GetSelectedModelNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 998 · function

```
TArray<UMovieGraphNode * > SMoviePipelineGraphPanel::GetSelectedModelNodes() const
```

AST · строки 998–1014

```
1000 Объявляет — TArray<UMovieGraphNode*> SelectedModelNodes;
1002 Перебор — for (UObject* SelectedNode : GraphEditorWidget->GetSelectedNodes())
1004   Если (const UMoviePipelineEdGraphNodeBase* SelectedGraphNode = Cast<UMoviePipelineEdGraphNodeBase>(SelectedNode))
1006     Если (UMovieGraphNode* SelectedModelNode = SelectedGraphNode->GetRuntimeNode())
1008       Вызывает SelectedModelNodes.Add(SelectedModelNode)
1013 Возвращает SelectedModelNodes
```

<a id="sym-513802"></a>

## SMoviePipelineGraphPanel::OnGenerateSavedQueuesMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 1016 · function

```
TSharedRef<SWidget> SMoviePipelineGraphPanel::OnGenerateSavedQueuesMenu()
```

AST · строки 1016–1063

```
1018 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1020 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1022 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsQueue_Text", "Save As Asset"), LOCTEXT("SaveAsQueue_Tip", "Save the current configuration as a new preset that can be shared between multiple jobs, or imported later as the base of a new configuration."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction(FExecuteAction::CreateSP(this, &SMoviePipelineGraphPanel::OnSaveAsAsset)) )
1029 Объявляет — FAssetPickerConfig AssetPickerConfig;
1031 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
1032 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
1033 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
1034 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1035 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
1036 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
1037 Записывает в AssetPickerConfig.bAllowDragging значение false
1038 Записывает в AssetPickerConfig.bCanShowClasses значение false
1039 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
1040 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
1041 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
1043 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoQueueAssets_Warning", "No Queues Found")
1044 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMoviePipelineQueue::StaticClass()->GetClassPathName())
1045 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1046 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SMoviePipelineGraphPanel::OnImportSavedQueueAssest)
1049 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LoadQueue_MenuSection", "Load Queue"))
1051 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
1058 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
1060 Вызывает MenuBuilder.EndSection()
1062 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513803"></a>

## SMoviePipelineGraphPanel::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 1065 · function

```
bool SMoviePipelineGraphPanel::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

AST · строки 1065–1086

```
1067 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1069 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
1070 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
1071 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UMoviePipelineQueue::StaticClass()->GetClassPathName())
1072 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
1073 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveQueueAssetDialogTitle", "Save Queue Asset")
1076 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1077 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
1079 Если (!SaveObjectPath.IsEmpty())
1081   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
1082   Возвращает true
1085 Возвращает false
```

<a id="sym-513804"></a>

## SMoviePipelineGraphPanel::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 1088 · function

```
bool SMoviePipelineGraphPanel::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

AST · строки 1088–1136

```
1090 Объявляет — UMovieRenderPipelineProjectSettings* ConfigSettings = GetMutableDefault<UMovieRenderPipelineProjectSettings>();
1093 Объявляет — const FString DefaultSaveDirectory = ConfigSettings->PresetSaveDir.Path;
1095 Объявляет — FString DialogStartPath;
1096 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
1097 Если (DialogStartPath.IsEmpty())
1099   Записывает в DialogStartPath значение TEXT("/Game")
1103 Объявляет — FString DefaultName = InExistingName;
1105 Объявляет — FString UniquePackageName;
1106 Объявляет — FString UniqueAssetName;
1108 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1109 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
1111 Объявляет — FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
1113 Объявляет — FString UserPackageName;
1114 Объявляет — FString NewPackageName;
1117 Объявляет — bool bFilenameValid = false;
1118 Цикл с условием — while (!bFilenameValid)
1120   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
1122     Возвращает false
1125   Записывает в NewPackageName значение UserPackageName
1127   Объявляет — FText OutError;
1128   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
1132 Записывает в ConfigSettings->PresetSaveDir.Path значение FPackageName::GetLongPackagePath(UserPackageName)
1133 Вызывает ConfigSettings->SaveConfig()
1134 Записывает в OutName значение MoveTemp(NewPackageName)
1135 Возвращает true
```

<a id="sym-513805"></a>

## SMoviePipelineGraphPanel::OnSaveAsAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 1138 · function

```
void SMoviePipelineGraphPanel::OnSaveAsAsset()
```

AST · строки 1138–1164

```
1140 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
1141 Вызывает check(Subsystem)
1142 Объявляет — UMoviePipelineQueue* CurrentQueue = Subsystem->GetQueue();
1144 Объявляет — FString PackageName;
1145 Если (!GetSavePresetPackageName(CurrentQueue->GetName(), PackageName))
1147   Завершает вызов без значения
1151 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
1152 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
1153 Вызывает NewPackage->MarkAsFullyLoaded()
1154 Объявляет — UMoviePipelineQueue* DuplicateQueue = DuplicateObject<UMoviePipelineQueue>(CurrentQueue, NewPackage, *NewAssetName);
1156 Если (DuplicateQueue)
1158   Вызывает DuplicateQueue->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
1160   Вызывает FAssetRegistryModule::AssetCreated(DuplicateQueue)
1162   Объявляет — FEditorFileUtils::EPromptReturnCode PromptReturnCode = FEditorFileUtils::PromptForCheckoutAndSave({ NewPackage }, false, false);
```

<a id="sym-513806"></a>

## SMoviePipelineGraphPanel::OnImportSavedQueueAssest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.cpp, строка 1166 · function

```
void SMoviePipelineGraphPanel::OnImportSavedQueueAssest(const FAssetData & InPresetAsset)
```

AST · строки 1166–1208

```
1168 Вызывает FSlateApplication::Get().DismissAllMenus()
1170 Объявляет — UMoviePipelineQueue* SavedQueue = CastChecked<UMoviePipelineQueue>(InPresetAsset.GetAsset());
1171 Если (SavedQueue)
1174   Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
1175   Вызывает check(Subsystem)
1177   Вызывает Subsystem->GetQueue()->CopyFrom(SavedQueue)
1180   Перебор — for (UMoviePipelineExecutorJob* Job : Subsystem->GetQueue()->GetJobs())
1182     Объявляет — ULevelSequence* LoadedSequence = Cast<ULevelSequence>(Job->Sequence.TryLoad());
1183     Если (LoadedSequence)
1185       Объявляет — bool bShotsChanged = false;
1186       Вызывает UMoviePipelineBlueprintLibrary::UpdateJobShotListFromSequence(LoadedSequence, Job, bShotsChanged)
1188       Если (bShotsChanged)
1190         Объявляет — FNotificationInfo Info(LOCTEXT("QueueShotsUpdated", "Shots have changed since the queue was saved, please resave the queue"));
1191         Записывает в Info.ExpireDuration значение 5.0f
1192         Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
1198   Объявляет — TArray<UMoviePipelineExecutorJob*> Jobs;
1199   Если (Subsystem->GetQueue()->GetJobs().Num() > 0)
1201     Вызывает Jobs.Add(Subsystem->GetQueue()->GetJobs()[0])
1206   Вызывает PipelineQueueEditorWidget->SetSelectedJobs(Jobs)
```

<a id="sym-513807"></a>

## SMoviePipelineGraphPanel::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 29 · prototype

```
SMoviePipelineGraphPanel::DECLARE_DELEGATE_OneParam(FOnGraphSelectionChanged,TArray<UObject * >)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphSelectionChanged,TArray<UObject * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-513808"></a>

## SMoviePipelineGraphPanel::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 31 · function

```
SMoviePipelineGraphPanel::SLATE_BEGIN_ARGS(SMoviePipelineGraphPanel)
```

AST · строки 31–34

```
32 Инициализирует — : _Graph(nullptr)
34 Пустое тело функции.
```

<a id="sym-513809"></a>

## SMoviePipelineGraphPanel::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 36 · prototype

```
SMoviePipelineGraphPanel::SLATE_EVENT(FOnGraphSelectionChanged,OnGraphSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-513810"></a>

## SMoviePipelineGraphPanel::ClearGraphSelection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 46 · prototype

```
void SMoviePipelineGraphPanel::ClearGraphSelection() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513783)

Комментарий исходника

```
Clears the selection in the graph widget being displayed.
```

<a id="sym-513811"></a>

## SMoviePipelineGraphPanel::GetGraphEditor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 49 · prototype

```
TWeakPtr<SGraphEditor> SMoviePipelineGraphPanel::GetGraphEditor() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513784)

Комментарий исходника

```
Gets the graph editor that's contained within this widget.
```

<a id="sym-513812"></a>

## SMoviePipelineGraphPanel::MatchesContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 52 · prototype

```
bool SMoviePipelineGraphPanel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513785)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-513813"></a>

## SMoviePipelineGraphPanel::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 53 · prototype

```
void SMoviePipelineGraphPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0514.md#sym-513786)

<a id="sym-513814"></a>

## SMoviePipelineGraphPanel::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 54 · function

```
void SMoviePipelineGraphPanel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает PostUndo(bSuccess)
```

<a id="sym-513815"></a>

## SMoviePipelineGraphPanel::OnRenderLocalRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 58 · prototype

```
FReply SMoviePipelineGraphPanel::OnRenderLocalRequested()
```

[Разбор связанной реализации](symbols-0514.md#sym-513791)

<a id="sym-513816"></a>

## SMoviePipelineGraphPanel::IsRenderLocalEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 59 · prototype

```
bool SMoviePipelineGraphPanel::IsRenderLocalEnabled() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513792)

<a id="sym-513817"></a>

## SMoviePipelineGraphPanel::OnRenderRemoteRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 60 · prototype

```
FReply SMoviePipelineGraphPanel::OnRenderRemoteRequested()
```

[Разбор связанной реализации](symbols-0514.md#sym-513793)

<a id="sym-513818"></a>

## SMoviePipelineGraphPanel::IsRenderRemoteEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 61 · prototype

```
bool SMoviePipelineGraphPanel::IsRenderRemoteEnabled() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513794)

<a id="sym-513819"></a>

## SMoviePipelineGraphPanel::OnEditJobConfigRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 64 · prototype

```
void SMoviePipelineGraphPanel::OnEditJobConfigRequested(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

[Разбор связанной реализации](symbols-0514.md#sym-513796)

Комментарий исходника

```
When they want to edit the current configuration for the job
```

<a id="sym-513820"></a>

## SMoviePipelineGraphPanel::OnJobPresetChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 66 · prototype

```
void SMoviePipelineGraphPanel::OnJobPresetChosen(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

[Разбор связанной реализации](symbols-0514.md#sym-513795)

Комментарий исходника

```
When an existing preset is chosen for the specified job.
```

<a id="sym-513821"></a>

## SMoviePipelineGraphPanel::OnConfigUpdatedForJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 67 · prototype

```
void SMoviePipelineGraphPanel::OnConfigUpdatedForJob(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0514.md#sym-513798)

<a id="sym-513822"></a>

## SMoviePipelineGraphPanel::OnConfigUpdatedForJobToPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 68 · prototype

```
void SMoviePipelineGraphPanel::OnConfigUpdatedForJobToPreset(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0514.md#sym-513799)

<a id="sym-513823"></a>

## SMoviePipelineGraphPanel::OnConfigWindowClosed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 69 · prototype

```
void SMoviePipelineGraphPanel::OnConfigWindowClosed()
```

[Разбор связанной реализации](symbols-0514.md#sym-513797)

<a id="sym-513824"></a>

## SMoviePipelineGraphPanel::OnSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 71 · prototype

```
void SMoviePipelineGraphPanel::OnSelectionChanged(const TArray<UMoviePipelineExecutorJob * > & InSelectedJobs,const TArray<UMoviePipelineExecutorShot * > & InSelectedShots)
```

[Разбор связанной реализации](symbols-0514.md#sym-513800)

<a id="sym-513825"></a>

## SMoviePipelineGraphPanel::GetSelectedModelNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 72 · prototype

```
TArray<UMovieGraphNode * > SMoviePipelineGraphPanel::GetSelectedModelNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513801)

<a id="sym-513826"></a>

## SMoviePipelineGraphPanel::OnGenerateSavedQueuesMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 74 · prototype

```
TSharedRef<SWidget> SMoviePipelineGraphPanel::OnGenerateSavedQueuesMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513802)

<a id="sym-513827"></a>

## SMoviePipelineGraphPanel::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 75 · prototype

```
bool SMoviePipelineGraphPanel::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513803)

<a id="sym-513828"></a>

## SMoviePipelineGraphPanel::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 76 · prototype

```
bool SMoviePipelineGraphPanel::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513804)

<a id="sym-513829"></a>

## SMoviePipelineGraphPanel::OnSaveAsAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 77 · prototype

```
void SMoviePipelineGraphPanel::OnSaveAsAsset()
```

[Разбор связанной реализации](symbols-0514.md#sym-513805)

<a id="sym-513830"></a>

## SMoviePipelineGraphPanel::OnImportSavedQueueAssest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 78 · prototype

```
void SMoviePipelineGraphPanel::OnImportSavedQueueAssest(const FAssetData & InPresetAsset)
```

[Разбор связанной реализации](symbols-0514.md#sym-513806)

<a id="sym-513831"></a>

## SMoviePipelineGraphPanel::OnSelectedNodesChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 80 · prototype

```
void SMoviePipelineGraphPanel::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0514.md#sym-513787)

<a id="sym-513832"></a>

## SMoviePipelineGraphPanel::OnNodeDoubleClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 81 · prototype

```
void SMoviePipelineGraphPanel::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0514.md#sym-513788)

<a id="sym-513833"></a>

## SMoviePipelineGraphPanel::OnNodeTitleCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 82 · prototype

```
void SMoviePipelineGraphPanel::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0514.md#sym-513789)

<a id="sym-513834"></a>

## SMoviePipelineGraphPanel::GetGraphAppearanceInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 85 · prototype

```
FGraphAppearanceInfo SMoviePipelineGraphPanel::GetGraphAppearanceInfo() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513790)

Комментарий исходника

```
Provides appearance info to the graph widget.
```

<a id="sym-513835"></a>

## SMoviePipelineGraphPanel::MakeEditorCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 91 · prototype

```
void SMoviePipelineGraphPanel::MakeEditorCommands()
```

Комментарий исходника

```
UMoviePipelineConfigBase* AllocateTransientPreset();
```

<a id="sym-513836"></a>

## SMoviePipelineGraphPanel::OnCreateComment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 94 · prototype

```
void SMoviePipelineGraphPanel::OnCreateComment() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513757)

Комментарий исходника

```
Creates a new, empty comment in the graph around the currently selected nodes.
```

<a id="sym-513837"></a>

## SMoviePipelineGraphPanel::SelectAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 96 · prototype

```
void SMoviePipelineGraphPanel::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513758)

<a id="sym-513838"></a>

## SMoviePipelineGraphPanel::CanSelectAllNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 97 · prototype

```
bool SMoviePipelineGraphPanel::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513759)

<a id="sym-513839"></a>

## SMoviePipelineGraphPanel::CanDeleteSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 98 · prototype

```
bool SMoviePipelineGraphPanel::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513760)

<a id="sym-513840"></a>

## SMoviePipelineGraphPanel::DeleteSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 99 · prototype

```
void SMoviePipelineGraphPanel::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513761)

<a id="sym-513841"></a>

## SMoviePipelineGraphPanel::CopySelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 100 · prototype

```
void SMoviePipelineGraphPanel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513762)

<a id="sym-513842"></a>

## SMoviePipelineGraphPanel::CanCopySelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 101 · prototype

```
bool SMoviePipelineGraphPanel::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513763)

<a id="sym-513843"></a>

## SMoviePipelineGraphPanel::CutSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 102 · prototype

```
void SMoviePipelineGraphPanel::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513764)

<a id="sym-513844"></a>

## SMoviePipelineGraphPanel::CanCutSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 103 · prototype

```
bool SMoviePipelineGraphPanel::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513765)

<a id="sym-513845"></a>

## SMoviePipelineGraphPanel::PasteNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 104 · prototype

```
void SMoviePipelineGraphPanel::PasteNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513766)

<a id="sym-513846"></a>

## SMoviePipelineGraphPanel::PasteNodesHere

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 105 · prototype

```
void SMoviePipelineGraphPanel::PasteNodesHere(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0514.md#sym-513767)

<a id="sym-513847"></a>

## SMoviePipelineGraphPanel::CanPasteNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 106 · prototype

```
bool SMoviePipelineGraphPanel::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513768)

<a id="sym-513848"></a>

## SMoviePipelineGraphPanel::DuplicateNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 107 · prototype

```
void SMoviePipelineGraphPanel::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0514.md#sym-513769)

<a id="sym-513849"></a>

## SMoviePipelineGraphPanel::CanDuplicateNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 108 · prototype

```
bool SMoviePipelineGraphPanel::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513770)

<a id="sym-513850"></a>

## SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 111 · prototype

```
void SMoviePipelineGraphPanel::SetEnabledStateForSelectedNodes(const ENodeEnabledState NewState) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513771)

Комментарий исходника

```
Set the enabled state for the currently selected nodes.
```

<a id="sym-513851"></a>

## SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 118 · prototype

```
ECheckBoxState SMoviePipelineGraphPanel::CheckEnabledStateForSelectedNodes(const ENodeEnabledState EnabledStateToCheck) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513772)

Комментарий исходника

```
Attempt to match the given enable state for currently-selected nodes. If StateToCheck matches all selected
nodes, returns ECheckBoxState::Checked or ECheckBoxState::Unchecked; if there is a mismatch, returns
ECheckBoxState::Undetermined.
```

<a id="sym-513852"></a>

## SMoviePipelineGraphPanel::CanDisableSelectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 121 · prototype

```
bool SMoviePipelineGraphPanel::CanDisableSelectedNodes() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513773)

Комментарий исходника

```
Determines if all of the selected nodes can have their enable/disable state toggled.
```

<a id="sym-513853"></a>

## SMoviePipelineGraphPanel::OnAlignTop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 123 · prototype

```
void SMoviePipelineGraphPanel::OnAlignTop()
```

[Разбор связанной реализации](symbols-0514.md#sym-513774)

<a id="sym-513854"></a>

## SMoviePipelineGraphPanel::OnAlignMiddle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 124 · prototype

```
void SMoviePipelineGraphPanel::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0514.md#sym-513775)

<a id="sym-513855"></a>

## SMoviePipelineGraphPanel::OnAlignBottom

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 125 · prototype

```
void SMoviePipelineGraphPanel::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0514.md#sym-513776)

<a id="sym-513856"></a>

## SMoviePipelineGraphPanel::OnAlignLeft

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 126 · prototype

```
void SMoviePipelineGraphPanel::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0514.md#sym-513777)

<a id="sym-513857"></a>

## SMoviePipelineGraphPanel::OnAlignCenter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 127 · prototype

```
void SMoviePipelineGraphPanel::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0514.md#sym-513778)

<a id="sym-513858"></a>

## SMoviePipelineGraphPanel::OnAlignRight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 128 · prototype

```
void SMoviePipelineGraphPanel::OnAlignRight()
```

[Разбор связанной реализации](symbols-0514.md#sym-513779)

<a id="sym-513859"></a>

## SMoviePipelineGraphPanel::OnStraightenConnections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 129 · prototype

```
void SMoviePipelineGraphPanel::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0514.md#sym-513780)

<a id="sym-513860"></a>

## SMoviePipelineGraphPanel::OnDistributeNodesH

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 130 · prototype

```
void SMoviePipelineGraphPanel::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0514.md#sym-513781)

<a id="sym-513861"></a>

## SMoviePipelineGraphPanel::OnDistributeNodesV

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphConfigPanel.h, строка 131 · prototype

```
void SMoviePipelineGraphPanel::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0514.md#sym-513782)

<a id="sym-513862"></a>

## SMovieGraphModifierCollectionsList::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 10 · function

```
void SMovieGraphModifierCollectionsList::Construct(const FArguments & InArgs)
```

AST · строки 10–59

```
12 Записывает в WeakModifierInterface значение InArgs._WeakModifierInterface.Get()
14 Операция — ChildSlot [ SAssignNew(CollectionsList, SMovieGraphSimpleList<FName>) .DataSource(&ListDataSource) .DataType(FText::FromString("Collection")) .DataTypePlural(FText::FromString("Collections")) .OnDelete_Lambda([this](const TArray<FName> DeletedCollectionNames) { if (WeakModifierInterface.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("RemoveCollectionsFromModifier", "Remove Collections from Modifier")); for (const FName& DeletedCollectionName : DeletedCollectionNames) { WeakModifierInterface.Get()->RemoveCollection(DeletedCollectionName); } Refresh(); } }) .OnGetRowText_Static(&GetCollectionRowText) .ShowEnableDisable(true) .OnGetRowEnableState_Lambda([this](FName InCollectionName) { if (WeakModifierInterface.IsValid()) { return WeakModifierInterface.Get()->IsCollectionEnabled(InCollectionName); } return true; }) .OnSetRowEnableState_Lambda([this](FName InCollectionName, bool bNewEnableState) { if (WeakModifierInterface.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("ChangeCollectionEnableState", "Change Collection Enable State")); WeakModifierInterface.Get()->SetCollectionEnabled(InCollectionName, bNewEnableState); } }) .OnRefreshDataSourceRequested(this, &SMovieGraphModifierCollectionsList::RefreshListDataSource) ]
58 Вызывает Refresh()
```

<a id="sym-513863"></a>

## SMovieGraphModifierCollectionsList::Construct::__anon89b927350102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 21 · function

```
SMovieGraphModifierCollectionsList::Construct::__anon89b927350102(const TArray<FName> DeletedCollectionNames)
```

Лямбда AST · строки 21–33

```
20 Захват лямбды — [this]
22 Если (WeakModifierInterface.IsValid())
24   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveCollectionsFromModifier", "Remove Collections from Modifier"));
26   Перебор — for (const FName& DeletedCollectionName : DeletedCollectionNames)
28     Вызывает WeakModifierInterface.Get()->RemoveCollection(DeletedCollectionName)
31   Вызывает Refresh()
```

<a id="sym-513864"></a>

## SMovieGraphModifierCollectionsList::Construct::__anon89b927350202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 37 · function

```
SMovieGraphModifierCollectionsList::Construct::__anon89b927350202(FName InCollectionName)
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [this]
38 Если (WeakModifierInterface.IsValid())
40   Возвращает WeakModifierInterface.Get()->IsCollectionEnabled(InCollectionName)
43 Возвращает true
```

<a id="sym-513865"></a>

## SMovieGraphModifierCollectionsList::Construct::__anon89b927350302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 46 · function

```
SMovieGraphModifierCollectionsList::Construct::__anon89b927350302(FName InCollectionName, bool bNewEnableState)
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [this]
47 Если (WeakModifierInterface.IsValid())
49   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeCollectionEnableState", "Change Collection Enable State"));
51   Вызывает WeakModifierInterface.Get()->SetCollectionEnabled(InCollectionName, bNewEnableState)
```

<a id="sym-513866"></a>

## SMovieGraphModifierCollectionsList::Refresh

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 61 · function

```
void SMovieGraphModifierCollectionsList::Refresh()
```

AST · строки 61–69

```
63 Вызывает RefreshListDataSource()
65 Если (CollectionsList)
67   Вызывает CollectionsList->Refresh()
```

<a id="sym-513867"></a>

## SMovieGraphModifierCollectionsList::GetCollectionRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 71 · function

```
FText SMovieGraphModifierCollectionsList::GetCollectionRowText(const FName CollectionName)
```

Возвращает результат FText::FromName с аргументами CollectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FText::FromName(CollectionName)
```

<a id="sym-513868"></a>

## SMovieGraphModifierCollectionsList::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/Graph/SMovieGraphModifierCollectionsList.cpp, строка 76 · function

```
void SMovieGraphModifierCollectionsList::RefreshListDataSource()
```

AST · строки 76–82

```
78 Если (WeakModifierInterface.IsValid())
80   Записывает в ListDataSource значение WeakModifierInterface.Get()->GetAllCollections()
```

<a id="sym-513869"></a>

## UE::MovieRenderPipelineEditor::Private::GenerateNewShotSubgraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 26 · function

```
UMovieGraphConfig * UE::MovieRenderPipelineEditor::Private::GenerateNewShotSubgraph(const UMoviePipelineExecutorJob * InJob,UMoviePipelineExecutorShot * InShot)
```

AST · строки 26–46

```
28 Объявляет — UMovieGraphConfigFactory* GraphFactory = NewObject<UMovieGraphConfigFactory>();
29 Записывает в GraphFactory->InitialSubgraphAsset значение InJob->GetGraphPreset()
31 Объявляет — const FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
32 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAssetWithDialog(GraphFactory->GetSupportedClass(), GraphFactory);
35 Объявляет — UMovieGraphConfig* NewGraph = Cast<UMovieGraphConfig>(NewAsset);
36 Если (!NewGraph)
38   Возвращает nullptr
41 Объявляет — constexpr bool bOnlyDirty = false;
42 Вызывает UEditorLoadingAndSavingUtils::SavePackages({ NewGraph->GetPackage() }, bOnlyDirty)
44 Вызывает InShot->SetGraphPreset(NewGraph)
45 Возвращает NewGraph
```

<a id="sym-513870"></a>

## UE::MovieRenderPipelineEditor::Private::SaveTransientQueueToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 48 · function

```
void UE::MovieRenderPipelineEditor::Private::SaveTransientQueueToAsset(UMoviePipelineQueue * DestinationQueue)
```

AST · строки 48–78

```
50 Если (!DestinationQueue)
52   Завершает вызов без значения
55 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
56 Вызывает check(Subsystem)
59 Объявляет — UMoviePipelineQueue* CurrentQueue = Subsystem->GetQueue();
60 Вызывает DestinationQueue->CopyFrom(CurrentQueue)
61 Вызывает DestinationQueue->SetQueueOrigin(nullptr)
62 Вызывает DestinationQueue->MarkPackageDirty()
63 Вызывает DestinationQueue->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
65 Вызывает FAssetRegistryModule::AssetCreated(DestinationQueue)
67 Объявляет — constexpr bool bCheckDirty = false;
68 Объявляет — constexpr bool bPromptToSave = false;
69 Объявляет — const FEditorFileUtils::EPromptReturnCode PromptReturnCode = FEditorFileUtils::PromptForCheckoutAndSave({ DestinationQueue->GetPackage() }, bCheckDirty, bPromptToSave);
72 Если (PromptReturnCode == FEditorFileUtils::EPromptReturnCode::PR_Success)
75   Объявляет — constexpr bool bPromptOnReplacingDirtyQueue = false;
76   Вызывает Subsystem->LoadQueue(DestinationQueue, bPromptOnReplacingDirtyQueue)
```

<a id="sym-513871"></a>

## UE::MovieRenderPipelineEditor::Private::SaveQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 80 · function

```
void UE::MovieRenderPipelineEditor::Private::SaveQueue()
```

AST · строки 80–92

```
82 Объявляет — UMoviePipelineQueue* QueueOrigin = GetQueueOrigin();
85 Если (!QueueOrigin)
87   Вызывает SaveQueueAs()
88   Завершает вызов без значения
91 Вызывает SaveTransientQueueToAsset(QueueOrigin)
```

<a id="sym-513872"></a>

## UE::MovieRenderPipelineEditor::Private::SaveQueueAs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 94 · function

```
void UE::MovieRenderPipelineEditor::Private::SaveQueueAs()
```

AST · строки 94–112

```
96 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
97 Вызывает check(Subsystem)
98 Объявляет — UMoviePipelineQueue* CurrentQueue = Subsystem->GetQueue();
100 Объявляет — FString PackageName;
101 Если (!GetSavePresetPackageName(CurrentQueue->GetName(), PackageName))
103   Завершает вызов без значения
106 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
107 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
108 Вызывает NewPackage->MarkAsFullyLoaded()
110 Объявляет — UMoviePipelineQueue* DuplicateQueue = DuplicateObject<UMoviePipelineQueue>(CurrentQueue, NewPackage, *NewAssetName);
111 Вызывает SaveTransientQueueToAsset(DuplicateQueue)
```

<a id="sym-513873"></a>

## UE::MovieRenderPipelineEditor::Private::ImportSavedQueueAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 114 · function

```
void UE::MovieRenderPipelineEditor::Private::ImportSavedQueueAsset(const FAssetData & InPresetAsset)
```

AST · строки 114–121

```
116 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
117 Вызывает check(Subsystem)
119 Объявляет — UMoviePipelineQueue* SavedQueue = CastChecked<UMoviePipelineQueue>(InPresetAsset.GetAsset());
120 Вызывает Subsystem->LoadQueue(SavedQueue)
```

<a id="sym-513874"></a>

## UE::MovieRenderPipelineEditor::Private::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 123 · function

```
bool UE::MovieRenderPipelineEditor::Private::IsQueueDirty()
```

AST · строки 123–128

```
125 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
126 Вызывает check(Subsystem)
127 Возвращает Subsystem->IsQueueDirty()
```

<a id="sym-513875"></a>

## UE::MovieRenderPipelineEditor::Private::GetQueueOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 130 · function

```
UMoviePipelineQueue * UE::MovieRenderPipelineEditor::Private::GetQueueOrigin()
```

AST · строки 130–137

```
132 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
133 Вызывает check(Subsystem)
135 Объявляет — const UMoviePipelineQueue* Queue = Subsystem->GetQueue();
136 Возвращает Queue ? Queue->GetQueueOrigin() : nullptr
```

<a id="sym-513876"></a>

## UE::MovieRenderPipelineEditor::Private::GetQueueOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 139 · function

```
FString UE::MovieRenderPipelineEditor::Private::GetQueueOriginName()
```

AST · строки 139–160

```
141 Объявляет — const UMoviePipelineQueue* QueueOrigin = GetQueueOrigin();
142 Если (!QueueOrigin)
144   Возвращает FString()
147 Объявляет — const UPackage* Package = QueueOrigin->GetPackage();
148 Если (!Package)
150   Возвращает FString()
153 Объявляет — FString OutPackageRoot, OutPackagePath, OutPackageName;
154 Если (FPackageName::SplitLongPackageName(Package->GetName(), OutPackageRoot, OutPackagePath, OutPackageName))
156   Возвращает OutPackageName
159 Возвращает FString()
```

<a id="sym-513877"></a>

## UE::MovieRenderPipelineEditor::Private::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 162 · function

```
bool UE::MovieRenderPipelineEditor::Private::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

AST · строки 162–181

```
164 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
165 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
166 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
167 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UMoviePipelineQueue::StaticClass()->GetClassPathName())
168 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
169 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveQueueAssetDialogTitle", "Save Queue Asset")
171 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
172 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
174 Если (!SaveObjectPath.IsEmpty())
176   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
177   Возвращает true
180 Возвращает false
```

<a id="sym-513878"></a>

## UE::MovieRenderPipelineEditor::Private::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.cpp, строка 183 · function

```
bool UE::MovieRenderPipelineEditor::Private::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

AST · строки 183–226

```
185 Объявляет — UMovieRenderPipelineProjectSettings* ConfigSettings = GetMutableDefault<UMovieRenderPipelineProjectSettings>();
187 Объявляет — const FString DefaultSaveDirectory = ConfigSettings->PresetSaveDir.Path;
189 Объявляет — FString DialogStartPath;
190 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
191 Если (DialogStartPath.IsEmpty())
193   Записывает в DialogStartPath значение TEXT("/Game")
196 Объявляет — FString UniquePackageName;
197 Объявляет — FString UniqueAssetName;
199 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
200 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / InExistingName, TEXT(""), UniquePackageName, UniqueAssetName)
202 Объявляет — const FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
204 Объявляет — FString UserPackageName;
205 Объявляет — FString NewPackageName;
207 Объявляет — bool bFilenameValid = false;
208 Цикл с условием — while (!bFilenameValid)
210   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
212     Возвращает false
215   Записывает в NewPackageName значение UserPackageName
217   Объявляет — FText OutError;
218   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
222 Записывает в ConfigSettings->PresetSaveDir.Path значение FPackageName::GetLongPackagePath(UserPackageName)
223 Вызывает ConfigSettings->SaveConfig()
224 Записывает в OutName значение MoveTemp(NewPackageName)
225 Возвращает true
```

<a id="sym-513879"></a>

## UE::MovieRenderPipelineEditor::Private::GenerateNewShotSubgraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 19 · prototype

```
UMovieGraphConfig * UE::MovieRenderPipelineEditor::Private::GenerateNewShotSubgraph(const UMoviePipelineExecutorJob * InJob,UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0514.md#sym-513869)

Комментарий исходника

```
Generates and returns a new shot subgraph based on the given job and shot. Returns nullptr if there was an issue creating the graph. If the
graph was successfully created, it will be assigned to the shot.
```

<a id="sym-513880"></a>

## UE::MovieRenderPipelineEditor::Private::SaveTransientQueueToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 22 · prototype

```
void UE::MovieRenderPipelineEditor::Private::SaveTransientQueueToAsset(UMoviePipelineQueue * DestinationQueue)
```

[Разбор связанной реализации](symbols-0514.md#sym-513870)

Комментарий исходника

```
Copies the transient queue to the destination queue asset, registers it, and prompts for save.
```

<a id="sym-513881"></a>

## UE::MovieRenderPipelineEditor::Private::SaveQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 25 · prototype

```
void UE::MovieRenderPipelineEditor::Private::SaveQueue()
```

[Разбор связанной реализации](symbols-0514.md#sym-513871)

Комментарий исходника

```
Saves the queue. If it has no known origin, falls through to SaveQueueAs().
```

<a id="sym-513882"></a>

## UE::MovieRenderPipelineEditor::Private::SaveQueueAs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 28 · prototype

```
void UE::MovieRenderPipelineEditor::Private::SaveQueueAs()
```

[Разбор связанной реализации](symbols-0514.md#sym-513872)

Комментарий исходника

```
Prompts the user for a new package name and saves the queue as a new asset.
```

<a id="sym-513883"></a>

## UE::MovieRenderPipelineEditor::Private::ImportSavedQueueAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 31 · prototype

```
void UE::MovieRenderPipelineEditor::Private::ImportSavedQueueAsset(const FAssetData & InPresetAsset)
```

[Разбор связанной реализации](symbols-0514.md#sym-513873)

Комментарий исходника

```
Loads a previously saved queue asset via the subsystem. Does NOT dismiss menus -- callers handle that.
```

<a id="sym-513884"></a>

## UE::MovieRenderPipelineEditor::Private::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 34 · prototype

```
bool UE::MovieRenderPipelineEditor::Private::IsQueueDirty()
```

[Разбор связанной реализации](symbols-0514.md#sym-513874)

Комментарий исходника

```
Returns true if the current queue has been modified since the last save.
```

<a id="sym-513885"></a>

## UE::MovieRenderPipelineEditor::Private::GetQueueOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 37 · prototype

```
UMoviePipelineQueue * UE::MovieRenderPipelineEditor::Private::GetQueueOrigin()
```

[Разбор связанной реализации](symbols-0514.md#sym-513875)

Комментарий исходника

```
Returns the origin queue asset for the currently loaded queue, or nullptr.
```

<a id="sym-513886"></a>

## UE::MovieRenderPipelineEditor::Private::GetQueueOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 40 · prototype

```
FString UE::MovieRenderPipelineEditor::Private::GetQueueOriginName()
```

[Разбор связанной реализации](symbols-0514.md#sym-513876)

Комментарий исходника

```
Returns the short package name of the queue origin, or an empty string.
```

<a id="sym-513887"></a>

## UE::MovieRenderPipelineEditor::Private::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 43 · prototype

```
bool UE::MovieRenderPipelineEditor::Private::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513877)

Комментарий исходника

```
Opens a save-asset dialog for a queue. Returns true if the user selected a valid path.
```

<a id="sym-513888"></a>

## UE::MovieRenderPipelineEditor::Private::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/MoviePipelineQueuePanelUtils.h, строка 46 · prototype

```
bool UE::MovieRenderPipelineEditor::Private::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513878)

Комментарий исходника

```
Determines the package name when saving a queue preset. Returns true on success.
```

<a id="sym-513889"></a>

## SMoviePipelineAfterRenderWidget::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineAfterRenderWidget.cpp, строка 19 · function

```
void SMoviePipelineAfterRenderWidget::Construct(const FArguments & InArgs)
```

AST · строки 19–75

```
21 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Объявляет — UMoviePipelineQueueProjectSettings* QueueProjectSettings = GetMutableDefault<UMoviePipelineQueueProjectSettings>();
25 Объявляет — FSinglePropertyParams PostRenderActionTypeParams;
26 Записывает в PostRenderActionTypeParams.NamePlacement значение EPropertyNamePlacement::Hidden
27 Записывает в PostRenderActionTypeParams.bHideResetToDefault значение true
29 Записывает в PostRenderBehaviorWidget значение PropertyEditorModule.CreateSingleProperty( QueueProjectSettings, GET_MEMBER_NAME_CHECKED(UMoviePipelineQueueProjectSettings, PostRenderActionType), PostRenderActionTypeParams)
32 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 0, 4, 0) [ SNew(STextBlock) .Text(LOCTEXT("AfterRender_Text", "After Render:")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PostRenderBehaviorWidget.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0) .OnClicked_Lambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Editor", "Plugins", "MovieRenderGraphEditorSettings"); return FReply::Handled(); }) .ToolTipText(LOCTEXT("OpenPlaybackPrefs_Tooltip", "Open up the preferences which dictate how media is opened after a render completes.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("EditorPreferences.TabIcon")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
```

<a id="sym-513890"></a>

## SMoviePipelineAfterRenderWidget::Construct::__anon914b66840102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineAfterRenderWidget.cpp, строка 60 · function

```
SMoviePipelineAfterRenderWidget::Construct::__anon914b66840102()
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — []
61 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Editor", "Plugins", "MovieRenderGraphEditorSettings")
64 Возвращает FReply::Handled()
```

<a id="sym-513891"></a>

## SMoviePipelineAfterRenderWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineAfterRenderWidget.h, строка 17 · function

```
SMoviePipelineAfterRenderWidget::SLATE_BEGIN_ARGS(SMoviePipelineAfterRenderWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-513892"></a>

## SMoviePipelineAfterRenderWidget::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineAfterRenderWidget.h, строка 18 · prototype

```
SMoviePipelineAfterRenderWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-513893"></a>

## FOutputFormatDetailsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 57 · function

```
TSharedRef<IDetailCustomization> FOutputFormatDetailsCustomization::MakeInstance(TSharedRef<SMoviePipelineConfigEditor> InEditor)
```

AST · строки 57–60

```
59 Возвращает MakeShared<FOutputFormatDetailsCustomization>(InEditor)
```

<a id="sym-513894"></a>

## FOutputFormatDetailsCustomization::FOutputFormatDetailsCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 62 · function

```
FOutputFormatDetailsCustomization::FOutputFormatDetailsCustomization(TSharedRef<SMoviePipelineConfigEditor> InEditor)
```

Выполняет присваивание OwningEditor из InEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в OwningEditor значение InEditor
```

<a id="sym-513895"></a>

## FOutputFormatDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 69 · function

```
void FOutputFormatDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 69–89

```
71 Записывает в OutputFormatPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMoviePipelineOutputSetting, FileNameFormat))
72 Объявляет — const bool bShowChildren = false;
73 Объявляет — FText InitialText;
74 Вызывает OutputFormatPropertyHandle->GetValueAsDisplayText(InitialText)
76 Операция — DetailBuilder.EditDefaultProperty(OutputFormatPropertyHandle)->CustomWidget(bShowChildren) .NameContent() [ OutputFormatPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SAssignNew(AutoCompleteBox, SMoviePipelineFormatTokenAutoCompleteBox) .InitialText(InitialText) .TextHandle(OutputFormatPropertyHandle) .Suggestions(this, &FOutputFormatDetailsCustomization::GetSuggestions) ]
```

<a id="sym-513896"></a>

## FOutputFormatDetailsCustomization::GetSuggestions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 92 · function

```
TArray<FString> FOutputFormatDetailsCustomization::GetSuggestions() const
```

AST · строки 92–121

```
94 Объявляет — TSharedPtr<SMoviePipelineConfigEditor> ConfigEditor = OwningEditor.Pin();
95 Если (ConfigEditor.IsValid())
97   Объявляет — TArray<FString> Suggestions;
98   Если (ConfigEditor->CachedPipelineConfig.IsValid())
100     Объявляет — FMoviePipelineFormatArgs FormatArgs;
101     Записывает в FormatArgs.InJob значение ConfigEditor->CachedOwningJob.Get()
105     Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = Cast<UMoviePipelinePrimaryConfig>(ConfigEditor->CachedPipelineConfig.Get());
106     Если (PrimaryConfig)
108       Вызывает PrimaryConfig->GetFormatArguments(FormatArgs)
111     Перебор — for (const TPair<FString, FString>& KVP : FormatArgs.FilenameArguments)
113       Вызывает Suggestions.Add(KVP.Key)
117   Возвращает Suggestions
120 Возвращает TArray<FString>()
```

<a id="sym-513897"></a>

## SMoviePipelineConfigEditor::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 132 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void SMoviePipelineConfigEditor::Construct(const FArguments & InArgs)
```

AST · строки 132–247

```
134 Записывает в bRequestDetailsRefresh значение true
135 Записывает в PipelineConfigAttribute значение InArgs._PipelineConfig
136 Записывает в OwningJobAttribute значение InArgs._OwningJob
138 Записывает в DetailsBox значение SNew(SScrollBox)
139 Вызывает DetailsBox->SetScrollBarRightClickDragAllowed(true)
141 Записывает в SettingsWidget значение SNew(SMoviePipelineConfigSettings) .OnSelectionChanged(this, &SMoviePipelineConfigEditor::OnSettingsSelectionChanged)
144 Вызывает CheckForNewSettingsObject()
149 Объявляет — UMoviePipelineOutputSetting* OutputSetting = CachedPipelineConfig->FindSetting<UMoviePipelineOutputSetting>();
150 Если (OutputSetting)
152   Объявляет — TArray<UMoviePipelineSetting*> SelectedSettings;
153   Вызывает SelectedSettings.Add(OutputSetting)
154   Вызывает SettingsWidget->SetSelectedSettings(SelectedSettings)
157 Иначе
159   Если (CachedPipelineConfig->GetUserSettings().Num() > 0)
161     Вызывает SettingsWidget->SetSelectedSettings({ CachedPipelineConfig->GetUserSettings()[0] })
165 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.33f) [ SNew(SBorder) .Padding(4) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SettingsWidget.ToSharedRef() ] ] + SSplitter::Slot() .Value(.67f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ DetailsBox.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(0, 4, 0, 0)) .AutoHeight() [ SNew(SBorder) .Visibility(this, &SMoviePipelineConfigEditor::IsSettingFooterVisible) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MaxDesiredHeight(96) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SMultiLineEditableText) .IsReadOnly(true) .AutoWrapText(true) .SelectWordOnMouseDoubleClick(true) .Text(this, &SMoviePipelineConfigEditor::GetSettingsFooterText) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility(this, &SMoviePipelineConfigEditor::IsValidationWarningVisible) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0, 4, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) .ColorAndOpacity(FLinearColor::Yellow) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SMoviePipelineConfigEditor::GetValidationWarningText) ] ] ] ] ]
246 Вызывает GEditor->OnBlueprintReinstanced().AddSP(this, &SMoviePipelineConfigEditor::OnBlueprintReinstanced)
```

<a id="sym-513898"></a>

## SMoviePipelineConfigEditor::MakeAddSettingButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 249 · function

```
TSharedRef<SWidget> SMoviePipelineConfigEditor::MakeAddSettingButton()
```

AST · строки 249–255

```
251 Возвращает SNew(SPositiveActionButton) .OnGetMenuContent(this, &SMoviePipelineConfigEditor::OnGenerateSettingsMenu) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewSetting_Text", "Setting"))
```

<a id="sym-513899"></a>

## SMoviePipelineConfigEditor::OnBlueprintReinstanced

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 258 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void SMoviePipelineConfigEditor::OnBlueprintReinstanced()
```

AST · строки 258–262

```
260 Вызывает SettingsWidget->InvalidateCachedSettingsSerialNumber()
261 Записывает в bRequestDetailsRefresh значение true
```

<a id="sym-513900"></a>

## SMoviePipelineConfigEditor::CheckForNewSettingsObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 264 · function

```
void SMoviePipelineConfigEditor::CheckForNewSettingsObject()
```

AST · строки 264–281

```
266 Объявляет — UMoviePipelineConfigBase* NewMoviePipeline = PipelineConfigAttribute.Get();
267 Если (CachedPipelineConfig != NewMoviePipeline)
269   Записывает в CachedPipelineConfig значение NewMoviePipeline
271   Вызывает SettingsWidget->SetShotConfigObject(NewMoviePipeline)
272   Записывает в bRequestDetailsRefresh значение true
275 Объявляет — UMoviePipelineExecutorJob* NewOwningJob = OwningJobAttribute.Get();
276 Если (CachedOwningJob != NewOwningJob)
278   Записывает в CachedOwningJob значение NewOwningJob
279   Записывает в bRequestDetailsRefresh значение true
```

<a id="sym-513901"></a>

## SMoviePipelineConfigEditor::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 283 · function

```
void SMoviePipelineConfigEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 283–291

```
285 Вызывает CheckForNewSettingsObject()
286 Если (bRequestDetailsRefresh)
288   Вызывает UpdateDetails()
289   Записывает в bRequestDetailsRefresh значение false
```

<a id="sym-513902"></a>

## SMoviePipelineConfigEditor::OnGenerateSettingsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 293 · function

```
TSharedRef<SWidget> SMoviePipelineConfigEditor::OnGenerateSettingsMenu()
```

AST · строки 293–372

```
295 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
296 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, Extender);
299 Объявляет — TArray<UClass*> SourceClasses = UE::MovieRenderPipeline::FindMoviePipelineSettingClasses(UMoviePipelineSetting::StaticClass());
301 Объявляет — TMap<FString, TArray<UClass*>> CategorizedClasses;
303 Перебор — for (UClass* Class : SourceClasses)
305   Объявляет — const UMoviePipelineSetting* SettingDefaultObject = GetDefault<UMoviePipelineSetting>(Class);
306   Вызывает CategorizedClasses.FindOrAdd(SettingDefaultObject->GetCategoryText().ToString()).Add(Class)
309 Перебор — for (TPair <FString, TArray<UClass*>> KVP : CategorizedClasses)
311   Вызывает MenuBuilder.BeginSection(NAME_None, FText::FromString(KVP.Key))
314   Вызывает Algo::Sort(KVP.Value, [](UClass* A, UClass* B) { const UMoviePipelineSetting* DefaultA = GetDefault<UMoviePipelineSetting>(A); const UMoviePipelineSetting* DefaultB = GetDefault<UMoviePipelineSetting>(B); return DefaultA->GetDisplayText().CompareTo(DefaultB->GetDisplayText()) < 0; })
322   Перебор — for (UClass* Class : KVP.Value)
325     Объявляет — const UMoviePipelineSetting* SettingDefaultObject = GetDefault<UMoviePipelineSetting>(Class);
326     Если (!SettingDefaultObject)
328       Переходит к следующей итерации — continue;
332     Объявляет — bool bCanSettingBeAdded = CachedPipelineConfig->CanSettingBeAdded(SettingDefaultObject);
333     Если (!bCanSettingBeAdded)
335       Переходит к следующей итерации — continue;
339     Объявляет — bool bAllowDuplicates = true;
340     Перебор — for (UMoviePipelineSetting* ExistingSetting : CachedPipelineConfig->GetUserSettings())
343       Если (ExistingSetting->GetClass() == Class)
345         Записывает в bAllowDuplicates значение !SettingDefaultObject->IsSolo()
346         Выходит из ближайшего цикла или switch — break;
349     Если (!bAllowDuplicates)
351       Переходит к следующей итерации — continue;
354     Объявляет — FText SettingDisplayName = SettingDefaultObject->GetDisplayText();
356     Объявляет — TSubclassOf<UMoviePipelineSetting> SubclassOf = Class;
357     Вызывает MenuBuilder.AddMenuEntry( SettingDisplayName, Class->GetToolTipText(true), FSlateIconFinder::FindIconForClass(Class), FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineConfigEditor::AddSettingFromClass, SubclassOf), FCanExecuteAction::CreateSP(this, &SMoviePipelineConfigEditor::CanAddSettingFromClass, SubclassOf) ) )
368   Вызывает MenuBuilder.EndSection()
371 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513903"></a>

## SMoviePipelineConfigEditor::OnGenerateSettingsMenu::__anon4ef5544b0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 315 · function

```
SMoviePipelineConfigEditor::OnGenerateSettingsMenu::__anon4ef5544b0102(UClass* A, UClass* B)
```

Лямбда AST · строки 315–320

```
314 Захват лямбды — []
316 Объявляет — const UMoviePipelineSetting* DefaultA = GetDefault<UMoviePipelineSetting>(A);
317 Объявляет — const UMoviePipelineSetting* DefaultB = GetDefault<UMoviePipelineSetting>(B);
319 Возвращает DefaultA->GetDisplayText().CompareTo(DefaultB->GetDisplayText()) < 0
```

<a id="sym-513904"></a>

## SMoviePipelineConfigEditor::UpdateDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 374 · function

```
void SMoviePipelineConfigEditor::UpdateDetails()
```

AST · строки 374–434

```
376 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
377 Объявляет — FDetailsViewArgs DetailsViewArgs;
378 Записывает в DetailsViewArgs.bAllowSearch значение false
379 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
380 Записывает в DetailsViewArgs.bHideSelectionTip значение true
381 Записывает в DetailsViewArgs.bShowScrollBar значение false
382 Записывает в DetailsViewArgs.ColumnWidth значение 0.5f
383 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
385 Объявляет — TArray<UMoviePipelineSetting*> SelectedSources;
386 Вызывает SettingsWidget->GetSelectedSettings(SelectedSources)
390 Объявляет — TSortedMap<const UClass*, TArray<UObject*>> ClassToSources;
391 Перебор — for (UMoviePipelineSetting* Source : SelectedSources)
393   Вызывает ClassToSources.FindOrAdd(Source->GetClass()).Add(Source)
396 Объявляет — TArray<FObjectKey> PreviousClasses;
397 Вызывает ClassToDetailsView.GenerateKeyArray(PreviousClasses)
399 Объявляет — TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = MakeShareable(new TDefaultNumericTypeInterface<double>);
401 Перебор — for (auto& Pair : ClassToSources)
403   Вызывает PreviousClasses.Remove(Pair.Key)
405   Объявляет — TSharedPtr<IDetailsView> ExistingDetails = ClassToDetailsView.FindRef(Pair.Key);
406   Если (ExistingDetails.IsValid())
408     Вызывает ExistingDetails->SetObjects(Pair.Value)
410   Иначе
412     Объявляет — TSharedRef<IDetailsView> Details = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
413     Вызывает Details->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFrameNumberDetailsCustomization::MakeInstance, NumericTypeInterface))
414     Вызывает Details->RegisterInstancedCustomPropertyTypeLayout(FMoviePipelinePostProcessPass::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FPostProcessPassCustomization_MRQ::MakeInstance))
415     Вызывает Details->RegisterInstancedCustomPropertyLayout(UMoviePipelineOutputSetting::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(FOutputFormatDetailsCustomization::MakeInstance, SharedThis(this)))
416     Вызывает Details->RegisterInstancedCustomPropertyLayout(UMoviePipelineConsoleVariableSetting::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(FConsoleVariablesSettingDetailsCustomization::MakeInstance))
418     Вызывает Details->SetObjects(Pair.Value)
419     Операция — DetailsBox->AddSlot() [ Details ]
424     Вызывает ClassToDetailsView.Add(Pair.Key, Details)
428 Перебор — for (FObjectKey StaleClass : PreviousClasses)
430   Объявляет — TSharedPtr<IDetailsView> Details = ClassToDetailsView.FindRef(StaleClass);
431   Вызывает DetailsBox->RemoveSlot(Details.ToSharedRef())
432   Вызывает ClassToDetailsView.Remove(StaleClass)
```

<a id="sym-513905"></a>

## SMoviePipelineConfigEditor::AddSettingFromClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 436 · function

```
void SMoviePipelineConfigEditor::AddSettingFromClass(TSubclassOf<UMoviePipelineSetting> SettingClass)
```

AST · строки 436–450

```
438 Объявляет — UMoviePipelineConfigBase* Pipeline = PipelineConfigAttribute.Get();
440 Если (*SettingClass && Pipeline)
442   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddNewSetting", "Add New {0} Setting"), SettingClass->GetDisplayNameText()));
444   Объявляет — const bool bIncludeDisabledSettings = false;
445   Объявляет — const bool bExactMatch = true;
446   Объявляет — UMoviePipelineSetting* NewSetting = Pipeline->FindOrAddSettingByClass(SettingClass, bIncludeDisabledSettings, bExactMatch);
448   Вызывает SettingsWidget->SetSelectedSettings({ NewSetting })
```

<a id="sym-513906"></a>

## SMoviePipelineConfigEditor::CanAddSettingFromClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 452 · function

```
bool SMoviePipelineConfigEditor::CanAddSettingFromClass(TSubclassOf<UMoviePipelineSetting> SettingClass)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 452–455

```
454 Возвращает true
```

<a id="sym-513907"></a>

## SMoviePipelineConfigEditor::IsSettingFooterVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 457 · function

```
EVisibility SMoviePipelineConfigEditor::IsSettingFooterVisible() const
```

AST · строки 457–460

```
459 Возвращает (GetSettingsFooterText().IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-513908"></a>

## SMoviePipelineConfigEditor::GetSettingsFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 462 · function

```
FText SMoviePipelineConfigEditor::GetSettingsFooterText() const
```

AST · строки 462–482

```
464 Объявляет — TArray<UMoviePipelineSetting*> SelectedSettings;
465 Вызывает SettingsWidget->GetSelectedSettings(SelectedSettings)
467 Объявляет — FTextBuilder TextBuilder;
469 Если (CachedOwningJob.IsValid())
471   Перебор — for (const UMoviePipelineSetting* Setting : SelectedSettings)
473     Объявляет — const FText FooterText = Setting->GetFooterText(CachedOwningJob.Get());
474     Если (!FooterText.IsEmpty())
476       Вызывает TextBuilder.AppendLine(FooterText)
481 Возвращает TextBuilder.ToText()
```

<a id="sym-513909"></a>

## SMoviePipelineConfigEditor::IsValidationWarningVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 484 · function

```
EVisibility SMoviePipelineConfigEditor::IsValidationWarningVisible() const
```

AST · строки 484–505

```
486 Объявляет — TArray<UMoviePipelineSetting*> SelectedSettings;
487 Вызывает SettingsWidget->GetSelectedSettings(SelectedSettings)
489 Объявляет — EMoviePipelineValidationState ValidationResult = EMoviePipelineValidationState::Valid;
490 Перебор — for (const UMoviePipelineSetting* Setting : SelectedSettings)
493   Если (!Setting->IsEnabled())
495     Переходит к следующей итерации — continue;
498   Если ((int32)Setting->GetValidationState() > (int32)ValidationResult)
500     Записывает в ValidationResult значение Setting->GetValidationState()
504 Возвращает (ValidationResult != EMoviePipelineValidationState::Valid) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-513910"></a>

## SMoviePipelineConfigEditor::GetValidationWarningText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.cpp, строка 507 · function

```
FText SMoviePipelineConfigEditor::GetValidationWarningText() const
```

AST · строки 507–522

```
509 Объявляет — TArray<UMoviePipelineSetting*> SelectedSettings;
510 Вызывает SettingsWidget->GetSelectedSettings(SelectedSettings)
512 Объявляет — FTextBuilder TextBuilder;
513 Перебор — for (const UMoviePipelineSetting* Setting : SelectedSettings)
515   Перебор — for (const FText& Result : Setting->GetValidationResults())
517     Вызывает TextBuilder.AppendLine(Result)
521 Возвращает TextBuilder.ToText()
```

<a id="sym-513911"></a>

## SMoviePipelineConfigEditor::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 29 · function

```
SMoviePipelineConfigEditor::SLATE_BEGIN_ARGS(SMoviePipelineConfigEditor)
```

AST · строки 29–32

```
30 Инициализирует — : _PipelineConfig(nullptr) , _OwningJob(nullptr)
32 Пустое тело функции.
```

<a id="sym-513912"></a>

## SMoviePipelineConfigEditor::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 34 · prototype

```
SMoviePipelineConfigEditor::SLATE_ATTRIBUTE(UMoviePipelineConfigBase *,PipelineConfig)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-513913"></a>

## SMoviePipelineConfigEditor::MakeAddSettingButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 44 · prototype

```
TSharedRef<SWidget> SMoviePipelineConfigEditor::MakeAddSettingButton()
```

[Разбор связанной реализации](symbols-0514.md#sym-513898)

Комментарий исходника

```
Construct a button that can add sources to this widget's preset
```

<a id="sym-513914"></a>

## SMoviePipelineConfigEditor::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 48 · prototype

```
void SMoviePipelineConfigEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0514.md#sym-513901)

<a id="sym-513915"></a>

## SMoviePipelineConfigEditor::CheckForNewSettingsObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 55 · prototype

```
void SMoviePipelineConfigEditor::CheckForNewSettingsObject()
```

[Разбор связанной реализации](symbols-0514.md#sym-513900)

Комментарий исходника

```
Check to see whether the configuration we're editing has changed, and propagate that change if necessary
```

<a id="sym-513916"></a>

## SMoviePipelineConfigEditor::UpdateDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 60 · prototype

```
void SMoviePipelineConfigEditor::UpdateDetails()
```

[Разбор связанной реализации](symbols-0514.md#sym-513904)

Комментарий исходника

```
Update the details panel for the current selection
```

<a id="sym-513917"></a>

## SMoviePipelineConfigEditor::OnGenerateSettingsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 64 · prototype

```
TSharedRef<SWidget> SMoviePipelineConfigEditor::OnGenerateSettingsMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513902)

<a id="sym-513918"></a>

## SMoviePipelineConfigEditor::AddSettingFromClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 66 · prototype

```
void SMoviePipelineConfigEditor::AddSettingFromClass(TSubclassOf<UMoviePipelineSetting> SettingClass)
```

[Разбор связанной реализации](symbols-0514.md#sym-513905)

<a id="sym-513919"></a>

## SMoviePipelineConfigEditor::CanAddSettingFromClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 67 · prototype

```
bool SMoviePipelineConfigEditor::CanAddSettingFromClass(TSubclassOf<UMoviePipelineSetting> SettingClass)
```

[Разбор связанной реализации](symbols-0514.md#sym-513906)

<a id="sym-513920"></a>

## SMoviePipelineConfigEditor::OnSettingsSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 69 · function

```
void SMoviePipelineConfigEditor::OnSettingsSelectionChanged(TSharedPtr<IMoviePipelineSettingTreeItem>,ESelectInfo::Type)
```

Выполняет присваивание bRequestDetailsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bRequestDetailsRefresh значение true
```

<a id="sym-513921"></a>

## SMoviePipelineConfigEditor::GetSettingsFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 70 · prototype

```
FText SMoviePipelineConfigEditor::GetSettingsFooterText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513908)

<a id="sym-513922"></a>

## SMoviePipelineConfigEditor::IsSettingFooterVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 71 · prototype

```
EVisibility SMoviePipelineConfigEditor::IsSettingFooterVisible() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513907)

<a id="sym-513923"></a>

## SMoviePipelineConfigEditor::IsValidationWarningVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 73 · prototype

```
EVisibility SMoviePipelineConfigEditor::IsValidationWarningVisible() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513909)

<a id="sym-513924"></a>

## SMoviePipelineConfigEditor::GetValidationWarningText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 74 · prototype

```
FText SMoviePipelineConfigEditor::GetValidationWarningText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513910)

<a id="sym-513925"></a>

## SMoviePipelineConfigEditor::OnBlueprintReinstanced

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigEditor.h, строка 75 · prototype

```
void SMoviePipelineConfigEditor::OnBlueprintReinstanced()
```

Реализация для этой записи пока не установлена.

<a id="sym-513926"></a>

## SMoviePipelineConfigPanel::~SMoviePipelineConfigPanel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 45 · function

```
SMoviePipelineConfigPanel::~SMoviePipelineConfigPanel()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-513927"></a>

## SMoviePipelineConfigPanel::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 50 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void SMoviePipelineConfigPanel::Construct(const FArguments & InArgs,TSubclassOf<UMoviePipelineConfigBase> InConfigType)
```

AST · строки 50–239

```
52 Записывает в ConfigAssetType значение InConfigType
54 Если (!InArgs._AssetToEdit)
57   Записывает в TransientPreset значение AllocateTransientPreset()
60   Если (InArgs._BasePreset)
62     Вызывает TransientPreset->CopyFrom(InArgs._BasePreset)
63     Записывает в OriginPreset значение InArgs._BasePreset
65   Иначе
65     Если (InArgs._BaseConfig)
67       Вызывает TransientPreset->CopyFrom(InArgs._BaseConfig)
68       Записывает в OriginPreset значение nullptr
71 Иначе
74   Записывает в TransientPreset значение InArgs._AssetToEdit
79 Вызывает FCoreUObjectDelegates::OnObjectModified.AddSP(this, &SMoviePipelineConfigPanel::OnAnyObjectModified)
81 Записывает в WeakJob значение InArgs._Job
82 Записывает в WeakShot значение InArgs._Shot
83 Записывает в OnConfigurationModified значение InArgs._OnConfigurationModified
84 Записывает в OnConfigurationSetToPreset значение InArgs._OnConfigurationSetToPreset
87 Записывает в MoviePipelineEditorWidget значение SNew(SMoviePipelineConfigEditor) .PipelineConfig(this, &SMoviePipelineConfigPanel::GetPipelineConfig) .OwningJob(this, &SMoviePipelineConfigPanel::GetOwningJob)
91 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
92 Операция — ChildSlot [ VerticalBox ]
98 Если (!InArgs._AssetToEdit)
101   Операция — VerticalBox->AddSlot() .Padding(FMargin(0.f, 1.0f)) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) [ SNew(SHorizontalBox) // Adding things to the Pipeline + SHorizontalBox::Slot() .Padding(MoviePipeline::ButtonOffset) .VAlign(VAlign_Fill) .AutoWidth() [ MoviePipelineEditorWidget->MakeAddSettingButton() ] // Spacer + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1.f) [ SNullWidget::NullWidget ] // Presets Management Button + SHorizontalBox::Slot() .Padding(MoviePipeline::ButtonOffset) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SComboButton) .ToolTipText(LOCTEXT("PresetManagementButton_Tooltip", "Export the current settings to a preset, or import a copy of an existing preset.")) .ContentPadding(MoviePipeline::ButtonPadding) .ComboButtonStyle(FMovieRenderPipelineStyle::Get(), "ComboButton") .OnGetMenuContent(this, &SMoviePipelineConfigPanel::OnGeneratePresetsMenu) .ForegroundColor(FSlateColor::UseForeground()) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.SaveAsset")) ] + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) [ SNew(STextBlock) .Text(this, &SMoviePipelineConfigPanel::GetPresetsMenuButtonText) ] ] ] ] ]
167 Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(FMovieRenderPipelineStyle::Get(), "MovieRenderPipeline.Config.TypeLabel") .Text(this, &SMoviePipelineConfigPanel::GetConfigTypeLabel) .Visibility(EVisibility::Collapsed) ]
179 Операция — VerticalBox->AddSlot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ MoviePipelineEditorWidget.ToSharedRef() ] ]
190 Если (!InArgs._AssetToEdit)
193   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .Padding(MoviePipeline::ButtonPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMoviePipelineConfigPanel::GetValidationWarningText) ] // Cancel Changes + SHorizontalBox::Slot() .Padding(MoviePipeline::ButtonOffset) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelChangesButton_Text", "Cancel")) .ToolTipText(LOCTEXT("CancelChangesButton_Tooltip", "Discards changes made and does not modify anything.")) .OnClicked(this, &SMoviePipelineConfigPanel::OnCancelChanges) ] // Accept Changes + SHorizontalBox::Slot() .Padding(MoviePipeline::ButtonOffset) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("ConfirmChangesButton_Text", "Accept")) .ToolTipText(LOCTEXT("ConfirmChangesButton_Tooltip", "Accepts the changes made and applies them to the particular job instance.")) .OnClicked(this, &SMoviePipelineConfigPanel::OnConfirmChanges) .IsEnabled(this, &SMoviePipelineConfigPanel::CanAcceptChanges) ] ] ]
```

<a id="sym-513928"></a>

## SMoviePipelineConfigPanel::GetPresetsMenuButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 243 · function

```
UE_ENABLE_OPTIMIZATION_SHIP FText SMoviePipelineConfigPanel::GetPresetsMenuButtonText() const
```

AST · строки 243–254

```
245 Объявляет — const FString PresetName = GetConfigOriginName();
246 Если (!PresetName.IsEmpty())
248   Возвращает FText::Format(FText::FromString(TEXT("{0}{1}")), FText::FromString(PresetName), FText::FromString(IsConfigDirty() ? TEXT(" *") : TEXT("")))
253 Возвращает LOCTEXT("PresetsSaveMenuUnsavedConfig_Text", "Unsaved Config *")
```

<a id="sym-513929"></a>

## SMoviePipelineConfigPanel::GetConfigTypeLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 256 · function

```
FText SMoviePipelineConfigPanel::GetConfigTypeLabel() const
```

Возвращает результат LOCTEXT с аргументами "PrimaryConfigType_Label", "PRIMARY". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает LOCTEXT("PrimaryConfigType_Label", "PRIMARY")
```

<a id="sym-513930"></a>

## SMoviePipelineConfigPanel::OnConfirmChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 261 · function

```
FReply SMoviePipelineConfigPanel::OnConfirmChanges()
```

AST · строки 261–289

```
268 Если (OriginPreset.IsValid() && !bHasModifiedLoadedPreset)
272   Вызывает OnConfigurationSetToPreset.ExecuteIfBound(WeakJob, WeakShot, OriginPreset.Get())
274 Иначе
278   Если (OriginPreset.IsValid())
280     Вызывает TransientPreset->SetConfigOrigin(OriginPreset.Get())
285   Вызывает OnConfigurationModified.ExecuteIfBound(WeakJob, WeakShot, TransientPreset)
288 Возвращает FReply::Handled()
```

<a id="sym-513931"></a>

## SMoviePipelineConfigPanel::CanAcceptChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 291 · function

```
bool SMoviePipelineConfigPanel::CanAcceptChanges() const
```

AST · строки 291–303

```
293 Объявляет — EMoviePipelineValidationState ValidationResult = EMoviePipelineValidationState::Valid;
294 Перебор — for (const UMoviePipelineSetting* Setting : TransientPreset->GetUserSettings())
296   Если ((int32)Setting->GetValidationState() > (int32)ValidationResult)
298     Записывает в ValidationResult значение Setting->GetValidationState()
302 Возвращает (int32)ValidationResult < (int32)EMoviePipelineValidationState::Errors
```

<a id="sym-513932"></a>

## SMoviePipelineConfigPanel::OnCancelChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 305 · function

```
FReply SMoviePipelineConfigPanel::OnCancelChanges()
```

AST · строки 305–314

```
307 Объявляет — TSharedPtr<SWindow> OwningWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
308 Если (OwningWindow)
310   Вызывает OwningWindow->RequestDestroyWindow()
313 Возвращает FReply::Handled()
```

<a id="sym-513933"></a>

## SMoviePipelineConfigPanel::GetValidationWarningText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 316 · function

```
FText SMoviePipelineConfigPanel::GetValidationWarningText() const
```

AST · строки 316–338

```
318 Объявляет — EMoviePipelineValidationState ValidationResult = EMoviePipelineValidationState::Valid;
319 Перебор — for (const UMoviePipelineSetting* Setting : TransientPreset->FindSettings<UMoviePipelineSetting>())
321   Объявляет — int32 CurResult = (int32)ValidationResult;
322   Объявляет — int32 NewResult = (int32)Setting->GetValidationState();
323   Если (NewResult > CurResult)
325     Записывает в ValidationResult значение (EMoviePipelineValidationState)NewResult
329 Выбор ветви — switch (ValidationResult)
331   Ветка EMoviePipelineValidationState::Errors
332     Возвращает LOCTEXT("ValidationSettingError_Text", "One or more settings has a configuration error and must be resolved.")
333   Ветка EMoviePipelineValidationState::Warnings
334     Возвращает LOCTEXT("ValidationSettingWarning_Text", "One or more settings have validation warnings. This may produce undesired results.")
337 Возвращает FText()
```

<a id="sym-513934"></a>

## SMoviePipelineConfigPanel::AllocateTransientPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 340 · function

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::AllocateTransientPreset()
```

AST · строки 340–359

```
342 Объявляет — static const TCHAR* PackageName = TEXT("/Temp/MoviePipeline/PendingConfig");
343 Объявляет — FString DesiredName = FString::Printf(TEXT("Pending_%s"), *ConfigAssetType->GetName());
346 Объявляет — UMoviePipelineConfigBase* ExistingPreset = FindObject<UMoviePipelineConfigBase>(nullptr, TEXT("/Temp/MoviePipeline/PendingConfig.PendingConfig"));
347 Если (ExistingPreset)
349   Возвращает ExistingPreset
352 Объявляет — UPackage* NewPackage = CreatePackage(PackageName);
353 Вызывает NewPackage->SetFlags(RF_Transient)
354 Вызывает NewPackage->AddToRoot()
356 Объявляет — UMoviePipelineConfigBase* NewPreset = NewObject<UMoviePipelineConfigBase>(NewPackage, ConfigAssetType, *DesiredName, RF_Transient | RF_Transactional | RF_Standalone);
358 Возвращает NewPreset
```

<a id="sym-513935"></a>

## SMoviePipelineConfigPanel::OnGeneratePresetsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 361 · function

```
TSharedRef<SWidget> SMoviePipelineConfigPanel::OnGeneratePresetsMenu()
```

AST · строки 361–439

```
363 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
365 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
367 Объявляет — static const FText NoLoadedPresetText = LOCTEXT("NoLoadedPreset", "None");
368 Объявляет — static const FText LoadedPresetFormatText = LOCTEXT("LoadedPresetFormat", "Current Preset: {0}");
369 Объявляет — const FString PresetName = GetConfigOriginName();
370 Объявляет — const FText LoadedPresetName = FText::Format( LoadedPresetFormatText, !PresetName.IsEmpty() ? FText::FromString(PresetName) : NoLoadedPresetText);
373 Вызывает MenuBuilder.AddMenuEntry( LoadedPresetName, LoadedPresetName, FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::None )
384 Вызывает MenuBuilder.AddMenuSeparator()
386 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SavePreset_Text", "Save Preset"), LOCTEXT("SavePreset_Tip", "Save the current preset if one has been loaded."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineConfigPanel::OnSavePreset), FCanExecuteAction::CreateSP(this, &SMoviePipelineConfigPanel::CanSavePreset) ) )
396 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsPreset_Text", "Save As Preset"), LOCTEXT("SaveAsPreset_Tip", "Save the current configuration as a new preset that can be shared between multiple jobs, or imported later as the base of a new configuration."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAssetAs"), FUIAction(FExecuteAction::CreateSP(this, &SMoviePipelineConfigPanel::OnSaveAsPreset)) )
403 Объявляет — FAssetPickerConfig AssetPickerConfig;
405 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
406 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
407 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
408 Записывает в AssetPickerConfig.bAllowNullSelection значение false
409 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
410 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
411 Записывает в AssetPickerConfig.bAllowDragging значение false
412 Записывает в AssetPickerConfig.bCanShowClasses значение false
413 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
414 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
415 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
416 Записывает в AssetPickerConfig.bForceShowEngineContent значение false
417 Записывает в AssetPickerConfig.bForceShowPluginContent значение false
419 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoPresets_Warning", "No Presets Found")
420 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ConfigAssetType->GetClassPathName())
421 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
422 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SMoviePipelineConfigPanel::OnImportPreset)
425 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ImportPreset_MenuSection", "Import Preset"))
427 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
434 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
436 Вызывает MenuBuilder.EndSection()
438 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-513936"></a>

## SMoviePipelineConfigPanel::OnGeneratePresetsMenu::__anon7d7b3f140102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 379 · function

```
SMoviePipelineConfigPanel::OnGeneratePresetsMenu::__anon7d7b3f140102()
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — []
379 Возвращает false
```

<a id="sym-513937"></a>

## SMoviePipelineConfigPanel::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 441 · function

```
bool SMoviePipelineConfigPanel::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

AST · строки 441–462

```
443 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
445 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
446 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
447 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(ConfigAssetType->GetClassPathName())
448 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
449 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveConfigPresetDialogTitle", "Save Config Preset")
452 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
453 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
455 Если (!SaveObjectPath.IsEmpty())
457   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
458   Возвращает true
461 Возвращает false
```

<a id="sym-513938"></a>

## SMoviePipelineConfigPanel::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 464 · function

```
bool SMoviePipelineConfigPanel::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

AST · строки 464–512

```
466 Объявляет — UMovieRenderPipelineProjectSettings* ConfigSettings = GetMutableDefault<UMovieRenderPipelineProjectSettings>();
469 Объявляет — const FString DefaultSaveDirectory = ConfigSettings->PresetSaveDir.Path;
471 Объявляет — FString DialogStartPath;
472 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
473 Если (DialogStartPath.IsEmpty())
475   Записывает в DialogStartPath значение TEXT("/Game")
479 Объявляет — FString DefaultName = InExistingName;
481 Объявляет — FString UniquePackageName;
482 Объявляет — FString UniqueAssetName;
484 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
485 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
487 Объявляет — FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
489 Объявляет — FString UserPackageName;
490 Объявляет — FString NewPackageName;
493 Объявляет — bool bFilenameValid = false;
494 Цикл с условием — while (!bFilenameValid)
496   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
498     Возвращает false
501   Записывает в NewPackageName значение UserPackageName
503   Объявляет — FText OutError;
504   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
508 Записывает в ConfigSettings->PresetSaveDir.Path значение FPackageName::GetLongPackagePath(UserPackageName)
509 Вызывает ConfigSettings->SaveConfig()
510 Записывает в OutName значение MoveTemp(NewPackageName)
511 Возвращает true
```

<a id="sym-513939"></a>

## SMoviePipelineConfigPanel::OnSavePreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 514 · function

```
void SMoviePipelineConfigPanel::OnSavePreset()
```

AST · строки 514–526

```
516 Объявляет — UMoviePipelineConfigBase* ConfigOrigin = GetConfigOrigin();
519 Если (!ConfigOrigin)
521   Вызывает OnSaveAsPreset()
522   Завершает вызов без значения
525 Вызывает SaveTransientPresetToAsset(ConfigOrigin)
```

<a id="sym-513940"></a>

## SMoviePipelineConfigPanel::OnSaveAsPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 528 · function

```
void SMoviePipelineConfigPanel::OnSaveAsPreset()
```

AST · строки 528–543

```
530 Объявляет — FString PackageName;
531 Если (!GetSavePresetPackageName(TransientPreset->GetName(), PackageName))
533   Завершает вызов без значения
537 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
538 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
539 Вызывает NewPackage->MarkAsFullyLoaded()
540 Объявляет — UMoviePipelineConfigBase* NewPreset = NewObject<UMoviePipelineConfigBase>(NewPackage, ConfigAssetType, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
542 Вызывает SaveTransientPresetToAsset(NewPreset)
```

<a id="sym-513941"></a>

## SMoviePipelineConfigPanel::SaveTransientPresetToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 545 · function

```
void SMoviePipelineConfigPanel::SaveTransientPresetToAsset(UMoviePipelineConfigBase * DestinationPreset)
```

AST · строки 545–591

```
547 Если (TransientPreset && DestinationPreset)
549   Вызывает DestinationPreset->CopyFrom(TransientPreset)
550   Вызывает DestinationPreset->SetConfigOrigin(nullptr)
551   Вызывает DestinationPreset->MarkPackageDirty()
555   Объявляет — UMoviePipelineOutputSetting* ExistingOutputSetting = TransientPreset->FindSetting<UMoviePipelineOutputSetting>();
556   Объявляет — UMoviePipelineOutputSetting* NewOutputSetting = DestinationPreset->FindSetting<UMoviePipelineOutputSetting>();
557   Если (ExistingOutputSetting && NewOutputSetting)
559     Если (ExistingOutputSetting->OutputDirectory.Path.Len() == 0)
562       Записывает в NewOutputSetting->OutputDirectory.Path значение ExistingOutputSetting->OutputDirectory.Path
567   Записывает в DestinationPreset->DisplayName значение DestinationPreset->GetName()
569   Вызывает FAssetRegistryModule::AssetCreated(DestinationPreset)
571   Объявляет — const bool bCheckDirty = false;
572   Объявляет — const bool bPromptToSave = false;
573   Объявляет — FEditorFileUtils::EPromptReturnCode PromptReturnCode = FEditorFileUtils::PromptForCheckoutAndSave({ DestinationPreset->GetPackage() }, bCheckDirty, bPromptToSave);
574   Если (PromptReturnCode == FEditorFileUtils::EPromptReturnCode::PR_Success)
580     Записывает в bHasModifiedLoadedPreset значение false
581     Записывает в OriginPreset значение DestinationPreset
586     Записывает в TransientPreset->DisplayName значение DestinationPreset->DisplayName
```

<a id="sym-513942"></a>

## SMoviePipelineConfigPanel::OnAnyObjectModified

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 593 · function

```
void SMoviePipelineConfigPanel::OnAnyObjectModified(UObject * InModifiedObject)
```

AST · строки 593–604

```
597 Если (InModifiedObject)
599   Если (InModifiedObject->IsIn(TransientPreset) || (InModifiedObject == TransientPreset))
601     Записывает в bHasModifiedLoadedPreset значение true
```

<a id="sym-513943"></a>

## SMoviePipelineConfigPanel::OnImportPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 606 · function

```
void SMoviePipelineConfigPanel::OnImportPreset(const FAssetData & InPresetAsset)
```

AST · строки 606–633

```
608 Если (IsConfigDirty())
610   Объявляет — const FText TitleText = LOCTEXT("UnsavedPresetWarningTitle", "Unsaved Changes to Preset");
611   Объявляет — const FText MessageText = LOCTEXT("UnsavedPresetWarningMessage", "The changes made to the current preset will be lost by importing another preset. Do you want to continue with this import?");
613   Если (FMessageDialog::Open(EAppMsgType::YesNo, MessageText, TitleText) == EAppReturnType::No)
615     Завершает вызов без значения
619 Вызывает FSlateApplication::Get().DismissAllMenus()
621 Объявляет — UMoviePipelineConfigBase* Preset = CastChecked<UMoviePipelineConfigBase>(InPresetAsset.GetAsset());
622 Если (Preset)
624   Объявляет — FScopedTransaction Transaction(LOCTEXT("ImportPreset_Transaction", "Import Config Preset"));
626   Вызывает TransientPreset->Modify()
627   Вызывает TransientPreset->CopyFrom(Preset)
629   Записывает в bHasModifiedLoadedPreset значение false
630   Записывает в OriginPreset значение Preset
```

<a id="sym-513944"></a>

## SMoviePipelineConfigPanel::CanSavePreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 635 · function

```
bool SMoviePipelineConfigPanel::CanSavePreset() const
```

AST · строки 635–646

```
639 Если (!OriginPreset.IsValid() && TransientPreset)
641   Возвращает true
645 Возвращает bHasModifiedLoadedPreset
```

<a id="sym-513945"></a>

## SMoviePipelineConfigPanel::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 648 · function

```
void SMoviePipelineConfigPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TransientPreset. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает Collector.AddReferencedObject(TransientPreset)
```

<a id="sym-513946"></a>

## SMoviePipelineConfigPanel::GetPipelineConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 653 · function

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::GetPipelineConfig() const
```

AST · строки 653–656

```
655 Возвращает TransientPreset
```

<a id="sym-513947"></a>

## SMoviePipelineConfigPanel::GetOwningJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 658 · function

```
UMoviePipelineExecutorJob * SMoviePipelineConfigPanel::GetOwningJob() const
```

Возвращает результат WeakJob.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает WeakJob.Get()
```

<a id="sym-513948"></a>

## SMoviePipelineConfigPanel::GetOwningShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 663 · function

```
UMoviePipelineExecutorShot * SMoviePipelineConfigPanel::GetOwningShot() const
```

Возвращает результат WeakShot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает WeakShot.Get()
```

<a id="sym-513949"></a>

## SMoviePipelineConfigPanel::MakeSettingsWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 668 · function

```
TSharedRef<SWidget> SMoviePipelineConfigPanel::MakeSettingsWidget()
```

Возвращает результат MoviePipelineEditorWidget->MakeAddSettingButton без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает MoviePipelineEditorWidget->MakeAddSettingButton()
```

<a id="sym-513950"></a>

## SMoviePipelineConfigPanel::IsConfigDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 673 · function

```
bool SMoviePipelineConfigPanel::IsConfigDirty() const
```

AST · строки 673–679

```
678 Возвращает !OriginPreset.IsValid() || (OriginPreset.IsValid() && bHasModifiedLoadedPreset)
```

<a id="sym-513951"></a>

## SMoviePipelineConfigPanel::GetConfigOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 681 · function

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::GetConfigOrigin() const
```

AST · строки 681–694

```
683 Если (OriginPreset.IsValid())
685   Возвращает OriginPreset.Get()
688 Если (TransientPreset->GetConfigOrigin())
690   Возвращает TransientPreset->GetConfigOrigin()
693 Возвращает nullptr
```

<a id="sym-513952"></a>

## SMoviePipelineConfigPanel::GetConfigOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.cpp, строка 696 · function

```
FString SMoviePipelineConfigPanel::GetConfigOriginName() const
```

AST · строки 696–704

```
698 Если (const UMoviePipelineConfigBase* ConfigOrigin = GetConfigOrigin())
700   Возвращает ConfigOrigin->DisplayName
703 Возвращает FString()
```

<a id="sym-513953"></a>

## SMoviePipelineConfigPanel::~SMoviePipelineConfigPanel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 25 · prototype

```
SMoviePipelineConfigPanel::~SMoviePipelineConfigPanel()
```

[Разбор связанной реализации](symbols-0514.md#sym-513926)

<a id="sym-513954"></a>

## SMoviePipelineConfigPanel::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 27 · function

```
SMoviePipelineConfigPanel::SLATE_BEGIN_ARGS(SMoviePipelineConfigPanel)
```

AST · строки 27–32

```
28 Инициализирует — : _BasePreset(nullptr) , _BaseConfig(nullptr) , _AssetToEdit(nullptr)
32 Пустое тело функции.
```

<a id="sym-513955"></a>

## SMoviePipelineConfigPanel::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 33 · prototype

```
SMoviePipelineConfigPanel::SLATE_ARGUMENT(TWeakObjectPtr<UMoviePipelineExecutorJob>,Job)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-513956"></a>

## SMoviePipelineConfigPanel::GetPipelineConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 55 · prototype

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::GetPipelineConfig() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513946)

<a id="sym-513957"></a>

## SMoviePipelineConfigPanel::GetOwningJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 56 · prototype

```
UMoviePipelineExecutorJob * SMoviePipelineConfigPanel::GetOwningJob() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513947)

<a id="sym-513958"></a>

## SMoviePipelineConfigPanel::GetOwningShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 57 · prototype

```
UMoviePipelineExecutorShot * SMoviePipelineConfigPanel::GetOwningShot() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513948)

<a id="sym-513959"></a>

## SMoviePipelineConfigPanel::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 60 · prototype

```
void SMoviePipelineConfigPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0514.md#sym-513945)

<a id="sym-513960"></a>

## SMoviePipelineConfigPanel::GetReferencerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 61 · function

```
FString SMoviePipelineConfigPanel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMoviePipelineConfigPanel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TEXT("SMoviePipelineConfigPanel")
```

<a id="sym-513961"></a>

## SMoviePipelineConfigPanel::GetSavePresetPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 67 · prototype

```
bool SMoviePipelineConfigPanel::GetSavePresetPackageName(const FString & InExistingName,FString & OutName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513938)

Комментарий исходника

```
Attempts to work with the user to find a suitable package path to save the asset under.
```

<a id="sym-513962"></a>

## SMoviePipelineConfigPanel::OpenSaveDialog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 69 · prototype

```
bool SMoviePipelineConfigPanel::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513937)

<a id="sym-513963"></a>

## SMoviePipelineConfigPanel::OnGeneratePresetsMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 72 · prototype

```
TSharedRef<SWidget> SMoviePipelineConfigPanel::OnGeneratePresetsMenu()
```

[Разбор связанной реализации](symbols-0514.md#sym-513935)

Комментарий исходника

```
Generate the widget that is visible in the Choose Preset dropdown.
```

<a id="sym-513964"></a>

## SMoviePipelineConfigPanel::GetPresetsMenuButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 74 · prototype

```
FText SMoviePipelineConfigPanel::GetPresetsMenuButtonText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-513965"></a>

## SMoviePipelineConfigPanel::GetConfigTypeLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 75 · prototype

```
FText SMoviePipelineConfigPanel::GetConfigTypeLabel() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513929)

<a id="sym-513966"></a>

## SMoviePipelineConfigPanel::OnCancelChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 77 · prototype

```
FReply SMoviePipelineConfigPanel::OnCancelChanges()
```

[Разбор связанной реализации](symbols-0514.md#sym-513932)

<a id="sym-513967"></a>

## SMoviePipelineConfigPanel::OnConfirmChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 78 · prototype

```
FReply SMoviePipelineConfigPanel::OnConfirmChanges()
```

[Разбор связанной реализации](symbols-0514.md#sym-513930)

<a id="sym-513968"></a>

## SMoviePipelineConfigPanel::CanAcceptChanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 79 · prototype

```
bool SMoviePipelineConfigPanel::CanAcceptChanges() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513931)

<a id="sym-513969"></a>

## SMoviePipelineConfigPanel::AllocateTransientPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 83 · prototype

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::AllocateTransientPreset()
```

[Разбор связанной реализации](symbols-0514.md#sym-513934)

Комментарий исходника

```
Allocates a transient preset so that the user can use the pipeline without saving it to an asset first.
```

<a id="sym-513970"></a>

## SMoviePipelineConfigPanel::OnAnyObjectModified

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 86 · prototype

```
void SMoviePipelineConfigPanel::OnAnyObjectModified(UObject * InModifiedObject)
```

[Разбор связанной реализации](symbols-0514.md#sym-513942)

Комментарий исходника

```
Called when any object has Modify() called on it. Used to track if user edits transient object after exporting a preset.
```

<a id="sym-513971"></a>

## SMoviePipelineConfigPanel::OnImportPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 89 · prototype

```
void SMoviePipelineConfigPanel::OnImportPreset(const FAssetData & InPresetAsset)
```

[Разбор связанной реализации](symbols-0514.md#sym-513943)

Комментарий исходника

```
When a user wants to import an existing preset asset over the current config.
```

<a id="sym-513972"></a>

## SMoviePipelineConfigPanel::CanSavePreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 92 · prototype

```
bool SMoviePipelineConfigPanel::CanSavePreset() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513944)

Комментарий исходника

```
Returns true if the user can save the current preset, else false.
```

<a id="sym-513973"></a>

## SMoviePipelineConfigPanel::OnSavePreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 95 · prototype

```
void SMoviePipelineConfigPanel::OnSavePreset()
```

[Разбор связанной реализации](symbols-0514.md#sym-513939)

Комментарий исходника

```
Saves the current preset to its existing asset, or triggers a "Save As" if a transient preset is being saved.
```

<a id="sym-513974"></a>

## SMoviePipelineConfigPanel::OnSaveAsPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 98 · prototype

```
void SMoviePipelineConfigPanel::OnSaveAsPreset()
```

[Разбор связанной реализации](symbols-0514.md#sym-513940)

Комментарий исходника

```
Saves the current preset out to a new or existing asset.
```

<a id="sym-513975"></a>

## SMoviePipelineConfigPanel::SaveTransientPresetToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 101 · prototype

```
void SMoviePipelineConfigPanel::SaveTransientPresetToAsset(UMoviePipelineConfigBase * DestinationPreset)
```

[Разбор связанной реализации](symbols-0514.md#sym-513941)

Комментарий исходника

```
Saves the transient preset to DestinationPreset.
```

<a id="sym-513976"></a>

## SMoviePipelineConfigPanel::GetValidationWarningText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 103 · prototype

```
FText SMoviePipelineConfigPanel::GetValidationWarningText() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513933)

<a id="sym-513977"></a>

## SMoviePipelineConfigPanel::MakeSettingsWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 106 · prototype

```
TSharedRef<SWidget> SMoviePipelineConfigPanel::MakeSettingsWidget()
```

[Разбор связанной реализации](symbols-0514.md#sym-513949)

<a id="sym-513978"></a>

## SMoviePipelineConfigPanel::IsConfigDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 109 · prototype

```
bool SMoviePipelineConfigPanel::IsConfigDirty() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513950)

<a id="sym-513979"></a>

## SMoviePipelineConfigPanel::GetConfigOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 110 · prototype

```
UMoviePipelineConfigBase * SMoviePipelineConfigPanel::GetConfigOrigin() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513951)

<a id="sym-513980"></a>

## SMoviePipelineConfigPanel::GetConfigOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigPanel.h, строка 111 · prototype

```
FString SMoviePipelineConfigPanel::GetConfigOriginName() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513952)

<a id="sym-513981"></a>

## IMoviePipelineSettingTreeItem::~IMoviePipelineSettingTreeItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 42 · function

```
IMoviePipelineSettingTreeItem::~IMoviePipelineSettingTreeItem()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-513982"></a>

## IMoviePipelineSettingTreeItem::Delete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 44 · prototype

```
void IMoviePipelineSettingTreeItem::Delete(UMoviePipelineConfigBase * Owner)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-513983"></a>

## IMoviePipelineSettingTreeItem::AsCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 46 · function

```
TSharedPtr<FMoviePipelineSettingCategory> IMoviePipelineSettingTreeItem::AsCategory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-513984"></a>

## IMoviePipelineSettingTreeItem::AsSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 47 · function

```
TSharedPtr<FMoviePipelineSettingTreeItem> IMoviePipelineSettingTreeItem::AsSetting()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-513985"></a>

## IMoviePipelineSettingTreeItem::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 49 · prototype

```
TSharedRef<SWidget> IMoviePipelineSettingTreeItem::ConstructWidget(TWeakPtr<SMoviePipelineConfigSettings> SettingsWidget)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-513986"></a>

## FMoviePipelineSettingTreeItem::FMoviePipelineSettingTreeItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 57 · function

```
FMoviePipelineSettingTreeItem::FMoviePipelineSettingTreeItem(UMoviePipelineSetting * InSetting)
```

AST · строки 57–59

```
58 Инициализирует — : WeakSetting(InSetting)
59 Пустое тело функции.
```

<a id="sym-513987"></a>

## FMoviePipelineSettingTreeItem::GetLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 61 · function

```
FText FMoviePipelineSettingTreeItem::GetLabel() const
```

AST · строки 61–65

```
63 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
64 Возвращает Setting ? Setting->GetDisplayText() : FText()
```

<a id="sym-513988"></a>

## FMoviePipelineSettingTreeItem::Delete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 67 · function

```
void FMoviePipelineSettingTreeItem::Delete(UMoviePipelineConfigBase * Owner)
```

AST · строки 67–74

```
69 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
70 Если (Setting)
72   Вызывает Owner->RemoveSetting(Setting)
```

<a id="sym-513989"></a>

## FMoviePipelineSettingTreeItem::AsSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 76 · function

```
TSharedPtr<FMoviePipelineSettingTreeItem> FMoviePipelineSettingTreeItem::AsSetting()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает SharedThis(this)
```

<a id="sym-513990"></a>

## FMoviePipelineSettingTreeItem::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 81 · function

```
TSharedRef<SWidget> FMoviePipelineSettingTreeItem::ConstructWidget(TWeakPtr<SMoviePipelineConfigSettings> SettingsWidget)
```

AST · строки 81–162

```
83 Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(32) .HeightOverride(32) [ SNew(SCheckBox) .Style(FMovieRenderPipelineStyle::Get(), "MovieRenderPipeline.Setting.Switch") .IsFocusable(false) .IsChecked(this, &FMoviePipelineSettingTreeItem::GetCheckState) .OnCheckStateChanged(this, &FMoviePipelineSettingTreeItem::SetCheckState, SettingsWidget) .Visibility(this, &FMoviePipelineSettingTreeItem::GetEnabledStateVisibility) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0) [ SNew(STextBlock) .Text(this, &FMoviePipelineSettingTreeItem::GetLabel) //.TextStyle(FTakeRecorderStyle::Get(), "TakeRecorder.Source.Label") .ColorAndOpacity(this, &FMoviePipelineSettingTreeItem::GetColorAndOpacity) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 24, 0) [ SNew(STextBlock) .Text(this, &FMoviePipelineSettingTreeItem::GetDescription) //.TextStyle(FTakeRecorderStyle::Get(), "TakeRecorder.Source.Label") .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ColorAndOpacity(this, &FMoviePipelineSettingTreeItem::GetColorAndOpacity) ] ] +SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(STextBlock) .ToolTipText(this, &FMoviePipelineSettingTreeItem::GetSettingErrorTooltipText) .Visibility(this, &FMoviePipelineSettingTreeItem::GetSettingErrorVisibility) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) .ColorAndOpacity(FLinearColor::Yellow) ] ]
```

<a id="sym-513991"></a>

## FMoviePipelineSettingTreeItem::GetDescription

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 165 · function

```
FText FMoviePipelineSettingTreeItem::GetDescription() const
```

AST · строки 165–169

```
167 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
168 Возвращает Setting ? Setting->GetDescriptionText() : FText()
```

<a id="sym-513992"></a>

## FMoviePipelineSettingTreeItem::GetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 171 · function

```
ECheckBoxState FMoviePipelineSettingTreeItem::GetCheckState() const
```

AST · строки 171–175

```
173 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
174 Возвращает Setting && Setting->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-513993"></a>

## FMoviePipelineSettingTreeItem::SetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 177 · function

```
void FMoviePipelineSettingTreeItem::SetCheckState(const ECheckBoxState NewState,TWeakPtr<SMoviePipelineConfigSettings> WeakSettingsWidget)
```

AST · строки 177–211

```
179 Объявляет — const bool bEnable = NewState == ECheckBoxState::Checked;
181 Объявляет — TSharedPtr<SMoviePipelineConfigSettings> SettingsWidget = WeakSettingsWidget.Pin();
182 Объявляет — UMoviePipelineSetting* ThisSetting = WeakSetting.Get();
184 Если (ThisSetting && SettingsWidget.IsValid())
186   Объявляет — TArray<UMoviePipelineSetting*> SelectedSettings;
187   Вызывает SettingsWidget->GetSelectedSettings(SelectedSettings)
189   Объявляет — FText TransactionFormat = bEnable ? LOCTEXT("EnableSetting", "Enable {0}|plural(one=Setting, other=Settings)") : LOCTEXT("DisableSetting", "Disable {0}|plural(one=Setting, other=Settings)");
193   Если (!SelectedSettings.Contains(ThisSetting))
195     Объявляет — FScopedTransaction Transaction(FText::Format(TransactionFormat, 1));
197     Вызывает ThisSetting->Modify()
198     Вызывает ThisSetting->SetIsEnabled(bEnable)
200   Иначе
202     Объявляет — FScopedTransaction Transaction(FText::Format(TransactionFormat, SelectedSettings.Num()));
204     Перебор — for (UMoviePipelineSetting* SelectedSetting : SelectedSettings)
206       Вызывает SelectedSetting->Modify()
207       Вызывает SelectedSetting->SetIsEnabled(bEnable)
```

<a id="sym-513994"></a>

## FMoviePipelineSettingTreeItem::GetEnabledStateVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 213 · function

```
EVisibility FMoviePipelineSettingTreeItem::GetEnabledStateVisibility() const
```

AST · строки 213–217

```
215 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
216 Возвращает Setting && Setting->CanBeDisabled() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-513995"></a>

## FMoviePipelineSettingTreeItem::GetColorAndOpacity

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 219 · function

```
FSlateColor FMoviePipelineSettingTreeItem::GetColorAndOpacity() const
```

AST · строки 219–223

```
221 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
222 Возвращает Setting && Setting->IsEnabled() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-513996"></a>

## FMoviePipelineSettingTreeItem::GetImageColorAndOpacity

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 225 · function

```
FSlateColor FMoviePipelineSettingTreeItem::GetImageColorAndOpacity() const
```

AST · строки 225–229

```
227 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
228 Возвращает Setting && Setting->IsEnabled() ? FLinearColor::White : FLinearColor::White.CopyWithNewOpacity(0.3f)
```

<a id="sym-513997"></a>

## FMoviePipelineSettingTreeItem::GetSettingErrorTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 231 · function

```
FText FMoviePipelineSettingTreeItem::GetSettingErrorTooltipText() const
```

AST · строки 231–246

```
233 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
234 Если (Setting)
236   Выбор ветви — switch (Setting->GetValidationState())
238     Ветка EMoviePipelineValidationState::Errors
239       Возвращает LOCTEXT("ValidationSettingError_Tooltip", "This setting has an invalid setting that must be corrected before attempting to render.")
240     Ветка EMoviePipelineValidationState::Warnings
241       Возвращает LOCTEXT("ValidationSettingWarning_Tooltip", "This setting is configured in a way that may produce undesired results.")
245 Возвращает FText()
```

<a id="sym-513998"></a>

## FMoviePipelineSettingTreeItem::GetSettingErrorVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 248 · function

```
EVisibility FMoviePipelineSettingTreeItem::GetSettingErrorVisibility() const
```

AST · строки 248–252

```
250 Объявляет — UMoviePipelineSetting* Setting = WeakSetting.Get();
251 Возвращает Setting && (Setting->GetValidationState() != EMoviePipelineValidationState::Valid) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-513999"></a>

## FMoviePipelineSettingCategory::FMoviePipelineSettingCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 263 · function

```
FMoviePipelineSettingCategory::FMoviePipelineSettingCategory(const FString & InCategory)
```

AST · строки 263–265

```
264 Инициализирует — : Category(FText::FromString(InCategory))
265 Пустое тело функции.
```

<a id="sym-514000"></a>

## FMoviePipelineSettingCategory::Delete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 267 · function

```
void FMoviePipelineSettingCategory::Delete(UMoviePipelineConfigBase * Owner)
```

AST · строки 267–273

```
269 Перебор — for (TSharedPtr<FMoviePipelineSettingTreeItem> Child : Children)
271   Вызывает Child->Delete(Owner)
```

